-module(try2).
-export([main/0]).

%% try/catch：参数除数，运行时零/非零两条路径。
div_try(A, B) ->
    try A div B catch error:badarith -> 0 end.

main() ->
    io:format("~p~n", [div_try(10, 3)]),
    io:format("~p~n", [div_try(10, 0)]),
    io:format("~p~n", [div_try(7, 2)]).
