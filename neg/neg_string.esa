-module(neg_string).
-export([main/0]).

%% 字符串内建函数面：string:concat/2 远程调用 -> 4010。
%% 注：string:len/1 已由 neg_remote 以 4010 登记，本例登记 string 模块的另一形状。
main() ->
    io:format("~p~n", [string:concat("foo", "bar")]).
