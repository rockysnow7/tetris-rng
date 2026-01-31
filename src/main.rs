use itertools::{Itertools, repeat_n};
use tqdm::Iter;

#[derive(PartialEq, Clone, Copy, Debug)]
enum Piece {
    T,
    J,
    Z,
    O,
    S,
    L,
    I,
}

impl From<u8> for Piece {
    fn from(value: u8) -> Self {
        match value {
            0 => Piece::T,
            1 => Piece::J,
            2 => Piece::Z,
            3 => Piece::O,
            4 => Piece::S,
            5 => Piece::L,
            6 => Piece::I,
            _ => unreachable!(),
        }
    }
}

impl From<Piece> for u8 {
    fn from(value: Piece) -> Self {
        match value {
            Piece::T => 0,
            Piece::J => 1,
            Piece::Z => 2,
            Piece::O => 3,
            Piece::S => 4,
            Piece::L => 5,
            Piece::I => 6,
        }
    }
}

/// A Fibonacci linear-feedback shift register.
struct TetrisRNG {
    n: u16,
    spawn_count: u8,
    last_piece: Piece,
}

impl TetrisRNG {
    pub fn new(seed: u16, spawn_count: u8, last_piece: Piece) -> Self {
        Self {
            n: seed,
            spawn_count,
            last_piece,
        }
    }

    pub fn update_lfsr(&mut self) {
        let a = (self.n >> 1) & 1;
        let b = (self.n >> 9) & 1;
        let c = a ^ b;

        self.n >>= 1;
        self.n |= c << 15;
        // println!("\tn: {:016b}", self.n);
    }

    fn get_piece_from_invalid_index(&mut self) -> Piece {
        self.update_lfsr();

        let mut index = ((self.n & 0xff00) >> 8) as u8;
        index &= 7;
        index = index.wrapping_add(self.last_piece as u8);
        index = index.rem_euclid(7);

        let piece = index.into();
        self.last_piece = piece;

        piece
    }

    pub fn spawn_piece(&mut self) -> Piece {
        self.spawn_count = self.spawn_count.wrapping_add(1);

        let mut index = ((self.n & 0xff00) >> 8) as u8;
        index = index.wrapping_add(self.spawn_count);
        index &= 7;
        if index == 7 {
            return self.get_piece_from_invalid_index();
        }

        let piece = index.into();
        if piece != self.last_piece {
            self.last_piece = piece;
            return piece;
        }

        self.get_piece_from_invalid_index()
    }

    pub fn do_frame(&mut self, spawn: bool) -> Option<Piece> {
        self.update_lfsr();
        if spawn {
            Some(self.spawn_piece())
        } else {
            None
        }
    }

    pub fn skip_frames(&mut self, num_frames: usize) {
        for _ in 0..num_frames {
            let _ = self.do_frame(false);
        }
    }
}

fn generate_sequence(rng: &mut TetrisRNG, buffers: &[usize]) -> Vec<Piece> {
    let mut sequence = Vec::new();
    let piece = rng.do_frame(true).unwrap();
    sequence.push(piece);

    for buffer in buffers {
        rng.skip_frames(*buffer);
        let piece = rng.do_frame(true).unwrap();
        sequence.push(piece);
    }

    sequence
}

/// Returns a seed and spawn count that produces the given desired piece sequence.
fn search(desired_sequence: &[Piece], buffer_min: usize, buffer_max: usize) -> Option<(u16, u8, Vec<usize>)> {
    let num_spawns = desired_sequence.len();

    let all_buffers = repeat_n(buffer_min..=buffer_max, num_spawns - 1).multi_cartesian_product();
    let search_space = (0..=u16::MAX).cartesian_product(0..=u8::MAX).cartesian_product(all_buffers);
    // all permutations of (num_spawns - 1) buffers of length min_buffer..=max_buffer

    'a: for ((seed, spawn_count), buffers) in search_space.tqdm() {
        // println!("trying seed: {}, spawn_count: {}", seed, spawn_count);
        let mut rng = TetrisRNG::new(seed, spawn_count, 0.into());

        let mut sequence = Vec::new();
        let piece = rng.do_frame(true).unwrap();
        if piece != desired_sequence[0] {
            continue;
        }
        sequence.push(piece);

        for (i, buffer) in buffers.iter().enumerate() {
            rng.skip_frames(*buffer);
            let piece = rng.do_frame(true).unwrap();
            if piece != desired_sequence[i + 1] {
                continue 'a;
            }
            sequence.push(piece);
        }

        if sequence == desired_sequence {
            return Some((seed, spawn_count, buffers));
        }
    }
    None
}

fn main() {
    let desired_sequence = vec![Piece::I, Piece::I, Piece::I, Piece::I, Piece::I];
    let (seed, spawn_count, buffers) = search(&desired_sequence, 0, 40).unwrap();
    println!("Seed: {}, Spawn count: {}, Buffers: {:?}", seed, spawn_count, buffers);

    let mut rng = TetrisRNG::new(seed, spawn_count, 0.into());
    let sequence = generate_sequence(&mut rng, &buffers);
    println!("Sequence: {:?}", sequence);
}
