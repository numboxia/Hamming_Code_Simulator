pub fn is_power_of_two(n: usize) -> bool {
    n > 0 && (n & (n - 1)) == 0
}

pub fn get_parity_count(data_bits: usize) -> usize {
    let mut k = 0;
    while (1 << k) < data_bits + k + 1 {
        k += 1;
    }
    k
}

pub fn encode(data: &[bool]) -> Vec<bool> {
    let p_count = get_parity_count(data.len());
    let total_len = data.len() + p_count;

    let mut memory = vec![false; total_len + 1];

    let mut data_idx = 0;
    for i in 1..=total_len {
        if !is_power_of_two(i) {
            memory[i] = data[data_idx];
            data_idx += 1;
        }
    }

    for p in 0..p_count {
        let pos = 1 << p; // 1, 2, 4, 8...
        let mut parity = false;

        for i in 1..=total_len {
            // Eğer i'nin bit formatında 'pos' biti 1 ise ve bu bir veri bitiyse XOR işlemine dahil et
            if (i & pos) != 0 && !is_power_of_two(i) {
                parity ^= memory[i];
            }
        }
        memory[pos] = parity; // Hesaplanan pariteyi yerine yaz
    }

    memory[1..].to_vec()
}

// Bellekteki diziyi alır, yeniden parite hesabı yaparak sendrom kelimesini bulur
pub fn calculate_syndrome(memory: &[bool]) -> usize {
    let mut syndrome = 0;
    let total_len = memory.len();

    let mut p_count = 0;
    while (1 << p_count) <= total_len {
        p_count += 1;
    }

    for p in 0..p_count {
        let pos = 1 << p;
        let mut parity = false;

        for i in 1..=total_len {
            if (i & pos) != 0 {
                parity ^= memory[i - 1];
            }
        }

        if parity {
            syndrome += pos;
        }
    }

    syndrome
}
