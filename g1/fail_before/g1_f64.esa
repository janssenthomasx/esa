-module(g1_f64).
-export([main/0]).

%% G1 fail-before：f64 最短表示打印缺失的失败语料。
%% 原生 Erlang 金样（~p 为最短 round-trip 表示）。
main() ->
    io:format("~p~n", [77.0]),
    io:format("~p~n", [98.6]),
    io:format("~p~n", [212.0]),
    io:format("~p~n", [0.1 + 0.2]),
    io:format("~p~n", [1.0 / 3.0]),
    io:format("~p~n", [-0.5]),
    io:format("~p~n", [2.5]),
    io:format("~p~n", [0.25]).
