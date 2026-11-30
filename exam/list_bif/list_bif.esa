-module(list_bif).
-export([main/0]).

%% 列表内建第二批：首例覆盖 listrec 递归构造（double），
%% 再测 length/lists:foldl 作用在推导式结果上。
%% 注意：listrec 调用的返回值是 out struct（vals+n），不是 list，
%% 所以 length/lists:sum 不能直接作用在其结果上（会报 4012）；
%% 本例的内建函数测推导式结果，不测 listrec 结果。
double([]) -> [];
double([H | T]) -> [H * 2 | double(T)].

main() ->
    io:format("~p~n", [double([1, 2, 3, 4, 5])]),
    io:format("~p~n", [length([X * 3 || X <- [1, 2, 3, 4, 5, 6], X rem 2 == 0])]),
    io:format("~p~n", [lists:foldl(fun(A, B) -> A * B end, 1, [X || X <- [1, 2, 3], X < 3])]).
