-module(str_bif).
-export([main/0]).

%% 字符串作字符列表：length、lists:sum、推导式大小写转换。
main() ->
    io:format("~p~n", [length("Hello")]),
    io:format("~p~n", [lists:sum("ABC")]),
    io:format("~p~n", [[X + 32 || X <- "ABC"]]).
