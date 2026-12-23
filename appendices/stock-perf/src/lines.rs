pub fn scalar(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&byte| byte == b'\n').count()
}

pub fn library(bytes: &[u8]) -> usize {
    memchr::memchr_iter(b'\n', bytes).count()
}

pub fn detected(bytes: &[u8]) -> usize {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 support was checked on the previous line.
        return unsafe { avx2(bytes) };
    }
    scalar(bytes)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn avx2(bytes: &[u8]) -> usize {
    use std::arch::x86_64::{
        __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_set1_epi8,
    };

    let newline = _mm256_set1_epi8(b'\n'.cast_signed());
    let (chunks, rest) = bytes.as_chunks::<32>();
    let mut count = 0;
    for chunk in chunks {
        // SAFETY: the chunk has 32 readable bytes and this load accepts any alignment.
        let block = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast::<__m256i>()) };
        let equal = _mm256_movemask_epi8(_mm256_cmpeq_epi8(block, newline));
        count += equal.count_ones() as usize;
    }
    count + scalar(rest)
}
