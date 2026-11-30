-module(error_map).
-export([main/0]).

%% 错误处理映射：{ok,V} | {error,Reason} 元组 + try/catch。
div_safe(_, 0) -> {error, zero_div};
div_safe(A, B) -> {ok, A div B}.

lookup(K) ->
    case K of
        a -> {ok, 1};
        b -> {ok, 2};
        _ -> {error, not_found}
    end.

main() ->
    io:format("~p~n", [div_safe(10, 2)]),
    io:format("~p~n", [div_safe(10, 0)]),
    io:format("~p~n", [lookup(a)]),
    io:format("~p~n", [lookup(z)]),
    io:format("~p~n", [try 1 div 0 catch error:badarith -> {caught, badarith} end]).
