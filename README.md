# LocalJudge — All 230 Solutions (Python 3 & Rust)

Complete, verified solutions for all **230 competitive programming problems** (3,680 test cases, 16 tests per problem) from [LocalJudge](https://github.com/roblar658/localJudge), organized by category inside [`solution/`](solution/).

### Methodology
- **Python 3 optimization (3 distinct approaches × 10× runs):** For each of the 230 problems (**690 distinct Python 3 candidates total**), 3 genuinely different algorithmic/CPython implementations were verified against all 16 tests and benchmarked **10×**; the fastest candidate was selected as `<ID>_solution.py`.
- **Rust translation:** Each winning Python 3 solution was translated into standalone pure-`std` Rust (`<ID>_solution.rs`), compiled with `rustc -O --edition=2021` (0 compiler warnings), and verified 16/16.
- **Uncontended final 10× benchmark:** All **460 winning solutions** (230 Python 3 + 230 Rust) were benchmarked sequentially (`10×` runs per test) on `Python 3.13.7` and `rustc 1.99.1 (58cf8f9c3 2026-10-13)`. Times below report **Peak test time** (max across the 16 tests of each test's 10-run median, matching LocalJudge's `10×` benchmark metric) and **Total 16-test time**, all in **seconds (`s`)**.
- **IEEE Technical Papers (Complete 230-Paper Collection):** Every one of the **230 problems across all 21 categories** includes a standalone **2-page IEEE two-column technical paper** (`<ID>_IEEE.pdf`, authored by **Gemini, AI made by Google**) covering background & motivation, formal mathematical correctness & proofs, verified complexity & 16-test (`10×`) benchmarks, and engineering/scientific applications.

### Overall Summary

| Metric | Python 3 | Rust (`rustc -O`) | Rust Speedup |
| :--- | ---: | ---: | ---: |
| **Problems solved (16/16 AC)** | 230 / 230 | 230 / 230 | — |
| **IEEE 2-page technical papers** | 230 / 230 | *(Gemini, AI made by Google)* | — |
| **Median peak test time** | `0.0473 s` | `0.0161 s` | `3.19×` |
| **Mean peak test time** | `0.0702 s` | `0.0187 s` | `3.75×` |
| **Sum of peak test times (230 problems)** | `16.152 s` | `4.293 s` | `3.76×` |
| **Sum of all 3,680 tests (total time)** | `166.555 s` | `52.835 s` | `3.15×` |

### Summary by Category (`solution/<Category>/`)

| Category Folder | Problems | IEEE Papers | Avg Python 3 Peak (s) | Avg Rust Peak (s) | Avg Speedup |
| :--- | :---: | :---: | ---: | ---: | ---: |
| [`solution/ANS/`](solution/ANS) | 6 | 6 / 6 | `0.0438 s` | `0.0160 s` | `2.73×` |
| [`solution/Arithmetic/`](solution/Arithmetic) | 6 | 6 / 6 | `0.0723 s` | `0.0168 s` | `4.30×` |
| [`solution/BWT/`](solution/BWT) | 8 | 8 / 8 | `0.0637 s` | `0.0191 s` | `3.34×` |
| [`solution/Bit_Coding/`](solution/Bit_Coding) | 13 | 13 / 13 | `0.0546 s` | `0.0189 s` | `2.88×` |
| [`solution/DWT/`](solution/DWT) | 18 | 18 / 18 | `0.0495 s` | `0.0152 s` | `3.25×` |
| [`solution/Dictionary/`](solution/Dictionary) | 9 | 9 / 9 | `0.0813 s` | `0.0180 s` | `4.52×` |
| [`solution/Entropy/`](solution/Entropy) | 7 | 7 / 7 | `0.0437 s` | `0.0168 s` | `2.60×` |
| [`solution/FFT/`](solution/FFT) | 18 | 18 / 18 | `0.1014 s` | `0.0178 s` | `5.70×` |
| [`solution/Fourier/`](solution/Fourier) | 18 | 18 / 18 | `0.0523 s` | `0.0154 s` | `3.40×` |
| [`solution/Huffman/`](solution/Huffman) | 10 | 10 / 10 | `0.0485 s` | `0.0168 s` | `2.88×` |
| [`solution/Image/`](solution/Image) | 10 | 10 / 10 | `0.0478 s` | `0.0172 s` | `2.79×` |
| [`solution/JPEG/`](solution/JPEG) | 15 | 15 / 15 | `0.1922 s` | `0.0487 s` | `3.95×` |
| [`solution/LZ/`](solution/LZ) | 7 | 7 / 7 | `0.0814 s` | `0.0223 s` | `3.65×` |
| [`solution/MP3/`](solution/MP3) | 15 | 15 / 15 | `0.1084 s` | `0.0241 s` | `4.50×` |
| [`solution/Optimal_Parsing/`](solution/Optimal_Parsing) | 9 | 9 / 9 | `0.0644 s` | `0.0161 s` | `4.00×` |
| [`solution/Prediction/`](solution/Prediction) | 7 | 7 / 7 | `0.0532 s` | `0.0165 s` | `3.21×` |
| [`solution/RLE/`](solution/RLE) | 8 | 8 / 8 | `0.0490 s` | `0.0140 s` | `3.49×` |
| [`solution/Test_Diagnostics/`](solution/Test_Diagnostics) | 10 | 10 / 10 | `0.0410 s` | `0.0116 s` | `3.55×` |
| [`solution/Transform/`](solution/Transform) | 7 | 7 / 7 | `0.0810 s` | `0.0165 s` | `4.90×` |
| [`solution/Wavelet/`](solution/Wavelet) | 19 | 19 / 19 | `0.0484 s` | `0.0157 s` | `3.08×` |
| [`solution/Z_and_t-Tests/`](solution/Z_and_t-Tests) | 10 | 10 / 10 | `0.0259 s` | `0.0055 s` | `4.72×` |

### IEEE Technical Papers (230 Papers, 2 Pages Each)

*Author: **Gemini, AI made by Google** — Two-column IEEE conference papers (`IEEEtran`) covering background & motivation, formal mathematical proofs, and real-world applications.*

<details>
<summary><strong>ANS Series (6 Papers — <code>solution/ANS/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE01** | Easy | rANS State Encoding (Without Renormalization) | [XE01_IEEE.pdf](solution/ANS/XE01_IEEE.pdf) |
| **XE02** | Easy | rANS State Decoding (LIFO Without Renormalization) | [XE02_IEEE.pdf](solution/ANS/XE02_IEEE.pdf) |
| **XM01** | Medium | tANS (FSE) Table Spread and Bitstream Encoding | [XM01_IEEE.pdf](solution/ANS/XM01_IEEE.pdf) |
| **V08** | Hard | Streaming rANS Encoding (Asymmetric Numeral Systems) | [V08_IEEE.pdf](solution/ANS/V08_IEEE.pdf) |
| **V09** | Hard | Streaming rANS Decoding in O(N) | [V09_IEEE.pdf](solution/ANS/V09_IEEE.pdf) |
| **XH01** | Hard | 4-Way Parallel (SIMD-Interleaved) Streaming rANS Coding | [XH01_IEEE.pdf](solution/ANS/XH01_IEEE.pdf) |

</details>

<details>
<summary><strong>Arithmetic Series (6 Papers — <code>solution/Arithmetic/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE03** | Easy | Exact Rational Interval in Arithmetic Coding | [XE03_IEEE.pdf](solution/Arithmetic/XE03_IEEE.pdf) |
| **XE04** | Easy | Frequency Table Normalization for Arithmetic Coding | [XE04_IEEE.pdf](solution/Arithmetic/XE04_IEEE.pdf) |
| **XM02** | Medium | Adaptive Order-0 32-Bit Arithmetic Coding | [XM02_IEEE.pdf](solution/Arithmetic/XM02_IEEE.pdf) |
| **V05** | Hard | 32-Bit Integer Arithmetic Coding (E1/E2/E3) | [V05_IEEE.pdf](solution/Arithmetic/V05_IEEE.pdf) |
| **V06** | Hard | Decoding 32-Bit Arithmetic Coding | [V06_IEEE.pdf](solution/Arithmetic/V06_IEEE.pdf) |
| **XH02** | Hard | Context-Adaptive Binary Arithmetic Coding (Order-K CABAC Core) | [XH02_IEEE.pdf](solution/Arithmetic/XH02_IEEE.pdf) |

</details>

<details>
<summary><strong>BWT Series (8 Papers — <code>solution/BWT/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE05** | Easy | Cyclic BWT Matrix for Short Strings | [XE05_IEEE.pdf](solution/BWT/XE05_IEEE.pdf) |
| **XE06** | Easy | First Column (F) and LF Pointer Table | [XE06_IEEE.pdf](solution/BWT/XE06_IEEE.pdf) |
| **M11** | Medium | Burrows-Wheeler Transform (BWT) | [M11_IEEE.pdf](solution/BWT/M11_IEEE.pdf) |
| **M12** | Medium | Inverse BWT via LF-Mapping | [M12_IEEE.pdf](solution/BWT/M12_IEEE.pdf) |
| **XM03** | Medium | Bijective BWT (Duval Lyndon Factorization) | [XM03_IEEE.pdf](solution/BWT/XM03_IEEE.pdf) |
| **V03** | Hard | Fast BWT with Suffix Array — O(N log N) | [V03_IEEE.pdf](solution/BWT/V03_IEEE.pdf) |
| **V04** | Hard | FM-Index: Searching Directly in BWT-Compressed Text | [V04_IEEE.pdf](solution/BWT/V04_IEEE.pdf) |
| **XH03** | Hard | Pattern Matching Directly on RLE-Compressed BWT (RLBWT / FM-Index) | [XH03_IEEE.pdf](solution/BWT/XH03_IEEE.pdf) |

</details>

<details>
<summary><strong>Bit Coding Series (13 Papers — <code>solution/Bit_Coding/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E05** | Easy | ZigZag Encoding to Unsigned Integers | [E05_IEEE.pdf](solution/Bit_Coding/E05_IEEE.pdf) |
| **E06** | Easy | ZigZag Decoding Back to Signed Integers | [E06_IEEE.pdf](solution/Bit_Coding/E06_IEEE.pdf) |
| **E07** | Easy | Unary Coding of Small Values | [E07_IEEE.pdf](solution/Bit_Coding/E07_IEEE.pdf) |
| **E08** | Easy | Elias Gamma Encoding | [E08_IEEE.pdf](solution/Bit_Coding/E08_IEEE.pdf) |
| **E09** | Easy | Elias Gamma Decoding | [E09_IEEE.pdf](solution/Bit_Coding/E09_IEEE.pdf) |
| **E10** | Easy | Variable-Length Byte Encoding (LEB128) | [E10_IEEE.pdf](solution/Bit_Coding/E10_IEEE.pdf) |
| **E11** | Easy | Decoding an LEB128 Stream | [E11_IEEE.pdf](solution/Bit_Coding/E11_IEEE.pdf) |
| **E14** | Easy | Fixed-Width Bit Packing | [E14_IEEE.pdf](solution/Bit_Coding/E14_IEEE.pdf) |
| **M04** | Medium | Elias Delta Coding for Large Integers | [M04_IEEE.pdf](solution/Bit_Coding/M04_IEEE.pdf) |
| **M05** | Medium | Optimal Golomb-Rice Parameter | [M05_IEEE.pdf](solution/Bit_Coding/M05_IEEE.pdf) |
| **XM05** | Medium | Fibonacci Coding and Decoding (Zeckendorf) | [XM05_IEEE.pdf](solution/Bit_Coding/XM05_IEEE.pdf) |
| **XH05** | Hard | Elias-Fano Compressed Monotone Integer Sequence (Access & NextGEQ) | [XH05_IEEE.pdf](solution/Bit_Coding/XH05_IEEE.pdf) |
| **XH06** | Hard | Optimal Prefix Code with Unequal Bit Costs (Golin-Rote DP) | [XH06_IEEE.pdf](solution/Bit_Coding/XH06_IEEE.pdf) |

</details>

<details>
<summary><strong>DWT Series (18 Papers — <code>solution/DWT/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **FE04** | Easy | Inverse 1-Level Integer Haar DWT | [FE04_IEEE.pdf](solution/DWT/FE04_IEEE.pdf) |
| **FE08** | Easy | Hard and Soft Wavelet Thresholding (Denoising) | [FE08_IEEE.pdf](solution/DWT/FE08_IEEE.pdf) |
| **FE12** | Easy | Dyadic Subband Energy in a DWT Tree | [FE12_IEEE.pdf](solution/DWT/FE12_IEEE.pdf) |
| **FE17** | Easy | Zero-Tree Detector in 1D DWT | [FE17_IEEE.pdf](solution/DWT/FE17_IEEE.pdf) |
| **FE20** | Easy | Inverse 1-Level Le Gall 5/3 Integer Lifting | [FE20_IEEE.pdf](solution/DWT/FE20_IEEE.pdf) |
| **XE20** | Easy | DWT Pyramid Dimensions for Arbitrary 2D Images | [XE20_IEEE.pdf](solution/DWT/XE20_IEEE.pdf) |
| **FM04** | Medium | Multi-Level Lossless Le Gall 5/3 Integer DWT (Including Odd Lengths) | [FM04_IEEE.pdf](solution/DWT/FM04_IEEE.pdf) |
| **FM05** | Medium | Inverse Multi-Level Lossless Le Gall 5/3 Integer DWT | [FM05_IEEE.pdf](solution/DWT/FM05_IEEE.pdf) |
| **FM13** | Medium | Stationary Wavelet Transform (SWT / À Trous Shift-Invariant Haar) | [FM13_IEEE.pdf](solution/DWT/FM13_IEEE.pdf) |
| **FM17** | Medium | 2D Lossless Le Gall 5/3 Integer DWT (1 Level) | [FM17_IEEE.pdf](solution/DWT/FM17_IEEE.pdf) |
| **FM18** | Medium | Inverse 2D Lossless Le Gall 5/3 Integer DWT (1 Level) | [FM18_IEEE.pdf](solution/DWT/FM18_IEEE.pdf) |
| **XM20** | Medium | Quantized Dead-Zone 1D Le Gall 5/3 DWT and Reconstruction Error (SSE) | [XM20_IEEE.pdf](solution/DWT/XM20_IEEE.pdf) |
| **FH05** | Hard | Exact Q16 Fixed-Point CDF 9/7 4-Step Lifting (JPEG 2000) | [FH05_IEEE.pdf](solution/DWT/FH05_IEEE.pdf) |
| **FH10** | Hard | Arbitrary-Size (R x C) Multi-Level 2D Le Gall 5/3 DWT | [FH10_IEEE.pdf](solution/DWT/FH10_IEEE.pdf) |
| **FH12** | Hard | Inverse Arbitrary-Size (R x C) Multi-Level 2D Le Gall 5/3 DWT | [FH12_IEEE.pdf](solution/DWT/FH12_IEEE.pdf) |
| **FH16** | Hard | Optimal Bit Allocation for DWT Subbands (Rate-Distortion DP) | [FH16_IEEE.pdf](solution/DWT/FH16_IEEE.pdf) |
| **FH20** | Hard | 2D Haar Quadtree Wavelet Packet Best-Basis DP | [FH20_IEEE.pdf](solution/DWT/FH20_IEEE.pdf) |
| **XH20** | Hard | 100% Lossless Q16 Fixed-Point CDF 9/7 Lifting (Forward and Inverse) | [XH20_IEEE.pdf](solution/DWT/XH20_IEEE.pdf) |

</details>

<details>
<summary><strong>Dictionary Series (9 Papers — <code>solution/Dictionary/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E16** | Easy | First Step of Byte Pair Encoding (BPE) | [E16_IEEE.pdf](solution/Dictionary/E16_IEEE.pdf) |
| **XE14** | Easy | Greedy Longest-Match Dictionary Tokenization | [XE14_IEEE.pdf](solution/Dictionary/XE14_IEEE.pdf) |
| **M06** | Medium | LZW Dictionary Compression | [M06_IEEE.pdf](solution/Dictionary/M06_IEEE.pdf) |
| **M07** | Medium | LZW Decoding with the KwKwK Edge Case | [M07_IEEE.pdf](solution/Dictionary/M07_IEEE.pdf) |
| **M10** | Medium | LZ78 Dictionary Compression | [M10_IEEE.pdf](solution/Dictionary/M10_IEEE.pdf) |
| **XM12** | Medium | LZ78 Decoding to Original Text | [XM12_IEEE.pdf](solution/Dictionary/XM12_IEEE.pdf) |
| **V11** | Hard | Multi-Round Byte Pair Encoding (BPE) in O((N+K) log N) | [V11_IEEE.pdf](solution/Dictionary/V11_IEEE.pdf) |
| **V17** | Hard | Random Access in a Grammar-Compressed String (SLP) | [V17_IEEE.pdf](solution/Dictionary/V17_IEEE.pdf) |
| **XH11** | Hard | Re-Pair Grammar Compression (Recursive Pairing) | [XH11_IEEE.pdf](solution/Dictionary/XH11_IEEE.pdf) |

</details>

<details>
<summary><strong>Entropy Series (7 Papers — <code>solution/Entropy/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E19** | Easy | Compression Ratio and Savings | [E19_IEEE.pdf](solution/Entropy/E19_IEEE.pdf) |
| **XE08** | Easy | Exact Integer Information Cost (Ceiling Bit Length) | [XE08_IEEE.pdf](solution/Entropy/XE08_IEEE.pdf) |
| **M18** | Medium | Shannon Entropy and Theoretical Lower Bound | [M18_IEEE.pdf](solution/Entropy/M18_IEEE.pdf) |
| **XM06** | Medium | Conditional Order-1 Markov Entropy (Millibits) | [XM06_IEEE.pdf](solution/Entropy/XM06_IEEE.pdf) |
| **XM07** | Medium | Kullback-Leibler Divergence (Codebook Penalty in Millibits) | [XM07_IEEE.pdf](solution/Entropy/XM07_IEEE.pdf) |
| **V16** | Hard | PPM-C Order-K Context Model with Exclusion | [V16_IEEE.pdf](solution/Entropy/V16_IEEE.pdf) |
| **XH07** | Hard | Context Tree Weighting (CTW) Exact Code Length | [XH07_IEEE.pdf](solution/Entropy/XH07_IEEE.pdf) |

</details>

<details>
<summary><strong>FFT Series (18 Papers — <code>solution/FFT/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **FE02** | Easy | Bit-Reversal Permutation for Radix-2 FFT | [FE02_IEEE.pdf](solution/FFT/FE02_IEEE.pdf) |
| **FE06** | Easy | Minimal Power-of-Two Zero-Padding for Linear Convolution | [FE06_IEEE.pdf](solution/FFT/FE06_IEEE.pdf) |
| **FE09** | Easy | Direct Linear FIR Convolution | [FE09_IEEE.pdf](solution/FFT/FE09_IEEE.pdf) |
| **FE10** | Easy | Radix-2 FFT Butterfly Stage Scheduler | [FE10_IEEE.pdf](solution/FFT/FE10_IEEE.pdf) |
| **FE16** | Easy | Circular Time Shift and Autocorrelation | [FE16_IEEE.pdf](solution/FFT/FE16_IEEE.pdf) |
| **XE18** | Easy | Pointwise Complex Spectrum Multiplication (Integer) | [XE18_IEEE.pdf](solution/FFT/XE18_IEEE.pdf) |
| **FM01** | Medium | Fast Polynomial Multiplication via FFT/NTT | [FM01_IEEE.pdf](solution/FFT/FM01_IEEE.pdf) |
| **FM02** | Medium | Number Theoretic Transform (NTT & INTT) Modulo 998244353 | [FM02_IEEE.pdf](solution/FFT/FM02_IEEE.pdf) |
| **FM06** | Medium | Fast Circular Cross-Correlation (Time Delay via FFT) | [FM06_IEEE.pdf](solution/FFT/FM06_IEEE.pdf) |
| **FM08** | Medium | Fast Walsh-Hadamard Transform (FWHT) for XOR Convolution | [FM08_IEEE.pdf](solution/FFT/FM08_IEEE.pdf) |
| **FM14** | Medium | Wildcard (?) String Matching via FFT/NTT | [FM14_IEEE.pdf](solution/FFT/FM14_IEEE.pdf) |
| **XM18** | Medium | Circular Convolution Modulo 998244353 via NTT | [XM18_IEEE.pdf](solution/FFT/XM18_IEEE.pdf) |
| **FH04** | Hard | Polynomial Inverse Modulo x^N via Newton-Raphson + NTT | [FH04_IEEE.pdf](solution/FFT/FH04_IEEE.pdf) |
| **FH09** | Hard | Circular DNA Alignment (Maximum Matches via 4 FFTs/NTTs) | [FH09_IEEE.pdf](solution/FFT/FH09_IEEE.pdf) |
| **FH14** | Hard | Subset Convolution via Ranked Zeta/Möbius Transform | [FH14_IEEE.pdf](solution/FFT/FH14_IEEE.pdf) |
| **FH17** | Hard | Big Integer Multiplication (Up to 40,000 Digits) via FFT/NTT | [FH17_IEEE.pdf](solution/FFT/FH17_IEEE.pdf) |
| **FH19** | Hard | Online Convolution via CDQ Divide-and-Conquer + NTT | [FH19_IEEE.pdf](solution/FFT/FH19_IEEE.pdf) |
| **XH18** | Hard | Polynomial Division and Remainder Modulo 998244353 via NTT | [XH18_IEEE.pdf](solution/FFT/XH18_IEEE.pdf) |

</details>

<details>
<summary><strong>Fourier Series (18 Papers — <code>solution/Fourier/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **FE01** | Easy | DC Component, Total Energy, and Parseval AC Energy | [FE01_IEEE.pdf](solution/Fourier/FE01_IEEE.pdf) |
| **FE05** | Easy | Nyquist Frequency and Exact Folding (Aliasing) | [FE05_IEEE.pdf](solution/Fourier/FE05_IEEE.pdf) |
| **FE11** | Easy | Hermitian Symmetry for Real DFT Spectra | [FE11_IEEE.pdf](solution/Fourier/FE11_IEEE.pdf) |
| **FE14** | Easy | Dominant Frequency Bin via DFT | [FE14_IEEE.pdf](solution/Fourier/FE14_IEEE.pdf) |
| **FE18** | Easy | Goertzel Detector for a Single Frequency | [FE18_IEEE.pdf](solution/Fourier/FE18_IEEE.pdf) |
| **XE17** | Easy | Exact Spectral Centroid (Reduced Fraction) | [XE17_IEEE.pdf](solution/Fourier/XE17_IEEE.pdf) |
| **FM03** | Medium | Hann Window and Peak-to-Sidelobe Ratio (PSLR) | [FM03_IEEE.pdf](solution/Fourier/FM03_IEEE.pdf) |
| **FM09** | Medium | Short-Time Fourier Transform (STFT) Spectrogram Tracking | [FM09_IEEE.pdf](solution/Fourier/FM09_IEEE.pdf) |
| **FM12** | Medium | Ideal FFT Bandpass Filter on an Integer Signal | [FM12_IEEE.pdf](solution/Fourier/FM12_IEEE.pdf) |
| **FM16** | Medium | Fundamental Period (Pitch) via FFT Autocorrelation | [FM16_IEEE.pdf](solution/Fourier/FM16_IEEE.pdf) |
| **FM20** | Medium | Orthonormal 1D DCT-II — Top-K Frequency Indices | [FM20_IEEE.pdf](solution/Fourier/FM20_IEEE.pdf) |
| **XM17** | Medium | Orthonormal 1D DST-II — Top-K Frequency Indices | [XM17_IEEE.pdf](solution/Fourier/XM17_IEEE.pdf) |
| **FH01** | Hard | Bluestein's Arbitrary-Length FFT (Chirp Z-Transform) | [FH01_IEEE.pdf](solution/Fourier/FH01_IEEE.pdf) |
| **FH02** | Hard | 2D FFT Circular Image Shift (Image Registration) | [FH02_IEEE.pdf](solution/Fourier/FH02_IEEE.pdf) |
| **FH07** | Hard | Exact Spectral Circular Deconvolution via FFT | [FH07_IEEE.pdf](solution/Fourier/FH07_IEEE.pdf) |
| **FH11** | Hard | Blockwise 8 x 8 2D DCT-II and Zigzag AC Energy | [FH11_IEEE.pdf](solution/Fourier/FH11_IEEE.pdf) |
| **FH15** | Hard | Echo Detection via Real Power Cepstrum | [FH15_IEEE.pdf](solution/Fourier/FH15_IEEE.pdf) |
| **XH17** | Hard | Sub-Sample Circular Time Delay via Fourier Phase (0.01 Precision) | [XH17_IEEE.pdf](solution/Fourier/XH17_IEEE.pdf) |

</details>

<details>
<summary><strong>Huffman Series (10 Papers — <code>solution/Huffman/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE09** | Easy | Encoding and Bit Counting with a Given Prefix Codebook | [XE09_IEEE.pdf](solution/Huffman/XE09_IEEE.pdf) |
| **XE10** | Easy | Prefix-Free Validator for Binary Codebooks | [XE10_IEEE.pdf](solution/Huffman/XE10_IEEE.pdf) |
| **M01** | Medium | Optimal Huffman Total Bit Length | [M01_IEEE.pdf](solution/Huffman/M01_IEEE.pdf) |
| **M02** | Medium | Canonical Huffman Codes (RFC 1951) | [M02_IEEE.pdf](solution/Huffman/M02_IEEE.pdf) |
| **M03** | Medium | Prefix Code Decoding with a Binary Trie | [M03_IEEE.pdf](solution/Huffman/M03_IEEE.pdf) |
| **M17** | Medium | Kraft's Inequality and Exact Validation | [M17_IEEE.pdf](solution/Huffman/M17_IEEE.pdf) |
| **XM08** | Medium | RFC 1951 Canonical Huffman Decoder from Code Length Table | [XM08_IEEE.pdf](solution/Huffman/XM08_IEEE.pdf) |
| **V02** | Hard | Length-Limited Huffman Coding (Package-Merge) | [V02_IEEE.pdf](solution/Huffman/V02_IEEE.pdf) |
| **V19** | Hard | Optimal Alphabetic Prefix Code (Knuth DP) | [V19_IEEE.pdf](solution/Huffman/V19_IEEE.pdf) |
| **XH08** | Hard | Dynamic Adaptive Huffman Coding (FGK Algorithm) | [XH08_IEEE.pdf](solution/Huffman/XH08_IEEE.pdf) |

</details>

<details>
<summary><strong>Image Series (10 Papers — <code>solution/Image/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E15** | Easy | Bitplane Slicing of a Grayscale Image | [E15_IEEE.pdf](solution/Image/E15_IEEE.pdf) |
| **E20** | Easy | Zig-Zag Scan of an Image Block (JPEG Zig-Zag) | [E20_IEEE.pdf](solution/Image/E20_IEEE.pdf) |
| **XE07** | Easy | Binary Fax Scanline Coding (CCITT RLE Warm-up) | [XE07_IEEE.pdf](solution/Image/XE07_IEEE.pdf) |
| **M13** | Medium | PNG Paeth Predictor and Filter Cost | [M13_IEEE.pdf](solution/Image/M13_IEEE.pdf) |
| **M14** | Medium | JPEG-LS MED Predictor (Edge Detection) | [M14_IEEE.pdf](solution/Image/M14_IEEE.pdf) |
| **M19** | Medium | Quadtree Compression of a Binary Image | [M19_IEEE.pdf](solution/Image/M19_IEEE.pdf) |
| **XM04** | Medium | Lossless Color Transform (JPEG 2000 RCT) | [XM04_IEEE.pdf](solution/Image/XM04_IEEE.pdf) |
| **V14** | Hard | Rate-Distortion Optimal Quadtree (AV1/HEVC) | [V14_IEEE.pdf](solution/Image/V14_IEEE.pdf) |
| **V20** | Hard | Optimal Row-Wise PNG Filter Selection (DP) | [V20_IEEE.pdf](solution/Image/V20_IEEE.pdf) |
| **XH04** | Hard | Optimal 2D Rectangle Partitioning (BSP-Tree DP) | [XH04_IEEE.pdf](solution/Image/XH04_IEEE.pdf) |

</details>

<details>
<summary><strong>JPEG Series (15 Papers — <code>solution/JPEG/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **JE01** | Easy | JPEG Entropy Byte-Stuffing & Marker Resynchronization | [JE01_IEEE.pdf](solution/JPEG/JE01_IEEE.pdf) |
| **JE02** | Easy | JPEG Category & Ones'-Complement Amplitude Coding (SIZE / AMPLITUDE) | [JE02_IEEE.pdf](solution/JPEG/JE02_IEEE.pdf) |
| **JE03** | Easy | YCbCr 4:2:0 Chroma Subsampling & Exact Integer Upsampling Distortion | [JE03_IEEE.pdf](solution/JPEG/JE03_IEEE.pdf) |
| **JE04** | Easy | JPEG AC Run-Length Encoding (ZRL 15-Zero Splitting & EOB Pruning) | [JE04_IEEE.pdf](solution/JPEG/JE04_IEEE.pdf) |
| **JE05** | Easy | IJG Quality-Factor Quantization Scaling & Minimum Quality Search | [JE05_IEEE.pdf](solution/JPEG/JE05_IEEE.pdf) |
| **JM01** | Medium | Lossless DCT-Domain Dihedral (D4) Rotation & Flip Without IDCT | [JM01_IEEE.pdf](solution/JPEG/JM01_IEEE.pdf) |
| **JM02** | Medium | Progressive JPEG — Spectral Selection, Bitplane Refinement & EOBn Runs | [JM02_IEEE.pdf](solution/JPEG/JM02_IEEE.pdf) |
| **JM03** | Medium | Optimal JPEG Restart Interval (DRI) vs. Error Blast Radius | [JM03_IEEE.pdf](solution/JPEG/JM03_IEEE.pdf) |
| **JM04** | Medium | Forensic Double-JPEG Quantization Ghost Detector (Comb Support Matching) | [JM04_IEEE.pdf](solution/JPEG/JM04_IEEE.pdf) |
| **JM05** | Medium | Lossless 4:2:0 MCU Crop & Differential DC Chain Re-Encoding | [JM05_IEEE.pdf](solution/JPEG/JM05_IEEE.pdf) |
| **JH01** | Hard | MozJPEG Trellis-Coded Quantization (Rate-Distortion Viterbi DP) | [JH01_IEEE.pdf](solution/JPEG/JH01_IEEE.pdf) |
| **JH02** | Hard | Optimal Multi-Segment JPEG Huffman Table Partitioning (DHT vs. Entropy) | [JH02_IEEE.pdf](solution/JPEG/JH02_IEEE.pdf) |
| **JH03** | Hard | Optimal Custom JPEG Quantization Table Under a Strict Bit Budget | [JH03_IEEE.pdf](solution/JPEG/JH03_IEEE.pdf) |
| **JH04** | Hard | Direct DCT-Domain 2x2 Block Merging for Thumbnail Downscaling | [JH04_IEEE.pdf](solution/JPEG/JH04_IEEE.pdf) |
| **JH05** | Hard | Optimal Progressive JPEG AC Scan-Script Partitioning (EOBn Band-Split DP) | [JH05_IEEE.pdf](solution/JPEG/JH05_IEEE.pdf) |

</details>

<details>
<summary><strong>LZ Series (7 Papers — <code>solution/LZ/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE11** | Easy | Longest Earlier Match in an LZ Sliding Window | [XE11_IEEE.pdf](solution/LZ/XE11_IEEE.pdf) |
| **XE12** | Easy | LZSS Flag-Bit Packing (8 Tokens per Control Byte) | [XE12_IEEE.pdf](solution/LZ/XE12_IEEE.pdf) |
| **M08** | Medium | LZ77 Sliding Window Compression | [M08_IEEE.pdf](solution/LZ/M08_IEEE.pdf) |
| **M09** | Medium | LZ77 Decoding with Overlapping Copies | [M09_IEEE.pdf](solution/LZ/M09_IEEE.pdf) |
| **XM09** | Medium | LZ4 Block Decoder (Token + Overlapping Copies) | [XM09_IEEE.pdf](solution/LZ/XM09_IEEE.pdf) |
| **V18** | Hard | Random Access in an LZ77-Compressed Stream | [V18_IEEE.pdf](solution/LZ/V18_IEEE.pdf) |
| **XH09** | Hard | Longest Previous Factor (LPF) and Greedy LZ77 in O(N log N) | [XH09_IEEE.pdf](solution/LZ/XH09_IEEE.pdf) |

</details>

<details>
<summary><strong>MP3 Series (15 Papers — <code>solution/MP3/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **AE01** | Easy | MP3 Frame Header Bit-Field Parser, Sync-Chain Validator & CBR/VBR Inspector | [AE01_IEEE.pdf](solution/MP3/AE01_IEEE.pdf) |
| **AE02** | Easy | Zwicker 24-Band Bark Critical-Band Energy & Tonal Concentration | [AE02_IEEE.pdf](solution/MP3/AE02_IEEE.pdf) |
| **AE03** | Easy | Mid-Side (M/S) vs. Left-Right (L/R) Joint Stereo Mode Selector | [AE03_IEEE.pdf](solution/MP3/AE03_IEEE.pdf) |
| **AE04** | Easy | MP3 Non-Uniform Power-Law Quantizer (\|x\|^{3/4}) & Exact Thresholding | [AE04_IEEE.pdf](solution/MP3/AE04_IEEE.pdf) |
| **AE05** | Easy | MP3 3-Region MDCT Partitioning (big_values, count1 Quadruples, rzero) | [AE05_IEEE.pdf](solution/MP3/AE05_IEEE.pdf) |
| **AM01** | Medium | MDCT & Time-Domain Aliasing Cancellation (TDAC) Verification | [AM01_IEEE.pdf](solution/MP3/AM01_IEEE.pdf) |
| **AM02** | Medium | MP3 Hybrid Filterbank Alias-Reduction Givens Butterflies & Energy Conservation | [AM02_IEEE.pdf](solution/MP3/AM02_IEEE.pdf) |
| **AM03** | Medium | Psychoacoustic Simultaneous Masking & Schroeder Bark Spreading Threshold | [AM03_IEEE.pdf](solution/MP3/AM03_IEEE.pdf) |
| **AM04** | Medium | Causal MP3 Bit Reservoir Scheduling (main_data_begin Back-Pointers) | [AM04_IEEE.pdf](solution/MP3/AM04_IEEE.pdf) |
| **AM05** | Medium | MP3 4-State TDAC Window-Switching Automaton (Viterbi DP) | [AM05_IEEE.pdf](solution/MP3/AM05_IEEE.pdf) |
| **AH01** | Hard | Optimal MP3 big_values 3-Region Split and 32-Table Huffman Assignment | [AH01_IEEE.pdf](solution/MP3/AH01_IEEE.pdf) |
| **AH02** | Hard | MP3 Nested Dual-Loop Quantizer (Rate Control + Psychoacoustic Noise Shaping) | [AH02_IEEE.pdf](solution/MP3/AH02_IEEE.pdf) |
| **AH03** | Hard | Fast 32-Band MP3 PQMF Polyphase Analysis Filterbank via DCT-III | [AH03_IEEE.pdf](solution/MP3/AH03_IEEE.pdf) |
| **AH04** | Hard | Non-Causal Lookahead Optimal MP3 Bit-Reservoir Allocation (DP) | [AH04_IEEE.pdf](solution/MP3/AH04_IEEE.pdf) |
| **AH05** | Hard | Fast Power-of-Two MDCT via Length-N/4 Complex FFT (Duhamel–Mahieux–Petit) | [AH05_IEEE.pdf](solution/MP3/AH05_IEEE.pdf) |

</details>

<details>
<summary><strong>Optimal Parsing Series (9 Papers — <code>solution/Optimal_Parsing/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **XE13** | Easy | Optimal Mode Switching Between Fixed-Width and Unary Coding | [XE13_IEEE.pdf](solution/Optimal_Parsing/XE13_IEEE.pdf) |
| **XM10** | Medium | Optimal Frame-of-Reference (FOR) Block Bitpacking (DP) | [XM10_IEEE.pdf](solution/Optimal_Parsing/XM10_IEEE.pdf) |
| **XM11** | Medium | Minimum RLE Length with at Most K Edits (DP) | [XM11_IEEE.pdf](solution/Optimal_Parsing/XM11_IEEE.pdf) |
| **V01** | Hard | Optimal LZ77 Parsing with Dynamic Programming | [V01_IEEE.pdf](solution/Optimal_Parsing/V01_IEEE.pdf) |
| **V10** | Hard | Optimal RLE Compression with K Deletions | [V10_IEEE.pdf](solution/Optimal_Parsing/V10_IEEE.pdf) |
| **V12** | Hard | Optimal Block Splitting for Huffman + Header | [V12_IEEE.pdf](solution/Optimal_Parsing/V12_IEEE.pdf) |
| **V13** | Hard | Optimal Golomb-Rice Block Partitioning (FLAC) | [V13_IEEE.pdf](solution/Optimal_Parsing/V13_IEEE.pdf) |
| **V15** | Hard | Optimal LZSS Bit Cost and Token Minimization | [V15_IEEE.pdf](solution/Optimal_Parsing/V15_IEEE.pdf) |
| **XH10** | Hard | Optimal Piecewise Linear Compression with Error Bound (PLA / Swing Filter) | [XH10_IEEE.pdf](solution/Optimal_Parsing/XH10_IEEE.pdf) |

</details>

<details>
<summary><strong>Prediction Series (7 Papers — <code>solution/Prediction/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E03** | Easy | Delta Encoding of a Temperature Stream | [E03_IEEE.pdf](solution/Prediction/E03_IEEE.pdf) |
| **E04** | Easy | Reconstructing from Delta Codes | [E04_IEEE.pdf](solution/Prediction/E04_IEEE.pdf) |
| **E18** | Easy | Sequential XOR Compression (Gorilla) | [E18_IEEE.pdf](solution/Prediction/E18_IEEE.pdf) |
| **XM13** | Medium | FLAC Fixed Integer Predictors (Orders 0–4) | [XM13_IEEE.pdf](solution/Prediction/XM13_IEEE.pdf) |
| **XM14** | Medium | Yule-Walker AR(2) Integer-Quantized Predictor (Q10) | [XM14_IEEE.pdf](solution/Prediction/XM14_IEEE.pdf) |
| **XH12** | Hard | Adaptive Order-P LPC via Levinson-Durbin (Q10 & Prediction Gain) | [XH12_IEEE.pdf](solution/Prediction/XH12_IEEE.pdf) |
| **XH13** | Hard | CALIC GAP (Gradient-Adjusted Predictor) for 2D Images | [XH13_IEEE.pdf](solution/Prediction/XH13_IEEE.pdf) |

</details>

<details>
<summary><strong>RLE Series (8 Papers — <code>solution/RLE/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E01** | Easy | RLE Compression of Space Probe Data | [E01_IEEE.pdf](solution/RLE/E01_IEEE.pdf) |
| **E02** | Easy | Decoding RLE Telemetry | [E02_IEEE.pdf](solution/RLE/E02_IEEE.pdf) |
| **E17** | Easy | Zero-Run Compression | [E17_IEEE.pdf](solution/RLE/E17_IEEE.pdf) |
| **M16** | Medium | Hamming Distance Directly on RLE Strings | [M16_IEEE.pdf](solution/RLE/M16_IEEE.pdf) |
| **M20** | Medium | PackBits Byte Compression (TIFF) | [M20_IEEE.pdf](solution/RLE/M20_IEEE.pdf) |
| **XM15** | Medium | PackBits Decoding (TIFF / MacPaint) | [XM15_IEEE.pdf](solution/RLE/XM15_IEEE.pdf) |
| **XH14** | Hard | Exact Pattern Matching Directly on RLE Strings (Without Decompression) | [XH14_IEEE.pdf](solution/RLE/XH14_IEEE.pdf) |
| **XH15** | Hard | Longest Common Subsequence (LCS) Directly on RLE Strings | [XH15_IEEE.pdf](solution/RLE/XH15_IEEE.pdf) |

</details>

<details>
<summary><strong>Test Diagnostics Series (10 Papers — <code>solution/Test_Diagnostics/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **SE15** | Easy | When the Z-Test Fails at Small n: Naive Normal Z vs. Exact Student's t | [SE15_IEEE.pdf](solution/Test_Diagnostics/SE15_IEEE.pdf) |
| **SE16** | Easy | Simpson's Paradox Detector & Mantel–Haenszel Odds Ratio | [SE16_IEEE.pdf](solution/Test_Diagnostics/SE16_IEEE.pdf) |
| **SE17** | Easy | One Outlier Destroys Student's t While Mann–Whitney Stays Invariant | [SE17_IEEE.pdf](solution/Test_Diagnostics/SE17_IEEE.pdf) |
| **SM15** | Medium | The Behrens-Fisher Trap: Analytic Type-I Error Rate of Student's Pooled t-Test | [SM15_IEEE.pdf](solution/Test_Diagnostics/SM15_IEEE.pdf) |
| **SM16** | Medium | Multiple Testing & p-Hacking at Scale: FWER, Holm-Bonferroni & BH-FDR | [SM16_IEEE.pdf](solution/Test_Diagnostics/SM16_IEEE.pdf) |
| **SM17** | Medium | The AR(1) Time-Series Autocorrelation Trap: VIF, Bartlett n_eff & False Alarms | [SM17_IEEE.pdf](solution/Test_Diagnostics/SM17_IEEE.pdf) |
| **SH13** | Hard | Two-Stage "Levene-Then-t" Conditional Pre-Testing Trap vs. Always-Welch | [SH13_IEEE.pdf](solution/Test_Diagnostics/SH13_IEEE.pdf) |
| **SH14** | Hard | Pseudoreplication in Clustered Data: ICC, Kish DEFF & Cluster-Summary Welch | [SH14_IEEE.pdf](solution/Test_Diagnostics/SH14_IEEE.pdf) |
| **SH15** | Hard | Exact Two-Sample Permutation Test via Meet-in-the-Middle (N ≤ 36) | [SH15_IEEE.pdf](solution/Test_Diagnostics/SH15_IEEE.pdf) |
| **SH16** | Hard | Parametric vs. Non-Parametric Diagnostic Audit Engine | [SH16_IEEE.pdf](solution/Test_Diagnostics/SH16_IEEE.pdf) |

</details>

<details>
<summary><strong>Transform Series (7 Papers — <code>solution/Transform/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **E12** | Easy | Move-To-Front (MTF) Transform | [E12_IEEE.pdf](solution/Transform/E12_IEEE.pdf) |
| **E13** | Easy | Inverse Move-To-Front (MTF) | [E13_IEEE.pdf](solution/Transform/E13_IEEE.pdf) |
| **XE15** | Easy | Reflected Binary Gray Code (Encoding and Decoding) | [XE15_IEEE.pdf](solution/Transform/XE15_IEEE.pdf) |
| **XE16** | Easy | Byte-Shuffle Filter (Blosc / HDF5 Transposition) | [XE16_IEEE.pdf](solution/Transform/XE16_IEEE.pdf) |
| **XM16** | Medium | Bzip2 Bijective Zero-Run Coding (RUNA / RUNB) | [XM16_IEEE.pdf](solution/Transform/XM16_IEEE.pdf) |
| **V07** | Hard | Fenwick-Accelerated Move-To-Front for Large Alphabets | [V07_IEEE.pdf](solution/Transform/V07_IEEE.pdf) |
| **XH16** | Hard | Sequency-Ordered (Paley-Gray) Walsh-Hadamard Transform | [XH16_IEEE.pdf](solution/Transform/XH16_IEEE.pdf) |

</details>

<details>
<summary><strong>Wavelet Series (19 Papers — <code>solution/Wavelet/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **FE03** | Easy | 1-Level Lossless Integer Haar S-Transform | [FE03_IEEE.pdf](solution/Wavelet/FE03_IEEE.pdf) |
| **FE07** | Easy | Multi-Level Integer Haar S-Transform | [FE07_IEEE.pdf](solution/Wavelet/FE07_IEEE.pdf) |
| **FE13** | Easy | 1-Level Lossless Le Gall 5/3 Integer Lifting | [FE13_IEEE.pdf](solution/Wavelet/FE13_IEEE.pdf) |
| **FE15** | Easy | 1-Level 2D Integer Haar S-Transform | [FE15_IEEE.pdf](solution/Wavelet/FE15_IEEE.pdf) |
| **FE19** | Easy | Edge and Step Detector with Haar Details | [FE19_IEEE.pdf](solution/Wavelet/FE19_IEEE.pdf) |
| **XE19** | Easy | Wavelet Detail Sparsity Across Multiple Thresholds | [XE19_IEEE.pdf](solution/Wavelet/XE19_IEEE.pdf) |
| **FM07** | Medium | Multi-Level Orthogonal Daubechies-4 (db2) Periodic DWT | [FM07_IEEE.pdf](solution/Wavelet/FM07_IEEE.pdf) |
| **FM10** | Medium | Multi-Level Mallat 2D Integer Haar DWT | [FM10_IEEE.pdf](solution/Wavelet/FM10_IEEE.pdf) |
| **FM11** | Medium | Inverse Multi-Level Mallat 2D Integer Haar DWT | [FM11_IEEE.pdf](solution/Wavelet/FM11_IEEE.pdf) |
| **FM15** | Medium | Top-K Haar Coefficients and Exact Squared Reconstruction Error | [FM15_IEEE.pdf](solution/Wavelet/FM15_IEEE.pdf) |
| **FM19** | Medium | Multi-Scale Energy Concentration in DWT | [FM19_IEEE.pdf](solution/Wavelet/FM19_IEEE.pdf) |
| **M15** | Medium | 1D Integer Haar Wavelet Lifting | [M15_IEEE.pdf](solution/Wavelet/M15_IEEE.pdf) |
| **XM19** | Medium | Multi-Level Orthogonal Coiflet-1 (coif1) Periodic DWT | [XM19_IEEE.pdf](solution/Wavelet/XM19_IEEE.pdf) |
| **FH03** | Hard | 1D Haar Wavelet Packet Best-Basis (Coifman-Wickerhauser DP) | [FH03_IEEE.pdf](solution/Wavelet/FH03_IEEE.pdf) |
| **FH06** | Hard | 2D Separable Orthogonal Daubechies-4 (db2) Periodic DWT | [FH06_IEEE.pdf](solution/Wavelet/FH06_IEEE.pdf) |
| **FH08** | Hard | 2D Haar Bitplane Coding Under a Bit Budget (SPIHT/EZW Simulation) | [FH08_IEEE.pdf](solution/Wavelet/FH08_IEEE.pdf) |
| **FH13** | Hard | Continuous Morlet Wavelet Scalogram (CWT via FFT) | [FH13_IEEE.pdf](solution/Wavelet/FH13_IEEE.pdf) |
| **FH18** | Hard | Multi-Level Periodic Daubechies-6 (db3) DWT | [FH18_IEEE.pdf](solution/Wavelet/FH18_IEEE.pdf) |
| **XH19** | Hard | 2D Separable Orthogonal Daubechies-6 (db3) Periodic DWT | [XH19_IEEE.pdf](solution/Wavelet/XH19_IEEE.pdf) |

</details>

<details>
<summary><strong>Z & t-Tests Series (10 Papers — <code>solution/Z_and_t-Tests/</code>)</strong></summary>

| Code | Difficulty | Topic | IEEE Paper (2 pp.) |
| :--- | :--- | :--- | :--- |
| **SE01** | Easy | Z-Score Standardization, 68–95–99.7 Bands & Extreme-Value Outlier Detector | [SE01_IEEE.pdf](solution/Z_and_t-Tests/SE01_IEEE.pdf) |
| **SE02** | Easy | Standard Normal CDF Φ(z), Tail Probabilities & Z-Test Decision | [SE02_IEEE.pdf](solution/Z_and_t-Tests/SE02_IEEE.pdf) |
| **SE03** | Easy | One-Sample & Paired Student's t-Test with Cohen's d | [SE03_IEEE.pdf](solution/Z_and_t-Tests/SE03_IEEE.pdf) |
| **SE04** | Easy | Pooled Student's t vs. Welch's t & Welch–Satterthwaite Degrees of Freedom | [SE04_IEEE.pdf](solution/Z_and_t-Tests/SE04_IEEE.pdf) |
| **SM01** | Medium | Inverse Normal Quantiles, Statistical Power & Unbalanced Two-Sample Z-Test | [SM01_IEEE.pdf](solution/Z_and_t-Tests/SM01_IEEE.pdf) |
| **SM02** | Medium | Exact Student-t CDF via Incomplete Beta: Pooled vs. Welch t-Test & 95% CI | [SM02_IEEE.pdf](solution/Z_and_t-Tests/SM02_IEEE.pdf) |
| **SM03** | Medium | TOST Equivalence Testing (Two One-Sided Welch t-Tests) vs. NHST | [SM03_IEEE.pdf](solution/Z_and_t-Tests/SM03_IEEE.pdf) |
| **SH01** | Hard | Non-Central Student-t: Exact Power Analysis & Minimum Sample Size | [SH01_IEEE.pdf](solution/Z_and_t-Tests/SH01_IEEE.pdf) |
| **SH02** | Hard | Yuen's Trimmed t-Test & Winsorized Variance vs. Student-t & Welch-t | [SH02_IEEE.pdf](solution/Z_and_t-Tests/SH02_IEEE.pdf) |
| **SH03** | Hard | Group-Sequential Z-Test: Pocock, O'Brien-Fleming & Naive Peeking Inflation | [SH03_IEEE.pdf](solution/Z_and_t-Tests/SH03_IEEE.pdf) |

</details>

### Complete Runtime Table — All 230 Problems (10× Benchmark, in seconds)

| Category | Code | Difficulty | Problem | Python 3 Peak (s) | Rust Peak (s) | Speedup | Python 3 Total 16t (s) | Rust Total 16t (s) | Solutions |
| :--- | :--- | :--- | :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| ANS | **XE01** | Easy | rANS State Encoding (Without Renormalization) | `0.0510` | `0.0158` | `3.2×` | `0.627` | `0.217` | [PY](solution/ANS/XE01_solution.py) · [RS](solution/ANS/XE01_solution.rs) · [IEEE](solution/ANS/XE01_IEEE.pdf) |
| ANS | **XE02** | Easy | rANS State Decoding (LIFO Without Renormalization) | `0.0386` | `0.0166` | `2.3×` | `0.559` | `0.212` | [PY](solution/ANS/XE02_solution.py) · [RS](solution/ANS/XE02_solution.rs) · [IEEE](solution/ANS/XE02_IEEE.pdf) |
| ANS | **XM01** | Medium | tANS (FSE) Table Spread and Bitstream Encoding | `0.0374` | `0.0169` | `2.2×` | `0.555` | `0.228` | [PY](solution/ANS/XM01_solution.py) · [RS](solution/ANS/XM01_solution.rs) · [IEEE](solution/ANS/XM01_IEEE.pdf) |
| ANS | **V08** | Hard | Streaming rANS Encoding (Asymmetric Numeral Systems) | `0.0579` | `0.0158` | `3.7×` | `0.645` | `0.206` | [PY](solution/ANS/V08_solution.py) · [RS](solution/ANS/V08_solution.rs) · [IEEE](solution/ANS/V08_IEEE.pdf) |
| ANS | **V09** | Hard | Streaming rANS Decoding in O(N) | `0.0496` | `0.0138` | `3.6×` | `0.633` | `0.191` | [PY](solution/ANS/V09_solution.py) · [RS](solution/ANS/V09_solution.rs) · [IEEE](solution/ANS/V09_IEEE.pdf) |
| ANS | **XH01** | Hard | 4-Way Parallel (SIMD-Interleaved) Streaming rANS Coding | `0.0279` | `0.0174` | `1.6×` | `0.402` | `0.230` | [PY](solution/ANS/XH01_solution.py) · [RS](solution/ANS/XH01_solution.rs) · [IEEE](solution/ANS/XH01_IEEE.pdf) |
| Arithmetic | **XE03** | Easy | Exact Rational Interval in Arithmetic Coding | `0.0390` | `0.0154` | `2.5×` | `0.556` | `0.216` | [PY](solution/Arithmetic/XE03_solution.py) · [RS](solution/Arithmetic/XE03_solution.rs) · [IEEE](solution/Arithmetic/XE03_IEEE.pdf) |
| Arithmetic | **XE04** | Easy | Frequency Table Normalization for Arithmetic Coding | `0.0369` | `0.0166` | `2.2×` | `0.551` | `0.223` | [PY](solution/Arithmetic/XE04_solution.py) · [RS](solution/Arithmetic/XE04_solution.rs) · [IEEE](solution/Arithmetic/XE04_IEEE.pdf) |
| Arithmetic | **XM02** | Medium | Adaptive Order-0 32-Bit Arithmetic Coding | `0.0631` | `0.0148` | `4.3×` | `0.635` | `0.218` | [PY](solution/Arithmetic/XM02_solution.py) · [RS](solution/Arithmetic/XM02_solution.rs) · [IEEE](solution/Arithmetic/XM02_IEEE.pdf) |
| Arithmetic | **V05** | Hard | 32-Bit Integer Arithmetic Coding (E1/E2/E3) | `0.0971` | `0.0179` | `5.4×` | `0.817` | `0.221` | [PY](solution/Arithmetic/V05_solution.py) · [RS](solution/Arithmetic/V05_solution.rs) · [IEEE](solution/Arithmetic/V05_IEEE.pdf) |
| Arithmetic | **V06** | Hard | Decoding 32-Bit Arithmetic Coding | `0.1700` | `0.0166` | `10.2×` | `0.817` | `0.221` | [PY](solution/Arithmetic/V06_solution.py) · [RS](solution/Arithmetic/V06_solution.rs) · [IEEE](solution/Arithmetic/V06_IEEE.pdf) |
| Arithmetic | **XH02** | Hard | Context-Adaptive Binary Arithmetic Coding (Order-K CABAC Core) | `0.0275` | `0.0196` | `1.4×` | `0.408` | `0.258` | [PY](solution/Arithmetic/XH02_solution.py) · [RS](solution/Arithmetic/XH02_solution.rs) · [IEEE](solution/Arithmetic/XH02_IEEE.pdf) |
| BWT | **XE05** | Easy | Cyclic BWT Matrix for Short Strings | `0.0426` | `0.0168` | `2.5×` | `0.566` | `0.214` | [PY](solution/BWT/XE05_solution.py) · [RS](solution/BWT/XE05_solution.rs) · [IEEE](solution/BWT/XE05_IEEE.pdf) |
| BWT | **XE06** | Easy | First Column (F) and LF Pointer Table | `0.0390` | `0.0149` | `2.6×` | `0.570` | `0.208` | [PY](solution/BWT/XE06_solution.py) · [RS](solution/BWT/XE06_solution.rs) · [IEEE](solution/BWT/XE06_IEEE.pdf) |
| BWT | **M11** | Medium | Burrows-Wheeler Transform (BWT) | `0.0437` | `0.0187` | `2.3×` | `0.578` | `0.213` | [PY](solution/BWT/M11_solution.py) · [RS](solution/BWT/M11_solution.rs) · [IEEE](solution/BWT/M11_IEEE.pdf) |
| BWT | **M12** | Medium | Inverse BWT via LF-Mapping | `0.0754` | `0.0192` | `3.9×` | `0.643` | `0.234` | [PY](solution/BWT/M12_solution.py) · [RS](solution/BWT/M12_solution.rs) · [IEEE](solution/BWT/M12_IEEE.pdf) |
| BWT | **XM03** | Medium | Bijective BWT (Duval Lyndon Factorization) | `0.0404` | `0.0164` | `2.5×` | `0.562` | `0.215` | [PY](solution/BWT/XM03_solution.py) · [RS](solution/BWT/XM03_solution.rs) · [IEEE](solution/BWT/XM03_IEEE.pdf) |
| BWT | **V03** | Hard | Fast BWT with Suffix Array — O(N log N) | `0.1610` | `0.0223` | `7.2×` | `1.134` | `0.244` | [PY](solution/BWT/V03_solution.py) · [RS](solution/BWT/V03_solution.rs) · [IEEE](solution/BWT/V03_IEEE.pdf) |
| BWT | **V04** | Hard | FM-Index: Searching Directly in BWT-Compressed Text | `0.0722` | `0.0164` | `4.4×` | `0.734` | `0.219` | [PY](solution/BWT/V04_solution.py) · [RS](solution/BWT/V04_solution.rs) · [IEEE](solution/BWT/V04_IEEE.pdf) |
| BWT | **XH03** | Hard | Pattern Matching Directly on RLE-Compressed BWT (RLBWT / FM-Index) | `0.0356` | `0.0278` | `1.3×` | `0.449` | `0.285` | [PY](solution/BWT/XH03_solution.py) · [RS](solution/BWT/XH03_solution.rs) · [IEEE](solution/BWT/XH03_IEEE.pdf) |
| Bit Coding | **E05** | Easy | ZigZag Encoding to Unsigned Integers | `0.0815` | `0.0262` | `3.1×` | `0.659` | `0.238` | [PY](solution/Bit_Coding/E05_solution.py) · [RS](solution/Bit_Coding/E05_solution.rs) · [IEEE](solution/Bit_Coding/E05_IEEE.pdf) |
| Bit Coding | **E06** | Easy | ZigZag Decoding Back to Signed Integers | `0.0949` | `0.0268` | `3.5×` | `0.766` | `0.252` | [PY](solution/Bit_Coding/E06_solution.py) · [RS](solution/Bit_Coding/E06_solution.rs) · [IEEE](solution/Bit_Coding/E06_IEEE.pdf) |
| Bit Coding | **E07** | Easy | Unary Coding of Small Values | `0.0480` | `0.0155` | `3.1×` | `0.639` | `0.215` | [PY](solution/Bit_Coding/E07_solution.py) · [RS](solution/Bit_Coding/E07_solution.rs) · [IEEE](solution/Bit_Coding/E07_IEEE.pdf) |
| Bit Coding | **E08** | Easy | Elias Gamma Encoding | `0.0446` | `0.0167` | `2.7×` | `0.598` | `0.217` | [PY](solution/Bit_Coding/E08_solution.py) · [RS](solution/Bit_Coding/E08_solution.rs) · [IEEE](solution/Bit_Coding/E08_IEEE.pdf) |
| Bit Coding | **E09** | Easy | Elias Gamma Decoding | `0.0425` | `0.0158` | `2.7×` | `0.585` | `0.221` | [PY](solution/Bit_Coding/E09_solution.py) · [RS](solution/Bit_Coding/E09_solution.rs) · [IEEE](solution/Bit_Coding/E09_IEEE.pdf) |
| Bit Coding | **E10** | Easy | Variable-Length Byte Encoding (LEB128) | `0.0683` | `0.0163` | `4.2×` | `0.627` | `0.213` | [PY](solution/Bit_Coding/E10_solution.py) · [RS](solution/Bit_Coding/E10_solution.rs) · [IEEE](solution/Bit_Coding/E10_IEEE.pdf) |
| Bit Coding | **E11** | Easy | Decoding an LEB128 Stream | `0.0728` | `0.0250` | `2.9×` | `0.717` | `0.223` | [PY](solution/Bit_Coding/E11_solution.py) · [RS](solution/Bit_Coding/E11_solution.rs) · [IEEE](solution/Bit_Coding/E11_IEEE.pdf) |
| Bit Coding | **E14** | Easy | Fixed-Width Bit Packing | `0.0541` | `0.0177` | `3.1×` | `0.631` | `0.230` | [PY](solution/Bit_Coding/E14_solution.py) · [RS](solution/Bit_Coding/E14_solution.rs) · [IEEE](solution/Bit_Coding/E14_IEEE.pdf) |
| Bit Coding | **M04** | Medium | Elias Delta Coding for Large Integers | `0.0434` | `0.0154` | `2.8×` | `0.594` | `0.220` | [PY](solution/Bit_Coding/M04_solution.py) · [RS](solution/Bit_Coding/M04_solution.rs) · [IEEE](solution/Bit_Coding/M04_IEEE.pdf) |
| Bit Coding | **M05** | Medium | Optimal Golomb-Rice Parameter | `0.0504` | `0.0163` | `3.1×` | `0.648` | `0.219` | [PY](solution/Bit_Coding/M05_solution.py) · [RS](solution/Bit_Coding/M05_solution.rs) · [IEEE](solution/Bit_Coding/M05_IEEE.pdf) |
| Bit Coding | **XM05** | Medium | Fibonacci Coding and Decoding (Zeckendorf) | `0.0420` | `0.0153` | `2.7×` | `0.580` | `0.208` | [PY](solution/Bit_Coding/XM05_solution.py) · [RS](solution/Bit_Coding/XM05_solution.rs) · [IEEE](solution/Bit_Coding/XM05_IEEE.pdf) |
| Bit Coding | **XH05** | Hard | Elias-Fano Compressed Monotone Integer Sequence (Access & NextGEQ) | `0.0373` | `0.0206` | `1.8×` | `0.429` | `0.269` | [PY](solution/Bit_Coding/XH05_solution.py) · [RS](solution/Bit_Coding/XH05_solution.rs) · [IEEE](solution/Bit_Coding/XH05_IEEE.pdf) |
| Bit Coding | **XH06** | Hard | Optimal Prefix Code with Unequal Bit Costs (Golin-Rote DP) | `0.0296` | `0.0184` | `1.6×` | `0.444` | `0.253` | [PY](solution/Bit_Coding/XH06_solution.py) · [RS](solution/Bit_Coding/XH06_solution.rs) · [IEEE](solution/Bit_Coding/XH06_IEEE.pdf) |
| DWT | **FE04** | Easy | Inverse 1-Level Integer Haar DWT | `0.0450` | `0.0158` | `2.9×` | `0.609` | `0.208` | [PY](solution/DWT/FE04_solution.py) · [RS](solution/DWT/FE04_solution.rs) · [IEEE](solution/DWT/FE04_IEEE.pdf) |
| DWT | **FE08** | Easy | Hard and Soft Wavelet Thresholding (Denoising) | `0.0454` | `0.0149` | `3.0×` | `0.576` | `0.214` | [PY](solution/DWT/FE08_solution.py) · [RS](solution/DWT/FE08_solution.rs) · [IEEE](solution/DWT/FE08_IEEE.pdf) |
| DWT | **FE12** | Easy | Dyadic Subband Energy in a DWT Tree | `0.0487` | `0.0140` | `3.5×` | `0.623` | `0.210` | [PY](solution/DWT/FE12_solution.py) · [RS](solution/DWT/FE12_solution.rs) · [IEEE](solution/DWT/FE12_IEEE.pdf) |
| DWT | **FE17** | Easy | Zero-Tree Detector in 1D DWT | `0.0376` | `0.0144` | `2.6×` | `0.555` | `0.206` | [PY](solution/DWT/FE17_solution.py) · [RS](solution/DWT/FE17_solution.rs) · [IEEE](solution/DWT/FE17_IEEE.pdf) |
| DWT | **FE20** | Easy | Inverse 1-Level Le Gall 5/3 Integer Lifting | `0.0468` | `0.0160` | `2.9×` | `0.582` | `0.214` | [PY](solution/DWT/FE20_solution.py) · [RS](solution/DWT/FE20_solution.rs) · [IEEE](solution/DWT/FE20_IEEE.pdf) |
| DWT | **XE20** | Easy | DWT Pyramid Dimensions for Arbitrary 2D Images | `0.0481` | `0.0180` | `2.7×` | `0.575` | `0.239` | [PY](solution/DWT/XE20_solution.py) · [RS](solution/DWT/XE20_solution.rs) · [IEEE](solution/DWT/XE20_IEEE.pdf) |
| DWT | **FM04** | Medium | Multi-Level Lossless Le Gall 5/3 Integer DWT (Including Odd Lengths) | `0.0459` | `0.0162` | `2.8×` | `0.622` | `0.223` | [PY](solution/DWT/FM04_solution.py) · [RS](solution/DWT/FM04_solution.rs) · [IEEE](solution/DWT/FM04_IEEE.pdf) |
| DWT | **FM05** | Medium | Inverse Multi-Level Lossless Le Gall 5/3 Integer DWT | `0.0497` | `0.0149` | `3.3×` | `0.652` | `0.200` | [PY](solution/DWT/FM05_solution.py) · [RS](solution/DWT/FM05_solution.rs) · [IEEE](solution/DWT/FM05_IEEE.pdf) |
| DWT | **FM13** | Medium | Stationary Wavelet Transform (SWT / À Trous Shift-Invariant Haar) | `0.0447` | `0.0174` | `2.6×` | `0.599` | `0.216` | [PY](solution/DWT/FM13_solution.py) · [RS](solution/DWT/FM13_solution.rs) · [IEEE](solution/DWT/FM13_IEEE.pdf) |
| DWT | **FM17** | Medium | 2D Lossless Le Gall 5/3 Integer DWT (1 Level) | `0.0462` | `0.0158` | `2.9×` | `0.634` | `0.222` | [PY](solution/DWT/FM17_solution.py) · [RS](solution/DWT/FM17_solution.rs) · [IEEE](solution/DWT/FM17_IEEE.pdf) |
| DWT | **FM18** | Medium | Inverse 2D Lossless Le Gall 5/3 Integer DWT (1 Level) | `0.0485` | `0.0151` | `3.2×` | `0.611` | `0.217` | [PY](solution/DWT/FM18_solution.py) · [RS](solution/DWT/FM18_solution.rs) · [IEEE](solution/DWT/FM18_IEEE.pdf) |
| DWT | **XM20** | Medium | Quantized Dead-Zone 1D Le Gall 5/3 DWT and Reconstruction Error (SSE) | `0.0351` | `0.0158` | `2.2×` | `0.437` | `0.212` | [PY](solution/DWT/XM20_solution.py) · [RS](solution/DWT/XM20_solution.rs) · [IEEE](solution/DWT/XM20_IEEE.pdf) |
| DWT | **FH05** | Hard | Exact Q16 Fixed-Point CDF 9/7 4-Step Lifting (JPEG 2000) | `0.0524` | `0.0155` | `3.4×` | `0.580` | `0.218` | [PY](solution/DWT/FH05_solution.py) · [RS](solution/DWT/FH05_solution.rs) · [IEEE](solution/DWT/FH05_IEEE.pdf) |
| DWT | **FH10** | Hard | Arbitrary-Size (R x C) Multi-Level 2D Le Gall 5/3 DWT | `0.0474` | `0.0162` | `2.9×` | `0.609` | `0.218` | [PY](solution/DWT/FH10_solution.py) · [RS](solution/DWT/FH10_solution.rs) · [IEEE](solution/DWT/FH10_IEEE.pdf) |
| DWT | **FH12** | Hard | Inverse Arbitrary-Size (R x C) Multi-Level 2D Le Gall 5/3 DWT | `0.0538` | `0.0136` | `3.9×` | `0.659` | `0.194` | [PY](solution/DWT/FH12_solution.py) · [RS](solution/DWT/FH12_solution.rs) · [IEEE](solution/DWT/FH12_IEEE.pdf) |
| DWT | **FH16** | Hard | Optimal Bit Allocation for DWT Subbands (Rate-Distortion DP) | `0.1227` | `0.0168` | `7.3×` | `0.783` | `0.219` | [PY](solution/DWT/FH16_solution.py) · [RS](solution/DWT/FH16_solution.rs) · [IEEE](solution/DWT/FH16_IEEE.pdf) |
| DWT | **FH20** | Hard | 2D Haar Quadtree Wavelet Packet Best-Basis DP | `0.0409` | `0.0170` | `2.4×` | `0.571` | `0.221` | [PY](solution/DWT/FH20_solution.py) · [RS](solution/DWT/FH20_solution.rs) · [IEEE](solution/DWT/FH20_IEEE.pdf) |
| DWT | **XH20** | Hard | 100% Lossless Q16 Fixed-Point CDF 9/7 Lifting (Forward and Inverse) | `0.0322` | `0.0071` | `4.6×` | `0.444` | `0.105` | [PY](solution/DWT/XH20_solution.py) · [RS](solution/DWT/XH20_solution.rs) · [IEEE](solution/DWT/XH20_IEEE.pdf) |
| Dictionary | **E16** | Easy | First Step of Byte Pair Encoding (BPE) | `0.0551` | `0.0154` | `3.6×` | `0.637` | `0.205` | [PY](solution/Dictionary/E16_solution.py) · [RS](solution/Dictionary/E16_solution.rs) · [IEEE](solution/Dictionary/E16_IEEE.pdf) |
| Dictionary | **XE14** | Easy | Greedy Longest-Match Dictionary Tokenization | `0.0379` | `0.0153` | `2.5×` | `0.548` | `0.208` | [PY](solution/Dictionary/XE14_solution.py) · [RS](solution/Dictionary/XE14_solution.rs) · [IEEE](solution/Dictionary/XE14_IEEE.pdf) |
| Dictionary | **M06** | Medium | LZW Dictionary Compression | `0.0432` | `0.0158` | `2.7×` | `0.608` | `0.222` | [PY](solution/Dictionary/M06_solution.py) · [RS](solution/Dictionary/M06_solution.rs) · [IEEE](solution/Dictionary/M06_IEEE.pdf) |
| Dictionary | **M07** | Medium | LZW Decoding with the KwKwK Edge Case | `0.0441` | `0.0125` | `3.5×` | `0.578` | `0.187` | [PY](solution/Dictionary/M07_solution.py) · [RS](solution/Dictionary/M07_solution.rs) · [IEEE](solution/Dictionary/M07_IEEE.pdf) |
| Dictionary | **M10** | Medium | LZ78 Dictionary Compression | `0.0548` | `0.0161` | `3.4×` | `0.601` | `0.232` | [PY](solution/Dictionary/M10_solution.py) · [RS](solution/Dictionary/M10_solution.rs) · [IEEE](solution/Dictionary/M10_IEEE.pdf) |
| Dictionary | **XM12** | Medium | LZ78 Decoding to Original Text | `0.0425` | `0.0139` | `3.1×` | `0.559` | `0.203` | [PY](solution/Dictionary/XM12_solution.py) · [RS](solution/Dictionary/XM12_solution.rs) · [IEEE](solution/Dictionary/XM12_IEEE.pdf) |
| Dictionary | **V11** | Hard | Multi-Round Byte Pair Encoding (BPE) in O((N+K) log N) | `0.1326` | `0.0289` | `4.6×` | `0.886` | `0.268` | [PY](solution/Dictionary/V11_solution.py) · [RS](solution/Dictionary/V11_solution.rs) · [IEEE](solution/Dictionary/V11_IEEE.pdf) |
| Dictionary | **V17** | Hard | Random Access in a Grammar-Compressed String (SLP) | `0.2759` | `0.0270` | `10.2×` | `1.332` | `0.264` | [PY](solution/Dictionary/V17_solution.py) · [RS](solution/Dictionary/V17_solution.rs) · [IEEE](solution/Dictionary/V17_IEEE.pdf) |
| Dictionary | **XH11** | Hard | Re-Pair Grammar Compression (Recursive Pairing) | `0.0454` | `0.0168` | `2.7×` | `0.538` | `0.240` | [PY](solution/Dictionary/XH11_solution.py) · [RS](solution/Dictionary/XH11_solution.rs) · [IEEE](solution/Dictionary/XH11_IEEE.pdf) |
| Entropy | **E19** | Easy | Compression Ratio and Savings | `0.0764` | `0.0192` | `4.0×` | `0.654` | `0.218` | [PY](solution/Entropy/E19_solution.py) · [RS](solution/Entropy/E19_solution.rs) · [IEEE](solution/Entropy/E19_IEEE.pdf) |
| Entropy | **XE08** | Easy | Exact Integer Information Cost (Ceiling Bit Length) | `0.0406` | `0.0157` | `2.6×` | `0.569` | `0.215` | [PY](solution/Entropy/XE08_solution.py) · [RS](solution/Entropy/XE08_solution.rs) · [IEEE](solution/Entropy/XE08_IEEE.pdf) |
| Entropy | **M18** | Medium | Shannon Entropy and Theoretical Lower Bound | `0.0415` | `0.0168` | `2.5×` | `0.564` | `0.224` | [PY](solution/Entropy/M18_solution.py) · [RS](solution/Entropy/M18_solution.rs) · [IEEE](solution/Entropy/M18_IEEE.pdf) |
| Entropy | **XM06** | Medium | Conditional Order-1 Markov Entropy (Millibits) | `0.0412` | `0.0152` | `2.7×` | `0.607` | `0.205` | [PY](solution/Entropy/XM06_solution.py) · [RS](solution/Entropy/XM06_solution.rs) · [IEEE](solution/Entropy/XM06_IEEE.pdf) |
| Entropy | **XM07** | Medium | Kullback-Leibler Divergence (Codebook Penalty in Millibits) | `0.0347` | `0.0145` | `2.4×` | `0.538` | `0.204` | [PY](solution/Entropy/XM07_solution.py) · [RS](solution/Entropy/XM07_solution.rs) · [IEEE](solution/Entropy/XM07_IEEE.pdf) |
| Entropy | **V16** | Hard | PPM-C Order-K Context Model with Exclusion | `0.0448` | `0.0166` | `2.7×` | `0.621` | `0.223` | [PY](solution/Entropy/V16_solution.py) · [RS](solution/Entropy/V16_solution.rs) · [IEEE](solution/Entropy/V16_IEEE.pdf) |
| Entropy | **XH07** | Hard | Context Tree Weighting (CTW) Exact Code Length | `0.0266` | `0.0199` | `1.3×` | `0.405` | `0.276` | [PY](solution/Entropy/XH07_solution.py) · [RS](solution/Entropy/XH07_solution.rs) · [IEEE](solution/Entropy/XH07_IEEE.pdf) |
| FFT | **FE02** | Easy | Bit-Reversal Permutation for Radix-2 FFT | `0.0463` | `0.0159` | `2.9×` | `0.576` | `0.209` | [PY](solution/FFT/FE02_solution.py) · [RS](solution/FFT/FE02_solution.rs) · [IEEE](solution/FFT/FE02_IEEE.pdf) |
| FFT | **FE06** | Easy | Minimal Power-of-Two Zero-Padding for Linear Convolution | `0.0433` | `0.0171` | `2.5×` | `0.583` | `0.224` | [PY](solution/FFT/FE06_solution.py) · [RS](solution/FFT/FE06_solution.rs) · [IEEE](solution/FFT/FE06_IEEE.pdf) |
| FFT | **FE09** | Easy | Direct Linear FIR Convolution | `0.0391` | `0.0159` | `2.5×` | `0.570` | `0.223` | [PY](solution/FFT/FE09_solution.py) · [RS](solution/FFT/FE09_solution.rs) · [IEEE](solution/FFT/FE09_IEEE.pdf) |
| FFT | **FE10** | Easy | Radix-2 FFT Butterfly Stage Scheduler | `0.0428` | `0.0148` | `2.9×` | `0.567` | `0.201` | [PY](solution/FFT/FE10_solution.py) · [RS](solution/FFT/FE10_solution.rs) · [IEEE](solution/FFT/FE10_IEEE.pdf) |
| FFT | **FE16** | Easy | Circular Time Shift and Autocorrelation | `0.0469` | `0.0151` | `3.1×` | `0.619` | `0.210` | [PY](solution/FFT/FE16_solution.py) · [RS](solution/FFT/FE16_solution.rs) · [IEEE](solution/FFT/FE16_IEEE.pdf) |
| FFT | **XE18** | Easy | Pointwise Complex Spectrum Multiplication (Integer) | `0.0388` | `0.0159` | `2.4×` | `0.575` | `0.219` | [PY](solution/FFT/XE18_solution.py) · [RS](solution/FFT/XE18_solution.rs) · [IEEE](solution/FFT/XE18_IEEE.pdf) |
| FFT | **FM01** | Medium | Fast Polynomial Multiplication via FFT/NTT | `0.0923` | `0.0211` | `4.4×` | `0.704` | `0.232` | [PY](solution/FFT/FM01_solution.py) · [RS](solution/FFT/FM01_solution.rs) · [IEEE](solution/FFT/FM01_IEEE.pdf) |
| FFT | **FM02** | Medium | Number Theoretic Transform (NTT & INTT) Modulo 998244353 | `0.1222` | `0.0175` | `7.0×` | `0.755` | `0.228` | [PY](solution/FFT/FM02_solution.py) · [RS](solution/FFT/FM02_solution.rs) · [IEEE](solution/FFT/FM02_IEEE.pdf) |
| FFT | **FM06** | Medium | Fast Circular Cross-Correlation (Time Delay via FFT) | `0.0972` | `0.0148` | `6.6×` | `0.690` | `0.212` | [PY](solution/FFT/FM06_solution.py) · [RS](solution/FFT/FM06_solution.rs) · [IEEE](solution/FFT/FM06_IEEE.pdf) |
| FFT | **FM08** | Medium | Fast Walsh-Hadamard Transform (FWHT) for XOR Convolution | `0.1461` | `0.0164` | `8.9×` | `0.910` | `0.210` | [PY](solution/FFT/FM08_solution.py) · [RS](solution/FFT/FM08_solution.rs) · [IEEE](solution/FFT/FM08_IEEE.pdf) |
| FFT | **FM14** | Medium | Wildcard (?) String Matching via FFT/NTT | `0.0442` | `0.0153` | `2.9×` | `0.610` | `0.207` | [PY](solution/FFT/FM14_solution.py) · [RS](solution/FFT/FM14_solution.rs) · [IEEE](solution/FFT/FM14_IEEE.pdf) |
| FFT | **XM18** | Medium | Circular Convolution Modulo 998244353 via NTT | `0.1673` | `0.0200` | `8.4×` | `0.661` | `0.230` | [PY](solution/FFT/XM18_solution.py) · [RS](solution/FFT/XM18_solution.rs) · [IEEE](solution/FFT/XM18_IEEE.pdf) |
| FFT | **FH04** | Hard | Polynomial Inverse Modulo x^N via Newton-Raphson + NTT | `0.1726` | `0.0195` | `8.8×` | `0.983` | `0.229` | [PY](solution/FFT/FH04_solution.py) · [RS](solution/FFT/FH04_solution.rs) · [IEEE](solution/FFT/FH04_IEEE.pdf) |
| FFT | **FH09** | Hard | Circular DNA Alignment (Maximum Matches via 4 FFTs/NTTs) | `0.1240` | `0.0208` | `6.0×` | `0.958` | `0.232` | [PY](solution/FFT/FH09_solution.py) · [RS](solution/FFT/FH09_solution.rs) · [IEEE](solution/FFT/FH09_IEEE.pdf) |
| FFT | **FH14** | Hard | Subset Convolution via Ranked Zeta/Möbius Transform | `0.1997` | `0.0323` | `6.2×` | `2.704` | `0.227` | [PY](solution/FFT/FH14_solution.py) · [RS](solution/FFT/FH14_solution.rs) · [IEEE](solution/FFT/FH14_IEEE.pdf) |
| FFT | **FH17** | Hard | Big Integer Multiplication (Up to 40,000 Digits) via FFT/NTT | `0.0540` | `0.0196` | `2.7×` | `0.714` | `0.245` | [PY](solution/FFT/FH17_solution.py) · [RS](solution/FFT/FH17_solution.rs) · [IEEE](solution/FFT/FH17_IEEE.pdf) |
| FFT | **FH19** | Hard | Online Convolution via CDQ Divide-and-Conquer + NTT | `0.2017` | `0.0175` | `11.5×` | `1.125` | `0.226` | [PY](solution/FFT/FH19_solution.py) · [RS](solution/FFT/FH19_solution.rs) · [IEEE](solution/FFT/FH19_IEEE.pdf) |
| FFT | **XH18** | Hard | Polynomial Division and Remainder Modulo 998244353 via NTT | `0.1467` | `0.0107` | `13.6×` | `0.752` | `0.116` | [PY](solution/FFT/XH18_solution.py) · [RS](solution/FFT/XH18_solution.rs) · [IEEE](solution/FFT/XH18_IEEE.pdf) |
| Fourier | **FE01** | Easy | DC Component, Total Energy, and Parseval AC Energy | `0.0432` | `0.0149` | `2.9×` | `0.619` | `0.213` | [PY](solution/Fourier/FE01_solution.py) · [RS](solution/Fourier/FE01_solution.rs) · [IEEE](solution/Fourier/FE01_IEEE.pdf) |
| Fourier | **FE05** | Easy | Nyquist Frequency and Exact Folding (Aliasing) | `0.0446` | `0.0165` | `2.7×` | `0.593` | `0.220` | [PY](solution/Fourier/FE05_solution.py) · [RS](solution/Fourier/FE05_solution.rs) · [IEEE](solution/Fourier/FE05_IEEE.pdf) |
| Fourier | **FE11** | Easy | Hermitian Symmetry for Real DFT Spectra | `0.0367` | `0.0152` | `2.4×` | `0.555` | `0.213` | [PY](solution/Fourier/FE11_solution.py) · [RS](solution/Fourier/FE11_solution.rs) · [IEEE](solution/Fourier/FE11_IEEE.pdf) |
| Fourier | **FE14** | Easy | Dominant Frequency Bin via DFT | `0.0450` | `0.0147` | `3.1×` | `0.608` | `0.216` | [PY](solution/Fourier/FE14_solution.py) · [RS](solution/Fourier/FE14_solution.rs) · [IEEE](solution/Fourier/FE14_IEEE.pdf) |
| Fourier | **FE18** | Easy | Goertzel Detector for a Single Frequency | `0.0366` | `0.0155` | `2.4×` | `0.545` | `0.213` | [PY](solution/Fourier/FE18_solution.py) · [RS](solution/Fourier/FE18_solution.rs) · [IEEE](solution/Fourier/FE18_IEEE.pdf) |
| Fourier | **XE17** | Easy | Exact Spectral Centroid (Reduced Fraction) | `0.0408` | `0.0149` | `2.7×` | `0.571` | `0.205` | [PY](solution/Fourier/XE17_solution.py) · [RS](solution/Fourier/XE17_solution.rs) · [IEEE](solution/Fourier/XE17_IEEE.pdf) |
| Fourier | **FM03** | Medium | Hann Window and Peak-to-Sidelobe Ratio (PSLR) | `0.0483` | `0.0160` | `3.0×` | `0.618` | `0.211` | [PY](solution/Fourier/FM03_solution.py) · [RS](solution/Fourier/FM03_solution.rs) · [IEEE](solution/Fourier/FM03_IEEE.pdf) |
| Fourier | **FM09** | Medium | Short-Time Fourier Transform (STFT) Spectrogram Tracking | `0.0515` | `0.0163` | `3.2×` | `0.631` | `0.221` | [PY](solution/Fourier/FM09_solution.py) · [RS](solution/Fourier/FM09_solution.rs) · [IEEE](solution/Fourier/FM09_IEEE.pdf) |
| Fourier | **FM12** | Medium | Ideal FFT Bandpass Filter on an Integer Signal | `0.0520` | `0.0156` | `3.3×` | `0.691` | `0.217` | [PY](solution/Fourier/FM12_solution.py) · [RS](solution/Fourier/FM12_solution.rs) · [IEEE](solution/Fourier/FM12_IEEE.pdf) |
| Fourier | **FM16** | Medium | Fundamental Period (Pitch) via FFT Autocorrelation | `0.0917` | `0.0159` | `5.8×` | `0.669` | `0.221` | [PY](solution/Fourier/FM16_solution.py) · [RS](solution/Fourier/FM16_solution.rs) · [IEEE](solution/Fourier/FM16_IEEE.pdf) |
| Fourier | **FM20** | Medium | Orthonormal 1D DCT-II — Top-K Frequency Indices | `0.0490` | `0.0169` | `2.9×` | `0.652` | `0.223` | [PY](solution/Fourier/FM20_solution.py) · [RS](solution/Fourier/FM20_solution.rs) · [IEEE](solution/Fourier/FM20_IEEE.pdf) |
| Fourier | **XM17** | Medium | Orthonormal 1D DST-II — Top-K Frequency Indices | `0.0304` | `0.0154` | `2.0×` | `0.438` | `0.206` | [PY](solution/Fourier/XM17_solution.py) · [RS](solution/Fourier/XM17_solution.rs) · [IEEE](solution/Fourier/XM17_IEEE.pdf) |
| Fourier | **FH01** | Hard | Bluestein's Arbitrary-Length FFT (Chirp Z-Transform) | `0.1310` | `0.0186` | `7.0×` | `0.776` | `0.232` | [PY](solution/Fourier/FH01_solution.py) · [RS](solution/Fourier/FH01_solution.rs) · [IEEE](solution/Fourier/FH01_IEEE.pdf) |
| Fourier | **FH02** | Hard | 2D FFT Circular Image Shift (Image Registration) | `0.0666` | `0.0166` | `4.0×` | `0.644` | `0.217` | [PY](solution/Fourier/FH02_solution.py) · [RS](solution/Fourier/FH02_solution.rs) · [IEEE](solution/Fourier/FH02_IEEE.pdf) |
| Fourier | **FH07** | Hard | Exact Spectral Circular Deconvolution via FFT | `0.0480` | `0.0159` | `3.0×` | `0.608` | `0.212` | [PY](solution/Fourier/FH07_solution.py) · [RS](solution/Fourier/FH07_solution.rs) · [IEEE](solution/Fourier/FH07_IEEE.pdf) |
| Fourier | **FH11** | Hard | Blockwise 8 x 8 2D DCT-II and Zigzag AC Energy | `0.0462` | `0.0152` | `3.0×` | `0.606` | `0.214` | [PY](solution/Fourier/FH11_solution.py) · [RS](solution/Fourier/FH11_solution.rs) · [IEEE](solution/Fourier/FH11_IEEE.pdf) |
| Fourier | **FH15** | Hard | Echo Detection via Real Power Cepstrum | `0.0456` | `0.0152` | `3.0×` | `0.634` | `0.216` | [PY](solution/Fourier/FH15_solution.py) · [RS](solution/Fourier/FH15_solution.rs) · [IEEE](solution/Fourier/FH15_IEEE.pdf) |
| Fourier | **XH17** | Hard | Sub-Sample Circular Time Delay via Fourier Phase (0.01 Precision) | `0.0346` | `0.0073` | `4.8×` | `0.459` | `0.106` | [PY](solution/Fourier/XH17_solution.py) · [RS](solution/Fourier/XH17_solution.rs) · [IEEE](solution/Fourier/XH17_IEEE.pdf) |
| Huffman | **XE09** | Easy | Encoding and Bit Counting with a Given Prefix Codebook | `0.0432` | `0.0154` | `2.8×` | `0.619` | `0.220` | [PY](solution/Huffman/XE09_solution.py) · [RS](solution/Huffman/XE09_solution.rs) · [IEEE](solution/Huffman/XE09_IEEE.pdf) |
| Huffman | **XE10** | Easy | Prefix-Free Validator for Binary Codebooks | `0.0421` | `0.0181` | `2.3×` | `0.562` | `0.220` | [PY](solution/Huffman/XE10_solution.py) · [RS](solution/Huffman/XE10_solution.rs) · [IEEE](solution/Huffman/XE10_IEEE.pdf) |
| Huffman | **M01** | Medium | Optimal Huffman Total Bit Length | `0.0976` | `0.0188` | `5.2×` | `0.758` | `0.225` | [PY](solution/Huffman/M01_solution.py) · [RS](solution/Huffman/M01_solution.rs) · [IEEE](solution/Huffman/M01_IEEE.pdf) |
| Huffman | **M02** | Medium | Canonical Huffman Codes (RFC 1951) | `0.0441` | `0.0173` | `2.5×` | `0.578` | `0.221` | [PY](solution/Huffman/M02_solution.py) · [RS](solution/Huffman/M02_solution.rs) · [IEEE](solution/Huffman/M02_IEEE.pdf) |
| Huffman | **M03** | Medium | Prefix Code Decoding with a Binary Trie | `0.0441` | `0.0161` | `2.7×` | `0.601` | `0.214` | [PY](solution/Huffman/M03_solution.py) · [RS](solution/Huffman/M03_solution.rs) · [IEEE](solution/Huffman/M03_IEEE.pdf) |
| Huffman | **M17** | Medium | Kraft's Inequality and Exact Validation | `0.0441` | `0.0155` | `2.8×` | `0.582` | `0.194` | [PY](solution/Huffman/M17_solution.py) · [RS](solution/Huffman/M17_solution.rs) · [IEEE](solution/Huffman/M17_IEEE.pdf) |
| Huffman | **XM08** | Medium | RFC 1951 Canonical Huffman Decoder from Code Length Table | `0.0547` | `0.0151` | `3.6×` | `0.601` | `0.212` | [PY](solution/Huffman/XM08_solution.py) · [RS](solution/Huffman/XM08_solution.rs) · [IEEE](solution/Huffman/XM08_IEEE.pdf) |
| Huffman | **V02** | Hard | Length-Limited Huffman Coding (Package-Merge) | `0.0417` | `0.0142` | `2.9×` | `0.573` | `0.200` | [PY](solution/Huffman/V02_solution.py) · [RS](solution/Huffman/V02_solution.rs) · [IEEE](solution/Huffman/V02_IEEE.pdf) |
| Huffman | **V19** | Hard | Optimal Alphabetic Prefix Code (Knuth DP) | `0.0465` | `0.0153` | `3.0×` | `0.614` | `0.217` | [PY](solution/Huffman/V19_solution.py) · [RS](solution/Huffman/V19_solution.rs) · [IEEE](solution/Huffman/V19_IEEE.pdf) |
| Huffman | **XH08** | Hard | Dynamic Adaptive Huffman Coding (FGK Algorithm) | `0.0272` | `0.0225` | `1.2×` | `0.410` | `0.286` | [PY](solution/Huffman/XH08_solution.py) · [RS](solution/Huffman/XH08_solution.rs) · [IEEE](solution/Huffman/XH08_IEEE.pdf) |
| Image | **E15** | Easy | Bitplane Slicing of a Grayscale Image | `0.0517` | `0.0162` | `3.2×` | `0.617` | `0.214` | [PY](solution/Image/E15_solution.py) · [RS](solution/Image/E15_solution.rs) · [IEEE](solution/Image/E15_IEEE.pdf) |
| Image | **E20** | Easy | Zig-Zag Scan of an Image Block (JPEG Zig-Zag) | `0.0461` | `0.0189` | `2.4×` | `0.648` | `0.228` | [PY](solution/Image/E20_solution.py) · [RS](solution/Image/E20_solution.rs) · [IEEE](solution/Image/E20_IEEE.pdf) |
| Image | **XE07** | Easy | Binary Fax Scanline Coding (CCITT RLE Warm-up) | `0.0398` | `0.0148` | `2.7×` | `0.562` | `0.205` | [PY](solution/Image/XE07_solution.py) · [RS](solution/Image/XE07_solution.rs) · [IEEE](solution/Image/XE07_IEEE.pdf) |
| Image | **M13** | Medium | PNG Paeth Predictor and Filter Cost | `0.0501` | `0.0180` | `2.8×` | `0.600` | `0.236` | [PY](solution/Image/M13_solution.py) · [RS](solution/Image/M13_solution.rs) · [IEEE](solution/Image/M13_IEEE.pdf) |
| Image | **M14** | Medium | JPEG-LS MED Predictor (Edge Detection) | `0.0494` | `0.0157` | `3.1×` | `0.594` | `0.209` | [PY](solution/Image/M14_solution.py) · [RS](solution/Image/M14_solution.rs) · [IEEE](solution/Image/M14_IEEE.pdf) |
| Image | **M19** | Medium | Quadtree Compression of a Binary Image | `0.0432` | `0.0163` | `2.6×` | `0.566` | `0.224` | [PY](solution/Image/M19_solution.py) · [RS](solution/Image/M19_solution.rs) · [IEEE](solution/Image/M19_IEEE.pdf) |
| Image | **XM04** | Medium | Lossless Color Transform (JPEG 2000 RCT) | `0.0428` | `0.0158` | `2.7×` | `0.570` | `0.216` | [PY](solution/Image/XM04_solution.py) · [RS](solution/Image/XM04_solution.rs) · [IEEE](solution/Image/XM04_IEEE.pdf) |
| Image | **V14** | Hard | Rate-Distortion Optimal Quadtree (AV1/HEVC) | `0.0409` | `0.0171` | `2.4×` | `0.583` | `0.202` | [PY](solution/Image/V14_solution.py) · [RS](solution/Image/V14_solution.rs) · [IEEE](solution/Image/V14_IEEE.pdf) |
| Image | **V20** | Hard | Optimal Row-Wise PNG Filter Selection (DP) | `0.0700` | `0.0161` | `4.4×` | `0.639` | `0.214` | [PY](solution/Image/V20_solution.py) · [RS](solution/Image/V20_solution.rs) · [IEEE](solution/Image/V20_IEEE.pdf) |
| Image | **XH04** | Hard | Optimal 2D Rectangle Partitioning (BSP-Tree DP) | `0.0439` | `0.0226` | `1.9×` | `0.451` | `0.274` | [PY](solution/Image/XH04_solution.py) · [RS](solution/Image/XH04_solution.rs) · [IEEE](solution/Image/XH04_IEEE.pdf) |
| JPEG | **JE01** | Easy | JPEG Entropy Byte-Stuffing & Marker Resynchronization | `0.0540` | `0.0152` | `3.6×` | `0.748` | `0.177` | [PY](solution/JPEG/JE01_solution.py) · [RS](solution/JPEG/JE01_solution.rs) · [IEEE](solution/JPEG/JE01_IEEE.pdf) |
| JPEG | **JE02** | Easy | JPEG Category & Ones'-Complement Amplitude Coding (SIZE / AMPLITUDE) | `0.0660` | `0.0145` | `4.5×` | `0.746` | `0.157` | [PY](solution/JPEG/JE02_solution.py) · [RS](solution/JPEG/JE02_solution.rs) · [IEEE](solution/JPEG/JE02_IEEE.pdf) |
| JPEG | **JE03** | Easy | YCbCr 4:2:0 Chroma Subsampling & Exact Integer Upsampling Distortion | `0.0669` | `0.0216` | `3.1×` | `0.712` | `0.256` | [PY](solution/JPEG/JE03_solution.py) · [RS](solution/JPEG/JE03_solution.rs) · [IEEE](solution/JPEG/JE03_IEEE.pdf) |
| JPEG | **JE04** | Easy | JPEG AC Run-Length Encoding (ZRL 15-Zero Splitting & EOB Pruning) | `0.0889` | `0.0597` | `1.5×` | `0.829` | `0.330` | [PY](solution/JPEG/JE04_solution.py) · [RS](solution/JPEG/JE04_solution.rs) · [IEEE](solution/JPEG/JE04_IEEE.pdf) |
| JPEG | **JE05** | Easy | IJG Quality-Factor Quantization Scaling & Minimum Quality Search | `0.0817` | `0.0273` | `3.0×` | `1.180` | `0.375` | [PY](solution/JPEG/JE05_solution.py) · [RS](solution/JPEG/JE05_solution.rs) · [IEEE](solution/JPEG/JE05_IEEE.pdf) |
| JPEG | **JM01** | Medium | Lossless DCT-Domain Dihedral (D4) Rotation & Flip Without IDCT | `0.0994` | `0.0210` | `4.7×` | `1.159` | `0.268` | [PY](solution/JPEG/JM01_solution.py) · [RS](solution/JPEG/JM01_solution.rs) · [IEEE](solution/JPEG/JM01_IEEE.pdf) |
| JPEG | **JM02** | Medium | Progressive JPEG — Spectral Selection, Bitplane Refinement & EOBn Runs | `0.4008` | `0.0909` | `4.4×` | `3.639` | `0.849` | [PY](solution/JPEG/JM02_solution.py) · [RS](solution/JPEG/JM02_solution.rs) · [IEEE](solution/JPEG/JM02_IEEE.pdf) |
| JPEG | **JM03** | Medium | Optimal JPEG Restart Interval (DRI) vs. Error Blast Radius | `0.5165` | `0.0537` | `9.6×` | `2.994` | `0.690` | [PY](solution/JPEG/JM03_solution.py) · [RS](solution/JPEG/JM03_solution.rs) · [IEEE](solution/JPEG/JM03_IEEE.pdf) |
| JPEG | **JM04** | Medium | Forensic Double-JPEG Quantization Ghost Detector (Comb Support Matching) | `0.1617` | `0.0337` | `4.8×` | `2.112` | `0.454` | [PY](solution/JPEG/JM04_solution.py) · [RS](solution/JPEG/JM04_solution.rs) · [IEEE](solution/JPEG/JM04_IEEE.pdf) |
| JPEG | **JM05** | Medium | Lossless 4:2:0 MCU Crop & Differential DC Chain Re-Encoding | `0.1140` | `0.0357` | `3.2×` | `1.515` | `0.426` | [PY](solution/JPEG/JM05_solution.py) · [RS](solution/JPEG/JM05_solution.rs) · [IEEE](solution/JPEG/JM05_IEEE.pdf) |
| JPEG | **JH01** | Hard | MozJPEG Trellis-Coded Quantization (Rate-Distortion Viterbi DP) | `0.2781` | `0.1126` | `2.5×` | `2.802` | `1.173` | [PY](solution/JPEG/JH01_solution.py) · [RS](solution/JPEG/JH01_solution.rs) · [IEEE](solution/JPEG/JH01_IEEE.pdf) |
| JPEG | **JH02** | Hard | Optimal Multi-Segment JPEG Huffman Table Partitioning (DHT vs. Entropy) | `0.2421` | `0.0290` | `8.4×` | `2.632` | `0.300` | [PY](solution/JPEG/JH02_solution.py) · [RS](solution/JPEG/JH02_solution.rs) · [IEEE](solution/JPEG/JH02_IEEE.pdf) |
| JPEG | **JH03** | Hard | Optimal Custom JPEG Quantization Table Under a Strict Bit Budget | `0.2698` | `0.1181` | `2.3×` | `1.826` | `0.935` | [PY](solution/JPEG/JH03_solution.py) · [RS](solution/JPEG/JH03_solution.rs) · [IEEE](solution/JPEG/JH03_IEEE.pdf) |
| JPEG | **JH04** | Hard | Direct DCT-Domain 2x2 Block Merging for Thumbnail Downscaling | `0.3438` | `0.0724` | `4.7×` | `3.463` | `0.655` | [PY](solution/JPEG/JH04_solution.py) · [RS](solution/JPEG/JH04_solution.rs) · [IEEE](solution/JPEG/JH04_IEEE.pdf) |
| JPEG | **JH05** | Hard | Optimal Progressive JPEG AC Scan-Script Partitioning (EOBn Band-Split DP) | `0.0990` | `0.0253` | `3.9×` | `1.089` | `0.229` | [PY](solution/JPEG/JH05_solution.py) · [RS](solution/JPEG/JH05_solution.rs) · [IEEE](solution/JPEG/JH05_IEEE.pdf) |
| LZ | **XE11** | Easy | Longest Earlier Match in an LZ Sliding Window | `0.0395` | `0.0150` | `2.6×` | `0.561` | `0.214` | [PY](solution/LZ/XE11_solution.py) · [RS](solution/LZ/XE11_solution.rs) · [IEEE](solution/LZ/XE11_IEEE.pdf) |
| LZ | **XE12** | Easy | LZSS Flag-Bit Packing (8 Tokens per Control Byte) | `0.0369` | `0.0167` | `2.2×` | `0.558` | `0.226` | [PY](solution/LZ/XE12_solution.py) · [RS](solution/LZ/XE12_solution.rs) · [IEEE](solution/LZ/XE12_IEEE.pdf) |
| LZ | **M08** | Medium | LZ77 Sliding Window Compression | `0.0424` | `0.0168` | `2.5×` | `0.592` | `0.212` | [PY](solution/LZ/M08_solution.py) · [RS](solution/LZ/M08_solution.rs) · [IEEE](solution/LZ/M08_IEEE.pdf) |
| LZ | **M09** | Medium | LZ77 Decoding with Overlapping Copies | `0.0432` | `0.0151` | `2.9×` | `0.577` | `0.218` | [PY](solution/LZ/M09_solution.py) · [RS](solution/LZ/M09_solution.rs) · [IEEE](solution/LZ/M09_IEEE.pdf) |
| LZ | **XM09** | Medium | LZ4 Block Decoder (Token + Overlapping Copies) | `0.0440` | `0.0157` | `2.8×` | `0.557` | `0.213` | [PY](solution/LZ/XM09_solution.py) · [RS](solution/LZ/XM09_solution.rs) · [IEEE](solution/LZ/XM09_IEEE.pdf) |
| LZ | **V18** | Hard | Random Access in an LZ77-Compressed Stream | `0.3033` | `0.0459` | `6.6×` | `1.316` | `0.288` | [PY](solution/LZ/V18_solution.py) · [RS](solution/LZ/V18_solution.rs) · [IEEE](solution/LZ/V18_IEEE.pdf) |
| LZ | **XH09** | Hard | Longest Previous Factor (LPF) and Greedy LZ77 in O(N log N) | `0.0606` | `0.0313` | `1.9×` | `0.519` | `0.311` | [PY](solution/LZ/XH09_solution.py) · [RS](solution/LZ/XH09_solution.rs) · [IEEE](solution/LZ/XH09_IEEE.pdf) |
| MP3 | **AE01** | Easy | MP3 Frame Header Bit-Field Parser, Sync-Chain Validator & CBR/VBR Inspector | `0.0591` | `0.0167` | `3.5×` | `0.869` | `0.202` | [PY](solution/MP3/AE01_solution.py) · [RS](solution/MP3/AE01_solution.rs) · [IEEE](solution/MP3/AE01_IEEE.pdf) |
| MP3 | **AE02** | Easy | Zwicker 24-Band Bark Critical-Band Energy & Tonal Concentration | `0.0612` | `0.0141` | `4.3×` | `0.909` | `0.213` | [PY](solution/MP3/AE02_solution.py) · [RS](solution/MP3/AE02_solution.rs) · [IEEE](solution/MP3/AE02_IEEE.pdf) |
| MP3 | **AE03** | Easy | Mid-Side (M/S) vs. Left-Right (L/R) Joint Stereo Mode Selector | `0.0891` | `0.0152` | `5.9×` | `0.843` | `0.180` | [PY](solution/MP3/AE03_solution.py) · [RS](solution/MP3/AE03_solution.rs) · [IEEE](solution/MP3/AE03_IEEE.pdf) |
| MP3 | **AE04** | Easy | MP3 Non-Uniform Power-Law Quantizer (\|x\|^{3/4}) & Exact Thresholding | `0.1061` | `0.0180` | `5.9×` | `0.963` | `0.255` | [PY](solution/MP3/AE04_solution.py) · [RS](solution/MP3/AE04_solution.rs) · [IEEE](solution/MP3/AE04_IEEE.pdf) |
| MP3 | **AE05** | Easy | MP3 3-Region MDCT Partitioning (big_values, count1 Quadruples, rzero) | `0.0732` | `0.0163` | `4.5×` | `0.890` | `0.191` | [PY](solution/MP3/AE05_solution.py) · [RS](solution/MP3/AE05_solution.rs) · [IEEE](solution/MP3/AE05_IEEE.pdf) |
| MP3 | **AM01** | Medium | MDCT & Time-Domain Aliasing Cancellation (TDAC) Verification | `0.0547` | `0.0128` | `4.3×` | `0.784` | `0.184` | [PY](solution/MP3/AM01_solution.py) · [RS](solution/MP3/AM01_solution.rs) · [IEEE](solution/MP3/AM01_IEEE.pdf) |
| MP3 | **AM02** | Medium | MP3 Hybrid Filterbank Alias-Reduction Givens Butterflies & Energy Conservation | `0.0566` | `0.0133` | `4.2×` | `0.765` | `0.186` | [PY](solution/MP3/AM02_solution.py) · [RS](solution/MP3/AM02_solution.rs) · [IEEE](solution/MP3/AM02_IEEE.pdf) |
| MP3 | **AM03** | Medium | Psychoacoustic Simultaneous Masking & Schroeder Bark Spreading Threshold | `0.0712` | `0.0153` | `4.6×` | `0.768` | `0.193` | [PY](solution/MP3/AM03_solution.py) · [RS](solution/MP3/AM03_solution.rs) · [IEEE](solution/MP3/AM03_IEEE.pdf) |
| MP3 | **AM04** | Medium | Causal MP3 Bit Reservoir Scheduling (main_data_begin Back-Pointers) | `0.2915` | `0.0290` | `10.0×` | `1.656` | `0.385` | [PY](solution/MP3/AM04_solution.py) · [RS](solution/MP3/AM04_solution.rs) · [IEEE](solution/MP3/AM04_IEEE.pdf) |
| MP3 | **AM05** | Medium | MP3 4-State TDAC Window-Switching Automaton (Viterbi DP) | `0.1566` | `0.0475` | `3.3×` | `1.323` | `0.438` | [PY](solution/MP3/AM05_solution.py) · [RS](solution/MP3/AM05_solution.rs) · [IEEE](solution/MP3/AM05_IEEE.pdf) |
| MP3 | **AH01** | Hard | Optimal MP3 big_values 3-Region Split and 32-Table Huffman Assignment | `0.1079` | `0.0237` | `4.6×` | `1.190` | `0.320` | [PY](solution/MP3/AH01_solution.py) · [RS](solution/MP3/AH01_solution.rs) · [IEEE](solution/MP3/AH01_IEEE.pdf) |
| MP3 | **AH02** | Hard | MP3 Nested Dual-Loop Quantizer (Rate Control + Psychoacoustic Noise Shaping) | `0.0828` | `0.0235` | `3.5×` | `1.171` | `0.313` | [PY](solution/MP3/AH02_solution.py) · [RS](solution/MP3/AH02_solution.rs) · [IEEE](solution/MP3/AH02_IEEE.pdf) |
| MP3 | **AH03** | Hard | Fast 32-Band MP3 PQMF Polyphase Analysis Filterbank via DCT-III | `0.1321` | `0.0255` | `5.2×` | `1.233` | `0.330` | [PY](solution/MP3/AH03_solution.py) · [RS](solution/MP3/AH03_solution.rs) · [IEEE](solution/MP3/AH03_IEEE.pdf) |
| MP3 | **AH04** | Hard | Non-Causal Lookahead Optimal MP3 Bit-Reservoir Allocation (DP) | `0.1582` | `0.0725` | `2.2×` | `1.417` | `0.669` | [PY](solution/MP3/AH04_solution.py) · [RS](solution/MP3/AH04_solution.rs) · [IEEE](solution/MP3/AH04_IEEE.pdf) |
| MP3 | **AH05** | Hard | Fast Power-of-Two MDCT via Length-N/4 Complex FFT (Duhamel–Mahieux–Petit) | `0.1259` | `0.0179` | `7.0×` | `1.358` | `0.274` | [PY](solution/MP3/AH05_solution.py) · [RS](solution/MP3/AH05_solution.rs) · [IEEE](solution/MP3/AH05_IEEE.pdf) |
| Optimal Parsing | **XE13** | Easy | Optimal Mode Switching Between Fixed-Width and Unary Coding | `0.0435` | `0.0156` | `2.8×` | `0.567` | `0.216` | [PY](solution/Optimal_Parsing/XE13_solution.py) · [RS](solution/Optimal_Parsing/XE13_solution.rs) · [IEEE](solution/Optimal_Parsing/XE13_IEEE.pdf) |
| Optimal Parsing | **XM10** | Medium | Optimal Frame-of-Reference (FOR) Block Bitpacking (DP) | `0.0630` | `0.0164` | `3.9×` | `0.686` | `0.217` | [PY](solution/Optimal_Parsing/XM10_solution.py) · [RS](solution/Optimal_Parsing/XM10_solution.rs) · [IEEE](solution/Optimal_Parsing/XM10_IEEE.pdf) |
| Optimal Parsing | **XM11** | Medium | Minimum RLE Length with at Most K Edits (DP) | `0.0631` | `0.0150` | `4.2×` | `0.582` | `0.207` | [PY](solution/Optimal_Parsing/XM11_solution.py) · [RS](solution/Optimal_Parsing/XM11_solution.rs) · [IEEE](solution/Optimal_Parsing/XM11_IEEE.pdf) |
| Optimal Parsing | **V01** | Hard | Optimal LZ77 Parsing with Dynamic Programming | `0.0417` | `0.0173` | `2.4×` | `0.571` | `0.232` | [PY](solution/Optimal_Parsing/V01_solution.py) · [RS](solution/Optimal_Parsing/V01_solution.rs) · [IEEE](solution/Optimal_Parsing/V01_IEEE.pdf) |
| Optimal Parsing | **V10** | Hard | Optimal RLE Compression with K Deletions | `0.0518` | `0.0158` | `3.3×` | `0.633` | `0.222` | [PY](solution/Optimal_Parsing/V10_solution.py) · [RS](solution/Optimal_Parsing/V10_solution.rs) · [IEEE](solution/Optimal_Parsing/V10_IEEE.pdf) |
| Optimal Parsing | **V12** | Hard | Optimal Block Splitting for Huffman + Header | `0.0571` | `0.0162` | `3.5×` | `0.653` | `0.222` | [PY](solution/Optimal_Parsing/V12_solution.py) · [RS](solution/Optimal_Parsing/V12_solution.rs) · [IEEE](solution/Optimal_Parsing/V12_IEEE.pdf) |
| Optimal Parsing | **V13** | Hard | Optimal Golomb-Rice Block Partitioning (FLAC) | `0.1542` | `0.0182` | `8.5×` | `0.934` | `0.232` | [PY](solution/Optimal_Parsing/V13_solution.py) · [RS](solution/Optimal_Parsing/V13_solution.rs) · [IEEE](solution/Optimal_Parsing/V13_IEEE.pdf) |
| Optimal Parsing | **V15** | Hard | Optimal LZSS Bit Cost and Token Minimization | `0.0485` | `0.0146` | `3.3×` | `0.631` | `0.211` | [PY](solution/Optimal_Parsing/V15_solution.py) · [RS](solution/Optimal_Parsing/V15_solution.rs) · [IEEE](solution/Optimal_Parsing/V15_IEEE.pdf) |
| Optimal Parsing | **XH10** | Hard | Optimal Piecewise Linear Compression with Error Bound (PLA / Swing Filter) | `0.0570` | `0.0160` | `3.6×` | `0.462` | `0.220` | [PY](solution/Optimal_Parsing/XH10_solution.py) · [RS](solution/Optimal_Parsing/XH10_solution.rs) · [IEEE](solution/Optimal_Parsing/XH10_IEEE.pdf) |
| Prediction | **E03** | Easy | Delta Encoding of a Temperature Stream | `0.0687` | `0.0209` | `3.3×` | `0.689` | `0.229` | [PY](solution/Prediction/E03_solution.py) · [RS](solution/Prediction/E03_solution.rs) · [IEEE](solution/Prediction/E03_IEEE.pdf) |
| Prediction | **E04** | Easy | Reconstructing from Delta Codes | `0.0724` | `0.0183` | `4.0×` | `0.678` | `0.224` | [PY](solution/Prediction/E04_solution.py) · [RS](solution/Prediction/E04_solution.rs) · [IEEE](solution/Prediction/E04_IEEE.pdf) |
| Prediction | **E18** | Easy | Sequential XOR Compression (Gorilla) | `0.0713` | `0.0184` | `3.9×` | `0.676` | `0.227` | [PY](solution/Prediction/E18_solution.py) · [RS](solution/Prediction/E18_solution.rs) · [IEEE](solution/Prediction/E18_IEEE.pdf) |
| Prediction | **XM13** | Medium | FLAC Fixed Integer Predictors (Orders 0–4) | `0.0460` | `0.0142` | `3.2×` | `0.592` | `0.204` | [PY](solution/Prediction/XM13_solution.py) · [RS](solution/Prediction/XM13_solution.rs) · [IEEE](solution/Prediction/XM13_IEEE.pdf) |
| Prediction | **XM14** | Medium | Yule-Walker AR(2) Integer-Quantized Predictor (Q10) | `0.0524` | `0.0141` | `3.7×` | `0.646` | `0.200` | [PY](solution/Prediction/XM14_solution.py) · [RS](solution/Prediction/XM14_solution.rs) · [IEEE](solution/Prediction/XM14_IEEE.pdf) |
| Prediction | **XH12** | Hard | Adaptive Order-P LPC via Levinson-Durbin (Q10 & Prediction Gain) | `0.0276` | `0.0158` | `1.7×` | `0.416` | `0.217` | [PY](solution/Prediction/XH12_solution.py) · [RS](solution/Prediction/XH12_solution.rs) · [IEEE](solution/Prediction/XH12_IEEE.pdf) |
| Prediction | **XH13** | Hard | CALIC GAP (Gradient-Adjusted Predictor) for 2D Images | `0.0339` | `0.0142` | `2.4×` | `0.427` | `0.144` | [PY](solution/Prediction/XH13_solution.py) · [RS](solution/Prediction/XH13_solution.rs) · [IEEE](solution/Prediction/XH13_IEEE.pdf) |
| RLE | **E01** | Easy | RLE Compression of Space Probe Data | `0.0655` | `0.0165` | `4.0×` | `0.613` | `0.219` | [PY](solution/RLE/E01_solution.py) · [RS](solution/RLE/E01_solution.rs) · [IEEE](solution/RLE/E01_IEEE.pdf) |
| RLE | **E02** | Easy | Decoding RLE Telemetry | `0.0575` | `0.0179` | `3.2×` | `0.601` | `0.219` | [PY](solution/RLE/E02_solution.py) · [RS](solution/RLE/E02_solution.rs) · [IEEE](solution/RLE/E02_IEEE.pdf) |
| RLE | **E17** | Easy | Zero-Run Compression | `0.0495` | `0.0169` | `2.9×` | `0.612` | `0.226` | [PY](solution/RLE/E17_solution.py) · [RS](solution/RLE/E17_solution.rs) · [IEEE](solution/RLE/E17_IEEE.pdf) |
| RLE | **M16** | Medium | Hamming Distance Directly on RLE Strings | `0.0652` | `0.0153` | `4.3×` | `0.638` | `0.191` | [PY](solution/RLE/M16_solution.py) · [RS](solution/RLE/M16_solution.rs) · [IEEE](solution/RLE/M16_IEEE.pdf) |
| RLE | **M20** | Medium | PackBits Byte Compression (TIFF) | `0.0425` | `0.0158` | `2.7×` | `0.575` | `0.211` | [PY](solution/RLE/M20_solution.py) · [RS](solution/RLE/M20_solution.rs) · [IEEE](solution/RLE/M20_IEEE.pdf) |
| RLE | **XM15** | Medium | PackBits Decoding (TIFF / MacPaint) | `0.0500` | `0.0147` | `3.4×` | `0.514` | `0.217` | [PY](solution/RLE/XM15_solution.py) · [RS](solution/RLE/XM15_solution.rs) · [IEEE](solution/RLE/XM15_IEEE.pdf) |
| RLE | **XH14** | Hard | Exact Pattern Matching Directly on RLE Strings (Without Decompression) | `0.0334` | `0.0079` | `4.2×` | `0.450` | `0.106` | [PY](solution/RLE/XH14_solution.py) · [RS](solution/RLE/XH14_solution.rs) · [IEEE](solution/RLE/XH14_IEEE.pdf) |
| RLE | **XH15** | Hard | Longest Common Subsequence (LCS) Directly on RLE Strings | `0.0282` | `0.0073` | `3.9×` | `0.418` | `0.103` | [PY](solution/RLE/XH15_solution.py) · [RS](solution/RLE/XH15_solution.rs) · [IEEE](solution/RLE/XH15_IEEE.pdf) |
| Test Diagnostics | **SE15** | Easy | When the Z-Test Fails at Small n: Naive Normal Z vs. Exact Student's t | `0.0429` | `0.0104` | `4.1×` | `0.624` | `0.151` | [PY](solution/Test_Diagnostics/SE15_solution.py) · [RS](solution/Test_Diagnostics/SE15_solution.rs) · [IEEE](solution/Test_Diagnostics/SE15_IEEE.pdf) |
| Test Diagnostics | **SE16** | Easy | Simpson's Paradox Detector & Mantel–Haenszel Odds Ratio | `0.0332` | `0.0100` | `3.3×` | `0.491` | `0.148` | [PY](solution/Test_Diagnostics/SE16_solution.py) · [RS](solution/Test_Diagnostics/SE16_solution.rs) · [IEEE](solution/Test_Diagnostics/SE16_IEEE.pdf) |
| Test Diagnostics | **SE17** | Easy | One Outlier Destroys Student's t While Mann–Whitney Stays Invariant | `0.0388` | `0.0107` | `3.6×` | `0.510` | `0.151` | [PY](solution/Test_Diagnostics/SE17_solution.py) · [RS](solution/Test_Diagnostics/SE17_solution.rs) · [IEEE](solution/Test_Diagnostics/SE17_IEEE.pdf) |
| Test Diagnostics | **SM15** | Medium | The Behrens-Fisher Trap: Analytic Type-I Error Rate of Student's Pooled t-Test | `0.0367` | `0.0107` | `3.4×` | `0.502` | `0.151` | [PY](solution/Test_Diagnostics/SM15_solution.py) · [RS](solution/Test_Diagnostics/SM15_solution.rs) · [IEEE](solution/Test_Diagnostics/SM15_IEEE.pdf) |
| Test Diagnostics | **SM16** | Medium | Multiple Testing & p-Hacking at Scale: FWER, Holm-Bonferroni & BH-FDR | `0.0416` | `0.0120` | `3.5×` | `0.522` | `0.160` | [PY](solution/Test_Diagnostics/SM16_solution.py) · [RS](solution/Test_Diagnostics/SM16_solution.rs) · [IEEE](solution/Test_Diagnostics/SM16_IEEE.pdf) |
| Test Diagnostics | **SM17** | Medium | The AR(1) Time-Series Autocorrelation Trap: VIF, Bartlett n_eff & False Alarms | `0.0369` | `0.0109` | `3.4×` | `0.513` | `0.156` | [PY](solution/Test_Diagnostics/SM17_solution.py) · [RS](solution/Test_Diagnostics/SM17_solution.rs) · [IEEE](solution/Test_Diagnostics/SM17_IEEE.pdf) |
| Test Diagnostics | **SH13** | Hard | Two-Stage "Levene-Then-t" Conditional Pre-Testing Trap vs. Always-Welch | `0.0375` | `0.0123` | `3.0×` | `0.510` | `0.165` | [PY](solution/Test_Diagnostics/SH13_solution.py) · [RS](solution/Test_Diagnostics/SH13_solution.rs) · [IEEE](solution/Test_Diagnostics/SH13_IEEE.pdf) |
| Test Diagnostics | **SH14** | Hard | Pseudoreplication in Clustered Data: ICC, Kish DEFF & Cluster-Summary Welch | `0.0339` | `0.0113` | `3.0×` | `0.496` | `0.152` | [PY](solution/Test_Diagnostics/SH14_solution.py) · [RS](solution/Test_Diagnostics/SH14_solution.rs) · [IEEE](solution/Test_Diagnostics/SH14_IEEE.pdf) |
| Test Diagnostics | **SH15** | Hard | Exact Two-Sample Permutation Test via Meet-in-the-Middle (N ≤ 36) | `0.0691` | `0.0169` | `4.1×` | `0.635` | `0.169` | [PY](solution/Test_Diagnostics/SH15_solution.py) · [RS](solution/Test_Diagnostics/SH15_solution.rs) · [IEEE](solution/Test_Diagnostics/SH15_IEEE.pdf) |
| Test Diagnostics | **SH16** | Hard | Parametric vs. Non-Parametric Diagnostic Audit Engine | `0.0399` | `0.0104` | `3.8×` | `0.570` | `0.151` | [PY](solution/Test_Diagnostics/SH16_solution.py) · [RS](solution/Test_Diagnostics/SH16_solution.rs) · [IEEE](solution/Test_Diagnostics/SH16_IEEE.pdf) |
| Transform | **E12** | Easy | Move-To-Front (MTF) Transform | `0.0580` | `0.0171` | `3.4×` | `0.640` | `0.221` | [PY](solution/Transform/E12_solution.py) · [RS](solution/Transform/E12_solution.rs) · [IEEE](solution/Transform/E12_IEEE.pdf) |
| Transform | **E13** | Easy | Inverse Move-To-Front (MTF) | `0.0525` | `0.0179` | `2.9×` | `0.615` | `0.219` | [PY](solution/Transform/E13_solution.py) · [RS](solution/Transform/E13_solution.rs) · [IEEE](solution/Transform/E13_IEEE.pdf) |
| Transform | **XE15** | Easy | Reflected Binary Gray Code (Encoding and Decoding) | `0.0404` | `0.0161` | `2.5×` | `0.557` | `0.224` | [PY](solution/Transform/XE15_solution.py) · [RS](solution/Transform/XE15_solution.rs) · [IEEE](solution/Transform/XE15_IEEE.pdf) |
| Transform | **XE16** | Easy | Byte-Shuffle Filter (Blosc / HDF5 Transposition) | `0.0429` | `0.0154` | `2.8×` | `0.564` | `0.213` | [PY](solution/Transform/XE16_solution.py) · [RS](solution/Transform/XE16_solution.rs) · [IEEE](solution/Transform/XE16_IEEE.pdf) |
| Transform | **XM16** | Medium | Bzip2 Bijective Zero-Run Coding (RUNA / RUNB) | `0.0274` | `0.0217` | `1.3×` | `0.406` | `0.234` | [PY](solution/Transform/XM16_solution.py) · [RS](solution/Transform/XM16_solution.rs) · [IEEE](solution/Transform/XM16_IEEE.pdf) |
| Transform | **V07** | Hard | Fenwick-Accelerated Move-To-Front for Large Alphabets | `0.3075` | `0.0207` | `14.9×` | `1.592` | `0.242` | [PY](solution/Transform/V07_solution.py) · [RS](solution/Transform/V07_solution.rs) · [IEEE](solution/Transform/V07_IEEE.pdf) |
| Transform | **XH16** | Hard | Sequency-Ordered (Paley-Gray) Walsh-Hadamard Transform | `0.0381` | `0.0068` | `5.6×` | `0.462` | `0.103` | [PY](solution/Transform/XH16_solution.py) · [RS](solution/Transform/XH16_solution.rs) · [IEEE](solution/Transform/XH16_IEEE.pdf) |
| Wavelet | **FE03** | Easy | 1-Level Lossless Integer Haar S-Transform | `0.0571` | `0.0146` | `3.9×` | `0.631` | `0.207` | [PY](solution/Wavelet/FE03_solution.py) · [RS](solution/Wavelet/FE03_solution.rs) · [IEEE](solution/Wavelet/FE03_IEEE.pdf) |
| Wavelet | **FE07** | Easy | Multi-Level Integer Haar S-Transform | `0.0544` | `0.0168` | `3.2×` | `0.583` | `0.223` | [PY](solution/Wavelet/FE07_solution.py) · [RS](solution/Wavelet/FE07_solution.rs) · [IEEE](solution/Wavelet/FE07_IEEE.pdf) |
| Wavelet | **FE13** | Easy | 1-Level Lossless Le Gall 5/3 Integer Lifting | `0.0435` | `0.0168` | `2.6×` | `0.579` | `0.211` | [PY](solution/Wavelet/FE13_solution.py) · [RS](solution/Wavelet/FE13_solution.rs) · [IEEE](solution/Wavelet/FE13_IEEE.pdf) |
| Wavelet | **FE15** | Easy | 1-Level 2D Integer Haar S-Transform | `0.0453` | `0.0170` | `2.7×` | `0.619` | `0.219` | [PY](solution/Wavelet/FE15_solution.py) · [RS](solution/Wavelet/FE15_solution.rs) · [IEEE](solution/Wavelet/FE15_IEEE.pdf) |
| Wavelet | **FE19** | Easy | Edge and Step Detector with Haar Details | `0.0380` | `0.0168` | `2.3×` | `0.561` | `0.214` | [PY](solution/Wavelet/FE19_solution.py) · [RS](solution/Wavelet/FE19_solution.rs) · [IEEE](solution/Wavelet/FE19_IEEE.pdf) |
| Wavelet | **XE19** | Easy | Wavelet Detail Sparsity Across Multiple Thresholds | `0.0534` | `0.0201` | `2.7×` | `0.608` | `0.232` | [PY](solution/Wavelet/XE19_solution.py) · [RS](solution/Wavelet/XE19_solution.rs) · [IEEE](solution/Wavelet/XE19_IEEE.pdf) |
| Wavelet | **FM07** | Medium | Multi-Level Orthogonal Daubechies-4 (db2) Periodic DWT | `0.0472` | `0.0170` | `2.8×` | `0.618` | `0.212` | [PY](solution/Wavelet/FM07_solution.py) · [RS](solution/Wavelet/FM07_solution.rs) · [IEEE](solution/Wavelet/FM07_IEEE.pdf) |
| Wavelet | **FM10** | Medium | Multi-Level Mallat 2D Integer Haar DWT | `0.0534` | `0.0161` | `3.3×` | `0.636` | `0.216` | [PY](solution/Wavelet/FM10_solution.py) · [RS](solution/Wavelet/FM10_solution.rs) · [IEEE](solution/Wavelet/FM10_IEEE.pdf) |
| Wavelet | **FM11** | Medium | Inverse Multi-Level Mallat 2D Integer Haar DWT | `0.0559` | `0.0164` | `3.4×` | `0.615` | `0.209` | [PY](solution/Wavelet/FM11_solution.py) · [RS](solution/Wavelet/FM11_solution.rs) · [IEEE](solution/Wavelet/FM11_IEEE.pdf) |
| Wavelet | **FM15** | Medium | Top-K Haar Coefficients and Exact Squared Reconstruction Error | `0.0529` | `0.0152` | `3.5×` | `0.637` | `0.218` | [PY](solution/Wavelet/FM15_solution.py) · [RS](solution/Wavelet/FM15_solution.rs) · [IEEE](solution/Wavelet/FM15_IEEE.pdf) |
| Wavelet | **FM19** | Medium | Multi-Scale Energy Concentration in DWT | `0.0422` | `0.0155` | `2.7×` | `0.575` | `0.209` | [PY](solution/Wavelet/FM19_solution.py) · [RS](solution/Wavelet/FM19_solution.rs) · [IEEE](solution/Wavelet/FM19_IEEE.pdf) |
| Wavelet | **M15** | Medium | 1D Integer Haar Wavelet Lifting | `0.0593` | `0.0153` | `3.9×` | `0.617` | `0.191` | [PY](solution/Wavelet/M15_solution.py) · [RS](solution/Wavelet/M15_solution.rs) · [IEEE](solution/Wavelet/M15_IEEE.pdf) |
| Wavelet | **XM19** | Medium | Multi-Level Orthogonal Coiflet-1 (coif1) Periodic DWT | `0.0272` | `0.0144` | `1.9×` | `0.399` | `0.209` | [PY](solution/Wavelet/XM19_solution.py) · [RS](solution/Wavelet/XM19_solution.rs) · [IEEE](solution/Wavelet/XM19_IEEE.pdf) |
| Wavelet | **FH03** | Hard | 1D Haar Wavelet Packet Best-Basis (Coifman-Wickerhauser DP) | `0.0441` | `0.0157` | `2.8×` | `0.592` | `0.215` | [PY](solution/Wavelet/FH03_solution.py) · [RS](solution/Wavelet/FH03_solution.rs) · [IEEE](solution/Wavelet/FH03_IEEE.pdf) |
| Wavelet | **FH06** | Hard | 2D Separable Orthogonal Daubechies-4 (db2) Periodic DWT | `0.0414` | `0.0170` | `2.4×` | `0.574` | `0.221` | [PY](solution/Wavelet/FH06_solution.py) · [RS](solution/Wavelet/FH06_solution.rs) · [IEEE](solution/Wavelet/FH06_IEEE.pdf) |
| Wavelet | **FH08** | Hard | 2D Haar Bitplane Coding Under a Bit Budget (SPIHT/EZW Simulation) | `0.0488` | `0.0149` | `3.3×` | `0.618` | `0.212` | [PY](solution/Wavelet/FH08_solution.py) · [RS](solution/Wavelet/FH08_solution.rs) · [IEEE](solution/Wavelet/FH08_IEEE.pdf) |
| Wavelet | **FH13** | Hard | Continuous Morlet Wavelet Scalogram (CWT via FFT) | `0.0813` | `0.0129` | `6.3×` | `0.718` | `0.188` | [PY](solution/Wavelet/FH13_solution.py) · [RS](solution/Wavelet/FH13_solution.rs) · [IEEE](solution/Wavelet/FH13_IEEE.pdf) |
| Wavelet | **FH18** | Hard | Multi-Level Periodic Daubechies-6 (db3) DWT | `0.0414` | `0.0162` | `2.6×` | `0.582` | `0.224` | [PY](solution/Wavelet/FH18_solution.py) · [RS](solution/Wavelet/FH18_solution.rs) · [IEEE](solution/Wavelet/FH18_IEEE.pdf) |
| Wavelet | **XH19** | Hard | 2D Separable Orthogonal Daubechies-6 (db3) Periodic DWT | `0.0325` | `0.0097` | `3.3×` | `0.426` | `0.122` | [PY](solution/Wavelet/XH19_solution.py) · [RS](solution/Wavelet/XH19_solution.rs) · [IEEE](solution/Wavelet/XH19_IEEE.pdf) |
| Z & t-Tests | **SE01** | Easy | Z-Score Standardization, 68–95–99.7 Bands & Extreme-Value Outlier Detector | `0.0277` | `0.0054` | `5.1×` | `0.363` | `0.078` | [PY](solution/Z_and_t-Tests/SE01_solution.py) · [RS](solution/Z_and_t-Tests/SE01_solution.rs) · [IEEE](solution/Z_and_t-Tests/SE01_IEEE.pdf) |
| Z & t-Tests | **SE02** | Easy | Standard Normal CDF Φ(z), Tail Probabilities & Z-Test Decision | `0.0283` | `0.0065` | `4.3×` | `0.350` | `0.080` | [PY](solution/Z_and_t-Tests/SE02_solution.py) · [RS](solution/Z_and_t-Tests/SE02_solution.rs) · [IEEE](solution/Z_and_t-Tests/SE02_IEEE.pdf) |
| Z & t-Tests | **SE03** | Easy | One-Sample & Paired Student's t-Test with Cohen's d | `0.0245` | `0.0052` | `4.7×` | `0.345` | `0.078` | [PY](solution/Z_and_t-Tests/SE03_solution.py) · [RS](solution/Z_and_t-Tests/SE03_solution.rs) · [IEEE](solution/Z_and_t-Tests/SE03_IEEE.pdf) |
| Z & t-Tests | **SE04** | Easy | Pooled Student's t vs. Welch's t & Welch–Satterthwaite Degrees of Freedom | `0.0245` | `0.0051` | `4.8×` | `0.346` | `0.078` | [PY](solution/Z_and_t-Tests/SE04_solution.py) · [RS](solution/Z_and_t-Tests/SE04_solution.rs) · [IEEE](solution/Z_and_t-Tests/SE04_IEEE.pdf) |
| Z & t-Tests | **SM01** | Medium | Inverse Normal Quantiles, Statistical Power & Unbalanced Two-Sample Z-Test | `0.0243` | `0.0059` | `4.1×` | `0.352` | `0.079` | [PY](solution/Z_and_t-Tests/SM01_solution.py) · [RS](solution/Z_and_t-Tests/SM01_solution.rs) · [IEEE](solution/Z_and_t-Tests/SM01_IEEE.pdf) |
| Z & t-Tests | **SM02** | Medium | Exact Student-t CDF via Incomplete Beta: Pooled vs. Welch t-Test & 95% CI | `0.0233` | `0.0054` | `4.3×` | `0.359` | `0.078` | [PY](solution/Z_and_t-Tests/SM02_solution.py) · [RS](solution/Z_and_t-Tests/SM02_solution.rs) · [IEEE](solution/Z_and_t-Tests/SM02_IEEE.pdf) |
| Z & t-Tests | **SM03** | Medium | TOST Equivalence Testing (Two One-Sided Welch t-Tests) vs. NHST | `0.0229` | `0.0050` | `4.5×` | `0.360` | `0.077` | [PY](solution/Z_and_t-Tests/SM03_solution.py) · [RS](solution/Z_and_t-Tests/SM03_solution.rs) · [IEEE](solution/Z_and_t-Tests/SM03_IEEE.pdf) |
| Z & t-Tests | **SH01** | Hard | Non-Central Student-t: Exact Power Analysis & Minimum Sample Size | `0.0240` | `0.0051` | `4.7×` | `0.371` | `0.079` | [PY](solution/Z_and_t-Tests/SH01_solution.py) · [RS](solution/Z_and_t-Tests/SH01_solution.rs) · [IEEE](solution/Z_and_t-Tests/SH01_IEEE.pdf) |
| Z & t-Tests | **SH02** | Hard | Yuen's Trimmed t-Test & Winsorized Variance vs. Student-t & Welch-t | `0.0290` | `0.0059` | `5.0×` | `0.367` | `0.081` | [PY](solution/Z_and_t-Tests/SH02_solution.py) · [RS](solution/Z_and_t-Tests/SH02_solution.rs) · [IEEE](solution/Z_and_t-Tests/SH02_IEEE.pdf) |
| Z & t-Tests | **SH03** | Hard | Group-Sequential Z-Test: Pocock, O'Brien-Fleming & Naive Peeking Inflation | `0.0300` | `0.0052` | `5.7×` | `0.390` | `0.080` | [PY](solution/Z_and_t-Tests/SH03_solution.py) · [RS](solution/Z_and_t-Tests/SH03_solution.rs) · [IEEE](solution/Z_and_t-Tests/SH03_IEEE.pdf) |
