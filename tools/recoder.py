# Recoder - Hide text in plain sight
# Author: Rex_
# Author (Real Name): Elijah Sjogren

ZERO_WIDTH = ["\u200B", "\u200C", "\u200D", "\u2060"]

def encode(text): # hide text
    result = ""
    for c in text:
        bits = format(ord(c), "016b")  # 16-bit binary
        # group bits into 2-bit chunks
        for i in range(0, 16, 2):
            chunk = bits[i:i+2]
            result += ZERO_WIDTH[int(chunk, 2)]
    return result

def decode(text): # unhide text
    bits = ""
    result = ""
    for c in text:
        if c in ZERO_WIDTH:
            idx = ZERO_WIDTH.index(c)
            bits += format(idx, "02b")
        if len(bits) == 16:
            result += chr(int(bits, 2))
            bits = ""
    return result

