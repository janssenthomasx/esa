-module(binary2).
-export([main/0]).

%% 二进制：变长负载解析 + 半字节字段。
main() ->
    B = <<7:8, 5:16, "hello">>,
    <<T:8, L:16, P/binary>> = B,
    io:format("~p~n", [{T, L, byte_size(P)}]),
    io:format("~p~n", [binary_to_list(P)]),
    B2 = <<1:4, 2:4, 255:8>>,
    <<A:4, C:4, D:8>> = B2,
    io:format("~p~n", [{A, C, D}]).
