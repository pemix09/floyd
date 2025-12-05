use md5::{Md5, Digest};
use std::collections::HashMap;

// Constant defining the truncated hash size in bits.
// We choose 16 bits for a realistic execution time (2^8 = 256 expected operations).
const TRUNCATED_BITS: usize = 16;
const MAX_ITERATIONS: usize = 100_000; // Safety limit

// Type for the truncated hash (u16 for 16 bits)
type TruncatedHash = u16;

/// Generates a truncated 16-bit MD5 hash for the given input (byte array).
fn generate_truncated_hash(input: &[u8]) -> TruncatedHash {
    let mut hasher = Md5::new();
    hasher.update(input);
    let full_hash = hasher.finalize();
    
    // Truncate the 128-bit result to the first 16 bits (2 bytes)
    // Using Little-endian for simplicity.
    let hash_bytes: [u8; 2] = [full_hash[0], full_hash[1]];
    u16::from_le_bytes(hash_bytes)
}

/// The iterative function used for the cycle-finding/collision process.
/// It takes the previous hash, converts it to bytes, hashes it, and returns the new truncated hash.
fn next_hash(current_hash: TruncatedHash) -> TruncatedHash {
    // Convert u16 to bytes to use it as input for the next hashing step.
    let input_bytes = current_hash.to_le_bytes();
    generate_truncated_hash(&input_bytes)
}

/// Finds a collision H(x) = H(y) using the Birthday Attack (HashMap method).
/// This method is highly effective for finding direct collisions.
fn find_collision_with_map(start_input: TruncatedHash) -> (TruncatedHash, TruncatedHash) {
    // Stores: (Hash Value: Input that generated it)
    let mut values: HashMap<TruncatedHash, TruncatedHash> = HashMap::new();
    let mut current_input = start_input;

    println!("-> Starting Birthday Attack (with map) for L={} bits. Estimated 2^(L/2) = 2^8 = 256 iterations.", TRUNCATED_BITS);
    
    for i in 0..MAX_ITERATIONS {
        // Generate the hash of the current input value
        let hash_value = next_hash(current_input); 

        if values.contains_key(&hash_value) {
            // COLLISION FOUND! 
            let collision_input = *values.get(&hash_value).unwrap();
            
            // Check if the inputs are actually different before declaring a collision
            if collision_input != current_input {
                println!("\n=== COLLISION FOUND AFTER {} ITERATIONS! ===", i + 1);
                println!("H(0x{:X}) = 0x{:X}", collision_input, hash_value);
                println!("H(0x{:X}) = 0x{:X}", current_input, hash_value);
                return (collision_input, current_input);
            }
        }

        // Store the result: (Hash Value, Input that generated it)
        values.insert(hash_value, current_input);
        
        // Use the input value for the next iteration (simple increment for variety)
        current_input = current_input.wrapping_add(1); 
        
        if i % 1000 == 0 && i > 0 {
             println!("... Iteration: {} | Current map size: {}", i, values.len());
        }
    }
    
    println!("Collision not found within the limit of {} iterations.", MAX_ITERATIONS);
    (0, 0)
}


fn main() {
    println!("=== Finding Collision for MD5 (Truncated to {} bits) ===", TRUNCATED_BITS);
    
    // Start value (any number, e.g., 1)
    let start_value: TruncatedHash = 1; 

    // Execute the collision search using the map-based Birthday Attack
    let (input1, input2) = find_collision_with_map(start_value);

    if input1 != input2 {
        // Verification
        let h1 = next_hash(input1);
        let h2 = next_hash(input2);
        
        println!("\n--- Verification ---");
        println!("Input 1: 0x{:X} | Hash: 0x{:X}", input1, h1);
        println!("Input 2: 0x{:X} | Hash: 0x{:X}", input2, h2);
    }
}