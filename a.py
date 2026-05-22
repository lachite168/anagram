def bin_search(
    word, lst
):  # 二分探索で辞書を探索する、見つかったアナグラムをリストで返す
    ans = []
    right = len(lst) - 1
    left = 0

    while 1:
        while right >= left:
            mid = (right + left) // 2
            if word <= lst[mid][0]:
                right = mid - 1
            if word >= lst[mid][0]:
                left = mid + 1

        if left == right + 2:  # 見つかった
            ans.append(lst[mid][1])
            del lst[mid]
            right = len(lst) - 1
            left = 0
        elif left == right + 1:  # 見つからなかった
            if ans == []:
                return "No anagram"
            else:
                return ans


def score_check(str):  # 受け取った文字列のスコアを返す
    score = 0
    scores = {
        "a": 1,
        "b": 3,
        "c": 2,
        "d": 2,
        "e": 1,
        "f": 3,
        "g": 3,
        "h": 1,
        "i": 1,
        "j": 4,
        "k": 4,
        "l": 2,
        "m": 2,
        "n": 1,
        "o": 1,
        "p": 3,
        "q": 4,
        "r": 1,
        "s": 1,
        "t": 1,
        "u": 2,
        "v": 3,
        "w": 3,
        "x": 4,
        "y": 3,
        "z": 4,
    }
    for c in str:
        score += scores[c]
    return score


def linear_check(
    count_char_list, dictionary, out_file
):  # 入力文字数が13より大きければこっち
    max = 0

    f_out = open(out_file, "w")

    for chars in count_char_list:
        # print(chars)
        max = 0
        for tuple in dictionary:
            if set(tuple[2]).issubset(set(chars)):
                cnt = 0
                score = 0
                for c in set(tuple[2]):
                    if tuple[2][c] > chars[c]:
                        break
                    else:
                        cnt += 1
                if cnt == len(tuple[2]):
                    score = score_check(tuple[1])
                    if score > max:
                        max = score
                        max_anagram = tuple[1]
            else:
                pass
        # print(ans)
        if max == 0:
            print("No anagram", file=f_out)
        else:
            print(max_anagram, file=f_out)


def char_combinations(str):  # 与えられた文字列にある文字の組み合わせ全通りを挙げる
    from itertools import combinations

    ret = []
    for r in range(len(str) + 1):
        for combo in combinations(str, r):
            ret.append("".join(combo).strip())
    return ret


def make_count_char_list(
    random_word_file,
):  # ランダム文字列の入ったファイルを受け取ったらその中の各文字列の文字の個数を辞書にしてリスト化したものを返す。
    f_random = open(random_word_file, "r")  # ランダム文字列が入っている入力ファイル
    count_char_list = (
        []
    )  # f_randomの中の文字列それぞれのアルファベット数をカウントしたリスト

    for (
        s
    ) in (
        f_random
    ):  # ファイル内の各ランダム文字列を昇順にして、その文字の個数を辞書にする。
        sorted_random_word = "".join(sorted(s)).strip()
        # print(sorted_random_word)
        count_char = {}
        for c in sorted_random_word:
            if c in count_char:
                count_char[c] += 1
            else:
                count_char[c] = 1
        # print(count_char)
        count_char_list.append(count_char)
        # print(count_char_list)
        del count_char
    # print(count_char_list)
    return count_char_list


def make_new_dictionary(
    dictionary,
):  # 与えられた辞書から新しい辞書（[(昇順の文字列,元の文字列,文字列に含まれる文字の個数の辞書),(),...]）を作り先頭の要素で昇順にして返す。
    f_dic = open(dictionary, "r")  # 辞書のファイル
    new_dictionary = []  # アルファベット順に並び替えた辞書

    for word in f_dic:  # dictionaryの中の単語を1つずつ見ていく
        sorted_word = "".join(sorted(word)).strip()
        count_char_dic = (
            {}
        )  # 辞書に入っている単語それぞれのアルファベットの数をカウントした辞書
        for c in sorted_word:  # 単語に含まれる文字の種類と数を辞書に記録
            if c in count_char_dic:
                count_char_dic[c] += 1
            else:
                count_char_dic[c] = 1

        new_dictionary.append((sorted_word, word.strip(), count_char_dic))
        del count_char_dic

    new_dictionary.sort()
    return new_dictionary


def make_new_dictionary_without_char_dic(
    dictionary,
):  # 与えられた辞書から新しい辞書([(昇順の文字列,元の文字列)],[],...)を作る
    new_dictionary = []  # string*string list
    f = open(dictionary)
    for word in f:
        sorted_word = "".join(sorted(word))
        new_dictionary.append((sorted_word.replace("\n", ""), word.replace("\n", "")))
    new_dictionary.sort()
    return new_dictionary


def better_solution2(
    random_word_file, out_file, dictionary
):  # 方法２のやり方、ランダム文字列の入ったファイル、出力ファイル、辞書を受け取り、アナグラムのリストを出力ファイルに書く。

    new_dictionary = make_new_dictionary(dictionary)
    count_char_list = make_count_char_list(random_word_file)
    linear_check(
        count_char_list, new_dictionary, out_file
    )  # 文字数が１３より大きければこっちのほうがいい。


def better_solution1(random_word_file, out_file, dictionary):  # 方法１のやり方
    f_random = open(random_word_file, "r")
    f_out = open(out_file, "w")
    ret_lst = []

    new_dictionary = make_new_dictionary_without_char_dic(dictionary)
    # print(new_dictionary)
    for str in f_random:
        words_lst = char_combinations(str)
        # print(words_lst)
        ret_lst = []
        for s in words_lst:
            ret = bin_search("".join(sorted(s)), new_dictionary)
            # print(ret)
            if ret == "No anagram":
                pass
            else:
                ret_lst += ret

        # print(ret_lst)
        max_score = 0

        for anagram in ret_lst:
            score = score_check(anagram)
            if max_score > score:
                pass
            else:
                max_score = score
                max_anagram = anagram

        if ret_lst != []:
            print(max_anagram, file=f_out)


import sys

args = sys.argv
# 引数に調べたい単語を入力

# やり方２通り(２のほうが圧倒的に速い)
# better_solution1(args[1],args[2],'words.txt')  # (infile,outfile)
better_solution2(args[1], args[2], "words.txt")  # (infile,outfile)

# python a.py in.txt out.txt
