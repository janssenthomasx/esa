-module(match_depth).
-export([main/0]).

%% 模式匹配深度：三层嵌套（元组 -> 元组 -> 列表头）。
classify({ok, {X, [Y | _]}}) when X > 10 -> {deep, X + Y};
classify({ok, {X, []}}) -> {shallow, X};
classify({ok, {X, [_]}}) -> {one, X};
classify({error, _}) -> {err, 0};
classify(_) -> unknown.

main() ->
    io:format("~p~n", [classify({ok, {15, [3, 4]}})]),
    io:format("~p~n", [classify({ok, {5, []}})]),
    io:format("~p~n", [classify({ok, {7, [9]}})]),
    io:format("~p~n", [classify({error, boom})]),
    io:format("~p~n", [classify(42)]).
