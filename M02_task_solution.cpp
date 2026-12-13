#include <algorithm>
#include <iostream>
#include <string>
#include <utility>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);

    int k;
    if (!(std::cin >> k)) return 0;

    std::pair<int, char> syms[26];
    for (int i = 0; i < k; ++i) {
        char c;
        int len;
        std::cin >> c >> len;
        syms[i] = {len, c};
    }

    std::string s;
    std::cin >> s;

    std::sort(syms, syms + k);

    char codes[128][16];
    int clen[128] = {};

    std::string out;
    out.reserve(k * 20 + s.size() * 15 + 4);

    int code = 0;
    int prev_len = syms[0].first;

    for (int i = 0; i < k; ++i) {
        auto [len, ch] = syms[i];
        if (i > 0) {
            code = (code + 1) << (len - prev_len);
            prev_len = len;
        }
        auto idx = static_cast<unsigned char>(ch);
        clen[idx] = len;
        for (int b = len - 1; b >= 0; --b) {
            codes[idx][len - 1 - b] = ((code >> b) & 1) ? '1' : '0';
        }
        out.push_back(ch);
        out.push_back(' ');
        out.append(codes[idx], len);
        out.push_back('\n');
    }

    for (unsigned char ch : s) {
        out.append(codes[ch], clen[ch]);
    }
    out.push_back('\n');

    std::cout << out;
    return 0;
}
