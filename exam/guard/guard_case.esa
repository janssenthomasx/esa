-module(guard_case).
-export([main/0]).

%% guard：is_integer + 比较守卫，多子句优先级。
grade(S) when is_integer(S), S >= 90 -> a;
grade(S) when is_integer(S), S >= 60 -> b;
grade(S) when is_integer(S) -> c;
grade(_) -> invalid.

sign(X) when X > 0 -> 1;
sign(0) -> 0;
sign(X) when X < 0 -> -1.

main() ->
    io:format("~p~n", [grade(95)]),
    io:format("~p~n", [grade(70)]),
    io:format("~p~n", [grade(30)]),
    io:format("~p~n", [grade(2.5)]),
    io:format("~p~n", [sign(5)]),
    io:format("~p~n", [sign(0)]),
    io:format("~p~n", [sign(-3)]).
