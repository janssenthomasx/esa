-module(neg_record_field).
-export([main/0]).
-record(person, {name}).

%% record 字段访问。注：解析器见任何 `#` record 语法即以 4002 拒绝，
%% 本例第一个 `#` 在构造器里；字段访问本身与构造共用 4002
%%（纯构造形状已由 neg_record 覆盖，本例登记字段访问形状）。
get_person() -> #person{name = "Ann"}.

main() ->
    P = get_person(),
    io:format("~p~n", [P#person.name]).
