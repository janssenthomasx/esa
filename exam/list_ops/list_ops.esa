-module(list_ops).
-export([main/0]).

%% 列表：推导（map+filter）、求和、折叠、长度。
main() ->
    L = [1, 2, 3, 4, 5],
    io:format("~p~n", [[X * 2 || X <- L, X rem 2 == 1]]),
    io:format("~p~n", [lists:sum([X || X <- L, X > 2])]),
    io:format("~p~n", [lists:foldl(fun(A, B) -> A + B end, 0, L)]),
    io:format("~p~n", [length(L)]).
