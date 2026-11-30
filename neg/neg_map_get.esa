-module(neg_map_get).
-export([main/0]).

%% maps 模块调用：maps:from_list/1 + maps:get/2。
%% 注：远程调用以 4010 拒绝，第一个触发点是 maps:from_list；
%% 字面量 #{...} 形状已由 neg_map 以 4001 登记，本例登记 maps 模块调用面。
main() ->
    M = maps:from_list([{a, 1}]),
    io:format("~p~n", [maps:get(a, M)]).
