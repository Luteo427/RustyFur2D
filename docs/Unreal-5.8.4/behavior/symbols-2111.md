# Записи 2110001–2111000

[По модулям](README.md) · [Предыдущий том](symbols-2110.md) · [Следующий том](symbols-2112.md)

<a id="sym-2110001"></a>

## test_multiple_inline_positional_args

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2221 · function

```
test_multiple_inline_positional_args(self)
```

AST · строки 2221–2238

```
2222 Операция — """Expression args precede the consumer and connect to the correct positional inputs."""
2223 Вызывает self._run( '(event Foo\n' '  (Math|Transform|MakeTransform\n' '    (Math|Vector|MakeVector 1.0 0.0 0.0)\n' '    (Math|Rotator|MakeRotator 0.0 0.0 0.0)\n' '    (Math|Vector|MakeVector 0.0 0.0 1.0)))' )
2230 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Math|Transform|MakeTransform')
2231 Вызывает self.assertCreatedBefore('Math|Rotator|MakeRotator', 'Math|Transform|MakeTransform')
2232 Записывает в xform значение self._node_of_type('Math|Transform|MakeTransform')
2233 Записывает в rot значение self._node_of_type('Math|Rotator|MakeRotator')
2234 Записывает в vecs значение self._nodes_of_type('Math|Vector|MakeVector')
2235 Вызывает self.assertEqual(len(vecs), 2)
2236 Вызывает self.assertConnected(self._data_out(vecs[0]), self._named_in(xform, 'Location'))
2237 Вызывает self.assertConnected(self._data_out(rot), self._named_in(xform, 'Rotation'))
2238 Вызывает self.assertConnected(self._data_out(vecs[1]), self._named_in(xform, 'Scale'))
```

<a id="sym-2110002"></a>

## test_inline_keyword_arg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2244 · function

```
test_inline_keyword_arg(self)
```

AST · строки 2244–2252

```
2245 Вызывает self._run( '(event Foo\n' '  (Development|PrintString :InString (Math|Rotator|MakeRotator 0.0 0.0 0.0)))' )
2249 Записывает в make значение self._node_of_type('Math|Rotator|MakeRotator')
2250 Записывает в call значение self._node_of_type('Development|PrintString')
2251 Вызывает self.assertCreatedBefore('Math|Rotator|MakeRotator', 'Development|PrintString')
2252 Вызывает self.assertConnected(self._data_out(make), self._named_in(call, 'InString'))
```

<a id="sym-2110003"></a>

## test_binop_expression_arg_created_before_op

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2258 · function

```
test_binop_expression_arg_created_before_op(self)
```

AST · строки 2258–2269

```
2259 Вызывает self._run('(event Foo\n  (bind r (+ (Math|Vector|MakeVector 1.0 2.0 3.0) 0)))')
2260 Записывает в vec значение self._node_of_type('Math|Vector|MakeVector')
2261 Записывает в add значение self._node_of_type('Utilities|Operators|Add')
2262 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|Operators|Add')
2263 Вызывает self.assertConnected(self._data_out(vec), self._data_in(add, 0))
2265 Вызывает self.setUp()
2266 Вызывает self._run('(event Foo\n  (bind r (+ 0 (Math|Vector|MakeVector 1.0 2.0 3.0))))')
2267 Записывает в vec значение self._node_of_type('Math|Vector|MakeVector')
2268 Записывает в add значение self._node_of_type('Utilities|Operators|Add')
2269 Вызывает self.assertConnected(self._data_out(vec), self._data_in(add, 1))
```

<a id="sym-2110004"></a>

## test_binop_both_expression_args_created_before_op

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2271 · function

```
test_binop_both_expression_args_created_before_op(self)
```

AST · строки 2271–2279

```
2272 Операция — """_eval_binop: both lhs and rhs expression nodes created before the operator."""
2273 Вызывает self._run( '(event Foo\n' '  (bind r (+ (Math|Vector|MakeVector 1.0 2.0 3.0)\n' '             (Math|Rotator|MakeRotator 0.0 0.0 0.0))))' )
2278 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|Operators|Add')
2279 Вызывает self.assertCreatedBefore('Math|Rotator|MakeRotator', 'Utilities|Operators|Add')
```

<a id="sym-2110005"></a>

## test_component_access_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2285 · function

```
test_component_access_expression(self)
```

AST · строки 2285–2290

```
2286 Вызывает self._run('(event Foo\n  (bind z (.z (Math|Vector|MakeVector 0.0 0.0 5.0))))')
2287 Записывает в vec значение self._node_of_type('Math|Vector|MakeVector')
2288 Записывает в brk значение self._node_of_type('Math|Vector|BreakVector')
2289 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Math|Vector|BreakVector')
2290 Вызывает self.assertConnected(self._data_out(vec), self._data_in(brk))
```

<a id="sym-2110006"></a>

## test_not_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2296 · function

```
test_not_expression(self)
```

AST · строки 2296–2301

```
2297 Вызывает self._run('(event Foo\n  (bind r (not (== 1 2))))')
2298 Записывает в eq значение self._node_of_type('Utilities|Operators|Equal(==)')
2299 Записывает в not_node значение self._node_of_type('Math|Boolean|NOTBoolean')
2300 Вызывает self.assertCreatedBefore('Utilities|Operators|Equal(==)', 'Math|Boolean|NOTBoolean')
2301 Вызывает self.assertConnected(self._data_out(eq), self._data_in(not_node))
```

<a id="sym-2110007"></a>

## test_neg_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2307 · function

```
test_neg_expression(self)
```

AST · строки 2307–2312

```
2308 Вызывает self._run('(event Foo\n  (bind r (neg (Math|Vector|MakeVector 0.0 1.0 0.0))))')
2309 Записывает в vec значение self._node_of_type('Math|Vector|MakeVector')
2310 Записывает в sub значение self._node_of_type('Utilities|Operators|Subtract')
2311 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|Operators|Subtract')
2312 Вызывает self.assertConnected(self._data_out(vec), self._data_in(sub, 1))
```

<a id="sym-2110008"></a>

## test_select_expression_args_created_before_select_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2318 · function

```
test_select_expression_args_created_before_select_node(self)
```

AST · строки 2318–2327

```
2319 Операция — """_eval_select: all expression args created before the Select node."""
2320 Вызывает self._run( '(event Foo\n' '  (bind r (select true\n' '    (Math|Vector|MakeVector 1.0 0.0 0.0)\n' '    (Math|Rotator|MakeRotator 0.0 0.0 0.0))))' )
2326 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|Select')
2327 Вызывает self.assertCreatedBefore('Math|Rotator|MakeRotator', 'Utilities|Select')
```

<a id="sym-2110009"></a>

## test_if_expression_condition_created_before_branch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2333 · function

```
test_if_expression_condition_created_before_branch(self)
```

AST · строки 2333–2341

```
2334 Операция — """_process_if: expression condition nodes created before the Branch node."""
2335 Вызывает self._run( '(event Foo\n' '  (if (not (== 1 2))\n' '    (Development|PrintString "yes")))' )
2340 Вызывает self.assertCreatedBefore('Utilities|Operators|Equal(==)', 'Utilities|FlowControl|Branch')
2341 Вызывает self.assertCreatedBefore('Math|Boolean|NOTBoolean', 'Utilities|FlowControl|Branch')
```

<a id="sym-2110010"></a>

## test_if_expression_condition_connected_to_branch_condition_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2343 · function

```
test_if_expression_condition_connected_to_branch_condition_pin(self)
```

AST · строки 2343–2352

```
2344 Операция — """_process_if: expression condition output wired to Branch Condition input."""
2345 Вызывает self._run( '(event Foo\n' '  (if (not true)\n' '    (Development|PrintString "yes")))' )
2350 Записывает в not_node значение self._node_of_type('Math|Boolean|NOTBoolean')
2351 Записывает в branch значение self._node_of_type('Utilities|FlowControl|Branch')
2352 Вызывает self.assertConnected(self._data_out(not_node), self._named_in(branch, 'Condition'))
```

<a id="sym-2110011"></a>

## test_while_expression_condition

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2358 · function

```
test_while_expression_condition(self)
```

AST · строки 2358–2367

```
2359 Вызывает self._run( '(event Foo\n' '  (while (not true)\n' '    (Development|PrintString "x")))' )
2364 Записывает в not_node значение self._node_of_type('Math|Boolean|NOTBoolean')
2365 Записывает в loop значение self._node_of_type('Utilities|FlowControl|WhileLoop')
2366 Вызывает self.assertCreatedBefore('Math|Boolean|NOTBoolean', 'Utilities|FlowControl|WhileLoop')
2367 Вызывает self.assertConnected(self._data_out(not_node), self._named_in(loop, 'Condition'))
```

<a id="sym-2110012"></a>

## test_for_each_inline_iterator

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2373 · function

```
test_for_each_inline_iterator(self)
```

AST · строки 2373–2382

```
2374 Вызывает self._run( '(event Foo\n' '  (for elem (Math|Vector|MakeVector 0.0 0.0 0.0)\n' '    (Development|PrintString "x")))' )
2379 Записывает в vec значение self._node_of_type('Math|Vector|MakeVector')
2380 Записывает в loop значение self._node_of_type('Utilities|Array|ForEachLoop')
2381 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|Array|ForEachLoop')
2382 Вызывает self.assertConnected(self._data_out(vec), self._named_in(loop, 'Array'))
```

<a id="sym-2110013"></a>

## test_switch_expression_value_created_before_switch_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2388 · function

```
test_switch_expression_value_created_before_switch_node(self)
```

AST · строки 2388–2397

```
2389 Операция — """_process_switch: expression value node created before the Switch node."""
2390 Вызывает self._run( '(event Foo\n' '  (switch Utilities|FlowControl|SwitchOnInt\n' '    (Math|Vector|MakeVector 0.0 0.0 0.0)\n' '    (:0)\n' '    (:Default)))' )
2397 Вызывает self.assertCreatedBefore('Math|Vector|MakeVector', 'Utilities|FlowControl|SwitchOnInt')
```

<a id="sym-2110014"></a>

## test_for_range_expression_stop_creates_nodes_before_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2403 · function

```
test_for_range_expression_stop_creates_nodes_before_loop(self)
```

AST · строки 2403–2416

```
2404 Операция — """_process_for_range: when stop is an expression, its nodes precede ForLoop.

    (range (+ 3 7)) → stop_expr=(+ 3 7) → last_expr=[- (+ 3 7) 1].
    Both the Add and the Subtract used to compute LastIndex must be created
    before the ForLoop node.
    """
2410 Вызывает self._run( '(event Foo\n' '  (for i (range (+ 3 7))\n' '    (Development|PrintString "x")))' )
2415 Вызывает self.assertCreatedBefore('Utilities|Operators|Add', 'Utilities|FlowControl|ForLoop')
2416 Вызывает self.assertCreatedBefore('Utilities|Operators|Subtract', 'Utilities|FlowControl|ForLoop')
```

<a id="sym-2110015"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2437 · function

```
__init__(self, path: str, type_id: str = 'Development|PrintString', input_pins=None, output_pins=None)
```

AST · строки 2437–2444

```
2439 Записывает в self._path значение path
2440 Записывает в self._info значение _FakeNodeInfo( type_id=type_id, input_pins=list(input_pins or []), output_pins=list(output_pins or []), )
```

<a id="sym-2110016"></a>

## get_path_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2446 · function

```
str get_path_name(self)
```

AST · строки 2446–2447

```
2447 Возвращает self._path
```

<a id="sym-2110017"></a>

## _snap_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2450 · function

```
_SnapNode _snap_event(path: str)
```

AST · строки 2450–2456

```
2451 Операция — """Exec-root event node: one exec output, no exec input."""
2452 Записывает в node значение _SnapNode(path, 'AddEvent|Snap')
2453 Записывает в then_pin значение _FakePin('then', _EXEC_TYPE)
2454 Записывает в then_pin.pin_id значение _FakePinID(node=node, index_id=0, direction='output')
2455 Записывает в node._info.output_pins значение [then_pin]
2456 Возвращает node
```

<a id="sym-2110018"></a>

## _snap_action

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2459 · function

```
_SnapNode _snap_action(path: str)
```

AST · строки 2459–2468

```
2460 Операция — """Generic action node: exec in + exec out."""
2461 Записывает в node значение _SnapNode(path, 'Development|PrintString')
2462 Записывает в exec_in значение _FakePin('execute', _EXEC_TYPE)
2463 Записывает в exec_in.pin_id значение _FakePinID(node=node, index_id=0, direction='input')
2464 Записывает в exec_out значение _FakePin('then', _EXEC_TYPE)
2465 Записывает в exec_out.pin_id значение _FakePinID(node=node, index_id=0, direction='output')
2466 Записывает в node._info.input_pins значение [exec_in]
2467 Записывает в node._info.output_pins значение [exec_out]
2468 Возвращает node
```

<a id="sym-2110019"></a>

## _snap_wire

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2471 · function

```
None _snap_wire(src: _SnapNode, tgt: _SnapNode, src_pin: str = 'then')
```

AST · строки 2471–2478

```
2472 Операция — """Bidirectionally wire src's named exec output to tgt's exec input."""
2473 Записывает в out_pin значение next((p for p in src._info.output_pins if p.name == src_pin), None)
2474 Записывает в in_pin значение next((p for p in tgt._info.input_pins if p.type_id == _EXEC_TYPE), None)
2475 Если out_pin is not None
2476   Вызывает out_pin.connected_pins.append(_SnapConnected(tgt, 0, 0))
2477 Если in_pin is not None
2478   Вызывает in_pin.connected_pins.append(_SnapConnected(src, 0, 1))
```

<a id="sym-2110020"></a>

## _make

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2485 · function

```
blueprint_dsl._GraphSnapshot _make(nodes: list)
```

AST · строки 2485–2490

```
2486 Возвращает blueprint_dsl._GraphSnapshot( None, lambda _graph: nodes, lambda n: n._info, )
```

<a id="sym-2110021"></a>

## test_init_captures_all_paths

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2496 · function

```
test_init_captures_all_paths(self)
```

AST · строки 2496–2500

```
2497 Записывает в a значение _snap_event('path/A')
2498 Записывает в b значение _snap_action('path/B')
2499 Записывает в snap значение self._make([a, b])
2500 Вызывает self.assertEqual(snap.pre_existing_paths, {'path/A', 'path/B'})
```

<a id="sym-2110022"></a>

## test_init_captures_connected_exec_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2502 · function

```
test_init_captures_connected_exec_output(self)
```

AST · строки 2502–2513

```
2503 Записывает в src значение _snap_event('path/Src')
2504 Записывает в tgt значение _snap_action('path/Tgt')
2505 Вызывает _snap_wire(src, tgt)
2506 Записывает в snap значение self._make([src, tgt])
2507 Вызывает self.assertEqual(len(snap.exec_connections), 1)
2508 Записывает в conn значение snap.exec_connections[0]
2509 Вызывает self.assertEqual(conn.src_node_path, 'path/Src')
2510 Вызывает self.assertEqual(conn.src_pin_name, 'then')
2511 Вызывает self.assertEqual(len(conn.targets), 1)
2512 Вызывает self.assertEqual(conn.targets[0].node_path, 'path/Tgt')
2513 Вызывает self.assertEqual(conn.targets[0].index_id, 0)
```

<a id="sym-2110023"></a>

## test_init_skips_unconnected_exec_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2515 · function

```
test_init_skips_unconnected_exec_pins(self)
```

AST · строки 2515–2518

```
2516 Записывает в node значение _snap_event('path/A')
2517 Записывает в snap значение self._make([node])
2518 Вызывает self.assertEqual(snap.exec_connections, [])
```

<a id="sym-2110024"></a>

## test_init_skips_non_exec_connected_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2520 · function

```
test_init_skips_non_exec_connected_pins(self)
```

AST · строки 2520–2527

```
2521 Записывает в tgt значение _SnapNode('path/Tgt')
2522 Записывает в src значение _SnapNode('path/Src', output_pins=[ _FakePin('Value', 'float', connected_pins=[_SnapConnected(tgt, 0, 0)]), ])
2526 Записывает в snap значение self._make([src])
2527 Вызывает self.assertEqual(snap.exec_connections, [])
```

<a id="sym-2110025"></a>

## test_rollback_deletes_new_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2533 · function

```
test_rollback_deletes_new_nodes(self)
```

AST · строки 2533–2543

```
2534 Записывает в old значение _snap_event('path/Old')
2535 Записывает в snap значение self._make([old])
2536 Записывает в new значение _snap_action('path/New')
2537 Записывает в current значение [old, new]
2538 Записывает в deleted значение []
2539 Вызывает snap.rollback(None, lambda _: current, lambda n: n._info, lambda n: deleted.append(n.get_path_name()), lambda a, b: None)
2542 Вызывает self.assertIn('path/New', deleted)
2543 Вызывает self.assertNotIn('path/Old', deleted)
```

<a id="sym-2110026"></a>

## test_rollback_keeps_pre_existing_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2545 · function

```
test_rollback_keeps_pre_existing_nodes(self)
```

AST · строки 2545–2552

```
2546 Записывает в node значение _snap_event('path/Keep')
2547 Записывает в snap значение self._make([node])
2548 Записывает в deleted значение []
2549 Вызывает snap.rollback(None, lambda _: [node], lambda n: n._info, lambda n: deleted.append(n.get_path_name()), lambda a, b: None)
2552 Вызывает self.assertEqual(deleted, [])
```

<a id="sym-2110027"></a>

## test_rollback_restores_exec_connection

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2554 · function

```
test_rollback_restores_exec_connection(self)
```

AST · строки 2554–2565

```
2555 Записывает в src значение _snap_event('path/Src')
2556 Записывает в tgt значение _snap_action('path/Tgt')
2557 Вызывает _snap_wire(src, tgt)
2558 Записывает в snap значение self._make([src, tgt])
2559 Цикл — for pin in src._info.output_pins
2560   Вызывает pin.connected_pins.clear()
2561 Записывает в reconnected значение []
2562 Вызывает snap.rollback(None, lambda _: [src, tgt], lambda n: n._info, lambda n: None, lambda out, inp: reconnected.append((out, inp)))
2565 Вызывает self.assertEqual(len(reconnected), 1)
```

<a id="sym-2110028"></a>

## test_delete_stale_removes_unreachable_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2571 · function

```
test_delete_stale_removes_unreachable_node(self)
```

AST · строки 2571–2582

```
2572 Записывает в event значение _snap_event('path/Evt')
2573 Записывает в action значение _snap_action('path/Act')
2574 Записывает в orphan значение _snap_action('path/Orphan')
2575 Вызывает _snap_wire(event, action)
2576 Записывает в snap значение self._make([event, action, orphan])
2577 Записывает в deleted значение []
2578 Вызывает snap.delete_stale(None, lambda _: [event, action, orphan], lambda n: n._info, lambda n: deleted.append(n.get_path_name()))
2580 Вызывает self.assertIn('path/Orphan', deleted)
2581 Вызывает self.assertNotIn('path/Evt', deleted)
2582 Вызывает self.assertNotIn('path/Act', deleted)
```

<a id="sym-2110029"></a>

## test_delete_stale_keeps_all_reachable_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2584 · function

```
test_delete_stale_keeps_all_reachable_nodes(self)
```

AST · строки 2584–2592

```
2585 Записывает в event значение _snap_event('path/Evt')
2586 Записывает в action значение _snap_action('path/Act')
2587 Вызывает _snap_wire(event, action)
2588 Записывает в snap значение self._make([event, action])
2589 Записывает в deleted значение []
2590 Вызывает snap.delete_stale(None, lambda _: [event, action], lambda n: n._info, lambda n: deleted.append(n.get_path_name()))
2592 Вызывает self.assertEqual(deleted, [])
```

<a id="sym-2110030"></a>

## test_delete_stale_removes_old_event_superseded_by_same_type

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_dsl.py, строка 2594 · function

```
test_delete_stale_removes_old_event_superseded_by_same_type(self)
```

AST · строки 2594–2609

```
2595 Записывает в old_evt значение _snap_event('path/OldEvt')
2596 Записывает в old_act значение _snap_action('path/OldAct')
2597 Вызывает _snap_wire(old_evt, old_act)
2598 Записывает в snap значение self._make([old_evt, old_act])
2599 Записывает в new_evt значение _snap_event('path/NewEvt')
2600 Записывает в new_act значение _snap_action('path/NewAct')
2601 Вызывает _snap_wire(new_evt, new_act)
2602 Записывает в all_nodes значение [old_evt, old_act, new_evt, new_act]
2603 Записывает в deleted значение []
2604 Вызывает snap.delete_stale(None, lambda _: all_nodes, lambda n: n._info, lambda n: deleted.append(n.get_path_name()))
2606 Вызывает self.assertIn('path/OldEvt', deleted)
2607 Вызывает self.assertIn('path/OldAct', deleted)
2608 Вызывает self.assertNotIn('path/NewEvt', deleted)
2609 Вызывает self.assertNotIn('path/NewAct', deleted)
```

<a id="sym-2110031"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 11 · function

```
__init__(self, name: str, x: int = 0, y: int = 0)
```

AST · строки 11–14

```
12 Записывает в self.name значение name
13 Записывает в self.x значение x
14 Записывает в self.y значение y
```

<a id="sym-2110032"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 20 · function

```
__init__(self)
```

AST · строки 20–23

```
21 Обновляет self.nodes операцией : list[FakeNode] = с []
22 Обновляет self._out_edges операцией : dict = с {}
23 Обновляет self._pin_counts операцией : dict = с {}
```

<a id="sym-2110033"></a>

## add_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 25 · function

```
FakeNode add_node(self, name: str, x: int = 0, y: int = 0)
```

AST · строки 25–30

```
26 Записывает в node значение FakeNode(name, x, y)
27 Вызывает self.nodes.append(node)
28 Записывает в self._out_edges[id(node)] значение {}
29 Записывает в self._pin_counts[id(node)] значение 0
30 Возвращает node
```

<a id="sym-2110034"></a>

## add_edge

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 32 · function

```
None add_edge(self, src: FakeNode, dst: FakeNode, pin_idx: int = 0)
```

AST · строки 32–34

```
33 Записывает в self._pin_counts[id(src)] значение max(self._pin_counts[id(src)], pin_idx + 1)
34 Вызывает self._out_edges[id(src)].setdefault(pin_idx, []).append(dst)
```

<a id="sym-2110035"></a>

## make_formatter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 36 · function

```
GraphFormatter make_formatter(self)
```

AST · строки 36–52

```
37 Записывает в out_edges значение self._out_edges
38 Записывает в pin_counts значение self._pin_counts
40 Вложенное определение — def set_pos(n, x, y):
44 Возвращает GraphFormatter( get_out_pins=lambda n: [(n, i) for i in range(pin_counts.get(id(n), 0))], get_connected_pins=lambda pin: [ (dst,) for dst in out_edges.get(id(pin[0]), {}).get(pin[1], []) ], get_pin_owner=lambda pin: pin[0], get_node_pos=lambda n: (n.x, n.y), set_node_pos=set_pos, )
```

<a id="sym-2110036"></a>

## make_formatter::set_pos

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 40 · function

```
make_formatter::set_pos(n, x, y)
```

AST · строки 40–42

```
41 Записывает в n.x значение x
42 Записывает в n.y значение y
```

<a id="sym-2110037"></a>

## test_single_node_no_op

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 57 · function

```
test_single_node_no_op(self)
```

AST · строки 57–62

```
58 Операция — """A single node is not moved."""
59 Записывает в g значение FakeGraph()
60 Записывает в a значение g.add_node('a', x=100, y=200)
61 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
62 Вызывает self.assertEqual((a.x, a.y), (100, 200))
```

<a id="sym-2110038"></a>

## test_separates_overlapping

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 64 · function

```
test_separates_overlapping(self)
```

AST · строки 64–74

```
65 Операция — """Nodes stacked at the same position are separated by at least ROW_HEIGHT."""
66 Записывает в g значение FakeGraph()
67 Записывает в nodes значение [g.add_node(name) for name in ('a', 'b', 'c')]
68 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
69 Цикл — for i, node_i in enumerate(nodes)
70   Цикл — for node_j in nodes[i + 1:]
71     Вызывает self.assertTrue( abs(node_i.x - node_j.x) >= GraphFormatter.COL_PADDING or abs(node_i.y - node_j.y) >= GraphFormatter.ROW_PADDING )
```

<a id="sym-2110039"></a>

## test_producer_left_of_consumer

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 76 · function

```
test_producer_left_of_consumer(self)
```

AST · строки 76–83

```
77 Операция — """A connected producer is placed at least COL_WIDTH to the left of its consumer."""
78 Записывает в g значение FakeGraph()
79 Записывает в a значение g.add_node('a')
80 Записывает в b значение g.add_node('b')
81 Вызывает g.add_edge(a, b)
82 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
83 Вызывает self.assertGreaterEqual(b.x - a.x, GraphFormatter.COL_PADDING)
```

<a id="sym-2110040"></a>

## test_chain_ordering

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 85 · function

```
test_chain_ordering(self)
```

AST · строки 85–95

```
86 Операция — """Nodes in a chain a->b->c are each at least COL_WIDTH apart left-to-right."""
87 Записывает в g значение FakeGraph()
88 Записывает в a значение g.add_node('a')
89 Записывает в b значение g.add_node('b')
90 Записывает в c значение g.add_node('c')
91 Вызывает g.add_edge(a, b)
92 Вызывает g.add_edge(b, c)
93 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
94 Вызывает self.assertGreaterEqual(b.x - a.x, GraphFormatter.COL_PADDING)
95 Вызывает self.assertGreaterEqual(c.x - b.x, GraphFormatter.COL_PADDING)
```

<a id="sym-2110041"></a>

## test_respects_anchors

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 97 · function

```
test_respects_anchors(self)
```

AST · строки 97–103

```
98 Операция — """Nodes outside to_arrange are not moved."""
99 Записывает в g значение FakeGraph()
100 Записывает в anchor значение g.add_node('anchor', x=999, y=999)
101 Записывает в mover значение g.add_node('mover')
102 Вызывает g.make_formatter().arrange(g.nodes, {mover})
103 Вызывает self.assertEqual((anchor.x, anchor.y), (999, 999))
```

<a id="sym-2110042"></a>

## test_long_edge_places_nodes_in_separate_columns

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 105 · function

```
test_long_edge_places_nodes_in_separate_columns(self)
```

AST · строки 105–115

```
106 Операция — """A four-node chain results in four distinct x positions."""
107 Записывает в g значение FakeGraph()
108 Записывает в a, b, c, d значение [g.add_node(n) for n in ('a', 'b', 'c', 'd')]
109 Вызывает g.add_edge(a, b)
110 Вызывает g.add_edge(b, c)
111 Вызывает g.add_edge(c, d)
112 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
113 Записывает в xs значение [n.x for n in (a, b, c, d)]
114 Вызывает self.assertEqual(xs, sorted(xs))
115 Вызывает self.assertEqual(len(set(xs)), 4)
```

<a id="sym-2110043"></a>

## test_build_adjacency_single_edge

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 121 · function

```
test_build_adjacency_single_edge(self)
```

AST · строки 121–131

```
122 Операция — """downstream, incoming, and pin_frac are populated for a single connection."""
123 Записывает в g значение FakeGraph()
124 Записывает в a значение g.add_node('a')
125 Записывает в b значение g.add_node('b')
126 Вызывает g.add_edge(a, b)
127 Записывает в formatter значение g.make_formatter()
128 Записывает в adj значение formatter._build_adjacency([a, b], {id(a), id(b)})
129 Вызывает self.assertIn(id(b), adj.downstream[id(a)])
130 Вызывает self.assertEqual(adj.incoming[id(a)], 0)
131 Вызывает self.assertEqual(adj.incoming[id(b)], 1)
```

<a id="sym-2110044"></a>

## test_build_adjacency_duplicate_connections_counted_once

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 133 · function

```
test_build_adjacency_duplicate_connections_counted_once(self)
```

AST · строки 133–142

```
134 Операция — """Multiple pins between the same pair increment incoming only once."""
135 Записывает в g значение FakeGraph()
136 Записывает в a значение g.add_node('a')
137 Записывает в b значение g.add_node('b')
138 Вызывает g.add_edge(a, b, pin_idx=0)
139 Вызывает g.add_edge(a, b, pin_idx=1)
140 Записывает в formatter значение g.make_formatter()
141 Записывает в adj значение formatter._build_adjacency([a, b], {id(a), id(b)})
142 Вызывает self.assertEqual(adj.incoming[id(b)], 1)
```

<a id="sym-2110045"></a>

## test_build_adjacency_pin_fraction_uses_lowest_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 144 · function

```
test_build_adjacency_pin_fraction_uses_lowest_index(self)
```

AST · строки 144–153

```
145 Операция — """When two pins connect the same pair, pin_frac stores the lower fraction."""
146 Записывает в g значение FakeGraph()
147 Записывает в a значение g.add_node('a')
148 Записывает в b значение g.add_node('b')
149 Вызывает g.add_edge(a, b, pin_idx=0)
150 Вызывает g.add_edge(a, b, pin_idx=1)
151 Записывает в formatter значение g.make_formatter()
152 Записывает в adj значение formatter._build_adjacency([a, b], {id(a), id(b)})
153 Вызывает self.assertEqual(adj.pin_frac[(id(a), id(b))], 0.0)
```

<a id="sym-2110046"></a>

## test_assign_layers_chain_depth

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 159 · function

```
test_assign_layers_chain_depth(self)
```

AST · строки 159–170

```
160 Операция — """A three-node chain a->b->c receives depths 0, 1, 2."""
161 Записывает в a, b, c значение 1, 2, 3
162 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {b}, b: {c}, c: set()}, incoming={a: 0, b: 1, c: 1}, pin_frac={}, )
167 Записывает в layers значение GraphFormatter._assign_layers({a, b, c}, adj)
168 Вызывает self.assertEqual(layers.depth[a], 0)
169 Вызывает self.assertEqual(layers.depth[b], 1)
170 Вызывает self.assertEqual(layers.depth[c], 2)
```

<a id="sym-2110047"></a>

## test_assign_layers_upstream_is_inverse_of_downstream

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 172 · function

```
test_assign_layers_upstream_is_inverse_of_downstream(self)
```

AST · строки 172–183

```
173 Операция — """upstream[n] contains exactly the nodes that list n in their downstream."""
174 Записывает в a, b, c значение 1, 2, 3
175 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {b}, b: {c}, c: set()}, incoming={a: 0, b: 1, c: 1}, pin_frac={}, )
180 Записывает в layers значение GraphFormatter._assign_layers({a, b, c}, adj)
181 Вызывает self.assertEqual(layers.upstream[a], set())
182 Вызывает self.assertEqual(layers.upstream[b], {a})
183 Вызывает self.assertEqual(layers.upstream[c], {b})
```

<a id="sym-2110048"></a>

## test_assign_layers_source_node_pulled_adjacent_to_consumer

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 185 · function

```
test_assign_layers_source_node_pulled_adjacent_to_consumer(self)
```

AST · строки 185–195

```
186 Операция — """A source node with no incoming edges is placed one column left of its consumer."""
187 Записывает в a, b, c значение 1, 2, 3
188 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {c}, b: {c}, c: set()}, incoming={a: 0, b: 0, c: 2}, pin_frac={}, )
193 Записывает в layers значение GraphFormatter._assign_layers({a, b, c}, adj)
194 Вызывает self.assertEqual(layers.depth[c], 1)
195 Вызывает self.assertEqual(layers.depth[a], 0)
```

<a id="sym-2110049"></a>

## test_insert_dummy_nodes_short_edge_unchanged

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 201 · function

```
test_insert_dummy_nodes_short_edge_unchanged(self)
```

AST · строки 201–208

```
202 Операция — """An edge spanning one layer produces no dummy nodes."""
203 Записывает в a, b значение 1, 2
204 Записывает в adj значение _NodeAdjacencyMap(downstream={a: {b}, b: set()}, incoming={}, pin_frac={})
205 Записывает в layers значение _NodeDepthMap(depth={a: 0, b: 1}, upstream={a: set(), b: {a}})
206 Записывает в vgraph значение GraphFormatter._insert_dummy_nodes({a, b}, adj, layers)
207 Вызывает self.assertFalse(any(nid < 0 for nid in vgraph.depth))
208 Вызывает self.assertIn(b, vgraph.downstream[a])
```

<a id="sym-2110050"></a>

## test_insert_dummy_nodes_long_edge_inserts_dummy

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 210 · function

```
test_insert_dummy_nodes_long_edge_inserts_dummy(self)
```

AST · строки 210–222

```
211 Операция — """An edge spanning two layers inserts one dummy at the intermediate layer."""
212 Записывает в a, c значение 1, 3
213 Записывает в adj значение _NodeAdjacencyMap(downstream={a: {c}, c: set()}, incoming={}, pin_frac={})
214 Записывает в layers значение _NodeDepthMap(depth={a: 0, c: 2}, upstream={a: set(), c: {a}})
215 Записывает в vgraph значение GraphFormatter._insert_dummy_nodes({a, c}, adj, layers)
216 Записывает в dummies значение [nid for nid in vgraph.depth if nid < 0]
217 Вызывает self.assertEqual(len(dummies), 1)
218 Записывает в dummy значение dummies[0]
219 Вызывает self.assertEqual(vgraph.depth[dummy], 1)
220 Вызывает self.assertNotIn(c, vgraph.downstream[a])
221 Вызывает self.assertIn(dummy, vgraph.downstream[a])
222 Вызывает self.assertIn(c, vgraph.downstream[dummy])
```

<a id="sym-2110051"></a>

## test_insert_dummy_nodes_very_long_edge_inserts_multiple_dummies

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 224 · function

```
test_insert_dummy_nodes_very_long_edge_inserts_multiple_dummies(self)
```

AST · строки 224–232

```
225 Операция — """An edge spanning three layers inserts two dummy nodes."""
226 Записывает в a, d значение 1, 4
227 Записывает в adj значение _NodeAdjacencyMap(downstream={a: {d}, d: set()}, incoming={}, pin_frac={})
228 Записывает в layers значение _NodeDepthMap(depth={a: 0, d: 3}, upstream={a: set(), d: {a}})
229 Записывает в vgraph значение GraphFormatter._insert_dummy_nodes({a, d}, adj, layers)
230 Записывает в dummies значение [nid for nid in vgraph.depth if nid < 0]
231 Вызывает self.assertEqual(len(dummies), 2)
232 Вызывает self.assertEqual(sorted(vgraph.depth[dummy] for dummy in dummies), [1, 2])
```

<a id="sym-2110052"></a>

## test_assign_coordinates_same_column_separated

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 238 · function

```
test_assign_coordinates_same_column_separated(self)
```

AST · строки 238–251

```
239 Операция — """Two nodes in the same column are placed at least ROW_HEIGHT apart."""
240 Записывает в na, nb значение object(), object()
241 Записывает в nid_a, nid_b значение id(na), id(nb)
242 Записывает в node_ids значение {nid_a: na, nid_b: nb}
243 Записывает в layers значение _NodeDepthMap(depth={nid_a: 0, nid_b: 0}, upstream={nid_a: set(), nid_b: set()})
244 Записывает в layout значение _ColumnLayout(col_list=[0], col_order={0: [nid_a, nid_b]})
245 Записывает в formatter значение GraphFormatter( get_out_pins=lambda n: [], get_connected_pins=lambda p: [], get_pin_owner=lambda p: p, get_node_pos=lambda n: (0, 0), set_node_pos=lambda n, x, y: None, )
250 Записывает в positions значение formatter._assign_coordinates(node_ids, {nid_a, nid_b}, layers, layout, {})
251 Вызывает self.assertGreaterEqual(abs(positions[nid_a] - positions[nid_b]), GraphFormatter.ROW_PADDING)
```

<a id="sym-2110053"></a>

## test_assign_coordinates_aligns_with_upstream_y

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 253 · function

```
test_assign_coordinates_aligns_with_upstream_y(self)
```

AST · строки 253–266

```
254 Операция — """A node with a single upstream neighbour is placed at that neighbour's Y."""
255 Записывает в na, nb значение object(), object()
256 Записывает в nid_a, nid_b значение id(na), id(nb)
257 Записывает в node_ids значение {nid_a: na, nid_b: nb}
258 Записывает в layers значение _NodeDepthMap(depth={nid_a: 0, nid_b: 1}, upstream={nid_a: set(), nid_b: {nid_a}})
259 Записывает в layout значение _ColumnLayout(col_list=[0, 1], col_order={0: [nid_a], 1: [nid_b]})
260 Записывает в formatter значение GraphFormatter( get_out_pins=lambda n: [], get_connected_pins=lambda p: [], get_pin_owner=lambda p: p, get_node_pos=lambda n: (0, 400), set_node_pos=lambda n, x, y: None, )
265 Записывает в positions значение formatter._assign_coordinates(node_ids, {nid_b}, layers, layout, {})
266 Вызывает self.assertEqual(positions[nid_b], 400)
```

<a id="sym-2110054"></a>

## test_find_components_single_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 272 · function

```
test_find_components_single_component(self)
```

AST · строки 272–282

```
273 Операция — """A connected chain is one component."""
274 Записывает в a, b, c значение 1, 2, 3
275 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {b}, b: {c}, c: set()}, incoming={a: 0, b: 1, c: 1}, pin_frac={}, )
280 Записывает в comps значение GraphFormatter._find_components({a, b, c}, adj)
281 Вызывает self.assertEqual(len(comps), 1)
282 Вызывает self.assertEqual(comps[0], {a, b, c})
```

<a id="sym-2110055"></a>

## test_find_components_two_disconnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 284 · function

```
test_find_components_two_disconnected(self)
```

AST · строки 284–296

```
285 Операция — """Two disconnected chains produce two components."""
286 Записывает в a, b, c, d значение 1, 2, 3, 4
287 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {b}, b: set(), c: {d}, d: set()}, incoming={a: 0, b: 1, c: 0, d: 1}, pin_frac={}, )
292 Записывает в comps значение GraphFormatter._find_components({a, b, c, d}, adj)
293 Вызывает self.assertEqual(len(comps), 2)
294 Записывает в comp_sets значение [frozenset(comp) for comp in comps]
295 Вызывает self.assertIn(frozenset({a, b}), comp_sets)
296 Вызывает self.assertIn(frozenset({c, d}), comp_sets)
```

<a id="sym-2110056"></a>

## test_find_components_undirected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 298 · function

```
test_find_components_undirected(self)
```

AST · строки 298–309

```
299 Операция — """a→b and a standalone node c produce {a,b} and {c}."""
300 Записывает в a, b, c значение 1, 2, 3
301 Записывает в adj значение _NodeAdjacencyMap( downstream={a: {b}, b: set(), c: set()}, incoming={a: 0, b: 1, c: 0}, pin_frac={}, )
306 Записывает в comps значение GraphFormatter._find_components({a, b, c}, adj)
307 Записывает в comp_sets значение [frozenset(x) for x in comps]
308 Вызывает self.assertIn(frozenset({a, b}), comp_sets)
309 Вызывает self.assertIn(frozenset({c}), comp_sets)
```

<a id="sym-2110057"></a>

## test_arrange_full_component_translates_to_origin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 313 · function

```
test_arrange_full_component_translates_to_origin(self)
```

AST · строки 313–320

```
314 Операция — """A fully-selected component is positioned back at its original bounding box."""
315 Записывает в g значение FakeGraph()
316 Записывает в a значение g.add_node('a', x=500, y=300)
317 Записывает в b значение g.add_node('b', x=700, y=300)
318 Вызывает g.add_edge(a, b)
319 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
320 Вызывает self.assertGreaterEqual(min(a.x, b.x), 500 - 1)
```

<a id="sym-2110058"></a>

## test_arrange_partial_does_not_jump_to_zero

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 322 · function

```
test_arrange_partial_does_not_jump_to_zero(self)
```

AST · строки 322–329

```
323 Операция — """Nodes in a partial selection stay near their anchor, not at x≈0."""
324 Записывает в g значение FakeGraph()
325 Записывает в anchor значение g.add_node('anchor', x=1000, y=0)
326 Записывает в mover значение g.add_node('mover', x=1200, y=0)
327 Вызывает g.add_edge(anchor, mover)
328 Вызывает g.make_formatter().arrange(g.nodes, {mover})
329 Вызывает self.assertGreater(mover.x, GraphFormatter.COL_PADDING)
```

<a id="sym-2110059"></a>

## test_arrange_mixed_full_and_partial

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 331 · function

```
test_arrange_mixed_full_and_partial(self)
```

AST · строки 331–347

```
332 Операция — """Full component translates; partial nodes do not drag the full component out of place."""
333 Записывает в g значение FakeGraph()
335 Записывает в a значение g.add_node('a', x=500, y=0)
336 Записывает в b значение g.add_node('b', x=700, y=0)
337 Вызывает g.add_edge(a, b)
339 Записывает в anchor значение g.add_node('anchor', x=1500, y=0)
340 Записывает в mover значение g.add_node('mover', x=1700, y=0)
341 Вызывает g.add_edge(anchor, mover)
343 Вызывает g.make_formatter().arrange(g.nodes, {a, b, mover})
345 Вызывает self.assertGreaterEqual(min(a.x, b.x), 500 - 1)
347 Вызывает self.assertEqual(anchor.x, 1500)
```

<a id="sym-2110060"></a>

## test_arrange_partial_source_node_stays_near_anchor_y

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 349 · function

```
test_arrange_partial_source_node_stays_near_anchor_y(self)
```

AST · строки 349–356

```
350 Операция — """A source node that feeds into an anchor should stay near the anchor's Y, not jump to 0."""
351 Записывает в g значение FakeGraph()
352 Записывает в mover значение g.add_node('mover', x=0, y=2000)
353 Записывает в anchor значение g.add_node('anchor', x=200, y=2000)
354 Вызывает g.add_edge(mover, anchor)
355 Вызывает g.make_formatter().arrange(g.nodes, {mover})
356 Вызывает self.assertGreater(mover.y, 1000)
```

<a id="sym-2110061"></a>

## test_layout_subgraphs_in_graph_separates_overlapping

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 362 · function

```
test_layout_subgraphs_in_graph_separates_overlapping(self)
```

AST · строки 362–373

```
363 Операция — """Two components at the same position are moved apart."""
364 Записывает в g значение FakeGraph()
365 Записывает в a значение g.add_node('a', x=0, y=0)
366 Записывает в b значение g.add_node('b', x=0, y=0)
367 Записывает в formatter значение g.make_formatter()
368 Записывает в node_ids значение {id(a): a, id(b): b}
369 Вызывает formatter._layout_subgraphs_in_graph([{id(a)}, {id(b)}], [], node_ids, {})
370 Вызывает self.assertTrue( abs(a.x - b.x) >= GraphFormatter.COL_PADDING or abs(a.y - b.y) >= GraphFormatter.ROW_PADDING )
```

<a id="sym-2110062"></a>

## test_layout_subgraphs_in_graph_non_overlapping_x_unchanged

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 375 · function

```
test_layout_subgraphs_in_graph_non_overlapping_x_unchanged(self)
```

AST · строки 375–384

```
376 Операция — """Components with non-overlapping X ranges are not moved."""
377 Записывает в g значение FakeGraph()
378 Записывает в a значение g.add_node('a', x=0, y=0)
379 Записывает в b значение g.add_node('b', x=5000, y=0)
380 Записывает в formatter значение g.make_formatter()
381 Записывает в node_ids значение {id(a): a, id(b): b}
382 Вызывает formatter._layout_subgraphs_in_graph([{id(a)}, {id(b)}], [], node_ids, {})
383 Вызывает self.assertEqual(a.y, 0)
384 Вызывает self.assertEqual(b.y, 0)
```

<a id="sym-2110063"></a>

## test_layout_subgraphs_in_graph_avoids_obstacle

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 386 · function

```
test_layout_subgraphs_in_graph_avoids_obstacle(self)
```

AST · строки 386–396

```
387 Операция — """A full component is moved to the nearest clear slot around a fixed obstacle."""
388 Записывает в g значение FakeGraph()
389 Записывает в a значение g.add_node('a', x=0, y=0)
390 Записывает в formatter значение g.make_formatter()
391 Записывает в node_ids значение {id(a): a}
392 Записывает в obstacle значение _BBox(0, 0, 200, 200)
393 Вызывает formatter._layout_subgraphs_in_graph([{id(a)}], [obstacle], node_ids, {})
395 Записывает в bb значение formatter._nodes_bbox({id(a)}, node_ids, {})
396 Вызывает self.assertTrue(bb.y2 <= 0 or bb.y1 >= 200, 'component still overlaps obstacle')
```

<a id="sym-2110064"></a>

## test_arrange_full_component_avoids_partial_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 398 · function

```
test_arrange_full_component_avoids_partial_component(self)
```

AST · строки 398–421

```
399 Операция — """A fully-selected component is pushed clear of a partial component's footprint."""
400 Записывает в g значение FakeGraph()
402 Записывает в anchor значение g.add_node('anchor', x=0, y=0)
403 Записывает в mover значение g.add_node('mover', x=200, y=0)
404 Вызывает g.add_edge(anchor, mover)
406 Записывает в c значение g.add_node('c', x=0, y=0)
407 Записывает в d значение g.add_node('d', x=200, y=0)
408 Вызывает g.add_edge(c, d)
409 Вызывает g.make_formatter().arrange(g.nodes, {mover, c, d})
411 Вызывает self.assertEqual((anchor.x, anchor.y), (0, 0), 'anchor should not move')
413 Вызывает self.assertEqual(anchor.y, mover.y, 'partial component should not be displaced vertically')
415 Цикл — for full_node in (c, d)
416   Цикл — for fixed_node in (anchor, mover)
417     Вызывает self.assertTrue( abs(full_node.x - fixed_node.x) >= GraphFormatter.COL_PADDING or abs(full_node.y - fixed_node.y) >= GraphFormatter.ROW_PADDING, f'{full_node.name} overlaps {fixed_node.name}' )
```

<a id="sym-2110065"></a>

## test_arrange_two_full_components_do_not_overlap

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_blueprint_layout.py, строка 423 · function

```
test_arrange_two_full_components_do_not_overlap(self)
```

AST · строки 423–439

```
424 Операция — """Two fully-selected disconnected components placed at the same position are separated."""
425 Записывает в g значение FakeGraph()
426 Записывает в a значение g.add_node('a', x=0, y=0)
427 Записывает в b значение g.add_node('b', x=100, y=0)
428 Вызывает g.add_edge(a, b)
429 Записывает в c значение g.add_node('c', x=0, y=0)
430 Записывает в d значение g.add_node('d', x=100, y=0)
431 Вызывает g.add_edge(c, d)
432 Вызывает g.make_formatter().arrange(g.nodes, set(g.nodes))
433 Цикл — for node_a in (a, b)
434   Цикл — for node_c in (c, d)
435     Вызывает self.assertTrue( abs(node_a.x - node_c.x) >= GraphFormatter.COL_PADDING or abs(node_a.y - node_c.y) >= GraphFormatter.ROW_PADDING, f'nodes {node_a.name} and {node_c.name} overlap after arrange' )
```

<a id="sym-2110066"></a>

## _make_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 16 · function

```
unreal.SimpleCurveKey _make_key(time: float, value: float)
```

AST · строки 16–20

```
17 Записывает в key значение unreal.SimpleCurveKey()
18 Вызывает key.set_editor_property('time', time)
19 Вызывает key.set_editor_property('value', value)
20 Возвращает key
```

<a id="sym-2110067"></a>

## create_curve_table

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 24 · function

```
Iterator[unreal.CurveTable] create_curve_table(name: str = 'test_curve_table')
```

AST · строки 24–26

```
25 В контексте — with create_temp_folder() as folder
26   Передаёт управление итератору — yield CurveTableTools.create(folder, name)
```

<a id="sym-2110068"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 32 · function

```
test_create(self)
```

AST · строки 32–35

```
33 Операция — """Ensures we can create a CurveTable asset."""
34 В контексте — with create_curve_table() as curve_table
35   Вызывает self.assertIsInstance(curve_table, unreal.CurveTable)
```

<a id="sym-2110069"></a>

## test_list_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 37 · function

```
test_list_rows(self)
```

AST · строки 37–44

```
38 Операция — """Ensures list_rows reflects rows that have been added."""
39 В контексте — with create_curve_table() as curve_table
40   Записывает в initial_count значение len(list(CurveTableTools.list_rows(curve_table)))
41   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
42   Записывает в rows значение list(CurveTableTools.list_rows(curve_table))
43   Вызывает self.assertIn('TestRow', rows)
44   Вызывает self.assertEqual(len(rows), initial_count + 1)
```

<a id="sym-2110070"></a>

## test_add_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 46 · function

```
test_add_row(self)
```

AST · строки 46–50

```
47 Операция — """Ensures we can add a row and it appears in list_rows."""
48 В контексте — with create_curve_table() as curve_table
49   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
50   Вызывает self.assertIn('TestRow', CurveTableTools.list_rows(curve_table))
```

<a id="sym-2110071"></a>

## test_add_row_default_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 52 · function

```
test_add_row_default_value(self)
```

AST · строки 52–58

```
53 Операция — """Ensures the default value is applied when adding a row."""
54 В контексте — with create_curve_table() as curve_table
55   Вызывает CurveTableTools.add_row(curve_table, 'TestRow', default_value=5.0)
56   Записывает в _, sampled значение unreal.DataTableFunctionLibrary.evaluate_curve_table_row( curve_table, 'TestRow', 999.0, '')
58   Вызывает self.assertAlmostEqual(sampled, 5.0, places=4)
```

<a id="sym-2110072"></a>

## test_add_row_duplicate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 60 · function

```
test_add_row_duplicate(self)
```

AST · строки 60–67

```
61 Операция — """Ensures adding a duplicate row name fails gracefully."""
62 В контексте — with create_curve_table() as curve_table
63   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
64   Записывает в num_rows значение len(CurveTableTools.list_rows(curve_table))
65   В контексте — with self.assertToolRaisesRuntimeError()
66     Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
67   Вызывает self.assertEqual(num_rows, len(CurveTableTools.list_rows(curve_table)))
```

<a id="sym-2110073"></a>

## test_remove_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 69 · function

```
test_remove_row(self)
```

AST · строки 69–75

```
70 Операция — """Ensures we can remove a row and it no longer appears in list_rows."""
71 В контексте — with create_curve_table() as curve_table
72   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
73   Вызывает self.assertIn('TestRow', CurveTableTools.list_rows(curve_table))
74   Вызывает CurveTableTools.remove_row(curve_table, 'TestRow')
75   Вызывает self.assertNotIn('TestRow', CurveTableTools.list_rows(curve_table))
```

<a id="sym-2110074"></a>

## test_remove_row_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 77 · function

```
test_remove_row_nonexistent(self)
```

AST · строки 77–81

```
78 Операция — """Ensures removing a nonexistent row fails gracefully."""
79 В контексте — with create_curve_table() as curve_table
80   В контексте — with self.assertToolRaisesRuntimeError()
81     Вызывает CurveTableTools.remove_row(curve_table, 'DoesNotExist')
```

<a id="sym-2110075"></a>

## test_rename_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 83 · function

```
test_rename_row(self)
```

AST · строки 83–90

```
84 Операция — """Ensures renaming a row updates list_rows correctly."""
85 В контексте — with create_curve_table() as curve_table
86   Вызывает CurveTableTools.add_row(curve_table, 'OldName')
87   Вызывает CurveTableTools.rename_row(curve_table, 'OldName', 'NewName')
88   Записывает в rows значение CurveTableTools.list_rows(curve_table)
89   Вызывает self.assertIn('NewName', rows)
90   Вызывает self.assertNotIn('OldName', rows)
```

<a id="sym-2110076"></a>

## test_rename_row_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 92 · function

```
test_rename_row_nonexistent(self)
```

AST · строки 92–96

```
93 Операция — """Ensures renaming a nonexistent row fails gracefully."""
94 В контексте — with create_curve_table() as curve_table
95   В контексте — with self.assertToolRaisesRuntimeError()
96     Вызывает CurveTableTools.rename_row(curve_table, 'DoesNotExist', 'NewName')
```

<a id="sym-2110077"></a>

## test_rename_row_duplicate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 98 · function

```
test_rename_row_duplicate(self)
```

AST · строки 98–104

```
99 Операция — """Ensures renaming to an existing row name fails gracefully."""
100 В контексте — with create_curve_table() as curve_table
101   Вызывает CurveTableTools.add_row(curve_table, 'Row1')
102   Вызывает CurveTableTools.add_row(curve_table, 'Row2')
103   В контексте — with self.assertToolRaisesRuntimeError()
104     Вызывает CurveTableTools.rename_row(curve_table, 'Row1', 'Row2')
```

<a id="sym-2110078"></a>

## test_set_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 106 · function

```
test_set_keys(self)
```

AST · строки 106–115

```
107 Операция — """Ensures set_keys replaces all keys in a row."""
108 В контексте — with create_curve_table() as curve_table
109   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
110   Вызывает CurveTableTools.add_key(curve_table, 'TestRow', _make_key(0.0, 1.0))
111   Записывает в new_keys значение [_make_key(2.0, 3.0), _make_key(4.0, 5.0)]
112   Вызывает self.assertTrue(CurveTableTools.set_keys(curve_table, 'TestRow', new_keys))
113   Записывает в keys значение CurveTableTools.get_keys(curve_table, 'TestRow')
114   Вызывает self.assertEqual(len(keys), 2)
115   Вызывает self.assertFalse(any(abs(k.get_editor_property('time') - 0.0) < 1e-6 for k in keys))
```

<a id="sym-2110079"></a>

## test_add_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 117 · function

```
test_add_key(self)
```

AST · строки 117–125

```
118 Операция — """Ensures we can add a key and it appears in get_keys with the correct values."""
119 В контексте — with create_curve_table() as curve_table
120   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
121   Вызывает self.assertTrue(CurveTableTools.add_key(curve_table, 'TestRow', _make_key(0.0, 1.0)))
122   Записывает в keys значение CurveTableTools.get_keys(curve_table, 'TestRow')
123   Вызывает self.assertEqual(len(keys), 1)
124   Вызывает self.assertAlmostEqual(keys[0].get_editor_property('time'), 0.0, places=4)
125   Вызывает self.assertAlmostEqual(keys[0].get_editor_property('value'), 1.0, places=4)
```

<a id="sym-2110080"></a>

## test_get_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 127 · function

```
test_get_keys(self)
```

AST · строки 127–134

```
128 Операция — """Ensures get_keys returns all keys added to a row."""
129 В контексте — with create_curve_table() as curve_table
130   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
131   Вызывает CurveTableTools.add_key(curve_table, 'TestRow', _make_key(0.0, 1.0))
132   Вызывает CurveTableTools.add_key(curve_table, 'TestRow', _make_key(1.0, 2.0))
133   Записывает в keys значение CurveTableTools.get_keys(curve_table, 'TestRow')
134   Вызывает self.assertEqual(len(keys), 2)
```

<a id="sym-2110081"></a>

## test_get_keys_empty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 136 · function

```
test_get_keys_empty(self)
```

AST · строки 136–141

```
137 Операция — """Ensures get_keys returns an empty list for a new row."""
138 В контексте — with create_curve_table() as curve_table
139   Вызывает CurveTableTools.add_row(curve_table, 'TestRow')
140   Записывает в keys значение CurveTableTools.get_keys(curve_table, 'TestRow')
141   Вызывает self.assertEqual(list(keys), [])
```

<a id="sym-2110082"></a>

## test_add_key_nonexistent_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 143 · function

```
test_add_key_nonexistent_row(self)
```

AST · строки 143–147

```
144 Операция — """Ensures add_key raises an error for a row that does not exist."""
145 В контексте — with create_curve_table() as curve_table
146   В контексте — with self.assertToolRaisesRuntimeError()
147     Вызывает CurveTableTools.add_key(curve_table, 'DoesNotExist', _make_key(0.0, 1.0))
```

<a id="sym-2110083"></a>

## test_set_keys_nonexistent_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 149 · function

```
test_set_keys_nonexistent_row(self)
```

AST · строки 149–153

```
150 Операция — """Ensures set_keys raises an error for a row that does not exist."""
151 В контексте — with create_curve_table() as curve_table
152   В контексте — with self.assertToolRaisesRuntimeError()
153     Вызывает CurveTableTools.set_keys(curve_table, 'DoesNotExist', [_make_key(0.0, 1.0)])
```

<a id="sym-2110084"></a>

## test_get_keys_nonexistent_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 155 · function

```
test_get_keys_nonexistent_row(self)
```

AST · строки 155–159

```
156 Операция — """Ensures get_keys raises an error for a row that does not exist."""
157 В контексте — with create_curve_table() as curve_table
158   В контексте — with self.assertToolRaisesRuntimeError()
159     Вызывает CurveTableTools.get_keys(curve_table, 'DoesNotExist')
```

<a id="sym-2110085"></a>

## test_keys_preserved_across_rename

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 161 · function

```
test_keys_preserved_across_rename(self)
```

AST · строки 161–168

```
162 Операция — """Ensures key data is preserved when a row is renamed."""
163 В контексте — with create_curve_table() as curve_table
164   Вызывает CurveTableTools.add_row(curve_table, 'OldName')
165   Вызывает CurveTableTools.add_key(curve_table, 'OldName', _make_key(0.0, 42.0))
166   Вызывает CurveTableTools.rename_row(curve_table, 'OldName', 'NewName')
167   Записывает в keys значение CurveTableTools.get_keys(curve_table, 'NewName')
168   Вызывает self.assertEqual(len(keys), 1)
```

<a id="sym-2110086"></a>

## test_import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 170 · function

```
test_import_file(self)
```

AST · строки 170–190

```
171 Операция — """Ensures import_file populates a CurveTable from CSV times and values."""
174 Записывает в csv_content значение '---,0.0,1.0,2.0\nCurveA,10.0,20.0,30.0\nCurveB,5.0,15.0,25.0\n'
175 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
176   Записывает в path значение os.path.join(tmp_dir, 'curves.csv')
177   В контексте — with open(path, 'w') as f
178     Вызывает f.write(csv_content)
179   Записывает в result значение CurveTableTools.import_file(folder, 'ImportedCurves', path, unreal.RichCurveInterpMode.RCIM_LINEAR)
181   Вызывает self.assertEqual(len(result), 1)
182   Записывает в table значение result[0]
183   Вызывает self.assertIsInstance(table, unreal.CurveTable)
184   Вызывает self.assertEqual(set(CurveTableTools.list_rows(table)), {'CurveA', 'CurveB'})
185   Записывает в keys_a значение CurveTableTools.get_keys(table, 'CurveA')
186   Вызывает self.assertEqual(len(keys_a), 3)
187   Вызывает self.assertAlmostEqual(keys_a[0].get_editor_property('time'), 0.0, places=4)
188   Вызывает self.assertAlmostEqual(keys_a[0].get_editor_property('value'), 10.0, places=4)
189   Вызывает self.assertAlmostEqual(keys_a[2].get_editor_property('time'), 2.0, places=4)
190   Вызывает self.assertAlmostEqual(keys_a[2].get_editor_property('value'), 30.0, places=4)
```

<a id="sym-2110087"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 192 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 192–200

```
193 Операция — """Ensures import_file rejects file extensions CSVImportFactory does not declare."""
194 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
195   Записывает в path значение os.path.join(tmp_dir, 'curves.json')
196   В контексте — with open(path, 'w') as f
197     Вызывает f.write('{}')
198   В контексте — with self.assertToolRaisesRuntimeError()
199     Вызывает CurveTableTools.import_file(folder, 'NotCurves', path, unreal.RichCurveInterpMode.RCIM_LINEAR)
```

<a id="sym-2110088"></a>

## test_import_file_rejects_cubic

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_curve_table.py, строка 202 · function

```
test_import_file_rejects_cubic(self)
```

AST · строки 202–213

```
203 Операция — """Ensures import_file rejects RCIM_CUBIC because RichCurves tables
    are not editable by the rest of CurveTableTools."""
205 Записывает в csv_content значение '---,0.0,1.0\nRow,1.0,2.0\n'
206 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
207   Записывает в path значение os.path.join(tmp_dir, 'curves.csv')
208   В контексте — with open(path, 'w') as f
209     Вызывает f.write(csv_content)
210   В контексте — with self.assertToolRaisesRuntimeError()
211     Вызывает CurveTableTools.import_file( folder, 'CubicCurves', path, unreal.RichCurveInterpMode.RCIM_CUBIC)
```

<a id="sym-2110089"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_asset.py, строка 14 · function

```
test_create(self)
```

AST · строки 14–19

```
15 Операция — """Ensures that we can create a data asset."""
16 В контексте — with create_temp_folder() as test_folder
17   Записывает в data_asset значение DataAssetTools.create( test_folder, 'test', unreal.InputAction.static_class())
19   Вызывает self.assertIsInstance(data_asset, unreal.InputAction)
```

<a id="sym-2110090"></a>

## test_create_invalid_type

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_asset.py, строка 21 · function

```
test_create_invalid_type(self)
```

AST · строки 21–25

```
22 Операция — """Ensures create raises an error when asset_type is not a DataAsset subclass."""
23 В контексте — with create_temp_folder() as test_folder
24   В контексте — with self.assertToolRaisesRuntimeError()
25     Вызывает DataAssetTools.create(test_folder, 'test', unreal.Actor.static_class())
```

<a id="sym-2110091"></a>

## create_data_table

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 18 · function

```
Iterator[unreal.DataTable] create_data_table(name: str = 'test_data_table')
```

AST · строки 18–20

```
19 В контексте — with create_temp_folder() as folder
20   Передаёт управление итератору — yield DataTableTools.create(folder, name, unreal.AttributeMetaData.static_struct())
```

<a id="sym-2110092"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 26 · function

```
test_create(self)
```

AST · строки 26–30

```
27 Операция — """Ensures we can create a DataTable asset."""
28 В контексте — with create_data_table() as data_table
29   Вызывает self.assertIsInstance(data_table, unreal.DataTable)
30   Вызывает self.assertEqual(list(DataTableTools.list_rows(data_table)), [])
```

<a id="sym-2110093"></a>

## test_get_schema

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 32 · function

```
test_get_schema(self)
```

AST · строки 32–40

```
33 Операция — """Ensures get_schema returns all column names as a JSON string."""
34 В контексте — with create_data_table() as data_table
35   Записывает в schema значение DataTableTools.get_schema(data_table)
36   Вызывает self.assertIsInstance(schema, str)
37   Записывает в cols значение json.loads(schema)
38   Вызывает self.assertEqual( set(cols.keys()), {'baseValue', 'minValue', 'maxValue', 'derivedAttributeInfo', 'bCanStack'})
```

<a id="sym-2110094"></a>

## test_add_list_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 42 · function

```
test_add_list_rows(self)
```

AST · строки 42–47

```
43 Операция — """Ensures list_rows reflects rows that have been added."""
44 В контексте — with create_data_table() as data_table
45   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
46   Записывает в rows значение DataTableTools.list_rows(data_table)
47   Вызывает self.assertEqual(rows, ['RowA', 'RowB'])
```

<a id="sym-2110095"></a>

## test_add_rows_duplicate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 49 · function

```
test_add_rows_duplicate(self)
```

AST · строки 49–54

```
50 Операция — """Ensures adding a row name that already exists in the table raises an error."""
51 В контексте — with create_data_table() as data_table
52   Вызывает DataTableTools.add_rows(data_table, ['TestRow'])
53   В контексте — with self.assertToolRaisesRuntimeError()
54     Вызывает DataTableTools.add_rows(data_table, ['TestRow'])
```

<a id="sym-2110096"></a>

## test_add_rows_duplicate_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 56 · function

```
test_add_rows_duplicate_names(self)
```

AST · строки 56–60

```
57 Операция — """Ensures add_rows raises an error when the input list contains duplicate names."""
58 В контексте — with create_data_table() as data_table
59   В контексте — with self.assertToolRaisesRuntimeError()
60     Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB', 'RowA'])
```

<a id="sym-2110097"></a>

## test_remove_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 62 · function

```
test_remove_rows(self)
```

AST · строки 62–68

```
63 Операция — """Ensures we can remove rows and they no longer appear in list_rows."""
64 В контексте — with create_data_table() as data_table
65   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB', 'RowC'])
66   Вызывает DataTableTools.remove_rows(data_table, ['RowA', 'RowB'])
67   Записывает в rows значение DataTableTools.list_rows(data_table)
68   Вызывает self.assertEqual(rows, ['RowC'])
```

<a id="sym-2110098"></a>

## test_remove_rows_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 70 · function

```
test_remove_rows_nonexistent(self)
```

AST · строки 70–74

```
71 Операция — """Ensures removing a nonexistent row raises an error."""
72 В контексте — with create_data_table() as data_table
73   В контексте — with self.assertToolRaisesRuntimeError()
74     Вызывает DataTableTools.remove_rows(data_table, ['DoesNotExist'])
```

<a id="sym-2110099"></a>

## test_remove_rows_duplicate_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 76 · function

```
test_remove_rows_duplicate_names(self)
```

AST · строки 76–81

```
77 Операция — """Ensures remove_rows raises an error when the input list contains duplicate names."""
78 В контексте — with create_data_table() as data_table
79   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
80   В контексте — with self.assertToolRaisesRuntimeError()
81     Вызывает DataTableTools.remove_rows(data_table, ['RowA', 'RowB', 'RowA'])
```

<a id="sym-2110100"></a>

## test_rename_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 83 · function

```
test_rename_rows(self)
```

AST · строки 83–89

```
84 Операция — """Ensures rows can be renamed and the new names appear in list_rows."""
85 В контексте — with create_data_table() as data_table
86   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB', 'RowC'])
87   Вызывает DataTableTools.rename_rows(data_table, {'RowA': 'RowX', 'RowB': 'RowY'})
88   Записывает в rows значение DataTableTools.list_rows(data_table)
89   Вызывает self.assertEqual(rows, ['RowX', 'RowY', 'RowC'])
```

<a id="sym-2110101"></a>

## test_rename_rows_preserves_data

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 91 · function

```
test_rename_rows_preserves_data(self)
```

AST · строки 91–98

```
92 Операция — """Ensures renaming a row does not change its column values."""
93 В контексте — with create_data_table() as data_table
94   Вызывает DataTableTools.add_rows(data_table, ['RowA'])
95   Вызывает DataTableTools.set_rows(data_table, json.dumps({'RowA': {'baseValue': 7.0}}))
96   Вызывает DataTableTools.rename_rows(data_table, {'RowA': 'RowRenamed'})
97   Записывает в result значение json.loads(DataTableTools.get_rows(data_table, ['RowRenamed']))
98   Вызывает self.assertAlmostEqual(result['RowRenamed']['baseValue'], 7.0)
```

<a id="sym-2110102"></a>

## test_rename_rows_swap

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 100 · function

```
test_rename_rows_swap(self)
```

AST · строки 100–111

```
101 Операция — """Ensures two rows can have their names swapped."""
102 В контексте — with create_data_table() as data_table
103   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
104   Вызывает DataTableTools.set_rows(data_table, json.dumps({ 'RowA': {'baseValue': 1.0}, 'RowB': {'baseValue': 2.0}, }))
108   Вызывает DataTableTools.rename_rows(data_table, {'RowA': 'RowB', 'RowB': 'RowA'})
109   Записывает в result значение json.loads(DataTableTools.get_rows(data_table, ['RowA', 'RowB']))
110   Вызывает self.assertAlmostEqual(result['RowA']['baseValue'], 2.0)
111   Вызывает self.assertAlmostEqual(result['RowB']['baseValue'], 1.0)
```

<a id="sym-2110103"></a>

## test_rename_rows_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 113 · function

```
test_rename_rows_nonexistent(self)
```

AST · строки 113–117

```
114 Операция — """Ensures renaming a row that does not exist raises an error."""
115 В контексте — with create_data_table() as data_table
116   В контексте — with self.assertToolRaisesRuntimeError()
117     Вызывает DataTableTools.rename_rows(data_table, {'DoesNotExist': 'NewName'})
```

<a id="sym-2110104"></a>

## test_rename_rows_conflict

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 119 · function

```
test_rename_rows_conflict(self)
```

AST · строки 119–124

```
120 Операция — """Ensures renaming to a name already in use by another row raises an error."""
121 В контексте — with create_data_table() as data_table
122   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
123   В контексте — with self.assertToolRaisesRuntimeError()
124     Вызывает DataTableTools.rename_rows(data_table, {'RowA': 'RowB'})
```

<a id="sym-2110105"></a>

## test_rename_rows_duplicate_new_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 126 · function

```
test_rename_rows_duplicate_new_names(self)
```

AST · строки 126–131

```
127 Операция — """Ensures renaming two rows to the same new name raises an error."""
128 В контексте — with create_data_table() as data_table
129   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
130   В контексте — with self.assertToolRaisesRuntimeError()
131     Вызывает DataTableTools.rename_rows(data_table, {'RowA': 'RowX', 'RowB': 'RowX'})
```

<a id="sym-2110106"></a>

## test_get_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 133 · function

```
test_get_rows(self)
```

AST · строки 133–143

```
134 Операция — """Ensures get_rows returns only the requested rows with the correct columns."""
135 В контексте — with create_data_table() as data_table
136   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB', 'RowC'])
137   Записывает в result значение json.loads(DataTableTools.get_rows(data_table, ['RowA', 'RowB']))
138   Вызывает self.assertIsInstance(result, dict)
139   Вызывает self.assertIn('RowA', result)
140   Вызывает self.assertIn('RowB', result)
141   Вызывает self.assertNotIn('RowC', result)
142   Вызывает self.assertIn('bCanStack', result['RowA'])
143   Вызывает self.assertIn('derivedAttributeInfo', result['RowA'])
```

<a id="sym-2110107"></a>

## test_get_rows_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 145 · function

```
test_get_rows_nonexistent(self)
```

AST · строки 145–149

```
146 Операция — """Ensures get_rows raises an error for a missing row."""
147 В контексте — with create_data_table() as data_table
148   В контексте — with self.assertToolRaisesRuntimeError()
149     Вызывает DataTableTools.get_rows(data_table, ['DoesNotExist'])
```

<a id="sym-2110108"></a>

## test_deprecated_column

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 151 · function

```
test_deprecated_column(self)
```

AST · строки 151–179

```
152 Операция — """Ensures operations behave correctly when a column is deprecated after table creation."""
153 В контексте — with create_data_table() as data_table
154   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
155   Вызывает DataTableTools.set_rows(data_table, json.dumps({ 'RowA': {'baseValue': 1.0, 'bCanStack': True}, 'RowB': {'baseValue': 2.0}, }))
161   Записывает в full_schema значение json.loads(DataTableTools.get_schema(data_table))
162   Записывает в reduced_schema значение json.dumps({k: v for k, v in full_schema.items() if k != 'bCanStack'})
164   В контексте — with patch.object(DataTableTools, 'get_schema', return_value=reduced_schema): # get_rows must not expose the deprecated column.
166     Записывает в result значение json.loads(DataTableTools.get_rows(data_table, ['RowA']))
167     Вызывает self.assertNotIn('bCanStack', result['RowA'])
168     Вызывает self.assertAlmostEqual(result['RowA']['baseValue'], 1.0)
171     В контексте — with self.assertToolRaisesRuntimeError()
172       Вызывает DataTableTools.set_rows( data_table, json.dumps({'RowA': {'bCanStack': False}}))
177     Вызывает DataTableTools.add_rows(data_table, ['RowC'])
178     Вызывает DataTableTools.rename_rows(data_table, {'RowC': 'RowD'})
179     Вызывает self.assertIn('RowD', DataTableTools.list_rows(data_table))
```

<a id="sym-2110109"></a>

## test_set_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 181 · function

```
test_set_rows(self)
```

AST · строки 181–192

```
182 Операция — """Ensures set_rows updates row data and can set multiple rows at once."""
183 В контексте — with create_data_table() as data_table
184   Вызывает DataTableTools.add_rows(data_table, ['RowA', 'RowB'])
185   Вызывает DataTableTools.set_rows(data_table, json.dumps({ 'RowA': {'baseValue': 5.0, 'bCanStack': True}, 'RowB': {'baseValue': 3.0}, }))
189   Записывает в result значение json.loads(DataTableTools.get_rows(data_table, ['RowA', 'RowB']))
190   Вызывает self.assertAlmostEqual(result['RowA']['baseValue'], 5.0)
191   Вызывает self.assertEqual(result['RowA']['bCanStack'], True)
192   Вызывает self.assertAlmostEqual(result['RowB']['baseValue'], 3.0)
```

<a id="sym-2110110"></a>

## test_set_rows_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 194 · function

```
test_set_rows_nonexistent(self)
```

AST · строки 194–198

```
195 Операция — """Ensures set_rows raises an error for a missing row."""
196 В контексте — with create_data_table() as data_table
197   В контексте — with self.assertToolRaisesRuntimeError()
198     Вызывает DataTableTools.set_rows(data_table, json.dumps({'DoesNotExist': {}}))
```

<a id="sym-2110111"></a>

## test_set_rows_invalid_json

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 200 · function

```
test_set_rows_invalid_json(self)
```

AST · строки 200–209

```
201 Операция — """Ensures set_rows raises an error for invalid JSON input."""
202 В контексте — with create_data_table() as data_table
203   Вызывает DataTableTools.add_rows(data_table, ['TestRow'])
204   Цикл — for bad_value in ('not json', '[]', '42', '"hello"', 'null')
205     В контексте — with self.assertToolRaisesRuntimeError()
206       Вызывает DataTableTools.set_rows(data_table, bad_value)
208   В контексте — with self.assertToolRaisesRuntimeError()
209     Вызывает DataTableTools.set_rows(data_table, json.dumps({'TestRow': 'not an object'}))
```

<a id="sym-2110112"></a>

## test_set_rows_invalid_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 211 · function

```
test_set_rows_invalid_properties(self)
```

AST · строки 211–217

```
212 Операция — """Ensures set_rows raises an error when properties don't match the schema."""
213 В контексте — with create_data_table() as data_table
214   Вызывает DataTableTools.add_rows(data_table, ['TestRow'])
215   В контексте — with self.assertToolRaisesRuntimeError()
216     Вызывает DataTableTools.set_rows( data_table, json.dumps({'TestRow': {'nonExistentColumn': 'value'}}))
```

<a id="sym-2110113"></a>

## test_search_row_structs_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 219 · function

```
test_search_row_structs_name(self)
```

AST · строки 219–222

```
220 Операция — """Ensures search_row_structs filters by name wildcard."""
221 Записывает в structs значение DataTableTools.search_row_structs('AttributeMetaData')
222 Вызывает self.assertIn(unreal.AttributeMetaData.static_struct(), structs)
```

<a id="sym-2110114"></a>

## test_search_row_structs_no_matches

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 224 · function

```
test_search_row_structs_no_matches(self)
```

AST · строки 224–227

```
225 Операция — """Ensures search_row_structs returns an empty list when nothing matches."""
226 Записывает в structs значение DataTableTools.search_row_structs('ZZZNoSuchStruct')
227 Вызывает self.assertEqual(structs, [])
```

<a id="sym-2110115"></a>

## test_search_row_structs_default

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 229 · function

```
test_search_row_structs_default(self)
```

AST · строки 229–233

```
230 Операция — """Ensures search_row_structs returns results when called with no arguments."""
231 Записывает в structs значение DataTableTools.search_row_structs()
232 Вызывает self.assertGreater(len(structs), 0)
233 Вызывает self.assertIn(unreal.AttributeMetaData.static_struct(), structs)
```

<a id="sym-2110116"></a>

## test_import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 235 · function

```
test_import_file(self)
```

AST · строки 235–251

```
236 Операция — """Ensures import_file populates a DataTable from CSV row values."""
237 Записывает в csv_content значение '---,baseValue\nRowA,1.5\nRowB,2.5\n'
238 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
239   Записывает в path значение os.path.join(tmp_dir, 'data.csv')
240   В контексте — with open(path, 'w') as f
241     Вызывает f.write(csv_content)
242   Записывает в result значение DataTableTools.import_file( folder, 'ImportedTable', path, unreal.AttributeMetaData.static_struct())
245   Вызывает self.assertEqual(len(result), 1)
246   Записывает в table значение result[0]
247   Вызывает self.assertIsInstance(table, unreal.DataTable)
248   Вызывает self.assertEqual(set(DataTableTools.list_rows(table)), {'RowA', 'RowB'})
249   Записывает в rows значение json.loads(DataTableTools.get_rows(table, ['RowA', 'RowB']))
250   Вызывает self.assertAlmostEqual(rows['RowA']['baseValue'], 1.5, places=4)
251   Вызывает self.assertAlmostEqual(rows['RowB']['baseValue'], 2.5, places=4)
```

<a id="sym-2110117"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_data_table.py, строка 253 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 253–262

```
254 Операция — """Ensures import_file rejects file extensions CSVImportFactory does not declare."""
255 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
256   Записывает в path значение os.path.join(tmp_dir, 'data.json')
257   В контексте — with open(path, 'w') as f
258     Вызывает f.write('{}')
259   В контексте — with self.assertToolRaisesRuntimeError()
260     Вызывает DataTableTools.import_file( folder, 'NotATable', path, unreal.AttributeMetaData.static_struct())
```

<a id="sym-2110118"></a>

## create_material_with_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 12 · function

```
unreal.Material create_material_with_params(folder: str, name: str)
```

AST · строки 12–32

```
13 Операция — """Creates a material with a scalar and vector parameter wired to material outputs.

    Exported for use by test_material_instance.py.
    """
17 Записывает в mat значение MaterialTools.create_material(folder, name)
19 Записывает в scalar значение MaterialTools.add_expression( mat, unreal.MaterialExpressionScalarParameter.static_class(), x=-400, y=0)
21 Вызывает scalar.set_editor_property('parameter_name', 'TestScalar')
22 Вызывает scalar.set_editor_property('default_value', 0.5)
24 Записывает в vector значение MaterialTools.add_expression( mat, unreal.MaterialExpressionVectorParameter.static_class(), x=-400, y=100)
26 Вызывает vector.set_editor_property('parameter_name', 'TestVector')
27 Вызывает vector.set_editor_property('default_value', unreal.LinearColor(r=1.0, g=1.0, b=1.0, a=1.0))
29 Вызывает MaterialTools.connect_to_output(scalar, '', unreal.MaterialProperty.MP_ROUGHNESS)
30 Вызывает MaterialTools.connect_to_output(vector, 'RGB', unreal.MaterialProperty.MP_BASE_COLOR)
31 Вызывает MaterialTools.recompile(mat)
32 Возвращает mat
```

<a id="sym-2110119"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 38 · function

```
setUp(self)
```

AST · строки 38–45

```
39 Вызывает super().setUp()
43 Записывает в self._stack значение ExitStack()
44 Записывает в self.folder значение self._stack.enter_context(create_temp_folder())
45 Записывает в self.mat значение MaterialTools.create_material(self.folder, 'Mat')
```

<a id="sym-2110120"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 47 · function

```
tearDown(self)
```

AST · строки 47–50

```
48 Записывает в self.mat значение None
49 Вызывает self._stack.close()
50 Вызывает super().tearDown()
```

<a id="sym-2110121"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 52 · function

```
test_create(self)
```

AST · строки 52–54

```
53 Операция — """Ensures that we can create a Material asset."""
54 Вызывает self.assertIsInstance(self.mat, unreal.Material)
```

<a id="sym-2110122"></a>

## test_create_parameter_collection

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 56 · function

```
test_create_parameter_collection(self)
```

AST · строки 56–61

```
57 Операция — """Ensures that we can create a MaterialParameterCollection asset."""
58 Записывает в mpc значение MaterialTools.create_parameter_collection(self.folder, 'MPC')
59 Вызывает self.assertIsInstance(mpc, unreal.MaterialParameterCollection)
60 Вызывает self.assertEqual(len(mpc.get_editor_property('scalar_parameters')), 0)
61 Вызывает self.assertEqual(len(mpc.get_editor_property('vector_parameters')), 0)
```

<a id="sym-2110123"></a>

## test_list_expression_classes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 63 · function

```
test_list_expression_classes(self)
```

AST · строки 63–66

```
64 Операция — """Ensures that list_expression_classes returns a non-empty list of class paths."""
65 Записывает в classes значение MaterialTools.list_expression_classes(self.mat)
66 Вызывает self.assertGreater(len(classes), 0)
```

<a id="sym-2110124"></a>

## test_list_expression_classes_search

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 68 · function

```
test_list_expression_classes_search(self)
```

AST · строки 68–73

```
69 Операция — """Ensures that the search filter narrows results to matching class names."""
70 Записывает в all_classes значение MaterialTools.list_expression_classes(self.mat)
71 Записывает в filtered значение MaterialTools.list_expression_classes(self.mat, search='Multiply')
72 Вызывает self.assertGreater(len(all_classes), len(filtered))
73 Вызывает self.assertTrue(all('multiply' in c.export_text().lower() for c in filtered))
```

<a id="sym-2110125"></a>

## test_list_expression_classes_excludes_function_only_for_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 75 · function

```
test_list_expression_classes_excludes_function_only_for_material(self)
```

AST · строки 75–80

```
76 Операция — """Ensures that FunctionInput/Output are excluded when context is a Material."""
77 Записывает в classes значение MaterialTools.list_expression_classes(self.mat)
78 Записывает в names значение [c.export_text() for c in classes]
79 Вызывает self.assertFalse(any('FunctionInput' in n for n in names))
80 Вызывает self.assertFalse(any('FunctionOutput' in n for n in names))
```

<a id="sym-2110126"></a>

## test_list_expression_classes_wrong_type_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 82 · function

```
test_list_expression_classes_wrong_type_raises(self)
```

AST · строки 82–85

```
83 Операция — """Ensures that passing a non-Material/MaterialFunction raises an error."""
84 В контексте — with self.assertToolRaisesRuntimeError()
85   Вызывает MaterialTools.list_expression_classes(unreal.Actor())
```

<a id="sym-2110127"></a>

## test_add_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 87 · function

```
test_add_expression(self)
```

AST · строки 87–91

```
88 Операция — """Ensures that we can add an expression node to a material."""
89 Записывает в expr значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
91 Вызывает self.assertIsInstance(expr, unreal.MaterialExpressionConstant)
```

<a id="sym-2110128"></a>

## test_add_expression_position

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 93 · function

```
test_add_expression_position(self)
```

AST · строки 93–98

```
94 Операция — """Ensures that the x/y position is applied to the created expression node."""
95 Записывает в expr значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class(), x=-300, y=150)
97 Вызывает self.assertEqual(expr.get_editor_property('material_expression_editor_x'), -300)
98 Вызывает self.assertEqual(expr.get_editor_property('material_expression_editor_y'), 150)
```

<a id="sym-2110129"></a>

## test_add_expression_invalid_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 100 · function

```
test_add_expression_invalid_class(self)
```

AST · строки 100–103

```
101 Операция — """Ensures that passing a non-MaterialExpression class raises an error."""
102 В контексте — with self.assertToolRaisesRuntimeError()
103   Вызывает MaterialTools.add_expression(self.mat, unreal.Actor.static_class())
```

<a id="sym-2110130"></a>

## test_add_expression_function_only_class_raises_on_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 105 · function

```
test_add_expression_function_only_class_raises_on_material(self)
```

AST · строки 105–110

```
106 Операция — """Ensures that adding a function-only expression to a Material raises an error."""
107 Цикл — for cls in (unreal.MaterialExpressionFunctionInput, unreal.MaterialExpressionFunctionOutput)
109   В контексте — with self.subTest(cls=cls), self.assertToolRaisesRuntimeError()
110     Вызывает MaterialTools.add_expression(self.mat, cls.static_class())
```

<a id="sym-2110131"></a>

## test_get_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 112 · function

```
test_get_expressions(self)
```

AST · строки 112–117

```
113 Операция — """Ensures that get_expressions returns all added nodes."""
114 Вызывает MaterialTools.add_expression(self.mat, unreal.MaterialExpressionConstant.static_class())
115 Вызывает MaterialTools.add_expression(self.mat, unreal.MaterialExpressionConstant.static_class())
116 Записывает в exprs значение MaterialTools.get_expressions(self.mat)
117 Вызывает self.assertGreaterEqual(len(exprs), 2)
```

<a id="sym-2110132"></a>

## test_get_expressions_wrong_type_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 119 · function

```
test_get_expressions_wrong_type_raises(self)
```

AST · строки 119–122

```
120 Операция — """Ensures that passing a non-Material/MaterialFunction raises an error."""
121 В контексте — with self.assertToolRaisesRuntimeError()
122   Вызывает MaterialTools.get_expressions(unreal.Actor())
```

<a id="sym-2110133"></a>

## test_delete_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 124 · function

```
test_delete_expression(self)
```

AST · строки 124–130

```
125 Операция — """Ensures that deleting an expression removes it from the graph."""
126 Записывает в expr значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
128 Записывает в count_before значение len(MaterialTools.get_expressions(self.mat))
129 Вызывает MaterialTools.delete_expression(self.mat, expr)
130 Вызывает self.assertEqual(len(MaterialTools.get_expressions(self.mat)), count_before - 1)
```

<a id="sym-2110134"></a>

## test_list_parameter_groups

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 132 · function

```
test_list_parameter_groups(self)
```

AST · строки 132–144

```
133 Операция — """Ensures that list_parameter_groups returns the unique groups from parameter nodes."""
134 Записывает в scalar значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
136 Вызывает scalar.set_editor_property('group', 'Surface')
137 Записывает в vector значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionVectorParameter.static_class())
139 Вызывает vector.set_editor_property('group', 'Details')
140 Записывает в scalar2 значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
142 Вызывает scalar2.set_editor_property('group', 'Surface')
143 Записывает в groups значение MaterialTools.list_parameter_groups(self.mat)
144 Вызывает self.assertEqual(groups, ['Details', 'Surface'])
```

<a id="sym-2110135"></a>

## test_list_parameter_groups_excludes_ungrouped

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 146 · function

```
test_list_parameter_groups_excludes_ungrouped(self)
```

AST · строки 146–152

```
147 Операция — """Ensures that parameters whose group is NAME_None are not included in the results."""
148 Вызывает MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
151 Записывает в groups значение MaterialTools.list_parameter_groups(self.mat)
152 Вызывает self.assertNotIn('None', groups)
```

<a id="sym-2110136"></a>

## test_list_parameter_groups_excludes_non_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 154 · function

```
test_list_parameter_groups_excludes_non_parameters(self)
```

AST · строки 154–158

```
155 Операция — """Ensures that non-parameter expressions do not contribute group names."""
156 Вызывает MaterialTools.add_expression(self.mat, unreal.MaterialExpressionAdd.static_class())
157 Записывает в groups значение MaterialTools.list_parameter_groups(self.mat)
158 Вызывает self.assertEqual(groups, [])
```

<a id="sym-2110137"></a>

## test_recompile_compile_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 160 · function

```
test_recompile_compile_error(self)
```

AST · строки 160–167

```
161 Операция — """Ensures that recompile raises an error when the material fails to compile."""
162 Записывает в custom значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionCustom.static_class())
164 Вызывает custom.set_editor_property('code', 'this is not valid hlsl')
165 Вызывает MaterialTools.connect_to_output(custom, '', unreal.MaterialProperty.MP_BASE_COLOR)
166 В контексте — with self.assertToolRaisesRuntimeError()
167   Вызывает MaterialTools.recompile(self.mat)
```

<a id="sym-2110138"></a>

## test_rename_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 169 · function

```
test_rename_parameter_group(self)
```

AST · строки 169–177

```
170 Операция — """Ensures that rename_parameter_group reassigns all parameters in the group."""
171 Записывает в scalar значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
173 Вызывает scalar.set_editor_property('group', 'Surface')
174 Вызывает MaterialTools.rename_parameter_group(self.mat, 'Surface', 'Appearance')
175 Записывает в groups значение MaterialTools.list_parameter_groups(self.mat)
176 Вызывает self.assertIn('Appearance', groups)
177 Вызывает self.assertNotIn('Surface', groups)
```

<a id="sym-2110139"></a>

## test_rename_parameter_group_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 179 · function

```
test_rename_parameter_group_invalid(self)
```

AST · строки 179–182

```
180 Операция — """Ensures that renaming a nonexistent group raises an error."""
181 В контексте — with self.assertToolRaisesRuntimeError()
182   Вызывает MaterialTools.rename_parameter_group(self.mat, 'DoesNotExist', 'NewName')
```

<a id="sym-2110140"></a>

## test_rename_parameter_group_invalid_new_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 184 · function

```
test_rename_parameter_group_invalid_new_name(self)
```

AST · строки 184–188

```
185 Операция — """Ensures that renaming a group to "None" or an empty string raises an error."""
186 Цикл — for name in ('None', '')
187   В контексте — with self.subTest(name=name), self.assertToolRaisesRuntimeError()
188     Вызывает MaterialTools.rename_parameter_group(self.mat, 'Surface', name)
```

<a id="sym-2110141"></a>

## test_delete_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 190 · function

```
test_delete_parameter_group(self)
```

AST · строки 190–197

```
191 Операция — """Ensures that delete_parameter_group removes the group from all parameters."""
192 Записывает в scalar значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
194 Вызывает scalar.set_editor_property('group', 'Surface')
195 Вызывает MaterialTools.delete_parameter_group(self.mat, 'Surface')
196 Записывает в groups значение MaterialTools.list_parameter_groups(self.mat)
197 Вызывает self.assertNotIn('Surface', groups)
```

<a id="sym-2110142"></a>

## test_delete_parameter_group_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 199 · function

```
test_delete_parameter_group_invalid(self)
```

AST · строки 199–202

```
200 Операция — """Ensures that deleting a nonexistent group raises an error."""
201 В контексте — with self.assertToolRaisesRuntimeError()
202   Вызывает MaterialTools.delete_parameter_group(self.mat, 'DoesNotExist')
```

<a id="sym-2110143"></a>

## test_get_expression_input_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 204 · function

```
test_get_expression_input_names(self)
```

AST · строки 204–210

```
205 Операция — """Ensures that input pin names are returned for an expression node."""
206 Записывает в add_expr значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
208 Записывает в names значение MaterialTools.get_expression_input_names(add_expr)
209 Вызывает self.assertIn('A', names)
210 Вызывает self.assertIn('B', names)
```

<a id="sym-2110144"></a>

## test_get_expression_output_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 212 · function

```
test_get_expression_output_names(self)
```

AST · строки 212–218

```
213 Операция — """Ensures that named outputs and per-channel mask outputs are both returned."""
214 Записывает в vector значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionVectorParameter.static_class())
216 Записывает в names значение MaterialTools.get_expression_output_names(vector)
217 Цикл — for expected in ('RGB', 'R', 'G', 'B', 'A')
218   Вызывает self.assertIn(expected, names)
```

<a id="sym-2110145"></a>

## test_get_expression_output_names_default_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 220 · function

```
test_get_expression_output_names_default_output(self)
```

AST · строки 220–225

```
221 Операция — """Ensures that the default unnamed output is returned as an empty string,
    matching the empty-string convention used by connect_expressions."""
223 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
225 Вызывает self.assertEqual(MaterialTools.get_expression_output_names(const), [''])
```

<a id="sym-2110146"></a>

## test_get_expression_inputs_reports_wired_source

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 227 · function

```
test_get_expression_inputs_reports_wired_source(self)
```

AST · строки 227–236

```
228 Операция — """Ensures that a wired input pin reports its source expression."""
229 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
231 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
233 Вызывает MaterialTools.connect_expressions(const, '', add, 'A')
234 Записывает в wiring значение {w.input_name: w for w in MaterialTools.get_expression_inputs(self.mat, add)}
235 Вызывает self.assertEqual(wiring['A'].expression, const)
236 Вызывает self.assertEqual(wiring['A'].output_name, '')
```

<a id="sym-2110147"></a>

## test_get_expression_inputs_reports_unwired_as_none

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 238 · function

```
test_get_expression_inputs_reports_unwired_as_none(self)
```

AST · строки 238–246

```
239 Операция — """Ensures that an unwired input pin reports expression as None."""
240 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
242 Записывает в wiring значение {w.input_name: w for w in MaterialTools.get_expression_inputs(self.mat, add)}
243 Вызывает self.assertIsNone(wiring['A'].expression)
244 Вызывает self.assertIsNone(wiring['B'].expression)
245 Вызывает self.assertEqual(wiring['A'].output_name, '')
246 Вызывает self.assertEqual(wiring['B'].output_name, '')
```

<a id="sym-2110148"></a>

## test_get_expression_inputs_reports_named_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 248 · function

```
test_get_expression_inputs_reports_named_output(self)
```

AST · строки 248–258

```
249 Операция — """Ensures that output_name carries the source's named output pin."""
250 Записывает в vector значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionVectorParameter.static_class())
252 Записывает в mask значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionComponentMask.static_class())
254 Вызывает MaterialTools.connect_expressions(vector, 'RGB', mask, '')
255 Записывает в wiring значение MaterialTools.get_expression_inputs(self.mat, mask)
256 Вызывает self.assertEqual(len(wiring), 1)
257 Вызывает self.assertEqual(wiring[0].expression, vector)
258 Вызывает self.assertEqual(wiring[0].output_name, 'RGB')
```

<a id="sym-2110149"></a>

## test_get_property_input_reports_connected_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 260 · function

```
test_get_property_input_reports_connected_node(self)
```

AST · строки 260–268

```
261 Операция — """Ensures that get_property_input returns the node feeding an output property."""
262 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
264 Вызывает MaterialTools.connect_to_output(const, '', unreal.MaterialProperty.MP_ROUGHNESS)
265 Записывает в source значение MaterialTools.get_property_input( self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
267 Вызывает self.assertEqual(source.expression, const)
268 Вызывает self.assertEqual(source.output_name, '')
```

<a id="sym-2110150"></a>

## test_get_property_input_reports_disconnected_as_none

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 270 · function

```
test_get_property_input_reports_disconnected_as_none(self)
```

AST · строки 270–275

```
271 Операция — """Ensures that a disconnected output property reports expression as None."""
272 Записывает в source значение MaterialTools.get_property_input( self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
274 Вызывает self.assertIsNone(source.expression)
275 Вызывает self.assertEqual(source.output_name, '')
```

<a id="sym-2110151"></a>

## test_get_property_input_reports_named_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 277 · function

```
test_get_property_input_reports_named_output(self)
```

AST · строки 277–285

```
278 Операция — """Ensures that output_name carries the source's named output pin."""
279 Записывает в vector значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionVectorParameter.static_class())
281 Вызывает MaterialTools.connect_to_output(vector, 'RGB', unreal.MaterialProperty.MP_BASE_COLOR)
282 Записывает в source значение MaterialTools.get_property_input( self.mat, unreal.MaterialProperty.MP_BASE_COLOR)
284 Вызывает self.assertEqual(source.expression, vector)
285 Вызывает self.assertEqual(source.output_name, 'RGB')
```

<a id="sym-2110152"></a>

## test_connect_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 287 · function

```
test_connect_expressions(self)
```

AST · строки 287–295

```
288 Операция — """Ensures that two expression nodes are actually wired together."""
289 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
291 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
293 Вызывает MaterialTools.connect_expressions(const, '', add, 'A')
294 Записывает в inputs значение unreal.MaterialEditingLibrary.get_inputs_for_material_expression(self.mat, add)
295 Вызывает self.assertIn(const, inputs)
```

<a id="sym-2110153"></a>

## test_connect_expressions_invalid_input

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 297 · function

```
test_connect_expressions_invalid_input(self)
```

AST · строки 297–304

```
298 Операция — """Ensures that connecting to a nonexistent input pin name raises an error."""
299 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
301 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
303 В контексте — with self.assertToolRaisesRuntimeError()
304   Вызывает MaterialTools.connect_expressions(const, '', add, 'DoesNotExist')
```

<a id="sym-2110154"></a>

## test_connect_to_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 306 · function

```
test_connect_to_output(self)
```

AST · строки 306–313

```
307 Операция — """Ensures that an expression is actually connected to a material output property."""
308 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
310 Вызывает MaterialTools.connect_to_output(const, '', unreal.MaterialProperty.MP_ROUGHNESS)
311 Записывает в connected значение unreal.MaterialEditingLibrary.get_material_property_input_node( self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
313 Вызывает self.assertEqual(connected, const)
```

<a id="sym-2110155"></a>

## test_connect_to_output_invalid_output_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 315 · function

```
test_connect_to_output_invalid_output_name(self)
```

AST · строки 315–320

```
316 Операция — """Ensures that connecting with a nonexistent output pin name raises an error."""
317 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
319 В контексте — with self.assertToolRaisesRuntimeError()
320   Вызывает MaterialTools.connect_to_output(const, 'DoesNotExist', unreal.MaterialProperty.MP_ROUGHNESS)
```

<a id="sym-2110156"></a>

## test_disconnect_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 322 · function

```
test_disconnect_expressions(self)
```

AST · строки 322–331

```
323 Операция — """Ensures that disconnect_expressions breaks a connection between two nodes."""
324 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
326 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
328 Вызывает MaterialTools.connect_expressions(const, '', add, 'A')
329 Вызывает MaterialTools.disconnect_expressions(add, 'A')
330 Записывает в inputs значение unreal.MaterialEditingLibrary.get_inputs_for_material_expression(self.mat, add)
331 Вызывает self.assertNotIn(const, inputs)
```

<a id="sym-2110157"></a>

## test_disconnect_expressions_already_disconnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 333 · function

```
test_disconnect_expressions_already_disconnected(self)
```

AST · строки 333–338

```
334 Операция — """Ensures that disconnecting an already-disconnected pin raises an error."""
335 Записывает в add значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
337 В контексте — with self.assertToolRaisesRuntimeError()
338   Вызывает MaterialTools.disconnect_expressions(add, 'A')
```

<a id="sym-2110158"></a>

## test_disconnect_from_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 340 · function

```
test_disconnect_from_output(self)
```

AST · строки 340–348

```
341 Операция — """Ensures that disconnect_from_output removes the connection to a material property."""
342 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
344 Вызывает MaterialTools.connect_to_output(const, '', unreal.MaterialProperty.MP_ROUGHNESS)
345 Вызывает MaterialTools.disconnect_from_output(self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
346 Записывает в connected значение unreal.MaterialEditingLibrary.get_material_property_input_node( self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
348 Вызывает self.assertIsNone(connected)
```

<a id="sym-2110159"></a>

## test_disconnect_from_output_already_disconnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 350 · function

```
test_disconnect_from_output_already_disconnected(self)
```

AST · строки 350–353

```
351 Операция — """Ensures that disconnecting an already-disconnected property raises an error."""
352 В контексте — with self.assertToolRaisesRuntimeError()
353   Вызывает MaterialTools.disconnect_from_output(self.mat, unreal.MaterialProperty.MP_ROUGHNESS)
```

<a id="sym-2110160"></a>

## test_layout_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 355 · function

```
test_layout_expressions(self)
```

AST · строки 355–363

```
356 Операция — """Ensures that layout_expressions repositions expression nodes."""
357 Записывает в const значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class(), x=0, y=0)
359 Вызывает MaterialTools.connect_to_output(const, '', unreal.MaterialProperty.MP_ROUGHNESS)
360 Вызывает MaterialTools.layout_expressions(self.mat)
361 Записывает в x значение const.get_editor_property('material_expression_editor_x')
362 Записывает в y значение const.get_editor_property('material_expression_editor_y')
363 Вызывает self.assertNotEqual((x, y), (0, 0))
```

<a id="sym-2110161"></a>

## test_delete_unused_expressions_removes_unconnected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 365 · function

```
test_delete_unused_expressions_removes_unconnected(self)
```

AST · строки 365–375

```
366 Операция — """Ensures that expressions with no path to a material output are removed."""
367 Записывает в unused значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
369 Записывает в connected значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
371 Вызывает MaterialTools.connect_to_output(connected, '', unreal.MaterialProperty.MP_ROUGHNESS)
372 Вызывает MaterialTools.delete_unused_expressions(self.mat)
373 Записывает в exprs значение MaterialTools.get_expressions(self.mat)
374 Вызывает self.assertNotIn(unused, exprs)
375 Вызывает self.assertIn(connected, exprs)
```

<a id="sym-2110162"></a>

## test_delete_unused_expressions_preserves_transitively_connected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 377 · function

```
test_delete_unused_expressions_preserves_transitively_connected(self)
```

AST · строки 377–388

```
378 Операция — """Ensures that expressions reachable only via another expression are kept."""
379 Записывает в upstream значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionConstant.static_class())
381 Записывает в downstream значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionAdd.static_class())
383 Вызывает MaterialTools.connect_expressions(upstream, '', downstream, 'A')
384 Вызывает MaterialTools.connect_to_output(downstream, '', unreal.MaterialProperty.MP_ROUGHNESS)
385 Вызывает MaterialTools.delete_unused_expressions(self.mat)
386 Записывает в exprs значение MaterialTools.get_expressions(self.mat)
387 Вызывает self.assertIn(upstream, exprs)
388 Вызывает self.assertIn(downstream, exprs)
```

<a id="sym-2110163"></a>

## test_delete_unused_expressions_empty_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 390 · function

```
test_delete_unused_expressions_empty_graph(self)
```

AST · строки 390–393

```
391 Операция — """Ensures that calling on an empty graph does not raise."""
392 Вызывает MaterialTools.delete_unused_expressions(self.mat)
393 Вызывает self.assertEqual(MaterialTools.get_expressions(self.mat), [])
```

<a id="sym-2110164"></a>

## test_recompile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 395 · function

```
test_recompile(self)
```

AST · строки 395–407

```
396 Операция — """Ensures that recompile flushes expression property changes into the material's cache."""
397 Записывает в scalar значение MaterialTools.add_expression( self.mat, unreal.MaterialExpressionScalarParameter.static_class())
399 Вызывает scalar.set_editor_property('parameter_name', 'RecompileTest')
400 Вызывает scalar.set_editor_property('default_value', 0.42)
401 Вызывает MaterialTools.connect_to_output(scalar, '', unreal.MaterialProperty.MP_ROUGHNESS)
403 Вызывает scalar.set_editor_property('default_value', 0.99)
404 Вызывает MaterialTools.recompile(self.mat)
405 Записывает в value значение unreal.MaterialEditingLibrary.get_material_default_scalar_parameter_value( self.mat, 'RecompileTest')
407 Вызывает self.assertAlmostEqual(value, 0.99, places=3)
```

<a id="sym-2110165"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 413 · function

```
setUp(self)
```

AST · строки 413–417

```
414 Вызывает super().setUp()
415 Записывает в self._stack значение ExitStack()
416 Записывает в self.folder значение self._stack.enter_context(create_temp_folder())
417 Записывает в self.func значение MaterialTools.create_function(self.folder, 'Func')
```

<a id="sym-2110166"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 419 · function

```
tearDown(self)
```

AST · строки 419–422

```
420 Записывает в self.func значение None
421 Вызывает self._stack.close()
422 Вызывает super().tearDown()
```

<a id="sym-2110167"></a>

## test_create_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 424 · function

```
test_create_function(self)
```

AST · строки 424–426

```
425 Операция — """Ensures that we can create a MaterialFunction asset."""
426 Вызывает self.assertIsInstance(self.func, unreal.MaterialFunction)
```

<a id="sym-2110168"></a>

## test_list_expression_classes_includes_function_only_for_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 428 · function

```
test_list_expression_classes_includes_function_only_for_function(self)
```

AST · строки 428–433

```
429 Операция — """Ensures that FunctionInput/Output are included when context is a MaterialFunction."""
430 Записывает в classes значение MaterialTools.list_expression_classes(self.func)
431 Записывает в names значение [c.export_text() for c in classes]
432 Вызывает self.assertTrue(any('FunctionInput' in n for n in names))
433 Вызывает self.assertTrue(any('FunctionOutput' in n for n in names))
```

<a id="sym-2110169"></a>

## test_add_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 435 · function

```
test_add_expression(self)
```

AST · строки 435–439

```
436 Операция — """Ensures that we can add an expression node to a material function."""
437 Записывает в expr значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionConstant.static_class())
439 Вызывает self.assertIsInstance(expr, unreal.MaterialExpressionConstant)
```

<a id="sym-2110170"></a>

## test_add_expression_position

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 441 · function

```
test_add_expression_position(self)
```

AST · строки 441–446

```
442 Операция — """Ensures that the x/y position is applied to the created expression node."""
443 Записывает в expr значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionConstant.static_class(), x=-300, y=150)
445 Вызывает self.assertEqual(expr.get_editor_property('material_expression_editor_x'), -300)
446 Вызывает self.assertEqual(expr.get_editor_property('material_expression_editor_y'), 150)
```

<a id="sym-2110171"></a>

## test_add_expression_invalid_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 448 · function

```
test_add_expression_invalid_class(self)
```

AST · строки 448–451

```
449 Операция — """Ensures that passing a non-MaterialExpression class raises an error."""
450 В контексте — with self.assertToolRaisesRuntimeError()
451   Вызывает MaterialTools.add_expression(self.func, unreal.Actor.static_class())
```

<a id="sym-2110172"></a>

## test_add_function_input

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 453 · function

```
test_add_function_input(self)
```

AST · строки 453–459

```
454 Операция — """Ensures that a FunctionInput expression can be added and named."""
455 Записывает в expr значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionFunctionInput.static_class())
457 Вызывает expr.set_editor_property('input_name', 'BaseColor')
458 Вызывает self.assertIsInstance(expr, unreal.MaterialExpressionFunctionInput)
459 Вызывает self.assertEqual(str(expr.get_editor_property('input_name')), 'BaseColor')
```

<a id="sym-2110173"></a>

## test_add_function_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 461 · function

```
test_add_function_output(self)
```

AST · строки 461–467

```
462 Операция — """Ensures that a FunctionOutput expression can be added and named."""
463 Записывает в expr значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionFunctionOutput.static_class())
465 Вызывает expr.set_editor_property('output_name', 'Result')
466 Вызывает self.assertIsInstance(expr, unreal.MaterialExpressionFunctionOutput)
467 Вызывает self.assertEqual(str(expr.get_editor_property('output_name')), 'Result')
```

<a id="sym-2110174"></a>

## test_get_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 469 · function

```
test_get_expressions(self)
```

AST · строки 469–474

```
470 Операция — """Ensures that get_expressions returns all added nodes."""
471 Вызывает MaterialTools.add_expression(self.func, unreal.MaterialExpressionConstant.static_class())
472 Вызывает MaterialTools.add_expression(self.func, unreal.MaterialExpressionConstant.static_class())
473 Записывает в exprs значение MaterialTools.get_expressions(self.func)
474 Вызывает self.assertGreaterEqual(len(exprs), 2)
```

<a id="sym-2110175"></a>

## test_delete_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 476 · function

```
test_delete_expression(self)
```

AST · строки 476–482

```
477 Операция — """Ensures that deleting an expression removes it from the graph."""
478 Записывает в expr значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionConstant.static_class())
480 Записывает в count_before значение len(MaterialTools.get_expressions(self.func))
481 Вызывает MaterialTools.delete_expression(self.func, expr)
482 Вызывает self.assertEqual(len(MaterialTools.get_expressions(self.func)), count_before - 1)
```

<a id="sym-2110176"></a>

## test_list_parameter_groups

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 484 · function

```
test_list_parameter_groups(self)
```

AST · строки 484–496

```
485 Операция — """Ensures that list_parameter_groups returns the unique groups from parameter nodes."""
486 Записывает в scalar значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionScalarParameter.static_class())
488 Вызывает scalar.set_editor_property('group', 'Surface')
489 Записывает в vector значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionVectorParameter.static_class())
491 Вызывает vector.set_editor_property('group', 'Details')
492 Записывает в scalar2 значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionScalarParameter.static_class())
494 Вызывает scalar2.set_editor_property('group', 'Surface')
495 Записывает в groups значение MaterialTools.list_parameter_groups(self.func)
496 Вызывает self.assertEqual(groups, ['Details', 'Surface'])
```

<a id="sym-2110177"></a>

## test_list_parameter_groups_excludes_ungrouped

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 498 · function

```
test_list_parameter_groups_excludes_ungrouped(self)
```

AST · строки 498–503

```
499 Операция — """Ensures that parameters without a group are not included in the results."""
500 Вызывает MaterialTools.add_expression( self.func, unreal.MaterialExpressionScalarParameter.static_class())
502 Записывает в groups значение MaterialTools.list_parameter_groups(self.func)
503 Вызывает self.assertNotIn('None', groups)
```

<a id="sym-2110178"></a>

## test_list_parameter_groups_excludes_non_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 505 · function

```
test_list_parameter_groups_excludes_non_parameters(self)
```

AST · строки 505–509

```
506 Операция — """Ensures that non-parameter expressions do not contribute group names."""
507 Вызывает MaterialTools.add_expression(self.func, unreal.MaterialExpressionAdd.static_class())
508 Записывает в groups значение MaterialTools.list_parameter_groups(self.func)
509 Вызывает self.assertEqual(groups, [])
```

<a id="sym-2110179"></a>

## test_rename_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 511 · function

```
test_rename_parameter_group(self)
```

AST · строки 511–519

```
512 Операция — """Ensures that rename_parameter_group reassigns all parameters in the group."""
513 Записывает в scalar значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionScalarParameter.static_class())
515 Вызывает scalar.set_editor_property('group', 'Surface')
516 Вызывает MaterialTools.rename_parameter_group(self.func, 'Surface', 'Appearance')
517 Записывает в groups значение MaterialTools.list_parameter_groups(self.func)
518 Вызывает self.assertIn('Appearance', groups)
519 Вызывает self.assertNotIn('Surface', groups)
```

<a id="sym-2110180"></a>

## test_rename_parameter_group_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 521 · function

```
test_rename_parameter_group_invalid(self)
```

AST · строки 521–524

```
522 Операция — """Ensures that renaming a nonexistent group raises an error."""
523 В контексте — with self.assertToolRaisesRuntimeError()
524   Вызывает MaterialTools.rename_parameter_group(self.func, 'DoesNotExist', 'NewName')
```

<a id="sym-2110181"></a>

## test_rename_parameter_group_invalid_new_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 526 · function

```
test_rename_parameter_group_invalid_new_name(self)
```

AST · строки 526–530

```
527 Операция — """Ensures that renaming a group to 'None' or an empty string raises an error."""
528 Цикл — for name in ('None', '')
529   В контексте — with self.subTest(name=name), self.assertToolRaisesRuntimeError()
530     Вызывает MaterialTools.rename_parameter_group(self.func, 'Surface', name)
```

<a id="sym-2110182"></a>

## test_delete_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 532 · function

```
test_delete_parameter_group(self)
```

AST · строки 532–539

```
533 Операция — """Ensures that delete_parameter_group removes the group from all parameters."""
534 Записывает в scalar значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionScalarParameter.static_class())
536 Вызывает scalar.set_editor_property('group', 'Surface')
537 Вызывает MaterialTools.delete_parameter_group(self.func, 'Surface')
538 Записывает в groups значение MaterialTools.list_parameter_groups(self.func)
539 Вызывает self.assertNotIn('Surface', groups)
```

<a id="sym-2110183"></a>

## test_delete_parameter_group_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 541 · function

```
test_delete_parameter_group_invalid(self)
```

AST · строки 541–544

```
542 Операция — """Ensures that deleting a nonexistent group raises an error."""
543 В контексте — with self.assertToolRaisesRuntimeError()
544   Вызывает MaterialTools.delete_parameter_group(self.func, 'DoesNotExist')
```

<a id="sym-2110184"></a>

## test_layout_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 546 · function

```
test_layout_expressions(self)
```

AST · строки 546–550

```
547 Операция — """Ensures that layout_expressions does not raise on a function graph."""
548 Вызывает MaterialTools.add_expression( self.func, unreal.MaterialExpressionConstant.static_class(), x=0, y=0)
550 Вызывает MaterialTools.layout_expressions(self.func)
```

<a id="sym-2110185"></a>

## test_recompile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 552 · function

```
test_recompile(self)
```

AST · строки 552–558

```
553 Операция — """Ensures that recompile completes without error on a MaterialFunction."""
554 Вызывает MaterialTools.add_expression( self.func, unreal.MaterialExpressionFunctionInput.static_class())
556 Вызывает MaterialTools.add_expression( self.func, unreal.MaterialExpressionFunctionOutput.static_class())
558 Вызывает MaterialTools.recompile(self.func)
```

<a id="sym-2110186"></a>

## test_get_expression_inputs_inside_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 560 · function

```
test_get_expression_inputs_inside_function_graph(self)
```

AST · строки 560–570

```
561 Операция — """Ensures that get_expression_inputs reports wiring inside a MaterialFunction graph."""
562 Записывает в const значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionConstant.static_class())
564 Записывает в output значение MaterialTools.add_expression( self.func, unreal.MaterialExpressionFunctionOutput.static_class())
566 Вызывает MaterialTools.connect_expressions(const, '', output, '')
567 Записывает в wiring значение MaterialTools.get_expression_inputs(self.func, output)
568 Вызывает self.assertEqual(len(wiring), 1)
569 Вызывает self.assertEqual(wiring[0].expression, const)
570 Вызывает self.assertEqual(wiring[0].output_name, '')
```

<a id="sym-2110187"></a>

## test_get_referencing_materials

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material.py, строка 572 · function

```
test_get_referencing_materials(self)
```

AST · строки 572–585

```
573 Операция — """Ensures that get_referencing_materials returns materials that use the function."""
574 Записывает в mat значение MaterialTools.create_material(self.folder, 'RefMat')
575 Записывает в expr значение MaterialTools.add_expression( mat, unreal.MaterialExpressionMaterialFunctionCall.static_class())
577 Вызывает expr.set_editor_property('material_function', self.func)
578 Вызывает MaterialTools.recompile(mat)
579 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
580 Вызывает eas.save_asset(self.func.get_path_name().split('.')[0])
581 Вызывает eas.save_asset(mat.get_path_name().split('.')[0])
582 Записывает в ar значение unreal.AssetRegistryHelpers.get_asset_registry()
583 Вызывает ar.scan_paths_synchronous([self.folder], force_rescan=True)
584 Записывает в result значение MaterialTools.get_referencing_materials(self.func)
585 Вызывает self.assertEqual([str(ad.asset_name) for ad in result], ['RefMat'])
```

<a id="sym-2110188"></a>

## create_test_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 18 · function

```
Iterator[unreal.MaterialInstance] create_test_instance()
```

AST · строки 18–22

```
19 Операция — """Creates a temp folder, a material with parameters, and an instance of it."""
20 В контексте — with create_temp_folder() as folder
21   Записывает в mat значение create_material_with_params(folder, 'Mat')
22   Передаёт управление итератору — yield MaterialInstanceTools.create(folder, 'MatInst', mat)
```

<a id="sym-2110189"></a>

## create_test_instance_with_all_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 26 · function

```
Iterator[unreal.MaterialInstanceConstant] create_test_instance_with_all_params()
```

AST · строки 26–40

```
27 Операция — """Creates an instance whose parent has Scalar, Vector, Texture, and StaticSwitch params."""
28 В контексте — with create_temp_folder() as folder
29   Записывает в mat значение create_material_with_params(folder, 'Mat')
31   Записывает в tex_param значение MaterialTools.add_expression( mat, unreal.MaterialExpressionTextureObjectParameter.static_class(), x=-400, y=200)
33   Вызывает tex_param.set_editor_property('parameter_name', 'TestTexture')
35   Записывает в switch_param значение MaterialTools.add_expression( mat, unreal.MaterialExpressionStaticSwitchParameter.static_class(), x=-400, y=300)
37   Вызывает switch_param.set_editor_property('parameter_name', 'TestSwitch')
39   Вызывает MaterialTools.recompile(mat)
40   Передаёт управление итератору — yield MaterialInstanceTools.create(folder, 'MatInst', mat)
```

<a id="sym-2110190"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 50 · function

```
test_create(self)
```

AST · строки 50–54

```
51 Операция — """Ensures that we can create a MaterialInstanceConstant with the correct parent."""
52 В контексте — with create_test_instance() as instance
53   Вызывает self.assertIsInstance(instance, unreal.MaterialInstanceConstant)
54   Вызывает self.assertIsInstance(instance.get_base_material(), unreal.Material)
```

<a id="sym-2110191"></a>

## test_list_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 60 · function

```
test_list_parameters(self)
```

AST · строки 60–67

```
61 Операция — """Ensures that list_parameters returns all parameters with correct names and types."""
62 В контексте — with create_test_instance() as instance
63   Записывает в params значение MaterialInstanceTools.list_parameters(instance.get_base_material())
64   Вызывает self.assertTrue(all(isinstance(p, MaterialParameter) for p in params))
65   Записывает в by_name значение {p.name: p.type for p in params}
66   Вызывает self.assertEqual(by_name.get('TestScalar'), MaterialParameterType.Scalar)
67   Вызывает self.assertEqual(by_name.get('TestVector'), MaterialParameterType.Vector)
```

<a id="sym-2110192"></a>

## test_get_parameter_wrong_type_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 73 · function

```
test_get_parameter_wrong_type_raises(self)
```

AST · строки 73–78

```
74 Операция — """Ensures that getting a parameter with the wrong type raises a ValueError."""
75 В контексте — with create_test_instance() as instance
76   В контексте — with self.assertRaises(ValueError)
77     Вызывает MaterialInstanceTools._get_parameter( instance, 'TestScalar', MaterialParameterType.Vector)
```

<a id="sym-2110193"></a>

## test_get_nonexistent_parameter_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 80 · function

```
test_get_nonexistent_parameter_raises(self)
```

AST · строки 80–85

```
81 Операция — """Ensures that getting a parameter that does not exist raises a ValueError."""
82 В контексте — with create_test_instance() as instance
83   В контексте — with self.assertRaises(ValueError)
84     Вызывает MaterialInstanceTools._get_parameter( instance, 'DoesNotExist', MaterialParameterType.Scalar)
```

<a id="sym-2110194"></a>

## test_set_parameter_wrong_type_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 87 · function

```
test_set_parameter_wrong_type_raises(self)
```

AST · строки 87–93

```
88 Операция — """Ensures that setting a parameter with the wrong type raises a ValueError."""
89 В контексте — with create_test_instance() as instance
90   В контексте — with self.assertRaises(ValueError)
91     Вызывает MaterialInstanceTools._set_parameter( instance, 'TestScalar', MaterialParameterType.Vector, unreal.LinearColor(r=1, g=0, b=0, a=1))
```

<a id="sym-2110195"></a>

## test_set_nonexistent_parameter_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 95 · function

```
test_set_nonexistent_parameter_raises(self)
```

AST · строки 95–100

```
96 Операция — """Ensures that setting a parameter that does not exist raises a ValueError."""
97 В контексте — with create_test_instance() as instance
98   В контексте — with self.assertRaises(ValueError)
99     Вызывает MaterialInstanceTools._set_parameter( instance, 'DoesNotExist', MaterialParameterType.Scalar, 1.0)
```

<a id="sym-2110196"></a>

## test_set_and_get_scalar_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 102 · function

```
test_set_and_get_scalar_parameter(self)
```

AST · строки 102–107

```
103 Операция — """Ensures that a scalar parameter can be written to and read back."""
104 В контексте — with create_test_instance() as instance
105   Вызывает MaterialInstanceTools.set_scalar_parameter(instance, 'TestScalar', 0.75)
106   Вызывает self.assertEqual( MaterialInstanceTools.get_scalar_parameter(instance, 'TestScalar'), 0.75)
```

<a id="sym-2110197"></a>

## test_set_and_get_vector_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 109 · function

```
test_set_and_get_vector_parameter(self)
```

AST · строки 109–117

```
110 Операция — """Ensures that a vector parameter can be written to and read back."""
111 В контексте — with create_test_instance() as instance
112   Записывает в color значение unreal.LinearColor(r=0.1, g=0.2, b=0.3, a=1.0)
113   Вызывает MaterialInstanceTools.set_vector_parameter(instance, 'TestVector', color)
114   Записывает в result значение MaterialInstanceTools.get_vector_parameter(instance, 'TestVector')
115   Вызывает self.assertAlmostEqual(result.r, 0.1, places=5)
116   Вызывает self.assertAlmostEqual(result.g, 0.2, places=5)
117   Вызывает self.assertAlmostEqual(result.b, 0.3, places=5)
```

<a id="sym-2110198"></a>

## test_set_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 123 · function

```
test_set_parent(self)
```

AST · строки 123–130

```
124 Операция — """Ensures that the parent of a material instance can be changed."""
125 В контексте — with create_temp_folder() as folder
126   Записывает в mat_a значение create_material_with_params(folder, 'MatA')
127   Записывает в mat_b значение create_material_with_params(folder, 'MatB')
128   Записывает в instance значение MaterialInstanceTools.create(folder, 'Inst', mat_a)
129   Вызывает MaterialInstanceTools.set_parent(instance, mat_b)
130   Вызывает self.assertEqual(instance.parent, mat_b)
```

<a id="sym-2110199"></a>

## test_clear_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 132 · function

```
test_clear_parameters(self)
```

AST · строки 132–138

```
133 Операция — """Ensures that clear_parameters removes all instance overrides."""
134 В контексте — with create_test_instance() as instance
135   Вызывает MaterialInstanceTools.set_scalar_parameter(instance, 'TestScalar', 0.99)
136   Вызывает MaterialInstanceTools.clear_parameters(instance)
137   Записывает в scalar_overrides значение instance.get_editor_property('scalar_parameter_values')
138   Вызывает self.assertEqual(len(scalar_overrides), 0)
```

<a id="sym-2110200"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 144 · function

```
setUp(self)
```

AST · строки 144–159

```
145 Вызывает super().setUp()
146 Записывает в self._stack значение ExitStack()
147 Записывает в folder значение self._stack.enter_context(create_temp_folder())
148 Записывает в mat значение create_material_with_params(folder, 'Mat')
150 Записывает в tex_param значение MaterialTools.add_expression( mat, unreal.MaterialExpressionTextureObjectParameter.static_class(), x=-400, y=200)
152 Вызывает tex_param.set_editor_property('parameter_name', 'TestTexture')
154 Записывает в switch_param значение MaterialTools.add_expression( mat, unreal.MaterialExpressionStaticSwitchParameter.static_class(), x=-400, y=300)
156 Вызывает switch_param.set_editor_property('parameter_name', 'TestSwitch')
158 Вызывает MaterialTools.recompile(mat)
159 Записывает в self.instance значение MaterialInstanceTools.create(folder, 'MatInst', mat)
```

<a id="sym-2110201"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 161 · function

```
tearDown(self)
```

AST · строки 161–168

```
165 Вызывает unreal.AutomationUtilsBlueprintLibrary.finish_all_asset_compilation()
166 Записывает в self.instance значение None
167 Вызывает self._stack.close()
168 Вызывает super().tearDown()
```

<a id="sym-2110202"></a>

## test_set_and_get_texture_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 170 · function

```
test_set_and_get_texture_parameter(self)
```

AST · строки 170–175

```
171 Операция — """Ensures that a texture parameter can be written to and read back."""
172 Записывает в texture значение unreal.load_asset('/Engine/EngineMaterials/DefaultDiffuse')
173 Вызывает MaterialInstanceTools.set_texture_parameter(self.instance, 'TestTexture', texture)
174 Записывает в result значение MaterialInstanceTools.get_texture_parameter(self.instance, 'TestTexture')
175 Вызывает self.assertEqual(result, texture)
```

<a id="sym-2110203"></a>

## test_set_and_get_static_switch_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_material_instance.py, строка 177 · function

```
test_set_and_get_static_switch_parameter(self)
```

AST · строки 177–181

```
178 Операция — """Ensures that a static switch parameter can be written to and read back."""
179 Вызывает MaterialInstanceTools.set_static_switch_parameter(self.instance, 'TestSwitch', True)
180 Записывает в result значение MaterialInstanceTools.get_static_switch_parameter(self.instance, 'TestSwitch')
181 Вызывает self.assertTrue(result)
```

<a id="sym-2110204"></a>

## test_get_class_from_object

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 14 · function

```
test_get_class_from_object(self)
```

AST · строки 14–17

```
15 Операция — """Ensures we can get a UClass from a UObject"""
16 Записывает в test_class значение ObjectTools.get_class(ToolsetTestObject())
17 Вызывает self.assertEqual(test_class, ToolsetTestObject.static_class())
```

<a id="sym-2110205"></a>

## test_get_class_from_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 19 · function

```
test_get_class_from_class(self)
```

AST · строки 19–22

```
20 Операция — """Ensures we can get a UClass from a UClass"""
21 Записывает в test_class значение ObjectTools.get_class(ToolsetTestObject.static_class())
22 Вызывает self.assertEqual(test_class, ToolsetTestObject.static_class())
```

<a id="sym-2110206"></a>

## test_list_object_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 24 · function

```
test_list_object_properties(self)
```

AST · строки 24–31

```
25 Операция — """Ensures that we can list the properties for a UObject"""
26 Записывает в test_object значение ToolsetTestObject()
27 Записывает в properties значение { "a_number": {"type": "number"}, "a_string": {"type": "string"}, }
31 Вызывает self.assertEqual(json.loads(ObjectTools.list_properties(test_object)), properties)
```

<a id="sym-2110207"></a>

## test_list_class_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 33 · function

```
test_list_class_properties(self)
```

AST · строки 33–40

```
34 Операция — """Ensures that we can list the properties for a UClass"""
35 Записывает в properties значение { "a_number": {"type": "number"}, "a_string": {"type": "string"}, }
39 Вызывает self.assertEqual(json.loads(ObjectTools.list_properties( ToolsetTestObject.static_class())), properties)
```

<a id="sym-2110208"></a>

## test_get_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 42 · function

```
test_get_properties(self)
```

AST · строки 42–49

```
43 Операция — """Ensures that we can retrieve the values of properties"""
44 Записывает в test_object значение ToolsetTestObject()
45 Записывает в test_object.a_number значение 10
46 Записывает в properties значение { "a_number": 10 }
49 Вызывает self.assertEqual(json.loads(ObjectTools.get_properties(test_object, ['a_number'])), properties)
```

<a id="sym-2110209"></a>

## test_set_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 51 · function

```
test_set_properties(self)
```

AST · строки 51–59

```
52 Операция — """Ensures that we can set the values of properties"""
53 Записывает в test_object значение ToolsetTestObject()
54 Записывает в properties значение { "a_number": 10 }
57 Вызывает self.assertEqual(test_object.a_number, 0)
58 Вызывает self.assertTrue(ObjectTools.set_properties(test_object, json.dumps(properties)))
59 Вызывает self.assertEqual(test_object.a_number, 10)
```

<a id="sym-2110210"></a>

## test_get_properties_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 61 · function

```
test_get_properties_invalid(self)
```

AST · строки 61–74

```
62 Операция — """Ensures that requesting a non-existent property returns an error."""
65 Записывает в test_object значение ToolsetTestObject()
66 Записывает в result значение unreal.ToolsetRegistry.execute_tool( 'editor_toolset.toolsets.object.ObjectTools', 'get_properties', json.dumps({ 'instance': {'refPath': test_object.get_path_name()}, 'properties': ['does_not_exist'] }))
73 Вызывает self.assertIn( 'the following properties could not be read: does_not_exist', result.error)
```

<a id="sym-2110211"></a>

## test_set_properties_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 76 · function

```
test_set_properties_invalid(self)
```

AST · строки 76–89

```
77 Операция — """Ensures that setting a non-existent property returns an error."""
80 Записывает в test_object значение ToolsetTestObject()
81 Записывает в result значение unreal.ToolsetRegistry.execute_tool( 'editor_toolset.toolsets.object.ObjectTools', 'set_properties', json.dumps({ 'instance': {'refPath': test_object.get_path_name()}, 'values': json.dumps({'does_not_exist': 10}) }))
88 Вызывает self.assertIn( 'the following properties could not be set: does_not_exist', result.error)
```

<a id="sym-2110212"></a>

## test_search_subclasses

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 91 · function

```
test_search_subclasses(self)
```

AST · строки 91–97

```
92 Операция — """Ensures that we can search subclasses by class"""
93 Записывает в subclasses значение ObjectTools.search_subclasses( base_class=unreal.PrimaryDataAsset.static_class())
95 Записывает в expected значение unreal.SoftClassPath( unreal.PrimaryAssetLabel.static_class().get_path_name())
97 Вызывает self.assertIn(expected, subclasses)
```

<a id="sym-2110213"></a>

## test_search_subclasses_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 99 · function

```
test_search_subclasses_name(self)
```

AST · строки 99–105

```
100 Операция — """Ensures that we can search subclasses by name substring"""
101 Записывает в subclasses значение ObjectTools.search_subclasses( class_name='Mat', base_class=unreal.DataAsset.static_class())
103 Записывает в expected значение unreal.SoftClassPath( unreal.MaterialAggregate.static_class().get_path_name())
105 Вызывает self.assertIn(expected, subclasses)
```

<a id="sym-2110214"></a>

## test_search_subclasses_no_matches

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 107 · function

```
test_search_subclasses_no_matches(self)
```

AST · строки 107–110

```
108 Операция — """Ensures search_subclasses returns an empty list when nothing matches."""
109 Записывает в subclasses значение ObjectTools.search_subclasses(class_name='ZZZNoSuchClass', base_class=unreal.DataAsset.static_class())
110 Вызывает self.assertEqual(subclasses, [])
```

<a id="sym-2110215"></a>

## test_reset_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 112 · function

```
test_reset_properties(self)
```

AST · строки 112–119

```
113 Операция — """Ensures that we can reset properties back to their default values."""
114 Записывает в test_object значение ToolsetTestObject()
115 Записывает в test_object.a_number значение 42.0
116 Записывает в test_object.a_string значение 'modified'
117 Вызывает self.assertTrue(ObjectTools.reset_properties(test_object, ['a_number', 'a_string']))
118 Вызывает self.assertEqual(test_object.a_number, 0.0)
119 Вызывает self.assertEqual(test_object.a_string, '')
```

<a id="sym-2110216"></a>

## test_reset_properties_partial

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 121 · function

```
test_reset_properties_partial(self)
```

AST · строки 121–128

```
122 Операция — """Ensures that resetting only some properties leaves others unchanged."""
123 Записывает в test_object значение ToolsetTestObject()
124 Записывает в test_object.a_number значение 42.0
125 Записывает в test_object.a_string значение 'modified'
126 Вызывает self.assertTrue(ObjectTools.reset_properties(test_object, ['a_number']))
127 Вызывает self.assertEqual(test_object.a_number, 0.0)
128 Вызывает self.assertEqual(test_object.a_string, 'modified')
```

<a id="sym-2110217"></a>

## test_reset_properties_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_object.py, строка 130 · function

```
test_reset_properties_invalid(self)
```

AST · строки 130–141

```
131 Операция — """Ensures that resetting a non-existent property returns an error."""
132 Записывает в test_object значение ToolsetTestObject()
133 Записывает в result значение unreal.ToolsetRegistry.execute_tool( 'editor_toolset.toolsets.object.ObjectTools', 'reset_properties', json.dumps({ 'instance': {'refPath': test_object.get_path_name()}, 'properties': ['does_not_exist'] }))
140 Вызывает self.assertIn( 'the following properties could not be read: does_not_exist', result.error)
```

<a id="sym-2110218"></a>

## test_add_cube

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 13 · function

```
test_add_cube(self)
```

AST · строки 13–30

```
14 Операция — """Ensures a cube is added with the correct name, type, transform, and bounds.

    The dimensions and transform scale are combined multiplicatively.
    """
18 В контексте — with create_actor() as test_actor
19   Записывает в xform значение unreal.Transform(unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(1, 1, 1))
21   Записывает в component значение PrimitiveTools.add_cube(test_actor, 'TestCube', dimensions=unreal.Vector(200, 300, 400), local_transform=xform)
24   Вызывает self.assertIsInstance(component, unreal.StaticMeshComponent)
25   Вызывает self.assertEqual(component.get_name(), 'TestCube')
26   Вызывает self.assertIn(component, test_actor.get_components_by_class( unreal.StaticMeshComponent.static_class()))
28   Вызывает self._assert_transform(component, unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(2, 3, 4), unreal.Vector(100, 150, 200))
```

<a id="sym-2110219"></a>

## test_add_sphere

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 32 · function

```
test_add_sphere(self)
```

AST · строки 32–46

```
33 Операция — """Ensures a sphere is added with the correct name, type, transform, and bounds.

    The radius and transform scale are combined multiplicatively.
    """
37 В контексте — with create_actor() as test_actor
38   Записывает в xform значение unreal.Transform(unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(3, 3, 3))
40   Записывает в component значение PrimitiveTools.add_sphere( test_actor, 'TestSphere', radius=100, local_transform=xform)
42   Вызывает self.assertIsInstance(component, unreal.StaticMeshComponent)
43   Вызывает self.assertEqual(component.get_name(), 'TestSphere')
44   Вызывает self._assert_transform(component, unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(6, 6, 6), unreal.Vector(300, 300, 300))
```

<a id="sym-2110220"></a>

## test_add_cylinder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 48 · function

```
test_add_cylinder(self)
```

AST · строки 48–62

```
49 Операция — """Ensures a cylinder is added with the correct name, type, transform, and bounds.

    The radius and height are combined multiplicatively with the transform scale.
    """
53 В контексте — with create_actor() as test_actor
54   Записывает в xform значение unreal.Transform(unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(2, 2, 2))
56   Записывает в component значение PrimitiveTools.add_cylinder( test_actor, 'TestCylinder', radius=25, height=200, local_transform=xform)
58   Вызывает self.assertIsInstance(component, unreal.StaticMeshComponent)
59   Вызывает self.assertEqual(component.get_name(), 'TestCylinder')
60   Вызывает self._assert_transform(component, unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(1, 1, 4), unreal.Vector(50, 50, 200))
```

<a id="sym-2110221"></a>

## test_add_cone

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 64 · function

```
test_add_cone(self)
```

AST · строки 64–78

```
65 Операция — """Ensures a cone is added with the correct name, type, transform, and bounds.

    The radius and height are combined multiplicatively with the transform scale.
    """
69 В контексте — with create_actor() as test_actor
70   Записывает в xform значение unreal.Transform(unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(1, 2, 1))
72   Записывает в component значение PrimitiveTools.add_cone( test_actor, 'TestCone', radius=100, height=50, local_transform=xform)
74   Вызывает self.assertIsInstance(component, unreal.StaticMeshComponent)
75   Вызывает self.assertEqual(component.get_name(), 'TestCone')
76   Вызывает self._assert_transform(component, unreal.Vector(10, 20, 30), unreal.Rotator(0, 0, 0), unreal.Vector(2, 4, 0.5), unreal.Vector(100, 200, 25))
```

<a id="sym-2110222"></a>

## test_rotation_preserved

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 80 · function

```
test_rotation_preserved(self)
```

AST · строки 80–95

```
81 Операция — """Ensures rotation from local_transform is correctly applied to each primitive type."""
82 В контексте — with create_actor() as test_actor
83   Записывает в rotation значение unreal.Rotator(15, 30, 45)
84   Записывает в xform значение unreal.Transform(unreal.Vector(0, 0, 0), rotation, unreal.Vector(1, 1, 1))
85   Цикл — for add_fn, name in [ (PrimitiveTools.add_cube, 'Cube'), (PrimitiveTools.add_sphere, 'Sphere'), (PrimitiveTools.add_cylinder, 'Cylinder'), (PrimitiveTools.add_cone, 'Cone'), ]
91     Записывает в component значение add_fn(test_actor, name, local_transform=xform)
92     Записывает в r значение component.relative_rotation
93     Вызывает self.assertAlmostEqual(r.roll, rotation.roll, delta=0.01, msg=name)
94     Вызывает self.assertAlmostEqual(r.pitch, rotation.pitch, delta=0.01, msg=name)
95     Вызывает self.assertAlmostEqual(r.yaw, rotation.yaw, delta=0.01, msg=name)
```

<a id="sym-2110223"></a>

## test_invalid_transform_scale

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 97 · function

```
test_invalid_transform_scale(self)
```

AST · строки 97–104

```
98 Операция — """Ensures a zero or negative transform scale raises."""
99 В контексте — with create_actor() as test_actor
100   Цикл — for scale in [unreal.Vector(-1, 1, 1), unreal.Vector(1, -1, 1), unreal.Vector(1, 1, -1), unreal.Vector(0, 1, 1), unreal.Vector(1, 0, 1), unreal.Vector(1, 1, 0)]
102     Записывает в xform значение unreal.Transform(unreal.Vector(0, 0, 0), unreal.Rotator(0, 0, 0), scale)
103     В контексте — with self.assertToolRaisesRuntimeError()
104       Вызывает PrimitiveTools.add_cube(test_actor, 'Cube', local_transform=xform)
```

<a id="sym-2110224"></a>

## test_add_cube_invalid_dimensions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 106 · function

```
test_add_cube_invalid_dimensions(self)
```

AST · строки 106–113

```
107 Операция — """Ensures add_cube raises on non-positive dimension values."""
108 В контексте — with create_actor() as test_actor
109   Цикл — for dims in [ unreal.Vector(-1, 100, 100), unreal.Vector(100, -1, 100), unreal.Vector(100, 100, -1), unreal.Vector(0, 100, 100), unreal.Vector(100, 0, 100), unreal.Vector(100, 100, 0)]
112     В контексте — with self.assertToolRaisesRuntimeError()
113       Вызывает PrimitiveTools.add_cube(test_actor, 'Cube', dimensions=dims)
```

<a id="sym-2110225"></a>

## test_add_sphere_invalid_radius

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 115 · function

```
test_add_sphere_invalid_radius(self)
```

AST · строки 115–121

```
116 Операция — """Ensures add_sphere raises on non-positive radius values."""
117 В контексте — with create_actor() as test_actor
118   В контексте — with self.assertToolRaisesRuntimeError()
119     Вызывает PrimitiveTools.add_sphere(test_actor, 'Sphere', radius=0)
120   В контексте — with self.assertToolRaisesRuntimeError()
121     Вызывает PrimitiveTools.add_sphere(test_actor, 'Sphere', radius=-1)
```

<a id="sym-2110226"></a>

## test_add_cylinder_invalid_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 123 · function

```
test_add_cylinder_invalid_params(self)
```

AST · строки 123–133

```
124 Операция — """Ensures add_cylinder raises on non-positive radius or height values."""
125 В контексте — with create_actor() as test_actor
126   В контексте — with self.assertToolRaisesRuntimeError()
127     Вызывает PrimitiveTools.add_cylinder(test_actor, 'Cylinder', radius=0)
128   В контексте — with self.assertToolRaisesRuntimeError()
129     Вызывает PrimitiveTools.add_cylinder(test_actor, 'Cylinder', radius=-1)
130   В контексте — with self.assertToolRaisesRuntimeError()
131     Вызывает PrimitiveTools.add_cylinder(test_actor, 'Cylinder', height=0)
132   В контексте — with self.assertToolRaisesRuntimeError()
133     Вызывает PrimitiveTools.add_cylinder(test_actor, 'Cylinder', height=-1)
```

<a id="sym-2110227"></a>

## test_add_cone_invalid_params

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 135 · function

```
test_add_cone_invalid_params(self)
```

AST · строки 135–145

```
136 Операция — """Ensures add_cone raises on non-positive radius or height values."""
137 В контексте — with create_actor() as test_actor
138   В контексте — with self.assertToolRaisesRuntimeError()
139     Вызывает PrimitiveTools.add_cone(test_actor, 'Cone', radius=0)
140   В контексте — with self.assertToolRaisesRuntimeError()
141     Вызывает PrimitiveTools.add_cone(test_actor, 'Cone', radius=-1)
142   В контексте — with self.assertToolRaisesRuntimeError()
143     Вызывает PrimitiveTools.add_cone(test_actor, 'Cone', height=0)
144   В контексте — with self.assertToolRaisesRuntimeError()
145     Вызывает PrimitiveTools.add_cone(test_actor, 'Cone', height=-1)
```

<a id="sym-2110228"></a>

## test_add_multiple_primitives

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 147 · function

```
test_add_multiple_primitives(self)
```

AST · строки 147–159

```
148 Операция — """Ensures multiple primitive components can be added to a single actor."""
149 В контексте — with create_actor() as test_actor
150   Записывает в cube значение PrimitiveTools.add_cube(test_actor, 'Cube')
151   Записывает в sphere значение PrimitiveTools.add_sphere(test_actor, 'Sphere')
152   Записывает в cylinder значение PrimitiveTools.add_cylinder(test_actor, 'Cylinder')
153   Записывает в cone значение PrimitiveTools.add_cone(test_actor, 'Cone')
154   Записывает в components значение test_actor.get_components_by_class( unreal.StaticMeshComponent.static_class())
156   Вызывает self.assertIn(cube, components)
157   Вызывает self.assertIn(sphere, components)
158   Вызывает self.assertIn(cylinder, components)
159   Вызывает self.assertIn(cone, components)
```

<a id="sym-2110229"></a>

## _assert_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_primitive.py, строка 161 · function

```
_assert_transform( self, component: unreal.StaticMeshComponent, expected_translation: unreal.Vector, expected_rotation: unreal.Rotator, expected_scale: unreal.Vector, expected_extent: unreal.Vector, delta: float = 0.01, bounds_delta: float = 1.0)
```

AST · строки 161–180

```
166 Записывает в xform значение component.get_relative_transform()
167 Записывает в t, r, s значение xform.translation, component.relative_rotation, xform.scale3d
168 Записывает в _, extent, _ значение unreal.SystemLibrary.get_component_bounds(component)
169 Вызывает self.assertAlmostEqual(t.x, expected_translation.x, delta=delta)
170 Вызывает self.assertAlmostEqual(t.y, expected_translation.y, delta=delta)
171 Вызывает self.assertAlmostEqual(t.z, expected_translation.z, delta=delta)
172 Вызывает self.assertAlmostEqual(r.roll, expected_rotation.roll, delta=delta)
173 Вызывает self.assertAlmostEqual(r.pitch, expected_rotation.pitch, delta=delta)
174 Вызывает self.assertAlmostEqual(r.yaw, expected_rotation.yaw, delta=delta)
175 Вызывает self.assertAlmostEqual(s.x, expected_scale.x, delta=delta)
176 Вызывает self.assertAlmostEqual(s.y, expected_scale.y, delta=delta)
177 Вызывает self.assertAlmostEqual(s.z, expected_scale.z, delta=delta)
178 Вызывает self.assertAlmostEqual(extent.x, expected_extent.x, delta=bounds_delta)
179 Вызывает self.assertAlmostEqual(extent.y, expected_extent.y, delta=bounds_delta)
180 Вызывает self.assertAlmostEqual(extent.z, expected_extent.z, delta=bounds_delta)
```

<a id="sym-2110230"></a>

## assert_raises_runtime_error_with_cause

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 50 · function

```
Generator[Any,None,None] assert_raises_runtime_error_with_cause( self, cause_type: type )
```

AST · строки 50–62

```
53 Операция — """Test that a RuntimeError is raised with the specified exception as
    its cause.  Can be used as a context manager just like assertRaises.

    Exceptions raised inside tool calls are wrapped in RuntimeError with
    line info by _sandboxed_exec; the original exception is chained as
    __cause__.
    """
60 В контексте — with self.assertRaises(RuntimeError) as ctx
61   Передаёт управление итератору — yield ctx
62 Вызывает self.assertIsInstance(ctx.exception.__cause__, cause_type)
```

<a id="sym-2110231"></a>

## test_getitem_existing_key_returns_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 68 · function

```
test_getitem_existing_key_returns_value(self)
```

AST · строки 68–71

```
69 Операция — """Ensure getitem returns the value of an existing key."""
70 Записывает в d значение _StrictDict({"a": 1, "b": 2})
71 Вызывает self.assertEqual(d["a"], 1)
```

<a id="sym-2110232"></a>

## test_getitem_missing_key_raises_key_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 73 · function

```
test_getitem_missing_key_raises_key_error(self)
```

AST · строки 73–80

```
74 Операция — """Ensure getitem raises when getting a missing key."""
75 Записывает в d значение _StrictDict({"min": 0, "max": 10})
76 В контексте — with self.assertRaises(KeyError) as ctx
77   Записывает в _ значение d["origin"]
78 Вызывает self.assertIn("origin", str(ctx.exception))
79 Вызывает self.assertIn("min", str(ctx.exception))
80 Вызывает self.assertIn("max", str(ctx.exception))
```

<a id="sym-2110233"></a>

## test_get_existing_key_returns_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 82 · function

```
test_get_existing_key_returns_value(self)
```

AST · строки 82–85

```
83 Операция — """Ensure get return the value of an existing key."""
84 Записывает в d значение _StrictDict({"a": 1})
85 Вызывает self.assertEqual(d.get("a"), 1)
```

<a id="sym-2110234"></a>

## test_get_missing_key_raises_key_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 87 · function

```
test_get_missing_key_raises_key_error(self)
```

AST · строки 87–106

```
88 Операция — """Ensure get raises when getting a missing key."""
89 Записывает в d значение _StrictDict({"min": 0, "max": 10})
90 В контексте — with self.assertRaises(KeyError) as ctx
91   Вызывает d.get("origin")
92 Вызывает self.assertIn("origin", str(ctx.exception))
93 Вызывает self.assertIn("min", str(ctx.exception))
94 Вызывает self.assertIn("max", str(ctx.exception))
95 Записывает в nested значение _StrictDict({"returnValue": _StrictDict({"min": 0, "max": 10})})
96 В контексте — with self.assertRaises(KeyError) as ctx
97   Вызывает nested["returnValue"].get("origin")
98 Вызывает self.assertIn("origin", str(ctx.exception))
99 Вызывает self.assertIn("min", str(ctx.exception))
100 Вызывает self.assertIn("max", str(ctx.exception))
101 Записывает в nested значение _StrictDict({"returnValue": _StrictDict({"min": 0, "max": 10})})
102 В контексте — with self.assertRaises(KeyError) as ctx
103   Вызывает nested["returnValue"].get("origin")
104 Вызывает self.assertIn("origin", str(ctx.exception))
105 Вызывает self.assertIn("min", str(ctx.exception))
106 Вызывает self.assertIn("max", str(ctx.exception))
```

<a id="sym-2110235"></a>

## test_get_raises_type_error_when_default_is_set

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 108 · function

```
test_get_raises_type_error_when_default_is_set(self)
```

AST · строки 108–112

```
109 Операция — """Ensure get raises when a default value is provided."""
110 Записывает в d значение _StrictDict({"a": 1})
111 В контексте — with self.assertRaises(TypeError)
112   Вызывает d.get("a", "default")
```

<a id="sym-2110236"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 119 · function

```
setUp(self)
```

AST · строки 119–121

```
120 Операция — """Get the execution environment info."""
121 Записывает в self.info значение ProgrammaticToolset.get_execution_environment()
```

<a id="sym-2110237"></a>

## test_language_is_python

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 123 · function

```
test_language_is_python(self)
```

AST · строки 123–128

```
124 Операция — """Ensure the language is Python"""
125 Вызывает self.assertEqual(ProgrammaticApiLanguage.PYTHON.value, "python")
126 Вызывает self.assertEqual( self.info.language, ProgrammaticApiLanguage.PYTHON.value )
```

<a id="sym-2110238"></a>

## test_has_supported_modules

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 130 · function

```
test_has_supported_modules(self)
```

AST · строки 130–132

```
131 Операция — """Ensure some modules can be imported."""
132 Вызывает self.assertGreater(len(self.info.supported_modules), 0)
```

<a id="sym-2110239"></a>

## test_has_instructions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 134 · function

```
test_has_instructions(self)
```

AST · строки 134–136

```
135 Операция — """Ensure instructions are present."""
136 Вызывает self.assertNotEqual(self.info.instructions, '')
```

<a id="sym-2110240"></a>

## test_supported_modules_have_name_and_description

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 138 · function

```
test_supported_modules_have_name_and_description(self)
```

AST · строки 138–142

```
139 Операция — """Ensure each module has a name and description."""
140 Цикл — for module in self.info.supported_modules
141   Вызывает self.assertIsInstance(module.name, str)
142   Вызывает self.assertIsInstance(module.description, str)
```

<a id="sym-2110241"></a>

## _project_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 152 · function

```
str _project_root(self)
```

AST · строки 152–155

```
153 Возвращает os.path.realpath( unreal.Paths.convert_relative_path_to_full( unreal.Paths.project_dir()))
```

<a id="sym-2110242"></a>

## test_relative_path_resolves_under_project_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 157 · function

```
test_relative_path_resolves_under_project_root(self)
```

AST · строки 157–160

```
158 Операция — """Ensure the current directory resolves to the project root."""
159 Записывает в resolved значение _resolve_project_path(".")
160 Вызывает self.assertEqual(resolved, self._project_root())
```

<a id="sym-2110243"></a>

## test_paths_outside_project_are_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 162 · function

```
test_paths_outside_project_are_rejected(self)
```

AST · строки 162–172

```
163 Операция — """Resolving paths outside of the project should raise."""
164 Записывает в outside_paths значение [ "../../../etc/passwd", os.path.join(os.path.dirname(self._project_root()), "other_project"), ]
168 Цикл — for path in outside_paths
169   В контексте — with self.subTest(path=path)
170     В контексте — with self.assertRaises(ValueError) as ctx
171       Вызывает _resolve_project_path(path)
172     Вызывает self.assertIn("outside all allowed directories", str(ctx.exception))
```

<a id="sym-2110244"></a>

## test_cross_drive_path_is_rejected_with_structured_message

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 174 · function

```
test_cross_drive_path_is_rejected_with_structured_message(self)
```

AST · строки 174–189

```
175 Операция — """Ensure resolving paths outside of the project's drive raise."""
180 Записывает в project_root значение self._project_root()
181 Записывает в drive значение os.path.splitdrive(project_root)[0]
185 Записывает в alt_drive значение "D:" if drive.upper() != "D:" else "C:"
186 Записывает в cross_drive_path значение alt_drive + "\\evil\\path"
187 В контексте — with self.assertRaises(ValueError) as ctx
188   Вызывает _resolve_project_path(cross_drive_path)
189 Вызывает self.assertIn("outside all allowed directories", str(ctx.exception))
```

<a id="sym-2110245"></a>

## test_nested_path_within_project_is_accepted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 191 · function

```
test_nested_path_within_project_is_accepted(self)
```

AST · строки 191–194

```
192 Операция — """Test resolving a path within a project."""
193 Записывает в resolved значение _resolve_project_path("Config")
194 Вызывает self.assertTrue(resolved.startswith(self._project_root()))
```

<a id="sym-2110246"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 206 · function

```
setUp(self)
```

AST · строки 206–230

```
207 Записывает в self._exit_stack значение ExitStack()
209 Записывает в self._project_dir значение os.path.realpath( self._exit_stack.enter_context(tempfile.TemporaryDirectory()))
211 Записывает в self._saved_dir значение os.path.realpath( self._exit_stack.enter_context(tempfile.TemporaryDirectory()))
216 Записывает в real_project_ue_path значение unreal.Paths.project_dir()
217 Записывает в real_saved_ue_path значение unreal.Paths.project_saved_dir()
219 Вложенное определение — def _fake_real_path(ue_path: str) -> str:
226 Записывает в _ значение self._exit_stack.enter_context( mock.patch.object( _FileOpener, '_real_path', side_effect=_fake_real_path ) )
```

<a id="sym-2110247"></a>

## setUp::_fake_real_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 219 · function

```
str setUp::_fake_real_path(ue_path: str)
```

AST · строки 219–224

```
220 Если ue_path == real_project_ue_path
221   Возвращает self._project_dir
222 Если ue_path == real_saved_ue_path
223   Возвращает self._saved_dir
224 Возвращает os.path.realpath(ue_path)
```

<a id="sym-2110248"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 232 · function

```
tearDown(self)
```

AST · строки 232–233

```
233 Вызывает self._exit_stack.close()
```

<a id="sym-2110249"></a>

## test_relative_path_resolves_under_project_dir

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 235 · function

```
test_relative_path_resolves_under_project_dir(self)
```

AST · строки 235–238

```
236 Операция — """Test resolving a path within a project."""
237 Записывает в resolved значение _resolve_project_path("Config")
238 Вызывает self.assertTrue(resolved.startswith(self._project_dir))
```

<a id="sym-2110250"></a>

## test_absolute_path_under_project_dir_is_accepted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 240 · function

```
test_absolute_path_under_project_dir_is_accepted(self)
```

AST · строки 240–244

```
241 Операция — """Test resolving an absolute path within a project."""
242 Записывает в abs_path значение os.path.join(self._project_dir, "Config", "file.ini")
243 Записывает в resolved значение _resolve_project_path(abs_path)
244 Вызывает self.assertEqual(resolved, abs_path)
```

<a id="sym-2110251"></a>

## test_absolute_path_under_saved_dir_is_accepted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 246 · function

```
test_absolute_path_under_saved_dir_is_accepted(self)
```

AST · строки 246–250

```
247 Операция — """Test resolving an absolute path within the saved directory."""
248 Записывает в abs_path значение os.path.join(self._saved_dir, "Logs", "output.log")
249 Записывает в resolved значение _resolve_project_path(abs_path)
250 Вызывает self.assertEqual(resolved, abs_path)
```

<a id="sym-2110252"></a>

## test_path_outside_both_roots_is_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 252 · function

```
test_path_outside_both_roots_is_rejected(self)
```

AST · строки 252–259

```
253 Операция — """Ensure resolving paths outside of saved or project dirs raises."""
255 Записывает в outside_path значение os.path.join( os.path.dirname(self._project_dir), "evil.txt")
257 В контексте — with self.assertRaises(ValueError) as ctx
258   Вызывает _resolve_project_path(outside_path)
259 Вызывает self.assertIn("outside all allowed directories", str(ctx.exception))
```

<a id="sym-2110253"></a>

## _open_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 266 · function

```
IO[Any] _open_file( file: int | str | bytes | os.PathLike[str] | os.PathLike[bytes], mode: str, **kwargs: Any )
```

AST · строки 266–284

```
270 Операция — """Open a file using the file opener from another thread.

    Args:
        file: File to open.
        mode: File open mode.

    Returns:
        File handle.
    """
279 Записывает в file_opener значение _FileOpener(get_event_loop())
280 В контексте — with ThreadPoolExecutor() as executor
281   Обновляет result операцией : IO[Any] = с await wrap_future( executor.submit(file_opener, file, mode, **kwargs) )
284 Возвращает result
```

<a id="sym-2110254"></a>

## test_disallowed_modes_are_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 286 · function

```
test_disallowed_modes_are_rejected(self)
```

AST · строки 286–292

```
287 Операция — """Ensure unsafe file open modes raises."""
288 Цикл — for mode in ("w", "a", "x", "r+", "wb", "ab", "w+", "rb+")
289   В контексте — with self.subTest(mode=mode)
290     В контексте — with self.assertRaises(ValueError) as ctx
291       Операция — await self._open_file("some_file.txt", mode)
292     Вызывает self.assertIn("is not permitted", str(ctx.exception))
```

<a id="sym-2110255"></a>

## test_path_traversal_is_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 294 · function

```
test_path_traversal_is_rejected(self)
```

AST · строки 294–298

```
295 Операция — """Ensure opening files outside of allowed directories raises."""
296 В контексте — with self.assertRaises(ValueError) as ctx
297   Операция — await self._open_file("../../../etc/passwd", "r")
298 Вызывает self.assertIn("outside all allowed directories", str(ctx.exception))
```

<a id="sym-2110256"></a>

## _assert_file_has_contents

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 300 · function

```
_assert_file_has_contents( self, expected_contents: str | bytes, filename: str, **kwargs: Any )
```

AST · строки 300–317

```
304 Операция — """Read a file from a thread, validating its contents.

    Args:
        expected_contents: Expected contents of the file.
        filename: Filename to read and delete after reading.
        mode: File open mode.
        **kwargs: Arguments passed to the file opener.
    """
312 Защищённый блок — try
313   В контексте — with await self._open_file(filename, **kwargs) as f
314     Записывает в content значение f.read()
315   Вызывает self.assertEqual(content, expected_contents)
316 finally
317   Вызывает os.unlink(filename)
```

<a id="sym-2110257"></a>

## test_read_file_within_project_dir

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 319 · function

```
test_read_file_within_project_dir(self)
```

AST · строки 319–329

```
320 Операция — """Test reading a file within the project directory."""
321 Записывает в saved_dir значение unreal.Paths.convert_relative_path_to_full( unreal.Paths.project_saved_dir())
323 Записывает в tmp_path значение os.path.join(saved_dir, "test_unreal_open_read.txt")
324 Записывает в contents значение "hello"
325 В контексте — with builtins.open(tmp_path, "w", encoding="utf-8") as f
326   Вызывает f.write(contents)
327 Операция — await self._assert_file_has_contents( contents, tmp_path, mode="r", encoding="utf-8" )
```

<a id="sym-2110258"></a>

## test_binary_read_is_permitted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 331 · function

```
test_binary_read_is_permitted(self)
```

AST · строки 331–339

```
332 Операция — """Test reading a binary file."""
333 Записывает в saved_dir значение unreal.Paths.convert_relative_path_to_full( unreal.Paths.project_saved_dir())
335 Записывает в tmp_path значение os.path.join(saved_dir, "test_unreal_open_binary.txt")
336 Записывает в contents значение b"bytes"
337 В контексте — with builtins.open(tmp_path, "wb") as f
338   Вызывает f.write(contents)
339 Операция — await self._assert_file_has_contents(contents, tmp_path, mode="rb")
```

<a id="sym-2110259"></a>

## _run_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 342 · function

```
dict[str,Any] _run_script(script: str)
```

AST · строки 342–354

```
343 Операция — """Run a script using_ _ScriptRunner().

    Args:
        script: Script to run.

    Returns:
        Result of the script.
    """
351 В контексте — with _ScriptRunner(script) as runner
352   Записывает в result_future значение runner()
353   Записывает в result значение await wrap_future(result_future)
354   Возвращает result
```

<a id="sym-2110260"></a>

## test_returns_dict_from_run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 360 · function

```
test_returns_dict_from_run(self)
```

AST · строки 360–366

```
361 Операция — """Ensure a dict is returned from a valid script."""
362 Записывает в result значение await _run_script( "def run():\n" "    return {'key': 'value'}" )
366 Вызывает self.assertEqual(result["key"], "value")
```

<a id="sym-2110261"></a>

## test_empty_dict_return

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 368 · function

```
test_empty_dict_return(self)
```

AST · строки 368–374

```
369 Операция — """Test running a script that returns an empty dict"""
370 Записывает в result значение await _run_script( "def run():\n" "    return {}" )
374 Вызывает self.assertEqual(result, {})
```

<a id="sym-2110262"></a>

## test_run_with_computation

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 376 · function

```
test_run_with_computation(self)
```

AST · строки 376–383

```
377 Операция — """Test running a simple script with a computed result."""
378 Записывает в result значение await _run_script( "def run():\n" "    x = 1 + 1\n" "    return {'result': x}\n" )
383 Вызывает self.assertEqual(result["result"], 2)
```

<a id="sym-2110263"></a>

## test_missing_run_raises_value_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 385 · function

```
test_missing_run_raises_value_error(self)
```

AST · строки 385–389

```
386 Операция — """Ensure running a script without a run method raises."""
387 В контексте — with self.assertRaises(ValueError) as ctx
388   Операция — await _run_script("x = 1 + 1")
389 Вызывает self.assertIn("run()", str(ctx.exception))
```

<a id="sym-2110264"></a>

## test_non_dict_return_raises_type_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 391 · function

```
test_non_dict_return_raises_type_error(self)
```

AST · строки 391–397

```
392 Операция — """Ensure running a script that does not return a dict raises."""
393 В контексте — with self.assertRaises(TypeError)
394   Операция — await _run_script( "def run():\n" "    return 'not a dict'" )
```

<a id="sym-2110265"></a>

## test_none_return_raises_type_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 399 · function

```
test_none_return_raises_type_error(self)
```

AST · строки 399–405

```
400 Операция — """Ensure running a script that doesreturns None raises."""
401 В контексте — with self.assertRaises(TypeError)
402   Операция — await _run_script( "def run():\n" "    pass" )
```

<a id="sym-2110266"></a>

## test_syntax_error_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 407 · function

```
test_syntax_error_raises(self)
```

AST · строки 407–410

```
408 Операция — """Ensure a script with a syntax error raises."""
409 В контексте — with self.assertRaises(SyntaxError)
410   Операция — await _run_script("def !!!")
```

<a id="sym-2110267"></a>

## test_runtime_error_raises

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 412 · function

```
test_runtime_error_raises(self)
```

AST · строки 412–418

```
413 Операция — """Ensure a script with a runtime error raises."""
414 В контексте — with self.assert_raises_runtime_error_with_cause(ZeroDivisionError)
415   Операция — await _run_script( "def run():\n" "    return 1/0" )
```

<a id="sym-2110268"></a>

## test_unhandled_exception_propagates

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 420 · function

```
test_unhandled_exception_propagates(self)
```

AST · строки 420–426

```
421 Операция — """Ensure unhandled exceptions are raised by the script executor."""
422 В контексте — with self.assertRaises(RuntimeError)
423   Операция — await _run_script( "def run():\n" "    raise RuntimeError('fail')" )
```

<a id="sym-2110269"></a>

## test_can_import_json

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 428 · function

```
test_can_import_json(self)
```

AST · строки 428–436

```
429 Операция — """Test importing the json module."""
430 Записывает в script значение ( "import json\n" "def run():\n" "    return json.loads('{\"key\": \"value\"}')\n" )
435 Записывает в result значение await _run_script(script)
436 Вызывает self.assertEqual(result["key"], "value")
```

<a id="sym-2110270"></a>

## test_can_import_math

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 438 · function

```
test_can_import_math(self)
```

AST · строки 438–446

```
439 Операция — """Test importing the math module."""
440 Записывает в script значение ( "import math\n" "def run():\n" "    return {'pi': str(math.pi)}\n" )
445 Записывает в result значение await _run_script(script)
446 Вызывает self.assertIn("3.14159", result["pi"])
```

<a id="sym-2110271"></a>

## test_can_import_datetime

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 448 · function

```
test_can_import_datetime(self)
```

AST · строки 448–455

```
449 Операция — """Test importing the datetime module."""
450 Записывает в result значение await _run_script( "import datetime\n" "def run():\n" "    return {'date': str(datetime.date(2024, 1, 1))}\n" )
455 Вызывает self.assertEqual(result["date"], "2024-01-01")
```

<a id="sym-2110272"></a>

## test_can_import_time

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 457 · function

```
test_can_import_time(self)
```

AST · строки 457–465

```
458 Операция — """Test importing the time module."""
459 Записывает в result значение await _run_script( "import time\n" "def run():\n" "    counter = time.perf_counter()\n" "    return {'counter': counter}\n" )
465 Вызывает self.assertGreaterEqual(perf_counter(), result['counter'])
```

<a id="sym-2110273"></a>

## test_can_import_copy

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 467 · function

```
test_can_import_copy(self)
```

AST · строки 467–476

```
468 Операция — """Test importing the copy module."""
469 Записывает в result значение await _run_script( "import copy\n" "def run():\n" "    x = [1, 2]\n" "    y = copy.deepcopy(x)\n" "    return {'copied': y}\n" )
476 Вызывает self.assertEqual(result["copied"], [1, 2])
```

<a id="sym-2110274"></a>

## test_can_import_re

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 478 · function

```
test_can_import_re(self)
```

AST · строки 478–486

```
479 Операция — """Test importing the re module."""
480 Записывает в result значение await _run_script( "import re\n" "def run():\n" "    m = re.match(r'(\\w+)', 'hello world')\n" "    return {'match': m.group(1)}\n" )
486 Вызывает self.assertEqual(result["match"], "hello")
```

<a id="sym-2110275"></a>

## test_execute_tool_builtin_is_callable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 488 · function

```
test_execute_tool_builtin_is_callable(self)
```

AST · строки 488–494

```
489 Операция — """Ensure execute_tool is callable."""
490 Записывает в result значение await _run_script( "def run():\n" "    return {'is_callable': callable(execute_tool)}\n" )
494 Вызывает self.assertTrue(result["is_callable"])
```

<a id="sym-2110276"></a>

## test_can_use_loop_to_batch_operations

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 496 · function

```
test_can_use_loop_to_batch_operations(self)
```

AST · строки 496–505

```
497 Операция — """Test loop execution."""
498 Записывает в result значение await _run_script( "def run():\n" "    results = []\n" "    for i in range(5):\n" "        results.append(i * 2)\n" "    return {'results': results}\n" )
505 Вызывает self.assertEqual(result["results"], [0, 2, 4, 6, 8])
```

<a id="sym-2110277"></a>

## test_helper_functions_alongside_run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 507 · function

```
test_helper_functions_alongside_run(self)
```

AST · строки 507–516

```
508 Операция — """Test helper function execution."""
509 Записывает в result значение await _run_script( "def double(x):\n" "    return x * 2\n" "\n" "def run():\n" "    return {'value': double(21)}\n" )
516 Вызывает self.assertEqual(result["value"], 42)
```

<a id="sym-2110278"></a>

## test_disallowed_import_is_blocked

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 527 · function

```
test_disallowed_import_is_blocked(self)
```

AST · строки 527–531

```
528 Операция — """Ensure importing disallowed imports raises."""
529 В контексте — with self.assertRaises(ValueError) as ctx
530   Операция — await _run_script("import os\n" + self._MINIMAL_RUN)
531 Вызывает self.assertIn("'os' is not permitted", str(ctx.exception))
```

<a id="sym-2110279"></a>

## test_disallowed_from_import_is_blocked

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 533 · function

```
test_disallowed_from_import_is_blocked(self)
```

AST · строки 533–537

```
534 Операция — """Ensure importing a module from a blocked package raises."""
535 В контексте — with self.assertRaises(ValueError) as ctx
536   Операция — await _run_script("from os import path\n" + self._MINIMAL_RUN)
537 Вызывает self.assertIn("'os' is not permitted", str(ctx.exception))
```

<a id="sym-2110280"></a>

## test_disallowed_submodule_import_is_blocked

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 539 · function

```
test_disallowed_submodule_import_is_blocked(self)
```

AST · строки 539–545

```
540 Операция — """Ensure importing a module from a blocked package raises."""
543 В контексте — with self.assertRaises(ValueError) as ctx
544   Операция — await _run_script("import os.path\n" + self._MINIMAL_RUN)
545 Вызывает self.assertIn("'os.path' is not permitted", str(ctx.exception))
```

<a id="sym-2110281"></a>

## test_relative_import_is_blocked

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 547 · function

```
test_relative_import_is_blocked(self)
```

AST · строки 547–553

```
548 Операция — """Ensure a blocked relative import raises."""
549 В контексте — with self.assertRaises(ValueError) as ctx
550   Операция — await _run_script( "from . import something\n" + self._MINIMAL_RUN )
553 Вызывает self.assertIn("Relative imports are not permitted", str(ctx.exception))
```

<a id="sym-2110282"></a>

## test_allowed_from_import_works

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 555 · function

```
test_allowed_from_import_works(self)
```

AST · строки 555–562

```
556 Операция — """Test importing an allowed import."""
557 Записывает в result значение await _run_script( "from json import dumps\n" "def run():\n" "    return {'data': dumps([1, 2, 3])}\n" )
562 Вызывает self.assertIn("[1, 2, 3]", result["data"])
```

<a id="sym-2110283"></a>

## test_allowed_submodule_from_import_works

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 564 · function

```
test_allowed_submodule_from_import_works(self)
```

AST · строки 564–572

```
565 Операция — """Test importing a module from a package."""
567 Записывает в result значение await _run_script( "from json.decoder import JSONDecoder\n" "def run():\n" "    return {'data': JSONDecoder().decode('[1]')}\n" )
572 Вызывает self.assertEqual(result["data"], [1])
```

<a id="sym-2110284"></a>

## test_disallowed_import_does_not_execute_preceding_code

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 574 · function

```
test_disallowed_import_does_not_execute_preceding_code(self)
```

AST · строки 574–585

```
575 Операция — """Ensure code can not be executed before imports."""
579 В контексте — with self.assertRaises(ValueError) as ctx
580   Операция — await _run_script( "x = 1 / 0  # would raise ZeroDivisionError if executed\n" "import os\n" f"{self._MINIMAL_RUN}" )
585 Вызывает self.assertIn("'os' is not permitted", str(ctx.exception))
```

<a id="sym-2110285"></a>

## test_exec_builtin_is_not_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 587 · function

```
test_exec_builtin_is_not_available(self)
```

AST · строки 587–594

```
588 Операция — """Ensure using exec() raises."""
589 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
590   Операция — await _run_script( "def run():\n" "    exec('x = 1')\n" "    return {}" )
```

<a id="sym-2110286"></a>

## test_eval_builtin_is_not_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 596 · function

```
test_eval_builtin_is_not_available(self)
```

AST · строки 596–603

```
597 Операция — """Ensure using eval() raises."""
598 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
599   Операция — await _run_script( "def run():\n" "    eval('1 + 1')\n" "    return {}" )
```

<a id="sym-2110287"></a>

## test_open_disallowed_mode_is_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 605 · function

```
test_open_disallowed_mode_is_rejected(self)
```

AST · строки 605–613

```
606 Операция — """Ensure using open with a blocked mode raises."""
607 Записывает в script значение ( "def run():\n" "    open('somefile.txt', 'w')\n" "    return {}\n" )
612 В контексте — with self.assert_raises_runtime_error_with_cause(ValueError)
613   Операция — await _run_script(script)
```

<a id="sym-2110288"></a>

## test_open_path_traversal_is_rejected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 615 · function

```
test_open_path_traversal_is_rejected(self)
```

AST · строки 615–622

```
616 Операция — """Ensure using open using an invalid path raises."""
617 В контексте — with self.assert_raises_runtime_error_with_cause(ValueError)
618   Операция — await _run_script( "def run():\n" "    open('../../../etc/passwd', 'r')\n" "    return {}\n" )
```

<a id="sym-2110289"></a>

## test_compile_builtin_is_not_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 624 · function

```
test_compile_builtin_is_not_available(self)
```

AST · строки 624–631

```
625 Операция — """Ensure using compile() raises."""
626 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
627   Операция — await _run_script( "def run():\n" "    compile('1+1', '<string>', 'eval')\n" "    return {}\n" )
```

<a id="sym-2110290"></a>

## test_input_builtin_is_not_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 633 · function

```
test_input_builtin_is_not_available(self)
```

AST · строки 633–640

```
634 Операция — """Ensure using input() raises."""
635 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
636   Операция — await _run_script( "def run():\n" "    input('prompt: ')\n" "    return {}" )
```

<a id="sym-2110291"></a>

## test_breakpoint_builtin_is_not_available

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 642 · function

```
test_breakpoint_builtin_is_not_available(self)
```

AST · строки 642–649

```
643 Операция — """Ensure using breakpoint() raises."""
644 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
645   Операция — await _run_script( "def run():\n" "    breakpoint()\n" "    return {}" )
```

<a id="sym-2110292"></a>

## test_builtins_mutation_does_not_persist_across_executions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 651 · function

```
test_builtins_mutation_does_not_persist_across_executions(self)
```

AST · строки 651–665

```
652 Операция — """Ensure each execution environment starts with new builtins."""
656 Операция — await _run_script( "__builtins__['injected_fn'] = lambda: 42\n" f"{self._MINIMAL_RUN}" )
660 В контексте — with self.assert_raises_runtime_error_with_cause(NameError)
661   Операция — await _run_script( "def run():\n" "    injected_fn()\n" "    return {}" )
```

<a id="sym-2110293"></a>

## execute_tool

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 668 · function

```
_StrictDict execute_tool( toolset_name: str, tool_name: str, json_input: str )
```

AST · строки 668–673

```
671 Операция — """Provides a _ToolExecutor() for test scripts."""
672 Записывает в _ значение toolset_name, tool_name, json_input
673 Выбрасывает исключение — raise ValueError('Should not be executed outside of the script')
```

<a id="sym-2110294"></a>

## _get_function_body_source

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 676 · function

```
str _get_function_body_source(func: Callable[..., Any])
```

AST · строки 676–694

```
677 Операция — """Get a function body's source code.

    NOTE: This can't handle functions with type annotated arguments.

    Args:
        func: Function to query.

    Returns:
        Source code of the function.
    """
687 Операция — assert func.__doc__, 'Supplied function must have a doc string.'
688 Записывает в source значение inspect.getsource(func)
689 Записывает в body значение source[source.index(':\n'):]
690 Записывает в doc_lines значение len(func.__doc__.splitlines())
691 Записывает в lines значение body.splitlines()[doc_lines + 1:]
692 Записывает в indent значение len(lines[0]) - len(lines[0].lstrip())
693 Записывает в lines значение [line[indent:] for line in lines]
694 Возвращает '\n'.join(lines)
```

<a id="sym-2110295"></a>

## successful_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 711 · function

```
successful_script()
```

AST · строки 711–714

```
712 Операция — """Successful script."""
713 Вложенное определение — def run(): # pylint: disable=unused-variable
```

<a id="sym-2110296"></a>

## successful_script::run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 713 · function

```
successful_script::run()
```

AST · строки 713–714

```
714 Возвращает {'foo': 'bar'}
```

<a id="sym-2110297"></a>

## bad_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 717 · function

```
bad_script()
```

AST · строки 717–738

```
718 Операция — """Bad script"""
720 Операция — import json
722 Вложенное определение — def run_bad_method():
727 Вложенное определение — def run_bad_typed_method():
732 Вложенное определение — def run_multiple_bad_methods():
736 Вложенное определение — def run(): # pylint: disable=unused-variable
```

<a id="sym-2110298"></a>

## bad_script::run_bad_method

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 722 · function

```
bad_script::run_bad_method()
```

AST · строки 722–725

```
723 Вызывает execute_tool( f'{BAD_TOOLSET_NAME}.bad_tool', json.dumps({'msg': 'hi'}) )
```

<a id="sym-2110299"></a>

## bad_script::run_bad_typed_method

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 727 · function

```
bad_script::run_bad_typed_method()
```

AST · строки 727–730

```
728 Вызывает execute_tool( f'{BAD_TOOLSET_NAME}.bad_typed_tool', json.dumps({'msg': 'hi'}) )
```

<a id="sym-2110300"></a>

## bad_script::run_multiple_bad_methods

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 732 · function

```
bad_script::run_multiple_bad_methods()
```

AST · строки 732–734

```
733 Вызывает run_bad_method()
734 Вызывает run_bad_typed_method()
```

<a id="sym-2110301"></a>

## bad_script::run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 736 · function

```
bad_script::run()
```

AST · строки 736–738

```
737 Вызывает run_multiple_bad_methods()
738 Выбрасывает исключение — raise RuntimeError('should never get here')
```

<a id="sym-2110302"></a>

## test_succesful_tool

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 740 · function

```
test_succesful_tool(self)
```

AST · строки 740–750

```
741 Операция — """Testing calling a successful tool via the registry."""
742 Записывает в result значение await execute_tool_via_registry( self._TOOLSET_NAME, ProgrammaticToolset.execute_tool_script.__name__, {'script': _get_function_body_source(self.successful_script)} )
747 Вызывает self.assertDictEqual( result, {'returnValue': json.dumps({'foo': 'bar'})} )
```

<a id="sym-2110303"></a>

## test_call_other_tools_with_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 752 · function

```
test_call_other_tools_with_error(self)
```

AST · строки 752–769

```
753 Операция — """Exception raised in tool calls from script should raise immediately
    before executing remainder of script.
    """
756 В контексте — with self.assertRaises(ToolsetToolInvocationError) as context
757   Записывает в script значение ( _get_function_body_source(self.bad_script) .replace('BAD_TOOLSET_NAME', f'"{BAD_TOOLSET_NAME}"') )
761   Записывает в _ значение await execute_tool_via_registry( self._TOOLSET_NAME, ProgrammaticToolset.execute_tool_script.__name__, {'script': script} )
766 Вызывает self.assertIn('Bad tool bad', str(context.exception))
767 Вызывает self.assertIn('Script error in ', str(context.exception))
768 Вызывает self.assertNotIn('is not valid', str(context.exception))
769 Вызывает self.assertNotIn('should never get here', str(context.exception))
```

<a id="sym-2110304"></a>

## test_execute_tool_rejects_malformed_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 775 · function

```
test_execute_tool_rejects_malformed_names(self)
```

AST · строки 775–788

```
776 Операция — """Names that don't conform to ``<toolset>.<tool>`` are rejected at
    the sandbox boundary so the agent sees a clear shape error that
    points at the canonical source (the tool list) rather than a
    registry lookup failure."""
780 Цикл — for name in ('no_dot', 'ToolsetNameWithoutTool.', '.ToolnameWithoutToolset')
781   В контексте — with self.subTest(name=name)
782     Записывает в script значение ( 'def run():\n' f'    return execute_tool({name!r}, "{{}}")' )
786     В контексте — with self.assert_raises_runtime_error_with_cause(ValueError) as ctx
787       Операция — await _run_script(script)
788     Вызывает self.assertIn('tool list', str(ctx.exception.__cause__))
```

<a id="sym-2110305"></a>

## bad_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 798 · function

```
None bad_script()
```

AST · строки 798–809

```
799 Операция — """Contains code for a bad script."""
801 Операция — import json
803 Вложенное определение — def call_bad_tool():
807 Вложенное определение — def run(): # type: ignore
```

<a id="sym-2110306"></a>

## bad_script::call_bad_tool

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 803 · function

```
bad_script::call_bad_tool()
```

AST · строки 803–804

```
804 Вызывает execute_tool(f'{BAD_TOOLSET_NAME}.bad_tool', json.dumps({'msg': 'hi'}))
```

<a id="sym-2110307"></a>

## bad_script::run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 807 · function

```
bad_script::run()
```

AST · строки 807–809

```
808 Вызывает call_bad_tool()
809 Возвращает {}
```

<a id="sym-2110308"></a>

## test_execute_tool_error_includes_line_number_and_source_line

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 811 · function

```
test_execute_tool_error_includes_line_number_and_source_line(self)
```

AST · строки 811–819

```
812 Операция — """Ensure execute_tool script error messages include line number and source."""
813 В контексте — with self.assertRaises(RuntimeError) as ctx
814   Операция — await _run_script( _get_function_body_source(self.bad_script) .replace('BAD_TOOLSET_NAME', f'"{BAD_TOOLSET_NAME}"') )
818 Вызывает self.assertIn("line 5", str(ctx.exception))
819 Вызывает self.assertIn("execute_tool(", str(ctx.exception))
```

<a id="sym-2110309"></a>

## setUpClass

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 830 · function

```
setUpClass(cls)
```

AST · строки 830–833

```
831 Вызывает unreal.ToolsetRegistry.register_toolset_class( unreal.FakeErrorProneToolset )
```

<a id="sym-2110310"></a>

## tearDownClass

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 836 · function

```
tearDownClass(cls)
```

AST · строки 836–839

```
837 Вызывает unreal.ToolsetRegistry.unregister_toolset_class( unreal.FakeErrorProneToolset )
```

<a id="sym-2110311"></a>

## catch_exception_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 842 · function

```
None catch_exception_script()
```

AST · строки 842–862

```
843 Операция — """Reports whether an exception was caught and its message."""
845 Вложенное определение — def run(): # type: ignore
```

<a id="sym-2110312"></a>

## catch_exception_script::run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 845 · function

```
catch_exception_script::run()
```

AST · строки 845–862

```
847 Операция — import json
849 Записывает в caught значение False
850 Записывает в message значение ''
851 Защищённый блок — try
852   Вызывает execute_tool( f'{FAKE_ERROR_PRONE_TOOLSET_NAME}.{BUGGY_TOOL_NAME}', json.dumps({}) )
856   Обработчик исключения — except Exception as e: # pylint: disable=broad-exception-caught
857     Записывает в caught значение True
858     Записывает в message значение str(e)
859 Обновляет result операцией : dict[str, Any] = с { 'caught': caught, 'message': message }
862 Возвращает result
```

<a id="sym-2110313"></a>

## test_try_except_catches_native_failure

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 864 · function

```
test_try_except_catches_native_failure(self)
```

AST · строки 864–882

```
865 Операция — """The script's try/except must catch the C++ RaiseScriptError."""
866 Вызывает self.assertDictEqual( await _run_script( _get_function_body_source(self.catch_exception_script) .replace( 'FAKE_ERROR_PRONE_TOOLSET_NAME', f'"{FAKE_ERROR_PRONE_TOOLSET_NAME}"' ) .replace('BUGGY_TOOL_NAME', f'"{BUGGY_TOOL_NAME}"') ), { 'caught': True, 'message': ( 'Script error in ' f'{FAKE_ERROR_PRONE_TOOLSET_NAME}.{BUGGY_TOOL_NAME}:\n' f'{BUGGY_TOOL_ERROR_MESSAGE}' ) })
```

<a id="sym-2110314"></a>

## test_value_error_round_trips_class_and_message

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 895 · function

```
test_value_error_round_trips_class_and_message(self)
```

AST · строки 895–909

```
896 Операция — """A ValueError raised inside run() must surface its class and message.

    Acceptance criterion from UE-377456: a script raising
    ValueError("x") inside execute_tool must return an error containing
    both 'ValueError' and 'x' to the caller.
    """
902 В контексте — with self.assert_raises_runtime_error_with_cause(ValueError) as ctx
903   Операция — await _run_script( "def run():\n" "    raise ValueError('boom-payload')" )
907 Записывает в message значение str(ctx.exception)
908 Вызывает self.assertIn("ValueError", message)
909 Вызывает self.assertIn("boom-payload", message)
```

<a id="sym-2110315"></a>

## test_empty_message_still_includes_exception_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 911 · function

```
test_empty_message_still_includes_exception_class(self)
```

AST · строки 911–926

```
912 Операция — """An exception with empty str(exc) must still carry its class name.

    Reproduces the production failure pattern where the inner error
    body collapsed to nothing and the wrap layer surfaced only
    'line N: <empty>' to the model. The class name is the floor of
    actionable signal we always preserve.
    """
919 В контексте — with self.assertRaises(RuntimeError) as ctx
920   Операция — await _run_script( "def run():\n" "    raise ValueError()\n" )
924 Записывает в message значение str(ctx.exception)
925 Вызывает self.assertIn("ValueError", message)
926 Вызывает self.assertIn("line 2", message)
```

<a id="sym-2110316"></a>

## test_traceback_includes_nested_helper_frames

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 928 · function

```
test_traceback_includes_nested_helper_frames(self)
```

AST · строки 928–952

```
929 Операция — """Nested helper calls inside the script must appear in the traceback.

    Without a script-only traceback the call site reported is only the
    outermost line in run(), hiding which helper actually raised. The
    model needs every script frame to localize the failure.
    """
935 Записывает в script значение ( "def inner():\n" "    raise ValueError('deep')\n" "\n" "def middle():\n" "    inner()\n" "\n" "def run():\n" "    middle()\n" "    return {}\n" )
946 В контексте — with self.assertRaises(RuntimeError) as ctx
947   Операция — await _run_script(script)
948 Записывает в message значение str(ctx.exception)
949 Вызывает self.assertIn("Traceback (script frames only):", message)
950 Вызывает self.assertIn("in inner", message)
951 Вызывает self.assertIn("in middle", message)
952 Вызывает self.assertIn("in run", message)
```

<a id="sym-2110317"></a>

## test_traceback_uses_script_placeholder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 954 · function

```
test_traceback_uses_script_placeholder(self)
```

AST · строки 954–970

```
955 Операция — """The temporary script path must be normalized to '<script>'.

    The on-disk script is a per-execution hashed temp file under
    Saved/. Paths like `agent_script_5D7EE7BC...py` are noise to the
    model and break cross-trace matching. Pin the stable label so it
    cannot drift back.
    """
962 Записывает в script значение ( "def run():\n" "    raise ValueError('x')\n" )
966 В контексте — with self.assertRaises(RuntimeError) as ctx
967   Операция — await _run_script(script)
968 Записывает в message значение str(ctx.exception)
969 Вызывает self.assertIn('File "<script>"', message)
970 Вызывает self.assertNotIn("agent_script_", message)
```

<a id="sym-2110318"></a>

## test_extreme_recursion_truncates_middle_frames

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 972 · function

```
test_extreme_recursion_truncates_middle_frames(self)
```

AST · строки 972–1001

```
973 Операция — """Deep recursion must produce a bounded traceback with an omitted marker.

    Without truncation a recursion-depth failure produces ~1000 frames of
    repetition that drown out the actual signal and balloon the message
    size. Both ends of the call chain are kept; the redundant middle is
    dropped with a marker so the omission is explicit.
    """
980 Записывает в script значение ( "def recurse(n):\n" "    recurse(n + 1)\n" "\n" "def run():\n" "    recurse(0)\n" "    return {}\n" )
988 В контексте — with self.assertRaises(RuntimeError) as ctx
989   Операция — await _run_script(script)
990 Записывает в message значение str(ctx.exception)
991 Вызывает self.assertIn("RecursionError", message)
992 Вызывает self.assertIn("frames omitted", message)
993 Вызывает self.assertIn("in run", message)
994 Вызывает self.assertIn("in recurse", message)
995 Записывает в traceback_section значение message.split( "Traceback (script frames only):\n", 1)[1]
997 Записывает в formatted_frame_count значение sum( 1 for line in traceback_section.splitlines() if line.lstrip().startswith("File ") )
1001 Вызывает self.assertLessEqual(formatted_frame_count, _MAX_SCRIPT_FRAMES)
```

<a id="sym-2110319"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1017 · function

```
__init__( self, *, initial_active_count: int = 0, initial_undo_count: int = 0, )
```

AST · строки 1017–1033

```
1024 Записывает в self._active_count значение initial_active_count
1028 Записывает в self._active_undo_count значение initial_undo_count
1031 Обновляет self._pending_dirty операцией : bool | None = с ( False if initial_active_count > 0 else None)
1033 Обновляет self.calls операцией : list[tuple[str, tuple[Any, ...]]] = с []
```

<a id="sym-2110320"></a>

## call_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1036 · function

```
list[str] call_names(self)
```

AST · строки 1036–1038

```
1037 Операция — """Names of recorded calls in order, e.g. ['begin_transaction', ...]."""
1038 Возвращает [name for name, _ in self.calls]
```

<a id="sym-2110321"></a>

## active_undo_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1041 · function

```
int active_undo_count(self)
```

AST · строки 1041–1043

```
1042 Операция — """Snapshot of the committed undo-stack depth, for assertions."""
1043 Возвращает self._active_undo_count
```

<a id="sym-2110322"></a>

## begin_transaction

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1047 · function

```
int begin_transaction(self, context: str, description: str, primary_object: Any)
```

AST · строки 1047–1054

```
1049 Вызывает self.calls.append((self.BEGIN, (context, description, primary_object)))
1050 Записывает в prior значение self._active_count
1051 Если self._active_count == 0
1052   Записывает в self._pending_dirty значение False
1053 Обновляет self._active_count операцией += с 1
1054 Возвращает prior
```

<a id="sym-2110323"></a>

## end_transaction

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1056 · function

```
None end_transaction(self)
```

AST · строки 1056–1067

```
1057 Вызывает self.calls.append((self.END, ()))
1058 Если self._active_count <= 0
1059   Завершает вызов без значения
1060 Обновляет self._active_count операцией -= с 1
1061 Если self._active_count == 0
1062   Если self._pending_dirty
1064     Обновляет self._active_undo_count операцией += с 1
1067   Записывает в self._pending_dirty значение None
```

<a id="sym-2110324"></a>

## undo_transaction

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1071 · function

```
None undo_transaction(self)
```

AST · строки 1071–1074

```
1072 Вызывает self.calls.append((self.UNDO, ()))
1073 Если self._active_undo_count > 0
1074   Обновляет self._active_undo_count операцией -= с 1
```

<a id="sym-2110325"></a>

## get_active_undo_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1076 · function

```
int get_active_undo_count(self)
```

AST · строки 1076–1079

```
1077 Операция — """Mirrors UToolsetLibrary::GetActiveUndoCount."""
1078 Вызывает self.calls.append((self.GET_ACTIVE_UNDO_COUNT, ()))
1079 Возвращает self._active_undo_count
```

<a id="sym-2110326"></a>

## mark_modified

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1083 · function

```
None mark_modified(self)
```

AST · строки 1083–1092

```
1084 Операция — """Simulate a UObject->Modify() during the open outermost transaction.

    Without this call a begin/end pair is treated as transient, matching
    UTransBuffer::End's behavior of dropping a transaction whose records
    contain no changes.
    """
1090 Операция — assert self._pending_dirty is not None, ( "No outermost transaction is open")
1092 Записывает в self._pending_dirty значение True
```

<a id="sym-2110327"></a>

## _patched

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1107 · function

```
Generator[_FakeTransactionRecorder,None,None] _patched( self, *, initial_active_count: int = 0, initial_undo_count: int = 0, )
```

AST · строки 1107–1119

```
1112 Операция — """Install the fake recorder for SystemLibrary + ToolsetLibrary."""
1113 Записывает в fake значение _FakeTransactionRecorder( initial_active_count=initial_active_count, initial_undo_count=initial_undo_count, )
1117 В контексте — with mock.patch.object(unreal, 'SystemLibrary', fake), \ mock.patch.object(unreal, 'ToolsetLibrary', fake)
1119   Передаёт управление итератору — yield fake
```

<a id="sym-2110328"></a>

## test_no_commit_dirty_undoes_only_own_record

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1121 · function

```
test_no_commit_dirty_undoes_only_own_record(self)
```

AST · строки 1121–1132

```
1122 Операция — """Without commit() at outermost level and a dirty transaction:
    end_transaction commits the record, then undo_transaction rolls
    it back. The pre-existing entries on the undo stack must remain
    untouched (active_undo_count returns to its starting value).
    """
1127 В контексте — with self._patched(initial_undo_count=2) as fake
1128   В контексте — with _TransactionScope("Ctx", "Desc")
1129     Вызывает fake.mark_modified()
1131 Вызывает self.assertEqual(fake.active_undo_count, 2)
1132 Вызывает self.assertIn(_FakeTransactionRecorder.UNDO, fake.call_names)
```

<a id="sym-2110329"></a>

## test_no_commit_empty_does_not_undo_prior_unrelated_work

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1134 · function

```
test_no_commit_empty_does_not_undo_prior_unrelated_work(self)
```

AST · строки 1134–1156

```
1135 Операция — """An empty (transient) _TransactionScope must not pop the prior
    unrelated transaction off the undo stack.

    Reproduces the field bug: after a fresh EDA session's
    execute_tool_script failed before any tool reached a Modify(),
    the slate "Undo Execute tool script" notification fired but the
    entry actually rolled back came from the user's earlier work
    (or a prior EDA session). UE's UTransBuffer::End drops a
    begin/end pair whose records contain no changes, so a blind
    undo_transaction() after End targets whatever was previously on
    top of the buffer.
    """
1147 В контексте — with self._patched(initial_undo_count=1) as fake
1148   В контексте — with _TransactionScope("ProgrammaticToolset", "Execute tool script")
1149     Операция — pass
1151 Вызывает self.assertEqual( fake.active_undo_count, 1, "Empty transaction must not pop the unrelated prior entry")
1154 Вызывает self.assertNotIn( _FakeTransactionRecorder.UNDO, fake.call_names, "undo_transaction must not fire when nothing was recorded")
```

<a id="sym-2110330"></a>

## test_commit_skips_undo

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1158 · function

```
test_commit_skips_undo(self)
```

AST · строки 1158–1167

```
1159 Операция — """commit() before exit suppresses the undo even when dirty."""
1160 В контексте — with self._patched() as fake
1161   В контексте — with _TransactionScope("Ctx", "Desc") as scope
1162     Вызывает fake.mark_modified()
1163     Вызывает scope.commit()
1165 Вызывает self.assertNotIn(_FakeTransactionRecorder.UNDO, fake.call_names)
1167 Вызывает self.assertEqual(fake.active_undo_count, 1)
```

<a id="sym-2110331"></a>

## test_no_commit_skips_undo_when_nested

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1169 · function

```
test_no_commit_skips_undo_when_nested(self)
```

AST · строки 1169–1182

```
1170 Операция — """Without commit() when nested: skip undo to avoid reverting
    the enclosing caller's work.

    A nonzero prior_active_count means the caller opened the
    transaction first. UE's nested begin/end share a single
    transaction record, so undoing here would revert state belonging
    to the caller.
    """
1178 В контексте — with self._patched(initial_active_count=1) as fake
1179   В контексте — with _TransactionScope("Ctx", "Desc")
1180     Операция — pass
1182 Вызывает self.assertNotIn(_FakeTransactionRecorder.UNDO, fake.call_names)
```

<a id="sym-2110332"></a>

## test_begin_transaction_arguments

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1184 · function

```
test_begin_transaction_arguments(self)
```

AST · строки 1184–1201

```
1185 Операция — """Context and description are forwarded verbatim to begin_transaction.

    Pinning these matters for users scanning the Edit > Undo history:
    a script-driven change should be self-identifying rather than
    showing up as an anonymous transaction.
    """
1191 В контексте — with self._patched() as fake
1192   В контексте — with _TransactionScope("MyContext", "My description")
1193     Операция — pass
1195 Записывает в begin_calls значение [ args for name, args in fake.calls if name == _FakeTransactionRecorder.BEGIN ]
1199 Вызывает self.assertEqual( begin_calls, [("MyContext", "My description", None)])
```

<a id="sym-2110333"></a>

## test_double_exit_does_not_double_end_or_double_undo

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1203 · function

```
test_double_exit_does_not_double_end_or_double_undo(self)
```

AST · строки 1203–1225

```
1204 Операция — """Calling __exit__ twice must not unbalance begin/end or undo twice.

    UE's transaction system counts begin/end pairs; an extra
    end_transaction would leak a level of nesting that no caller
    opened. A second undo_transaction would pop an unrelated entry
    off the stack. Calling __exit__ twice is treated as a no-op the
    second time around (e.g. if an ExitStack and a higher-level
    caller both try to clean up).
    """
1213 Записывает в scope значение _TransactionScope("Ctx", "Desc")
1214 В контексте — with self._patched() as fake
1215   Вызывает scope.__enter__()
1216   Вызывает fake.mark_modified()
1217   Вызывает scope.__exit__(None, None, None)
1218   Вызывает scope.__exit__(None, None, None)
1220 Вызывает self.assertEqual( fake.call_names.count(_FakeTransactionRecorder.BEGIN), 1)
1222 Вызывает self.assertEqual( fake.call_names.count(_FakeTransactionRecorder.END), 1)
1224 Вызывает self.assertEqual( fake.call_names.count(_FakeTransactionRecorder.UNDO), 1)
```

<a id="sym-2110334"></a>

## test_exit_without_enter_is_a_noop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_programmatic.py, строка 1227 · function

```
test_exit_without_enter_is_a_noop(self)
```

AST · строки 1227–1238

```
1228 Операция — """__exit__ without a prior __enter__ must not call end_transaction.

    Protects against a half-constructed scope (e.g. exception in
    owner's setup that runs __exit__ during cleanup before the
    transaction was opened) leaking an unmatched end_transaction.
    """
1234 Записывает в scope значение _TransactionScope("Ctx", "Desc")
1235 В контексте — with self._patched() as fake
1236   Вызывает scope.__exit__(None, None, None)
1238 Вызывает self.assertEqual(fake.call_names, [])
```

<a id="sym-2110335"></a>

## create_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 20 · function

```
Iterator[unreal.Actor] create_actor( name: str = 'test_actor', actor_type: unreal.Class = unreal.Actor.static_class(), transform: unreal.Transform = unreal.Transform(), parent: unreal.Actor | None = None, snap_to_ground: bool = False)
```

AST · строки 20–32

```
24 В контексте — with unreal.ScopedEditorTransaction('create_actor_test')
25   Обновляет test_actor операцией : unreal.Actor | None = с None
26   Защищённый блок — try
27     Записывает в test_actor значение SceneTools.add_to_scene_from_class( actor_type, name, transform, parent, snap_to_ground)
29     Передаёт управление итератору — yield test_actor
30   finally
31     Если test_actor
32       Вызывает SceneTools.remove_from_scene(test_actor)
```

<a id="sym-2110336"></a>

## test_can_edit_returns_true_for_scene_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 37 · function

```
test_can_edit_returns_true_for_scene_actor(self)
```

AST · строки 37–40

```
38 Операция — """An actor in the current level should be editable when source control is not enabled."""
39 В контексте — with create_actor() as test_actor
40   Вызывает self.assertTrue(SceneTools.can_edit(test_actor))
```

<a id="sym-2110337"></a>

## test_can_edit_false_when_checked_out_by_other

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 42 · function

```
test_can_edit_false_when_checked_out_by_other(self)
```

AST · строки 42–48

```
43 Операция — """can_edit returns False when the actor's package is checked out by another user."""
44 Записывает в mock_state значение MagicMock()
45 Записывает в mock_state.is_checked_out_other значение True
46 В контексте — with create_actor() as test_actor
47   В контексте — with patch.object(SceneTools, '_sc_state', return_value=mock_state)
48     Вызывает self.assertFalse(SceneTools.can_edit(test_actor))
```

<a id="sym-2110338"></a>

## test_is_checked_out_false_for_scene_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 50 · function

```
test_is_checked_out_false_for_scene_actor(self)
```

AST · строки 50–53

```
51 Операция — """An actor in the current level should not be checked out when source control is not enabled."""
52 В контексте — with create_actor() as test_actor
53   Вызывает self.assertFalse(SceneTools.is_checked_out(test_actor))
```

<a id="sym-2110339"></a>

## test_is_checked_out_true_when_checked_out_by_me

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 55 · function

```
test_is_checked_out_true_when_checked_out_by_me(self)
```

AST · строки 55–61

```
56 Операция — """is_checked_out returns True when the actor's package is checked out by the current user."""
57 Записывает в mock_state значение MagicMock()
58 Записывает в mock_state.is_checked_out значение True
59 В контексте — with create_actor() as test_actor
60   В контексте — with patch.object(SceneTools, '_sc_state', return_value=mock_state)
61     Вызывает self.assertTrue(SceneTools.is_checked_out(test_actor))
```

<a id="sym-2110340"></a>

## test_create_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 63 · function

```
test_create_actor(self)
```

AST · строки 63–69

```
64 Операция — """Ensures we can set and get actor labels"""
65 Записывает в name значение 'create_test'
66 Записывает в transform значение unreal.Transform(unreal.Vector(1, 2, 3))
67 В контексте — with create_actor(name=name, transform=transform) as test_actor
68   Вызывает self.assertEqual(test_actor.get_actor_label(), name)
69   Вызывает self.assertEqual(test_actor.get_actor_location(), transform.translation)
```

<a id="sym-2110341"></a>

## test_add_to_scene_from_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 71 · function

```
test_add_to_scene_from_asset(self)
```

AST · строки 71–85

```
72 Операция — """Ensures we can add an actor to the scene using an asset path."""
73 Записывает в name значение 'asset_path_test'
74 В контексте — with create_temp_folder() as test_folder
75   Записывает в blueprint значение BlueprintTools.create(test_folder, 'test_bp', unreal.Actor.static_class())
76   Записывает в bp_path значение blueprint.get_path_name()
77   В контексте — with unreal.ScopedEditorTransaction('test_create_actor_from_asset_path')
78     Обновляет test_actor операцией : unreal.Actor | None = с None
79     Защищённый блок — try
80       Записывает в test_actor значение SceneTools.add_to_scene_from_asset(bp_path, name, unreal.Transform())
81       Вызывает self.assertIsNotNone(test_actor)
82       Вызывает self.assertEqual(test_actor.get_actor_label(), name)
83     finally
84       Если test_actor
85         Вызывает SceneTools.remove_from_scene(test_actor)
```

<a id="sym-2110342"></a>

## test_find_actor_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 87 · function

```
test_find_actor_name(self)
```

AST · строки 87–94

```
88 Операция — """Ensures we can find actors by name"""
89 Записывает в name значение 'create_test'
90 В контексте — with create_actor(name=name) as test_actor
91   Записывает в found значение SceneTools.find_actors(name=name)
92   Вызывает self.assertEqual(len(found), 1)
93   Вызывает self.assertEqual(found[0], test_actor)
94 Вызывает self.assertEqual(len(SceneTools.find_actors(name=name)), 0)
```

<a id="sym-2110343"></a>

## test_find_actor_tag

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 96 · function

```
test_find_actor_tag(self)
```

AST · строки 96–103

```
97 Операция — """Ensures we can find actors by tag"""
98 Записывает в tag значение 'test_tag'
99 В контексте — with create_actor(name='tagged_actor') as tagged, create_actor(name='untagged_actor') as untagged
100   Записывает в tagged.tags значение [unreal.Name(tag)]
101   Записывает в found значение SceneTools.find_actors(tag=tag)
102   Вызывает self.assertIn(tagged, found)
103   Вызывает self.assertNotIn(untagged, found)
```

<a id="sym-2110344"></a>

## test_find_actor_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 105 · function

```
test_find_actor_class(self)
```

AST · строки 105–111

```
106 Операция — """Ensures we can find actors by class"""
107 В контексте — with create_actor(actor_type=ToolsetTestActor.static_class()) as test_actor
108   Записывает в found значение SceneTools.find_actors(actor_type=ToolsetTestActor.static_class())
109   Вызывает self.assertEqual(len(found), 1)
110   Вызывает self.assertEqual(found[0], test_actor)
111 Вызывает self.assertEqual(len(SceneTools.find_actors(actor_type=ToolsetTestActor.static_class())), 0)
```

<a id="sym-2110345"></a>

## test_create_actor_with_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 113 · function

```
test_create_actor_with_parent(self)
```

AST · строки 113–123

```
114 Операция — """Ensures a child actor's world position reflects its transform relative to the parent."""
115 Записывает в parent_pos значение unreal.Vector(100, 200, 300)
116 Записывает в child_offset значение unreal.Vector(10, 0, 0)
117 В контексте — with create_actor(transform=unreal.Transform(parent_pos)) as parent
118   В контексте — with create_actor(transform=unreal.Transform(child_offset), parent=parent) as child
119     Записывает в expected значение parent_pos.add(child_offset)
120     Записывает в actual значение child.get_actor_location()
121     Вызывает self.assertAlmostEqual(actual.x, expected.x, delta=0.1)
122     Вызывает self.assertAlmostEqual(actual.y, expected.y, delta=0.1)
123     Вызывает self.assertAlmostEqual(actual.z, expected.z, delta=0.1)
```

<a id="sym-2110346"></a>

## test_create_actor_with_parent_rotation

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 125 · function

```
test_create_actor_with_parent_rotation(self)
```

AST · строки 125–146

```
126 Операция — """Ensures a child's world transform accounts for the parent's rotation.

    With the parent rotated 90° yaw, a child offset along local +X should end
    up displaced along world +Y, and the child should inherit the parent's rotation.
    """
131 Записывает в parent_pos значение unreal.Vector(100, 200, 300)
132 Записывает в parent_rot значение unreal.Rotator(0, 0, 90)
133 Записывает в child_offset значение unreal.Vector(10, 0, 0)
134 В контексте — with create_actor(transform=unreal.Transform(parent_pos, parent_rot)) as parent
135   В контексте — with create_actor(transform=unreal.Transform(child_offset), parent=parent) as child: # Local +X (10, 0, 0) rotated 90° yaw becomes world +Y offset (0, 10, 0).
137     Записывает в expected_pos значение parent_pos.add(unreal.Vector(0, 10, 0))
138     Записывает в actual_pos значение child.get_actor_location()
139     Вызывает self.assertAlmostEqual(actual_pos.x, expected_pos.x, delta=0.1)
140     Вызывает self.assertAlmostEqual(actual_pos.y, expected_pos.y, delta=0.1)
141     Вызывает self.assertAlmostEqual(actual_pos.z, expected_pos.z, delta=0.1)
143     Записывает в actual_rot значение child.get_actor_rotation()
144     Вызывает self.assertAlmostEqual(actual_rot.yaw, parent_rot.yaw, delta=0.1)
145     Вызывает self.assertAlmostEqual(actual_rot.pitch, parent_rot.pitch, delta=0.1)
146     Вызывает self.assertAlmostEqual(actual_rot.roll, parent_rot.roll, delta=0.1)
```

<a id="sym-2110347"></a>

## test_find_actor_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 148 · function

```
test_find_actor_parent(self)
```

AST · строки 148–152

```
149 Операция — """Ensures we can find actors by parent"""
150 В контексте — with (create_actor() as parent_actor, create_actor(parent=parent_actor) as test_actor)
151   Записывает в found значение SceneTools.find_actors(root=parent_actor)
152   Вызывает self.assertCountEqual(found, [test_actor, parent_actor])
```

<a id="sym-2110348"></a>

## test_find_actor_parent_and_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 154 · function

```
test_find_actor_parent_and_class(self)
```

AST · строки 154–171

```
155 Операция — """Ensures actor_type filter is applied when searching by parent.

    Tests two cases: actor_type=Actor (base class, matches all children) and
    actor_type=StaticMeshActor (no children of that type, so the result excludes them).
    """
160 В контексте — with (create_actor() as parent, create_actor(parent=parent) as child): # With the base Actor class, both parent and child should be returned.
163   Записывает в found значение SceneTools.find_actors( root=parent, actor_type=unreal.Actor.static_class())
165   Вызывает self.assertIn(parent, found)
166   Вызывает self.assertIn(child, found)
168   Записывает в found_sm значение SceneTools.find_actors( root=parent, actor_type=unreal.StaticMeshActor.static_class())
170   Вызывает self.assertNotIn(parent, found_sm)
171   Вызывает self.assertNotIn(child, found_sm)
```

<a id="sym-2110349"></a>

## test_find_actor_parent_class_and_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 173 · function

```
test_find_actor_parent_class_and_bounds(self)
```

AST · строки 173–192

```
174 Операция — """Ensures actor_type filter is applied to candidates when root and bounds are both set."""
175 Записывает в pos значение unreal.Vector(0, 0, 100000)
176 Записывает в bounds значение unreal.Box( min=unreal.Vector(-1000, -1000, 99000), max=unreal.Vector(1000, 1000, 101000))
179 В контексте — with create_actor(transform=unreal.Transform(pos)) as parent
180   В контексте — with create_actor(parent=parent) as child: # With Actor class, both actors should be found within bounds.
182     Записывает в found значение SceneTools.find_actors( root=parent, bounds=bounds, actor_type=unreal.Actor.static_class())
185     Вызывает self.assertIn(parent, found)
186     Вызывает self.assertIn(child, found)
188     Записывает в found_sm значение SceneTools.find_actors( root=parent, bounds=bounds, actor_type=unreal.StaticMeshActor.static_class())
191     Вызывает self.assertNotIn(parent, found_sm)
192     Вызывает self.assertNotIn(child, found_sm)
```

<a id="sym-2110350"></a>

## test_get_collision_channels

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 194 · function

```
test_get_collision_channels(self)
```

AST · строки 194–196

```
195 Операция — """Ensures get_collision_channels returns correctly."""
196 Вызывает self.assertEqual(SceneTools.get_collision_channels(), ALL_COLLISION_CHANNELS)
```

<a id="sym-2110351"></a>

## test_find_actors_in_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 198 · function

```
test_find_actors_in_bounds(self)
```

AST · строки 198–218

```
199 Операция — """Ensures find_actors returns actors whose bounds overlap the bounding box."""
200 Записывает в cube значение unreal.load_asset('/Engine/BasicShapes/Cube')
201 Если cube is None
202   Вызывает self.skipTest('Basic cube mesh not found')
203 Записывает в inside_pos значение unreal.Vector(0, 0, 100000)
204 Записывает в outside_pos значение unreal.Vector(0, 0, 200000)
205 Записывает в inside_actor значение SceneTools._eas().spawn_actor_from_object(cube, inside_pos)
206 Записывает в outside_actor значение SceneTools._eas().spawn_actor_from_object(cube, outside_pos)
207 Если inside_actor is None or outside_actor is None
208   Вызывает self.skipTest('Could not spawn test cube actors')
209 Защищённый блок — try
210   Записывает в bounds значение unreal.Box( min=unreal.Vector(-1000, -1000, 99000), max=unreal.Vector(1000, 1000, 101000))
213   Записывает в found значение SceneTools.find_actors(bounds=bounds)
214   Вызывает self.assertIn(inside_actor, found)
215   Вызывает self.assertNotIn(outside_actor, found)
216 finally
217   Вызывает SceneTools._eas().destroy_actor(inside_actor)
218   Вызывает SceneTools._eas().destroy_actor(outside_actor)
```

<a id="sym-2110352"></a>

## test_find_actors_in_bounds_with_collision_channels

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 220 · function

```
test_find_actors_in_bounds_with_collision_channels(self)
```

AST · строки 220–244

```
221 Операция — """Ensures collision_channels triggers a physics query, excluding actors without collision."""
222 Записывает в cube значение unreal.load_asset('/Engine/BasicShapes/Cube')
223 Если cube is None
224   Вызывает self.skipTest('Basic cube mesh not found')
225 Записывает в pos значение unreal.Vector(0, 0, 100000)
226 Записывает в bounds значение unreal.Box( min=unreal.Vector(-1000, -1000, 99000), max=unreal.Vector(1000, 1000, 101000))
229 Записывает в physics_actor значение SceneTools._eas().spawn_actor_from_object(cube, pos)
230 Если physics_actor is None
231   Вызывает self.skipTest('Could not spawn test cube actor')
232 Защищённый блок — try
233   В контексте — with create_actor(transform=unreal.Transform(pos)) as no_collision_actor: # Default: bounds overlap check finds both actors.
235     Записывает в found_default значение SceneTools.find_actors(bounds=bounds)
236     Вызывает self.assertIn(physics_actor, found_default)
237     Вызывает self.assertIn(no_collision_actor, found_default)
239     Записывает в found_physics значение SceneTools.find_actors( bounds=bounds, collision_channels=ALL_COLLISION_CHANNELS)
241     Вызывает self.assertIn(physics_actor, found_physics)
242     Вызывает self.assertNotIn(no_collision_actor, found_physics)
243 finally
244   Вызывает SceneTools._eas().destroy_actor(physics_actor)
```

<a id="sym-2110353"></a>

## test_load_get_level

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 246 · function

```
test_load_get_level(self)
```

AST · строки 246–256

```
247 Операция — """Ensure we can change levels and query the current level."""
248 В контексте — with create_temp_folder() as temp_folder
249   Защищённый блок — try
250     Записывает в original_level значение SceneTools.get_current_level()
251     Записывает в test_level_path значение f'{temp_folder}TestLevel'
252     Вызывает self.assertTrue(SceneTools._les().new_level(test_level_path))
253     Записывает в test_level значение SceneTools.get_current_level()
254     Вызывает self.assertEqual(test_level, test_level_path)
255   finally
256     Вызывает SceneTools._les().load_level(original_level)
```

<a id="sym-2110354"></a>

## test_load_level

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 258 · function

```
test_load_level(self)
```

AST · строки 258–280

```
259 Операция — """Ensure we can load a level."""
260 В контексте — with create_temp_folder() as temp_folder
261   Записывает в original_level значение SceneTools.get_current_level()
262   Защищённый блок — try: # Create a test level and switch to it.
264     Записывает в test_level_path1 значение f'{temp_folder}TestLevel1'
265     Вызывает self.assertTrue(SceneTools._les().new_level(test_level_path1))
266     Записывает в test_level значение SceneTools.get_current_level()
267     Вызывает self.assertEqual(test_level, test_level_path1)
270     Записывает в test_level_path2 значение f'{temp_folder}TestLevel2'
271     Вызывает self.assertTrue(SceneTools._les().new_level(test_level_path2))
272     Записывает в test_level значение SceneTools.get_current_level()
273     Вызывает self.assertEqual(test_level, test_level_path2)
276     Вызывает SceneTools.load_level(test_level_path1)
277     Записывает в test_level значение SceneTools.get_current_level()
278     Вызывает self.assertEqual(test_level, test_level_path1)
279   finally
280     Вызывает SceneTools._les().load_level(original_level)
```

<a id="sym-2110355"></a>

## test_load_level_bad_input

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 282 · function

```
test_load_level_bad_input(self)
```

AST · строки 282–310

```
283 Операция — """Ensure load_level fails when given invalid level input."""
284 В контексте — with create_temp_folder() as temp_folder
285   Записывает в original_level значение SceneTools.get_current_level()
286   Защищённый блок — try: # Create a test level and then switch back.
288     Записывает в test_level_path значение f'{temp_folder}TestLevel'
289     Вызывает self.assertTrue(SceneTools._les().new_level(test_level_path))
290     Записывает в test_level значение SceneTools.get_current_level()
291     Вызывает self.assertEqual(test_level, test_level_path)
294     Вызывает unreal.AutomationLibrary.add_expected_plain_log_error( "Can't convert the path 'nonsense' because it does not map to a root", 2)
297     В контексте — with self.assertToolRaisesRuntimeError()
298       Вызывает SceneTools.load_level('nonsense')
300     В контексте — with self.assertToolRaisesRuntimeError()
301       Вызывает SceneTools.load_level(test_level_path + 'foo')
303     Вызывает unreal.AutomationLibrary.add_expected_plain_log_error( 'DoesDirectoryExist failed')
305     Вызывает unreal.AutomationLibrary.add_expected_plain_log_error( 'DoesAssetExist failed')
307     В контексте — with self.assertToolRaisesRuntimeError()
308       Вызывает SceneTools.load_level('')
309   finally
310     Вызывает SceneTools._les().load_level(original_level)
```

<a id="sym-2110356"></a>

## test_load_level_raises_if_never_saved

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 312 · function

```
test_load_level_raises_if_never_saved(self)
```

AST · строки 312–325

```
313 Операция — """Ensures load_level raises RuntimeError for a level that has never
    been saved to disk."""
315 Записывает в original_level значение SceneTools.get_current_level()
316 Если not original_level
317   Вызывает self.skipTest('No level currently open to duplicate.')
318 В контексте — with create_temp_folder() as temp_folder
319   Записывает в test_level_path значение f'{temp_folder}UnsavedLevel'
322   Вызывает self.assertTrue(AssetTools.duplicate(original_level, test_level_path))
323   Вызывает self.assertTrue(AssetTools.is_dirty(test_level_path))
324   В контексте — with self.assertToolRaisesRuntimeError()
325     Вызывает SceneTools.load_level(test_level_path)
```

<a id="sym-2110357"></a>

## test_load_level_raises_if_dirty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 327 · function

```
test_load_level_raises_if_dirty(self)
```

AST · строки 327–344

```
328 Операция — """Ensures load_level raises RuntimeError when the current level has
    unsaved changes."""
330 В контексте — with create_temp_folder() as temp_folder
331   Записывает в original_level значение SceneTools.get_current_level()
332   Записывает в test_level_path значение f'{temp_folder}DirtyLevel'
333   Защищённый блок — try: # new_level saves automatically, so the level is already on disk.
335     Вызывает SceneTools._les().new_level(test_level_path)
337     Вызывает SceneTools.add_to_scene_from_class( unreal.Actor.static_class(), 'DirtyActor', unreal.Transform())
339     Вызывает self.assertTrue(AssetTools.is_dirty(test_level_path))
341     В контексте — with self.assertToolRaisesRuntimeError()
342       Вызывает SceneTools.load_level(test_level_path)
343   finally
344     Вызывает SceneTools._les().load_level(original_level)
```

<a id="sym-2110358"></a>

## test_set_actor_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 346 · function

```
test_set_actor_folder(self)
```

AST · строки 346–352

```
347 Операция — """Ensures we can assign an actor to a folder and retrieve its folder."""
348 В контексте — with create_actor(name='outliner_set_test') as actor
349   Вызывает SceneTools.set_actor_folder(actor, 'TestFolder')
350   Вызывает self.assertIn(actor, SceneTools.get_actors_in_folder('TestFolder'))
351   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor), 'TestFolder')
352   Вызывает SceneTools.delete_folder('TestFolder')
```

<a id="sym-2110359"></a>

## test_set_actor_folder_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 354 · function

```
test_set_actor_folder_root(self)
```

AST · строки 354–360

```
355 Операция — """Ensures passing an empty string moves the actor to the root."""
356 В контексте — with create_actor(name='outliner_root_test') as actor
357   Вызывает SceneTools.set_actor_folder(actor, 'SomeFolder')
358   Вызывает SceneTools.delete_folder('SomeFolder')
359   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor), '')
360   Вызывает self.assertNotIn('SomeFolder', SceneTools.get_folders())
```

<a id="sym-2110360"></a>

## test_get_folders_includes_parents

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 362 · function

```
test_get_folders_includes_parents(self)
```

AST · строки 362–372

```
363 Операция — """Ensures get_folders includes all intermediate parent paths."""
364 В контексте — with create_actor(name='outliner_nested_test') as actor
365   Вызывает SceneTools.set_actor_folder(actor, 'A/B/C')
366   Записывает в folders значение SceneTools.get_folders()
367   Вызывает self.assertIn('A', folders)
368   Вызывает self.assertIn('A/B', folders)
369   Вызывает self.assertIn('A/B/C', folders)
370   Вызывает SceneTools.delete_folder('A/B/C')
371   Вызывает SceneTools.delete_folder('A/B')
372   Вызывает SceneTools.delete_folder('A')
```

<a id="sym-2110361"></a>

## test_get_actors_in_folder_non_recursive

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 374 · function

```
test_get_actors_in_folder_non_recursive(self)
```

AST · строки 374–384

```
375 Операция — """Ensures non-recursive get_actors_in_folder returns only direct members."""
376 В контексте — with (create_actor(name='outliner_direct') as actor_direct, create_actor(name='outliner_sub') as actor_sub)
378   Вызывает SceneTools.set_actor_folder(actor_direct, 'Parent')
379   Вызывает SceneTools.set_actor_folder(actor_sub, 'Parent/Sub')
380   Записывает в direct значение SceneTools.get_actors_in_folder('Parent', recursive=False)
381   Вызывает self.assertIn(actor_direct, direct)
382   Вызывает self.assertNotIn(actor_sub, direct)
383   Вызывает SceneTools.delete_folder('Parent/Sub')
384   Вызывает SceneTools.delete_folder('Parent')
```

<a id="sym-2110362"></a>

## test_get_actors_in_folder_actors_recursive

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 386 · function

```
test_get_actors_in_folder_actors_recursive(self)
```

AST · строки 386–396

```
387 Операция — """Ensures recursive get_actors_in_folder includes sub-folder actors."""
388 В контексте — with (create_actor(name='outliner_rec_direct') as actor_direct, create_actor(name='outliner_rec_sub') as actor_sub)
390   Вызывает SceneTools.set_actor_folder(actor_direct, 'RecParent')
391   Вызывает SceneTools.set_actor_folder(actor_sub, 'RecParent/Sub')
392   Записывает в recursive значение SceneTools.get_actors_in_folder('RecParent', recursive=True)
393   Вызывает self.assertIn(actor_direct, recursive)
394   Вызывает self.assertIn(actor_sub, recursive)
395   Вызывает SceneTools.delete_folder('RecParent/Sub')
396   Вызывает SceneTools.delete_folder('RecParent')
```

<a id="sym-2110363"></a>

## test_rename_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 398 · function

```
test_rename_folder(self)
```

AST · строки 398–409

```
399 Операция — """Ensures rename_folder updates paths for actors in the folder and sub-folders."""
400 В контексте — with (create_actor(name='rename_root') as actor_root, create_actor(name='rename_child') as actor_child)
402   Вызывает SceneTools.set_actor_folder(actor_root, 'OldFolder')
403   Вызывает SceneTools.set_actor_folder(actor_child, 'OldFolder/Sub')
404   Записывает в count значение SceneTools.rename_folder('OldFolder', 'NewFolder')
405   Вызывает self.assertEqual(count, 2)
406   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_root), 'NewFolder')
407   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_child), 'NewFolder/Sub')
408   Вызывает SceneTools.delete_folder('NewFolder/Sub')
409   Вызывает SceneTools.delete_folder('NewFolder')
```

<a id="sym-2110364"></a>

## test_rename_folder_does_not_affect_sibling

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 411 · function

```
test_rename_folder_does_not_affect_sibling(self)
```

AST · строки 411–422

```
412 Операция — """Ensures rename_folder does not alter actors in sibling folders."""
413 В контексте — with (create_actor(name='rename_target') as actor_target, create_actor(name='rename_sibling') as actor_sibling)
415   Вызывает SceneTools.set_actor_folder(actor_target, 'Rename/Target')
416   Вызывает SceneTools.set_actor_folder(actor_sibling, 'Rename/Sibling')
417   Вызывает SceneTools.rename_folder('Rename/Target', 'Rename/Renamed')
418   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_target), 'Rename/Renamed')
419   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_sibling), 'Rename/Sibling')
420   Вызывает SceneTools.delete_folder('Rename/Renamed')
421   Вызывает SceneTools.delete_folder('Rename/Sibling')
422   Вызывает SceneTools.delete_folder('Rename')
```

<a id="sym-2110365"></a>

## test_delete_folder_moves_to_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 424 · function

```
test_delete_folder_moves_to_parent(self)
```

AST · строки 424–435

```
425 Операция — """Ensures delete_folder moves direct actors to the parent and preserves sub-folders."""
426 В контексте — with (create_actor(name='delete_direct') as actor_direct, create_actor(name='delete_sub') as actor_sub)
428   Вызывает SceneTools.set_actor_folder(actor_direct, 'Parent/ToDelete')
429   Вызывает SceneTools.set_actor_folder(actor_sub, 'Parent/ToDelete/Sub')
430   Записывает в count значение SceneTools.delete_folder('Parent/ToDelete')
431   Вызывает self.assertEqual(count, 2)
432   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_direct), 'Parent')
433   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor_sub), 'Parent/Sub')
434   Вызывает SceneTools.delete_folder('Parent/Sub')
435   Вызывает SceneTools.delete_folder('Parent')
```

<a id="sym-2110366"></a>

## test_delete_top_level_folder_moves_to_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 437 · function

```
test_delete_top_level_folder_moves_to_root(self)
```

AST · строки 437–443

```
438 Операция — """Ensures deleting a top-level folder moves actors to the outliner root."""
439 В контексте — with create_actor(name='delete_top') as actor
440   Вызывает SceneTools.set_actor_folder(actor, 'TopLevel')
441   Записывает в count значение SceneTools.delete_folder('TopLevel')
442   Вызывает self.assertEqual(count, 1)
443   Вызывает self.assertEqual(SceneTools._get_actor_folder(actor), '')
```

<a id="sym-2110367"></a>

## test_require_folder_raises_for_missing_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 445 · function

```
test_require_folder_raises_for_missing_folder(self)
```

AST · строки 445–447

```
446 Операция — """Ensures _require_folder raises ValueError when the folder does not exist."""
447 Вызывает self.assertRaises(ValueError, SceneTools._require_folder, 'DoesNotExist')
```

<a id="sym-2110368"></a>

## test_require_folder_passes_for_existing_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 449 · function

```
test_require_folder_passes_for_existing_folder(self)
```

AST · строки 449–454

```
450 Операция — """Ensures _require_folder does not raise for a folder that exists."""
451 В контексте — with create_actor(name='require_folder_test') as actor
452   Вызывает SceneTools.set_actor_folder(actor, 'ExistingFolder')
453   Вызывает SceneTools._require_folder('ExistingFolder')
454   Вызывает SceneTools.delete_folder('ExistingFolder')
```

<a id="sym-2110369"></a>

## test_find_actors_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 456 · function

```
test_find_actors_in_pie(self)
```

AST · строки 456–466

```
457 Операция — """Ensures find_actors queries the game world when PIE is active."""
458 Записывает в name значение 'pie_find_test'
459 Записывает в editor_world значение SceneTools._ues().get_editor_world()
460 Записывает в mock_ues значение MagicMock()
461 Записывает в mock_ues.get_game_world.return_value значение editor_world
462 В контексте — with create_actor(name=name) as test_actor
463   В контексте — with patch.object(SceneTools, '_ues', return_value=mock_ues)
464     Записывает в found значение SceneTools.find_actors(name=name)
465     Вызывает self.assertEqual(len(found), 1)
466     Вызывает self.assertEqual(found[0], test_actor)
```

<a id="sym-2110370"></a>

## test_add_to_scene_from_class_raises_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 468 · function

```
test_add_to_scene_from_class_raises_in_pie(self)
```

AST · строки 468–473

```
469 Операция — """Ensures add_to_scene_from_class raises RuntimeError when PIE is active."""
470 В контексте — with patch.object(SceneTools, '_is_pie', return_value=True)
471   В контексте — with self.assertToolRaisesRuntimeError()
472     Вызывает SceneTools.add_to_scene_from_class( unreal.Actor.static_class(), 'pie_test', unreal.Transform())
```

<a id="sym-2110371"></a>

## test_add_to_scene_from_asset_raises_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 475 · function

```
test_add_to_scene_from_asset_raises_in_pie(self)
```

AST · строки 475–480

```
476 Операция — """Ensures add_to_scene_from_asset raises RuntimeError when PIE is active."""
477 В контексте — with patch.object(SceneTools, '_is_pie', return_value=True)
478   В контексте — with self.assertToolRaisesRuntimeError()
479     Вызывает SceneTools.add_to_scene_from_asset( '/Game/SomeAsset', 'pie_test', unreal.Transform())
```

<a id="sym-2110372"></a>

## test_trace_world_miss

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 482 · function

```
test_trace_world_miss(self)
```

AST · строки 482–486

```
483 Операция — """Ensures trace_world returns None when nothing is in the path."""
484 Записывает в start значение unreal.Vector(0, 0, 100000)
485 Записывает в end значение unreal.Vector(0, 0, 200000)
486 Вызывает self.assertIsNone(SceneTools.trace_world(start, end))
```

<a id="sym-2110373"></a>

## test_trace_world_hit

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 488 · function

```
test_trace_world_hit(self)
```

AST · строки 488–506

```
489 Операция — """Ensures trace_world returns a positive distance when an object is hit."""
490 Записывает в cube значение unreal.load_asset('/Engine/BasicShapes/Cube')
491 Если cube is None
492   Вызывает self.skipTest('Basic cube mesh not found')
493 Записывает в pos значение unreal.Vector(0, 0, 100000)
494 В контексте — with unreal.ScopedEditorTransaction('test_trace_world_hit')
495   Записывает в actor значение SceneTools._eas().spawn_actor_from_object(cube, pos)
496   Если actor is None
497     Вызывает self.skipTest('Could not spawn test cube actor')
498   Защищённый блок — try
499     Записывает в distance значение SceneTools.trace_world( unreal.Vector(0, 0, 101000), unreal.Vector(0, 0, 99000))
501     Вызывает self.assertIsNotNone(distance)
502     Операция — assert distance is not None
503     Вызывает self.assertGreater(distance, 0)
504     Вызывает self.assertLess(distance, 2000)
505   finally
506     Вызывает SceneTools._eas().destroy_actor(actor)
```

<a id="sym-2110374"></a>

## test_remove_from_scene_raises_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 508 · function

```
test_remove_from_scene_raises_in_pie(self)
```

AST · строки 508–513

```
509 Операция — """Ensures remove_from_scene raises RuntimeError when PIE is active."""
510 В контексте — with create_actor(name='pie_remove_test') as actor
511   В контексте — with patch.object(SceneTools, '_is_pie', return_value=True)
512     В контексте — with self.assertToolRaisesRuntimeError()
513       Вызывает SceneTools.remove_from_scene(actor)
```

<a id="sym-2110375"></a>

## test_merge_actors_raises_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 515 · function

```
test_merge_actors_raises_in_pie(self)
```

AST · строки 515–519

```
516 Операция — """Ensures merge_actors raises when PIE is active."""
517 В контексте — with patch.object(SceneTools, '_is_pie', return_value=True)
518   В контексте — with self.assertToolRaisesRuntimeError()
519     Вызывает SceneTools.merge_actors([], '/Game/Merged')
```

<a id="sym-2110376"></a>

## test_merge_actors

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 521 · function

```
test_merge_actors(self)
```

AST · строки 521–547

```
522 Операция — """Ensures merge_actors combines static mesh actors into a single merged actor."""
523 Записывает в cube значение unreal.load_asset('/Engine/BasicShapes/Cube')
524 Если cube is None
525   Вызывает self.skipTest('Basic cube mesh not found')
526 В контексте — with create_temp_folder() as temp_folder
527   Записывает в actor1 значение SceneTools._eas().spawn_actor_from_object(cube, unreal.Vector(0, 0, 100000))
528   Записывает в actor2 значение SceneTools._eas().spawn_actor_from_object(cube, unreal.Vector(100, 0, 100000))
529   Если actor1 is None or actor2 is None
530     Вызывает self.skipTest('Could not spawn test cube actors')
531   Записывает в merged значение None
532   Защищённый блок — try
533     Записывает в merged значение SceneTools.merge_actors( [actor1, actor2], f'{temp_folder}MergedMesh')
535     Вызывает self.assertIsInstance(merged, unreal.StaticMeshActor)
536     Записывает в origin, extent значение merged.get_actor_bounds(False)
537     Вызывает self.assertAlmostEqual(origin.x, 50, delta=1)
538     Вызывает self.assertAlmostEqual(origin.y, 0, delta=1)
539     Вызывает self.assertAlmostEqual(origin.z, 100000, delta=1)
540     Вызывает self.assertAlmostEqual(extent.x, 100, delta=1)
541     Вызывает self.assertAlmostEqual(extent.y, 50, delta=1)
542     Вызывает self.assertAlmostEqual(extent.z, 50, delta=1)
543   finally
544     Вызывает SceneTools._eas().destroy_actor(actor1)
545     Вызывает SceneTools._eas().destroy_actor(actor2)
546     Если merged
547       Вызывает SceneTools._eas().destroy_actor(merged)
```

<a id="sym-2110377"></a>

## test_create_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 549 · function

```
test_create_level_instance(self)
```

AST · строки 549–569

```
550 Операция — """Ensures we can create a level instance actor referencing an existing level."""
551 В контексте — with create_temp_folder() as temp_folder
552   Записывает в original_level значение SceneTools.get_current_level()
553   Записывает в sub_level_path значение f'{temp_folder}SubLevel'
554   Записывает в working_level_path значение f'{temp_folder}WorkingLevel'
555   Защищённый блок — try
556     Вызывает SceneTools._les().new_level(sub_level_path)
557     Вызывает SceneTools._les().new_level(working_level_path)
558     Обновляет li операцией : unreal.LevelInstance | None = с None
559     Защищённый блок — try
560       Записывает в li значение SceneTools.create_level_instance( sub_level_path, 'test_li', unreal.Transform())
562       Вызывает self.assertIsInstance(li, unreal.LevelInstance)
563       Вызывает self.assertEqual(li.get_actor_label(), 'test_li')
564     finally
565       Если li
566         Вызывает SceneTools._eas().destroy_actor(li)
567   finally
568     Если original_level
569       Вызывает SceneTools._les().load_level(original_level)
```

<a id="sym-2110378"></a>

## test_create_level_instance_raises_for_missing_level

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 571 · function

```
test_create_level_instance_raises_for_missing_level(self)
```

AST · строки 571–574

```
572 Операция — """Ensures create_level_instance raises when the level path does not exist."""
573 В контексте — with self.assertToolRaisesRuntimeError()
574   Вызывает SceneTools.create_level_instance('/Game/DoesNotExist', 'test', unreal.Transform())
```

<a id="sym-2110379"></a>

## test_create_level_instance_raises_in_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 576 · function

```
test_create_level_instance_raises_in_pie(self)
```

AST · строки 576–580

```
577 Операция — """Ensures create_level_instance raises when PIE is active."""
578 В контексте — with patch.object(SceneTools, '_is_pie', return_value=True)
579   В контексте — with self.assertToolRaisesRuntimeError()
580     Вызывает SceneTools.create_level_instance('/Game/SomeLevel', 'test', unreal.Transform())
```

<a id="sym-2110380"></a>

## test_save_actor_raises_for_non_external_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 582 · function

```
test_save_actor_raises_for_non_external_actor(self)
```

AST · строки 582–586

```
583 Операция — """Ensures save_actor raises for a standard level actor that has no individual package."""
584 В контексте — with create_actor(name='save_actor_test') as actor
585   В контексте — with self.assertToolRaisesRuntimeError()
586     Вызывает SceneTools.save_actor(actor)
```

<a id="sym-2110381"></a>

## test_save_actor_saves_external_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 588 · function

```
test_save_actor_saves_external_actor(self)
```

AST · строки 588–595

```
589 Операция — """Ensures save_actor calls save_assets with the actor's package path."""
590 В контексте — with create_actor(name='save_actor_external_test') as actor
591   Записывает в expected_path значение actor.get_package().get_path_name()
592   В контексте — with patch.object(SceneTools, '_is_external_actor', return_value=True)
593     В контексте — with patch.object(AssetTools, 'save_assets', return_value=True) as mock_save
594       Вызывает SceneTools.save_actor(actor)
595       Вызывает mock_save.assert_called_once_with([expected_path])
```

<a id="sym-2110382"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 606 · function

```
setUp(self)
```

AST · строки 606–643

```
607 Вызывает super().setUp()
608 Записывает в self._stack значение ExitStack()
609 Записывает в self.temp_folder значение self._stack.enter_context(create_temp_folder())
610 Записывает в self.li_actor значение None
611 Записывает в self.inner_actor_name значение 'inner_li_test_actor'
612 Записывает в self.original_level значение SceneTools.get_current_level()
613 Если not self.original_level
614   Завершает вызов без значения
616 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
617 Записывает в sub_level_path значение f'{self.temp_folder}LISubLevel'
620 Вызывает SceneTools._les().new_level(sub_level_path)
627 Вызывает SceneTools._les().new_level(f'{self.temp_folder}WorkingLevel')
630 В контексте — with unreal.ScopedEditorTransaction('test_li_setup')
631   Записывает в self.li_actor значение SceneTools._eas().spawn_actor_from_class( unreal.LevelInstance.static_class(), unreal.Vector())
633   Записывает в sub_level_world значение unreal.load_asset(sub_level_path)
634   Вызывает self.li_actor.set_world_asset(sub_level_world)
635 Вызывает SceneTools._les().save_current_level()
638 Вызывает self.assertTrue(lib.level_instance_enter_edit_mode(self.li_actor))
641 В контексте — with unreal.ScopedEditorTransaction('test_li_inner')
642   Вызывает SceneTools.add_to_scene_from_class( unreal.Actor.static_class(), self.inner_actor_name, unreal.Transform())
```

<a id="sym-2110383"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 645 · function

```
None tearDown(self)
```

AST · строки 645–660

```
646 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
647 Записывает в li_actor значение self.li_actor
648 Записывает в self.li_actor значение None
649 Если li_actor
650   Вызывает lib.level_instance_commit(li_actor, True)
651   Записывает в li_actor значение None
656 Вызывает SceneTools._les().save_current_level()
657 Если self.original_level
658   Вызывает SceneTools._les().load_level(self.original_level)
659 Вызывает self._stack.close()
660 Вызывает super().tearDown()
```

<a id="sym-2110384"></a>

## test_find_actors_in_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 662 · function

```
test_find_actors_in_level_instance(self)
```

AST · строки 662–668

```
663 Операция — """Ensures find_actors returns actors inside a level instance in edit mode."""
664 Если not self.original_level
665   Вызывает self.skipTest('No level currently open.')
666 Записывает в found значение SceneTools.find_actors(name=self.inner_actor_name)
667 Вызывает self.assertEqual(len(found), 1)
668 Вызывает self.assertEqual(found[0].get_actor_label(), self.inner_actor_name)
```

<a id="sym-2110385"></a>

## test_find_actors_in_non_editing_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 670 · function

```
test_find_actors_in_non_editing_level_instance(self)
```

AST · строки 670–676

```
671 Операция — """Ensures find_actors returns actors inside a level instance that is not in edit mode."""
672 Если not self.original_level
673   Вызывает self.skipTest('No level currently open.')
674 Записывает в actor значение self._save_and_find_inner_actor()
675 Вызывает self.assertIsNotNone(actor)
676 Вызывает self.assertEqual(actor.get_actor_label(), self.inner_actor_name)
```

<a id="sym-2110386"></a>

## test_edit_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 678 · function

```
test_edit_level_instance(self)
```

AST · строки 678–689

```
679 Операция — """Ensures edit_level_instance enters edit mode successfully."""
680 Если not self.original_level
681   Вызывает self.skipTest('No level currently open.')
682 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
684 Вызывает lib.level_instance_commit(self.li_actor, False)
685 Вызывает SceneTools.edit_level_instance(self.li_actor)
687 Записывает в editable значение lib.level_instance_get_editable_actors(self.li_actor)
688 Записывает в labels значение [a.get_actor_label() for a in editable]
689 Вызывает self.assertIn(self.inner_actor_name, labels)
```

<a id="sym-2110387"></a>

## test_commit_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 691 · function

```
test_commit_level_instance(self)
```

AST · строки 691–702

```
692 Операция — """Ensures commit_level_instance saves changes and exits edit mode."""
693 Если not self.original_level
694   Вызывает self.skipTest('No level currently open.')
695 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
696 Вызывает SceneTools.commit_level_instance(self.li_actor)
698 Записывает в editable значение lib.level_instance_get_editable_actors(self.li_actor)
699 Вызывает self.assertEqual(len(editable), 0)
701 Записывает в found значение SceneTools.find_actors(name=self.inner_actor_name)
702 Вызывает self.assertEqual(len(found), 1)
```

<a id="sym-2110388"></a>

## test_commit_level_instance_discard

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 704 · function

```
test_commit_level_instance_discard(self)
```

AST · строки 704–715

```
705 Операция — """Ensures commit_level_instance with discard=True exits without saving."""
706 Если not self.original_level
707   Вызывает self.skipTest('No level currently open.')
708 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
709 Вызывает SceneTools.commit_level_instance(self.li_actor, discard=True)
711 Записывает в editable значение lib.level_instance_get_editable_actors(self.li_actor)
712 Вызывает self.assertEqual(len(editable), 0)
714 Записывает в found значение SceneTools.find_actors(name=self.inner_actor_name)
715 Вызывает self.assertEqual(len(found), 0)
```

<a id="sym-2110389"></a>

## _save_and_find_inner_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 717 · function

```
unreal.Actor|None _save_and_find_inner_actor(self)
```

AST · строки 717–721

```
718 Операция — """Commits (saves) the current edit to persist the inner actor, then returns it."""
719 Вызывает SceneTools.commit_level_instance(self.li_actor)
720 Записывает в actors значение SceneTools.find_actors(name=self.inner_actor_name)
721 Возвращает actors[0] if actors else None
```

<a id="sym-2110390"></a>

## test_edit_raises_in_locked_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 723 · function

```
test_edit_raises_in_locked_level_instance(self)
```

AST · строки 723–730

```
724 Операция — """Ensures require_editable raises when modifying an actor in a non-editing level instance."""
725 Если not self.original_level
726   Вызывает self.skipTest('No level currently open.')
727 Записывает в actor значение self._save_and_find_inner_actor()
728 Вызывает self.assertIsNotNone(actor)
729 В контексте — with self.assertToolRaisesRuntimeError()
730   Вызывает ActorTools.set_label(actor, 'new_label')
```

<a id="sym-2110391"></a>

## test_object_tools_raises_in_locked_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 732 · function

```
test_object_tools_raises_in_locked_level_instance(self)
```

AST · строки 732–739

```
733 Операция — """Ensures ObjectTools raises when setting properties on an actor in a non-editing level instance."""
734 Если not self.original_level
735   Вызывает self.skipTest('No level currently open.')
736 Записывает в actor значение self._save_and_find_inner_actor()
737 Вызывает self.assertIsNotNone(actor)
738 В контексте — with self.assertToolRaisesRuntimeError()
739   Вызывает ObjectTools.set_properties(actor, '{"ActorLabel": "new_label"}')
```

<a id="sym-2110392"></a>

## test_remove_from_scene_raises_in_locked_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_scene.py, строка 741 · function

```
test_remove_from_scene_raises_in_locked_level_instance(self)
```

AST · строки 741–748

```
742 Операция — """Ensures remove_from_scene raises when the actor is in a non-editing level instance."""
743 Если not self.original_level
744   Вызывает self.skipTest('No level currently open.')
745 Записывает в actor значение self._save_and_find_inner_actor()
746 Вызывает self.assertIsNotNone(actor)
747 В контексте — with self.assertToolRaisesRuntimeError()
748   Вызывает SceneTools.remove_from_scene(actor)
```

<a id="sym-2110393"></a>

## _add_test_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 17 · function

```
str _add_test_socket(mesh: unreal.SkeletalMesh, socket_name: str = 'TestSocket')
```

AST · строки 17–21

```
18 Операция — """Adds a named socket to mesh attached to its first bone. Returns the socket name."""
19 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(mesh)
20 Вызывает SkeletalMeshTools.add_socket(mesh, socket_name, bone_names[0])
21 Возвращает socket_name
```

<a id="sym-2110394"></a>

## _add_test_physics_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 24 · function

```
unreal.PhysicsAsset _add_test_physics_asset(mesh: unreal.SkeletalMesh)
```

AST · строки 24–30

```
25 Операция — """Creates and assigns a physics asset to mesh. Returns the created physics asset."""
26 Записывает в smes значение unreal.get_editor_subsystem(unreal.SkeletalMeshEditorSubsystem)
27 Операция — assert smes
28 Записывает в physics_asset значение smes.create_physics_asset(mesh, set_to_mesh=True)
29 Операция — assert physics_asset
30 Возвращает physics_asset
```

<a id="sym-2110395"></a>

## setUp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 42 · function

```
setUp(self)
```

AST · строки 42–63

```
43 Вызывает super().setUp()
47 Записывает в self._stack значение ExitStack()
48 Записывает в test_folder значение self._stack.enter_context(create_temp_folder())
49 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
50 Операция — assert eas
51 Записывает в copy_path значение f'{test_folder}DefaultSkeletalMesh_Test'
52 Вызывает eas.duplicate_asset(_ENGINE_MESH_PATH, copy_path)
53 Записывает в self.mesh значение unreal.load_asset(copy_path)
54 Операция — assert isinstance(self.mesh, unreal.SkeletalMesh)
56 Записывает в modifier значение unreal.SkeletonModifier()
57 Вызывает modifier.set_skeletal_mesh(self.mesh)
58 Вызывает modifier.add_bone('joint2', 'joint1', unreal.Transform())
59 Вызывает modifier.add_bone('joint3', 'joint2', unreal.Transform())
60 Вызывает modifier.commit_skeleton_to_skeletal_mesh()
62 Записывает в mesh_ref значение self.mesh
63 Вызывает self._stack.callback(SkeletalMeshToolsTestCase._cleanup_skeleton, mesh_ref)
```

<a id="sym-2110396"></a>

## tearDown

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 65 · function

```
None tearDown(self)
```

AST · строки 65–68

```
66 Записывает в self.mesh значение None
67 Вызывает self._stack.close()
68 Вызывает super().tearDown()
```

<a id="sym-2110397"></a>

## _cleanup_skeleton

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 71 · function

```
None _cleanup_skeleton(mesh: unreal.SkeletalMesh)
```

AST · строки 71–79

```
72 Операция — """Removes the test bones and clears the dirty flag on the engine skeleton."""
73 Записывает в modifier значение unreal.SkeletonModifier()
74 Вызывает modifier.set_skeletal_mesh(mesh)
75 Вызывает modifier.remove_bone('joint2', True)
76 Вызывает modifier.commit_skeleton_to_skeletal_mesh()
77 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
78 Если eas
79   Вызывает eas.set_dirty_flag(mesh.skeleton, False)
```

<a id="sym-2110398"></a>

## test_get_lod_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 83 · function

```
test_get_lod_count(self)
```

AST · строки 83–86

```
84 Операция — """Ensures we can get the LOD count from a skeletal mesh."""
85 Записывает в lod_count значение SkeletalMeshTools.get_lod_count(self.mesh)
86 Вызывает self.assertGreaterEqual(lod_count, 1)
```

<a id="sym-2110399"></a>

## test_get_vertex_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 88 · function

```
test_get_vertex_count(self)
```

AST · строки 88–91

```
89 Операция — """Ensures we can get the vertex count for LOD 0."""
90 Записывает в vert_count значение SkeletalMeshTools.get_vertex_count(self.mesh, lod_index=0)
91 Вызывает self.assertGreater(vert_count, 0)
```

<a id="sym-2110400"></a>

## test_get_section_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 93 · function

```
test_get_section_count(self)
```

AST · строки 93–96

```
94 Операция — """Ensures we can get the section count for LOD 0."""
95 Записывает в section_count значение SkeletalMeshTools.get_section_count(self.mesh, lod_index=0)
96 Вызывает self.assertGreater(section_count, 0)
```

<a id="sym-2110401"></a>

## test_invalid_lod_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 98 · function

```
test_invalid_lod_index(self)
```

AST · строки 98–101

```
99 Операция — """Ensures _validate_lod_index raises ValueError for an out-of-range LOD index."""
100 В контексте — with self.assertRaises(ValueError)
101   Вызывает SkeletalMeshTools._validate_lod_index(self.mesh, 999)
```

<a id="sym-2110402"></a>

## test_get_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 103 · function

```
test_get_bounds(self)
```

AST · строки 103–107

```
104 Операция — """Ensures we can get a valid bounding volume for a skeletal mesh."""
105 Записывает в bounds значение SkeletalMeshTools.get_bounds(self.mesh)
106 Вызывает self.assertIsInstance(bounds, unreal.BoxSphereBounds)
107 Вызывает self.assertGreater(bounds.sphere_radius, 0)
```

<a id="sym-2110403"></a>

## test_get_skeleton

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 111 · function

```
test_get_skeleton(self)
```

AST · строки 111–114

```
112 Операция — """Ensures we can retrieve the skeleton from a skeletal mesh."""
113 Записывает в skeleton значение SkeletalMeshTools.get_skeleton(self.mesh)
114 Вызывает self.assertIsInstance(skeleton, unreal.Skeleton)
```

<a id="sym-2110404"></a>

## test_get_bone_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 116 · function

```
test_get_bone_names(self)
```

AST · строки 116–120

```
117 Операция — """Ensures get_bone_names returns a non-empty list containing all bones."""
118 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(self.mesh)
119 Вызывает self.assertGreater(len(bone_names), 0)
120 Вызывает self.assertIn('joint1', bone_names)
```

<a id="sym-2110405"></a>

## test_get_bone_names_root_first

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 122 · function

```
test_get_bone_names_root_first(self)
```

AST · строки 122–125

```
123 Операция — """Ensures the root bone is the first entry in the bone list."""
124 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(self.mesh)
125 Вызывает self.assertEqual(bone_names[0], 'joint1')
```

<a id="sym-2110406"></a>

## test_get_bone_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 127 · function

```
test_get_bone_parent(self)
```

AST · строки 127–130

```
128 Операция — """Ensures get_bone_parent returns the correct parent for non-root bones."""
129 Вызывает self.assertEqual(SkeletalMeshTools.get_bone_parent(self.mesh, 'joint2'), 'joint1')
130 Вызывает self.assertEqual(SkeletalMeshTools.get_bone_parent(self.mesh, 'joint3'), 'joint2')
```

<a id="sym-2110407"></a>

## test_get_bone_parent_root

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 132 · function

```
test_get_bone_parent_root(self)
```

AST · строки 132–134

```
133 Операция — """Ensures get_bone_parent returns an empty string for the root bone."""
134 Вызывает self.assertEqual(SkeletalMeshTools.get_bone_parent(self.mesh, 'joint1'), '')
```

<a id="sym-2110408"></a>

## test_get_bone_children

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 136 · function

```
test_get_bone_children(self)
```

AST · строки 136–139

```
137 Операция — """Ensures get_bone_children returns direct children only."""
138 Вызывает self.assertIn('joint2', SkeletalMeshTools.get_bone_children(self.mesh, 'joint1'))
139 Вызывает self.assertIn('joint3', SkeletalMeshTools.get_bone_children(self.mesh, 'joint2'))
```

<a id="sym-2110409"></a>

## test_get_bone_children_leaf

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 141 · function

```
test_get_bone_children_leaf(self)
```

AST · строки 141–143

```
142 Операция — """Ensures get_bone_children returns an empty list for a leaf bone."""
143 Вызывает self.assertEqual(SkeletalMeshTools.get_bone_children(self.mesh, 'joint3'), [])
```

<a id="sym-2110410"></a>

## test_validate_bone_name_invalid

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 145 · function

```
test_validate_bone_name_invalid(self)
```

AST · строки 145–148

```
146 Операция — """Ensures _validate_bone_name raises ValueError for an unknown bone name."""
147 В контексте — with self.assertRaises(ValueError)
148   Вызывает SkeletalMeshTools._validate_bone_name(self.mesh, 'nonexistent_bone')
```

<a id="sym-2110411"></a>

## test_get_set_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 152 · function

```
test_get_set_material(self)
```

AST · строки 152–160

```
153 Операция — """Ensures set_material assigns a material and get_material retrieves it."""
154 Записывает в slots значение SkeletalMeshTools.get_material_slots(self.mesh)
155 Вызывает self.assertGreater(len(slots), 0)
156 Записывает в new_material значение unreal.load_asset(_ENGINE_MATERIAL_PATH)
157 Вызывает self.assertIsInstance(new_material, unreal.MaterialInterface)
158 Записывает в result значение SkeletalMeshTools.set_material(self.mesh, slots[0], new_material)
159 Вызывает self.assertTrue(result)
160 Вызывает self.assertEqual(SkeletalMeshTools.get_material(self.mesh, slots[0]), new_material)
```

<a id="sym-2110412"></a>

## test_invalid_material_slot_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 162 · function

```
test_invalid_material_slot_name(self)
```

AST · строки 162–165

```
163 Операция — """Ensures _get_material_slot_index raises ValueError for an unknown slot name."""
164 В контексте — with self.assertRaises(ValueError)
165   Вызывает SkeletalMeshTools._get_material_slot_index(self.mesh, 'nonexistent_slot')
```

<a id="sym-2110413"></a>

## test_get_physics_asset_none

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 169 · function

```
test_get_physics_asset_none(self)
```

AST · строки 169–172

```
170 Операция — """Ensures get_physics_asset raises an error when no physics asset is assigned."""
171 В контексте — with self.assertToolRaisesRuntimeError()
172   Вызывает SkeletalMeshTools.get_physics_asset(self.mesh)
```

<a id="sym-2110414"></a>

## test_set_get_physics_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 174 · function

```
test_set_get_physics_asset(self)
```

AST · строки 174–181

```
175 Операция — """Ensures get_physics_asset retrieves and assign_physics_asset reassigns it."""
176 Записывает в physics_asset значение _add_test_physics_asset(self.mesh)
177 Записывает в retrieved значение SkeletalMeshTools.get_physics_asset(self.mesh)
178 Вызывает self.assertEqual(retrieved, physics_asset)
179 Записывает в result значение SkeletalMeshTools.assign_physics_asset(self.mesh, physics_asset)
180 Вызывает self.assertTrue(result)
181 Вызывает self.assertEqual(SkeletalMeshTools.get_physics_asset(self.mesh), physics_asset)
```

<a id="sym-2110415"></a>

## test_get_morph_target_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 185 · function

```
test_get_morph_target_names(self)
```

AST · строки 185–188

```
186 Операция — """Ensures the default skeletal mesh has no morph targets."""
187 Записывает в names значение SkeletalMeshTools.get_morph_target_names(self.mesh)
188 Вызывает self.assertEqual(len(names), 0)
```

<a id="sym-2110416"></a>

## test_get_socket_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 192 · function

```
test_get_socket_names(self)
```

AST · строки 192–196

```
193 Операция — """Ensures get_socket_names reflects sockets added to the mesh."""
194 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(self.mesh)
195 Вызывает SkeletalMeshTools.add_socket(self.mesh, 'TestSocket', bone_names[0])
196 Вызывает self.assertIn('TestSocket', SkeletalMeshTools.get_socket_names(self.mesh))
```

<a id="sym-2110417"></a>

## test_add_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 198 · function

```
test_add_socket(self)
```

AST · строки 198–203

```
199 Операция — """Ensures add_socket creates a socket with the correct name and bone attachment."""
200 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(self.mesh)
201 Записывает в socket значение SkeletalMeshTools.add_socket(self.mesh, 'TestSocket', bone_names[0])
202 Вызывает self.assertEqual(str(socket.socket_name), 'TestSocket')
203 Вызывает self.assertEqual(str(socket.bone_name), bone_names[0])
```

<a id="sym-2110418"></a>

## test_get_socket_bone

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 205 · function

```
test_get_socket_bone(self)
```

AST · строки 205–209

```
206 Операция — """Ensures get_socket_bone returns the bone the socket was attached to."""
207 Записывает в bone_names значение SkeletalMeshTools.get_bone_names(self.mesh)
208 Вызывает SkeletalMeshTools.add_socket(self.mesh, 'TestSocket', bone_names[0])
209 Вызывает self.assertEqual(SkeletalMeshTools.get_socket_bone(self.mesh, 'TestSocket'), bone_names[0])
```

<a id="sym-2110419"></a>

## test_set_get_socket_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 211 · function

```
test_set_get_socket_transform(self)
```

AST · строки 211–224

```
212 Операция — """Ensures set_socket_transform modifies the socket's local transform."""
213 Записывает в socket_name значение _add_test_socket(self.mesh)
214 Записывает в new_transform значение unreal.Transform()
215 Записывает в new_transform.translation значение unreal.Vector(10.0, 20.0, 30.0)
216 Записывает в new_transform.rotation значение unreal.Quat(0.0, 0.0, 0.0, 1.0)
217 Записывает в new_transform.scale3d значение unreal.Vector(1.0, 1.0, 1.0)
219 Вызывает SkeletalMeshTools.set_socket_transform(self.mesh, socket_name, new_transform)
221 Записывает в updated значение SkeletalMeshTools.get_socket_transform(self.mesh, socket_name)
222 Вызывает self.assertAlmostEqual(updated.translation.x, 10.0, places=3)
223 Вызывает self.assertAlmostEqual(updated.translation.y, 20.0, places=3)
224 Вызывает self.assertAlmostEqual(updated.translation.z, 30.0, places=3)
```

<a id="sym-2110420"></a>

## test_rename_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 226 · function

```
test_rename_socket(self)
```

AST · строки 226–235

```
227 Операция — """Ensures rename_socket changes the socket name on the mesh."""
228 Записывает в original_name значение _add_test_socket(self.mesh)
229 Записывает в new_name значение original_name + '_Renamed'
231 Записывает в result значение SkeletalMeshTools.rename_socket(self.mesh, original_name, new_name)
232 Вызывает self.assertTrue(result)
233 Записывает в updated_names значение SkeletalMeshTools.get_socket_names(self.mesh)
234 Вызывает self.assertIn(new_name, updated_names)
235 Вызывает self.assertNotIn(original_name, updated_names)
```

<a id="sym-2110421"></a>

## test_remove_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 237 · function

```
test_remove_socket(self)
```

AST · строки 237–242

```
238 Операция — """Ensures remove_socket deletes the socket from the mesh."""
239 Записывает в socket_name значение _add_test_socket(self.mesh)
240 Записывает в result значение SkeletalMeshTools.remove_socket(self.mesh, socket_name)
241 Вызывает self.assertTrue(result)
242 Вызывает self.assertNotIn(socket_name, SkeletalMeshTools.get_socket_names(self.mesh))
```

<a id="sym-2110422"></a>

## test_find_socket_not_found

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 244 · function

```
test_find_socket_not_found(self)
```

AST · строки 244–247

```
245 Операция — """Ensures _find_socket raises ValueError for a nonexistent socket name."""
246 В контексте — with self.assertRaises(ValueError)
247   Вызывает SkeletalMeshTools._find_socket(self.mesh, 'nonexistent_socket')
```

<a id="sym-2110423"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_skeletal_mesh.py, строка 249 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 249–259

```
250 Операция — """Ensures import_file rejects file extensions FbxFactory does not declare."""
253 Записывает в folder значение os.path.dirname(self.mesh.get_path_name())
254 В контексте — with tempfile.TemporaryDirectory() as tmp_dir
255   Записывает в path значение os.path.join(tmp_dir, 'not_a_skeletal_mesh.obj')
256   В контексте — with open(path, 'w') as f
257     Вызывает f.write('v 0 0 0\n')
258   В контексте — with self.assertToolRaisesRuntimeError()
259     Вызывает SkeletalMeshTools.import_file(folder, 'NotAMesh', path)
```

<a id="sym-2110424"></a>

## _write_obj

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 24 · function

```
str _write_obj(tmp_dir: str, content: str = _TRIANGLE_OBJ)
```

AST · строки 24–29

```
25 Операция — """Writes a Wavefront OBJ to tmp_dir and returns its absolute path."""
26 Записывает в path значение os.path.join(tmp_dir, 'triangle.obj')
27 В контексте — with open(path, 'w') as f
28   Вызывает f.write(content)
29 Возвращает path
```

<a id="sym-2110425"></a>

## create_mesh_copy

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 33 · function

```
Iterator[unreal.StaticMesh] create_mesh_copy()
```

AST · строки 33–42

```
34 Операция — """Creates a writable copy of the engine Cube mesh in a temporary folder."""
35 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
36 Операция — assert eas
37 В контексте — with create_temp_folder() as test_folder
38   Записывает в copy_path значение f'{test_folder}Cube'
39   Вызывает eas.duplicate_asset(_CUBE_PATH, copy_path)
40   Записывает в mesh значение unreal.load_asset(copy_path)
41   Операция — assert isinstance(mesh, unreal.StaticMesh)
42   Передаёт управление итератору — yield mesh
```

<a id="sym-2110426"></a>

## test_get_lod_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 49 · function

```
test_get_lod_count(self)
```

AST · строки 49–53

```
50 Операция — """Ensures we can get the LOD count from a static mesh."""
51 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
52 Записывает в lod_count значение StaticMeshTools.get_lod_count(mesh)
53 Вызывает self.assertGreaterEqual(lod_count, 1)
```

<a id="sym-2110427"></a>

## test_get_triangle_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 55 · function

```
test_get_triangle_count(self)
```

AST · строки 55–59

```
56 Операция — """Ensures we can get the triangle count for LOD 0."""
57 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
58 Записывает в tri_count значение StaticMeshTools.get_triangle_count(mesh, lod_index=0)
59 Вызывает self.assertGreater(tri_count, 0)
```

<a id="sym-2110428"></a>

## test_get_vertex_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 61 · function

```
test_get_vertex_count(self)
```

AST · строки 61–65

```
62 Операция — """Ensures we can get the vertex count for LOD 0."""
63 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
64 Записывает в vert_count значение StaticMeshTools.get_vertex_count(mesh, lod_index=0)
65 Вызывает self.assertGreater(vert_count, 0)
```

<a id="sym-2110429"></a>

## test_invalid_lod_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 67 · function

```
test_invalid_lod_index(self)
```

AST · строки 67–71

```
68 Операция — """Ensures get_triangle_count raises an error for an out-of-range LOD index."""
69 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
70 В контексте — with self.assertToolRaisesRuntimeError()
71   Вызывает StaticMeshTools.get_triangle_count(mesh, lod_index=999)
```

<a id="sym-2110430"></a>

## test_invalid_material_slot_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 73 · function

```
test_invalid_material_slot_name(self)
```

AST · строки 73–77

```
74 Операция — """Ensures get_material raises an error for an unknown slot name."""
75 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
76 В контексте — with self.assertToolRaisesRuntimeError()
77   Вызывает StaticMeshTools.get_material(mesh, 'nonexistent_slot')
```

<a id="sym-2110431"></a>

## test_get_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 79 · function

```
test_get_bounds(self)
```

AST · строки 79–87

```
80 Операция — """Ensures we can get a valid local-space bounding box for a mesh."""
81 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
82 Записывает в bounds значение StaticMeshTools.get_bounds(mesh)
83 Вызывает self.assertIsInstance(bounds, unreal.Box)
84 Записывает в extent значение bounds.max.subtract(bounds.min)
85 Вызывает self.assertGreater(extent.x, 0)
86 Вызывает self.assertGreater(extent.y, 0)
87 Вызывает self.assertGreater(extent.z, 0)
```

<a id="sym-2110432"></a>

## test_get_material_slots

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 89 · function

```
test_get_material_slots(self)
```

AST · строки 89–95

```
90 Операция — """Ensures we can retrieve the list of material slot names."""
91 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
92 Записывает в slots значение StaticMeshTools.get_material_slots(mesh)
93 Вызывает self.assertGreater(len(slots), 0)
94 Цикл — for slot in slots
95   Вызывает self.assertIsInstance(slot, str)
```

<a id="sym-2110433"></a>

## test_get_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 97 · function

```
test_get_material(self)
```

AST · строки 97–103

```
98 Операция — """Ensures we can get the material assigned to a named slot."""
99 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
100 Записывает в slots значение StaticMeshTools.get_material_slots(mesh)
101 Вызывает self.assertGreater(len(slots), 0)
102 Записывает в material значение StaticMeshTools.get_material(mesh, slots[0])
103 Вызывает self.assertIsInstance(material, unreal.MaterialInterface)
```

<a id="sym-2110434"></a>

## test_set_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 105 · function

```
test_set_material(self)
```

AST · строки 105–120

```
106 Операция — """Ensures set_material can clear and restore a material slot."""
107 В контексте — with create_mesh_copy() as mesh
108   Записывает в slots значение StaticMeshTools.get_material_slots(mesh)
109   Записывает в original_material значение StaticMeshTools.get_material(mesh, slots[0])
112   Записывает в slot_index значение mesh.get_material_index(slots[0])
113   Вызывает mesh.modify()
114   Вызывает mesh.set_material(slot_index, None)
115   Вызывает self.assertIsNone(mesh.get_material(slot_index))
118   Записывает в result значение StaticMeshTools.set_material(mesh, slots[0], original_material)
119   Вызывает self.assertTrue(result)
120   Вызывает self.assertEqual(StaticMeshTools.get_material(mesh, slots[0]), original_material)
```

<a id="sym-2110435"></a>

## test_get_set_lod_thresholds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 122 · function

```
test_get_set_lod_thresholds(self)
```

AST · строки 122–134

```
123 Операция — """Ensures we can set LOD screen-size thresholds and read them back."""
124 В контексте — with create_mesh_copy() as mesh
125   Вызывает StaticMeshTools.generate_lods(mesh, [0.5, 0.25])
126   Записывает в lod_count значение StaticMeshTools.get_lod_count(mesh)
127   Записывает в screen_sizes значение StaticMeshTools.get_lod_thresholds(mesh)
128   Вызывает self.assertEqual(len(screen_sizes), lod_count)
129   Записывает в new_thresholds значение [1.5, 0.5, 0.25]
130   Записывает в result значение StaticMeshTools.set_lod_thresholds(mesh, new_thresholds)
131   Вызывает self.assertTrue(result)
132   Записывает в actual значение StaticMeshTools.get_lod_thresholds(mesh)
133   Цикл — for expected, got in zip(new_thresholds, actual)
134     Вызывает self.assertAlmostEqual(expected, got, places=4)
```

<a id="sym-2110436"></a>

## test_set_lod_thresholds_wrong_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 136 · function

```
test_set_lod_thresholds_wrong_count(self)
```

AST · строки 136–141

```
137 Операция — """Ensures set_lod_thresholds raises an error when threshold count mismatches LODs."""
138 В контексте — with create_mesh_copy() as mesh
139   Вызывает StaticMeshTools.generate_lods(mesh, [0.5])
140   В контексте — with self.assertToolRaisesRuntimeError()
141     Вызывает StaticMeshTools.set_lod_thresholds(mesh, [1.0])
```

<a id="sym-2110437"></a>

## test_set_lod_thresholds_non_positive

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 143 · function

```
test_set_lod_thresholds_non_positive(self)
```

AST · строки 143–148

```
144 Операция — """Ensures set_lod_thresholds raises an error for non-positive threshold values."""
145 В контексте — with create_mesh_copy() as mesh
146   Вызывает StaticMeshTools.generate_lods(mesh, [0.5])
147   В контексте — with self.assertToolRaisesRuntimeError()
148     Вызывает StaticMeshTools.set_lod_thresholds(mesh, [1.0, 0.0])
```

<a id="sym-2110438"></a>

## test_set_lod_thresholds_non_descending

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 150 · function

```
test_set_lod_thresholds_non_descending(self)
```

AST · строки 150–157

```
151 Операция — """Ensures set_lod_thresholds raises an error when thresholds are not strictly descending."""
152 В контексте — with create_mesh_copy() as mesh
153   Вызывает StaticMeshTools.generate_lods(mesh, [0.5])
154   В контексте — with self.assertToolRaisesRuntimeError()
155     Вызывает StaticMeshTools.set_lod_thresholds(mesh, [0.5, 1.0])
156   В контексте — with self.assertToolRaisesRuntimeError()
157     Вызывает StaticMeshTools.set_lod_thresholds(mesh, [1.0, 1.0])
```

<a id="sym-2110439"></a>

## test_generate_lods

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 159 · function

```
test_generate_lods(self)
```

AST · строки 159–168

```
160 Операция — """Ensures we can auto-generate LODs with triangle reduction."""
161 В контексте — with create_mesh_copy() as mesh
162   Записывает в total_lods значение StaticMeshTools.generate_lods(mesh, [0.5, 0.25])
163   Вызывает self.assertEqual(total_lods, 3)
164   Вызывает self.assertEqual(StaticMeshTools.get_lod_count(mesh), 3)
165   Записывает в thresholds значение StaticMeshTools.get_lod_thresholds(mesh)
166   Вызывает self.assertAlmostEqual(thresholds[0], 2.0, places=4)
167   Вызывает self.assertAlmostEqual(thresholds[1], 0.75, places=4)
168   Вызывает self.assertAlmostEqual(thresholds[2], 0.5625, places=4)
```

<a id="sym-2110440"></a>

## test_generate_lods_invalid_percents

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 170 · function

```
test_generate_lods_invalid_percents(self)
```

AST · строки 170–178

```
171 Операция — """Ensures generate_lods raises an error for out-of-range triangle percentages."""
172 Записывает в mesh значение unreal.load_asset(_CUBE_PATH)
173 В контексте — with self.assertToolRaisesRuntimeError()
174   Вызывает StaticMeshTools.generate_lods(mesh, [])
175 В контексте — with self.assertToolRaisesRuntimeError()
176   Вызывает StaticMeshTools.generate_lods(mesh, [0.0])
177 В контексте — with self.assertToolRaisesRuntimeError()
178   Вызывает StaticMeshTools.generate_lods(mesh, [1.5])
```

<a id="sym-2110441"></a>

## test_remove_lods

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 180 · function

```
test_remove_lods(self)
```

AST · строки 180–187

```
181 Операция — """Ensures that removing LODs returns the mesh to a single LOD."""
182 В контексте — with create_mesh_copy() as mesh
183   Вызывает StaticMeshTools.generate_lods(mesh, [0.5])
184   Вызывает self.assertEqual(StaticMeshTools.get_lod_count(mesh), 2)
185   Записывает в result значение StaticMeshTools.remove_lods(mesh)
186   Вызывает self.assertTrue(result)
187   Вызывает self.assertEqual(StaticMeshTools.get_lod_count(mesh), 1)
```

<a id="sym-2110442"></a>

## test_generate_and_remove_convex_collisions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 189 · function

```
test_generate_and_remove_convex_collisions(self)
```

AST · строки 189–202

```
190 Операция — """Ensures convex collision can be generated and then fully removed."""
191 В контексте — with create_mesh_copy() as mesh
192   Записывает в smes значение unreal.get_editor_subsystem(unreal.StaticMeshEditorSubsystem)
193   Операция — assert smes
195   Записывает в result значение StaticMeshTools.generate_convex_collisions(mesh, hull_count=2)
196   Вызывает self.assertTrue(result)
197   Вызывает self.assertGreater(smes.get_convex_collision_count(mesh), 0)
199   Записывает в result значение StaticMeshTools.remove_collisions(mesh)
200   Вызывает self.assertTrue(result)
201   Вызывает self.assertEqual(smes.get_convex_collision_count(mesh), 0)
202   Вызывает self.assertEqual(smes.get_simple_collision_count(mesh), 0)
```

<a id="sym-2110443"></a>

## test_get_set_nanite_enabled

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 204 · function

```
test_get_set_nanite_enabled(self)
```

AST · строки 204–211

```
205 Операция — """Ensures we can toggle the Nanite enabled state on a mesh copy."""
206 В контексте — with create_mesh_copy() as mesh
207   Записывает в original значение StaticMeshTools.is_nanite_enabled(mesh)
208   Вызывает StaticMeshTools.set_nanite_enabled(mesh, not original)
209   Вызывает self.assertEqual(StaticMeshTools.is_nanite_enabled(mesh), not original)
210   Вызывает StaticMeshTools.set_nanite_enabled(mesh, original)
211   Вызывает self.assertEqual(StaticMeshTools.is_nanite_enabled(mesh), original)
```

<a id="sym-2110444"></a>

## test_import_file_obj

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 213 · function

```
test_import_file_obj(self)
```

AST · строки 213–221

```
214 Операция — """Ensures import_file produces a StaticMesh with the OBJ's triangle."""
215 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
216   Записывает в path значение _write_obj(tmp_dir)
217   Записывает в result значение StaticMeshTools.import_file(folder, 'ImportedMesh', path)
218   Вызывает self.assertEqual(len(result), 1)
219   Записывает в mesh значение result[0]
220   Вызывает self.assertIsInstance(mesh, unreal.StaticMesh)
221   Вызывает self.assertEqual(StaticMeshTools.get_triangle_count(mesh, lod_index=0), 1)
```

<a id="sym-2110445"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_static_mesh.py, строка 223 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 223–230

```
224 Операция — """Ensures import_file rejects file extensions FbxFactory does not declare."""
225 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
226   Записывает в path значение os.path.join(tmp_dir, 'not_a_mesh.txt')
227   В контексте — with open(path, 'w') as f
228     Вызывает f.write('hello')
229   В контексте — with self.assertToolRaisesRuntimeError()
230     Вызывает StaticMeshTools.import_file(folder, 'NotAMesh', path)
```

<a id="sym-2110446"></a>

## create_string_table

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 16 · function

```
Iterator[unreal.StringTable] create_string_table(name: str = 'test_string_table')
```

AST · строки 16–18

```
17 В контексте — with create_temp_folder() as folder
18   Передаёт управление итератору — yield StringTableTools.create(folder, name)
```

<a id="sym-2110447"></a>

## test_create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 24 · function

```
test_create(self)
```

AST · строки 24–27

```
25 Операция — """Ensures we can create a StringTable asset."""
26 В контексте — with create_string_table() as string_table
27   Вызывает self.assertIsInstance(string_table, unreal.StringTable)
```

<a id="sym-2110448"></a>

## test_get_table_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 29 · function

```
test_get_table_id(self)
```

AST · строки 29–33

```
30 Операция — """Ensures get_table_id returns the full object path of the string table asset."""
31 В контексте — with create_string_table('my_string_table') as string_table
32   Записывает в table_id значение StringTableTools.get_table_id(string_table)
33   Вызывает self.assertEqual(table_id, string_table.get_path_name())
```

<a id="sym-2110449"></a>

## test_get_namespace

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 35 · function

```
test_get_namespace(self)
```

AST · строки 35–38

```
36 Операция — """Ensures get_namespace returns the asset name as the default namespace."""
37 В контексте — with create_string_table('my_table') as string_table
38   Вызывает self.assertEqual('my_table', StringTableTools.get_namespace(string_table))
```

<a id="sym-2110450"></a>

## test_list_keys_empty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 40 · function

```
test_list_keys_empty(self)
```

AST · строки 40–43

```
41 Операция — """Ensures list_keys returns an empty list for a new string table."""
42 В контексте — with create_string_table() as string_table
43   Вызывает self.assertEqual(StringTableTools.list_keys(string_table), [])
```

<a id="sym-2110451"></a>

## test_set_entry_adds_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 45 · function

```
test_set_entry_adds_key(self)
```

AST · строки 45–49

```
46 Операция — """Ensures set_entry adds the key to list_keys."""
47 В контексте — with create_string_table() as string_table
48   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Hello World')
49   Вызывает self.assertIn('TestKey', StringTableTools.list_keys(string_table))
```

<a id="sym-2110452"></a>

## test_get_entry

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 51 · function

```
test_get_entry(self)
```

AST · строки 51–55

```
52 Операция — """Ensures get_entry returns the value that was set."""
53 В контексте — with create_string_table() as string_table
54   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Hello World')
55   Вызывает self.assertEqual(StringTableTools.get_entry(string_table, 'TestKey'), 'Hello World')
```

<a id="sym-2110453"></a>

## test_get_entry_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 57 · function

```
test_get_entry_nonexistent(self)
```

AST · строки 57–61

```
58 Операция — """Ensures get_entry raises an error for a key that does not exist."""
59 В контексте — with create_string_table() as string_table
60   В контексте — with self.assertToolRaisesRuntimeError()
61     Вызывает StringTableTools.get_entry(string_table, 'DoesNotExist')
```

<a id="sym-2110454"></a>

## test_set_entry_update

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 63 · function

```
test_set_entry_update(self)
```

AST · строки 63–68

```
64 Операция — """Ensures set_entry replaces the value of an existing key."""
65 В контексте — with create_string_table() as string_table
66   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Initial Value')
67   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Updated Value')
68   Вызывает self.assertEqual(StringTableTools.get_entry(string_table, 'TestKey'), 'Updated Value')
```

<a id="sym-2110455"></a>

## test_set_entry_preserves_others

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 70 · function

```
test_set_entry_preserves_others(self)
```

AST · строки 70–76

```
71 Операция — """Ensures set_entry does not affect other entries."""
72 В контексте — with create_string_table() as string_table
73   Вызывает StringTableTools.set_entry(string_table, 'KeyA', 'Value A')
74   Вызывает StringTableTools.set_entry(string_table, 'KeyB', 'Value B')
75   Вызывает self.assertEqual(StringTableTools.get_entry(string_table, 'KeyA'), 'Value A')
76   Вызывает self.assertEqual(StringTableTools.get_entry(string_table, 'KeyB'), 'Value B')
```

<a id="sym-2110456"></a>

## test_remove_entry

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 78 · function

```
test_remove_entry(self)
```

AST · строки 78–84

```
79 Операция — """Ensures remove_entry removes the key from list_keys when other entries remain."""
80 В контексте — with create_string_table() as string_table
81   Вызывает StringTableTools.set_entry(string_table, 'KeyA', 'Value A')
82   Вызывает StringTableTools.set_entry(string_table, 'KeyB', 'Value B')
83   Вызывает StringTableTools.remove_entry(string_table, 'KeyA')
84   Вызывает self.assertNotIn('KeyA', StringTableTools.list_keys(string_table))
```

<a id="sym-2110457"></a>

## test_remove_entry_nonexistent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 86 · function

```
test_remove_entry_nonexistent(self)
```

AST · строки 86–91

```
87 Операция — """Ensures remove_entry raises an error for a key that does not exist."""
88 В контексте — with create_string_table() as string_table
89   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Hello World')
90   В контексте — with self.assertToolRaisesRuntimeError()
91     Вызывает StringTableTools.remove_entry(string_table, 'DoesNotExist')
```

<a id="sym-2110458"></a>

## test_remove_entry_last_fails_gracefully

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 93 · function

```
test_remove_entry_last_fails_gracefully(self)
```

AST · строки 93–103

```
94 Операция — """Ensures remove_entry fails gracefully when removing the last entry.

    The Unreal StringTableLibrary does not support clearing all entries from a
    StringTable programmatically (import_table_from_csv_string ignores empty CSVs).
    The entry should remain after a failed removal.
    """
100 В контексте — with create_string_table() as string_table
101   Вызывает StringTableTools.set_entry(string_table, 'TestKey', 'Hello World')
102   Вызывает StringTableTools.remove_entry(string_table, 'TestKey')
103   Вызывает self.assertIn('TestKey', StringTableTools.list_keys(string_table))
```

<a id="sym-2110459"></a>

## test_remove_entry_preserves_others

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 105 · function

```
test_remove_entry_preserves_others(self)
```

AST · строки 105–113

```
106 Операция — """Ensures remove_entry does not affect other entries."""
107 В контексте — with create_string_table() as string_table
108   Вызывает StringTableTools.set_entry(string_table, 'KeyA', 'Value A')
109   Вызывает StringTableTools.set_entry(string_table, 'KeyB', 'Value B')
110   Вызывает StringTableTools.remove_entry(string_table, 'KeyA')
111   Вызывает self.assertNotIn('KeyA', StringTableTools.list_keys(string_table))
112   Вызывает self.assertIn('KeyB', StringTableTools.list_keys(string_table))
113   Вызывает self.assertEqual(StringTableTools.get_entry(string_table, 'KeyB'), 'Value B')
```

<a id="sym-2110460"></a>

## test_list_keys_reflects_additions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 115 · function

```
test_list_keys_reflects_additions(self)
```

AST · строки 115–123

```
116 Операция — """Ensures list_keys count grows as entries are added."""
117 В контексте — with create_string_table() as string_table
118   Вызывает StringTableTools.set_entry(string_table, 'Key1', 'Value 1')
119   Вызывает StringTableTools.set_entry(string_table, 'Key2', 'Value 2')
120   Записывает в keys значение StringTableTools.list_keys(string_table)
121   Вызывает self.assertIn('Key1', keys)
122   Вызывает self.assertIn('Key2', keys)
123   Вызывает self.assertEqual(len(keys), 2)
```

<a id="sym-2110461"></a>

## test_import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 125 · function

```
test_import_file(self)
```

AST · строки 125–138

```
126 Операция — """Ensures import_file populates a StringTable from a CSV's Key/SourceString rows."""
127 Записывает в csv_content значение 'Key,SourceString\nGreeting,Hello\nFarewell,Goodbye\n'
128 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
129   Записывает в path значение os.path.join(tmp_dir, 'strings.csv')
130   В контексте — with open(path, 'w') as f
131     Вызывает f.write(csv_content)
132   Записывает в result значение StringTableTools.import_file(folder, 'ImportedStrings', path)
133   Вызывает self.assertEqual(len(result), 1)
134   Записывает в table значение result[0]
135   Вызывает self.assertIsInstance(table, unreal.StringTable)
136   Вызывает self.assertEqual(set(StringTableTools.list_keys(table)), {'Greeting', 'Farewell'})
137   Вызывает self.assertEqual(StringTableTools.get_entry(table, 'Greeting'), 'Hello')
138   Вызывает self.assertEqual(StringTableTools.get_entry(table, 'Farewell'), 'Goodbye')
```

<a id="sym-2110462"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_string_table.py, строка 140 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 140–147

```
141 Операция — """Ensures import_file rejects file extensions other than .csv."""
142 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
143   Записывает в path значение os.path.join(tmp_dir, 'strings.json')
144   В контексте — with open(path, 'w') as f
145     Вызывает f.write('{}')
146   В контексте — with self.assertToolRaisesRuntimeError()
147     Вызывает StringTableTools.import_file(folder, 'NotStrings', path)
```

<a id="sym-2110463"></a>

## _write_tga

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 18 · function

```
str _write_tga(tmp_dir: str, width: int, height: int)
```

AST · строки 18–40

```
19 Операция — """Writes a minimal 24-bit uncompressed TGA to tmp_dir and returns its path.

    Unreal can import this format without any external dependencies.
    """
23 Записывает в path значение os.path.join(tmp_dir, 'texture.tga')
27 Записывает в header значение struct.pack( '<BBBHHBHHHHBB', 0, 0, 2, 0, 0, 0, 0, 0, width, height, 24, 0, )
36 В контексте — with open(path, 'wb') as f
37   Вызывает f.write(header)
39   Вызывает f.write(b'\xff\x00\xff' * (width * height))
40 Возвращает path
```

<a id="sym-2110464"></a>

## create_temp_texture

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 44 · function

```
Iterator[unreal.Texture2D] create_temp_texture( asset_name: str = 'Tex', width: int = 4, height: int = 8)
```

AST · строки 44–62

```
46 Операция — """Creates a minimal TGA file, imports it as a Texture2D, and cleans up on exit.

    Args:
        asset_name: The name to give the imported asset.
        width: Image width in pixels. Should be a power-of-two.
        height: Image height in pixels. Should be a power-of-two.

    Yields:
        The imported Texture2D asset.
    """
56 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
57   Записывает в path значение _write_tga(tmp_dir, width, height)
58   Записывает в imported значение TextureTools.import_file(folder, asset_name, path)
59   Записывает в texture значение imported[0]
60   Операция — assert isinstance(texture, unreal.Texture2D), ( f'Imported asset is not a Texture2D: {type(texture).__name__}')
62   Передаёт управление итератору — yield texture
```

<a id="sym-2110465"></a>

## test_get_size

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 68 · function

```
test_get_size(self)
```

AST · строки 68–74

```
69 Операция — """Ensures that get_size returns the correct dimensions for an imported texture."""
70 В контексте — with create_temp_texture(width=4, height=8) as texture
71   Записывает в size значение TextureTools.get_size(texture)
72   Вызывает self.assertIsInstance(size, unreal.IntPoint)
73   Вызывает self.assertEqual(size.x, 4)
74   Вызывает self.assertEqual(size.y, 8)
```

<a id="sym-2110466"></a>

## test_set_and_get_compression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 76 · function

```
test_set_and_get_compression(self)
```

AST · строки 76–81

```
77 Операция — """Ensures that compressionSettings can be written and read back via ObjectTools."""
78 В контексте — with create_temp_texture() as texture
79   Вызывает ObjectTools.set_properties(texture, json.dumps({'compressionSettings': 'TC_Normalmap'}))
80   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['compressionSettings']))
81   Вызывает self.assertEqual(result['compressionSettings'], 'TC_Normalmap')
```

<a id="sym-2110467"></a>

## test_set_and_get_srgb

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 83 · function

```
test_set_and_get_srgb(self)
```

AST · строки 83–88

```
84 Операция — """Ensures that sRGB can be written and read back via ObjectTools."""
85 В контексте — with create_temp_texture() as texture
86   Вызывает ObjectTools.set_properties(texture, json.dumps({'sRGB': False}))
87   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['sRGB']))
88   Вызывает self.assertFalse(result['sRGB'])
```

<a id="sym-2110468"></a>

## test_set_and_get_filter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 90 · function

```
test_set_and_get_filter(self)
```

AST · строки 90–95

```
91 Операция — """Ensures that filter can be written and read back via ObjectTools."""
92 В контексте — with create_temp_texture() as texture
93   Вызывает ObjectTools.set_properties(texture, json.dumps({'filter': 'TF_Nearest'}))
94   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['filter']))
95   Вызывает self.assertEqual(result['filter'], 'TF_Nearest')
```

<a id="sym-2110469"></a>

## test_set_and_get_lod_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 97 · function

```
test_set_and_get_lod_group(self)
```

AST · строки 97–102

```
98 Операция — """Ensures that lODGroup can be written and read back via ObjectTools."""
99 В контексте — with create_temp_texture() as texture
100   Вызывает ObjectTools.set_properties(texture, json.dumps({'lODGroup': 'TEXTUREGROUP_UI'}))
101   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['lODGroup']))
102   Вызывает self.assertEqual(result['lODGroup'], 'TEXTUREGROUP_UI')
```

<a id="sym-2110470"></a>

## test_set_and_get_mip_gen_settings

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 104 · function

```
test_set_and_get_mip_gen_settings(self)
```

AST · строки 104–109

```
105 Операция — """Ensures that mipGenSettings can be written and read back via ObjectTools."""
106 В контексте — with create_temp_texture() as texture
107   Вызывает ObjectTools.set_properties(texture, json.dumps({'mipGenSettings': 'TMGS_NoMipmaps'}))
108   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['mipGenSettings']))
109   Вызывает self.assertEqual(result['mipGenSettings'], 'TMGS_NoMipmaps')
```

<a id="sym-2110471"></a>

## test_set_and_get_address_mode

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 111 · function

```
test_set_and_get_address_mode(self)
```

AST · строки 111–118

```
112 Операция — """Ensures that addressX and addressY can be written and read back via ObjectTools."""
113 В контексте — with create_temp_texture() as texture
114   Вызывает ObjectTools.set_properties( texture, json.dumps({'addressX': 'TA_Clamp', 'addressY': 'TA_Mirror'}))
116   Записывает в result значение json.loads(ObjectTools.get_properties(texture, ['addressX', 'addressY']))
117   Вызывает self.assertEqual(result['addressX'], 'TA_Clamp')
118   Вызывает self.assertEqual(result['addressY'], 'TA_Mirror')
```

<a id="sym-2110472"></a>

## test_import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 120 · function

```
test_import_file(self)
```

AST · строки 120–130

```
121 Операция — """Ensures import_file produces a Texture2D with the source image's dimensions."""
122 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
123   Записывает в path значение _write_tga(tmp_dir, width=4, height=8)
124   Записывает в result значение TextureTools.import_file(folder, 'ImportedTex', path)
125   Вызывает self.assertEqual(len(result), 1)
126   Записывает в texture значение result[0]
127   Вызывает self.assertIsInstance(texture, unreal.Texture2D)
128   Записывает в size значение TextureTools.get_size(texture)
129   Вызывает self.assertEqual(size.x, 4)
130   Вызывает self.assertEqual(size.y, 8)
```

<a id="sym-2110473"></a>

## test_import_file_unsupported_extension

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/tests/test_texture.py, строка 132 · function

```
test_import_file_unsupported_extension(self)
```

AST · строки 132–139

```
133 Операция — """Ensures import_file rejects file extensions TextureFactory does not declare."""
134 В контексте — with create_temp_folder() as folder, tempfile.TemporaryDirectory() as tmp_dir
135   Записывает в path значение os.path.join(tmp_dir, 'not_an_image.txt')
136   В контексте — with open(path, 'w') as f
137     Вызывает f.write('hello')
138   В контексте — with self.assertToolRaisesRuntimeError()
139     Вызывает TextureTools.import_file(folder, 'NotATexture', path)
```

<a id="sym-2110474"></a>

## get_label

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 17 · function

```
str get_label(actor: unreal.Actor)
```

AST · строки 17–26

```
18 Операция — """Returns the actor's human friendly name as it appears in the editor.

    Args:
        actor: The actor to query.

    Returns:
        The label for the actor.
    """
26 Возвращает actor.get_actor_label()
```

<a id="sym-2110475"></a>

## set_label

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 30 · function

```
bool set_label(actor: unreal.Actor, label: str)
```

AST · строки 30–42

```
31 Операция — """Sets the human-friendly name of the actor.

    Args:
        actor: The actor to modify.
        label: The new name for the actor.

    Returns:
        True if the label was updated correctly.
    """
40 Вызывает require_editable(actor)
41 Вызывает actor.set_actor_label(label)
42 Возвращает actor.get_actor_label() == label
```

<a id="sym-2110476"></a>

## get_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 46 · function

```
list[str] get_tags(actor: unreal.Actor)
```

AST · строки 46–55

```
47 Операция — """Returns the list of tags on an actor.

    Args:
        actor: The actor to query.

    Returns:
        The tags on the actor as strings.
    """
55 Возвращает [str(tag) for tag in actor.tags]
```

<a id="sym-2110477"></a>

## has_tag

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 59 · function

```
bool has_tag(actor: unreal.Actor, tag: str)
```

AST · строки 59–69

```
60 Операция — """Returns whether an actor has a specific tag.

    Args:
        actor: The actor to query.
        tag: The tag to check for.

    Returns:
        True if the actor has the tag, False otherwise.
    """
69 Возвращает actor.actor_has_tag(unreal.Name(tag))
```

<a id="sym-2110478"></a>

## add_tag

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 73 · function

```
None add_tag(actor: unreal.Actor, tag: str)
```

AST · строки 73–86

```
74 Операция — """Adds a tag to an actor.

    Args:
        actor: The actor to modify.
        tag: The tag to add.
    """
80 Вызывает require_editable(actor)
81 Если actor.actor_has_tag(unreal.Name(tag))
82   Выбрасывает исключение — raise ValueError(f'Actor "{actor.get_actor_label()}" already has tag "{tag}".')
83 Вызывает actor.modify()
84 Записывает в tags значение list(actor.tags)
85 Вызывает tags.append(unreal.Name(tag))
86 Записывает в actor.tags значение tags
```

<a id="sym-2110479"></a>

## remove_tag

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 90 · function

```
None remove_tag(actor: unreal.Actor, tag: str)
```

AST · строки 90–102

```
91 Операция — """Removes a tag from an actor.

    Args:
        actor: The actor to modify.
        tag: The tag to remove.
    """
97 Вызывает require_editable(actor)
98 Если not actor.actor_has_tag(unreal.Name(tag))
99   Выбрасывает исключение — raise ValueError(f'Actor "{actor.get_actor_label()}" does not have tag "{tag}".')
100 Вызывает actor.modify()
101 Записывает в tag_name значение unreal.Name(tag)
102 Записывает в actor.tags значение [t for t in actor.tags if t != tag_name]
```

<a id="sym-2110480"></a>

## get_actor_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 106 · function

```
unreal.Transform get_actor_transform(actor: unreal.Actor)
```

AST · строки 106–118

```
107 Операция — """Returns the position, rotation, and scale of an actor.

    Args:
        actor: The actor to query.

    Returns:
        The world space actor transform.
    """
115 Если unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
116   Записывает в root значение ActorTools.get_root_component(actor)
117   Возвращает root.get_relative_transform() if root else unreal.Transform()
118 Возвращает actor.get_actor_transform()
```

<a id="sym-2110481"></a>

## set_actor_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 122 · function

```
bool set_actor_transform( actor: unreal.Actor, xform: unreal.Transform, worldspace: bool = True)
```

AST · строки 122–152

```
124 Операция — """Updates the position, rotation, and/or scale of an actor.

    Args:
        actor: The actor to modify.
        xform: The new transform to apply to this actor.
        worldspace: True means xform is in worldpace. False means relative to parent.
            Has no effect on actors in blueprints, which only have a default
            relative transform.

    Returns:
        True if an id matching the actor was found and it's position was set.
    """
136 Вызывает require_editable(actor)
137 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
138 Если blueprint
139   Записывает в root значение ActorTools.get_root_component(actor)
140   Если root
141     Вызывает root.modify()
142     Вызывает root.set_relative_transform(xform, False, True)
143     Вызывает BlueprintTools.compile_blueprint(blueprint)
144   Возвращает True
145 Записывает в root значение actor.root_component
146 Если root
147   Вызывает root.modify()
148 Если worldspace
149   Вызывает actor.set_actor_transform(xform, False, True)
150 Иначе
151   Вызывает actor.set_actor_relative_transform(xform, False, True)
152 Возвращает True
```

<a id="sym-2110482"></a>

## look_at

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 156 · function

```
None look_at(actor: unreal.Actor, target: unreal.Vector)
```

AST · строки 156–180

```
157 Операция — """Rotates an actor so its forward vector points at a world-space position.

    Args:
        actor: The actor to rotate.
        target: The world-space position to face.
    """
163 Вызывает require_editable(actor)
164 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
165 Если blueprint
166   Записывает в root значение ActorTools.get_root_component(actor)
167   Если not root
168     Завершает вызов без значения
169   Записывает в rotation значение unreal.MathLibrary.find_look_at_rotation( root.relative_location, target)
171   Вызывает root.modify()
172   Вызывает root.set_relative_rotation(rotation, False, True)
173   Вызывает BlueprintTools.compile_blueprint(blueprint)
174   Завершает вызов без значения
175 Записывает в rotation значение unreal.MathLibrary.find_look_at_rotation( actor.get_actor_location(), target)
177 Записывает в root значение actor.root_component
178 Если root
179   Вызывает root.modify()
180 Вызывает actor.set_actor_rotation(rotation, True)
```

<a id="sym-2110483"></a>

## get_root_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 184 · function

```
unreal.SceneComponent|None get_root_component(actor: unreal.Actor)
```

AST · строки 184–206

```
185 Операция — """Returns the root component of an actor, if any.

    Args:
        actor: The actor to query.

    Returns:
        The actor's root SceneComponent, or None if it has no root component.
    """
193 Записывает в root значение actor.root_component
194 Если root
195   Возвращает root
197 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
198 Если not blueprint
199   Возвращает None
200 Записывает в sds значение ActorTools._sds()
201 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
202   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
203   Если unreal.SubobjectDataBlueprintFunctionLibrary.is_root_component(so_data)
204     Записывает в obj значение unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data)
205     Возвращает obj if isinstance(obj, unreal.SceneComponent) else None
206 Возвращает None
```

<a id="sym-2110484"></a>

## get_component_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 210 · function

```
unreal.Actor get_component_actor(component: unreal.ActorComponent)
```

AST · строки 210–222

```
211 Операция — """Returns the actor that owns the specified component.

    Args:
        component: The component to query.

    Returns:
        The actor that owns this component.
    """
219 Записывает в _, actor значение ActorTools._blueprint_and_actor_for_component(component)
220 Если not actor
221   Выбрасывает исключение — raise RuntimeError(f'Could not determine owning actor for {component}.')
222 Возвращает actor
```

<a id="sym-2110485"></a>

## get_parent_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 226 · function

```
unreal.SceneComponent|None get_parent_component(component: unreal.SceneComponent)
```

AST · строки 226–253

```
227 Операция — """Returns the parent component that this component is attached to, if any.

    Args:
        component: The scene component to query.

    Returns:
        The parent SceneComponent if attached to one, otherwise None.
    """
235 Записывает в blueprint, actor значение ActorTools._blueprint_and_actor_for_component(component)
236 Если not blueprint
237   Возвращает component.get_attach_parent()
238 Записывает в sds значение ActorTools._sds()
239 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
240   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
241   Записывает в obj значение unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data)
242   Если obj != component
243     Переходит к следующей итерации — continue
244   Записывает в parent_handle значение unreal.SubobjectDataBlueprintFunctionLibrary.get_parent_handle(so_data)
245   Если not unreal.SubobjectDataBlueprintFunctionLibrary.is_handle_valid(parent_handle)
246     Возвращает None
247   Записывает в parent_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(parent_handle)
248   Если unreal.SubobjectDataBlueprintFunctionLibrary.is_actor(parent_data)
249     Возвращает None
250   Записывает в parent_obj значение unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object( parent_data)
252   Возвращает parent_obj if isinstance(parent_obj, unreal.SceneComponent) else None
253 Возвращает None
```

<a id="sym-2110486"></a>

## set_parent_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 257 · function

```
bool set_parent_component( component: unreal.SceneComponent, parent: unreal.SceneComponent | None = None)
```

AST · строки 257–337

```
259 Операция — """Sets the parent for the specified scene component.

    For blueprint actors, passing a component as the parent of the root promotes it
    to the scene root, making the current root a child of it. If the current root is a
    DefaultSceneRoot, Unreal will automatically remove it.

    Args:
        component: The scene component to modify.
        parent: The new parent component. None will detach the component from its current parent.

    Returns:
        True if the reparent succeeded.
    """
272 Вызывает require_editable(component)
273 Записывает в blueprint, actor значение ActorTools._blueprint_and_actor_for_component(component)
274 Если not blueprint
277   Если (parent and actor and actor.root_component == component and parent.get_outer() == actor)
279     Выбрасывает исключение — raise RuntimeError( 'Cannot reparent the root component of a scene instance actor. ' 'To change the root component, use a blueprint actor.')
282   Вызывает component.modify()
283   Если not parent
284     Вызывает component.detach_from_component( unreal.DetachmentRule.KEEP_WORLD, unreal.DetachmentRule.KEEP_WORLD, unreal.DetachmentRule.KEEP_WORLD)
287     Возвращает True
288   Возвращает component.attach_to_component( parent, unreal.Name(), unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD)
292 Если not parent
293   Выбрасывает исключение — raise ValueError(f'{component} is in a blueprint and cannot be parented to the world.')
294 Если component == parent
295   Выбрасывает исключение — raise ValueError(f'Cannot parent {component} to itself.')
296 Записывает в sds значение ActorTools._sds()
297 Записывает в actor_handle значение None
298 Записывает в component_handle значение None
299 Записывает в component_is_root значение False
300 Записывает в parent_handle значение None
301 Записывает в parent_data значение None
302 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
303   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
304   Если unreal.SubobjectDataBlueprintFunctionLibrary.is_actor(so_data)
305     Записывает в actor_handle значение so_handle
306     Переходит к следующей итерации — continue
307   Записывает в obj значение unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data)
308   Если obj == component
309     Записывает в component_handle значение so_handle
310     Записывает в component_is_root значение ( unreal.SubobjectDataBlueprintFunctionLibrary.is_root_component(so_data))
312   Иначе, если obj == parent
313     Записывает в parent_handle значение so_handle
314     Записывает в parent_data значение so_data
315 Если not actor_handle
316   Выбрасывает исключение — raise RuntimeError(f'Could not find actor handle for {actor}.')
317 Если not component_handle
318   Выбрасывает исключение — raise RuntimeError(f'Could not find subobject handle for {component}.')
319 Если not parent_handle
320   Выбрасывает исключение — raise RuntimeError( f'{parent} is not a component of the same blueprint. ' f'Blueprint components can only be parented within the same blueprint.')
325 Если component_is_root
328   Если not unreal.SubobjectDataBlueprintFunctionLibrary.can_reparent(parent_data)
329     Выбрасывает исключение — raise RuntimeError( f'{parent} cannot be promoted to the scene root because it is an ' f'inherited or otherwise non-reparentable component.')
332   Возвращает sds.make_new_scene_root(actor_handle, parent_handle, blueprint)
333 Записывает в params значение unreal.ReparentSubobjectParams()
334 Записывает в params.new_parent_handle значение parent_handle
335 Записывает в params.blueprint_context значение blueprint
336 Записывает в params.actor_preview_context значение actor
337 Возвращает sds.reparent_subobject(params, component_handle)
```

<a id="sym-2110487"></a>

## get_actor_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 341 · function

```
unreal.Box get_actor_bounds(actor: unreal.Actor)
```

AST · строки 341–352

```
342 Операция — """Returns the bounding box of an actor.

    Args:
        actor: The actor to query.

    Returns:
        The world space bounding box for the actor.
    """
350 Записывает в origin, extent значение actor.get_actor_bounds(False)
351 Операция — assert isinstance(origin, unreal.Vector) and isinstance(extent, unreal.Vector)
352 Возвращает unreal.Box(origin.subtract(extent), origin.add(extent))
```

<a id="sym-2110488"></a>

## get_components

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 356 · function

```
(list[unreal.ActorComponent]) get_components(actor: unreal.Actor, component_type: unreal.Class | None = None)
```

AST · строки 356–388

```
358 Операция — """Returns the components that an actor contains.

    Args:
        actor: The actor to query.
        component_type: If set, will only return components of this type.

    Returns:
        The components in the actor.
    """
367 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
368 Если not blueprint
369   Записывает в component_class значение component_type if component_type else unreal.ActorComponent
370   Возвращает actor.get_components_by_class(component_class)
374 Записывает в filter_class значение component_type if component_type else unreal.ActorComponent.static_class()
375 Записывает в sds значение ActorTools._sds()
376 Записывает в seen значение set()
377 Записывает в components значение []
378 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
379   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
380   Если unreal.SubobjectDataBlueprintFunctionLibrary.is_actor(so_data)
381     Переходит к следующей итерации — continue
382   Записывает в obj значение unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data)
383   Если (isinstance(obj, unreal.ActorComponent) and unreal.MathLibrary.class_is_child_of(obj.get_class(), filter_class) and id(obj) not in seen)
386     Вызывает seen.add(id(obj))
387     Вызывает components.append(obj)
388 Возвращает components
```

<a id="sym-2110489"></a>

## add_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 392 · function

```
unreal.ActorComponent add_component( owner: unreal.Object, component_type: unreal.Class, name: str)
```

AST · строки 392–484

```
394 Операция — """Adds a component to an actor instance or blueprint.

    Args:
        owner: The actor blueprint, instance, or SceneComponent to add to.
        component_type: The type of component to add.
        name: The name of the new component.

    Returns:
        The newly added actor component.
    """
404 Вызывает require_editable(owner)
405 Операция — assert unreal.MathLibrary.class_is_child_of( component_type, unreal.ActorComponent.static_class()), ( f'{component_type} is not an ActorComponent.')
412 Присваивание — actor: unreal.Actor
413 Обновляет blueprint операцией : unreal.Blueprint | None = с None
414 Обновляет parent_component операцией : unreal.SceneComponent | None = с None
415 Если isinstance(owner, unreal.SceneComponent)
416   Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(owner.get_outer())
417   Записывает в actor значение owner.get_outer()
418   Если not blueprint
419     Операция — assert isinstance(actor, unreal.Actor), f'{owner} is not an Actor instance.'
420   Записывает в parent_component значение owner
421 Иначе, если isinstance(owner, unreal.Actor)
422   Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(owner.get_outer())
423   Записывает в actor значение owner
424 Иначе, если isinstance(owner, unreal.Blueprint)
425   Записывает в blueprint значение owner
426   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
427   Если not isinstance(actor, unreal.Actor)
428     Выбрасывает исключение — raise RuntimeError(f'{owner} is not an Actor Blueprint.')
429 Иначе
430   Выбрасывает исключение — raise RuntimeError(f'{owner} is not an Actor, Blueprint, or SceneComponent.')
433 Обновляет actor_handle операцией : unreal.SubobjectDataHandle | None = с None
434 Обновляет parent_handle операцией : unreal.SubobjectDataHandle | None = с None
435 Записывает в sds значение ActorTools._sds()
436 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
437   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
438   Если (parent_component and unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data) == parent_component)
440     Записывает в parent_handle значение so_handle
441   Иначе, если (not parent_component and unreal.SubobjectDataBlueprintFunctionLibrary.is_root_component(so_data))
443     Записывает в parent_handle значение so_handle
444   Иначе, если unreal.SubobjectDataBlueprintFunctionLibrary.is_actor(so_data)
445     Записывает в actor_handle значение so_handle
446   Если parent_handle and actor_handle
447     Выходит из ближайшего цикла или switch — break
450 Обновляет base_handle операцией : unreal.SubobjectDataHandle | None = с None
451 Если unreal.MathLibrary.class_is_child_of( component_type, unreal.SceneComponent.static_class())
455   Если not parent_handle
456     Записывает в parent_handle, error_text значение sds.add_new_subobject(unreal.AddNewSubobjectParams( parent_handle=actor_handle, new_class=unreal.SceneComponent.static_class(), blueprint_context=blueprint ))
461     Если not error_text.is_empty()
462       Выбрасывает исключение — raise RuntimeError(str(error_text))
463     Вызывает sds.rename_subobject(handle=parent_handle, new_name=unreal.Text('DefaultSceneRoot'))
464   Записывает в base_handle значение parent_handle
465 Иначе
466   Записывает в base_handle значение actor_handle
467 Операция — assert base_handle
472 Записывает в new_component_handle, failure_reason значение sds.add_new_subobject( unreal.AddNewSubobjectParams(base_handle, component_type, blueprint))
474 Если not failure_reason.is_empty()
475   Выбрасывает исключение — raise RuntimeError(str(failure_reason))
476 Вызывает sds.rename_subobject(handle=new_component_handle, new_name=unreal.Text(name))
478 Если blueprint
479   Вызывает BlueprintTools.compile_blueprint(blueprint)
481 Записывает в new_component_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data( new_component_handle)
483 Возвращает unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object( new_component_data)
```

<a id="sym-2110490"></a>

## remove_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 488 · function

```
bool remove_component(component: unreal.ActorComponent)
```

AST · строки 488–538

```
489 Операция — """Removes a component from an actor instance or blueprint.

    Args:
        component: The component to remove.

    Returns:
        True if the component was successfully removed.
    """
497 Вызывает require_editable(component)
498 Записывает в outer значение component.get_outer()
499 Обновляет blueprint операцией : unreal.Blueprint | None = с None
500 Присваивание — actor: unreal.Actor
501 Если isinstance(outer, unreal.Actor)
502   Записывает в actor значение outer
503   Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(actor.get_outer())
504 Иначе
505   Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(outer)
506   Операция — assert blueprint, f'{component} is not owned by an Actor or Blueprint.'
507   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
508   Если not isinstance(actor, unreal.Actor)
509     Выбрасывает исключение — raise RuntimeError(f'{component} is not owned by an Actor Blueprint.')
511 Обновляет actor_handle операцией : unreal.SubobjectDataHandle | None = с None
512 Обновляет component_handle операцией : unreal.SubobjectDataHandle | None = с None
513 Записывает в sds значение ActorTools._sds()
514 Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
515   Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
516   Если unreal.SubobjectDataBlueprintFunctionLibrary.is_actor(so_data)
517     Записывает в actor_handle значение so_handle
518   Иначе, если unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object( so_data) == component
520     Записывает в component_handle значение so_handle
521   Если actor_handle and component_handle
522     Выходит из ближайшего цикла или switch — break
524 Если not actor_handle
525   Выбрасывает исключение — raise RuntimeError(f'Could not find actor handle for {actor}')
526 Если not component_handle
527   Выбрасывает исключение — raise RuntimeError(f'Could not find subobject handle for {component}')
529 Если blueprint
530   Записывает в deleted значение sds.delete_subobject(actor_handle, component_handle, blueprint)
531 Иначе
532   Записывает в deleted значение sds.k2_delete_subobject_from_instance(actor_handle, component_handle)
533 Операция — assert deleted > 0, f'Failed to remove component {component}'
535 Если blueprint
536   Вызывает BlueprintTools.compile_blueprint(blueprint)
538 Возвращает True
```

<a id="sym-2110491"></a>

## _blueprint_and_actor_for_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 541 · function

```
tuple[unreal.Blueprint|None,unreal.Actor|None] _blueprint_and_actor_for_component( component: unreal.ActorComponent, )
```

AST · строки 541–565

```
544 Операция — """Returns the blueprint and actor for a component, handling both scene instances and blueprints.

    For scene instance components, the blueprint is None and the actor is the owning actor.
    For blueprint components, both the blueprint and a CDO actor are returned.
    """
549 Записывает в outer значение component.get_outer()
550 Если isinstance(outer, unreal.Actor)
551   Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(outer.get_outer())
552   Возвращает blueprint, outer
553 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(outer)
554 Если blueprint
555   Записывает в actor значение BlueprintTools.get_default_object(blueprint)
556   Если isinstance(actor, unreal.Actor)
559     Записывает в sds значение ActorTools._sds()
560     Цикл — for so_handle in ActorTools._get_subobject_handles(sds, actor, blueprint)
561       Записывает в so_data значение unreal.SubobjectDataBlueprintFunctionLibrary.get_data(so_handle)
562       Если (unreal.SubobjectDataBlueprintFunctionLibrary.get_associated_object(so_data) == component)
564         Возвращает blueprint, actor
565 Возвращает None, None
```

<a id="sym-2110492"></a>

## _sds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 568 · function

```
unreal.SubobjectDataSubsystem _sds()
```

AST · строки 568–571

```
569 Записывает в sds значение unreal.get_engine_subsystem(unreal.SubobjectDataSubsystem)
570 Операция — assert sds
571 Возвращает sds
```

<a id="sym-2110493"></a>

## _get_subobject_handles

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/actor.py, строка 574 · function

```
list[unreal.SubobjectDataHandle] _get_subobject_handles( sds: unreal.SubobjectDataSubsystem, actor: unreal.Actor, blueprint: unreal.Blueprint | None, )
```

AST · строки 574–591

```
579 Операция — """Returns subobject handles for an actor instance or blueprint.

    Args:
        sds: The SubobjectDataSubsystem to query.
        actor: The actor instance to gather handles from when blueprint is None.
        blueprint: The blueprint to gather handles from, or None for a scene instance.

    Returns:
        The list of SubobjectDataHandles.
    """
589 Возвращает ( sds.k2_gather_subobject_data_for_blueprint(blueprint) if blueprint else sds.k2_gather_subobject_data_for_instance(actor))
```

<a id="sym-2110494"></a>

## require_factory_supports

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 12 · function

```
None require_factory_supports(source_file: str, factory: unreal.Factory)
```

AST · строки 12–19

```
13 Операция — """Asserts source_file's extension is one factory declares in its Formats list."""
14 Записывает в ext значение os.path.splitext(source_file)[1].lower().lstrip('.')
15 Записывает в allowed значение {entry.split(';', 1)[0].lower() for entry in factory.formats}
16 Если ext not in allowed
17   Выбрасывает исключение — raise ValueError( f'{type(factory).__name__} does not support ".{ext}" files. ' f'Allowed: {sorted(allowed)}.')
```

<a id="sym-2110495"></a>

## import_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 22 · function

```
list[unreal.Object] import_asset( folder_path: str, asset_name: str, source_file: str, factory: unreal.Factory | None = None, options: unreal.Object | None = None)
```

AST · строки 22–65

```
26 Операция — """Imports a file from disk as one or more Unreal assets.

    Args:
        folder_path: The content-browser folder to import into (e.g. '/Game/Foo').
        asset_name: The name to give the imported asset. When the import produces
            multiple assets, additional names are derived from this base name.
        source_file: The absolute path to the file on disk to import.
        factory: Optional factory to drive the import. Pin this when the
            extension is ambiguous (e.g. .csv -> DataTable vs CurveTable) or
            when factory-specific options must be honored. Leave None to let
            the engine pick (which preserves the Interchange path).
        options: Optional factory-specific options object (e.g. unreal.FbxImportUI).

    Returns:
        Every asset produced by the import, in import order.
    """
42 Если not os.path.isfile(source_file)
43   Выбрасывает исключение — raise FileNotFoundError(f'Source file not found: {source_file}')
44 Если factory is not None
45   Вызывает require_factory_supports(source_file, factory)
46 Если asset_exists(f'{folder_path}/{asset_name}')
47   Выбрасывает исключение — raise RuntimeError(f'import_asset: {asset_name} at {folder_path} already exists')
48 Записывает в task значение unreal.AssetImportTask()
49 Записывает в task.filename значение source_file
50 Записывает в task.destination_path значение folder_path
51 Записывает в task.destination_name значение asset_name
52 Записывает в task.replace_existing значение False
53 Записывает в task.automated значение True
54 Записывает в task.save значение False
55 Если factory is not None
56   Записывает в task.factory значение factory
57 Если options is not None
58   Записывает в task.options значение options
59 Вызывает unreal.AssetToolsHelpers.get_asset_tools().import_asset_tasks([task])
60 Записывает в paths значение list(task.get_editor_property('imported_object_paths'))
61 Если not paths
62   Выбрасывает исключение — raise RuntimeError( f'Import of "{source_file}" produced no assets. The file format may ' f'not be supported or the file may be invalid.')
65 Возвращает [unreal.load_asset(p) for p in paths]
```

<a id="sym-2110496"></a>

## create_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 73 · function

```
bool create_folder(path: str)
```

AST · строки 73–83

```
74 Операция — """Creates a folder at the specified path.

    Args:
        path: The project relative path at which to create the folder.

    Returns:
        True if the folder could be created or already exists.
    """
82 Записывает в eas значение AssetTools._eas()
83 Возвращает eas.does_directory_exist(path) or eas.make_directory(path)
```

<a id="sym-2110497"></a>

## list_folders

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 87 · function

```
list[str] list_folders(root_path: str, recursive: bool = True)
```

AST · строки 87–104

```
88 Операция — """Lists the folders contained within a folder.

    Args:
        root: The project relative path to the folder to search from.
        recursive: Subfolders will be searched when this is set to true.

    Returns:
        A list of paths to folders
    """
97 Записывает в eas значение AssetTools._eas()
98 Записывает в found_items значение eas.list_assets(root_path, recursive, True)
99 Обновляет folders операцией : list[str] = с []
100 Цикл — for item in found_items
101   Операция — assert isinstance(item, str)
102   Если eas.does_directory_exist(item)
103     Вызывает folders.append(item)
104 Возвращает folders
```

<a id="sym-2110498"></a>

## exists

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 108 · function

```
bool exists(path: str)
```

AST · строки 108–117

```
109 Операция — """Determines if a folder or asset exists.

    Args:
        path: The path at which an asset or folder might exist.

    Returns:
        True if an asset or folder exists at the path. False otherwise.
    """
117 Возвращает asset_exists(path)
```

<a id="sym-2110499"></a>

## duplicate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 121 · function

```
bool duplicate(path: str, new_path: str)
```

AST · строки 121–136

```
122 Операция — """Makes a copy of a folder or asset.

    Args:
        path: The current location of folder or asset.
        new_path: The location of the copy.

    Returns:
        True if the copy happened successfully. False otherwise.
    """
131 Записывает в eas значение AssetTools._eas()
132 Если eas.does_directory_exist(path)
133   Возвращает eas.duplicate_directory(path, new_path)
134 Иначе, если eas.does_asset_exist(path)
135   Возвращает eas.duplicate_asset(path, new_path) is not None
136 Возвращает False
```

<a id="sym-2110500"></a>

## move

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 140 · function

```
bool move(path: str, new_path: str)
```

AST · строки 140–155

```
141 Операция — """Moves or renames an asset or folder.

    Args:
        path: The current location of the folder or asset.
        new_path: The new location and/or name.

    Returns:
        True if the rename happened successfully. False otherwise.
    """
150 Записывает в eas значение AssetTools._eas()
151 Если eas.does_directory_exist(path)
152   Возвращает eas.rename_directory(path, new_path)
153 Иначе, если eas.does_asset_exist(path)
154   Возвращает eas.rename_asset(path, new_path)
155 Возвращает False
```

<a id="sym-2110501"></a>

## delete

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 159 · function

```
bool delete(path: str)
```

AST · строки 159–173

```
160 Операция — """Deletes an asset or folder.

    Args:
        path: The current location of the folder or asset.

    Returns:
        True if the delete happened successfully. False otherwise.
    """
168 Записывает в eas значение AssetTools._eas()
169 Если eas.does_directory_exist(path)
170   Возвращает eas.delete_directory(path)
171 Иначе, если eas.does_asset_exist(path)
172   Возвращает eas.delete_asset(path)
173 Возвращает False
```

<a id="sym-2110502"></a>

## find_assets

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 177 · function

```
list[str] find_assets( folder_path: str, name: str = '', asset_type: unreal.Class | None = None, recursive: bool = True, tags: dict[str, str] | None = None)
```

AST · строки 177–234

```
180 Операция — """Searches the project for assets that match specific criteria.

    Args:
        folder_path: The folder to search within. Pass an empty string to search
                     the entire project (/Game/ and all plugin content folders including
                     project plugins and engine plugins).
        name: If set, will only return assets whose name contains this string
              (case-insensitive).
        asset_type: If set, will only return assets that are of this type.
        recursive: Whether to search subfolders or not.
        tags: If set, will only return assets whose asset registry tags contain
              all specified key-value pairs with exact value matches.

    Returns:
        A list of asset paths that match the criteria.
    """
196 Записывает в search_roots значение ( [folder_path] if folder_path else ['/Game/'] + list(AssetTools.get_plugin_content_paths(include_engine=True)))
199 Записывает в ar значение unreal.AssetRegistryHelpers.get_asset_registry()
200 Записывает в ar_filter значение unreal.ARFilter( package_paths=search_roots, recursive_paths=recursive, class_paths=[asset_type.get_class_path_name()] if asset_type else [], recursive_classes=bool(asset_type), )
209 Записывает в asset_data_list значение ( list(ar.get_assets(ar_filter) or []) + list(ar.get_in_memory_assets(ar_filter) or []) + (list(unreal.AssetRegistryHelpers.get_blueprint_assets(ar_filter) or []) if asset_type else []) )
216 Обновляет seen операцией : set[str] = с set()
217 Записывает в name_lower значение name.lower()
218 Обновляет found_assets операцией : list[str] = с []
219 Цикл — for ad in asset_data_list
220   Записывает в package_name значение str(ad.package_name)
221   Записывает в parts значение package_name.split('/')
222   Если (package_name in seen or (name and name_lower not in str(ad.asset_name).lower()) or # Skip per-actor level assets (legacy Actors/ and WP __ExternalActors__); # these are scene actors and should be used via the actor interface. 'Actors' in parts or '__ExternalActors__' in parts)
227     Переходит к следующей итерации — continue
228   Если tags and any( ad.get_tag_value(k) is None or str(ad.get_tag_value(k)) != v for k, v in tags.items())
231     Переходит к следующей итерации — continue
232   Вызывает seen.add(package_name)
233   Вызывает found_assets.append(package_name)
234 Возвращает found_assets
```

<a id="sym-2110503"></a>

## get_asset_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 238 · function

```
dict[str,str] get_asset_tags(asset_path: str)
```

AST · строки 238–251

```
239 Операция — """Gets the asset registry tags for an asset.

    Args:
        asset_path: Content path to the asset.

    Returns:
        A dict mapping tag names to their string values.
    """
247 Записывает в package_path значение AssetTools._to_package_path(asset_path)
248 Если not AssetTools._eas().does_asset_exist(package_path)
249   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
250 Записывает в raw значение AssetTools._eas().get_tag_values(package_path)
251 Возвращает {str(k): str(raw[k]) for k in raw}
```

<a id="sym-2110504"></a>

## get_asset_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 255 · function

```
str get_asset_class(asset_path: str)
```

AST · строки 255–276

```
256 Операция — """Gets the class of an asset.

    Args:
        asset_path: Content path to the asset.

    Returns:
        The class name of the asset (e.g. 'StaticMesh', 'Material', 'HeroCharacter_C').
    """
264 Записывает в package_path значение AssetTools._to_package_path(asset_path)
265 Если not AssetTools._eas().does_asset_exist(package_path)
266   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
267 Записывает в ar значение unreal.AssetRegistryHelpers.get_asset_registry()
268 Записывает в asset_data_list значение ar.get_assets_by_package_name(package_path)
269 Операция — assert asset_data_list, f'Unexpected: asset exists but not in registry: {package_path}'
270 Записывает в ad значение asset_data_list[0]
271 Записывает в blueprint_class_path значение unreal.Blueprint.static_class().get_class_path_name()
272 Записывает в derived_blueprint_classes значение ar.get_derived_class_names([blueprint_class_path], set())
273 Если (ad.asset_class_path == blueprint_class_path or ad.asset_class_path in derived_blueprint_classes)
275   Возвращает f'{str(ad.asset_name)}_C'
276 Возвращает str(ad.asset_class_path.asset_name)
```

<a id="sym-2110505"></a>

## get_metadata_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 280 · function

```
dict[str,str] get_metadata_tags(asset_path: str)
```

AST · строки 280–290

```
281 Операция — """Gets the metadata tags for an asset.

    Args:
        asset_path: Content path to the asset.

    Returns:
        A dict mapping tag names to their string values.
    """
289 Записывает в asset значение AssetTools.load_asset(asset_path)
290 Возвращает dict(AssetTools._eas().get_metadata_tag_values(asset))
```

<a id="sym-2110506"></a>

## update_metadata_tags

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 294 · function

```
None update_metadata_tags( asset_path: str, set_tags: dict[str, str] | None = None, remove_tags: list[str] | None = None)
```

AST · строки 294–311

```
298 Операция — """Sets or removes metadata tags on an asset.

    Args:
        asset_path: Content path to the asset.
        set_tags: Tag names mapped to the values to set.
        remove_tags: Tag names to remove. Removing a tag that does not
                     exist is a no-op.
    """
306 Записывает в asset значение AssetTools.load_asset(asset_path)
307 Записывает в eas значение AssetTools._eas()
308 Цикл — for tag, value in (set_tags or {}).items()
309   Вызывает eas.set_metadata_tag(asset, tag, value)
310 Цикл — for tag in (remove_tags or [])
311   Вызывает eas.remove_metadata_tag(asset, tag)
```

<a id="sym-2110507"></a>

## load_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 315 · function

```
unreal.Object load_asset(asset_path: str)
```

AST · строки 315–326

```
316 Операция — """Loads an asset from the project.

    Args:
        asset_path: The path to the asset to load.

    Returns:
        The loaded asset.
    """
324 Записывает в asset значение unreal.load_asset(asset_path)
325 Операция — assert isinstance(asset, unreal.Object), f'Unable to load {asset_path}'
326 Возвращает asset
```

<a id="sym-2110508"></a>

## save_assets

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 330 · function

```
bool save_assets(asset_paths: list[str])
```

AST · строки 330–349

```
331 Операция — """Saves assets to disk.

    Args:
        asset_paths: The paths to the assets to save. Pass an empty list to save
                     all dirty assets.

    Returns:
        True if all assets were saved successfully.
    """
340 Если not asset_paths
341   Вызывает unreal.EditorLoadingAndSavingUtils.save_dirty_packages(True, True)
342   Возвращает True
343 Записывает в eas значение AssetTools._eas()
344 Записывает в results значение []
345 Цикл — for path in asset_paths
346   Если not AssetTools.exists(path)
347     Выбрасывает исключение — raise ValueError(f'Asset does not exist: {path}')
348   Вызывает results.append(eas.save_asset(path))
349 Возвращает all(results)
```

<a id="sym-2110509"></a>

## is_dirty

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 353 · function

```
bool is_dirty(asset_path: str)
```

AST · строки 353–368

```
354 Операция — """Checks whether an asset has unsaved changes.

    Args:
        asset_path: The path to the asset to check.

    Returns:
        True if the asset has unsaved changes, False if it is saved.
    """
362 Если not AssetTools.exists(asset_path)
363   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {asset_path}')
364 Записывает в dirty_packages значение ( list(unreal.EditorLoadingAndSavingUtils.get_dirty_content_packages()) + list(unreal.EditorLoadingAndSavingUtils.get_dirty_map_packages()))
367 Возвращает (any(pkg.get_path_name() == asset_path for pkg in dirty_packages) or not AssetTools._is_on_disk(asset_path))
```

<a id="sym-2110510"></a>

## can_edit_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 372 · function

```
bool can_edit_asset(asset_path: str)
```

AST · строки 372–387

```
373 Операция — """Checks whether an asset can be edited.

    Args:
        asset_path: Content path to the asset.

    Returns:
        True if the asset can be edited, False if it is checked out
        or locked by another user in source control. Always True
        when source control is not enabled.
    """
383 Записывает в package_path значение AssetTools._to_package_path(asset_path)
384 Если not AssetTools._eas().does_asset_exist(package_path)
385   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
386 Записывает в state значение AssetTools._sc_state(package_path)
387 Возвращает True if state is None else not state.is_checked_out_other
```

<a id="sym-2110511"></a>

## is_checked_out

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 391 · function

```
bool is_checked_out(asset_path: str)
```

AST · строки 391–404

```
392 Операция — """Checks whether an asset is checked out by the current user.

    Args:
        asset_path: Content path to the asset.

    Returns:
        True if the asset is currently checked out by the current user.
    """
400 Записывает в package_path значение AssetTools._to_package_path(asset_path)
401 Если not AssetTools._eas().does_asset_exist(package_path)
402   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
403 Записывает в state значение AssetTools._sc_state(package_path)
404 Возвращает False if state is None else state.is_checked_out
```

<a id="sym-2110512"></a>

## get_referencers

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 408 · function

```
list[str] get_referencers(asset_path: str)
```

AST · строки 408–423

```
409 Операция — """Lists assets that reference the specified asset.

    Args:
        asset_path: Content path to the asset.

    Returns:
        A list of content paths for assets that reference the given asset.
    """
417 Записывает в package_path значение AssetTools._to_package_path(asset_path)
418 Если not AssetTools._eas().does_asset_exist(package_path)
419   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
420 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
421 Записывает в options значение unreal.AssetRegistryDependencyOptions()
422 Записывает в referencers значение registry.get_referencers(package_path, options)
423 Возвращает [str(r) for r in referencers]
```

<a id="sym-2110513"></a>

## get_dependencies

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 427 · function

```
list[str] get_dependencies(asset_path: str)
```

AST · строки 427–442

```
428 Операция — """Lists assets that the specified asset depends on.

    Args:
        asset_path: Content path to the asset.

    Returns:
        A list of content paths for assets that the given asset depends on.
    """
436 Записывает в package_path значение AssetTools._to_package_path(asset_path)
437 Если not AssetTools._eas().does_asset_exist(package_path)
438   Выбрасывает исключение — raise ValueError(f'Asset does not exist: {package_path}')
439 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
440 Записывает в options значение unreal.AssetRegistryDependencyOptions()
441 Записывает в dependencies значение registry.get_dependencies(package_path, options)
442 Возвращает [str(dep) for dep in dependencies]
```

<a id="sym-2110514"></a>

## get_plugin_content_paths

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 446 · function

```
list[str] get_plugin_content_paths(include_engine: bool = False)
```

AST · строки 446–461

```
447 Операция — """Returns the root content paths for plugins that have content.

    Args:
        include_engine: When True, also includes content plugins under the Engine directory.

    Returns:
        A list of virtual content root paths (e.g. ['/PluginName/']) for each
        in-scope plugin that has a content directory.
    """
456 Обновляет paths операцией : list[str] = с []
457 Цикл — for _, name in AssetTools._iter_content_plugin_base_dirs(include_engine)
458   Записывает в path значение unreal.PluginBlueprintLibrary.get_plugin_mounted_asset_path(name)
459   Если path
460     Вызывает paths.append(path)
461 Возвращает paths
```

<a id="sym-2110515"></a>

## _iter_content_plugin_base_dirs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 464 · function

```
_iter_content_plugin_base_dirs(include_engine: bool)
```

AST · строки 464–485

```
465 Операция — """Yields (full_base_dir, name) for each enabled plugin whose descriptor
    declares CanContainContent and that lives under <project>/Plugins/ (and,
    if include_engine, <engine>/Plugins/).
    """
470 Вложенное определение — def _full(p: str) -> str:
473 Записывает в allowed_dirs значение [_full(unreal.Paths.project_plugins_dir())]
474 Если include_engine
475   Вызывает allowed_dirs.append(_full(unreal.Paths.engine_plugins_dir()))
476 Цикл — for name in unreal.PluginBlueprintLibrary.get_enabled_plugin_names()
477   Записывает в base_dir значение unreal.PluginBlueprintLibrary.get_plugin_base_dir(name)
478   Если not base_dir
479     Переходит к следующей итерации — continue
480   Записывает в full_base значение unreal.Paths.convert_relative_path_to_full(base_dir)
481   Если not any(full_base.startswith(d) for d in allowed_dirs)
482     Переходит к следующей итерации — continue
483   Если not AssetTools._plugin_can_contain_content(name)
484     Переходит к следующей итерации — continue
485   Передаёт управление итератору — yield full_base, name
```

<a id="sym-2110516"></a>

## _iter_content_plugin_base_dirs::_full

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 470 · function

```
str _iter_content_plugin_base_dirs::_full(p: str)
```

AST · строки 470–472

```
471 Возвращает unreal.Paths.normalize_directory_name( unreal.Paths.convert_relative_path_to_full(p)) + '/'
```

<a id="sym-2110517"></a>

## read_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 491 · function

```
str read_file(file_path: str)
```

AST · строки 491–520

```
492 Операция — """Reads a text file from disk and returns its contents.

    Only files under /Game/, an enabled plugin's Content/ directory, or
    the project Saved/ directory may be read. Only plain text formats are
    supported.

    Args:
        file_path: The path to the file to read.

    Returns:
        The text content of the file.
    """
504 Записывает в full_path значение AssetTools._require_allowed_path(file_path)
505 Записывает в _, ext значение os.path.splitext(full_path)
506 Если ext.lower() not in AssetTools._WRITABLE_EXTENSIONS
507   Выбрасывает исключение — raise ValueError( f'Unsupported file extension "{ext}". ' f'Allowed: {sorted(AssetTools._WRITABLE_EXTENSIONS)}')
510 Если not os.path.isfile(full_path)
511   Выбрасывает исключение — raise FileNotFoundError(f'File not found: {full_path}')
512 Записывает в size значение os.path.getsize(full_path)
513 Если size > AssetTools._MAX_READ_FILE_BYTES
514   Выбрасывает исключение — raise ValueError( f'File is too large to read ({size:,} bytes). ' f'Maximum allowed size is {AssetTools._MAX_READ_FILE_BYTES:,} bytes. ' 'Use a Python script tool call to extract only the relevant ' 'data from the file programmatically.')
519 В контексте — with open(full_path, encoding='utf-8') as f
520   Возвращает f.read()
```

<a id="sym-2110518"></a>

## write_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 526 · function

```
None write_file(file_path: str, content: str)
```

AST · строки 526–548

```
527 Операция — """Writes text content to a file on disk.

    Only files under /Game/, an enabled plugin's Content/ directory, or
    the project Saved/ directory may be written. Only plain text formats
    are supported. Overwrites the file if it already exists.

    Args:
        file_path: The path to the file to write.
        content: The text content to write.
    """
537 Записывает в full_path значение AssetTools._require_allowed_path(file_path)
538 Записывает в _, ext значение os.path.splitext(full_path)
539 Если ext.lower() not in AssetTools._WRITABLE_EXTENSIONS
540   Выбрасывает исключение — raise ValueError( f'Unsupported file extension "{ext}". ' f'Allowed: {sorted(AssetTools._WRITABLE_EXTENSIONS)}')
543 Если os.path.exists(full_path) and not os.access(full_path, os.W_OK)
544   Если not AssetTools._check_out_file(full_path)
545     Выбрасывает исключение — raise RuntimeError(f'File is not writable and could not be checked out: {full_path}')
546 Вызывает os.makedirs(os.path.dirname(full_path), exist_ok=True)
547 В контексте — with open(full_path, 'w', encoding='utf-8') as f
548   Вызывает f.write(content)
```

<a id="sym-2110519"></a>

## _require_allowed_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 551 · function

```
str _require_allowed_path(file_path: str)
```

AST · строки 551–562

```
552 Операция — """Resolves file_path and asserts it is under an allowed root."""
553 Вложенное определение — def _under(root: str, path: str) -> bool:
556 Записывает в full_path значение AssetTools._normalize_fs_path(file_path)
557 Записывает в roots значение AssetTools._get_allowed_file_roots()
558 Если not any(_under(r, full_path) for r in roots)
559   Выбрасывает исключение — raise ValueError( f'Path "{full_path}" is not within an allowed root. ' f'Allowed roots: {roots}')
562 Возвращает full_path
```

<a id="sym-2110520"></a>

## _require_allowed_path::_under

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 553 · function

```
bool _require_allowed_path::_under(root: str, path: str)
```

AST · строки 553–554

```
554 Возвращает path == root or path.startswith(root + os.sep)
```

<a id="sym-2110521"></a>

## _get_allowed_file_roots

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 565 · function

```
list[str] _get_allowed_file_roots()
```

AST · строки 565–571

```
566 Операция — """Returns the filesystem roots read_file/write_file may access."""
567 Записывает в roots значение [AssetTools._normalize_fs_path(unreal.Paths.project_content_dir()), AssetTools._normalize_fs_path(unreal.Paths.project_saved_dir())]
569 Цикл — for full_base, _ in AssetTools._iter_content_plugin_base_dirs(include_engine=True)
570   Вызывает roots.append(AssetTools._normalize_fs_path(os.path.join(full_base, 'Content')))
571 Возвращает roots
```

<a id="sym-2110522"></a>

## _normalize_fs_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 574 · function

```
str _normalize_fs_path(p: str)
```

AST · строки 574–577

```
575 Операция — """Resolves a path to an absolute, symlink-resolved, case-normalized form."""
576 Возвращает os.path.normcase(os.path.realpath( unreal.Paths.convert_relative_path_to_full(p)))
```

<a id="sym-2110523"></a>

## _plugin_can_contain_content

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 580 · function

```
bool _plugin_can_contain_content(name: str)
```

AST · строки 580–591

```
581 Операция — """Returns True if the plugin descriptor has CanContainContent set to True."""
582 Записывает в descriptor значение unreal.PluginBlueprintLibrary.get_plugin_descriptor_file_path(name)
583 Если not descriptor
584   Возвращает False
585 Защищённый блок — try
586   Записывает в full_path значение unreal.Paths.convert_relative_path_to_full(descriptor)
587   В контексте — with open(full_path) as f
588     Записывает в data значение json.load(f)
589   Возвращает bool(data.get('CanContainContent', False))
590   Обработчик исключения — except json.JSONDecodeError
591     Возвращает False
```

<a id="sym-2110524"></a>

## _sc_state

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 594 · function

```
unreal.SourceControlState|None _sc_state(package_path: str)
```

AST · строки 594–598

```
595 Операция — """Returns the source control state for a package, or None if SC is not enabled."""
596 Если not unreal.SourceControl.is_enabled()
597   Возвращает None
598 Возвращает unreal.SourceControl.query_file_state(package_path, True)
```

<a id="sym-2110525"></a>

## _to_package_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 601 · function

```
str _to_package_path(path: str)
```

AST · строки 601–609

```
602 Операция — """Normalize full object paths to package paths.

    Tools like find_assets return full object paths
    (e.g. "/Game/Foo/Bar.Bar"), but the AssetRegistry APIs
    expect package paths ("/Game/Foo/Bar").
    """
608 Записывает в dot_index значение path.find('.')
609 Возвращает path[:dot_index] if dot_index >= 0 else path
```

<a id="sym-2110526"></a>

## _is_on_disk

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 612 · function

```
bool _is_on_disk(asset_path: str)
```

AST · строки 612–629

```
613 Операция — """Determines if an asset has a backing file on disk.

    An asset can exist in memory without a corresponding file on disk —
    for example, a newly duplicated asset that has not yet been saved.
    Use this to distinguish between in-memory-only assets and assets that
    are backed by a saved file.

    Args:
        asset_path: The path to the asset to check.

    Returns:
        True if a file exists on disk for this asset. False if the asset
        only exists in memory.
    """
627 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
628 Возвращает bool(registry.get_assets_by_package_name( asset_path, include_only_on_disk_assets=True))
```

<a id="sym-2110527"></a>

## _check_out_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 632 · function

```
bool _check_out_file(full_path: str)
```

AST · строки 632–633

```
633 Возвращает unreal.SourceControl.check_out_file(full_path, silent=True)
```

<a id="sym-2110528"></a>

## _eas

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/asset.py, строка 636 · function

```
unreal.EditorAssetSubsystem _eas()
```

AST · строки 636–639

```
637 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorAssetSubsystem)
638 Операция — assert eas
639 Возвращает eas
```

<a id="sym-2110529"></a>

## _get_node_type_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 18 · function

```
str _get_node_type_id(node: unreal.EdGraphNode)
```

AST · строки 18–23

```
19 Записывает в node_title значение ''.join(node.get_node_title().split())
20 Если isinstance(node, unreal.K2Node_CustomEvent)
21   Возвращает f'{_CUSTOM_EVENT_PREFIX}{node_title}'
22 Записывает в node_category значение ''.join(node.get_node_category().split())
23 Возвращает f'{node_category}|{node_title}'
```

<a id="sym-2110530"></a>

## get_macros

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 50 · function

```
dict[str,str] get_macros(cls, graph: unreal.EdGraph)
```

AST · строки 50–69

```
51 Операция — """Returns a mapping of type_id -> asset path for all engine macro nodes.

    Built once on first use by temporarily spawning and removing each macro
    node. The graph argument is only needed to obtain a BlueprintGraphEditor.
    """
56 Если cls._macros is not None
57   Возвращает cls._macros
58 Записывает в cls._macros значение {}
59 Записывает в bp значение unreal.load_asset(_ENGINE_MACROS_PATH, unreal.Blueprint)
60 Если not isinstance(bp, unreal.Blueprint)
61   Возвращает cls._macros
62 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
63 Цикл — for name in unreal.BlueprintEditorLibrary.list_graph_names(bp)
64   Записывает в path значение f'{_ENGINE_MACROS_PATH}.{_ENGINE_MACROS_OBJECT}.{name}'
65   Записывает в node значение bp_editor.add_macro_node(path)
66   Если isinstance(node, unreal.EdGraphNode)
67     Записывает в cls._macros[_get_node_type_id(node)] значение path
68     Вызывает bp_editor.remove_nodes([node])
69 Возвращает cls._macros
```

<a id="sym-2110531"></a>

## list_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 72 · function

```
list[str] list_nodes(cls, graph: unreal.EdGraph, resolved_pins: list = [])
```

AST · строки 72–82

```
73 Операция — """Returns all available node type_ids for the graph, including engine macros.

    resolved_pins should be a list of unreal.BlueprintGraphPin objects already
    resolved via _resolve_pin. Pass an empty list (the default) for the
    unconstrained case.
    """
79 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
80 Записывает в nodes значение list(bp_editor.list_available_nodes(resolved_pins))
81 Обновляет nodes операцией += с list(cls.get_macros(graph).keys())
82 Возвращает nodes
```

<a id="sym-2110532"></a>

## get

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 85 · function

```
dict[str,list[str]] get(cls, graph: unreal.EdGraph)
```

AST · строки 85–113

```
86 Операция — """Returns a dict mapping category -> list[type_id] for the graph.

    Validates the fingerprint on every call. Rebuilds from the UE API when
    the fingerprint differs (UI edit) or no entry exists yet.
    """
91 Записывает в graph_key значение graph.get_path_name()
92 Записывает в fingerprint значение cls._fingerprint(graph)
93 Записывает в entry значение cls._graph_node_types.get(graph_key)
94 Если entry is not None
95   Если entry.fingerprint == fingerprint
96     Возвращает entry.type_ids_by_category
100   Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
101   Если blueprint
102     Вызывает cls.invalidate(blueprint)
103 Записывает в entry значение _CacheEntry(fingerprint=fingerprint)
104 Цикл — for node in cls.list_nodes(graph)
105   Вызывает entry.type_ids_by_category['|'.join(node.split('|')[:-1])].append(node)
108 Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
109 Если blueprint
110   Цикл — for name in unreal.BlueprintEditorLibrary.list_event_dispatchers(blueprint)
111     Вызывает entry.type_ids_by_category['Default'].append(f'{_DISPATCHER_PREFIX}{name}')
112 Записывает в cls._graph_node_types[graph_key] значение entry
113 Возвращает entry.type_ids_by_category
```

<a id="sym-2110533"></a>

## invalidate

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 116 · function

```
None invalidate(cls, blueprint: unreal.Blueprint)
```

AST · строки 116–125

```
117 Операция — """Removes all node-type cache entries for graphs belonging to the blueprint.

    Graph path names are in the form '<blueprint_path>:<graph_name>', so a
    prefix match covers all of a blueprint's graphs at once.
    """
122 Записывает в bp_path значение blueprint.get_path_name()
123 Цикл — for key in list(cls._graph_node_types.keys())
124   Если key.startswith(bp_path)
125     Операция — del cls._graph_node_types[key]
```

<a id="sym-2110534"></a>

## canonicalize

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 128 · function

```
str canonicalize(cls, graph: unreal.EdGraph, type_id: str)
```

AST · строки 128–144

```
129 Операция — """Returns the correctly-cased type_id via case-insensitive lookup, or the original if not found."""
130 Записывает в lower значение type_id.lower()
131 Цикл — for k in cls.get_macros(graph)
132   Если k.lower() == lower
133     Возвращает k
134 Записывает в cache значение cls.get(graph)
135 Если '|' in lower
136   Записывает в cat_hint значение lower.rsplit('|', 1)[0]
137   Записывает в buckets значение [nodes for cat, nodes in cache.items() if cat_hint in cat.lower()]
138 Иначе
139   Записывает в buckets значение list(cache.values())
140 Цикл — for nodes in buckets
141   Цикл — for n in nodes
142     Если n.lower() == lower
143       Возвращает n
144 Возвращает type_id
```

<a id="sym-2110535"></a>

## _fingerprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 147 · function

```
str _fingerprint(graph: unreal.EdGraph)
```

AST · строки 147–160

```
148 Операция — """Returns a string capturing the structural state of the owning blueprint.

    Includes sorted variable names and graph names. Cheap to compute (no node
    enumeration), and changes whenever the user adds/removes variables or graphs
    in the UI - the two operations that affect the available-nodes list.
    """
154 Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
155 Если not blueprint
156   Возвращает ''
157 Записывает в var_names значение sorted( str(v) for v in unreal.BlueprintEditorLibrary.list_member_variable_names(blueprint, False))
159 Записывает в graph_names значение sorted(g.get_name() for g in unreal.BlueprintEditorLibrary.list_graphs(blueprint))
160 Возвращает f'{var_names}|{graph_names}'
```

<a id="sym-2110536"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 177 · function

```
unreal.Blueprint create(folder_path: str, asset_name: str, asset_type: unreal.Class)
```

AST · строки 177–195

```
178 Операция — """Creates a new Blueprint asset in the project.

    Args:
        folder_path: The path to the folder that will contain the asset.
        asset_name: The name of the asset in the folder.
        asset_type: The specific kind of Blueprint to make.

    Returns:
        The Blueprint that was created.
    """
188 Операция — assert unreal.MathLibrary.class_is_child_of(asset_type, unreal.Object.static_class()), ( f'{asset_type} cannot be stored in a Blueprint.')
190 Записывает в factory значение unreal.BlueprintFactory()
191 Вызывает factory.set_editor_property('parent_class', asset_type)
192 Записывает в blueprint значение create_asset( folder_path, asset_name, unreal.Blueprint.static_class(), factory)
194 Операция — assert isinstance(blueprint, unreal.Blueprint), f'Could not create Blueprint {asset_name}'
195 Возвращает blueprint
```

<a id="sym-2110537"></a>

## compile_blueprint

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 199 · function

```
None compile_blueprint(blueprint: unreal.Blueprint, warnings_as_errors: bool = False)
```

AST · строки 199–210

```
200 Операция — """
    Compiles the given Blueprint.

    Blueprints should be compiled after all graph modifications are complete.

    Args:
        blueprint: The Blueprint to compile.
        warnings_as_errors: If True, raise on compile warnings as well as errors.
            Defaults to False.
    """
210 Вызывает compile_blueprint(blueprint, warnings_as_errors)
```

<a id="sym-2110538"></a>

## get_default_object

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 214 · function

```
unreal.Object get_default_object(blueprint: unreal.Blueprint)
```

AST · строки 214–229

```
215 Операция — """Returns the Class Default Object (CDO) for a Blueprint's.

    ObjectTools list/set/get property will get the CDO automatically, so this
    should primarily be used before calling tools that want to operate on the
    object inside the blueprint (like ActorTools).

    Note: The Blueprint must be compiled for the CDO to reflect the latest state.

    Args:
        blueprint: The Blueprint whose CDO to retrieve.

    Returns:
        The Class Default Object for the Blueprint's generated class.
    """
229 Возвращает unreal.get_default_object(blueprint.generated_class())
```

<a id="sym-2110539"></a>

## list_graphs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 233 · function

```
list[unreal.EdGraph] list_graphs(blueprint: unreal.Blueprint)
```

AST · строки 233–243

```
234 Операция — """
    Lists all graphs in the Blueprint.

    Args:
        blueprint: The Blueprint asset with the graphs to list.

    Returns:
        list of graphs in the Blueprint.
    """
243 Возвращает unreal.BlueprintEditorLibrary.list_graphs(blueprint)
```

<a id="sym-2110540"></a>

## get_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 247 · function

```
unreal.EdGraph get_graph(blueprint: unreal.Blueprint, graph_name: str)
```

AST · строки 247–261

```
248 Операция — """
     Retrieves a specific graph from a Blueprint asset by name.

    Args:
        blueprint: The Blueprint asset to search within.
        graph_name: The name of the graph to retrieve (e.g., "EventGraph", "MyFunction")

    Returns:
        The graph object matching the specified name.
    """
258 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor_by_name( blueprint, unreal.Name(graph_name))
260 Операция — assert bp_editor, f'Cannot find graph {graph_name} in Blueprint {blueprint}'
261 Возвращает bp_editor.get_graph()
```

<a id="sym-2110541"></a>

## list_functions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 265 · function

```
list[unreal.BlueprintFunctionInfo] list_functions(blueprint: unreal.Blueprint)
```

AST · строки 265–272

```
266 Операция — """Lists all functions visible on the Blueprint — locally defined plus
    inheritable ones from the parent class chain and implemented interfaces.

    Args:
        blueprint: The Blueprint asset to query.
    """
272 Возвращает list(unreal.BlueprintEditorLibrary.list_functions(blueprint))
```

<a id="sym-2110542"></a>

## list_events

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 276 · function

```
list[unreal.BlueprintFunctionInfo] list_events(blueprint: unreal.Blueprint)
```

AST · строки 276–283

```
277 Операция — """Lists all events visible on the Blueprint — locally defined custom events
    plus inheritable events from the parent class chain and implemented interfaces.

    Args:
        blueprint: The Blueprint asset to query.
    """
283 Возвращает list(unreal.BlueprintEditorLibrary.list_events(blueprint))
```

<a id="sym-2110543"></a>

## add_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 287 · function

```
unreal.EdGraph add_function_graph(blueprint: unreal.Blueprint, graph_name: str)
```

AST · строки 287–320

```
288 Операция — """Adds a function graph to the Blueprint.

    If graph_name matches an inherited overridable function, the new graph is a
    function-graph override of that function. Idempotent — if a graph with that
    name already exists, that graph is returned.

    Args:
        blueprint: The Blueprint asset to add the function to.
        graph_name: The name of the new function graph.
    """
298 Записывает в events значение BlueprintTools.list_events(blueprint)
299 Если any(str(e.name) == graph_name and not e.is_implemented for e in events)
300   Выбрасывает исключение — raise RuntimeError( f'"{graph_name}" is an inherited event-shape function on {blueprint}; ' f'it must be placed as an event node rather than a function graph.')
303 Записывает в functions значение BlueprintTools.list_functions(blueprint)
304 Записывает в matching значение next((f for f in functions if str(f.name) == graph_name), None)
305 Если matching and matching.is_implemented
306   Цикл — for g in BlueprintTools.list_graphs(blueprint)
307     Если g.get_name() == graph_name
308       Возвращает g
309 Если matching
310   Записывает в graph значение unreal.BlueprintEditorLibrary.add_function_override( blueprint, unreal.Name(graph_name))
312   Если graph
313     Вызывает _BlueprintCache.invalidate(blueprint)
314     Возвращает graph
315 Цикл — for g in BlueprintTools.list_graphs(blueprint)
316   Если g.get_name() == graph_name
317     Возвращает g
318 Записывает в graph значение unreal.BlueprintEditorLibrary.add_function_graph(blueprint, graph_name)
319 Вызывает _BlueprintCache.invalidate(blueprint)
320 Возвращает graph
```

<a id="sym-2110544"></a>

## add_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 324 · function

```
unreal.EdGraphNode add_event(blueprint: unreal.Blueprint, event_name: str, position: unreal.IntPoint = unreal.IntPoint(0, 0))
```

AST · строки 324–366

```
326 Операция — """Adds an event node to the Blueprint's event graph.

    If event_name matches an inherited overridable event, the new node is an
    override of that event. Otherwise a new custom event with the given name is
    created. Idempotent — if an event node with that name already exists,
    that node is returned.

    Args:
        blueprint: The Blueprint asset to add the event to.
        event_name: The name of an inherited event to override (e.g.
            'ReceiveAnyDamage') or a name for a new custom event.
        position: Position of the new node in the event graph.

    Returns:
        The event node.
    """
342 Записывает в functions значение BlueprintTools.list_functions(blueprint)
343 Если any(str(f.name) == event_name and not f.is_implemented for f in functions)
344   Выбрасывает исключение — raise RuntimeError( f'"{event_name}" is an inherited function-shape override on {blueprint}; ' f'it must be placed as a function graph rather than an event node.')
347 Записывает в events значение BlueprintTools.list_events(blueprint)
348 Записывает в matching значение next((e for e in events if str(e.name) == event_name), None)
349 Записывает в event_graph значение unreal.BlueprintEditorLibrary.find_event_graph(blueprint)
350 Если not event_graph
351   Выбрасывает исключение — raise RuntimeError(f'Blueprint {blueprint} has no event graph.')
352 Если matching and matching.is_implemented
353   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(event_graph)
354   Записывает в existing значение bp_editor.find_event_node(unreal.Name(event_name))
355   Если existing
356     Возвращает existing
357 Если matching
358   Записывает в node значение unreal.BlueprintEditorLibrary.add_event_override( blueprint, unreal.Name(event_name), position)
360   Если node
361     Вызывает _BlueprintCache.invalidate(blueprint)
362     Возвращает node
363 Записывает в node значение BlueprintTools.create_node( event_graph, f'{_CUSTOM_EVENT_PREFIX}{event_name}', position)
365 Вызывает _BlueprintCache.invalidate(blueprint)
366 Возвращает node
```

<a id="sym-2110545"></a>

## remove_function_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 370 · function

```
None remove_function_graph(blueprint: unreal.Blueprint, graph_name: str)
```

AST · строки 370–390

```
371 Операция — """
    Removes a function graph or event dispatcher from the Blueprint.

    Note: This will close the Blueprint editor window if it is currently open.

    Args:
        blueprint: The Blueprint asset to remove the function graph from.
        graph_name: The name of the function or dispatcher to remove.
    """
380 Записывает в graphs значение BlueprintTools.list_graphs(blueprint)
381 Если not (graph_name in [g.get_name() for g in graphs])
382   Выбрасывает исключение — raise RuntimeError(f'Graph {graph_name} does not exist')
383 Записывает в dispatcher_names значение [str(n) for n in unreal.BlueprintEditorLibrary.list_event_dispatchers(blueprint)]
384 Если graph_name in dispatcher_names
385   Если not unreal.BlueprintEditorLibrary.remove_event_dispatcher(blueprint, unreal.Name(graph_name))
386     Выбрасывает исключение — raise RuntimeError(f'Event dispatcher "{graph_name}" not found in {blueprint}.')
387   Вызывает _BlueprintCache.invalidate(blueprint)
388   Завершает вызов без значения
389 Вызывает unreal.BlueprintEditorLibrary.remove_function_graph(blueprint, graph_name)
390 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110546"></a>

## add_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 394 · function

```
PinID add_function_param( graph: unreal.EdGraph, param_name: str, param_type: str, input_param: bool, container_type: ContainerType | None = None)
```

AST · строки 394–436

```
400 Операция — """
    Adds an input or output to a function or event dispatcher

    Note: output params are not supported on event dispatchers.

    Supported parameter types:
      Primitives: 'bool', 'int', 'float', 'byte', 'string', 'name', 'text'
      Structs:    'Vector', 'Rotator', 'Transform', 'Vector2D', 'LinearColor'

    Args:
        graph: The function or event dispatcher graph to add the parameter to.
        param_name: The name of the new parameter.
        param_type: The parameter type as a string (see above).
        input_param: True to add an input param, false to add an output.
        container_type: Container type for the parameter. MAP uses string as the key type.

    Returns:
        The PinID of the newly created parameter.
    """
419 Записывает в pin_type значение BlueprintTools._make_variable_type(param_type)
420 Записывает в pin_type значение BlueprintTools._apply_container(pin_type, container_type)
421 Если BlueprintTools._is_dispatcher_graph(graph)
422   Вызывает BlueprintTools._assert_dispatcher_input_only(graph, input_param)
423   Если BlueprintTools._param_name_exists(graph, param_name, True)
424     Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
425   Возвращает BlueprintTools._add_dispatcher_param(graph, param_name, pin_type)
426 Если BlueprintTools._param_name_exists(graph, param_name, input_param)
427   Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
428 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
429 Если input_param
430   Записывает в pin значение bp_editor.add_graph_input_parameter(param_name, pin_type)
431 Иначе
432   Записывает в result_node значение bp_editor.add_graph_output_parameter(param_name, pin_type)
433   Записывает в node_info значение BlueprintTools._get_node_info(result_node)
434   Записывает в pin_info значение next((p for p in node_info.input_pins if p.name == param_name), None)
435   Записывает в pin значение BlueprintTools._resolve_pin(pin_info.pin_id)
436 Возвращает BlueprintTools._pin_to_id(pin)
```

<a id="sym-2110547"></a>

## remove_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 440 · function

```
None remove_function_param(graph: unreal.EdGraph, param_name: str, input_param: bool)
```

AST · строки 440–469

```
441 Операция — """
    Removes an input or output from a function or event dispatcher.

    Note: output params are not supported on event dispatchers.

    Args:
        graph: The function or event dispatcher graph to remove the param from.
        param_name: The name of the param to remove.
        input_param: True to remove an input param, False to remove an output.
    """
451 Если BlueprintTools._is_dispatcher_graph(graph)
452   Вызывает BlueprintTools._assert_dispatcher_input_only(graph, input_param)
453   Если not BlueprintTools._param_name_exists(graph, param_name, True)
454     Выбрасывает исключение — raise RuntimeError(f'Param {param_name} does not exist!')
455   Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
456   Если not unreal.BlueprintEditorLibrary.remove_event_dispatcher_parameter( blueprint, unreal.Name(graph.get_name()), unreal.Name(param_name))
458     Выбрасывает исключение — raise RuntimeError( f'Failed to remove parameter "{param_name}" from dispatcher "{graph.get_name()}".')
460   Завершает вызов без значения
461 Если not BlueprintTools._param_name_exists(graph, param_name, input_param)
462   Выбрасывает исключение — raise RuntimeError(f'Param {param_name} does not exist!')
463 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
464 Если input_param
465   Если not bp_editor.remove_graph_input_parameter(param_name)
466     Выбрасывает исключение — raise RuntimeError(f'Failed to remove input param "{param_name}".')
467 Иначе
468   Если not bp_editor.remove_graph_output_parameter(param_name)
469     Выбрасывает исключение — raise RuntimeError(f'Failed to remove output param "{param_name}".')
```

<a id="sym-2110548"></a>

## add_struct_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 473 · function

```
PinID add_struct_function_param( graph: unreal.EdGraph, param_name: str, struct_type: unreal.ScriptStruct, input_param: bool, container_type: ContainerType | None = None)
```

AST · строки 473–513

```
479 Операция — """Adds a struct input or output to a function or event dispatcher.

    Note: output params are not supported on event dispatchers.

    Use this to add parameters of any UStruct type, including custom structs and engine
    structs not in the basic list supported by add_function_param (e.g. HitResult, GameplayTag).

    Args:
        graph: The function or event dispatcher graph to add the parameter to.
        param_name: The name of the new parameter.
        struct_type: The struct type for this parameter.
        input_param: True to add an input param, false to add an output.
        container_type: Container type for the parameter. MAP uses string as the key type.

    Returns:
        The PinID of the newly created parameter.
    """
496 Записывает в pin_type значение unreal.BlueprintEditorLibrary.get_struct_type(struct_type)
497 Записывает в pin_type значение BlueprintTools._apply_container(pin_type, container_type)
498 Если BlueprintTools._is_dispatcher_graph(graph)
499   Вызывает BlueprintTools._assert_dispatcher_input_only(graph, input_param)
500   Если BlueprintTools._param_name_exists(graph, param_name, True)
501     Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
502   Возвращает BlueprintTools._add_dispatcher_param(graph, param_name, pin_type)
503 Если BlueprintTools._param_name_exists(graph, param_name, input_param)
504   Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
505 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
506 Если input_param
507   Записывает в pin значение bp_editor.add_graph_input_parameter(param_name, pin_type)
508 Иначе
509   Записывает в result_node значение bp_editor.add_graph_output_parameter(param_name, pin_type)
510   Записывает в node_info значение BlueprintTools._get_node_info(result_node)
511   Записывает в pin_info значение next((p for p in node_info.input_pins if p.name == param_name), None)
512   Записывает в pin значение BlueprintTools._resolve_pin(pin_info.pin_id)
513 Возвращает BlueprintTools._pin_to_id(pin)
```

<a id="sym-2110549"></a>

## add_object_function_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 517 · function

```
PinID add_object_function_param( graph: unreal.EdGraph, param_name: str, object_class: unreal.Class, input_param: bool, container_type: ContainerType | None = None)
```

AST · строки 517–553

```
523 Операция — """Adds an object reference input or output to a function or event dispatcher.

    Note: output params are not supported on event dispatchers.

    Args:
        graph: The function or event dispatcher graph to add the param to.
        param_name: The name of the new param.
        object_class: The class of object this param will reference.
        input_param: True to add an input param, false to add an output.
        container_type: Container type for the param. MAP uses string as the key type.
    Returns:
        The PinID of the newly created param.
    """
536 Записывает в pin_type значение unreal.BlueprintEditorLibrary.get_object_reference_type(object_class)
537 Записывает в pin_type значение BlueprintTools._apply_container(pin_type, container_type)
538 Если BlueprintTools._is_dispatcher_graph(graph)
539   Вызывает BlueprintTools._assert_dispatcher_input_only(graph, input_param)
540   Если BlueprintTools._param_name_exists(graph, param_name, True)
541     Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
542   Возвращает BlueprintTools._add_dispatcher_param(graph, param_name, pin_type)
543 Если BlueprintTools._param_name_exists(graph, param_name, input_param)
544   Выбрасывает исключение — raise RuntimeError(f'Param {param_name} already exists!')
545 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
546 Если input_param
547   Записывает в pin значение bp_editor.add_graph_input_parameter(param_name, pin_type)
548 Иначе
549   Записывает в result_node значение bp_editor.add_graph_output_parameter(param_name, pin_type)
550   Записывает в node_info значение BlueprintTools._get_node_info(result_node)
551   Записывает в pin_info значение next((p for p in node_info.input_pins if p.name == param_name), None)
552   Записывает в pin значение BlueprintTools._resolve_pin(pin_info.pin_id)
553 Возвращает BlueprintTools._pin_to_id(pin)
```

<a id="sym-2110550"></a>

## _list_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 556 · function

```
list[unreal.BlueprintGraphPin] _list_pins(node: unreal.EdGraphNode, direction: unreal.EdGraphPinDirection)
```

AST · строки 556–557

```
557 Возвращает [p for p in node.list_all_pins() if p.get_pin_direction() == direction]
```

<a id="sym-2110551"></a>

## _resolve_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 561 · function

```
unreal.BlueprintGraphPin _resolve_pin(pin_id: PinID)
```

AST · строки 561–565

```
562 Записывает в pins значение BlueprintTools._list_pins(pin_id.node, pin_id.direction)
563 Если pin_id.index_id >= len(pins)
564   Выбрасывает исключение — raise RuntimeError(f'PinID index_id {pin_id.index_id} out of range for node {pin_id.node}')
565 Возвращает pins[pin_id.index_id]
```

<a id="sym-2110552"></a>

## _pin_to_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 568 · function

```
PinID _pin_to_id(pin: unreal.BlueprintGraphPin)
```

AST · строки 568–578

```
569 Записывает в node значение pin.get_owning_node()
570 Записывает в direction значение pin.get_pin_direction()
571 Записывает в pin_id значение PinID()
572 Записывает в pin_id.node значение node
573 Записывает в pin_id.direction значение direction
574 Записывает в pin_id.index_id значение next( i for i, p in enumerate(BlueprintTools._list_pins(node, direction)) if p.get_pin_name() == pin.get_pin_name() )
578 Возвращает pin_id
```

<a id="sym-2110553"></a>

## _param_name_exists

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 581 · function

```
bool _param_name_exists(function_graph: unreal.EdGraph, param_name: str, input_param: bool)
```

AST · строки 581–593

```
582 Записывает в node_infos значение BlueprintTools.get_node_infos(BlueprintTools.find_nodes(function_graph))
583 Если input_param
584   Записывает в type_id значение '|' + function_graph.get_name()
585   Записывает в input_node значение next((node for node in node_infos if node.type_id == type_id), None)
586   Если input_node
587     Возвращает param_name in [pin.name for pin in input_node.output_pins]
588 Иначе
589   Записывает в type_id значение '|ReturnNode'
590   Записывает в result_node значение next((node for node in node_infos if node.type_id == type_id), None)
591   Если result_node
592     Возвращает param_name in [pin.name for pin in result_node.input_pins]
593 Возвращает False
```

<a id="sym-2110554"></a>

## get_node_infos

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 597 · function

```
list[NodeInfo] get_node_infos(nodes: list[unreal.EdGraphNode])
```

AST · строки 597–606

```
598 Операция — """Retrieves detailed information for a list of Blueprint graph nodes.

    Args:
        nodes: The graph nodes to retrieve information from.

    Returns:
        Information about each node, including type, pins, connections, and position.
    """
606 Возвращает [BlueprintTools._get_node_info(node) for node in nodes]
```

<a id="sym-2110555"></a>

## _get_node_info

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 609 · function

```
NodeInfo _get_node_info(node: unreal.EdGraphNode)
```

AST · строки 609–628

```
610 Операция — """Returns type_id, position, and pin info for a single node."""
611 Записывает в node_info значение NodeInfo()
612 Записывает в node_info.type_id значение _get_node_type_id(node)
613 Записывает в node_info.node значение node
614 Записывает в node_info.position значение node.get_node_pos()
615 Цикл — for direction, bucket in ( (unreal.EdGraphPinDirection.EGPD_INPUT, node_info.input_pins), (unreal.EdGraphPinDirection.EGPD_OUTPUT, node_info.output_pins), )
619   Цикл — for pin in BlueprintTools._list_pins(node, direction)
620     Записывает в pin_info значение PinInfo()
621     Записывает в pin_info.name значение pin.get_pin_name()
622     Записывает в pin_info.type_id значение str(pin.get_pin_type_display_string())
623     Записывает в pin_info.pin_id значение BlueprintTools._pin_to_id(pin)
624     Цикл — for connected_pin in pin.list_connected_pins()
625       Вызывает pin_info.connected_pins.append(BlueprintTools._pin_to_id(connected_pin))
626     Записывает в pin_info.value значение pin.get_pin_value()
627     Вызывает bucket.append(pin_info)
628 Возвращает node_info
```

<a id="sym-2110556"></a>

## get_create_event_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 632 · function

```
str get_create_event_function(node: unreal.K2Node_CreateDelegate)
```

AST · строки 632–642

```
633 Операция — """Returns the function currently bound to a Create Event node.

    Args:
        node: The Create Event node.

    Returns:
        The bound function name, or empty string if none is set.
    """
641 Записывает в name значение unreal.BlueprintEditorLibrary.get_create_delegate_function(node)
642 Возвращает '' if name.is_none() else str(name)
```

<a id="sym-2110557"></a>

## set_create_event_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 646 · function

```
None set_create_event_function(node: unreal.K2Node_CreateDelegate, function_name: str)
```

AST · строки 646–662

```
647 Операция — """Binds a function to a Create Event node.

    Use list_compatible_event_functions to find valid function names.

    Args:
        node: The Create Event node.
        function_name: The name of the function to bind.
    """
655 Записывает в compatible значение BlueprintTools.list_compatible_event_functions(node)
656 Если function_name not in compatible
657   Выбрасывает исключение — raise RuntimeError( f'"{function_name}" is not a compatible function. ' f'Valid functions: {compatible}')
660 Вызывает unreal.BlueprintEditorLibrary.set_create_delegate_function(node, unreal.Name(function_name))
661 Если unreal.BlueprintEditorLibrary.get_create_delegate_function(node).is_none()
662   Выбрасывает исключение — raise RuntimeError(f'Failed to bind "{function_name}" to the Create Event node.')
```

<a id="sym-2110558"></a>

## list_compatible_event_functions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 666 · function

```
list[str] list_compatible_event_functions(node: unreal.K2Node_CreateDelegate)
```

AST · строки 666–677

```
667 Операция — """Lists functions that can be bound to a Create Event node.

    Args:
        node: The Create Event node.

    Returns:
        A list of function names valid for binding.
    """
675 Вызывает BlueprintTools._ensure_delegate_connected(node)
676 Возвращает [str(n) for n in unreal.BlueprintEditorLibrary.list_compatible_functions_for_delegate(node)]
```

<a id="sym-2110559"></a>

## find_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 681 · function

```
list[unreal.EdGraphNode] find_nodes( graph: unreal.EdGraph, title: str = '', node_class: unreal.Class | None = None, entry_points_only: bool = False)
```

AST · строки 681–718

```
686 Операция — """Finds nodes in a graph by title, class, and/or execution role.

    All filters are optional and ANDed together. Useful for locating specific
    event chains in large graphs like EventGraph before reading them with
    get_connected_subgraph.

    Args:
        graph: The graph to search.
        title: Case-insensitive substring to match against the node's displayed
            title. Pass an empty string to match any title.
        node_class: If provided, only returns nodes that are instances of this
            class or its subclasses.
        entry_points_only: If True, only returns entry point nodes - nodes with
            an exec output but no exec input (event nodes, function entry nodes,
            macro input tunnels, etc.). Nothing can drive these nodes; they
            start execution themselves.

    Returns:
        All nodes in the graph matching the given filters.
    """
706 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
707 Записывает в title_lower значение title.lower()
708 Записывает в results значение []
709 Цикл — for node in bp_editor.list_all_nodes()
710   Если title_lower and title_lower not in node.get_node_title().lower()
711     Переходит к следующей итерации — continue
712   Если node_class and not unreal.MathLibrary.class_is_child_of(node.get_class(), node_class)
713     Переходит к следующей итерации — continue
714   Если entry_points_only and not ( node.find_then_pin().is_valid() and not node.find_execute_pin().is_valid())
716     Переходит к следующей итерации — continue
717   Вызывает results.append(node)
718 Возвращает results
```

<a id="sym-2110560"></a>

## get_connected_subgraph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 722 · function

```
list[NodeInfo] get_connected_subgraph(node: unreal.EdGraphNode)
```

AST · строки 722–748

```
723 Операция — """Returns detailed information for all nodes connected to the given node.

    Use this alongside find_nodes to read a single event chain from a large graph
    (like Event Graph) without reading the entire graph.

    Args:
        node: The starting node.

    Returns:
        Every node reachable from the given node via any connection, including
        the starting node itself.
    """
735 Обновляет visited операцией : dict[str, unreal.EdGraphNode] = с {}
736 Записывает в queue значение [node]
737 Цикл с условием — while queue
738   Записывает в current значение queue.pop()
739   Записывает в key значение current.get_path_name()
740   Если key in visited
741     Переходит к следующей итерации — continue
742   Записывает в visited[key] значение current
743   Цикл — for pin in current.list_all_pins()
744     Цикл — for connected_pin in pin.list_connected_pins()
745       Записывает в neighbour значение connected_pin.get_owning_node()
746       Если neighbour.get_path_name() not in visited
747         Вызывает queue.append(neighbour)
748 Возвращает [BlueprintTools._get_node_info(n) for n in visited.values()]
```

<a id="sym-2110561"></a>

## find_node_types

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 752 · function

```
list[str] find_node_types(graph: unreal.EdGraph, type_id_filter: str, context_pins: list[PinID] = [])
```

AST · строки 752–782

```
753 Операция — """Finds node types that can be created in a particular graph meeting the search criteria.

    Note: there can be thousands of valid node types in a graph, so type_id_filter should be
    reasonably specific even if that requires multiple searches.

    To list all nodes within a category, use a trailing pipe: e.g. 'Utilities|FlowControl|'
    returns every node under that category. Without the trailing pipe, 'Utilities|FlowControl'
    also matches any node whose type_id contains that substring (such as a node with category
    'Utilities' and title 'FlowControl').

    Args:
        graph: the graph to make the search for
        type_id_filter: Substring to match against the node type_id (case-insensitive)
        context_pins: If set, only returns nodes whose pin types match those specified in this list

    Returns:
        Returns nodes that match the input criteria
    """
771 Записывает в filter_lower значение type_id_filter.lower()
772 Если context_pins
773   Записывает в resolved значение [BlueprintTools._resolve_pin(p) for p in context_pins]
774   Записывает в all_nodes значение _BlueprintCache.list_nodes(graph, resolved)
775   Возвращает [n for n in all_nodes if filter_lower in n.lower()]
776 Записывает в cache значение _BlueprintCache.get(graph)
777 Если '|' in filter_lower
778   Записывает в cat_hint значение filter_lower.rsplit('|', 1)[0]
779   Записывает в buckets значение [nodes for cat, nodes in cache.items() if cat_hint in cat.lower()]
780 Иначе
781   Записывает в buckets значение list(cache.values())
782 Возвращает [n for nodes in buckets for n in nodes if filter_lower in n.lower()]
```

<a id="sym-2110562"></a>

## get_node_type_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 786 · function

```
NodeInfo get_node_type_pins(graph: unreal.EdGraph, type_id: str)
```

AST · строки 786–802

```
787 Операция — """Returns the pin names and types for a node type.

    Args:
        graph: The graph context used to resolve the node type.
        type_id: A node type_id as returned by find_node_types.

    Returns:
        NodeInfo with input_pins and output_pins listing each pin's name and type.
    """
797 Записывает в node значение BlueprintTools.create_node(graph, type_id, unreal.IntPoint(0, 0))
798 Защищённый блок — try
799   Возвращает BlueprintTools._get_node_info(node)
800 finally
801   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
802   Вызывает bp_editor.remove_nodes([node])
```

<a id="sym-2110563"></a>

## find_node_categories

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 806 · function

```
list[str] find_node_categories(graph: unreal.EdGraph, category_filter: str = '', context_pins: list[PinID] = [])
```

AST · строки 806–833

```
807 Операция — """Retrieves a list of available node categories in a Blueprint graph, optionally filtered by compatible input and/or output pin types

    Note: Categories are everything before the last | character in a node type id (eg 'Utilities|Operators' in the 'Utilities|Operators|Add' type id)

    Args:
        graph: the graph to make the search for
        category_filter: Substring to match against the node categories (case-insensitive). Pass an empty string to return all categories.
        context_pins: If set, only returns categories with nodes whose pin types match those specified in this list

    Returns:
        Returns node categories that match the input criteria
    """
819 Записывает в filter_lower значение category_filter.lower()
820 Если context_pins
821   Записывает в resolved значение [BlueprintTools._resolve_pin(p) for p in context_pins]
822   Записывает в all_nodes значение _BlueprintCache.list_nodes(graph, resolved)
823   Обновляет seen операцией : set[str] = с set()
824   Обновляет categories операцией : list[str] = с []
825   Цикл — for node in all_nodes
826     Записывает в category значение '|'.join(node.split('|')[:-1])
827     Если category not in seen
828       Вызывает seen.add(category)
829       Если filter_lower in category.lower()
830         Вызывает categories.append(category)
831   Возвращает categories
832 Записывает в cache значение _BlueprintCache.get(graph)
833 Возвращает [c for c in cache if filter_lower in c.lower()]
```

<a id="sym-2110564"></a>

## list_component_events

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 837 · function

```
list[str] list_component_events(component: unreal.ActorComponent)
```

AST · строки 837–851

```
838 Операция — """Lists the bindable delegate events available on a component.

    Args:
        component: The component to query. Must be a component on a Blueprint actor.

    Returns:
        The names of all bindable events on the component, e.g. OnComponentBeginOverlap.
    """
846 Записывает в blueprint значение unreal.BlueprintEditorLibrary.get_blueprint_asset(component.get_outer())
847 Если not blueprint
848   Выбрасывает исключение — raise RuntimeError(f'{component} is not owned by a Blueprint.')
849 Записывает в event_graph значение unreal.BlueprintEditorLibrary.find_event_graph(blueprint)
850 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(event_graph)
851 Возвращает list(bp_editor.list_component_events(component))
```

<a id="sym-2110565"></a>

## add_component_bound_event

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 855 · function

```
unreal.EdGraphNode add_component_bound_event( component: unreal.ActorComponent, event_name: str, graph: unreal.EdGraph)
```

AST · строки 855–873

```
859 Операция — """Creates a component bound event node in the event graph.

    Args:
        component: The component to bind the event to. Must be a component on a Blueprint actor.
        event_name: The name of the delegate event to bind, e.g. 'OnComponentBeginOverlap'.
        graph: The event graph to add the node to.

    Returns:
        The created or pre-existing component bound event node.
    """
869 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
870 Записывает в node значение bp_editor.add_component_bound_event_node(component, unreal.Name(event_name))
871 Если not node
872   Выбрасывает исключение — raise RuntimeError(f'Failed to create bound event {event_name} for {component}.')
873 Возвращает node
```

<a id="sym-2110566"></a>

## create_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 877 · function

```
unreal.EdGraphNode create_node( graph: unreal.EdGraph, type_id: str, pos: unreal.IntPoint, declaring_class: unreal.Class | None = None)
```

AST · строки 877–915

```
882 Операция — """Adds a new node to the graph.

    Args:
        graph: The graph to add a node to
        type_id: The type of the node to add. Eg 'Development|PrintString',
            'Utilities|Operators|Add', a macro like 'Utilities|FlowControl|ForLoop', a
            dispatcher event handler like 'Default|EventDispatcherOnDamaged', an event
            like 'AddEvent|EventBeginPlay', or a named custom event with
            'AddEvent|Custom|MyEventName'.
        pos: The x, y position of the created node
        declaring_class: The class that should own the created node. Only set this when you need
            to disambiguate nodes that share the same type_id to ensure the correct one is used.

    Returns:
        Returns the new node
    """
898 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
899 Операция — assert isinstance(bp_editor, unreal.BlueprintGraphEditor), 'Could not create graph editor'
900 Если type_id.startswith(_DISPATCHER_PREFIX)
901   Записывает в dispatcher_name значение type_id[len(_DISPATCHER_PREFIX):]
902   Записывает в node значение bp_editor.add_dispatcher_event_node(unreal.Name(dispatcher_name), declaring_class)
903 Иначе, если type_id.startswith(_CUSTOM_EVENT_PREFIX)
904   Записывает в event_name значение type_id[len(_CUSTOM_EVENT_PREFIX):]
905   Записывает в node значение bp_editor.add_custom_event_node(event_name)
906 Иначе
907   Записывает в type_id значение _BlueprintCache.canonicalize(graph, type_id)
908   Записывает в macro_path значение _BlueprintCache.get_macros(graph).get(type_id)
909   Если macro_path
910     Записывает в node значение bp_editor.add_macro_node(macro_path)
911   Иначе
912     Записывает в node значение bp_editor.create_node_from_name(type_id, unreal.Vector2D(pos.x, pos.y), [], declaring_class)
913 Операция — assert isinstance(node, unreal.EdGraphNode), f'The node could not be created / {type_id} does not exist'
914 Вызывает node.set_node_pos(pos)
915 Возвращает node
```

<a id="sym-2110567"></a>

## delete_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 919 · function

```
None delete_node(node: unreal.EdGraphNode)
```

AST · строки 919–932

```
920 Операция — """
    Deletes the node from its graph.

    Args:
        node: The node to be deleted
    """
926 Если not isinstance(node, unreal.EdGraphNode)
927   Выбрасывает исключение — raise RuntimeError(f'Node {node}: is not a valid node')
928 Записывает в graph значение node.get_outer()
929 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
930 Если not isinstance(bp_editor, unreal.BlueprintGraphEditor)
931   Выбрасывает исключение — raise RuntimeError(f'Could not create graph editor for graph: {graph}')
932 Вызывает bp_editor.remove_nodes([node])
```

<a id="sym-2110568"></a>

## add_node_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 936 · function

```
PinID add_node_pin(node: unreal.EdGraphNode)
```

AST · строки 936–959

```
937 Операция — """Adds a pin to a node that supports dynamic pin addition.

    Works for Switch nodes (adds one case pin), Sequence nodes (adds one Then output),
    commutative binary operators like Add/Multiply (adds one input), Make Array nodes, etc.

    Args:
        node: The node to add a pin to. Must support dynamic pin addition.

    Returns:
        The PinID of the newly added pin.
    """
948 Записывает в graph значение node.get_outer()
949 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
950 Если not isinstance(bp_editor, unreal.BlueprintGraphEditor)
951   Выбрасывает исключение — raise RuntimeError(f'Could not get graph editor for node: {node}')
952 Записывает в pins_before значение set(p.get_pin_name() for p in node.list_all_pins())
953 Если not bp_editor.add_node_pin(node)
954   Выбрасывает исключение — raise RuntimeError( f'Node "{node.get_node_title()}" does not support adding pins.')
956 Записывает в new_pins значение [p for p in node.list_all_pins() if p.get_pin_name() not in pins_before]
957 Если not new_pins
958   Выбрасывает исключение — raise RuntimeError(f'add_node_pin succeeded but no new pin found on node "{node.get_node_title()}"')
959 Возвращает BlueprintTools._pin_to_id(new_pins[0])
```

<a id="sym-2110569"></a>

## remove_node_pin

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 963 · function

```
None remove_node_pin(node: unreal.EdGraphNode, pin: PinID)
```

AST · строки 963–981

```
964 Операция — """Removes a specific pin from a node that supports dynamic pin removal.

    Works for Switch nodes (removes one case pin), Sequence nodes (removes one Then output),
    commutative binary operators like Add/Multiply (removes one input), Make Array nodes, etc.

    Args:
        node: The node to remove a pin from. Must support dynamic pin removal.
        pin: The PinID of the pin to remove.
    """
973 Записывает в graph значение node.get_outer()
974 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
975 Если not isinstance(bp_editor, unreal.BlueprintGraphEditor)
976   Выбрасывает исключение — raise RuntimeError(f'Could not get graph editor for node: {node}')
977 Записывает в resolved_pin значение BlueprintTools._resolve_pin(pin)
978 Если not bp_editor.remove_node_pin(node, resolved_pin)
979   Выбрасывает исключение — raise RuntimeError( f'Could not remove pin from node "{node.get_node_title()}" -- ' f'node type may not support removal, or minimum pin count reached.')
```

<a id="sym-2110570"></a>

## retarget_node_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 985 · function

```
None retarget_node_class( node: unreal.EdGraphNode, old_class: unreal.Class, new_class: unreal.Class)
```

AST · строки 985–1013

```
989 Операция — """Replaces a node's baked-in class reference from old_class to new_class in place.

    If the node's current class reference matches old_class it is replaced with
    new_class and the node is reconstructed so its pins reflect the new type.
    If the node already references new_class the call is a no-op.

    When a Blueprint is duplicated, nodes in the copied graph retain class references
    pointing to the original Blueprint. Calling this on each node with the original
    and duplicate classes retargets them without manual delete-recreate-rewire cycles.

    Handles cast, function call, event, and multicast delegate nodes. The Blueprint
    must be compiled after all retargeting is complete.

    Args:
        node: The node to retarget.
        old_class: The class currently baked into the node.
        new_class: The replacement class.
    """
1007 Записывает в graph значение node.get_outer()
1008 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1009 Операция — assert isinstance(bp_editor, unreal.BlueprintGraphEditor), 'Could not get graph editor'
1010 Если not bp_editor.retarget_node_class(node, old_class, new_class)
1011   Выбрасывает исключение — raise RuntimeError( f'Could not retarget {type(node).__name__}: node type is unsupported or ' f'does not reference old_class.')
```

<a id="sym-2110571"></a>

## set_node_position

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1017 · function

```
None set_node_position(node: unreal.EdGraphNode, pos: unreal.IntPoint)
```

AST · строки 1017–1026

```
1018 Операция — """Sets a new position for the node.

    Args:
        node: Node to be moved
        pos: New x, y position of the node in the graph
    """
1024 Вызывает node.set_node_pos(pos)
1025 Если node.get_node_pos() != pos
1026   Выбрасывает исключение — raise RuntimeError(f'Failed to set position of node {node} to {pos}.')
```

<a id="sym-2110572"></a>

## arrange_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1030 · function

```
None arrange_nodes(nodes: list[unreal.EdGraphNode])
```

AST · строки 1030–1054

```
1031 Операция — """Arranges a list of nodes in a readable left-to-right layout.

    Organizes nodes into columns based on data/execution flow, with producer nodes to
    the left of the nodes they feed into. Call this after building a graph
    to avoid nodes overlapping. Connections to nodes outside the list are used as anchors
    so the arranged nodes integrate cleanly with the rest of the graph.

    Args:
        nodes: The nodes to arrange.
    """
1041 Если len(nodes) <= 1
1042   Завершает вызов без значения
1043 Записывает в all_nodes значение BlueprintTools.find_nodes(nodes[0].get_outer())
1044 Записывает в input_set значение set(nodes)
1045 Записывает в to_arrange значение {n for n in all_nodes if n in input_set}
1046 Вызывает GraphFormatter( get_out_pins=lambda n: BlueprintTools._list_pins( n, unreal.EdGraphPinDirection.EGPD_OUTPUT), get_connected_pins=lambda pin: pin.list_connected_pins(), get_pin_owner=lambda pin: pin.get_owning_node(), get_node_pos=lambda n: (n.get_node_pos().x, n.get_node_pos().y), set_node_pos=lambda n, x, y: n.set_node_pos(unreal.IntPoint(x, y)), get_node_size=lambda n: (int(n.get_node_size().x), int(n.get_node_size().y)), ).arrange(all_nodes, to_arrange)
```

<a id="sym-2110573"></a>

## connect_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1058 · function

```
None connect_pins(output_pin: PinID, input_pin: PinID)
```

AST · строки 1058–1070

```
1059 Операция — """Makes a connection between source (output) and dest (input) pins.

        Args:
            output_pin: The PinID of the output pin to connect from.
            input_pin: The PinID of the input pin to connect to.
    """
1065 Записывает в out значение BlueprintTools._resolve_pin(output_pin)
1066 Записывает в inp значение BlueprintTools._resolve_pin(input_pin)
1067 Если not out.try_create_connection(inp)
1068   Выбрасывает исключение — raise RuntimeError( f'Could not connect pin {out.get_pin_name()} to {inp.get_pin_name()}. ' f'The pins may be incompatible types.')
```

<a id="sym-2110574"></a>

## break_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1074 · function

```
None break_pins(output_pin: PinID, input_pin: PinID)
```

AST · строки 1074–1087

```
1075 Операция — """Breaks the connection between two pins.

        Args:
            output_pin: The PinID of the output pin to disconnect from.
            input_pin: The PinID of the input pin to disconnect from.
    """
1081 Записывает в out значение BlueprintTools._resolve_pin(output_pin)
1082 Записывает в inp значение BlueprintTools._resolve_pin(input_pin)
1083 Если inp not in out.list_connected_pins()
1084   Выбрасывает исключение — raise RuntimeError( f'Pins {out.get_pin_name()} and {inp.get_pin_name()} are not connected.' )
1087 Вызывает out.break_single_pin_link(inp)
```

<a id="sym-2110575"></a>

## set_pin_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1091 · function

```
None set_pin_value(pin: PinID, value: str)
```

AST · строки 1091–1104

```
1092 Операция — """Sets the value of a Blueprint graph pin.

    Args:
        pin: The PinID of the pin to modify. Must be an input pin that supports default values.
        value: The value to assign as a string. Format depends on the pin's data type:
            - Numeric pins (int/float): "42" or "3.14"
            - Boolean pins: "true" or "false"
            - String/Name/Text pins: "Hello World"
            - Object reference pins: "/Game/Path/To/Asset.Asset"
    """
1102 Записывает в p значение BlueprintTools._resolve_pin(pin)
1103 Если not p.set_pin_value(value)
1104   Выбрасывает исключение — raise RuntimeError(f'Could not set value "{value}" on pin {p.get_pin_name()}.')
```

<a id="sym-2110576"></a>

## get_pin_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1108 · function

```
str get_pin_value(pin: PinID)
```

AST · строки 1108–1117

```
1109 Операция — """Gets the value of a Blueprint graph pin.

    Args:
        pin: The PinID of the pin to read. Must be an input pin that supports default values.

    Returns:
        The value of the pin as a string.
    """
1117 Возвращает BlueprintTools._resolve_pin(pin).get_pin_value()
```

<a id="sym-2110577"></a>

## get_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1121 · function

```
unreal.Class get_parent(blueprint: unreal.Blueprint)
```

AST · строки 1121–1130

```
1122 Операция — """Returns the parent class of a Blueprint.

    Args:
        blueprint: The Blueprint whose parent class to retrieve.

    Returns:
        The parent class of the Blueprint's generated class.
    """
1130 Возвращает blueprint.get_blueprint_parent_class()
```

<a id="sym-2110578"></a>

## set_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1134 · function

```
None set_parent(blueprint: unreal.Blueprint, parent_class: unreal.Class)
```

AST · строки 1134–1146

```
1135 Операция — """Reparents a Blueprint to a new parent class.

    The Blueprint must be recompiled after reparenting.

    Args:
        blueprint: The Blueprint to reparent.
        parent_class: The new parent class. Must be a UObject subclass.
    """
1143 Операция — assert unreal.MathLibrary.class_is_child_of(parent_class, unreal.Object.static_class()), ( f'{parent_class} is not a valid Blueprint parent class.')
1145 Вызывает unreal.BlueprintEditorLibrary.reparent_blueprint(blueprint, parent_class)
1146 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110579"></a>

## add_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1154 · function

```
None add_variable( blueprint: unreal.Blueprint, name: str, type_name: str, graph: unreal.EdGraph | None = None, container_type: ContainerType | None = None)
```

AST · строки 1154–1185

```
1160 Операция — """Adds a member or local variable to a Blueprint.

    Supported type names:
      Primitives: 'bool', 'int', 'float', 'byte', 'string', 'name', 'text'
      Structs:    'Vector', 'Rotator', 'Transform', 'Vector2D', 'LinearColor'

    Args:
        blueprint: The Blueprint to add the variable to.
        name: The variable name.
        type_name: The variable type as a string (see above).
        graph: If provided, adds a local variable to this function graph instead of a
            member variable.
        container_type: Container type for the variable. MAP uses string as the key type.
    """
1174 Записывает в var_type значение BlueprintTools._make_variable_type(type_name)
1175 Записывает в var_type значение BlueprintTools._apply_container(var_type, container_type)
1176 Если graph is not None
1177   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1178   Если not bp_editor.add_local_variable(name, var_type)
1179     Выбрасывает исключение — raise RuntimeError( f'Failed to add local variable "{name}" of type "{type_name}" ' f'to graph "{graph.get_name()}"')
1182 Иначе, если not unreal.BlueprintEditorLibrary.add_member_variable(blueprint, name, var_type)
1183   Выбрасывает исключение — raise RuntimeError( f'Failed to add variable "{name}" of type "{type_name}" to {blueprint}')
1185 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110580"></a>

## add_struct_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1189 · function

```
None add_struct_variable( blueprint: unreal.Blueprint, name: str, struct_type: unreal.ScriptStruct, graph: unreal.EdGraph | None = None, container_type: ContainerType | None = None)
```

AST · строки 1189–1220

```
1195 Операция — """Adds a member or local variable of a struct type to a Blueprint.

    Use this to add variables of any UStruct type, including custom structs and engine
    structs not in the basic list supported by add_variable (e.g. HitResult, GameplayTag).

    Args:
        blueprint: The Blueprint to add the variable to.
        name: The variable name.
        struct_type: The struct type for this variable.
        graph: If provided, adds a local variable to this function graph instead of a
            member variable.
        container_type: Container type for the variable. MAP uses string as the key type.
    """
1208 Если name in BlueprintTools.list_variables(blueprint, graph)
1209   Выбрасывает исключение — raise RuntimeError(f'Variable "{name}" already exists.')
1210 Записывает в var_type значение unreal.BlueprintEditorLibrary.get_struct_type(struct_type)
1211 Записывает в var_type значение BlueprintTools._apply_container(var_type, container_type)
1212 Если graph is not None
1213   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1214   Если not bp_editor.add_local_variable(name, var_type)
1215     Выбрасывает исключение — raise RuntimeError( f'Failed to add local struct variable "{name}" to graph "{graph.get_name()}".')
1217 Иначе, если not unreal.BlueprintEditorLibrary.add_member_variable(blueprint, name, var_type)
1218   Выбрасывает исключение — raise RuntimeError( f'Failed to add struct variable "{name}" to {blueprint}.')
1220 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110581"></a>

## add_object_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1224 · function

```
None add_object_variable( blueprint: unreal.Blueprint, name: str, object_class: unreal.Class, graph: unreal.EdGraph | None = None, container_type: ContainerType | None = None)
```

AST · строки 1224–1251

```
1230 Операция — """Adds a member or local variable that holds an object reference to a Blueprint.

    Args:
        blueprint: The Blueprint to add the variable to.
        name: The variable name.
        object_class: The class of object this variable will reference.
        graph: If provided, adds a local variable to this function graph instead of a
            member variable.
        container_type: Container type for the variable. MAP uses string as the key type.
    """
1240 Записывает в var_type значение unreal.BlueprintEditorLibrary.get_object_reference_type(object_class)
1241 Записывает в var_type значение BlueprintTools._apply_container(var_type, container_type)
1242 Если graph is not None
1243   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1244   Если not bp_editor.add_local_variable(name, var_type)
1245     Выбрасывает исключение — raise RuntimeError( f'Failed to add local object variable "{name}" to graph "{graph}".')
1247 Иначе
1248   Если not unreal.BlueprintEditorLibrary.add_member_variable(blueprint, name, var_type)
1249     Выбрасывает исключение — raise RuntimeError( f'Failed to add object variable "{name}" to {blueprint}.')
1251 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110582"></a>

## list_variables

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1255 · function

```
list[str] list_variables( blueprint: unreal.Blueprint, graph: unreal.EdGraph | None = None)
```

AST · строки 1255–1270

```
1257 Операция — """Lists member or local variables defined on a Blueprint.

    Args:
        blueprint: The Blueprint to list variables for.
        graph: If provided, lists local variables in this function graph instead of
            member variables.

    Returns:
        A list of variable names.
    """
1267 Если graph is not None
1268   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1269   Возвращает list(bp_editor.list_local_variable_names())
1270 Возвращает list(unreal.BlueprintEditorLibrary.list_member_variable_names(blueprint, False))
```

<a id="sym-2110583"></a>

## set_variable_instance_editable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1274 · function

```
None set_variable_instance_editable( blueprint: unreal.Blueprint, variable_name: str, instance_editable: bool)
```

AST · строки 1274–1286

```
1276 Операция — """Sets whether a member variable is editable per-instance on actors placed in the level.

    Args:
        blueprint: The Blueprint containing the variable.
        variable_name: The name of the member variable to modify.
        instance_editable: True to make the variable editable on instances, False to hide it.
    """
1283 Если variable_name not in BlueprintTools.list_variables(blueprint)
1284   Выбрасывает исключение — raise RuntimeError(f'Variable "{variable_name}" not found in {blueprint}.')
1285 Вызывает unreal.BlueprintEditorLibrary.set_blueprint_variable_instance_editable( blueprint, unreal.Name(variable_name), instance_editable)
```

<a id="sym-2110584"></a>

## get_variable_replication

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1290 · function

```
unreal.BlueprintVariableReplication get_variable_replication( blueprint: unreal.Blueprint, variable_name: str)
```

AST · строки 1290–1305

```
1293 Операция — """Gets the replication mode of a Blueprint member variable.

    Args:
        blueprint: The Blueprint containing the variable.
        variable_name: The name of the member variable to query.

    Returns:
        The replication mode (NONE, REPLICATED, or REP_NOTIFY).
    """
1302 Если variable_name not in BlueprintTools.list_variables(blueprint)
1303   Выбрасывает исключение — raise RuntimeError(f'Variable "{variable_name}" not found in {blueprint}.')
1304 Возвращает unreal.BlueprintEditorLibrary.get_blueprint_variable_replication( blueprint, unreal.Name(variable_name))
```

<a id="sym-2110585"></a>

## set_variable_replication

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1309 · function

```
None set_variable_replication( blueprint: unreal.Blueprint, variable_name: str, replication: unreal.BlueprintVariableReplication)
```

AST · строки 1309–1328

```
1313 Операция — """Sets the replication mode on a Blueprint member variable.

    RepNotify will automatically create an OnRep_ function on the Blueprint if one does not
    already exist.

    Args:
        blueprint: The Blueprint containing the variable.
        variable_name: The name of the member variable to modify.
        replication: Replication mode (NONE, REPLICATED, or REP_NOTIFY).
    """
1323 Если variable_name not in BlueprintTools.list_variables(blueprint)
1324   Выбрасывает исключение — raise RuntimeError(f'Variable "{variable_name}" not found in {blueprint}.')
1325 Вызывает unreal.BlueprintEditorLibrary.set_blueprint_variable_replication( blueprint, unreal.Name(variable_name), replication)
1327 Если replication == unreal.BlueprintVariableReplication.REP_NOTIFY
1328   Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110586"></a>

## get_variable_category

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1332 · function

```
str get_variable_category(blueprint: unreal.Blueprint, variable_name: str)
```

AST · строки 1332–1349

```
1333 Операция — """Gets the user-defined category of a Blueprint member variable.

    Categories group variables in the My Blueprint panel. Variables with no
    explicit category default to the Blueprint's name in the UI.

    Args:
        blueprint: The Blueprint containing the variable.
        variable_name: The name of the member variable to query.

    Returns:
        The category as a string. Empty string if the variable has no custom
        category override.
    """
1346 Если variable_name not in BlueprintTools.list_variables(blueprint)
1347   Выбрасывает исключение — raise RuntimeError(f'Variable "{variable_name}" not found in {blueprint}.')
1348 Возвращает str(unreal.BlueprintEditorLibrary.get_blueprint_variable_category( blueprint, unreal.Name(variable_name)))
```

<a id="sym-2110587"></a>

## set_variable_category

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1353 · function

```
None set_variable_category( blueprint: unreal.Blueprint, variable_name: str, category: str)
```

AST · строки 1353–1368

```
1355 Операция — """Sets the user-defined category on a Blueprint member variable.

    Categories group variables in the My Blueprint panel. Pass an empty string
    to reset to the default (the Blueprint's name).

    Args:
        blueprint: The Blueprint containing the variable.
        variable_name: The name of the member variable to modify.
        category: The new category text.
    """
1365 Если variable_name not in BlueprintTools.list_variables(blueprint)
1366   Выбрасывает исключение — raise RuntimeError(f'Variable "{variable_name}" not found in {blueprint}.')
1367 Вызывает unreal.BlueprintEditorLibrary.set_blueprint_variable_category( blueprint, unreal.Name(variable_name), unreal.Text(category))
```

<a id="sym-2110588"></a>

## remove_variable

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1372 · function

```
None remove_variable( blueprint: unreal.Blueprint, name: str, graph: unreal.EdGraph | None = None)
```

AST · строки 1372–1395

```
1374 Операция — """Removes a member or local variable from a Blueprint.

    Args:
        blueprint: The Blueprint to remove the variable from.
        name: The name of the variable to remove.
        graph: If provided, removes a local variable from this function graph instead of a
            member variable.
    """
1382 Если graph is not None
1383   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1384   Если not bp_editor.remove_local_variable(name)
1385     Выбрасывает исключение — raise RuntimeError(f'Local variable "{name}" not found in {graph}.')
1386   Вызывает _BlueprintCache.invalidate(blueprint)
1387   Завершает вызов без значения
1388 Записывает в event_graph значение unreal.BlueprintEditorLibrary.find_event_graph(blueprint)
1389 Если not event_graph
1390   Выбрасывает исключение — raise ValueError( f'Could not find a graph in "{blueprint}" to remove the variable from.')
1392 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(event_graph)
1393 Если not bp_editor.remove_member_variable(name)
1394   Выбрасывает исключение — raise RuntimeError(f'Member variable "{name}" not found in {blueprint}.')
1395 Вызывает _BlueprintCache.invalidate(blueprint)
```

<a id="sym-2110589"></a>

## add_event_dispatcher

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1403 · function

```
unreal.EdGraph add_event_dispatcher(blueprint: unreal.Blueprint, name: str)
```

AST · строки 1403–1419

```
1404 Операция — """Adds an event dispatcher to a Blueprint.

    Args:
        blueprint: The Blueprint to add the dispatcher to.
        name: The name of the new event dispatcher.

    Returns:
        The event dispatcher graph.
    """
1413 Если not unreal.BlueprintEditorLibrary.add_event_dispatcher(blueprint, unreal.Name(name))
1414   Выбрасывает исключение — raise RuntimeError(f'Failed to add event dispatcher "{name}" to {blueprint}. ' f'It may already exist.')
1416 Вызывает _BlueprintCache.invalidate(blueprint)
1417 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor_by_name(blueprint, unreal.Name(name))
1418 Операция — assert bp_editor, f'Dispatcher "{name}" was created but its signature graph could not be found.'
1419 Возвращает bp_editor.get_graph()
```

<a id="sym-2110590"></a>

## list_event_dispatchers

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1423 · function

```
list[unreal.EdGraph] list_event_dispatchers(blueprint: unreal.Blueprint)
```

AST · строки 1423–1436

```
1424 Операция — """Lists all event dispatchers defined on a Blueprint.

    Args:
        blueprint: The Blueprint to list event dispatchers for.

    Returns:
        A list of event dispatcher graphs, one per dispatcher.
    """
1432 Записывает в names значение unreal.BlueprintEditorLibrary.list_event_dispatchers(blueprint)
1433 Возвращает [ unreal.BlueprintGraphEditor.get_graph_editor_by_name(blueprint, n).get_graph() for n in names ]
```

<a id="sym-2110591"></a>

## get_graph_dsl_docs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1440 · function

```
str get_graph_dsl_docs()
```

AST · строки 1440–1450

```
1441 Операция — """Returns the full syntax reference for write_graph_dsl.

    Call this before using write_graph_dsl for the first time.
    """
1445 Возвращает ( blueprint_dsl.USAGE + '\nBefore writing a graph:' + '\n * Use find_node_types() to discover the relevant node type_ids.' + '\n * Use get_node_type_pins() to discover the exact pin names for a node type_id.' )
```

<a id="sym-2110592"></a>

## write_graph_dsl

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1454 · function

```
None write_graph_dsl(graph: unreal.EdGraph, code: str)
```

AST · строки 1454–1477

```
1455 Операция — """Populates a Blueprint graph with nodes from a DSL script and compiles the Blueprint.

    Call get_graph_dsl_docs() for the full syntax reference and examples.

    Args:
        graph: The graph to populate with nodes.
        code: The S-expression DSL script to convert into Blueprint nodes.
    """
1463 В контексте — with toolset_registry.tool_raising_exceptions()
1464   Вызывает blueprint_dsl.Transpiler( graph, BlueprintTools.create_node, BlueprintTools.connect_pins, BlueprintTools._get_node_info, BlueprintTools.set_pin_value, lambda g: BlueprintTools.find_nodes(g), delete_node_fn=BlueprintTools.delete_node, find_node_types_fn=lambda f: BlueprintTools.find_node_types(graph, f), ).transpile(code)
1475 Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
1476 Если blueprint
1477   Вызывает BlueprintTools.compile_blueprint(blueprint)
```

<a id="sym-2110593"></a>

## read_graph_dsl

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1481 · function

```
str read_graph_dsl(graph: unreal.EdGraph)
```

AST · строки 1481–1502

```
1482 Операция — """Reads a Blueprint graph and returns a DSL script.

    The returned code uses the same syntax that write_graph_dsl accepts and can
    be edited and passed back to write_graph_dsl to modify the graph.
    Call get_graph_dsl_docs() for the full syntax reference.

    Args:
        graph: The graph to read.

    Returns:
        An S-expression DSL script representing the graph's logic.
    """
1494 Записывает в decompiler значение blueprint_dsl.Decompiler( graph, BlueprintTools._get_node_info, lambda g: BlueprintTools.find_nodes(g), get_node_type_pins_fn=BlueprintTools.get_node_type_pins, find_node_types_fn=BlueprintTools.find_node_types, )
1501 В контексте — with toolset_registry.tool_raising_exceptions()
1502   Возвращает decompiler.decompile()
```

<a id="sym-2110594"></a>

## _ensure_delegate_connected

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1505 · function

```
None _ensure_delegate_connected(node: unreal.EdGraphNode)
```

AST · строки 1505–1511

```
1506 Операция — """Raises RuntimeError if the node's OutputDelegate pin is not connected."""
1507 Записывает в output_pins значение BlueprintTools._list_pins(node, unreal.EdGraphPinDirection.EGPD_OUTPUT)
1508 Записывает в delegate_pin значение next((p for p in output_pins if p.get_pin_name() == 'OutputDelegate'), None)
1509 Если not delegate_pin or not delegate_pin.list_connected_pins()
1510   Выбрасывает исключение — raise RuntimeError( 'Connect the OutputDelegate pin to a delegate input pin first.')
```

<a id="sym-2110595"></a>

## _is_dispatcher_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1514 · function

```
bool _is_dispatcher_graph(graph: unreal.EdGraph)
```

AST · строки 1514–1520

```
1515 Операция — """Returns True if graph is an event dispatcher graph."""
1516 Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
1517 Если not blueprint
1518   Возвращает False
1519 Записывает в dispatcher_names значение [str(n) for n in unreal.BlueprintEditorLibrary.list_event_dispatchers(blueprint)]
1520 Возвращает graph.get_name() in dispatcher_names
```

<a id="sym-2110596"></a>

## _assert_dispatcher_input_only

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1523 · function

```
None _assert_dispatcher_input_only(graph: unreal.EdGraph, input_param: bool)
```

AST · строки 1523–1526

```
1524 Если not input_param
1525   Выбрасывает исключение — raise RuntimeError( f'Event dispatcher "{graph.get_name()}" only supports input parameters.')
```

<a id="sym-2110597"></a>

## _add_dispatcher_param

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1529 · function

```
PinID _add_dispatcher_param( graph: unreal.EdGraph, param_name: str, pin_type: unreal.EdGraphPinType)
```

AST · строки 1529–1547

```
1533 Операция — """Adds a parameter to an event dispatcher graph and returns its PinID."""
1534 Записывает в blueprint значение unreal.Blueprint.cast(graph.get_outer())
1535 Записывает в dispatcher_name значение graph.get_name()
1536 Если not unreal.BlueprintEditorLibrary.add_event_dispatcher_parameter( blueprint, unreal.Name(dispatcher_name), unreal.Name(param_name), pin_type)
1538   Выбрасывает исключение — raise RuntimeError( f'Failed to add parameter "{param_name}" to dispatcher "{dispatcher_name}".')
1540 Вызывает _BlueprintCache.invalidate(blueprint)
1541 Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(graph)
1542 Записывает в nodes значение bp_editor.list_all_nodes()
1543 Записывает в pins значение BlueprintTools._list_pins(nodes[0], unreal.EdGraphPinDirection.EGPD_OUTPUT)
1544 Записывает в pin значение next((p for p in pins if p.get_pin_name() == param_name), None)
1545 Если pin is None
1546   Выбрасывает исключение — raise RuntimeError(f'Could not find newly added pin "{param_name}".')
1547 Возвращает BlueprintTools._pin_to_id(pin)
```

<a id="sym-2110598"></a>

## _apply_container

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1550 · function

```
unreal.EdGraphPinType _apply_container( pin_type: unreal.EdGraphPinType, container_type: 'ContainerType | None')
```

AST · строки 1550–1560

```
1553 Если container_type == ContainerType.ARRAY
1554   Возвращает unreal.BlueprintEditorLibrary.get_array_type(pin_type)
1555 Если container_type == ContainerType.SET
1556   Возвращает unreal.BlueprintEditorLibrary.get_set_type(pin_type)
1557 Если container_type == ContainerType.MAP
1558   Записывает в key_type значение unreal.BlueprintEditorLibrary.get_basic_type_by_name('string')
1559   Возвращает unreal.BlueprintEditorLibrary.get_map_type(key_type, pin_type)
1560 Возвращает pin_type
```

<a id="sym-2110599"></a>

## _make_variable_type

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint.py, строка 1563 · function

```
unreal.EdGraphPinType _make_variable_type(type_name: str)
```

AST · строки 1563–1585

```
1564 Операция — """Converts a type name string to an EdGraphPinType for use in add_variable."""
1565 Записывает в normalized значение type_name.lower()
1566 Если normalized == 'float'
1567   Записывает в normalized значение 'real'
1569 Записывает в basic_types значение {'bool', 'int', 'byte', 'real', 'name', 'string', 'text'}
1570 Если normalized in basic_types
1571   Возвращает unreal.BlueprintEditorLibrary.get_basic_type_by_name(normalized)
1573 Записывает в struct_map значение { 'vector': unreal.Vector.static_struct(), 'rotator': unreal.Rotator.static_struct(), 'transform': unreal.Transform.static_struct(), 'vector2d': unreal.Vector2D.static_struct(), 'linearcolor': unreal.LinearColor.static_struct(), }
1580 Если normalized in struct_map
1581   Возвращает unreal.BlueprintEditorLibrary.get_struct_type(struct_map[normalized])
1583 Выбрасывает исключение — raise ValueError( f'Unknown type "{type_name}". Supported: bool, int, float, byte, name, string, ' f'text, Vector, Rotator, Transform, Vector2D, LinearColor.')
```

<a id="sym-2110600"></a>

## _source_line

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 260 · function

```
tuple[int,str] _source_line(text: str, pos: int)
```

AST · строки 260–267

```
261 Операция — """Return the 1-based line number and line text containing character *pos*."""
262 Записывает в before значение text[:pos]
263 Записывает в line_num значение before.count('\n') + 1
264 Записывает в line_start значение before.rfind('\n') + 1
265 Записывает в line_end значение text.find('\n', pos)
266 Записывает в line_text значение text[line_start:line_end if line_end != -1 else len(text)]
267 Возвращает line_num, line_text
```

<a id="sym-2110601"></a>

## _format_form

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 270 · function

```
str _format_form(form)
```

AST · строки 270–280

```
271 Операция — """Render a parsed form as a compact DSL string for error messages."""
272 Если isinstance(form, list)
273   Записывает в s значение '(' + ' '.join(_format_form(x) for x in form) + ')'
274 Иначе, если isinstance(form, bool)
275   Записывает в s значение 'true' if form else 'false'
276 Иначе, если isinstance(form, str) and not isinstance(form, Symbol)
277   Записывает в s значение f'"{form}"'
278 Иначе
279   Записывает в s значение str(form)
280 Возвращает s if len(s) <= 80 else s[:77] + '...'
```

<a id="sym-2110602"></a>

## tokenize

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 283 · function

```
list tokenize(text: str)
```

AST · строки 283–361

```
284 Операция — """Split *text* into a flat list of atoms and paren Symbols."""
285 Записывает в tokens значение []
286 Записывает в i значение 0
287 Записывает в n значение len(text)
288 Цикл с условием — while i < n
289   Записывает в c значение text[i]
290   Если c == ';'
291     Цикл с условием — while i < n and text[i] != '\n'
292       Обновляет i операцией += с 1
293   Иначе, если c in '()'
294     Вызывает tokens.append(Symbol(c))
295     Обновляет i операцией += с 1
296   Иначе, если c == '"'
297     Записывает в j значение i + 1
298     Цикл с условием — while j < n and text[j] != '"'
299       Если text[j] == '\\'
300         Обновляет j операцией += с 1
301       Обновляет j операцией += с 1
302     Если j >= n
303       Записывает в line_num, line_text значение _source_line(text, i)
304       Выбрасывает исключение — raise RuntimeError( f'Line {line_num}: unterminated string literal\n  {line_text}')
306     Вызывает tokens.append(text[i + 1:j].replace('\\"', '"').replace('\\\\', '\\'))
307     Записывает в i значение j + 1
308   Иначе, если c in ' \t\n\r'
309     Обновляет i операцией += с 1
310   Иначе
311     Записывает в j значение i
312     Цикл с условием — while j < n
313       Записывает в c2 значение text[j]
314       Если c2 in ' \t\n\r;"'
315         Выходит из ближайшего цикла или switch — break
316       Если c2 == ')'
317         Выходит из ближайшего цикла или switch — break
318       Если c2 == '('
320         Записывает в depth значение 0
321         Цикл с условием — while j < n
322           Если text[j] == '('
323             Обновляет depth операцией += с 1
324           Иначе, если text[j] == ')'
325             Обновляет depth операцией -= с 1
326             Если depth == 0
327               Обновляет j операцией += с 1
328               Выходит из ближайшего цикла или switch — break
329           Обновляет j операцией += с 1
330         Выходит из ближайшего цикла или switch — break
331       Обновляет j операцией += с 1
332     Записывает в atom значение text[i:j]
333     Записывает в i значение j
336     Если atom == ':' and i < n and text[i] == '"'
337       Записывает в k значение i + 1
338       Цикл с условием — while k < n and text[k] != '"'
339         Если text[k] == '\\'
340           Обновляет k операцией += с 1
341         Обновляет k операцией += с 1
342       Если k >= n
343         Записывает в line_num, line_text значение _source_line(text, i)
344         Выбрасывает исключение — raise RuntimeError( f'Line {line_num}: unterminated string in quoted keyword\n  {line_text}')
346       Вызывает tokens.append(Symbol(':' + text[i + 1:k].replace('\\"', '"').replace('\\\\', '\\')))
347       Записывает в i значение k + 1
348       Переходит к следующей итерации — continue
349     Если atom.lower() == 'true'
350       Вызывает tokens.append(True)
351     Иначе, если atom.lower() == 'false'
352       Вызывает tokens.append(False)
353     Иначе
354       Защищённый блок — try
355         Вызывает tokens.append(int(atom))
356         Обработчик исключения — except ValueError
357           Защищённый блок — try
358             Вызывает tokens.append(float(atom))
359             Обработчик исключения — except ValueError
360               Вызывает tokens.append(Symbol(atom))
361 Возвращает tokens
```

<a id="sym-2110603"></a>

## parse

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 364 · function

```
list parse(text: str)
```

AST · строки 364–391

```
365 Операция — """Parse *text* and return a list of top-level S-expression forms."""
366 Записывает в tokens значение tokenize(text)
367 Записывает в pos значение 0
369 Вложенное определение — def read_form():
388 Записывает в forms значение []
389 Цикл с условием — while pos < len(tokens)
390   Вызывает forms.append(read_form())
391 Возвращает forms
```

<a id="sym-2110604"></a>

## parse::read_form

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 369 · function

```
parse::read_form()
```

AST · строки 369–386

```
370 Операция — nonlocal pos
371 Если pos >= len(tokens)
372   Выбрасывает исключение — raise RuntimeError('Unexpected end of input')
373 Записывает в tok значение tokens[pos]
374 Если isinstance(tok, Symbol) and tok == ')'
375   Выбрасывает исключение — raise RuntimeError('Unexpected )')
376 Если isinstance(tok, Symbol) and tok == '('
377   Обновляет pos операцией += с 1
378   Записывает в items значение []
379   Цикл с условием — while pos < len(tokens)
380     Если isinstance(tokens[pos], Symbol) and tokens[pos] == ')'
381       Обновляет pos операцией += с 1
382       Возвращает items
383     Вызывает items.append(read_form())
384   Выбрасывает исключение — raise RuntimeError('Unclosed parenthesis')
385 Обновляет pos операцией += с 1
386 Возвращает tok
```

<a id="sym-2110605"></a>

## _format_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 398 · function

```
str _format_literal(val: bool | int | float | str)
```

AST · строки 398–404

```
399 Операция — """Convert a parsed literal to the string Blueprint uses for pin default values."""
400 Если isinstance(val, bool)
401   Возвращает 'true' if val else 'false'
402 Если isinstance(val, str) and not isinstance(val, Symbol)
403   Возвращает val
404 Возвращает str(val)
```

<a id="sym-2110606"></a>

## _format_pin_default

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 407 · function

```
str _format_pin_default(value: str, type_id: str)
```

AST · строки 407–428

```
408 Операция — """Format a pin's stored default value string as DSL source text."""
409 Записывает в type_lower значение type_id.lower()
410 Если type_lower in ('bool', 'boolean')
411   Возвращает 'true' if value.lower() == 'true' else 'false'
412 Если any(type_lower.startswith(t) for t in ('string', 'text', 'name'))
413   Записывает в escaped значение value.replace('"', '\\"')
414   Возвращает f'"{escaped}"'
415 Если not value
416   Возвращает '0'
417 Защищённый блок — try
418   Вызывает int(value)
419   Возвращает value
420   Обработчик исключения — except ValueError
421     Операция — pass
422 Защищённый блок — try
423   Вызывает float(value)
424   Возвращает value
425   Обработчик исключения — except ValueError
426     Операция — pass
427 Записывает в escaped значение value.replace('\\', '\\\\').replace('"', '\\"')
428 Возвращает f'"{escaped}"'
```

<a id="sym-2110607"></a>

## _format_pin_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 431 · function

```
str _format_pin_name(name: str)
```

AST · строки 431–435

```
432 Операция — """Return a tokenizer-safe keyword name — quoted if it contains whitespace or special chars."""
433 Если any(c in name for c in ' \t\n\r;"()')
434   Возвращает '"' + name.replace('\\', '\\\\').replace('"', '\\"') + '"'
435 Возвращает name
```

<a id="sym-2110608"></a>

## _invert_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 438 · function

```
str _invert_expr(expr: str)
```

AST · строки 438–442

```
439 Операция — """Invert a DSL boolean expression string: strips outer (not ...) or wraps in one."""
440 Если expr.startswith('(not ') and expr.endswith(')')
441   Возвращает expr[5:-1]
442 Возвращает f'(not {expr})'
```

<a id="sym-2110609"></a>

## _increment_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 445 · function

```
str _increment_expr(expr: str)
```

AST · строки 445–450

```
446 Операция — """Convert inclusive Blueprint LastIndex to exclusive Python/DSL stop value."""
447 Защищённый блок — try
448   Возвращает str(int(expr) + 1)
449   Обработчик исключения — except ValueError
450     Возвращает f'(+ {expr} 1)'
```

<a id="sym-2110610"></a>

## _data_ins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 596 · function

```
list[PinInfo] _data_ins(ni: NodeInfo)
```

AST · строки 596–598

```
597 Операция — """Return the non-exec input pins of *ni*."""
598 Возвращает [p for p in ni.input_pins if p.type_id != EXEC_TYPE]
```

<a id="sym-2110611"></a>

## _strip_implicit_self

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 601 · function

```
list[PinInfo] _strip_implicit_self(ins: list[PinInfo])
```

AST · строки 601–611

```
602 Операция — """Remove the leading 'self' pin when it is unconnected and empty.

    Blueprint function-call nodes expose an implicit self/target pin as their
    first data input. When the call is on the owner object (the default), this
    pin has no connection and an empty value. Emitting it would produce a
    spurious '0' arg in the DSL, which breaks round-trips.
    """
609 Если ins and ins[0].name.lower() == 'self' and not ins[0].connected_pins and ins[0].value == ''
610   Возвращает ins[1:]
611 Возвращает ins
```

<a id="sym-2110612"></a>

## _data_outs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 614 · function

```
list[PinInfo] _data_outs(ni: NodeInfo)
```

AST · строки 614–616

```
615 Операция — """Return the non-exec, non-delegate output pins of *ni*."""
616 Возвращает [p for p in ni.output_pins if p.type_id != EXEC_TYPE and p.name != 'OutputDelegate']
```

<a id="sym-2110613"></a>

## _uses_symbol

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 619 · function

```
bool _uses_symbol(forms: list, name: str)
```

AST · строки 619–626

```
620 Операция — """Return True if Symbol *name* appears anywhere in the parsed form tree."""
621 Цикл — for item in forms
622   Если isinstance(item, Symbol) and str(item) == name
623     Возвращает True
624   Если isinstance(item, list) and _uses_symbol(item, name)
625     Возвращает True
626 Возвращает False
```

<a id="sym-2110614"></a>

## _follow_reroutes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 629 · function

```
_follow_reroutes(src_node, src_ni, src_pid, get_node_info_fn, *, raise_on_cycle: bool = True)
```

AST · строки 629–652

```
631 Операция — """Follow reroute (knot) node chains from (src_node, src_ni, src_pid).

    Returns (node, ni, pid, halted) where halted=True means traversal stopped at a
    dead-end reroute (no connected input). Raises RuntimeError on cycle when
    raise_on_cycle=True; returns (node, ni, pid, True) when raise_on_cycle=False.
    """
637 Обновляет visited операцией : set[str] = с set()
638 Цикл с условием — while src_ni.type_id == _REROUTE_NODE
639   Записывает в path значение src_node.get_path_name()
640   Если path in visited
641     Если raise_on_cycle
642       Выбрасывает исключение — raise RuntimeError( 'Cycle detected in reroute (knot) nodes — graph is malformed.')
644     Возвращает src_node, src_ni, src_pid, True
645   Вызывает visited.add(path)
646   Записывает в ins значение _data_ins(src_ni)
647   Если not ins or not ins[0].connected_pins
648     Возвращает src_node, src_ni, src_pid, True
649   Записывает в src_pid значение ins[0].connected_pins[0]
650   Записывает в src_node значение src_pid.node
651   Записывает в src_ni значение get_node_info_fn(src_node)
652 Возвращает src_node, src_ni, src_pid, False
```

<a id="sym-2110615"></a>

## _sanitize_pin_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 655 · function

```
str _sanitize_pin_name(name: str, default: str = 'tmp')
```

AST · строки 655–657

```
656 Операция — """Normalize a pin name to a lowercase identifier safe for use as a DSL variable."""
657 Возвращает re.sub(r'[^A-Za-z0-9]', '_', name).strip('_').lower() or default
```

<a id="sym-2110616"></a>

## _select_pins

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 660 · function

```
tuple[PinInfo|None,list[PinInfo]] _select_pins(ins: list[PinInfo])
```

AST · строки 660–665

```
661 Операция — """Return (condition_pin, value_pins) from a Select node's data input pins."""
662 Записывает в cond_pin значение next( (p for p in ins if p.name.lower() in ('condition', 'bpicka', 'option', 'index')), None)
665 Возвращает cond_pin, [p for p in ins if p is not cond_pin]
```

<a id="sym-2110617"></a>

## _contains_break

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 668 · function

```
bool _contains_break(forms: list)
```

AST · строки 668–680

```
669 Операция — """Return True if *forms* contains a (break) at any depth, not crossing loop boundaries."""
670 Цикл — for item in forms
671   Если not isinstance(item, list) or not item
672     Переходит к следующей итерации — continue
673   Записывает в head значение item[0]
674   Если isinstance(head, Symbol) and head == Symbol('break')
675     Возвращает True
676   Если isinstance(head, Symbol) and head in (Symbol('for'), Symbol('while'))
677     Переходит к следующей итерации — continue
678   Если _contains_break(item)
679     Возвращает True
680 Возвращает False
```

<a id="sym-2110618"></a>

## _merge_branch_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 683 · function

```
list _merge_branch_exec(then_ctx, then_out, else_ctx)
```

AST · строки 683–687

```
684 Операция — """Collect post-branch pending exec pins from both sides of a Branch node."""
685 Записывает в pending значение list(then_ctx.pending_exec if then_ctx else ([then_out] if then_out else []))
686 Обновляет pending операцией += с list(else_ctx.pending_exec)
687 Возвращает pending
```

<a id="sym-2110619"></a>

## _clean_error

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 690 · function

```
str _clean_error(msg: str)
```

AST · строки 690–703

```
691 Операция — """Strip Python traceback boilerplate from a ufunction-wrapped exception message.

    When a @tool_call callback raises inside tool_raising_exceptions(), ufunction
    formats the exception as a full Python traceback string.  Extract just the
    final exception line(s) so DSL errors stay readable.
    """
697 Если '\n  File "' not in msg
698   Возвращает msg
699 Записывает в lines значение msg.splitlines()
700 Цикл — for i in range(len(lines) - 1, 0, -1)
701   Если lines[i] and not lines[i].startswith(' ')
702     Возвращает '\n'.join(lines[i:])
703 Возвращает msg
```

<a id="sym-2110620"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 727 · function

```
None __init__(self, graph: unreal.EdGraph, get_nodes_fn: Callable, get_node_info_fn: Callable)
```

AST · строки 727–743

```
728 Обновляет self.pre_existing_paths операцией : set[str] = с set()
729 Обновляет self.exec_connections операцией : list[_ExecConnection] = с []
730 Цикл — for node in get_nodes_fn(graph)
731   Записывает в path значение node.get_path_name()
732   Вызывает self.pre_existing_paths.add(path)
733   Записывает в ni значение get_node_info_fn(node)
734   Цикл — for pin in ni.output_pins
735     Если pin.type_id == EXEC_TYPE and pin.connected_pins
736       Вызывает self.exec_connections.append(_ExecConnection( src_node_path=path, src_pin_name=pin.name, targets=[ _StablePinRef(c.node.get_path_name(), c.index_id, True) for c in pin.connected_pins ], ))
```

<a id="sym-2110621"></a>

## rollback

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 745 · function

```
None rollback(self, graph: unreal.EdGraph, get_nodes_fn: Callable, get_node_info_fn: Callable, delete_node_fn: Callable, connect_pins_fn: Callable)
```

AST · строки 745–767

```
747 Цикл — for node in get_nodes_fn(graph)
748   Если node.get_path_name() not in self.pre_existing_paths
749     Вызывает delete_node_fn(node)
750 Записывает в path_to_node значение {n.get_path_name(): n for n in get_nodes_fn(graph)}
751 Цикл — for conn in self.exec_connections
752   Записывает в src_node значение path_to_node.get(conn.src_node_path)
753   Если not src_node
754     Переходит к следующей итерации — continue
755   Записывает в src_ni значение get_node_info_fn(src_node)
756   Записывает в src_pin значение next((p for p in src_ni.output_pins if p.name == conn.src_pin_name), None)
757   Если not src_pin
758     Переходит к следующей итерации — continue
759   Цикл — for target in conn.targets
760     Записывает в tgt_node значение path_to_node.get(target.node_path)
761     Если not tgt_node
762       Переходит к следующей итерации — continue
763     Записывает в tgt_ni значение get_node_info_fn(tgt_node)
764     Записывает в tgt_pins значение tgt_ni.input_pins if target.is_input else tgt_ni.output_pins
765     Записывает в tgt_pin значение next((p.pin_id for p in tgt_pins if p.pin_id.index_id == target.index_id), None)
766     Если tgt_pin
767       Вызывает connect_pins_fn(src_pin.pin_id, tgt_pin)
```

<a id="sym-2110622"></a>

## delete_stale

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 769 · function

```
None delete_stale(self, graph: unreal.EdGraph, get_nodes_fn: Callable, get_node_info_fn: Callable, delete_node_fn: Callable)
```

AST · строки 769–822

```
771 Операция — """Delete pre-existing nodes that are no longer reachable from any exec root.

    Algorithm: BFS from every exec-root node (nodes with exec outputs but no exec inputs),
    marking all reachable nodes as live. Pre-existing nodes not visited are stale and removed.
    The new_root_type_ids filter excludes old entry nodes whose type was just re-created by
    this transpile call — we never want to delete the node we just populated.
    """
778 Обновляет type_id_by_path операцией : dict[str, str] = с {}
779 Обновляет is_root_by_path операцией : dict[str, bool] = с {}
780 Обновляет neighbors_by_path операцией : dict[str, list[str]] = с {}
781 Цикл — for node in get_nodes_fn(graph)
782   Записывает в path значение node.get_path_name()
783   Записывает в ni значение get_node_info_fn(node)
784   Записывает в type_id_by_path[path] значение ni.type_id
785   Записывает в is_root_by_path[path] значение ( any(p.type_id == EXEC_TYPE for p in ni.output_pins) and not any(p.type_id == EXEC_TYPE for p in ni.input_pins) )
789   Записывает в neighbors_by_path[path] значение [ c.node.get_path_name() for pin in list(ni.input_pins) + list(ni.output_pins) for c in pin.connected_pins ]
795 Записывает в new_root_type_ids значение { type_id_by_path[p] for p, is_root in is_root_by_path.items() if is_root and p not in self.pre_existing_paths }
801 Записывает в root_paths значение [ p for p, is_root in is_root_by_path.items() if is_root and not (p in self.pre_existing_paths and type_id_by_path[p] in new_root_type_ids) ]
806 Обновляет visited операцией : set[str] = с set()
807 Записывает в queue значение list(root_paths)
808 Цикл с условием — while queue
809   Записывает в path значение queue.pop()
810   Если path in visited
811     Переходит к следующей итерации — continue
812   Вызывает visited.add(path)
813   Вызывает queue.extend(neighbors_by_path[path])
815 Записывает в stale_paths значение { p for p in self.pre_existing_paths if p not in visited and p in type_id_by_path }
820 Цикл — for node in get_nodes_fn(graph)
821   Если node.get_path_name() in stale_paths
822     Вызывает delete_node_fn(node)
```

<a id="sym-2110623"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 838 · function

```
None __init__( self, graph: unreal.EdGraph, create_node_fn: Callable, connect_pins_fn: Callable, get_node_info_fn: Callable, set_pin_value_fn: Callable, get_nodes_fn: Callable, *, delete_node_fn: Callable | None = None, find_node_types_fn: Callable | None = None)
```

AST · строки 838–857

```
849 Операция — """Initialize with graph callbacks."""
850 Записывает в self.graph значение graph
851 Записывает в self._create_node значение create_node_fn
852 Записывает в self._connect_pins значение connect_pins_fn
853 Записывает в self._get_node_info значение get_node_info_fn
854 Записывает в self._set_pin_value значение set_pin_value_fn
855 Записывает в self._get_nodes значение get_nodes_fn
856 Записывает в self._delete_node значение delete_node_fn
857 Записывает в self._find_node_types значение find_node_types_fn
```

<a id="sym-2110624"></a>

## _create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 863 · function

```
unreal.EdGraphNode _create(self, type_id: str, ctx: _TranspileCtx)
```

AST · строки 863–867

```
864 Операция — """Create a node of *type_id* at the current position and advance the cursor."""
865 Записывает в pos значение unreal.IntPoint(ctx.x, ctx.y)
866 Обновляет ctx.x операцией += с _NODE_X_STRIDE
867 Возвращает self._create_node(self.graph, type_id, pos)
```

<a id="sym-2110625"></a>

## _connect

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 869 · function

```
None _connect(self, out_pin: PinID, in_pin: PinID)
```

AST · строки 869–870

```
870 Вызывает self._connect_pins(out_pin, in_pin)
```

<a id="sym-2110626"></a>

## _set_value

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 872 · function

```
None _set_value(self, pin_id: PinID, value: str)
```

AST · строки 872–873

```
873 Вызывает self._set_pin_value(pin_id, value)
```

<a id="sym-2110627"></a>

## _make_literal

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 875 · function

```
PinID _make_literal(self, value: bool | int | float | str, ctx: _TranspileCtx)
```

AST · строки 875–890

```
876 Операция — """Create a typed MakeLiteral* node for *value* and return its output PinID.

    Used when a literal must be wired to a Wildcard pin, which cannot accept
    a default value until its type is resolved by a connected wire.
    """
881 Записывает в node_type значение _WILDCARD_LITERAL_NODES[type(value)]
882 Записывает в node значение self._create(node_type, ctx)
883 Записывает в ni значение self._get_node_info(node)
884 Записывает в data_ins значение [p for p in ni.input_pins if p.type_id != EXEC_TYPE]
885 Если data_ins
886   Записывает в formatted значение _format_literal(value) if isinstance(value, (bool, int, float)) else value
887   Вызывает self._set_value(data_ins[0].pin_id, formatted)
888 Записывает в outs значение _data_outs(ni)
889 Операция — assert outs, f'MakeLiteral node {node_type} has no data output pin'
890 Возвращает outs[0].pin_id
```

<a id="sym-2110628"></a>

## _exec_out

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 897 · function

```
PinID|None _exec_out(ni: NodeInfo, name: str)
```

AST · строки 897–900

```
898 Операция — """Return the PinID of the named exec output pin, or None if absent."""
899 Записывает в pin значение next((p for p in ni.output_pins if p.type_id == EXEC_TYPE and p.name == name), None)
900 Возвращает pin.pin_id if pin else None
```

<a id="sym-2110629"></a>

## _wire_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 902 · function

```
bool _wire_exec(self, ni: NodeInfo, ctx: _TranspileCtx)
```

AST · строки 902–909

```
903 Операция — """Connect all pending exec outputs to *ni*'s exec input; return True on success."""
904 Записывает в exec_in значение next((p for p in ni.input_pins if p.type_id == EXEC_TYPE), None)
905 Если exec_in and ctx.pending_exec
906   Цикл — for exec_pin in ctx.pending_exec
907     Вызывает self._connect(exec_pin, exec_in.pin_id)
908   Возвращает True
909 Возвращает False
```

<a id="sym-2110630"></a>

## _wire_with_pre

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 911 · function

```
None _wire_with_pre(self, expr: object, pin: PinInfo, pre_out: 'PinID | None', bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 911–922

```
913 Операция — """Wire *expr* to *pin*, using already-evaluated *pre_out* when *expr* is a list.

    Call _eval_expr on list args *before* creating the parent node so sub-nodes
    land at smaller X coordinates; pass the result here as *pre_out*.
    """
918 Если isinstance(expr, list)
919   Если pre_out is not None
920     Вызывает self._connect(pre_out, pin.pin_id)
921 Иначе
922   Вызывает self._wire_arg(expr, pin, bindings, ctx)
```

<a id="sym-2110631"></a>

## _wire_condition

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 924 · function

```
None _wire_condition(self, ni: NodeInfo, cond: object, bindings: dict[str, PinID], *, pre_out: 'PinID | None' = None)
```

AST · строки 924–937

```
926 Операция — """Wire *cond* to the Condition input pin of *ni*; use *pre_out* if already evaluated."""
927 Записывает в cond_pin значение next((p for p in ni.input_pins if p.name == _PIN_CONDITION), None)
928 Если cond_pin is None
929   Завершает вызов без значения
930 Если pre_out is not None
931   Вызывает self._connect(pre_out, cond_pin.pin_id)
932 Иначе, если not isinstance(cond, (list, Symbol))
933   Вызывает self._set_value(cond_pin.pin_id, _format_literal(cond))
934 Иначе, если isinstance(cond, Symbol)
935   Записывает в src значение bindings.get(str(cond))
936   Если src is not None
937     Вызывает self._connect(src, cond_pin.pin_id)
```

<a id="sym-2110632"></a>

## _find_entry_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 944 · function

```
unreal.EdGraphNode|None _find_entry_node(self, name: str)
```

AST · строки 944–954

```
945 Операция — """Return the existing event or function entry node for *name*, or None."""
946 Записывает в name_lower значение name.lower()
947 Цикл — for node in self._get_nodes(self.graph)
948   Записывает в ni значение self._get_node_info(node)
949   Если ni.type_id.startswith(_EVENT_PFX)
950     Если ni.type_id[len(_EVENT_PFX):].lower() == name_lower
951       Возвращает node
952   Иначе, если ni.type_id.lower() == f'|{name_lower}'
953     Возвращает node
954 Возвращает None
```

<a id="sym-2110633"></a>

## _find_return_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 956 · function

```
unreal.EdGraphNode|None _find_return_node(self)
```

AST · строки 956–961

```
957 Операция — """Return the ReturnNode in the graph, or None if no return node exists."""
958 Цикл — for node in self._get_nodes(self.graph)
959   Если self._get_node_info(node).type_id == _RETURN_NODE
960     Возвращает node
961 Возвращает None
```

<a id="sym-2110634"></a>

## _wire_arg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 967 · function

```
None _wire_arg(self, src: object, pin: PinInfo, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 967–996

```
969 Операция — """Wire *src* — a literal, Symbol variable, or list expression — to *pin*."""
970 Если isinstance(src, (bool, int, float))
971   Если pin.type_id == 'Wildcard'
972     Вызывает self._connect(self._make_literal(src, ctx), pin.pin_id)
973   Иначе
974     Вызывает self._set_value(pin.pin_id, _format_literal(src))
975 Иначе, если isinstance(src, str) and not isinstance(src, Symbol)
976   Если pin.type_id == 'Wildcard'
977     Вызывает self._connect(self._make_literal(src, ctx), pin.pin_id)
978   Иначе
979     Вызывает self._set_value(pin.pin_id, src)
980 Иначе, если isinstance(src, Symbol)
981   Записывает в pin_id значение bindings.get(str(src))
982   Если pin_id is None
983     Записывает в s значение str(src)
984     Если s.startswith('/')
985       Выбрасывает исключение — raise RuntimeError( f'"{s}" looks like a class path or asset reference and must be ' f'a quoted string: \\"{s}\\"')
988     Записывает в available значение [k for k in bindings if not str(k).startswith('_')]
989     Выбрасывает исключение — raise RuntimeError( f'Undefined variable "{src}". ' f'Available: {available or list(bindings)}')
992   Вызывает self._connect(pin_id, pin.pin_id)
993 Иначе
994   Записывает в out значение self._eval_expr(src, bindings, ctx)
995   Если out is not None
996     Вызывает self._connect(out, pin.pin_id)
```

<a id="sym-2110635"></a>

## _create_call_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1002 · function

```
NodeInfo _create_call_node(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx, bind_name: str | None = None)
```

AST · строки 1002–1097

```
1004 Операция — """Create, exec-wire, and arg-wire a node for *form*; return its NodeInfo."""
1005 Записывает в type_id значение str(form[0])
1006 Записывает в pos_args значение []
1007 Записывает в kw_args значение []
1008 Обновляет seen_kw операцией : set[str] = с set()
1009 Обновляет exec_conts операцией : list[tuple[str, list]] = с []
1010 Записывает в i значение 1
1011 Цикл с условием — while i < len(form)
1012   Записывает в arg значение form[i]
1014   Если (isinstance(arg, list) and arg and isinstance(arg[0], Symbol) and arg[0].startswith(':'))
1016     Вызывает exec_conts.append((str(arg[0])[1:], arg[1:]))
1017     Обновляет i операцией += с 1
1019   Иначе, если isinstance(arg, Symbol) and arg.startswith(':')
1020     Записывает в pin_name значение str(arg)[1:]
1021     Если i + 1 >= len(form)
1022       Выбрасывает исключение — raise RuntimeError(f'Keyword :{pin_name} has no value in ({type_id} ...)')
1023     Если pin_name in seen_kw
1024       Выбрасывает исключение — raise RuntimeError( f'Duplicate keyword argument :{pin_name} in ({type_id} ...)')
1026     Вызывает seen_kw.add(pin_name)
1027     Вызывает kw_args.append((pin_name, form[i + 1]))
1028     Обновляет i операцией += с 2
1029   Иначе
1030     Если kw_args or exec_conts
1031       Выбрасывает исключение — raise RuntimeError( f'Positional arg after keyword arg or exec continuation in ({type_id} ...)')
1033     Вызывает pos_args.append(arg)
1034     Обновляет i операцией += с 1
1037 Записывает в pre_pos значение [self._eval_expr(a, bindings, ctx) if isinstance(a, list) else None for a in pos_args]
1039 Записывает в pre_kw значение {name: (self._eval_expr(v, bindings, ctx) if isinstance(v, list) else None) for name, v in kw_args}
1042 Записывает в node значение self._create(type_id, ctx)
1043 Записывает в ni значение self._get_node_info(node)
1045 Записывает в wired значение self._wire_exec(ni, ctx)
1046 Если exec_conts
1047   Записывает в ctx.pending_exec значение []
1048 Иначе, если wired
1049   Записывает в then_pin значение self._exec_out(ni, _PIN_THEN)
1050   Записывает в ctx.pending_exec значение [then_pin] if then_pin is not None else []
1052 Записывает в ins значение _data_ins(ni)
1053 Если len(pos_args) > len(ins)
1054   Выбрасывает исключение — raise RuntimeError( f'{type_id} received {len(pos_args)} positional arg(s) but has ' f'{len(ins)} data input pin(s). Available: {[p.name for p in ins]}')
1057 Цикл — for arg, pin, pre_out in zip(pos_args, ins, pre_pos)
1058   Вызывает self._wire_with_pre(arg, pin, pre_out, bindings, ctx)
1060 Если kw_args
1061   Записывает в pin_by_name значение {p.name: p for p in ins}
1062   Цикл — for pin_name, val in kw_args
1063     Записывает в pin значение pin_by_name.get(pin_name)
1064     Если pin is None
1065       Записывает в out_names значение [p.name for p in _data_outs(ni)]
1066       Выбрасывает исключение — raise RuntimeError( f'Unknown input pin "{pin_name}" on {type_id}. ' f'Input pins: {list(pin_by_name)}. ' f'Output pins: {out_names} (use positional bind to capture outputs)')
1070     Вызывает self._wire_with_pre(val, pin, pre_kw[pin_name], bindings, ctx)
1072 Если exec_conts
1077   Записывает в cont_bindings значение dict(bindings)
1078   Цикл — for pin in _data_outs(ni)
1079     Записывает в sanitized значение _sanitize_pin_name(pin.name, 'out')
1080     Вызывает cont_bindings.setdefault(f'_{sanitized}', pin.pin_id)
1081   Если bind_name is not None
1082     Записывает в outs значение _data_outs(ni)
1083     Если outs
1084       Записывает в cont_bindings[bind_name] значение outs[0].pin_id
1085   Цикл — for pin_name, stmts in exec_conts
1086     Записывает в exec_pin_id значение self._exec_out(ni, pin_name)
1087     Если exec_pin_id is None
1088       Записывает в available значение [p.name for p in ni.output_pins if p.type_id == EXEC_TYPE]
1089       Выбрасывает исключение — raise RuntimeError( f'Unknown exec output "{pin_name}" on {type_id}. ' f'Available: {available}')
1092     Если stmts
1093       Записывает в cont_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[exec_pin_id], break_pin=ctx.break_pin)
1095       Вызывает self._process_stmts(stmts, cont_bindings, cont_ctx)
1097 Возвращает ni
```

<a id="sym-2110636"></a>

## _eval_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1103 · function

```
PinID|None _eval_expr(self, expr: object, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1103–1137

```
1105 Операция — """Evaluate *expr* and return the output PinID that holds its value (or None)."""
1106 Если isinstance(expr, bool)
1107   Возвращает None
1108 Если isinstance(expr, (int, float))
1109   Возвращает None
1110 Если isinstance(expr, str) and not isinstance(expr, Symbol)
1111   Возвращает None
1112 Если isinstance(expr, Symbol)
1113   Записывает в pin_id значение bindings.get(str(expr))
1114   Если pin_id is None
1115     Записывает в user_vars значение [k for k in bindings if not str(k).startswith('_')]
1116     Записывает в cont_vars значение [k for k in bindings if str(k).startswith('_')]
1117     Записывает в msg значение f'Undefined variable "{expr}". Available: {user_vars or list(bindings)}'
1118     Если cont_vars
1119       Обновляет msg операцией += с f'. Continuation outputs in scope: {cont_vars}'
1120     Выбрасывает исключение — raise RuntimeError(msg)
1121   Возвращает pin_id
1122 Если isinstance(expr, list)
1123   Если not expr
1124     Выбрасывает исключение — raise RuntimeError('Empty expression ()')
1125   Записывает в head значение expr[0]
1126   Если isinstance(head, Symbol) and str(head).startswith('.')
1127     Возвращает self._eval_component_access(expr, bindings, ctx)
1128   Если head == Symbol('select')
1129     Возвращает self._eval_select(expr, bindings, ctx)
1130   Если head == Symbol('not')
1131     Возвращает self._eval_not(expr, bindings, ctx)
1132   Если head == Symbol('neg')
1133     Возвращает self._eval_neg(expr, bindings, ctx)
1134   Если head in _BIN_OPS
1135     Возвращает self._eval_binop(expr, bindings, ctx)
1136   Возвращает self._eval_node_call(expr, bindings, ctx)
1137 Выбрасывает исключение — raise RuntimeError(f'Unsupported expression: {expr!r}')
```

<a id="sym-2110637"></a>

## _eval_node_call

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1139 · function

```
PinID|None _eval_node_call(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1139–1144

```
1141 Операция — """Create a call node from *form* and return the first data output PinID."""
1142 Записывает в ni значение self._create_call_node(form, bindings, ctx)
1143 Записывает в outs значение _data_outs(ni)
1144 Возвращает outs[0].pin_id if outs else None
```

<a id="sym-2110638"></a>

## _eval_binop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1146 · function

```
PinID|None _eval_binop(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1146–1171

```
1148 Операция — """Create a binary operator node from *form* and return its output PinID."""
1149 Записывает в op значение str(form[0])
1150 Если op == '-' and len(form) == 2
1151   Возвращает self._eval_neg(form, bindings, ctx)
1152 Если len(form) != 3
1153   Выбрасывает исключение — raise RuntimeError(f'({op} ...) requires exactly 2 arguments, got {len(form) - 1}')
1154 Записывает в type_id значение _BIN_OPS[form[0]]
1157 Если form[0] == Symbol('+') and any( isinstance(a, str) and not isinstance(a, Symbol) for a in form[1:] )
1160   Записывает в type_id значение _STRING_APPEND
1161 Записывает в pre1 значение self._eval_expr(form[1], bindings, ctx) if isinstance(form[1], list) else None
1162 Записывает в pre2 значение self._eval_expr(form[2], bindings, ctx) if isinstance(form[2], list) else None
1163 Записывает в node значение self._create(type_id, ctx)
1164 Записывает в ni значение self._get_node_info(node)
1165 Записывает в ins значение _data_ins(ni)
1166 Если ins
1167   Вызывает self._wire_with_pre(form[1], ins[0], pre1, bindings, ctx)
1168 Если len(ins) > 1
1169   Вызывает self._wire_with_pre(form[2], ins[1], pre2, bindings, ctx)
1170 Записывает в outs значение _data_outs(ni)
1171 Возвращает outs[0].pin_id if outs else None
```

<a id="sym-2110639"></a>

## _eval_component_access

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1173 · function

```
PinID|None _eval_component_access(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1173–1191

```
1175 Операция — """Create a Break* node for a (.attr obj) expression and return the named output PinID."""
1176 Записывает в attr значение str(form[0])[1:]
1177 Записывает в entry значение _COMPONENT_ACCESS.get(attr)
1178 Если entry is None
1179   Выбрасывает исключение — raise RuntimeError( f'Unsupported component ".{attr}". ' f'Supported: {list(_COMPONENT_ACCESS)}')
1182 Записывает в type_id, pin_name значение entry
1183 Записывает в src значение self._eval_expr(form[1], bindings, ctx) if len(form) > 1 else None
1184 Записывает в node значение self._create(type_id, ctx)
1185 Записывает в ni значение self._get_node_info(node)
1186 Если src is not None
1187   Записывает в ins значение _data_ins(ni)
1188   Если ins
1189     Вызывает self._connect(src, ins[0].pin_id)
1190 Записывает в out значение next((p for p in ni.output_pins if p.name == pin_name), None)
1191 Возвращает out.pin_id if out else None
```

<a id="sym-2110640"></a>

## _eval_select

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1193 · function

```
PinID|None _eval_select(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1193–1215

```
1195 Операция — """Create a Select node from a (select cond a b) expression and return its output PinID."""
1196 Если len(form) != 4
1197   Выбрасывает исключение — raise RuntimeError(f'(select ...) requires exactly 3 arguments (cond a b), got {len(form) - 1}')
1198 Записывает в pre_args значение [self._eval_expr(a, bindings, ctx) if isinstance(a, list) else None for a in form[1:]]
1200 Записывает в node значение self._create(_SELECT_NODE, ctx)
1201 Записывает в ni значение self._get_node_info(node)
1202 Записывает в ins значение _data_ins(ni)
1203 Записывает в cond_pin, value_pins значение _select_pins(ins)
1204 Если cond_pin and len(form) > 1
1205   Вызывает self._wire_with_pre(form[1], cond_pin, pre_args[0], bindings, ctx)
1209 Записывает в reversed_value_pins значение list(reversed(value_pins))
1210 Цикл — for i, pin in enumerate(reversed_value_pins)
1211   Если i + 2 < len(form)
1212     Записывает в pre_out значение pre_args[i + 1] if i + 1 < len(pre_args) else None
1213     Вызывает self._wire_with_pre(form[i + 2], pin, pre_out, bindings, ctx)
1214 Записывает в outs значение _data_outs(ni)
1215 Возвращает outs[0].pin_id if outs else None
```

<a id="sym-2110641"></a>

## _eval_not

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1217 · function

```
PinID|None _eval_not(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1217–1229

```
1219 Операция — """Create a NOTBoolean node from a (not expr) expression and return its output PinID."""
1220 Если len(form) != 2
1221   Выбрасывает исключение — raise RuntimeError(f'(not ...) requires exactly 1 argument, got {len(form) - 1}')
1222 Записывает в pre значение self._eval_expr(form[1], bindings, ctx) if isinstance(form[1], list) else None
1223 Записывает в node значение self._create(_NOT_BOOLEAN, ctx)
1224 Записывает в ni значение self._get_node_info(node)
1225 Записывает в ins значение _data_ins(ni)
1226 Если ins
1227   Вызывает self._wire_with_pre(form[1], ins[0], pre, bindings, ctx)
1228 Записывает в outs значение _data_outs(ni)
1229 Возвращает outs[0].pin_id if outs else None
```

<a id="sym-2110642"></a>

## _eval_neg

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1231 · function

```
PinID|None _eval_neg(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1231–1249

```
1233 Операция — """Implement unary negation (0 - expr) for both (- expr) and the (neg expr) alias."""
1234 Если len(form) != 2
1235   Выбрасывает исключение — raise RuntimeError( f'({form[0]} ...) requires exactly 1 argument, got {len(form) - 1}. ' f'For unary minus write (- expr); for binary subtraction write (- a b).')
1238 Записывает в type_id значение _BIN_OPS[Symbol('-')]
1239 Записывает в pre значение self._eval_expr(form[1], bindings, ctx) if isinstance(form[1], list) else None
1240 Записывает в node значение self._create(type_id, ctx)
1241 Записывает в ni значение self._get_node_info(node)
1242 Записывает в ins значение _data_ins(ni)
1244 Если len(ins) > 1
1245   Вызывает self._wire_with_pre(form[1], ins[1], pre, bindings, ctx)
1246 Если ins
1247   Вызывает self._set_value(ins[0].pin_id, '0')
1248 Записывает в outs значение _data_outs(ni)
1249 Возвращает outs[0].pin_id if outs else None
```

<a id="sym-2110643"></a>

## _process_stmts

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1255 · function

```
None _process_stmts(self, stmts: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1255–1299

```
1257 Операция — """Execute each statement in *stmts*, threading exec flow and updating *bindings*."""
1258 Цикл — for i, stmt in enumerate(stmts)
1259   Если not isinstance(stmt, list)
1260     Выбрасывает исключение — raise RuntimeError(f'Statement must be a list, got: {stmt!r}')
1261   Записывает в exec_before значение ctx.pending_exec
1262   Записывает в head значение stmt[0]
1263   Защищённый блок — try
1264     Если head == Symbol('bind')
1265       Вызывает self._process_bind(stmt, bindings, ctx)
1266     Иначе, если head == Symbol('return')
1267       Вызывает self._process_return(stmt, bindings, ctx)
1268     Иначе, если head == Symbol('if')
1269       Вызывает self._process_if(stmt, bindings, ctx)
1270     Иначе, если head == Symbol('for')
1271       Вызывает self._process_for(stmt, bindings, ctx)
1272     Иначе, если head == Symbol('while')
1273       Вызывает self._process_while(stmt, bindings, ctx)
1274     Иначе, если head == Symbol('break')
1275       Если ctx.break_pin is None
1276         Выбрасывает исключение — raise RuntimeError('(break) used outside a breakable loop')
1277       Цикл — for pin in ctx.pending_exec
1278         Вызывает self._connect(pin, ctx.break_pin)
1279       Записывает в ctx.pending_exec значение []
1280     Иначе, если head == Symbol('switch')
1281       Вызывает self._process_switch(stmt, bindings, ctx)
1282     Иначе, если head in (Symbol('elif'), Symbol('else'))
1283       Выбрасывает исключение — raise RuntimeError( f'({head}) must be the last form inside an (if) or (elif) body — ' f'it is the else branch, not a statement after it')
1286     Иначе
1287       Вызывает self._eval_node_call(stmt, bindings, ctx)
1288     Обработчик исключения — except RuntimeError as exc
1289       Записывает в msg значение _clean_error(str(exc))
1290       Если '\n  in: ' not in msg
1291         Выбрасывает исключение — raise RuntimeError(f'{msg}\n  in: {_format_form(stmt)}') from None
1292       Выбрасывает исключение — raise
1294   Если exec_before and not ctx.pending_exec
1295     Записывает в remaining значение stmts[i + 1:]
1296     Если remaining
1297       Выбрасывает исключение — raise RuntimeError( f'Unreachable code after branch/return: {remaining[0]!r}')
1299     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2110644"></a>

## _process_bind

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1301 · function

```
None _process_bind(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1301–1363

```
1303 Операция — """Evaluate a (bind target expr) form and store the output PinID in *bindings*."""
1304 Если len(form) < 3
1305   Выбрасывает исключение — raise RuntimeError(f'(bind) requires a target and an expression')
1306 Записывает в target значение form[1]
1307 Записывает в val_expr значение form[2]
1311 Записывает в extra значение form[3:]
1312 Если extra
1313   Записывает в non_cont значение [f for f in extra if not ( isinstance(f, list) and f and isinstance(f[0], Symbol) and f[0].startswith(':') )]
1317   Если non_cont
1318     Выбрасывает исключение — raise RuntimeError( f'(bind) expects only exec continuations after the expression, ' f'got: {[_format_form(f) for f in non_cont]}')
1321   Если isinstance(target, list)
1322     Выбрасывает исключение — raise RuntimeError( '(bind (a b) ...) with exec continuations is not supported. ' 'Use a single name target.')
1325   Записывает в name значение str(target)
1326   Если not isinstance(val_expr, list)
1327     Выбрасывает исключение — raise RuntimeError( f'(bind {name} ...) with exec continuations requires a node call, ' f'got: {val_expr!r}')
1330   Записывает в combined_form значение list(val_expr) + extra
1331   Вызывает self._create_call_node(combined_form, bindings, ctx, bind_name=name)
1332   Завершает вызов без значения
1334 Если isinstance(target, list)
1335   Если not isinstance(val_expr, list)
1336     Выбрасывает исключение — raise RuntimeError( f'Multi-output bind requires a node call, got: {val_expr!r}')
1338   Записывает в already значение [str(lhs) for lhs in target if str(lhs) in bindings]
1339   Если already
1340     Выбрасывает исключение — raise RuntimeError( f'(bind) cannot rebind already-bound name(s): {already}. ' f'Bindings are immutable aliases — use a different variable name.')
1343   Записывает в ni значение self._create_call_node(val_expr, bindings, ctx)
1344   Записывает в outs значение _data_outs(ni)
1345   Если len(target) > len(outs)
1346     Выбрасывает исключение — raise RuntimeError( f'Multi-output bind has {len(target)} target(s) but node has ' f'{len(outs)} data output pin(s). Available: {[p.name for p in outs]}')
1349   Цикл — for lhs, pin in zip(target, outs)
1350     Записывает в bindings[str(lhs)] значение pin.pin_id
1351 Иначе
1352   Записывает в name значение str(target)
1353   Если name in bindings
1354     Выбрасывает исключение — raise RuntimeError( f"(bind) cannot rebind '{name}' — it is already bound. " f'Bindings are immutable aliases. Use a different variable name, ' f'or use Blueprint local variables for mutable state.')
1358   Записывает в out значение self._eval_expr(val_expr, bindings, ctx)
1359   Если out is None
1360     Выбрасывает исключение — raise RuntimeError( f'(bind {name} ...) expression produced no output pin. ' f'Use a node call expression, not a literal.')
1363   Записывает в bindings[name] значение out
```

<a id="sym-2110645"></a>

## _process_return

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1365 · function

```
None _process_return(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1365–1389

```
1367 Операция — """Wire a (return ...) form to a new result node and sever exec flow.

    Each (return ...) creates its own K2Node_FunctionResult so branching
    functions (if/elif/else) wire independent data values per return path.
    In EventGraphs and other non-returning graphs, (return) acts as a
    no-op exec terminator.
    """
1374 Если self._find_return_node() is None
1376   Записывает в ctx.pending_exec значение []
1377   Завершает вызов без значения
1378 Записывает в ret_node значение self._create(_ADD_RETURN_NODE, ctx)
1379 Записывает в ni значение self._get_node_info(ret_node)
1380 Вызывает self._wire_exec(ni, ctx)
1381 Записывает в ctx.pending_exec значение []
1382 Записывает в ins значение _data_ins(ni)
1383 Записывает в return_vals значение form[1:]
1384 Если len(return_vals) > len(ins)
1385   Выбрасывает исключение — raise RuntimeError( f'(return) has {len(return_vals)} value(s) but function has ' f'{len(ins)} return pin(s). Available: {[p.name for p in ins]}')
1388 Цикл — for val, pin in zip(return_vals, ins)
1389   Вызывает self._wire_arg(val, pin, bindings, ctx)
```

<a id="sym-2110646"></a>

## _process_if

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1391 · function

```
None _process_if(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1391–1447

```
1393 Операция — """Create a Branch node for an (if cond then... [elif|else ...]) form."""
1394 Если len(form) < 2
1395   Выбрасывает исключение — raise RuntimeError('(if) requires a condition')
1396 Записывает в cond значение form[1]
1397 Записывает в body значение form[2:]
1398 Записывает в then_stmts значение body
1399 Записывает в else_stmts значение []
1400 Записывает в elif_form значение None
1401 Если body and isinstance(body[-1], list) and body[-1]
1402   Записывает в last значение body[-1]
1403   Если isinstance(last[0], Symbol)
1404     Если last[0] == Symbol('else')
1405       Записывает в else_stmts значение last[1:]
1406       Записывает в then_stmts значение body[:-1]
1407     Иначе, если last[0] == Symbol('elif')
1408       Записывает в elif_form значение last
1409       Записывает в then_stmts значение body[:-1]
1411 Записывает в cond_pre значение self._eval_expr(cond, bindings, ctx) if isinstance(cond, list) else None
1412 Записывает в branch значение self._create(_BRANCH, ctx)
1413 Записывает в ni значение self._get_node_info(branch)
1414 Вызывает self._wire_exec(ni, ctx)
1415 Вызывает self._wire_condition(ni, cond, bindings, pre_out=cond_pre)
1417 Записывает в then_out значение self._exec_out(ni, _PIN_THEN)
1418 Записывает в else_out значение self._exec_out(ni, _PIN_ELSE)
1420 Записывает в then_ctx значение None
1421 Если then_out and then_stmts
1422   Записывает в then_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y, pending_exec=[then_out], break_pin=ctx.break_pin)
1423   Вызывает self._process_stmts(then_stmts, dict(bindings), then_ctx)
1428 Если elif_form is not None and else_out
1430   Записывает в else_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[else_out], break_pin=ctx.break_pin)
1432   Записывает в nested_if значение [Symbol('if')] + elif_form[1:]
1433   Вызывает self._process_stmts([nested_if], dict(bindings), else_ctx)
1434   Записывает в ctx.pending_exec значение _merge_branch_exec(then_ctx, then_out, else_ctx)
1435 Иначе, если else_out and else_stmts
1436   Записывает в else_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[else_out], break_pin=ctx.break_pin)
1438   Вызывает self._process_stmts(else_stmts, dict(bindings), else_ctx)
1439   Записывает в ctx.pending_exec значение _merge_branch_exec(then_ctx, then_out, else_ctx)
1440 Иначе
1442   Записывает в pending значение [else_out] if else_out else []
1443   Если then_ctx
1444     Записывает в pending значение pending + list(then_ctx.pending_exec)
1445   Иначе, если then_out
1446     Записывает в pending значение pending + [then_out]
1447   Записывает в ctx.pending_exec значение pending
```

<a id="sym-2110647"></a>

## _process_for

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1449 · function

```
None _process_for(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1449–1461

```
1451 Операция — """Dispatch a (for var iter body...) form to range or foreach processing."""
1452 Если len(form) < 3
1453   Выбрасывает исключение — raise RuntimeError('(for) requires a variable and an iterable')
1454 Записывает в var_name значение str(form[1])
1455 Записывает в iter_expr значение form[2]
1456 Записывает в body_stmts значение form[3:]
1457 Если (isinstance(iter_expr, list) and iter_expr and iter_expr[0] == Symbol('range'))
1459   Вызывает self._process_for_range(var_name, iter_expr, body_stmts, bindings, ctx)
1460 Иначе
1461   Вызывает self._process_for_each(var_name, iter_expr, body_stmts, bindings, ctx)
```

<a id="sym-2110648"></a>

## _process_loop_body

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1463 · function

```
None _process_loop_body(self, body_out: PinID | None, done_out: PinID | None, var_name: str, var_pin_id: PinID | None, ni: NodeInfo, body_stmts: list, bindings: dict[str, PinID], has_break: bool, ctx: _TranspileCtx)
```

AST · строки 1463–1481

```
1467 Операция — """Wire the loop body exec output, bind the loop variable, and set the completion exec."""
1468 Записывает в inner значение dict(bindings)
1469 Если var_pin_id is not None and var_name != '_'
1470   Записывает в inner[var_name] значение var_pin_id
1471 Если body_out
1472   Записывает в body_break_pin значение ctx.break_pin
1473   Если has_break
1474     Записывает в break_input значение next( (p for p in ni.input_pins if p.type_id == EXEC_TYPE and p.name == _PIN_BREAK_IN), None)
1476     Если break_input is not None
1477       Записывает в body_break_pin значение break_input.pin_id
1478   Записывает в body_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[body_out], break_pin=body_break_pin)
1480   Вызывает self._process_stmts(body_stmts, inner, body_ctx)
1481 Записывает в ctx.pending_exec значение [done_out] if done_out else []
```

<a id="sym-2110649"></a>

## _process_for_range

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1483 · function

```
None _process_for_range(self, var_name: str, range_form: list, body_stmts: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1483–1523

```
1486 Операция — """Create a ForLoop node for a (for var (range ...) body...) form."""
1487 Записывает в args значение range_form[1:]
1488 Если len(args) == 1
1489   Записывает в start_expr значение 0
1490   Записывает в stop_expr значение args[0]
1491 Иначе, если len(args) == 2
1492   Записывает в start_expr значение args[0]
1493   Записывает в stop_expr значение args[1]
1494 Иначе
1495   Выбрасывает исключение — raise RuntimeError(f'(range) takes 1 or 2 args, got {len(args)}')
1497 Если isinstance(stop_expr, int)
1498   Записывает в last_expr значение stop_expr - 1
1499 Иначе
1500   Записывает в last_expr значение [Symbol('-'), stop_expr, 1]
1502 Записывает в has_break значение _contains_break(body_stmts)
1503 Записывает в loop_type значение _FOR_LOOP_BREAK if has_break else _FOR_LOOP
1504 Записывает в pre_start значение self._eval_expr(start_expr, bindings, ctx) if isinstance(start_expr, list) else None
1505 Записывает в pre_last значение self._eval_expr(last_expr, bindings, ctx) if isinstance(last_expr, list) else None
1506 Записывает в loop значение self._create(loop_type, ctx)
1507 Записывает в ni значение self._get_node_info(loop)
1508 Вызывает self._wire_exec(ni, ctx)
1510 Записывает в first_pin значение next((p for p in ni.input_pins if p.name == _PIN_FIRST_IDX), None)
1511 Записывает в last_pin значение next((p for p in ni.input_pins if p.name == _PIN_LAST_IDX), None)
1512 Цикл — for pin, expr, pre_out in ( (first_pin, start_expr, pre_start), (last_pin, last_expr, pre_last))
1515   Если pin is not None
1516     Вызывает self._wire_with_pre(expr, pin, pre_out, bindings, ctx)
1518 Записывает в idx_pin значение next((p for p in ni.output_pins if p.name == _PIN_INDEX), None)
1519 Записывает в body_out значение self._exec_out(ni, _PIN_LOOP_BODY)
1520 Записывает в done_out значение self._exec_out(ni, _PIN_COMPLETED)
1521 Вызывает self._process_loop_body(body_out, done_out, var_name, idx_pin.pin_id if idx_pin else None, ni, body_stmts, bindings, has_break, ctx)
```

<a id="sym-2110650"></a>

## _process_for_each

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1525 · function

```
None _process_for_each(self, var_name: str, iter_expr: object, body_stmts: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1525–1545

```
1528 Операция — """Create a ForEachLoop node for a (for var array body...) form."""
1529 Записывает в has_break значение _contains_break(body_stmts)
1530 Записывает в loop_type значение _FOR_EACH_ARRAY_BREAK if has_break else _FOR_EACH_LOOP_ARRAY
1531 Записывает в iter_pre значение self._eval_expr(iter_expr, bindings, ctx)
1532 Записывает в loop значение self._create(loop_type, ctx)
1533 Записывает в ni значение self._get_node_info(loop)
1534 Вызывает self._wire_exec(ni, ctx)
1536 Записывает в array_pin значение next((p for p in ni.input_pins if p.name == _PIN_ARRAY), None)
1537 Если array_pin is not None and iter_pre is not None
1538   Вызывает self._connect(iter_pre, array_pin.pin_id)
1540 Записывает в elem_pin значение next((p for p in ni.output_pins if p.name == _PIN_ARRAY_ELEM), None)
1541 Записывает в body_out значение self._exec_out(ni, _PIN_LOOP_BODY)
1542 Записывает в done_out значение self._exec_out(ni, _PIN_COMPLETED)
1543 Вызывает self._process_loop_body(body_out, done_out, var_name, elem_pin.pin_id if elem_pin else None, ni, body_stmts, bindings, has_break, ctx)
```

<a id="sym-2110651"></a>

## _process_while

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1547 · function

```
None _process_while(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1547–1569

```
1549 Операция — """Create a WhileLoop node for a (while cond body...) form."""
1550 Если len(form) < 2
1551   Выбрасывает исключение — raise RuntimeError('(while) requires a condition')
1552 Записывает в cond значение form[1]
1553 Записывает в body_stmts значение form[2:]
1555 Записывает в cond_pre значение self._eval_expr(cond, bindings, ctx) if isinstance(cond, list) else None
1556 Записывает в loop значение self._create(_WHILE, ctx)
1557 Записывает в ni значение self._get_node_info(loop)
1558 Вызывает self._wire_exec(ni, ctx)
1559 Вызывает self._wire_condition(ni, cond, bindings, pre_out=cond_pre)
1561 Записывает в body_out значение self._exec_out(ni, _PIN_LOOP_BODY)
1562 Записывает в done_out значение self._exec_out(ni, _PIN_COMPLETED)
1564 Если body_out
1565   Записывает в body_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[body_out], break_pin=ctx.break_pin)
1567   Вызывает self._process_stmts(body_stmts, dict(bindings), body_ctx)
1569 Записывает в ctx.pending_exec значение [done_out] if done_out else []
```

<a id="sym-2110652"></a>

## _process_switch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1571 · function

```
None _process_switch(self, form: list, bindings: dict[str, PinID], ctx: _TranspileCtx)
```

AST · строки 1571–1621

```
1573 Операция — """Create a Switch node for a (switch TypeId value (:Case stmts...) ...) form."""
1574 Если len(form) < 3
1575   Выбрасывает исключение — raise RuntimeError( '(switch) requires a node type ID and a value: ' '(switch Utilities|FlowControl|SwitchOnInt value (:Case ...))')
1578 Записывает в type_id значение _SWITCH_ALIASES.get(str(form[1]), str(form[1]))
1579 Если 'SwitchOnString' in type_id or 'SwitchOnName' in type_id
1580   Выбрасывает исключение — raise RuntimeError( 'String and Name switch nodes are not supported by the DSL (switch) form. ' 'Use set_properties to configure pin_names directly.')
1583 Записывает в value_expr значение form[2]
1585 Записывает в value_pre значение self._eval_expr(value_expr, bindings, ctx) if isinstance(value_expr, list) else None
1586 Записывает в node значение self._create(type_id, ctx)
1588 Записывает в non_default значение [str(item[0])[1:] for item in form[3:] if isinstance(item, list) and item and str(item[0])[1:].lower() != 'default']
1591 Если non_default and self.graph is not None
1592   Записывает в bp_editor значение unreal.BlueprintGraphEditor.get_graph_editor(node.get_outer())
1593   Операция — assert isinstance(bp_editor, unreal.BlueprintGraphEditor), 'Could not get graph editor for switch node'
1594   Цикл — for _ in range(len(non_default))
1595     Вызывает bp_editor.add_node_pin(node)
1597 Записывает в ni значение self._get_node_info(node)
1598 Вызывает self._wire_exec(ni, ctx)
1599 Записывает в ctx.pending_exec значение []
1601 Записывает в ins значение _data_ins(ni)
1602 Если ins
1603   Вызывает self._wire_with_pre(value_expr, ins[0], value_pre, bindings, ctx)
1605 Цикл — for item in form[3:]
1606   Если not (isinstance(item, list) and item and isinstance(item[0], Symbol) and item[0].startswith(':'))
1608     Выбрасывает исключение — raise RuntimeError( f'(switch) continuation must be (:CaseName stmts...), got: {item!r}')
1610   Записывает в pin_name значение str(item[0])[1:]
1611   Записывает в stmts значение item[1:]
1612   Записывает в exec_pin значение self._exec_out(ni, pin_name)
1613   Если exec_pin is None
1614     Записывает в available значение [p.name for p in ni.output_pins if p.type_id == EXEC_TYPE]
1615     Выбрасывает исключение — raise RuntimeError( f'Unknown exec output "{pin_name}" on {type_id}. ' f'Available: {available}')
1618   Если stmts
1619     Записывает в cont_ctx значение _TranspileCtx(x=ctx.x, y=ctx.y + _BRANCH_Y_OFFSET, pending_exec=[exec_pin], break_pin=ctx.break_pin)
1621     Вызывает self._process_stmts(stmts, dict(bindings), cont_ctx)
```

<a id="sym-2110653"></a>

## transpile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1627 · function

```
None transpile(self, code: str)
```

AST · строки 1627–1718

```
1628 Операция — """Parse *code* and populate the graph with Blueprint nodes."""
1629 Записывает в snapshot значение _GraphSnapshot(self.graph, self._get_nodes, self._get_node_info) if self._delete_node else None
1630 Защищённый блок — try
1631   Записывает в forms значение parse(code)
1632   Записывает в event_y значение 0
1633   Цикл — for form in forms
1634     Если not isinstance(form, list) or len(form) < 2
1635       Выбрасывает исключение — raise RuntimeError( f'Top-level form must be (event ...) or (fn ...): {form!r}')
1637     Записывает в head значение form[0]
1638     Если head not in (Symbol('event'), Symbol('fn'))
1639       Выбрасывает исключение — raise RuntimeError( f'Top-level form must start with "event" or "fn", got: {head!r}')
1642     Записывает в name значение str(form[1])
1643     Если name.startswith(_EVENT_PFX)
1644       Записывает в name значение name[len(_EVENT_PFX):]
1645     Если head == Symbol('fn')
1646       Если len(form) < 3 or not isinstance(form[2], list)
1647         Выбрасывает исключение — raise RuntimeError(f'(fn {name} ...) requires a parameter list')
1648       Записывает в body_stmts значение form[3:]
1649     Иначе
1653       Если (len(form) > 2 and isinstance(form[2], list) and all(isinstance(e, Symbol) and '|' not in str(e) and e not in _RESERVED for e in form[2]))
1657         Записывает в body_stmts значение form[3:]
1658       Иначе
1659         Записывает в body_stmts значение form[2:]
1661     Защищённый блок — try
1662       Записывает в event_node значение self._find_entry_node(name)
1663       Если event_node is None
1664         Записывает в event_node значение self._create_node( self.graph, f'{_EVENT_PFX}{name}', unreal.IntPoint(0, event_y))
1667       Если event_node is None
1668         Выбрасывает исключение — raise RuntimeError(f'Could not find or create entry node for "{name}"')
1670       Записывает в event_ni значение self._get_node_info(event_node)
1671       Записывает в event_pos значение event_ni.position
1673       Записывает в then_pin значение self._exec_out(event_ni, _PIN_THEN)
1674       Записывает в child_ctx значение _TranspileCtx( x=event_pos.x + _NODE_X_STRIDE, y=event_pos.y, pending_exec=[then_pin] if then_pin is not None else [], break_pin=None)
1680       Обновляет bindings операцией : dict[str, PinID] = с { p.name: p.pin_id for p in event_ni.output_pins if p.type_id != EXEC_TYPE and p.name != 'OutputDelegate' }
1686       Если head == Symbol('fn')
1687         Записывает в missing значение [str(p) for p in form[2] if str(p) not in bindings]
1688         Если missing
1689           Выбрасывает исключение — raise RuntimeError( f'Function parameter(s) not found in graph: {missing}')
1692       Если 'self' not in bindings and _uses_symbol(body_stmts, 'self')
1693         Записывает в self_node значение self._create_node( self.graph, _SELF_REF, unreal.IntPoint(event_pos.x, event_pos.y - 80))
1696         Если self_node is not None
1697           Записывает в self_ni значение self._get_node_info(self_node)
1698           Записывает в self_out значение next( (p for p in self_ni.output_pins if p.name == 'self'), None)
1700           Если self_out is not None
1701             Записывает в bindings['self'] значение self_out.pin_id
1703       Вызывает self._process_stmts(body_stmts, bindings, child_ctx)
1704       Обработчик исключения — except RuntimeError as exc
1705         Записывает в msg значение _clean_error(str(exc))
1706         Записывает в context значение f'({head} {name})'
1707         Если context not in msg
1708           Выбрасывает исключение — raise RuntimeError(f'{msg}\n  in: {context}') from None
1709         Выбрасывает исключение — raise
1711     Обновляет event_y операцией += с _EVENT_Y_STRIDE
1712   Обработчик исключения — except Exception
1713     Если snapshot
1714       Вызывает snapshot.rollback(self.graph, self._get_nodes, self._get_node_info, self._delete_node, self._connect_pins)
1716     Выбрасывает исключение — raise
1717 Если snapshot
1718   Вызывает snapshot.delete_stale(self.graph, self._get_nodes, self._get_node_info, self._delete_node)
```

<a id="sym-2110654"></a>

## pad

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1743 · function

```
str pad(self)
```

AST · строки 1743–1744

```
1744 Возвращает '  ' * self.indent
```

<a id="sym-2110655"></a>

## child

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1746 · function

```
'_EmitState' child(self, extra_indent: int = 1)
```

AST · строки 1746–1748

```
1747 Операция — """New scope: fresh line buffer, copied bindings, deeper indent."""
1748 Возвращает _EmitState(dict(self.bindings), self.indent + extra_indent, [], self.ctx)
```

<a id="sym-2110656"></a>

## make_form

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1750 · function

```
'_SForm' make_form(self, head: str, *extra, close_count: int = 1)
```

AST · строки 1750–1752

```
1751 Операция — """Promote self.lines (plus any extra _SForm children) into an _SForm."""
1752 Возвращает _SForm(head, self.lines + list(extra), close_count)
```

<a id="sym-2110657"></a>

## flatten

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1754 · function

```
list[str] flatten(self)
```

AST · строки 1754–1756

```
1755 Операция — """Render self.lines to a flat list of strings."""
1756 Возвращает [line for form in self.lines for line in form.render()]
```

<a id="sym-2110658"></a>

## render

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1770 · function

```
list[str] render(self)
```

AST · строки 1770–1775

```
1771 Записывает в lines значение [self.head]
1772 Цикл — for child in self.children
1773   Вызывает lines.extend(child.render())
1774 Обновляет lines[-1] операцией += с ')' * self.close_count
1775 Возвращает lines
```

<a id="sym-2110659"></a>

## _placeholder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1779 · function

```
'_SForm' _placeholder(pad: str)
```

AST · строки 1779–1780

```
1780 Возвращает _SForm(f'{pad}_', [], close_count=0)
```

<a id="sym-2110660"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1786 · function

```
None __init__(self, graph: unreal.EdGraph, get_node_info_fn: Callable, get_nodes_fn: Callable, *, get_node_type_pins_fn: Callable | None = None, find_node_types_fn: Callable | None = None)
```

AST · строки 1786–1795

```
1789 Операция — """Initialize with graph and read-only access callbacks."""
1790 Записывает в self._graph значение graph
1791 Записывает в self._get_node_info значение get_node_info_fn
1792 Записывает в self._get_nodes значение get_nodes_fn
1793 Записывает в self._get_node_type_pins значение get_node_type_pins_fn
1794 Записывает в self._find_node_types_fn значение find_node_types_fn
1795 Обновляет self._type_defaults операцией : dict[str, dict[str, str]] = с {}
```

<a id="sym-2110661"></a>

## _find_entry_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1797 · function

```
list[unreal.EdGraphNode] _find_entry_nodes(self)
```

AST · строки 1797–1808

```
1798 Операция — """Return all exec-root nodes: nodes with exec outputs but no exec inputs."""
1799 Записывает в result значение []
1800 Цикл — for node in self._get_nodes(self._graph)
1801   Записывает в ni значение self._get_node_info(node)
1802   Если ni.type_id == _RETURN_NODE
1803     Переходит к следующей итерации — continue
1804   Записывает в has_exec_out значение any(p.type_id == EXEC_TYPE for p in ni.output_pins)
1805   Записывает в has_exec_in значение any(p.type_id == EXEC_TYPE for p in ni.input_pins)
1806   Если has_exec_out and not has_exec_in
1807     Вызывает result.append(node)
1808 Возвращает result
```

<a id="sym-2110662"></a>

## _follow_exec_named

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1810 · function

```
unreal.EdGraphNode|None _follow_exec_named(self, ni: NodeInfo, pin_name: str)
```

AST · строки 1810–1815

```
1811 Операция — """Return the first node connected to the named exec output of *ni*, or None."""
1812 Записывает в pin значение next((p for p in ni.output_pins if p.type_id == EXEC_TYPE and p.name == pin_name), None)
1813 Если pin is None or not pin.connected_pins
1814   Возвращает None
1815 Возвращает pin.connected_pins[0].node
```

<a id="sym-2110663"></a>

## _collect_needed_outputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1817 · function

```
set[tuple[object,int]] _collect_needed_outputs(self, entry_nodes: list[unreal.EdGraphNode])
```

AST · строки 1817–1839

```
1818 Операция — """Return (node, output-index) pairs whose values are consumed by downstream exec nodes."""
1819 Обновляет needed операцией : set = с set()
1820 Обновляет visited операцией : set = с set()
1821 Обновляет queue операцией : collections.deque = с collections.deque(entry_nodes)
1822 Цикл с условием — while queue
1823   Записывает в node значение queue.popleft()
1824   Если node in visited
1825     Переходит к следующей итерации — continue
1826   Вызывает visited.add(node)
1827   Записывает в ni значение self._get_node_info(node)
1828   Записывает в has_exec_in значение any(p.type_id == EXEC_TYPE for p in ni.input_pins)
1829   Записывает в has_exec_out значение any(p.type_id == EXEC_TYPE for p in ni.output_pins)
1830   Если has_exec_in and has_exec_out
1831     Цикл — for idx, pin in enumerate(ni.output_pins)
1832       Если pin.type_id == EXEC_TYPE or pin.name == 'OutputDelegate'
1833         Переходит к следующей итерации — continue
1834       Если pin.connected_pins
1835         Вызывает needed.add((node, idx))
1836   Цикл — for ep in ni.output_pins
1837     Если ep.type_id == EXEC_TYPE and ep.connected_pins
1838       Вызывает queue.append(ep.connected_pins[0].node)
1839 Возвращает needed
```

<a id="sym-2110664"></a>

## _alloc_tmp

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1841 · function

```
str _alloc_tmp(self, pin: PinInfo, bindings: _Bindings)
```

AST · строки 1841–1851

```
1842 Операция — """Allocate a unique underscore-prefixed variable name derived from *pin*'s name."""
1843 Записывает в sanitized значение _sanitize_pin_name(pin.name)
1844 Записывает в base значение f'_{sanitized}'
1845 Записывает в used значение set(bindings.values())
1846 Если base not in used
1847   Возвращает base
1848 Записывает в n значение 1
1849 Цикл с условием — while f'{base}_{n}' in used
1850   Обновляет n операцией += с 1
1851 Возвращает f'{base}_{n}'
```

<a id="sym-2110665"></a>

## _emit_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1857 · function

```
str _emit_expr(self, pin_info: PinInfo, bindings: _Bindings, _visiting: set | None = None)
```

AST · строки 1857–1878

```
1859 Операция — """Emit the DSL expression for the value arriving on *pin_info*, recursing into pure nodes."""
1860 Если not pin_info.connected_pins
1861   Возвращает _format_pin_default(pin_info.value, pin_info.type_id)
1863 Записывает в src_pid значение pin_info.connected_pins[0]
1864 Записывает в src_node значение src_pid.node
1865 Записывает в src_ni значение self._get_node_info(src_node)
1867 Записывает в src_node, src_ni, src_pid, halted значение _follow_reroutes( src_node, src_ni, src_pid, self._get_node_info)
1869 Если halted
1870   Записывает в ins значение _data_ins(src_ni)
1871   Возвращает _format_pin_default(ins[0].value if ins else '', '')
1873 Если src_pid.index_id >= len(src_ni.output_pins)
1874   Выбрасывает исключение — raise RuntimeError( f'Pin index {src_pid.index_id} out of range on "{src_ni.type_id}" ' f'(has {len(src_ni.output_pins)} output pins) — graph may be malformed.')
1878 Возвращает self._emit_source_expr(src_node, src_ni, src_pid.index_id, bindings, _visiting)
```

<a id="sym-2110666"></a>

## _emit_binop_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1880 · function

```
str _emit_binop_expr(self, type_id: str, src_ni: NodeInfo, bindings: _Bindings, _visiting: set)
```

AST · строки 1880–1888

```
1882 Записывает в op значение _TYPE_ID_TO_OP[type_id]
1883 Записывает в ins значение _data_ins(src_ni)
1884 Записывает в left значение self._emit_expr(ins[0], bindings, _visiting) if len(ins) > 0 else '_'
1885 Записывает в right значение self._emit_expr(ins[1], bindings, _visiting) if len(ins) > 1 else '_'
1886 Если op == '-' and left == '0'
1887   Возвращает f'(- {right})'
1888 Возвращает f'({op} {left} {right})'
```

<a id="sym-2110667"></a>

## _emit_not_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1890 · function

```
str _emit_not_expr(self, src_ni: NodeInfo, bindings: _Bindings, _visiting: set)
```

AST · строки 1890–1893

```
1891 Записывает в ins значение _data_ins(src_ni)
1892 Записывает в operand значение self._emit_expr(ins[0], bindings, _visiting) if ins else '_'
1893 Возвращает f'(not {operand})'
```

<a id="sym-2110668"></a>

## _emit_select_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1895 · function

```
str _emit_select_expr(self, src_ni: NodeInfo, bindings: _Bindings, _visiting: set)
```

AST · строки 1895–1902

```
1896 Записывает в ins значение _data_ins(src_ni)
1897 Записывает в cond_pin, value_pins значение _select_pins(ins)
1898 Записывает в cond значение self._emit_expr(cond_pin, bindings, _visiting) if cond_pin else 'true'
1900 Записывает в a значение self._emit_expr(value_pins[1], bindings, _visiting) if len(value_pins) > 1 else '_'
1901 Записывает в b значение self._emit_expr(value_pins[0], bindings, _visiting) if len(value_pins) > 0 else '_'
1902 Возвращает f'(select {cond} {a} {b})'
```

<a id="sym-2110669"></a>

## _emit_component_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1904 · function

```
str _emit_component_expr(self, type_id: str, src_ni: NodeInfo, src_pin: PinInfo, bindings: _Bindings, _visiting: set)
```

AST · строки 1904–1909

```
1906 Записывает в attr значение _COMP_REV[(type_id, src_pin.name)]
1907 Записывает в ins значение _data_ins(src_ni)
1908 Записывает в obj_expr значение self._emit_expr(ins[0], bindings, _visiting) if ins else '_'
1909 Возвращает f'(.{attr} {obj_expr})'
```

<a id="sym-2110670"></a>

## _emit_source_expr

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1911 · function

```
str _emit_source_expr(self, src_node: unreal.EdGraphNode, src_ni: NodeInfo, output_idx: int, bindings: _Bindings, _visiting: set | None = None)
```

AST · строки 1911–1954

```
1914 Операция — """Emit the DSL expression produced by *src_node*'s output at *output_idx*."""
1915 Записывает в src_pin значение src_ni.output_pins[output_idx]
1916 Записывает в key значение (src_node, output_idx)
1917 Если key in bindings
1918   Возвращает bindings[key]
1920 Если _visiting is None
1921   Записывает в _visiting значение set()
1922 Если key in _visiting
1923   Выбрасывает исключение — raise RuntimeError( f'Cycle detected in data-flow graph at "{src_ni.type_id}" — graph is malformed.')
1925 Записывает в _visiting значение _visiting | {key}
1927 Записывает в type_id значение self._expand_type_id(src_ni.type_id)
1929 Если type_id in (_SELF_REF, _SELF_REF_ALT)
1930   Возвращает 'self'
1933 Если type_id in _MAKE_LITERAL_COLLAPSED
1934   Записывает в ins значение _data_ins(src_ni)
1935   Если ins and not ins[0].connected_pins
1936     Возвращает _format_pin_default(ins[0].value, ins[0].type_id)
1938 Если type_id in _TYPE_ID_TO_OP
1939   Возвращает self._emit_binop_expr(type_id, src_ni, bindings, _visiting)
1941 Если type_id == _NOT_BOOLEAN
1942   Возвращает self._emit_not_expr(src_ni, bindings, _visiting)
1944 Если type_id == _SELECT_NODE
1945   Возвращает self._emit_select_expr(src_ni, bindings, _visiting)
1947 Записывает в comp_key значение (type_id, src_pin.name)
1948 Если comp_key in _COMP_REV
1949   Возвращает self._emit_component_expr(type_id, src_ni, src_pin, bindings, _visiting)
1951 Записывает в ins значение _strip_implicit_self(_data_ins(src_ni))
1952 Записывает в args значение [self._emit_expr(p, bindings, _visiting) for p in ins]
1953 Записывает в args значение self._strip_trailing_defaults(args, ins, type_id)
1954 Возвращает f'({" ".join([type_id] + args)})'
```

<a id="sym-2110671"></a>

## _unwrap_dec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1956 · function

```
str|None _unwrap_dec(self, last_pin: PinInfo, bindings: _Bindings)
```

AST · строки 1956–1984

```
1957 Операция — """If *last_pin* is wired to (A - 1), return the DSL expression for A; else None.

    Cancels the -1/+1 pair written by the transpiler for non-literal range stops so
    that (for i (range expr) ...) round-trips without the noise of (range (+ (- expr 1) 1)).
    """
1962 Если not last_pin.connected_pins
1963   Возвращает None
1964 Записывает в src_pid значение last_pin.connected_pins[0]
1965 Записывает в src_node значение src_pid.node
1966 Записывает в src_ni значение self._get_node_info(src_node)
1967 Если src_ni.type_id not in _SUBTRACT_TYPE_IDS
1968   Возвращает None
1969 Записывает в ins значение _data_ins(src_ni)
1970 Если len(ins) < 2
1971   Возвращает None
1972 Записывает в b_pin значение ins[1]
1973 Записывает в b_is_one значение False
1974 Если not b_pin.connected_pins
1975   Записывает в b_is_one значение (b_pin.value == '1')
1976 Иначе
1977   Записывает в b_src_pid значение b_pin.connected_pins[0]
1978   Записывает в b_src_ni значение self._get_node_info(b_src_pid.node)
1979   Если b_src_ni.type_id in _MAKE_LITERAL_COLLAPSED
1980     Записывает в b_ins значение _data_ins(b_src_ni)
1981     Записывает в b_is_one значение bool(b_ins and not b_ins[0].connected_pins and b_ins[0].value == '1')
1982 Если not b_is_one
1983   Возвращает None
1984 Возвращает self._emit_expr(ins[0], bindings)
```

<a id="sym-2110672"></a>

## _expand_type_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 1986 · function

```
str _expand_type_id(self, type_id: str)
```

AST · строки 1986–1998

```
1987 Операция — """Resolve a '|Name' NodeInfo type_id to its canonical 'Category|Name' create-node form."""
1988 Если not type_id.startswith('|') or self._find_node_types_fn is None
1989   Возвращает type_id
1990 Записывает в lower значение type_id.lower()
1991 Записывает в candidates значение [t for t in self._find_node_types_fn(self._graph, type_id, []) if t.lower().endswith(lower)]
1993 Если not candidates
1994   Возвращает type_id
1995 Записывает в variables значение [t for t in candidates if t.startswith('Variables|')]
1996 Записывает в components значение [t for t in candidates if t.startswith('Components|')]
1997 Записывает в preferred значение variables or components
1998 Возвращает (preferred or candidates)[0]
```

<a id="sym-2110673"></a>

## _get_schema_defaults

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2000 · function

```
dict[str,str] _get_schema_defaults(self, type_id: str)
```

AST · строки 2000–2013

```
2001 Операция — """Return {pin_name → default_value} for *type_id*, fetched once and cached."""
2002 Если type_id in self._type_defaults
2003   Возвращает self._type_defaults[type_id]
2004 Если self._get_node_type_pins is None
2005   Записывает в self._type_defaults[type_id] значение {}
2006   Возвращает {}
2007 Защищённый блок — try
2008   Записывает в ni значение self._get_node_type_pins(self._graph, type_id)
2009   Записывает в defaults значение {p.name: p.value for p in _data_ins(ni)}
2010   Обработчик исключения — except Exception
2011     Записывает в defaults значение {}
2012 Записывает в self._type_defaults[type_id] значение defaults
2013 Возвращает defaults
```

<a id="sym-2110674"></a>

## _strip_trailing_defaults

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2015 · function

```
list[str] _strip_trailing_defaults(self, args: list[str], ins: list[PinInfo], type_id: str)
```

AST · строки 2015–2032

```
2017 Операция — """Remove trailing args whose unconnected pin values match the schema default."""
2018 Записывает в defaults значение self._get_schema_defaults(type_id)
2019 Если not defaults
2020   Возвращает args
2021 Записывает в result значение list(args)
2022 Цикл с условием — while len(result) > 1
2023   Записывает в pin значение ins[len(result) - 1]
2024   Если pin.connected_pins
2025     Выходит из ближайшего цикла или switch — break
2026   Записывает в schema_default значение defaults.get(pin.name)
2027   Если schema_default is None
2028     Выходит из ближайшего цикла или switch — break
2029   Если _format_pin_default(pin.value, pin.type_id) != _format_pin_default(schema_default, pin.type_id)
2030     Выходит из ближайшего цикла или switch — break
2031   Вызывает result.pop()
2032 Возвращает result
```

<a id="sym-2110675"></a>

## _walk_pure_inputs_of

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2034 · function

```
None _walk_pure_inputs_of(self, pin: PinInfo, seen: set)
```

AST · строки 2034–2055

```
2035 Операция — """Recursively collect (node, output_idx) keys from the pure input subgraph of *pin*."""
2036 Если not pin.connected_pins
2037   Завершает вызов без значения
2038 Записывает в src_pid значение pin.connected_pins[0]
2039 Записывает в src_node значение src_pid.node
2040 Записывает в src_ni значение self._get_node_info(src_node)
2041 Записывает в src_node, src_ni, src_pid, halted значение _follow_reroutes( src_node, src_ni, src_pid, self._get_node_info, raise_on_cycle=False)
2043 Если halted
2044   Завершает вызов без значения
2045 Записывает в all_pins значение list(src_ni.input_pins) + list(src_ni.output_pins)
2046 Если any(p.type_id == EXEC_TYPE for p in all_pins)
2047   Завершает вызов без значения
2048 Записывает в key значение (src_node, src_pid.index_id)
2049 Если key in seen
2050   Завершает вызов без значения
2051 Вызывает seen.add(key)
2052 Если src_ni.type_id in _MAKE_LITERAL_COLLAPSED
2053   Завершает вызов без значения
2054 Цикл — for in_pin in _data_ins(src_ni)
2055   Вызывает self._walk_pure_inputs_of(in_pin, seen)
```

<a id="sym-2110676"></a>

## _collect_shared_pure_outputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2057 · function

```
set[tuple] _collect_shared_pure_outputs(self, entry: unreal.EdGraphNode)
```

AST · строки 2057–2082

```
2058 Операция — """Return pure-node output keys consumed by 2+ exec-side nodes in *entry*'s chain."""
2059 Обновляет exec_nodes операцией : list = с []
2060 Обновляет visited_exec операцией : set = с set()
2061 Обновляет queue операцией : collections.deque = с collections.deque([entry])
2062 Цикл с условием — while queue
2063   Записывает в node значение queue.popleft()
2064   Если node in visited_exec
2065     Переходит к следующей итерации — continue
2066   Вызывает visited_exec.add(node)
2067   Вызывает exec_nodes.append(node)
2068   Записывает в ni значение self._get_node_info(node)
2069   Цикл — for ep in ni.output_pins
2070     Если ep.type_id == EXEC_TYPE and ep.connected_pins
2071       Вызывает queue.append(ep.connected_pins[0].node)
2073 Обновляет ref_count операцией : collections.Counter = с collections.Counter()
2074 Цикл — for exec_node in exec_nodes
2075   Записывает в ni значение self._get_node_info(exec_node)
2076   Обновляет seen_keys операцией : set = с set()
2077   Цикл — for pin in _data_ins(ni)
2078     Вызывает self._walk_pure_inputs_of(pin, seen_keys)
2079   Цикл — for k in seen_keys
2080     Обновляет ref_count[k] операцией += с 1
2082 Возвращает {k for k, count in ref_count.items() if count >= 2}
```

<a id="sym-2110677"></a>

## _topo_sort_hoisted

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2084 · function

```
list _topo_sort_hoisted(self, shared_keys: set)
```

AST · строки 2084–2115

```
2085 Операция — """Return *shared_keys* in dependency order (deps before dependents)."""
2086 Обновляет result операцией : list = с []
2087 Обновляет visited операцией : set = с set()
2093 Цикл — for start in sorted(shared_keys, key=lambda k: k[0].get_path_name())
2094   Если start in visited
2095     Переходит к следующей итерации — continue
2096   Обновляет stack операцией : list = с [(start, False)]
2097   Цикл с условием — while stack
2098     Записывает в key, processed значение stack.pop()
2099     Если processed
2100       Если key not in visited
2101         Вызывает visited.add(key)
2102         Вызывает result.append(key)
2103       Переходит к следующей итерации — continue
2104     Если key in visited
2105       Переходит к следующей итерации — continue
2106     Вызывает stack.append((key, True))
2107     Записывает в node, idx значение key
2108     Записывает в ni значение self._get_node_info(node)
2109     Цикл — for pin in _data_ins(ni)
2110       Если pin.connected_pins
2111         Записывает в dep_key значение (pin.connected_pins[0].node, pin.connected_pins[0].index_id)
2112         Если dep_key in shared_keys and dep_key not in visited
2113           Вызывает stack.append((dep_key, False))
2115 Возвращает result
```

<a id="sym-2110678"></a>

## _find_join_node

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2121 · function

```
unreal.EdGraphNode|None _find_join_node(self, then_node: unreal.EdGraphNode | None, else_node: unreal.EdGraphNode | None)
```

AST · строки 2121–2150

```
2123 Операция — """Return the first exec node reachable from both branch sides (the join/post-dominator)."""
2124 Если then_node is None or else_node is None
2125   Возвращает None
2126 Обновляет then_reachable операцией : set = с set()
2127 Обновляет queue операцией : collections.deque = с collections.deque([then_node])
2128 Цикл с условием — while queue
2129   Записывает в n значение queue.popleft()
2130   Если n is None or n in then_reachable
2131     Переходит к следующей итерации — continue
2132   Вызывает then_reachable.add(n)
2133   Записывает в ni значение self._get_node_info(n)
2134   Цикл — for pin in ni.output_pins
2135     Если pin.type_id == EXEC_TYPE and pin.connected_pins
2136       Вызывает queue.append(pin.connected_pins[0].node)
2137 Обновляет bfs_visited операцией : set = с set()
2138 Записывает в queue значение collections.deque([else_node])
2139 Цикл с условием — while queue
2140   Записывает в n значение queue.popleft()
2141   Если n is None or n in bfs_visited
2142     Переходит к следующей итерации — continue
2143   Вызывает bfs_visited.add(n)
2144   Если n in then_reachable
2145     Возвращает n
2146   Записывает в ni значение self._get_node_info(n)
2147   Цикл — for pin in ni.output_pins
2148     Если pin.type_id == EXEC_TYPE and pin.connected_pins
2149       Вызывает queue.append(pin.connected_pins[0].node)
2150 Возвращает None
```

<a id="sym-2110679"></a>

## _emit_stmts

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2152 · function

```
None _emit_stmts(self, node: unreal.EdGraphNode, state: _EmitState, *, break_node: unreal.EdGraphNode | None = None, stop_node: unreal.EdGraphNode | None = None)
```

AST · строки 2152–2223

```
2155 Операция — """Walk the exec chain from *node* and append DSL statement lines to *state.lines*.

    Loop invariant: each iteration either sets `node` to the next exec node and
    `continue`s, or `return`s (nothing more to emit on this path).
    Each emitter that has a natural continuation returns the next node; emitters that
    terminate exec flow (sequence, switch, multi-exec) return None.
    """
2162 Цикл с условием — while node is not None
2163   Если stop_node is not None and node is stop_node
2164     Завершает вызов без значения
2165   Если break_node is not None and node is break_node
2166     Вызывает state.lines.append(_SForm(f'{state.pad()}(break', []))
2167     Завершает вызов без значения
2168   Если node in state.ctx.exec_visited
2169     Завершает вызов без значения
2170   Вызывает state.ctx.exec_visited.add(node)
2171   Записывает в ni значение self._get_node_info(node)
2172   Записывает в type_id значение ni.type_id
2174   Если type_id == _RETURN_NODE
2175     Вызывает self._emit_return(ni, state)
2176     Завершает вызов без значения
2178   Если type_id == _BRANCH
2179     Записывает в node значение self._emit_branch(node, ni, state, stop_node=stop_node)
2180     Переходит к следующей итерации — continue
2182   Если type_id in (_FOR_LOOP_BREAK, _FOR_EACH_BREAK, _FOR_EACH_ARRAY_BREAK)
2183     Записывает в emit_fn значение self._emit_for if type_id == _FOR_LOOP_BREAK else self._emit_for_each
2184     Записывает в node значение emit_fn(node, ni, state, break_node=node)
2185     Переходит к следующей итерации — continue
2187   Если type_id == _FOR_LOOP
2188     Записывает в node значение self._emit_for(node, ni, state)
2189     Переходит к следующей итерации — continue
2191   Если type_id in (_FOR_EACH_LOOP, _FOR_EACH_LOOP_ARRAY)
2192     Записывает в node значение self._emit_for_each(node, ni, state)
2193     Переходит к следующей итерации — continue
2195   Если type_id == _WHILE
2196     Записывает в node значение self._emit_while(node, ni, state)
2197     Переходит к следующей итерации — continue
2199   Если type_id == _MULTI_GATE
2200     Выбрасывает исключение — raise RuntimeError( 'MultiGate cannot be decompiled: it fires one branch per call.')
2203   Если type_id == _SEQUENCE
2204     Вызывает self._emit_sequence(node, ni, state)
2205     Завершает вызов без значения
2207   Если type_id == _REROUTE_NODE
2208     Записывает в exec_out значение next( (p for p in ni.output_pins if p.type_id == EXEC_TYPE and p.connected_pins), None)
2211     Записывает в node значение exec_out.connected_pins[0].node if exec_out else None
2212     Переходит к следующей итерации — continue
2214   Если type_id.startswith(_SWITCH_PFX)
2215     Вызывает self._emit_switch(node, ni, state)
2216     Завершает вызов без значения
2218   Записывает в non_then_exec значение [p for p in ni.output_pins if p.type_id == EXEC_TYPE and p.name != _PIN_THEN and p.connected_pins]
2220   Если non_then_exec
2221     Вызывает self._emit_multi_exec_call(node, ni, state)
2222     Завершает вызов без значения
2223   Записывает в node значение self._emit_call_stmt(node, ni, state)
```

<a id="sym-2110680"></a>

## _build_cont_forms

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2225 · function

```
list _build_cont_forms(self, exec_conts: list[tuple[str, unreal.EdGraphNode]], state: _EmitState)
```

AST · строки 2225–2234

```
2227 Операция — """Build (: PinName ...) _SForm children for exec continuations."""
2228 Записывает в cont_pad значение '  ' * (state.indent + 1)
2229 Записывает в children значение []
2230 Цикл — for pin_name, cont_node in exec_conts
2231   Записывает в cont_state значение state.child(2)
2232   Вызывает self._emit_stmts(cont_node, cont_state)
2233   Вызывает children.append(cont_state.make_form(f'{cont_pad}(:{_format_pin_name(pin_name)}'))
2234 Возвращает children
```

<a id="sym-2110681"></a>

## _emit_multi_exec_call

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2236 · function

```
None _emit_multi_exec_call(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2236–2254

```
2238 Операция — """Emit a node call with named exec continuations into *state.lines*."""
2239 Записывает в inner значение self._build_call_inner(ni, state.bindings)
2241 Записывает в assigned значение self._collect_assigned_outputs(node, ni, state)
2243 Записывает в exec_conts значение [ (p.name, p.connected_pins[0].node) for p in ni.output_pins if p.type_id == EXEC_TYPE and p.connected_pins ]
2249 Записывает в cont_forms значение self._build_cont_forms(exec_conts, state)
2250 Если assigned
2251   Записывает в lhs значение ('(' + ' '.join(assigned) + ')') if len(assigned) > 1 else assigned[0]
2252   Вызывает state.lines.append(_SForm(f'{state.pad()}(bind {lhs} ({inner})', cont_forms))
2253 Иначе
2254   Вызывает state.lines.append(_SForm(f'{state.pad()}({inner}', cont_forms))
```

<a id="sym-2110682"></a>

## _collect_assigned_outputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2256 · function

```
list[str] _collect_assigned_outputs(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2256–2268

```
2258 Операция — """Collect output pins that need binding, allocate names, and update *state.bindings*."""
2259 Обновляет assigned операцией : list[str] = с []
2260 Цикл — for idx, pin in enumerate(ni.output_pins)
2261   Если pin.type_id == EXEC_TYPE or pin.name == 'OutputDelegate'
2262     Переходит к следующей итерации — continue
2263   Записывает в key значение (node, idx)
2264   Если key in state.ctx.needed_outputs
2265     Записывает в name значение self._alloc_tmp(pin, state.bindings)
2266     Записывает в state.bindings[key] значение name
2267     Вызывает assigned.append(name)
2268 Возвращает assigned
```

<a id="sym-2110683"></a>

## _build_call_inner

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2270 · function

```
str _build_call_inner(self, ni: NodeInfo, bindings: _Bindings)
```

AST · строки 2270–2276

```
2271 Операция — """Build 'TypeId arg1 arg2 ...' for a node call in exec-statement context."""
2272 Записывает в type_id значение self._expand_type_id(ni.type_id)
2273 Записывает в ins значение _strip_implicit_self(_data_ins(ni))
2274 Записывает в args значение [self._emit_expr(p, bindings) for p in ins]
2275 Записывает в args значение self._strip_trailing_defaults(args, ins, type_id)
2276 Возвращает ' '.join([type_id] + args)
```

<a id="sym-2110684"></a>

## _emit_call_stmt

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2278 · function

```
unreal.EdGraphNode|None _emit_call_stmt(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2278–2291

```
2280 Операция — """Emit a single call statement (or bind form) for *ni*; return the next exec node."""
2281 Записывает в inner значение self._build_call_inner(ni, state.bindings)
2283 Записывает в assigned значение self._collect_assigned_outputs(node, ni, state)
2285 Если assigned
2286   Записывает в lhs значение ('(' + ' '.join(assigned) + ')') if len(assigned) > 1 else assigned[0]
2287   Вызывает state.lines.append(_SForm(f'{state.pad()}(bind {lhs} ({inner}', [], close_count=2))
2288 Иначе
2289   Вызывает state.lines.append(_SForm(f'{state.pad()}({inner}', []))
2291 Возвращает self._follow_exec_named(ni, _PIN_THEN)
```

<a id="sym-2110685"></a>

## _emit_return

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2293 · function

```
None _emit_return(self, ni: NodeInfo, state: _EmitState)
```

AST · строки 2293–2302

```
2294 Операция — """Emit a (return ...) statement for *ni* into *state.lines*."""
2295 Записывает в ins значение _data_ins(ni)
2296 Если not ins
2297   Вызывает state.lines.append(_SForm(f'{state.pad()}(return', []))
2298 Иначе, если len(ins) == 1
2299   Вызывает state.lines.append(_SForm(f'{state.pad()}(return {self._emit_expr(ins[0], state.bindings)}', []))
2300 Иначе
2301   Записывает в vals значение ' '.join(self._emit_expr(p, state.bindings) for p in ins)
2302   Вызывает state.lines.append(_SForm(f'{state.pad()}(return {vals}', []))
```

<a id="sym-2110686"></a>

## _emit_branch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2304 · function

```
unreal.EdGraphNode|None _emit_branch(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState, *, stop_node: unreal.EdGraphNode | None = None)
```

AST · строки 2304–2350

```
2307 Операция — """Emit an (if ...) or (if ... (elif ...)) form for a Branch node into *state.lines*.

    Returns the join node (first exec node after both branches converge), or None.
    """
2311 Записывает в cond_pin значение next((p for p in ni.input_pins if p.name == _PIN_CONDITION), None)
2312 Записывает в cond_expr значение self._emit_expr(cond_pin, state.bindings) if cond_pin else 'true'
2314 Записывает в then_node значение self._follow_exec_named(ni, _PIN_THEN)
2315 Записывает в else_node значение self._follow_exec_named(ni, _PIN_ELSE)
2317 Записывает в join_node значение self._find_join_node(then_node, else_node)
2318 Записывает в inner_stop значение join_node if join_node is not None else stop_node
2320 Записывает в then_state значение state.child()
2321 Если then_node
2322   Вызывает self._emit_stmts(then_node, then_state, stop_node=inner_stop)
2324 Если (else_node and else_node is not join_node and self._get_node_info(else_node).type_id == _BRANCH and else_node not in state.ctx.exec_visited)
2328   Записывает в elif_form значение self._build_elif_lines(else_node, state.child(1), stop_node=inner_stop)
2329   Записывает в then_children значение then_state.lines or [_placeholder(then_state.pad())]
2330   Вызывает state.lines.append(_SForm(f'{state.pad()}(if {cond_expr}', then_children + [elif_form]))
2331 Иначе, если else_node and else_node is not join_node
2332   Если not then_state.lines
2335     Записывает в flipped_state значение state.child()
2336     Вызывает self._emit_stmts(else_node, flipped_state, stop_node=inner_stop)
2337     Если flipped_state.lines
2338       Вызывает state.lines.append(flipped_state.make_form(f'{state.pad()}(if {_invert_expr(cond_expr)}'))
2339       Возвращает join_node
2340   Записывает в else_state значение state.child(2)
2341   Вызывает self._emit_stmts(else_node, else_state, stop_node=inner_stop)
2342   Записывает в else_children значение else_state.lines or [_placeholder(else_state.pad())]
2343   Записывает в else_form значение _SForm(f'{state.pad()}  (else', else_children)
2344   Записывает в then_children значение then_state.lines or [_placeholder(then_state.pad())]
2345   Вызывает state.lines.append(_SForm(f'{state.pad()}(if {cond_expr}', then_children + [else_form]))
2346 Иначе
2347   Записывает в then_children значение then_state.lines or [_placeholder(then_state.pad())]
2348   Вызывает state.lines.append(_SForm(f'{state.pad()}(if {cond_expr}', then_children))
2350 Возвращает join_node
```

<a id="sym-2110687"></a>

## _build_elif_lines

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2352 · function

```
'_SForm' _build_elif_lines(self, node: unreal.EdGraphNode, state: _EmitState, *, stop_node: unreal.EdGraphNode | None = None)
```

AST · строки 2352–2381

```
2354 Операция — """Recursively build an (elif ...) _SForm for a Branch node in an elif chain."""
2355 Вызывает state.ctx.exec_visited.add(node)
2356 Записывает в ni значение self._get_node_info(node)
2357 Записывает в cond_pin значение next((p for p in ni.input_pins if p.name == _PIN_CONDITION), None)
2358 Записывает в cond_expr значение self._emit_expr(cond_pin, state.bindings) if cond_pin else 'true'
2360 Записывает в then_node значение self._follow_exec_named(ni, _PIN_THEN)
2361 Записывает в else_node значение self._follow_exec_named(ni, _PIN_ELSE)
2363 Записывает в then_state значение state.child()
2364 Если then_node
2365   Вызывает self._emit_stmts(then_node, then_state, stop_node=stop_node)
2366 Записывает в then_children значение then_state.lines or [_placeholder(then_state.pad())]
2368 Если (else_node and else_node is not stop_node and self._get_node_info(else_node).type_id == _BRANCH and else_node not in state.ctx.exec_visited)
2372   Записывает в elif_form значение self._build_elif_lines(else_node, state.child(1), stop_node=stop_node)
2373   Возвращает _SForm(f'{state.pad()}(elif {cond_expr}', then_children + [elif_form])
2374 Иначе, если else_node and else_node is not stop_node
2375   Записывает в else_state значение state.child(2)
2376   Вызывает self._emit_stmts(else_node, else_state, stop_node=stop_node)
2377   Записывает в else_children значение else_state.lines or [_placeholder(else_state.pad())]
2378   Записывает в else_form значение _SForm(f'{state.pad()}  (else', else_children)
2379   Возвращает _SForm(f'{state.pad()}(elif {cond_expr}', then_children + [else_form])
2381 Возвращает _SForm(f'{state.pad()}(elif {cond_expr}', then_children)
```

<a id="sym-2110688"></a>

## _emit_sequence

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2383 · function

```
None _emit_sequence(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2383–2388

```
2385 Операция — """Emit all exec branches of a Sequence node sequentially into *state.lines*."""
2386 Цикл — for pin in ni.output_pins
2387   Если pin.type_id == EXEC_TYPE and pin.connected_pins
2388     Вызывает self._emit_stmts(pin.connected_pins[0].node, state)
```

<a id="sym-2110689"></a>

## _collect_loop_body_lines

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2390 · function

```
list _collect_loop_body_lines(self, ni: NodeInfo, state: _EmitState, *, break_node: unreal.EdGraphNode | None = None)
```

AST · строки 2390–2397

```
2392 Операция — """Collect DSL lines for a loop body, returning a placeholder if empty."""
2393 Записывает в body_state значение state.child()
2394 Записывает в body_node значение self._follow_exec_named(ni, _PIN_LOOP_BODY)
2395 Если body_node
2396   Вызывает self._emit_stmts(body_node, body_state, break_node=break_node)
2397 Возвращает body_state.lines or [_placeholder(body_state.pad())]
```

<a id="sym-2110690"></a>

## _emit_for

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2399 · function

```
unreal.EdGraphNode|None _emit_for(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState, *, break_node: unreal.EdGraphNode | None = None)
```

AST · строки 2399–2421

```
2401 Операция — """Emit a (for var (range ...) body...) form for a ForLoop node; return next exec node."""
2402 Записывает в first_pin значение next((p for p in ni.input_pins if p.name == _PIN_FIRST_IDX), None)
2403 Записывает в last_pin значение next((p for p in ni.input_pins if p.name == _PIN_LAST_IDX), None)
2404 Записывает в first_expr значение self._emit_expr(first_pin, state.bindings) if first_pin else '0'
2405 Записывает в last_expr значение self._emit_expr(last_pin, state.bindings) if last_pin else '0'
2406 Записывает в stop_expr значение (self._unwrap_dec(last_pin, state.bindings) if last_pin else None) \ or _increment_expr(last_expr)
2409 Записывает в idx_var значение '_'
2410 Цикл — for out_idx, pin in enumerate(ni.output_pins)
2411   Если pin.name == _PIN_INDEX
2412     Записывает в key значение (node, out_idx)
2413     Если key in state.ctx.needed_outputs
2414       Записывает в idx_var значение self._alloc_tmp(pin, state.bindings)
2415       Записывает в state.bindings[key] значение idx_var
2416     Выходит из ближайшего цикла или switch — break
2418 Записывает в range_str значение f'(range {stop_expr})' if first_expr == '0' else f'(range {first_expr} {stop_expr})'
2419 Записывает в body_lines значение self._collect_loop_body_lines(ni, state, break_node=break_node)
2420 Вызывает state.lines.append(_SForm(f'{state.pad()}(for {idx_var} {range_str}', body_lines))
2421 Возвращает self._follow_exec_named(ni, _PIN_COMPLETED)
```

<a id="sym-2110691"></a>

## _emit_for_each

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2423 · function

```
unreal.EdGraphNode|None _emit_for_each(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState, *, break_node: unreal.EdGraphNode | None = None)
```

AST · строки 2423–2440

```
2425 Операция — """Emit a (for var array body...) form for a ForEachLoop node; return next exec node."""
2426 Записывает в array_pin значение next((p for p in ni.input_pins if p.name == _PIN_ARRAY), None)
2427 Записывает в array_expr значение self._emit_expr(array_pin, state.bindings) if array_pin else '_'
2429 Записывает в elem_var значение '_'
2430 Цикл — for out_idx, pin in enumerate(ni.output_pins)
2431   Если pin.name == _PIN_ARRAY_ELEM
2432     Записывает в key значение (node, out_idx)
2433     Если key in state.ctx.needed_outputs
2434       Записывает в elem_var значение self._alloc_tmp(pin, state.bindings)
2435       Записывает в state.bindings[key] значение elem_var
2436     Выходит из ближайшего цикла или switch — break
2438 Записывает в body_lines значение self._collect_loop_body_lines(ni, state, break_node=break_node)
2439 Вызывает state.lines.append(_SForm(f'{state.pad()}(for {elem_var} {array_expr}', body_lines))
2440 Возвращает self._follow_exec_named(ni, _PIN_COMPLETED)
```

<a id="sym-2110692"></a>

## _emit_switch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2442 · function

```
None _emit_switch(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2442–2455

```
2443 Операция — """Emit a (switch TypeId value (:Case ...)) form for a Switch node into *state.lines*."""
2444 Записывает в type_id значение ni.type_id
2445 Записывает в ins значение _data_ins(ni)
2446 Записывает в val_expr значение self._emit_expr(ins[0], state.bindings) if ins else '_'
2448 Записывает в exec_conts значение [ (p.name, p.connected_pins[0].node) for p in ni.output_pins if p.type_id == EXEC_TYPE and p.connected_pins ]
2454 Записывает в cont_forms значение self._build_cont_forms(exec_conts, state)
2455 Вызывает state.lines.append(_SForm(f'{state.pad()}(switch {type_id} {val_expr}', cont_forms))
```

<a id="sym-2110693"></a>

## _emit_while

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2457 · function

```
unreal.EdGraphNode|None _emit_while(self, node: unreal.EdGraphNode, ni: NodeInfo, state: _EmitState)
```

AST · строки 2457–2464

```
2459 Операция — """Emit a (while cond body...) form for a WhileLoop node; return next exec node."""
2460 Записывает в cond_pin значение next((p for p in ni.input_pins if p.name == _PIN_CONDITION), None)
2461 Записывает в cond_expr значение self._emit_expr(cond_pin, state.bindings) if cond_pin else 'true'
2462 Записывает в body_lines значение self._collect_loop_body_lines(ni, state)
2463 Вызывает state.lines.append(_SForm(f'{state.pad()}(while {cond_expr}', body_lines))
2464 Возвращает self._follow_exec_named(ni, _PIN_COMPLETED)
```

<a id="sym-2110694"></a>

## decompile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_dsl.py, строка 2470 · function

```
str decompile(self)
```

AST · строки 2470–2530

```
2471 Операция — """Decompile the graph into an S-expression DSL string."""
2472 Записывает в entry_nodes значение sorted( self._find_entry_nodes(), key=lambda n: self._get_node_info(n).position.y, )
2476 Записывает в needed_outputs значение self._collect_needed_outputs(entry_nodes)
2478 Обновляет lines операцией : list[str] = с []
2479 Цикл — for entry in entry_nodes
2480   Записывает в ni значение self._get_node_info(entry)
2481   Записывает в name значение ni.type_id[len(_EVENT_PFX):] if ni.type_id.startswith(_EVENT_PFX) else ni.type_id.split('|')[-1]
2482   Записывает в params значение [p.name for p in ni.output_pins if p.type_id != EXEC_TYPE and p.name != 'OutputDelegate']
2485   Обновляет bindings операцией : _Bindings = с {}
2486   Цикл — for idx, pin in enumerate(ni.output_pins)
2487     Если pin.type_id != EXEC_TYPE and pin.name != 'OutputDelegate'
2488       Записывает в bindings[(entry, idx)] значение pin.name
2490   Записывает в is_fn значение ni.type_id.startswith('|') and not ni.type_id.startswith(_EVENT_PFX)
2492   Если is_fn
2493     Записывает в params_str значение '(' + ' '.join(params) + ')'
2494     Вызывает lines.append(f'(fn {name} {params_str}')
2495   Иначе, если params
2496     Записывает в params_str значение '(' + ' '.join(params) + ')'
2497     Вызывает lines.append(f'(event {name} {params_str}')
2498   Иначе
2499     Вызывает lines.append(f'(event {name}')
2502   Записывает в hoisted_keys значение self._collect_shared_pure_outputs(entry)
2503   Записывает в sorted_hoisted значение self._topo_sort_hoisted(hoisted_keys)
2504   Обновляет hoisted_lines операцией : list[str] = с []
2505   Цикл — for key in sorted_hoisted
2506     Записывает в h_node, h_idx значение key
2507     Записывает в h_ni значение self._get_node_info(h_node)
2508     Записывает в h_pin значение h_ni.output_pins[h_idx]
2509     Записывает в varname значение self._alloc_tmp(h_pin, bindings)
2510     Записывает в expr значение self._emit_source_expr(h_node, h_ni, h_idx, bindings)
2511     Записывает в bindings[key] значение varname
2512     Вызывает hoisted_lines.append(f'  (bind {varname} {expr})')
2514   Записывает в state значение _EmitState( bindings=bindings, indent=1, lines=[], ctx=_DecompileCtx(exec_visited={entry}, needed_outputs=needed_outputs), )
2520   Записывает в then_node значение self._follow_exec_named(ni, _PIN_THEN)
2521   Если then_node
2522     Вызывает self._emit_stmts(then_node, state)
2524   Записывает в all_body значение hoisted_lines + state.flatten()
2525   Если all_body
2526     Вызывает lines.extend(all_body)
2527   Обновляет lines[-1] операцией += с ')'
2528   Вызывает lines.append('')
2530 Возвращает '\n'.join(lines)
```

<a id="sym-2110695"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 94 · function

```
__init__( self, get_out_pins: Callable, get_connected_pins: Callable, get_pin_owner: Callable, get_node_pos: Callable, set_node_pos: Callable, get_node_size: Callable | None = None, )
```

AST · строки 94–120

```
103 Операция — """
    Args:
        get_out_pins: (node) -> list[pin] — output pins in index order.
        get_connected_pins: (pin) -> list[pin] — input pins connected to this output pin.
        get_pin_owner: (pin) -> node — node that owns this pin.
        get_node_pos: (node) -> (int, int) — current (x, y) position of the node.
        set_node_pos: (node, int, int) -> None — move the node to (x, y).
        get_node_size: (node) -> (int, int) — (width, height) of the node. When provided,
                       column widths and row spacing adapt to actual node dimensions plus
                       COL_PADDING / ROW_PADDING. When omitted, COL_PADDING and ROW_PADDING
                       are used as the full spacing values.
    """
115 Записывает в self._get_out_pins значение get_out_pins
116 Записывает в self._get_connected_pins значение get_connected_pins
117 Записывает в self._get_pin_owner значение get_pin_owner
118 Записывает в self._get_node_pos значение get_node_pos
119 Записывает в self._set_node_pos значение set_node_pos
120 Записывает в self._get_node_size значение get_node_size
```

<a id="sym-2110696"></a>

## arrange

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 122 · function

```
None arrange(self, all_nodes: list[Node], to_arrange: set[Node])
```

AST · строки 122–176

```
123 Операция — """Lays out to_arrange nodes within the context of all_nodes.

    Two-phase algorithm:

    Phase 1 — layout nodes in subgraph.  Each connected component is arranged
    independently using Sugiyama.  Nodes not in to_arrange act as immovable
    anchors; arranged nodes align to them.  For fully-selected components
    (no anchors) the result is translated back to the component's original
    bounding box.

    Phase 2 — layout subgraphs in graph.  Fully-selected components are then
    moved as rigid units so their bounding boxes do not overlap each other.
    Partially-selected components are not touched in this phase (their anchors
    already pin them to the canvas).

    Args:
        all_nodes: Every node in the graph, including anchors outside to_arrange.
        to_arrange: The subset of nodes to reposition.
    """
142 Если len(all_nodes) <= 1
143   Завершает вызов без значения
145 Записывает в node_ids значение {id(n): n for n in all_nodes}
146 Записывает в all_nids значение set(node_ids)
147 Записывает в arrange_ids значение {id(n) for n in to_arrange}
149 Записывает в node_sizes значение ( {id(n): self._get_node_size(n) for n in all_nodes} if self._get_node_size else {} )
154 Записывает в adj значение self._build_adjacency(all_nodes, all_nids)
155 Записывает в components значение self._find_components(all_nids, adj)
157 Обновляет full_comp_nids операцией : list[set[NodeId]] = с []
158 Обновляет fixed_comps операцией : list[set[NodeId]] = с []
160 Цикл — for comp in components
161   Записывает в comp_arrange значение comp & arrange_ids
162   Если comp_arrange
163     Вызывает self._run_sugiyama(comp, comp_arrange, node_ids, node_sizes, adj)
164     Если not (comp - comp_arrange)
165       Вызывает full_comp_nids.append(comp_arrange)
166     Иначе
167       Вызывает fixed_comps.append(comp)
168   Иначе
169     Вызывает fixed_comps.append(comp)
173 Записывает в obstacle_bboxes значение [self._nodes_bbox(comp, node_ids, node_sizes) for comp in fixed_comps]
175 Вызывает self._layout_subgraphs_in_graph(full_comp_nids, obstacle_bboxes, node_ids, node_sizes)
176 Вызывает self._separate_overlapping(arrange_ids, node_ids, node_sizes)
```

<a id="sym-2110697"></a>

## _compute_col_widths

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 178 · function

```
dict[int,int] _compute_col_widths( self, node_ids: dict[NodeId, object], depth: dict[NodeId, int], col_list: list[int], node_sizes: dict[NodeId, tuple[int, int]], )
```

AST · строки 178–191

```
185 Операция — """Returns the width of each column — max node width in that column plus COL_PADDING."""
186 Обновляет col_widths операцией : dict[int, int] = с {col: self.COL_PADDING for col in col_list}
187 Цикл — for nid, col in depth.items()
188   Если nid in node_ids and nid in node_sizes
189     Записывает в w, _ значение node_sizes[nid]
190     Записывает в col_widths[col] значение max(col_widths[col], w + self.COL_PADDING)
191 Возвращает col_widths
```

<a id="sym-2110698"></a>

## _compute_col_x_offsets

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 194 · function

```
dict[int,int] _compute_col_x_offsets(col_list: list[int], col_widths: dict[int, int])
```

AST · строки 194–201

```
195 Операция — """Returns the left-edge X position of each column based on cumulative widths."""
196 Обновляет col_x операцией : dict[int, int] = с {}
197 Записывает в x значение 0
198 Цикл — for col in col_list
199   Записывает в col_x[col] значение x
200   Обновляет x операцией += с col_widths[col]
201 Возвращает col_x
```

<a id="sym-2110699"></a>

## _find_components

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 204 · function

```
list[set[NodeId]] _find_components(all_nids: set[NodeId], adj: _NodeAdjacencyMap)
```

AST · строки 204–233

```
205 Операция — """Returns the weakly-connected components of the graph.

    Treats the directed graph as undirected so a node is in the same component
    as everything it either feeds into or receives from.
    """
210 Обновляет undirected операцией : dict[NodeId, set[NodeId]] = с {nid: set() for nid in all_nids}
211 Цикл — for src, dsts in adj.downstream.items()
212   Цикл — for dst in dsts
213     Вызывает undirected[src].add(dst)
214     Вызывает undirected[dst].add(src)
216 Обновляет visited операцией : set[NodeId] = с set()
217 Обновляет components операцией : list[set[NodeId]] = с []
218 Цикл — for start in all_nids
219   Если start in visited
220     Переходит к следующей итерации — continue
221   Обновляет component операцией : set[NodeId] = с set()
222   Записывает в queue значение collections.deque([start])
223   Цикл с условием — while queue
224     Записывает в nid значение queue.popleft()
225     Если nid in visited
226       Переходит к следующей итерации — continue
227     Вызывает visited.add(nid)
228     Вызывает component.add(nid)
229     Цикл — for neighbour in undirected[nid]
230       Если neighbour not in visited
231         Вызывает queue.append(neighbour)
232   Вызывает components.append(component)
233 Возвращает components
```

<a id="sym-2110700"></a>

## _subset_adj

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 236 · function

```
_NodeAdjacencyMap _subset_adj(pass_nids: set[NodeId], adj: _NodeAdjacencyMap)
```

AST · строки 236–244

```
237 Операция — """Restricts a global adjacency map to a subset of nodes."""
238 Записывает в downstream значение {nid: adj.downstream[nid] & pass_nids for nid in pass_nids}
239 Обновляет incoming операцией : dict[NodeId, int] = с {nid: 0 for nid in pass_nids}
240 Цикл — for src in pass_nids
241   Цикл — for dst in downstream[src]
242     Обновляет incoming[dst] операцией += с 1
243 Записывает в pin_frac значение {k: v for k, v in adj.pin_frac.items() if k[0] in pass_nids and k[1] in pass_nids}
244 Возвращает _NodeAdjacencyMap(downstream, incoming, pin_frac)
```

<a id="sym-2110701"></a>

## _run_sugiyama

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 246 · function

```
None _run_sugiyama( self, pass_nids: set[NodeId], arrange_ids: set[NodeId], node_ids: dict[NodeId, object], node_sizes: dict[NodeId, tuple[int, int]], adj: _NodeAdjacencyMap, )
```

AST · строки 246–283

```
254 Операция — """Runs the full Sugiyama pipeline on a subset of nodes and moves them.

    When anchor nodes are present in the pass (partial-component case) the
    arranged nodes are translated so that their column grid aligns with the
    anchors' actual X positions. When there are no anchors (full-component
    case) a bounding-box translation restores the subgraph to its original
    canvas area.
    """
262 Записывает в pass_adj значение self._subset_adj(pass_nids, adj)
263 Записывает в pass_node_ids значение {nid: node_ids[nid] for nid in pass_nids}
265 Записывает в layers значение self._assign_layers(pass_nids, pass_adj)
266 Записывает в vgraph значение self._insert_dummy_nodes(pass_nids, pass_adj, layers)
267 Обновляет columns операцией : dict[int, list[NodeId]] = с collections.defaultdict(list)
268 Цикл — for nid, col in vgraph.depth.items()
269   Вызывает columns[col].append(nid)
270 Записывает в col_list значение sorted(columns.keys())
271 Записывает в col_order значение { col: sorted( columns[col], key=lambda nid: (self._get_node_pos(node_ids[nid])[1] if nid in node_ids else 0), ) for col in col_list }
278 Записывает в layout значение _ColumnLayout(col_list, col_order)
279 Записывает в col_widths значение self._compute_col_widths(pass_node_ids, layers.depth, layout.col_list, node_sizes)
280 Записывает в col_x значение self._compute_col_x_offsets(layout.col_list, col_widths)
281 Записывает в positions значение self._assign_coordinates(pass_node_ids, arrange_ids, layers, layout, node_sizes)
282 Записывает в anchor_ids значение pass_nids - arrange_ids
283 Вызывает self._translate_to_canvas(arrange_ids, anchor_ids, col_x, layers, positions, node_ids)
```

<a id="sym-2110702"></a>

## _translate_to_canvas

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 285 · function

```
None _translate_to_canvas( self, arrange_ids: set[NodeId], anchor_ids: set[NodeId], col_x: dict[int, int], layers: _NodeDepthMap, positions: dict[NodeId, int], node_ids: dict[NodeId, object], )
```

AST · строки 285–320

```
294 Операция — """Writes computed positions back to the canvas with an origin correction.

    With anchors: shifts the grid so its columns align with the anchors' actual X
    positions (Y stays as computed). Without anchors: translates the entire result
    so the bounding-box top-left matches the original canvas position, preserving
    the subgraph's location for Phase 2 to handle.
    """
301 Если anchor_ids
302   Записывает в x_offsets значение [ self._get_node_pos(node_ids[nid])[0] - col_x[layers.depth[nid]] for nid in anchor_ids if nid in layers.depth ]
306   Записывает в offset_x значение round(sum(x_offsets) / len(x_offsets)) if x_offsets else 0
307   Записывает в offset_y значение 0
308 Иначе
309   Записывает в orig_xs, orig_ys значение zip(*(self._get_node_pos(node_ids[nid]) for nid in arrange_ids))
310   Записывает в result_xs значение [col_x[layers.depth[nid]] for nid in arrange_ids]
311   Записывает в result_ys значение [positions[nid] for nid in arrange_ids]
312   Записывает в offset_x значение min(orig_xs) - min(result_xs)
313   Записывает в offset_y значение min(orig_ys) - min(result_ys)
315 Цикл — for nid in arrange_ids
316   Вызывает self._set_node_pos( node_ids[nid], col_x[layers.depth[nid]] + offset_x, positions[nid] + offset_y, )
```

<a id="sym-2110703"></a>

## _separate_overlapping

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 322 · function

```
None _separate_overlapping( self, arrange_ids: set[NodeId], node_ids: dict[NodeId, object], node_sizes: dict[NodeId, tuple[int, int]], )
```

AST · строки 322–349

```
328 Операция — """Pushes arranged nodes apart so no two nodes visually overlap after layout.

    Processes nodes in ascending (x, y) order — earlier nodes stay put, later ones
    are nudged down. The occupied set is seeded with all non-arranged (anchor) nodes
    so that arranged nodes also avoid landing on top of unmoved neighbours.
    """
334 Обновляет placed операцией : list[tuple[int, int, int, int]] = с [ (*self._get_node_pos(node_ids[nid]), *node_sizes.get(nid, (0, 0))) for nid in node_ids if nid not in arrange_ids ]
338 Записывает в ordered значение sorted(arrange_ids, key=lambda nid: self._get_node_pos(node_ids[nid]))
339 Цикл — for nid in ordered
340   Записывает в x, y значение self._get_node_pos(node_ids[nid])
341   Записывает в w, h значение node_sizes.get(nid, (0, 0))
342   Цикл с условием — while any( x < px + pw + self.COL_PADDING and px < x + max(w, 1) + self.COL_PADDING and y < py + ph + self.ROW_PADDING and py < y + max(h, 1) + self.ROW_PADDING for px, py, pw, ph in placed )
347     Обновляет y операцией += с max(h, 1) + self.ROW_PADDING
348   Вызывает self._set_node_pos(node_ids[nid], x, y)
349   Вызывает placed.append((x, y, w, h))
```

<a id="sym-2110704"></a>

## _nodes_bbox

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 351 · function

```
_BBox _nodes_bbox( self, nids: set[NodeId], node_ids: dict[NodeId, object], node_sizes: dict[NodeId, tuple[int, int]], )
```

AST · строки 351–367

```
357 Операция — """Returns the bounding box for a set of nodes, including padding."""
358 Записывает в xs значение [self._get_node_pos(node_ids[nid])[0] for nid in nids]
359 Записывает в ys значение [self._get_node_pos(node_ids[nid])[1] for nid in nids]
360 Записывает в ws значение [node_sizes.get(nid, (0, 0))[0] for nid in nids]
361 Записывает в hs значение [node_sizes.get(nid, (0, 0))[1] for nid in nids]
362 Возвращает _BBox( x1=min(xs), y1=min(ys), x2=max(x + max(w, 1) for x, w in zip(xs, ws)) + self.COL_PADDING, y2=max(y + max(h, 1) for y, h in zip(ys, hs)) + self.ROW_PADDING, )
```

<a id="sym-2110705"></a>

## _layout_subgraphs_in_graph

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 369 · function

```
None _layout_subgraphs_in_graph( self, full_comp_nids: list[set[NodeId]], obstacle_bboxes: list[_BBox], node_ids: dict[NodeId, object], node_sizes: dict[NodeId, tuple[int, int]], )
```

AST · строки 369–424

```
376 Операция — """Phase 2: align fully-selected subgraphs with their nearest neighbour.

    For each component, finds the nearest already-placed bbox and snaps to
    whichever axis requires less movement:
      - X-column alignment: left edge snapped to neighbour's left edge → clean vertical stacks.
      - Y-row alignment: X kept as-is → neighbour is beside us, not above/below.
    After any X snap, a floor-Y push ensures no vertical overlap.
    """
384 Если not full_comp_nids
385   Завершает вызов без значения
387 Вложенное определение — def _bbox_key(nids):
390 Записывает в sorted_comps значение sorted(full_comp_nids, key=_bbox_key)
391 Обновляет placed операцией : list[_BBox] = с list(obstacle_bboxes)
393 Цикл — for nids in sorted_comps
394   Записывает в bb значение self._nodes_bbox(nids, node_ids, node_sizes)
395   Записывает в w значение bb.x2 - bb.x1
396   Записывает в h значение bb.y2 - bb.y1
398   Записывает в new_x1 значение bb.x1
399   Если placed
400     Записывает в cx значение (bb.x1 + bb.x2) / 2
401     Записывает в cy значение (bb.y1 + bb.y2) / 2
402     Записывает в nearest значение min( placed, key=lambda b: ((b.x1 + b.x2) / 2 - cx) ** 2 + ((b.y1 + b.y2) / 2 - cy) ** 2, )
409     Если abs(nearest.x1 - bb.x1) <= abs(nearest.y1 - bb.y1)
410       Записывает в new_x1 значение nearest.x1
412   Записывает в new_x2 значение new_x1 + w
413   Записывает в floor_y значение max( (b.y2 for b in placed if b.x1 < new_x2 and b.x2 > new_x1), default=bb.y1, )
417   Записывает в target_y значение max(bb.y1, floor_y)
418   Записывает в dx значение new_x1 - bb.x1
419   Записывает в dy значение target_y - bb.y1
420   Если dx or dy
421     Цикл — for nid in nids
422       Записывает в px, py значение self._get_node_pos(node_ids[nid])
423       Вызывает self._set_node_pos(node_ids[nid], px + dx, py + dy)
424   Вызывает placed.append(_BBox(new_x1, target_y, new_x2, target_y + h))
```

<a id="sym-2110706"></a>

## _layout_subgraphs_in_graph::_bbox_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 387 · function

```
_layout_subgraphs_in_graph::_bbox_key(nids)
```

AST · строки 387–389

```
388 Записывает в bb значение self._nodes_bbox(nids, node_ids, node_sizes)
389 Возвращает bb.y1, bb.x1
```

<a id="sym-2110707"></a>

## _build_adjacency

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 426 · function

```
_NodeAdjacencyMap _build_adjacency(self, all_nodes: list[Node], all_nids: set[NodeId])
```

AST · строки 426–452

```
427 Операция — """Walks every node's output pins and builds the downstream graph.

    Returns:
        _NodeAdjacencyMap with downstream, incoming, and pin_frac populated.
    """
432 Обновляет downstream операцией : dict[NodeId, set[NodeId]] = с {nid: set() for nid in all_nids}
433 Обновляет incoming операцией : dict[NodeId, int] = с {nid: 0 for nid in all_nids}
434 Обновляет pin_frac операцией : dict[EdgeKey, float] = с {}
436 Цикл — for node in all_nodes
437   Записывает в src_id значение id(node)
438   Записывает в out_pins значение self._get_out_pins(node)
439   Записывает в n_pins значение len(out_pins)
440   Цикл — for pin_idx, pin in enumerate(out_pins)
441     Записывает в frac значение pin_idx / max(1, n_pins - 1)
442     Цикл — for connected_pin in self._get_connected_pins(pin)
443       Записывает в dst_id значение id(self._get_pin_owner(connected_pin))
444       Если dst_id in all_nids
445         Если dst_id not in downstream[src_id]
446           Вызывает downstream[src_id].add(dst_id)
447           Обновляет incoming[dst_id] операцией += с 1
448         Записывает в key значение (src_id, dst_id)
449         Если key not in pin_frac or frac < pin_frac[key]
450           Записывает в pin_frac[key] значение frac
452 Возвращает _NodeAdjacencyMap(downstream, incoming, pin_frac)
```

<a id="sym-2110708"></a>

## _assign_layers

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 455 · function

```
_NodeDepthMap _assign_layers(all_nids: set[NodeId], adj: _NodeAdjacencyMap)
```

AST · строки 455–481

```
456 Операция — """Assigns each node a column depth via longest-path topological sort.

    Pure source nodes are pulled one column left of their earliest consumer
    so variable getters don't sit unnecessarily far from the nodes they feed.
    """
461 Обновляет depth операцией : dict[NodeId, int] = с {nid: 0 for nid in all_nids}
462 Записывает в remaining значение dict(adj.incoming)
463 Записывает в queue значение collections.deque(nid for nid, count in remaining.items() if count == 0)
464 Цикл с условием — while queue
465   Записывает в nid значение queue.popleft()
466   Цикл — for dst_id in adj.downstream[nid]
467     Записывает в depth[dst_id] значение max(depth[dst_id], depth[nid] + 1)
468     Обновляет remaining[dst_id] операцией -= с 1
469     Если remaining[dst_id] == 0
470       Вызывает queue.append(dst_id)
472 Цикл — for nid in all_nids
473   Если adj.incoming[nid] == 0 and adj.downstream[nid]
474     Записывает в depth[nid] значение max(0, min(depth[dst] for dst in adj.downstream[nid]) - 1)
476 Обновляет upstream операцией : dict[NodeId, set[NodeId]] = с {nid: set() for nid in all_nids}
477 Цикл — for src, dsts in adj.downstream.items()
478   Цикл — for dst in dsts
479     Вызывает upstream[dst].add(src)
481 Возвращает _NodeDepthMap(depth, upstream)
```

<a id="sym-2110709"></a>

## _insert_dummy_nodes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 484 · function

```
_VirtualGraph _insert_dummy_nodes(all_nids: set[NodeId], adj: _NodeAdjacencyMap, layers: _NodeDepthMap)
```

AST · строки 484–519

```
485 Операция — """Replaces edges that span multiple layers with chains of virtual dummy nodes.

    Dummy nodes are negative integers that never exist in the real graph.
    They allow the crossing minimiser to see and resolve tangles at every
    intermediate layer, not just at the endpoints of long edges.
    """
491 Обновляет next_dummy операцией : list[int] = с [-1]
492 Обновляет v_down операцией : dict[NodeId, set[NodeId]] = с {nid: set(adj.downstream[nid]) for nid in all_nids}
493 Обновляет v_up операцией : dict[NodeId, set[NodeId]] = с {nid: set(layers.upstream[nid]) for nid in all_nids}
494 Обновляет v_depth операцией : dict[NodeId, int] = с dict(layers.depth)
495 Обновляет v_frac операцией : dict[EdgeKey, float] = с dict(adj.pin_frac)
497 Цикл — for src in list(all_nids)
498   Цикл — for dst in list(adj.downstream[src])
499     Записывает в span значение layers.depth[dst] - layers.depth[src]
500     Если span <= 1
501       Переходит к следующей итерации — continue
502     Вызывает v_down[src].discard(dst)
503     Вызывает v_up[dst].discard(src)
504     Записывает в frac значение v_frac.get((src, dst), 0.5)
505     Записывает в prev значение src
506     Цикл — for layer in range(layers.depth[src] + 1, layers.depth[dst])
507       Записывает в dummy значение next_dummy[0]
508       Обновляет next_dummy[0] операцией -= с 1
509       Записывает в v_down[dummy] значение set()
510       Записывает в v_up[dummy] значение {prev}
511       Записывает в v_depth[dummy] значение layer
512       Вызывает v_down[prev].add(dummy)
513       Записывает в v_frac[(prev, dummy)] значение frac
514       Записывает в prev значение dummy
515     Вызывает v_down[prev].add(dst)
516     Вызывает v_up.setdefault(dst, set()).add(prev)
517     Записывает в v_frac[(prev, dst)] значение frac
519 Возвращает _VirtualGraph(v_down, v_up, v_depth, v_frac)
```

<a id="sym-2110710"></a>

## _assign_coordinates

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/blueprint_layout.py, строка 521 · function

```
dict[NodeId,int] _assign_coordinates( self, node_ids: dict[NodeId, object], arrange_ids: set[NodeId], layers: _NodeDepthMap, layout: _ColumnLayout, node_sizes: dict[NodeId, tuple[int, int]], )
```

AST · строки 521–573

```
529 Операция — """Assigns a Y coordinate to each real node.

    Each node tries to align with the average Y of its upstream neighbours.
    Fixed (anchor) nodes lock their current Y first; arranged nodes only push
    down to avoid collisions with them. Row spacing is based on each node's
    own height plus ROW_PADDING.
    """
536 Обновляет positions операцией : dict[NodeId, int] = с {}
544 Записывает в anchor_ys значение [ self._get_node_pos(node_ids[nid])[1] for nid in node_ids if nid not in arrange_ids ]
548 Записывает в base_y значение min(anchor_ys) if anchor_ys else 0
550 Цикл — for col in layout.col_list
551   Записывает в real_order значение [nid for nid in layout.col_order[col] if nid in node_ids]
552   Обновляет fixed_ys операцией : list[int] = с []
553   Цикл — for nid in real_order
554     Если nid not in arrange_ids
555       Записывает в y значение self._get_node_pos(node_ids[nid])[1]
556       Записывает в positions[nid] значение y
557       Вызывает fixed_ys.append(y)
559   Записывает в next_y значение base_y
560   Цикл — for nid in real_order
561     Если nid not in arrange_ids
562       Переходит к следующей итерации — continue
563     Записывает в _, h значение node_sizes.get(nid, (0, 0))
564     Записывает в row_spacing значение h + self.ROW_PADDING
565     Записывает в ups значение [positions[s] for s in layers.upstream[nid] if s in positions]
566     Записывает в preferred_y значение round(sum(ups) / len(ups)) if ups else next_y
567     Записывает в y значение max(next_y, preferred_y)
568     Цикл с условием — while any(abs(y - fy) < row_spacing for fy in fixed_ys)
569       Обновляет y операцией += с row_spacing
570     Записывает в positions[nid] значение y
571     Записывает в next_y значение y + row_spacing
573 Возвращает positions
```

<a id="sym-2110711"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 16 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str, interp_mode: unreal.RichCurveInterpMode)
```

AST · строки 16–45

```
19 Операция — """Imports a file from disk as a CurveTable asset.

    The file's first column is the row name; subsequent columns are sample
    times and values. interp_mode controls how the imported keys are
    interpolated between samples.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source file on disk.
        interp_mode: Interpolation mode applied to every imported key.
            Must be RCIM_LINEAR or RCIM_CONSTANT.

    Returns:
        The assets produced by the import (typically a single CurveTable).
    """
35 Если interp_mode not in ( unreal.RichCurveInterpMode.RCIM_LINEAR, unreal.RichCurveInterpMode.RCIM_CONSTANT)
38   Выбрасывает исключение — raise ValueError( f'interp_mode {interp_mode} is not supported. Use RCIM_LINEAR ' f'or RCIM_CONSTANT; cubic interpolation produces a RichCurves ' f'table that the rest of CurveTableTools cannot edit.')
42 Записывает в factory значение unreal.CSVImportFactory()
43 Записывает в factory.automated_import_settings.import_type значение unreal.CSVImportType.ECSV_CURVE_TABLE
44 Записывает в factory.automated_import_settings.import_curve_interp_mode значение interp_mode
45 Возвращает import_asset(folder_path, asset_name, source_file, factory=factory)
```

<a id="sym-2110712"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 49 · function

```
unreal.CurveTable create(folder_path: str, asset_name: str)
```

AST · строки 49–63

```
50 Операция — """Creates a new CurveTable asset.

    Args:
        folder_path: The path to the folder that will contain the asset.
        asset_name: The name of the asset.

    Returns:
        The created CurveTable.
    """
59 Записывает в asset значение create_asset( folder_path, asset_name, unreal.CurveTable.static_class(), unreal.CurveTableFactory())
61 Если not isinstance(asset, unreal.CurveTable)
62   Выбрасывает исключение — raise ValueError(f'Unable to create CurveTable in {folder_path}/{asset_name}')
63 Возвращает asset
```

<a id="sym-2110713"></a>

## list_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 67 · function

```
list[str] list_rows(curve_table: unreal.CurveTable)
```

AST · строки 67–76

```
68 Операция — """Lists the names of all rows in the curve table.

    Args:
        curve_table: The CurveTable to query.

    Returns:
        A list of row names.
    """
76 Возвращает unreal.DataTableFunctionLibrary.get_curve_table_row_names(curve_table)
```

<a id="sym-2110714"></a>

## add_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 80 · function

```
None add_row(curve_table: unreal.CurveTable, row_name: str, default_value: float | None = None)
```

AST · строки 80–93

```
81 Операция — """Adds a new row to the curve table with an optional default value.

    Args:
        curve_table: The CurveTable to modify.
        row_name: The name for the new row.
        default_value: The default value returned when sampling outside the key range.
    """
88 Вызывает CurveTableTools._ensure_row_doesnt_exist(curve_table, row_name)
89 Вызывает unreal.DataTableFunctionLibrary.add_simple_curve_to_table(curve_table, row_name)
90 Если default_value is not None
91   Вызывает unreal.DataTableFunctionLibrary.set_curve_table_row_default( curve_table, row_name, default_value)
93 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
```

<a id="sym-2110715"></a>

## remove_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 97 · function

```
None remove_row(curve_table: unreal.CurveTable, row_name: str)
```

AST · строки 97–106

```
98 Операция — """Removes a row from the curve table.

    Args:
        curve_table: The CurveTable to modify.
        row_name: The name of the row to remove.
    """
104 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
105 Вызывает unreal.DataTableFunctionLibrary.remove_curve_table_row(curve_table, row_name)
106 Вызывает CurveTableTools._ensure_row_doesnt_exist(curve_table, row_name)
```

<a id="sym-2110716"></a>

## rename_row

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 110 · function

```
None rename_row(curve_table: unreal.CurveTable, row_name: str, new_row_name: str)
```

AST · строки 110–123

```
111 Операция — """Renames a row in the curve table.

    Args:
        curve_table: The CurveTable to modify.
        row_name: The current name of the row.
        new_row_name: The new name for the row.
    """
118 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
119 Вызывает CurveTableTools._ensure_row_doesnt_exist(curve_table, new_row_name)
120 Вызывает unreal.DataTableFunctionLibrary.rename_curve_table_row( curve_table, row_name, new_row_name)
122 Вызывает CurveTableTools._ensure_row_doesnt_exist(curve_table, row_name)
123 Вызывает CurveTableTools._ensure_row_exists(curve_table, new_row_name)
```

<a id="sym-2110717"></a>

## add_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 127 · function

```
bool add_key(curve_table: unreal.CurveTable, row_name: str, key: unreal.SimpleCurveKey)
```

AST · строки 127–139

```
128 Операция — """Adds a key to a row.

    Args:
        curve_table: The CurveTable to modify.
        row_name: The name of the row to modify.
        key: The key to add, containing the time and value.

    Returns:
        True if the key was added successfully.
    """
138 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
139 Возвращает CurveTableTools._add_key(curve_table, row_name, key)
```

<a id="sym-2110718"></a>

## set_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 143 · function

```
bool set_keys(curve_table: unreal.CurveTable, row_name: str, keys: list[unreal.SimpleCurveKey])
```

AST · строки 143–158

```
145 Операция — """Replaces all keys in a row with the provided list.

    Args:
        curve_table: The CurveTable to modify.
        row_name: The name of the row to modify.
        keys: The keys to set in the row.

    Returns:
        True if all keys were set successfully.
    """
155 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
156 Вызывает unreal.DataTableFunctionLibrary.remove_curve_table_row(curve_table, row_name)
157 Вызывает unreal.DataTableFunctionLibrary.add_simple_curve_to_table(curve_table, row_name)
158 Возвращает all(CurveTableTools._add_key(curve_table, row_name, key) for key in keys)
```

<a id="sym-2110719"></a>

## get_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 162 · function

```
list[unreal.SimpleCurveKey] get_keys(curve_table: unreal.CurveTable, row_name: str)
```

AST · строки 162–173

```
163 Операция — """Returns all keys for a row.

    Args:
        curve_table: The CurveTable to query.
        row_name: The name of the row to query.

    Returns:
        A list of SimpleCurveKey objects for the row.
    """
172 Вызывает CurveTableTools._ensure_row_exists(curve_table, row_name)
173 Возвращает list(unreal.DataTableFunctionLibrary.get_curve_table_keys(curve_table, row_name))
```

<a id="sym-2110720"></a>

## _add_key

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 176 · function

```
bool _add_key(curve_table: unreal.CurveTable, row_name: str, key: unreal.SimpleCurveKey)
```

AST · строки 176–179

```
177 Возвращает unreal.DataTableFunctionLibrary.add_curve_table_key( curve_table, row_name, key.get_editor_property('time'), key.get_editor_property('value'))
```

<a id="sym-2110721"></a>

## _ensure_row_exists

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 182 · function

```
None _ensure_row_exists(curve_table: unreal.CurveTable, row_name: str)
```

AST · строки 182–184

```
183 Если row_name not in CurveTableTools.list_rows(curve_table)
184   Выбрасывает исключение — raise ValueError(f'Row "{row_name}" does not exist in the curve table.')
```

<a id="sym-2110722"></a>

## _ensure_row_doesnt_exist

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/curve_table.py, строка 187 · function

```
None _ensure_row_doesnt_exist(curve_table: unreal.CurveTable, row_name: str)
```

AST · строки 187–189

```
188 Если row_name in CurveTableTools.list_rows(curve_table)
189   Выбрасывает исключение — raise ValueError(f'Row "{row_name}" already exists in the curve table.')
```

<a id="sym-2110723"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_asset.py, строка 16 · function

```
unreal.DataAsset create(folder_path: str, asset_name: str, asset_type: unreal.Class)
```

AST · строки 16–32

```
17 Операция — """Creates a new DataAsset asset in the project.

    Args:
        folder_path: The path to the folder that will contain the asset.
        asset_name: The name of the asset in the folder.
        asset_type: The specific kind of DataClass to make.

    Returns:
        The DataAsset that was created.
    """
27 Операция — assert unreal.MathLibrary.class_is_child_of(asset_type, unreal.DataAsset.static_class()), ( f'{asset_type} cannot be stored in a DataAsset.')
29 Записывает в data_asset значение create_asset( folder_path, asset_name, asset_type, unreal.DataAssetFactory())
31 Операция — assert isinstance(data_asset, unreal.DataAsset)
32 Возвращает data_asset
```

<a id="sym-2110724"></a>

## search_row_structs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 20 · function

```
list[unreal.ScriptStruct] search_row_structs(struct_name: str = '*')
```

AST · строки 20–30

```
21 Операция — """Finds structs that can be used as a DataTable schema.

    Args:
        struct_name: If set, will filter structs by name using wildcard match.

    Returns:
        A list of structs derived from TableRowBase that match the criteria.
    """
29 Записывает в derived значение unreal.ToolsetLibrary.get_derived_structs(unreal.TableRowBase.static_struct())
30 Возвращает [s for s in derived if fnmatch.fnmatch(s.get_name(), struct_name)]
```

<a id="sym-2110725"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 34 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str, schema: unreal.ScriptStruct)
```

AST · строки 34–55

```
37 Операция — """Imports a file from disk as a DataTable asset.

    The file's columns must match the property names in schema. Use
    search_row_structs to discover usable schema structs.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source file on disk.
        schema: The struct that defines the columns of the table. Must be a
            subclass of TableRowBase.

    Returns:
        The assets produced by the import (typically a single DataTable).
    """
52 Записывает в factory значение unreal.CSVImportFactory()
53 Записывает в factory.automated_import_settings.import_type значение unreal.CSVImportType.ECSV_DATA_TABLE
54 Записывает в factory.automated_import_settings.import_row_struct значение schema
55 Возвращает import_asset(folder_path, asset_name, source_file, factory=factory)
```

<a id="sym-2110726"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 59 · function

```
unreal.DataTable create( folder_path: str, asset_name: str, schema: unreal.ScriptStruct)
```

AST · строки 59–79

```
62 Операция — """Creates a new DataTable asset with the specified column schema.

    Args:
        folder_path: The path to the folder that will contain the asset.
        asset_name: The name of the asset.
        schema: The struct that defines the columns of the table.
                Must be a subclass of TableRowBase.

    Returns:
        The created DataTable.
    """
73 Записывает в factory значение unreal.DataTableFactory()
74 Записывает в factory.struct значение schema
75 Записывает в asset значение create_asset( folder_path, asset_name, unreal.DataTable.static_class(), factory)
77 Если not isinstance(asset, unreal.DataTable)
78   Выбрасывает исключение — raise ValueError(f'Unable to create CurveTable in {folder_path}/{asset_name}')
79 Возвращает asset
```

<a id="sym-2110727"></a>

## get_schema

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 83 · function

```
str get_schema(data_table: unreal.DataTable)
```

AST · строки 83–94

```
84 Операция — """Returns the column schema of the data table as a JSON string.

    Args:
        data_table: The DataTable to query.

    Returns:
        A JSON formatted string mapping column names to their type info.
    """
94 Возвращает unreal.ToolsetLibrary.list_struct_properties(data_table.get_row_struct(), False)
```

<a id="sym-2110728"></a>

## list_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 98 · function

```
list[str] list_rows(data_table: unreal.DataTable)
```

AST · строки 98–107

```
99 Операция — """Lists the names of all rows in the data table.

    Args:
        data_table: The DataTable to query.

    Returns:
        A list of row names.
    """
107 Возвращает [name for name in data_table.get_row_names()]
```

<a id="sym-2110729"></a>

## add_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 111 · function

```
None add_rows(data_table: unreal.DataTable, row_names: list[str])
```

AST · строки 111–124

```
112 Операция — """Adds new rows with default values to the data table.

    Args:
        data_table: The DataTable to modify.
        row_names: The names for the new rows.
    """
118 Вызывает DataTableTools._check_no_duplicate_names(row_names, 'add')
119 Вызывает DataTableTools._check_rows_dont_exist(data_table, row_names)
120 Записывает в rows значение DataTableTools._read_table(data_table)
121 Цикл — for row_name in row_names
122   Вызывает rows.append({_NAME_COLUMN: row_name})
123 Если not DataTableTools._write_table(data_table, rows)
124   Выбрасывает исключение — raise RuntimeError(f'Error adding rows to data table.')
```

<a id="sym-2110730"></a>

## remove_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 128 · function

```
None remove_rows(data_table: unreal.DataTable, row_names: list[str])
```

AST · строки 128–140

```
129 Операция — """Removes rows from the data table.

    Args:
        data_table: The DataTable to modify.
        row_names: The names of the rows to remove.
    """
135 Вызывает DataTableTools._check_no_duplicate_names(row_names, 'remove')
136 Вызывает DataTableTools._check_rows_exist(data_table, row_names)
137 Цикл — for row_name in row_names
138   Вызывает unreal.DataTableFunctionLibrary.remove_data_table_row(data_table, row_name)
139   Если data_table.does_row_exist(row_name)
140     Выбрасывает исключение — raise RuntimeError(f'Error removing row {row_name!r} from data table.')
```

<a id="sym-2110731"></a>

## rename_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 144 · function

```
None rename_rows(data_table: unreal.DataTable, renames: dict[str, str])
```

AST · строки 144–166

```
145 Операция — """Renames one or more rows in the data table.

    Args:
        data_table: The DataTable to modify.
        renames: A mapping of existing row names to their new names.
    """
151 Записывает в old_names значение list(renames.keys())
152 Записывает в new_names значение list(renames.values())
153 Вызывает DataTableTools._check_no_duplicate_names(new_names, 'rename to')
154 Вызывает DataTableTools._check_rows_exist(data_table, old_names)
155 Записывает в conflicts значение [n for n in new_names if n not in old_names and data_table.does_row_exist(n)]
157 Если conflicts
158   Выбрасывает исключение — raise ValueError(f'New row names already exist in the data table: {conflicts}.')
159 Записывает в rows значение DataTableTools._read_table(data_table)
160 Цикл — for row in rows
161   Записывает в old_name значение row.get(_NAME_COLUMN)
162   Записывает в new_name значение renames.get(old_name)
163   Если new_name
164     Записывает в row[_NAME_COLUMN] значение new_name
165 Если not DataTableTools._write_table(data_table, rows)
166   Выбрасывает исключение — raise RuntimeError('Error renaming rows in data table.')
```

<a id="sym-2110732"></a>

## get_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 170 · function

```
str get_rows(data_table: unreal.DataTable, row_names: list[str])
```

AST · строки 170–196

```
171 Операция — """Returns the column values for one or more rows as a JSON string.

    Args:
        data_table: The DataTable to query.
        row_names: The names of the rows to retrieve.

    Returns:
        A JSON object mapping each row name to an object of property names and values.
    """
180 Вызывает DataTableTools._check_rows_exist(data_table, row_names)
185 Записывает в lower_to_schema значение DataTableTools._get_schema_keys(data_table)
186 Записывает в requested значение set(row_names)
187 Записывает в rows значение DataTableTools._read_table(data_table)
188 Записывает в result значение {}
189 Цикл — for row in rows
190   Записывает в name значение row.get(_NAME_COLUMN)
191   Если name not in requested
192     Переходит к следующей итерации — continue
193   Записывает в result[name] значение {lower_to_schema[k.lower()]: v for k, v in row.items() if k != _NAME_COLUMN and k.lower() in lower_to_schema}
196 Возвращает json.dumps(result)
```

<a id="sym-2110733"></a>

## set_rows

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 200 · function

```
None set_rows(data_table: unreal.DataTable, values: str)
```

AST · строки 200–241

```
201 Операция — """Sets column values for one or more rows.

    Args:
        data_table: The DataTable to modify.
        values: A JSON object mapping row names to objects of camelCase property
                names and values to update. Only specified properties are updated;
                others remain unchanged.
    """
209 Защищённый блок — try
210   Записывает в rows_data значение json.loads(values)
211   Обработчик исключения — except json.JSONDecodeError as e
212     Выбрасывает исключение — raise ValueError(f'values is not valid JSON: {e}') from e
213 Если not isinstance(rows_data, dict)
214   Выбрасывает исключение — raise ValueError(f'values must be a JSON object, got {type(rows_data).__name__}.')
215 Цикл — for row_name, row_values in rows_data.items()
216   Если not isinstance(row_values, dict)
217     Выбрасывает исключение — raise ValueError(f'Values for row {row_name!r} must be a JSON object.')
218 Вызывает DataTableTools._check_rows_exist(data_table, list(rows_data.keys()))
221 Записывает в valid_lower значение DataTableTools._get_schema_keys(data_table)
222 Цикл — for row_name, row_values in rows_data.items()
223   Записывает в invalid значение [k for k in row_values if k.lower() not in valid_lower]
224   Если invalid
225     Выбрасывает исключение — raise ValueError(f'Properties not found in schema: {invalid}')
226 Записывает в rows значение DataTableTools._read_table(data_table)
230 Записывает в schema_lower_to_export значение {k.lower(): k for row in rows for k in row if k != _NAME_COLUMN if k.lower() in valid_lower}
233 Цикл — for row in rows
234   Записывает в row_values значение rows_data.get(row.get(_NAME_COLUMN))
235   Если row_values is None
236     Переходит к следующей итерации — continue
237   Цикл — for key, value in row_values.items()
238     Записывает в export_key значение schema_lower_to_export[key.lower()]
239     Записывает в row[export_key] значение value
240 Если not DataTableTools._write_table(data_table, rows)
241   Выбрасывает исключение — raise RuntimeError(f'Error writing rows to data table.')
```

<a id="sym-2110734"></a>

## _check_no_duplicate_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 244 · function

```
None _check_no_duplicate_names(row_names: list[str], action: str)
```

AST · строки 244–248

```
245 Записывает в seen значение set()
246 Записывает в duplicates значение list(dict.fromkeys(n for n in row_names if n in seen or seen.add(n)))
247 Если duplicates
248   Выбрасывает исключение — raise ValueError(f'Cannot {action} rows with the same name: {duplicates}.')
```

<a id="sym-2110735"></a>

## _check_rows_exist

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 251 · function

```
None _check_rows_exist(data_table: unreal.DataTable, row_names: list[str])
```

AST · строки 251–254

```
252 Записывает в missing значение [name for name in row_names if not data_table.does_row_exist(name)]
253 Если missing
254   Выбрасывает исключение — raise ValueError(f'Rows do not exist in the data table: {missing}.')
```

<a id="sym-2110736"></a>

## _check_rows_dont_exist

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 257 · function

```
None _check_rows_dont_exist(data_table: unreal.DataTable, row_names: list[str])
```

AST · строки 257–260

```
258 Записывает в existing значение [name for name in row_names if data_table.does_row_exist(name)]
259 Если existing
260   Выбрасывает исключение — raise ValueError(f'Rows already exist in the data table: {existing}.')
```

<a id="sym-2110737"></a>

## _get_schema_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 263 · function

```
dict[str,str] _get_schema_keys(data_table: unreal.DataTable)
```

AST · строки 263–266

```
264 Операция — """Returns a map of lowercase schema key to actual schema key."""
265 Записывает в schema_props значение json.loads(DataTableTools.get_schema(data_table))
266 Возвращает {k.lower(): k for k in schema_props.keys()}
```

<a id="sym-2110738"></a>

## _read_table

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 269 · function

```
list[dict] _read_table(data_table: unreal.DataTable)
```

AST · строки 269–281

```
270 Операция — """Exports the DataTable as a list of row dicts.

    Each dict has a 'Name' key with the row name and one key per schema column
    using the casing from export_to_json_string.
    """
275 Записывает в json_str значение data_table.export_to_json_string()
276 Если not json_str
277   Выбрасывает исключение — raise RuntimeError(f'{data_table} cannot be read.')
278 Записывает в json_data значение json.loads(json_str)
279 Если not isinstance(json_data, list)
280   Выбрасывает исключение — raise RuntimeError(f'{data_table} returned an invalid format.')
281 Возвращает json_data
```

<a id="sym-2110739"></a>

## _write_table

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/data_table.py, строка 284 · function

```
bool _write_table(data_table: unreal.DataTable, rows: list[dict])
```

AST · строки 284–291

```
285 Операция — """Writes row dicts to the DataTable via JSON round-trip.

    Rows are expected to use export-format keys (as returned by _read_table).
    Deprecated columns present in the export are preserved as-is; callers are
    responsible for validating any user-supplied keys before calling this method.
    """
291 Возвращает data_table.fill_from_json_string(json.dumps(rows), data_table.get_row_struct())
```

<a id="sym-2110740"></a>

## create_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 31 · function

```
unreal.Material create_material(folder_path: str, asset_name: str)
```

AST · строки 31–46

```
32 Операция — """Creates a new empty Material asset.

    Warning: Each new Material increases shader compile times. Prefer creating
    a MaterialInstance from an existing Material where possible.

    Args:
        folder_path: The content-browser path to the folder for the new asset.
        asset_name: The name of the new asset.

    Returns:
        The newly created Material.
    """
44 Возвращает create_asset( folder_path, asset_name, unreal.Material.static_class(), unreal.MaterialFactoryNew())
```

<a id="sym-2110741"></a>

## create_function

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 50 · function

```
unreal.MaterialFunction create_function(folder_path: str, asset_name: str)
```

AST · строки 50–62

```
51 Операция — """Creates a new empty MaterialFunction asset.

    Args:
        folder_path: The content-browser path to the folder for the new asset.
        asset_name: The name of the new asset.

    Returns:
        The newly created MaterialFunction.
    """
60 Возвращает create_asset( folder_path, asset_name, unreal.MaterialFunction.static_class(), unreal.MaterialFunctionFactoryNew())
```

<a id="sym-2110742"></a>

## create_parameter_collection

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 66 · function

```
unreal.MaterialParameterCollection create_parameter_collection( folder_path: str, asset_name: str)
```

AST · строки 66–84

```
69 Операция — """Creates a new empty MaterialParameterCollection (MPC) asset.

    An MPC holds named Scalar and Vector parameters with default values
    that materials can reference at runtime without recompiling shaders.

    Args:
        folder_path: The content-browser path to the folder for the new asset.
        asset_name: The name of the new asset.

    Returns:
        The newly created MaterialParameterCollection.
    """
81 Возвращает create_asset( folder_path, asset_name, unreal.MaterialParameterCollection.static_class(), unreal.MaterialParameterCollectionFactoryNew())
```

<a id="sym-2110743"></a>

## list_expression_classes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 92 · function

```
list[unreal.SoftClassPath] list_expression_classes( material_or_function: unreal.Object, search: str = '')
```

AST · строки 92–119

```
95 Операция — """Returns MaterialExpression subclasses valid for the given context.

    Use the results with add_expression. Pass a search string to filter by name,
    e.g. 'Multiply' or 'Parameter'.

    Args:
        material_or_function: The Material or MaterialFunction to filter by context.
        search: Optional case-insensitive substring filter on the class path.

    Returns:
        Matching MaterialExpression subclass paths.
    """
107 Записывает в all_derived значение unreal.ToolsetLibrary.get_derived_classes( unreal.MaterialExpression.static_class())
111 Записывает в derived значение MaterialTools._dispatch( material_or_function, lambda _: [c for c in all_derived if not MaterialTools._is_function_only_expression( unreal.load_class(None, c.export_text()))], lambda _: all_derived)
117 Если not search
118   Возвращает derived
119 Возвращает [c for c in derived if search.lower() in c.export_text().lower()]
```

<a id="sym-2110744"></a>

## add_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 123 · function

```
unreal.MaterialExpression add_expression( material_or_function: unreal.Object, expression_class: unreal.Class, x: int = 0, y: int = 0)
```

AST · строки 123–154

```
128 Операция — """Adds a new expression node to a Material or MaterialFunction graph.

    Use list_expression_classes to discover available types.

    Args:
        material_or_function: The Material or MaterialFunction to add the expression to.
        expression_class: The type of expression node to create.
        x: Horizontal position in the graph editor.
        y: Vertical position in the graph editor.

    Returns:
        The newly created MaterialExpression node.
    """
141 Если (isinstance(material_or_function, unreal.Material) and MaterialTools._is_function_only_expression(expression_class))
143   Выбрасывает исключение — raise ValueError( f'{expression_class} can only be added to a MaterialFunction.')
145 Записывает в expression значение MaterialTools._dispatch( material_or_function, lambda m: unreal.MaterialEditingLibrary.create_material_expression( m, expression_class, node_pos_x=x, node_pos_y=y), lambda f: unreal.MaterialEditingLibrary.create_material_expression_in_function( f, expression_class, node_pos_x=x, node_pos_y=y))
151 Если not expression
152   Выбрасывает исключение — raise RuntimeError(f'Failed to create expression of type {expression_class}.')
153 Вызывает MaterialTools._refresh_editor(material_or_function)
154 Возвращает expression
```

<a id="sym-2110745"></a>

## delete_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 158 · function

```
None delete_expression( material_or_function: unreal.Object, expression: unreal.MaterialExpression)
```

AST · строки 158–172

```
161 Операция — """Removes an expression node from a Material or MaterialFunction graph.

    Args:
        material_or_function: The Material or MaterialFunction that owns the expression.
        expression: The expression node to remove.
    """
167 Вызывает MaterialTools._dispatch( material_or_function, lambda m: unreal.MaterialEditingLibrary.delete_material_expression(m, expression), lambda f: unreal.MaterialEditingLibrary.delete_material_expression_in_function( f, expression))
172 Вызывает MaterialTools._refresh_editor(material_or_function)
```

<a id="sym-2110746"></a>

## get_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 176 · function

```
list[unreal.MaterialExpression] get_expressions( material_or_function: unreal.Object)
```

AST · строки 176–186

```
178 Операция — """Returns all expression nodes in a Material or MaterialFunction graph.

    Args:
        material_or_function: The Material or MaterialFunction to query.

    Returns:
        All MaterialExpression nodes in the graph.
    """
186 Возвращает MaterialTools._get_expressions(material_or_function)
```

<a id="sym-2110747"></a>

## layout_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 190 · function

```
None layout_expressions(material_or_function: unreal.Object)
```

AST · строки 190–200

```
191 Операция — """Automatically arranges all expression nodes in a Material or MaterialFunction graph.

    Args:
        material_or_function: The Material or MaterialFunction whose graph should be tidied.
    """
196 Вызывает MaterialTools._dispatch( material_or_function, unreal.MaterialEditingLibrary.layout_material_expressions, unreal.MaterialEditingLibrary.layout_material_function_expressions)
200 Вызывает MaterialTools._refresh_editor(material_or_function)
```

<a id="sym-2110748"></a>

## list_parameter_groups

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 208 · function

```
list[str] list_parameter_groups(material_or_function: unreal.Object)
```

AST · строки 208–227

```
209 Операция — """Returns the unique parameter group names defined in a Material or MaterialFunction.

    Parameters are organised into groups in the Material Instance editor. This returns
    the distinct set of group names found across all parameter expressions in the graph.
    The empty string represents parameters that have not been assigned to a named group.

    Args:
        material_or_function: The Material or MaterialFunction to query.

    Returns:
        A sorted list of unique group names.
    """
221 Записывает в groups значение set()
222 Цикл — for expr in MaterialTools._get_expressions(material_or_function)
223   Если isinstance(expr, unreal.MaterialExpressionParameter)
224     Записывает в group значение expr.get_editor_property('group')
225     Если not group.is_none()
226       Вызывает groups.add(str(group))
227 Возвращает sorted(groups)
```

<a id="sym-2110749"></a>

## rename_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 231 · function

```
None rename_parameter_group( material_or_function: unreal.Object, old_name: str, new_name: str)
```

AST · строки 231–252

```
235 Операция — """Renames a parameter group across all parameter expressions in a Material or
    MaterialFunction.

    All parameters currently in old_name will be moved to new_name. If new_name
    already exists, the parameters are merged into it.

    Note: triggers an internal recompile; no separate call to recompile/update is needed.

    Args:
        material_or_function: The Material or MaterialFunction to modify.
        old_name: The current name of the group to rename.
        new_name: The new name for the group.
    """
248 Если not new_name or new_name == 'None'
249   Выбрасывает исключение — raise ValueError(f'"{new_name}" is not a valid parameter group name.')
250 Если not MaterialTools._rename_group(material_or_function, old_name, new_name)
251   Выбрасывает исключение — raise ValueError(f'Parameter group "{old_name}" not found.')
252 Вызывает MaterialTools._refresh_editor(material_or_function)
```

<a id="sym-2110750"></a>

## delete_parameter_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 256 · function

```
None delete_parameter_group( material_or_function: unreal.Object, group_name: str)
```

AST · строки 256–272

```
259 Операция — """Removes a parameter group, ungrouping all parameters that belong to it.

    The parameter expressions themselves are not deleted - only their group assignment
    is cleared.

    Note: triggers an internal recompile; no separate call to recompile/update is needed.

    Args:
        material_or_function: The Material or MaterialFunction to modify.
        group_name: The name of the group to delete.
    """
270 Если not MaterialTools._rename_group(material_or_function, group_name, 'None')
271   Выбрасывает исключение — raise ValueError(f'Parameter group "{group_name}" not found.')
272 Вызывает MaterialTools._refresh_editor(material_or_function)
```

<a id="sym-2110751"></a>

## get_expression_input_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 276 · function

```
list[str] get_expression_input_names( expression: unreal.MaterialExpression)
```

AST · строки 276–288

```
278 Операция — """Returns the names of all input pins on a material expression node.

    Use these names as to_input_name when calling connect_expressions.

    Args:
        expression: The expression node to query.

    Returns:
        The input pin names available on the expression.
    """
288 Возвращает list(unreal.MaterialEditingLibrary.get_material_expression_input_names(expression))
```

<a id="sym-2110752"></a>

## get_expression_output_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 292 · function

```
list[str] get_expression_output_names( expression: unreal.MaterialExpression)
```

AST · строки 292–306

```
294 Операция — """Returns the names of all output pins on a material expression node.

    Use these names as from_output_name when calling connect_expressions or
    connect_to_output. The empty string represents the default (first) output
    of nodes that expose only an unnamed output.

    Args:
        expression: The expression node to query.

    Returns:
        The output pin names available on the expression.
    """
306 Возвращает list(unreal.MaterialEditingLibrary.get_material_expression_output_names(expression))
```

<a id="sym-2110753"></a>

## connect_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 310 · function

```
None connect_expressions( from_expression: unreal.MaterialExpression, from_output_name: str, to_expression: unreal.MaterialExpression, to_input_name: str)
```

AST · строки 310–331

```
315 Операция — """Connects an expression node's output pin to another expression node's input pin.

    Args:
        from_expression: The expression providing the output value.
        from_output_name: The output pin name. Pass an empty string to use the
            default (first) output.
        to_expression: The expression receiving the input.
        to_input_name: The input pin name to connect to. Use get_expression_input_names
            to discover valid names.
    """
325 Записывает в success значение unreal.MaterialEditingLibrary.connect_material_expressions( from_expression, from_output_name, to_expression, to_input_name)
327 Если not success
328   Выбрасывает исключение — raise ValueError( f'Failed to connect output "{from_output_name}" on {from_expression} ' f'to input "{to_input_name}" on {to_expression}.')
331 Вызывает MaterialTools._refresh_editor(to_expression.get_outer())
```

<a id="sym-2110754"></a>

## disconnect_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 335 · function

```
None disconnect_expressions( to_expression: unreal.MaterialExpression, to_input_name: str)
```

AST · строки 335–351

```
338 Операция — """Disconnects the input pin of an expression node, removing whatever is connected to it.

    Args:
        to_expression: The expression whose input pin should be disconnected.
        to_input_name: The input pin name to disconnect. Use get_expression_input_names
            to discover valid names. Pass an empty string to disconnect the first input.
    """
345 Записывает в result значение unreal.MaterialEditingLibrary.disconnect_material_expressions( to_expression, to_input_name)
347 Если not result
348   Выбрасывает исключение — raise ValueError( f'Failed to disconnect input "{to_input_name}" on {to_expression}. ' f'The pin may not exist or may already be disconnected.')
351 Вызывает MaterialTools._refresh_editor(to_expression.get_outer())
```

<a id="sym-2110755"></a>

## get_expression_inputs

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 359 · function

```
list[MaterialInputSource] get_expression_inputs( material_or_function: unreal.Object, expression: unreal.MaterialExpression)
```

AST · строки 359–395

```
362 Операция — """Returns the current wiring of each input pin on a material expression.

    Use after building or modifying a graph to verify the wiring matches
    expectations.

    Args:
        material_or_function: The Material or MaterialFunction that owns the expression.
        expression: The expression whose input wiring to read.

    Returns:
        One entry per input pin, in declaration order matching
        get_expression_input_names. The expression field is None for
        unwired pins.
    """
376 Записывает в input_names значение list( unreal.MaterialEditingLibrary.get_material_expression_input_names(expression))
379 Записывает в sources значение list(MaterialTools._dispatch( material_or_function, lambda m: unreal.MaterialEditingLibrary.get_inputs_for_material_expression( m, expression), lambda f: unreal.MaterialEditingLibrary.get_inputs_for_material_function_expression( f, expression)))
385 Записывает в result значение []
386 Цикл — for i, name in enumerate(input_names)
387   Записывает в src значение sources[i] if i < len(sources) else None
388   Записывает в entry значение MaterialInputSource()
389   Записывает в entry.input_name значение name
390   Записывает в entry.expression значение src
391   Записывает в output_name значение unreal.MaterialEditingLibrary.get_input_node_output_name_for_material_expression( expression, src) if src else None
393   Записывает в entry.output_name значение output_name if output_name is not None else ''
394   Вызывает result.append(entry)
395 Возвращает result
```

<a id="sym-2110756"></a>

## get_property_input

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 399 · function

```
MaterialInputSource get_property_input( material: unreal.Material, material_property: unreal.MaterialProperty)
```

AST · строки 399–423

```
402 Операция — """Returns the expression and output pin feeding a material output property.

    Use to inspect what drives MP_EmissiveColor, MP_Opacity, MP_BaseColor, etc.

    Args:
        material: The Material to query.
        material_property: The material output property.

    Returns:
        A MaterialInputSource with input_name empty. Its expression field is
        None when the output property is disconnected.
    """
414 Записывает в node значение unreal.MaterialEditingLibrary.get_material_property_input_node( material, material_property)
416 Записывает в result значение MaterialInputSource()
417 Записывает в result.input_name значение ''
418 Записывает в result.expression значение node
419 Записывает в result.output_name значение ( unreal.MaterialEditingLibrary.get_material_property_input_node_output_name( material, material_property) if node else '')
423 Возвращает result
```

<a id="sym-2110757"></a>

## connect_to_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 431 · function

```
None connect_to_output( expression: unreal.MaterialExpression, output_name: str, material_property: unreal.MaterialProperty)
```

AST · строки 431–447

```
435 Операция — """Connects an expression node's output to one of the material's output properties.

    Args:
        expression: The expression whose output will drive the property.
        output_name: The output pin name. Pass an empty string to use the
            default (first) output.
        material_property: The material output property to connect to.
    """
443 Записывает в success значение unreal.MaterialEditingLibrary.connect_material_property( expression, output_name, material_property)
445 Если not success
446   Выбрасывает исключение — raise ValueError(f'Failed to connect to material property {material_property}.')
447 Вызывает MaterialTools._refresh_editor(expression.get_outer())
```

<a id="sym-2110758"></a>

## disconnect_from_output

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 451 · function

```
None disconnect_from_output( material: unreal.Material, material_property: unreal.MaterialProperty)
```

AST · строки 451–466

```
454 Операция — """Disconnects the expression currently connected to a material output property.

    Args:
        material: The Material to modify.
        material_property: The material output property to disconnect.
    """
460 Записывает в result значение unreal.MaterialEditingLibrary.disconnect_material_property( material, material_property)
462 Если not result
463   Выбрасывает исключение — raise ValueError( f'Failed to disconnect material property {material_property}. ' f'The property may already be disconnected.')
466 Вызывает MaterialTools._refresh_editor(material)
```

<a id="sym-2110759"></a>

## delete_unused_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 470 · function

```
None delete_unused_expressions(material: unreal.Material)
```

AST · строки 470–482

```
471 Операция — """Deletes all expression nodes not connected to any material output.

    Useful for cleaning up a material graph after reorganising or after the AI
    has added experimental nodes that were later abandoned.

    Note: triggers no recompile - call recompile() afterwards if needed.

    Args:
        material: The Material to clean up.
    """
481 Вызывает unreal.MaterialEditingLibrary.delete_unused_expressions(material)
482 Вызывает MaterialTools._refresh_editor(material)
```

<a id="sym-2110760"></a>

## recompile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 486 · function

```
None recompile(material_or_function: unreal.Object)
```

AST · строки 486–513

```
487 Операция — """Recompiles a Material or MaterialFunction after edits.

    For Materials, raises if the shader fails to compile. For MaterialFunctions,
    also recompiles any Materials that reference the function.

    Call this once after a set of graph modifications is complete - after adding or
    deleting expressions, making connections, or changing expression properties such as
    parameter names or default values.

    Args:
        material_or_function: The Material or MaterialFunction to recompile.
    """
499 Вложенное определение — def _recompile_material(m):
504 Защищённый блок — try
505   Вызывает MaterialTools._dispatch( material_or_function, _recompile_material, unreal.MaterialEditingLibrary.update_material_function)
509 finally
513   Вызывает MaterialTools._refresh_editor(material_or_function)
```

<a id="sym-2110761"></a>

## recompile::_recompile_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 499 · function

```
recompile::_recompile_material(m)
```

AST · строки 499–502

```
500 Записывает в errors значение unreal.MaterialEditingLibrary.recompile_material(m)
501 Если errors
502   Выбрасывает исключение — raise RuntimeError('Material failed to compile:\n' + '\n'.join(errors))
```

<a id="sym-2110762"></a>

## get_referencing_materials

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 517 · function

```
list[unreal.AssetData] get_referencing_materials( material_function: unreal.MaterialFunction)
```

AST · строки 517–528

```
519 Операция — """Returns asset data for all Materials that reference this MaterialFunction.

    Args:
        material_function: The MaterialFunction to query.

    Returns:
        Asset data for each Material that uses this function.
    """
527 Возвращает unreal.MaterialEditingLibrary.get_materials_referencing_function( material_function)
```

<a id="sym-2110763"></a>

## _get_expressions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 535 · function

```
list[unreal.MaterialExpression] _get_expressions( material_or_function: unreal.Object)
```

AST · строки 535–540

```
537 Возвращает list(MaterialTools._dispatch( material_or_function, unreal.MaterialEditingLibrary.get_material_expressions, unreal.MaterialEditingLibrary.get_material_function_expressions))
```

<a id="sym-2110764"></a>

## _rename_group

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 543 · function

```
bool _rename_group( material_or_function: unreal.Object, old_name: str, new_name: str)
```

AST · строки 543–552

```
547 Возвращает MaterialTools._dispatch( material_or_function, lambda m: unreal.MaterialEditingLibrary.rename_material_parameter_group( m, old_name, new_name), lambda f: unreal.MaterialEditingLibrary.rename_material_function_parameter_group( f, old_name, new_name))
```

<a id="sym-2110765"></a>

## _is_function_only_expression

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 555 · function

```
bool _is_function_only_expression(expression_class: unreal.Class)
```

AST · строки 555–558

```
556 Возвращает expression_class in ( unreal.MaterialExpressionFunctionInput.static_class(), unreal.MaterialExpressionFunctionOutput.static_class())
```

<a id="sym-2110766"></a>

## _dispatch

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 561 · function

```
_dispatch(material_or_function: unreal.Object, on_material, on_function)
```

AST · строки 561–569

```
562 Если isinstance(material_or_function, unreal.Material)
563   Возвращает on_material(material_or_function)
564 Иначе, если isinstance(material_or_function, unreal.MaterialFunction)
565   Возвращает on_function(material_or_function)
566 Иначе
567   Выбрасывает исключение — raise ValueError( f'Expected a Material or MaterialFunction, ' f'got {type(material_or_function).__name__}.')
```

<a id="sym-2110767"></a>

## _refresh_editor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material.py, строка 572 · function

```
None _refresh_editor(material_or_function: unreal.Object)
```

AST · строки 572–580

```
573 Если isinstance(material_or_function, unreal.Material)
574   Вызывает unreal.MaterialEditingLibrary.refresh_material_editor(material_or_function)
575 Иначе, если isinstance(material_or_function, unreal.MaterialFunction)
576   Вызывает unreal.MaterialEditingLibrary.refresh_material_function_editor(material_or_function)
577 Иначе
578   Вызывает unreal.log_warning( f'_refresh_editor: expected Material or MaterialFunction, got ' f'{type(material_or_function).__name__}; editor will not be refreshed.')
```

<a id="sym-2110768"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 79 · function

```
unreal.MaterialInstanceConstant create( folder_path: str, asset_name: str, parent: unreal.MaterialInterface)
```

AST · строки 79–102

```
83 Операция — """Creates a new MaterialInstanceConstant asset derived from a parent material.

    Material instances expose the parent's parameters without triggering a full
    shader recompile when parameter values change.

    Args:
        folder_path: The content-browser path to the folder for the new asset.
        asset_name: The name of the new asset.
        parent: The parent Material or MaterialInstance to derive from.

    Returns:
        The newly created MaterialInstanceConstant.
    """
96 Записывает в instance значение create_asset( folder_path, asset_name, unreal.MaterialInstanceConstant.static_class(), unreal.MaterialInstanceConstantFactoryNew())
100 Операция — assert isinstance(instance, unreal.MaterialInstanceConstant)
101 Вызывает unreal.MaterialEditingLibrary.set_material_instance_parent(instance, parent)
102 Возвращает instance
```

<a id="sym-2110769"></a>

## list_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 110 · function

```
list[MaterialParameter] list_parameters(material: unreal.MaterialInterface)
```

AST · строки 110–126

```
111 Операция — """Returns all parameters exposed by a material or instance, with their names and types.

    Args:
        material: The Material or MaterialInstance to query.

    Returns:
        A list of MaterialParameter entries, each with a name and a type.
    """
119 Записывает в params значение []
120 Цикл — for type_val, getter in _PARAMETER_NAME_GETTERS.items()
121   Цикл — for n in getter(material)
122     Записывает в p значение MaterialParameter()
123     Записывает в p.name значение str(n)
124     Записывает в p.type значение type_val
125     Вызывает params.append(p)
126 Возвращает params
```

<a id="sym-2110770"></a>

## get_scalar_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 134 · function

```
float get_scalar_parameter( instance: unreal.MaterialInstanceConstant, name: str)
```

AST · строки 134–146

```
137 Операция — """Gets the current value of a scalar parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to query.
        name: The parameter name.

    Returns:
        The effective scalar (float) value, inheriting from the parent if not overridden.
    """
146 Возвращает MaterialInstanceTools._get_parameter(instance, name, MaterialParameterType.Scalar)
```

<a id="sym-2110771"></a>

## set_scalar_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 150 · function

```
None set_scalar_parameter( instance: unreal.MaterialInstanceConstant, name: str, value: float)
```

AST · строки 150–161

```
154 Операция — """Sets the value of a scalar parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to modify.
        name: The parameter name.
        value: The new scalar (float) value.
    """
161 Вызывает MaterialInstanceTools._set_parameter(instance, name, MaterialParameterType.Scalar, value)
```

<a id="sym-2110772"></a>

## get_vector_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 165 · function

```
unreal.LinearColor get_vector_parameter( instance: unreal.MaterialInstanceConstant, name: str)
```

AST · строки 165–178

```
168 Операция — """Gets the current value of a vector parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to query.
        name: The parameter name.

    Returns:
        The effective value as a LinearColor (RGBA), inheriting from the parent if
        not overridden.
    """
178 Возвращает MaterialInstanceTools._get_parameter(instance, name, MaterialParameterType.Vector)
```

<a id="sym-2110773"></a>

## set_vector_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 182 · function

```
None set_vector_parameter( instance: unreal.MaterialInstanceConstant, name: str, value: unreal.LinearColor)
```

AST · строки 182–194

```
186 Операция — """Sets the value of a vector parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to modify.
        name: The parameter name.
        value: The new value as a LinearColor (RGBA). Use values in the range 0–1
            for standard colors; values above 1 are valid for HDR and emissive.
    """
194 Вызывает MaterialInstanceTools._set_parameter(instance, name, MaterialParameterType.Vector, value)
```

<a id="sym-2110774"></a>

## get_texture_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 198 · function

```
unreal.Texture|None get_texture_parameter( instance: unreal.MaterialInstanceConstant, name: str)
```

AST · строки 198–210

```
201 Операция — """Gets the texture assigned to a texture parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to query.
        name: The parameter name.

    Returns:
        The assigned Texture, or None if the parameter is not overridden on this instance.
    """
210 Возвращает MaterialInstanceTools._get_parameter(instance, name, MaterialParameterType.Texture)
```

<a id="sym-2110775"></a>

## set_texture_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 214 · function

```
None set_texture_parameter( instance: unreal.MaterialInstanceConstant, name: str, value: unreal.Texture)
```

AST · строки 214–225

```
218 Операция — """Assigns a texture to a texture parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to modify.
        name: The parameter name.
        value: The Texture asset to assign.
    """
225 Вызывает MaterialInstanceTools._set_parameter(instance, name, MaterialParameterType.Texture, value)
```

<a id="sym-2110776"></a>

## get_static_switch_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 229 · function

```
bool get_static_switch_parameter( instance: unreal.MaterialInstanceConstant, name: str)
```

AST · строки 229–244

```
232 Операция — """Gets the value of a static switch parameter on a material instance.

    Note: Overriding static switch parameters triggers a shader recompile.

    Args:
        instance: The MaterialInstanceConstant to query.
        name: The parameter name.

    Returns:
        The effective boolean value, inheriting from the parent if not overridden.
    """
243 Возвращает bool(MaterialInstanceTools._get_parameter( instance, name, MaterialParameterType.StaticSwitch))
```

<a id="sym-2110777"></a>

## set_static_switch_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 248 · function

```
None set_static_switch_parameter( instance: unreal.MaterialInstanceConstant, name: str, value: bool)
```

AST · строки 248–260

```
252 Операция — """Sets the value of a static switch parameter on a material instance.

    Args:
        instance: The MaterialInstanceConstant to modify.
        name: The parameter name.
        value: The new boolean value.
    """
259 Вызывает MaterialInstanceTools._set_parameter( instance, name, MaterialParameterType.StaticSwitch, value)
```

<a id="sym-2110778"></a>

## set_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 268 · function

```
None set_parent( instance: unreal.MaterialInstanceConstant, parent: unreal.MaterialInterface)
```

AST · строки 268–278

```
271 Операция — """Changes the parent of a material instance.

    Args:
        instance: The MaterialInstanceConstant to modify.
        parent: The new parent Material or MaterialInstance.
    """
277 Вызывает unreal.MaterialEditingLibrary.set_material_instance_parent(instance, parent)
278 Вызывает MaterialInstanceTools._refresh_editor(instance)
```

<a id="sym-2110779"></a>

## clear_parameters

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 282 · function

```
None clear_parameters(instance: unreal.MaterialInstanceConstant)
```

AST · строки 282–290

```
283 Операция — """Clears all parameter overrides on a material instance, reverting to parent defaults.

    Args:
        instance: The MaterialInstanceConstant to clear.
    """
288 Вызывает unreal.MaterialEditingLibrary.clear_all_material_instance_parameters(instance)
289 Вызывает unreal.MaterialEditingLibrary.update_material_instance(instance)
290 Вызывает MaterialInstanceTools._refresh_editor(instance)
```

<a id="sym-2110780"></a>

## set_parameter_override

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 294 · function

```
None set_parameter_override( instance: unreal.MaterialInstanceConstant, name: str, override: bool)
```

AST · строки 294–318

```
298 Операция — """Enables or disables a parameter override on a material instance.

    Enabling sets the override to the current effective value. Disabling reverts
    to the parent. For non-static parameter types, disabling also discards the
    prior override value; re-enabling later restores the parent value, not the
    prior override. Static switches and static component masks preserve their
    value across toggle.

    Args:
        instance: The MaterialInstanceConstant to modify.
        name: The parameter name.
        override: True to enable the override, False to clear it.
    """
313 Записывает в success значение unreal.MaterialEditingLibrary.set_material_instance_parameter_override( instance, name, override)
315 Если not success
316   Выбрасывает исключение — raise ValueError( f'Parameter "{name}" not found in this material instance\'s hierarchy.')
318 Вызывает MaterialInstanceTools._refresh_editor(instance)
```

<a id="sym-2110781"></a>

## _get_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 325 · function

```
float|unreal.LinearColor|unreal.Texture|bool _get_parameter( instance: unreal.MaterialInstanceConstant, name: str, expected_type: MaterialParameterType )
```

AST · строки 325–336

```
330 Если not isinstance(instance, unreal.MaterialInstanceConstant)
331   Выбрасывает исключение — raise AssertionError(f'{instance} is not a MaterialInstanceConstant.')
332 Записывает в names значение [str(n) for n in _PARAMETER_NAME_GETTERS[expected_type](instance)]
333 Если name not in names
334   Выбрасывает исключение — raise ValueError( f'Parameter "{name}" is not a {expected_type} parameter on the material.')
336 Возвращает _PARAMETER_VALUE_GETTERS[expected_type](instance, name)
```

<a id="sym-2110782"></a>

## _set_parameter

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 339 · function

```
None _set_parameter( instance: unreal.MaterialInstanceConstant, name: str, expected_type: MaterialParameterType, value: float | unreal.LinearColor | unreal.Texture | bool)
```

AST · строки 339–359

```
344 Если not isinstance(instance, unreal.MaterialInstanceConstant)
345   Выбрасывает исключение — raise AssertionError(f'{instance} is not a MaterialInstanceConstant.')
346 Записывает в names значение [str(n) for n in _PARAMETER_NAME_GETTERS[expected_type](instance)]
347 Если name not in names
348   Выбрасывает исключение — raise ValueError( f'Parameter "{name}" is not a {expected_type} parameter on the material.')
350 Вызывает _PARAMETER_NAME_SETTERS[expected_type](instance, name, value)
351 Вызывает unreal.MaterialEditingLibrary.update_material_instance(instance)
357 Если expected_type == MaterialParameterType.StaticSwitch
358   Вызывает unreal.MaterialEditingLibrary.recompile_material(instance.get_base_material())
359 Вызывает MaterialInstanceTools._refresh_editor(instance)
```

<a id="sym-2110783"></a>

## _refresh_editor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/material_instance.py, строка 362 · function

```
None _refresh_editor(instance: unreal.MaterialInstanceConstant)
```

AST · строки 362–363

```
363 Вызывает unreal.MaterialEditingLibrary.refresh_material_instance_editor(instance)
```

<a id="sym-2110784"></a>

## search_subclasses

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 16 · function

```
list[unreal.SoftClassPath] search_subclasses(base_class: unreal.Class, class_name: str = '')
```

AST · строки 16–29

```
17 Операция — """Finds all subclasses of a given class.

    Args:
        base_class: The class to search subclasses of.
        class_name: Optional case-insensitive substring filter on the class path.

    Returns:
        A list of subclasses matching the filter.
    """
26 Записывает в derived значение unreal.ToolsetLibrary.get_derived_classes(base_class)
27 Если not class_name
28   Возвращает derived
29 Возвращает [c for c in derived if class_name.lower() in c.export_text().lower()]
```

<a id="sym-2110785"></a>

## get_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 33 · function

```
unreal.Class get_class(instance: unreal.Object)
```

AST · строки 33–47

```
34 Операция — """Returns the class of an Unreal object.

    Args:
        instance: The object instance to query.

    Returns:
        The class of the object.
    """
42 Если isinstance(instance, unreal.Blueprint)
43   Возвращает instance.generated_class()
44 Иначе, если isinstance(instance, unreal.Class)
45   Возвращает instance
46 Иначе
47   Возвращает instance.get_class()
```

<a id="sym-2110786"></a>

## list_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 51 · function

```
str list_properties(instance: unreal.Object)
```

AST · строки 51–62

```
52 Операция — """Returns a list of properties that are on the specified object.

    Args:
        instance: The object to query.

    Returns:
        A list of properties on the object.
    """
60 Обновляет struct операцией : unreal.Struct = с (instance if isinstance(instance, unreal.Struct) else ObjectTools.get_class(instance))
62 Возвращает unreal.ToolsetLibrary.list_struct_properties(struct)
```

<a id="sym-2110787"></a>

## get_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 66 · function

```
str get_properties(instance: unreal.Object, properties: list[str])
```

AST · строки 66–77

```
67 Операция — """Returns the values of one or more properties on an object.

    Args:
        instance: The the object to query.
        properties: The names of the properties to query.

    Returns:
        A JSON formatted string of the properties and their values.
    """
76 Возвращает unreal.ToolsetLibrary.get_object_properties( ObjectTools._get_instance_object(instance), properties)
```

<a id="sym-2110788"></a>

## set_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 81 · function

```
bool set_properties(instance: unreal.Object, values: str)
```

AST · строки 81–94

```
82 Операция — """Sets the values of properties on an object.

    Args:
        instance: The object with the property.
        values: A JSON formatted string of the properties to set and their values.
            For instanced sub-object properties, pass a class path as the instance member.

    Returns:
        True if the property was set. False otherwise.
    """
92 Записывает в obj значение ObjectTools._get_instance_object(instance)
93 Вызывает require_editable(obj)
94 Возвращает unreal.ToolsetLibrary.set_object_properties(obj, values)
```

<a id="sym-2110789"></a>

## reset_properties

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 98 · function

```
bool reset_properties(instance: unreal.Object, properties: list[str])
```

AST · строки 98–116

```
99 Операция — """Resets one or more properties on an object to their default values,
    removing any per-instance overrides.

    Args:
        instance: The object with the properties to reset.
        properties: The names of the properties to reset to their defaults.

    Returns:
        True if all properties were reset. False otherwise.
    """
109 Записывает в obj значение ObjectTools._get_instance_object(instance)
110 Вызывает require_editable(obj)
111 Если isinstance(instance, unreal.Blueprint)
112   Записывает в archetype значение unreal.get_default_object(instance.generated_class().get_super_class())
113 Иначе
114   Записывает в archetype значение unreal.get_default_object(obj.get_class())
115 Записывает в default_values значение unreal.ToolsetLibrary.get_object_properties(archetype, properties)
116 Возвращает unreal.ToolsetLibrary.set_object_properties(obj, default_values)
```

<a id="sym-2110790"></a>

## _get_instance_object

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/object.py, строка 119 · function

```
unreal.Object _get_instance_object(instance: unreal.Object)
```

AST · строки 119–122

```
120 Операция — """Returns the CDO when instance is a Blueprint, otherwise returns the instance."""
121 Возвращает (unreal.get_default_object(instance.generated_class()) if isinstance(instance, unreal.Blueprint) else instance)
```

<a id="sym-2110791"></a>

## add_cube

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 22 · function

```
unreal.StaticMeshComponent add_cube( actor: unreal.Actor, name: str, dimensions: unreal.Vector = unreal.Vector(100, 100, 100), local_transform: unreal.Transform | None = None)
```

AST · строки 22–50

```
26 Операция — """Adds a cube-shaped StaticMeshComponent to an actor.

    Args:
        actor: The actor to add the component to.
        name: The name of the new component.
        dimensions: The x, y, and z size of the cube.
        local_transform: The transform of the component relative to the actor.

    Returns:
        The new StaticMeshComponent.
    """
37 Вызывает PrimitiveTools._validate_positive( **{'dimensions.x': dimensions.x, 'dimensions.y': dimensions.y, 'dimensions.z': dimensions.z})
40 Записывает в mesh значение PrimitiveTools._load_mesh(_CUBE_ASSET)
41 Записывает в box значение mesh.get_bounding_box()
42 Записывает в default_size значение unreal.Vector( box.max.x - box.min.x, box.max.y - box.min.y, box.max.z - box.min.z)
46 Записывает в scale значение unreal.Vector( dimensions.x / default_size.x, dimensions.y / default_size.y, dimensions.z / default_size.z)
50 Возвращает PrimitiveTools._add_static_mesh_component(actor, name, mesh, scale, local_transform)
```

<a id="sym-2110792"></a>

## add_sphere

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 54 · function

```
unreal.StaticMeshComponent add_sphere( actor: unreal.Actor, name: str, radius: float = 50, local_transform: unreal.Transform | None = None)
```

AST · строки 54–74

```
57 Операция — """Adds a sphere-shaped StaticMeshComponent to an actor.

    Args:
        actor: The actor to add the component to.
        name: The name of the new component.
        radius: The radius of the sphere.
        local_transform: The transform of the component relative to the actor.

    Returns:
        The new StaticMeshComponent.
    """
68 Вызывает PrimitiveTools._validate_positive(radius=radius)
69 Записывает в mesh значение PrimitiveTools._load_mesh(_SPHERE_ASSET)
70 Записывает в box значение mesh.get_bounding_box()
71 Записывает в default_radius значение (box.max.x - box.min.x) / 2
72 Записывает в s значение radius / default_radius
73 Возвращает PrimitiveTools._add_static_mesh_component( actor, name, mesh, unreal.Vector(s, s, s), local_transform)
```

<a id="sym-2110793"></a>

## add_cylinder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 78 · function

```
unreal.StaticMeshComponent add_cylinder( actor: unreal.Actor, name: str, radius: float = 50, height: float = 100, local_transform: unreal.Transform | None = None)
```

AST · строки 78–102

```
81 Операция — """Adds a cylinder-shaped StaticMeshComponent to an actor.

    Args:
        actor: The actor to add the component to.
        name: The name of the new component.
        radius: The radius of the cylinder.
        height: The height of the cylinder.
        local_transform: The transform of the component relative to the actor.

    Returns:
        The new StaticMeshComponent.
    """
93 Вызывает PrimitiveTools._validate_positive(radius=radius, height=height)
94 Записывает в mesh значение PrimitiveTools._load_mesh(_CYLINDER_ASSET)
95 Записывает в box значение mesh.get_bounding_box()
96 Записывает в default_radius значение (box.max.x - box.min.x) / 2
97 Записывает в default_height значение box.max.z - box.min.z
98 Записывает в scale значение unreal.Vector( radius / default_radius, radius / default_radius, height / default_height)
102 Возвращает PrimitiveTools._add_static_mesh_component(actor, name, mesh, scale, local_transform)
```

<a id="sym-2110794"></a>

## add_cone

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 106 · function

```
unreal.StaticMeshComponent add_cone( actor: unreal.Actor, name: str, radius: float = 50, height: float = 100, local_transform: unreal.Transform | None = None)
```

AST · строки 106–130

```
109 Операция — """Adds a cone-shaped StaticMeshComponent to an actor.

    Args:
        actor: The actor to add the component to.
        name: The name of the new component.
        radius: The radius of the cone base.
        height: The height of the cone.
        local_transform: The transform of the component relative to the actor.

    Returns:
        The new StaticMeshComponent.
    """
121 Вызывает PrimitiveTools._validate_positive(radius=radius, height=height)
122 Записывает в mesh значение PrimitiveTools._load_mesh(_CONE_ASSET)
123 Записывает в box значение mesh.get_bounding_box()
124 Записывает в default_radius значение (box.max.x - box.min.x) / 2
125 Записывает в default_height значение box.max.z - box.min.z
126 Записывает в scale значение unreal.Vector( radius / default_radius, radius / default_radius, height / default_height)
130 Возвращает PrimitiveTools._add_static_mesh_component(actor, name, mesh, scale, local_transform)
```

<a id="sym-2110795"></a>

## _validate_positive

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 133 · function

```
None _validate_positive(**kwargs: float)
```

AST · строки 133–136

```
134 Цикл — for param, value in kwargs.items()
135   Если value <= 0
136     Выбрасывает исключение — raise ValueError(f'{param} must be positive, got {value}.')
```

<a id="sym-2110796"></a>

## _load_mesh

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 139 · function

```
unreal.StaticMesh _load_mesh(mesh_path: str)
```

AST · строки 139–142

```
140 Записывает в mesh значение unreal.load_asset(mesh_path)
141 Операция — assert isinstance(mesh, unreal.StaticMesh), f'Failed to load {mesh_path}'
142 Возвращает mesh
```

<a id="sym-2110797"></a>

## _add_static_mesh_component

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/primitive.py, строка 145 · function

```
unreal.StaticMeshComponent _add_static_mesh_component( actor: unreal.Actor, name: str, mesh: unreal.StaticMesh, param_scale: unreal.Vector, local_transform: unreal.Transform | None)
```

AST · строки 145–164

```
149 Если local_transform
150   Записывает в ts значение local_transform.scale3d
151   Вызывает PrimitiveTools._validate_positive(**{'scale.x': ts.x, 'scale.y': ts.y, 'scale.z': ts.z})
152 Записывает в smc значение ActorTools.add_component(actor, unreal.StaticMeshComponent.static_class(), name)
153 Если not isinstance(smc, unreal.StaticMeshComponent)
154   Выбрасывает исключение — raise RuntimeError(f'Failed to add StaticMeshComponent to {actor}')
155 Вызывает smc.modify()
156 Вызывает smc.set_static_mesh(mesh)
157 Если local_transform
158   Вызывает smc.set_relative_transform(local_transform, False, True)
159 Записывает в ts значение local_transform.scale3d if local_transform else unreal.Vector(1, 1, 1)
160 Вызывает smc.set_relative_scale3d(unreal.Vector( param_scale.x * ts.x, param_scale.y * ts.y, param_scale.z * ts.z))
164 Возвращает smc
```

<a id="sym-2110798"></a>

## _make_supported_module

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 44 · function

```
ProgrammaticApiSupportedModule _make_supported_module(name: str, description: str)
```

AST · строки 44–49

```
45 Операция — """Create a ProgrammaticApiSupportedModule with the given values."""
46 Записывает в module значение ProgrammaticApiSupportedModule()
47 Записывает в module.name значение name
48 Записывает в module.description значение description
49 Возвращает module
```

<a id="sym-2110799"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 90 · function

```
__init__(self, loop: AbstractEventLoop)
```

AST · строки 90–96

```
91 Операция — """Initialize the opener.

    Args:
        loop: Asyncio event loop used to execute __open().
    """
96 Вызывает super().__init__(loop, self.__open)
```

<a id="sym-2110800"></a>

## __open

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 98 · function

```
IO[Any] __open( self, file: int | str | bytes | os.PathLike[str] | os.PathLike[bytes], mode: str, **kwargs: Any )
```

AST · строки 98–128

```
102 Операция — """Open a file.

    Args:
        file: Path to the file to open.
        mode: File mode.
        **kwargs: Subset of built-in open() keyword arguments.

    Returns:
        A file object.

    Raises:
        ValueError: If preconditions for arguments are not met.
    """
115 Если not isinstance(file, (str, os.PathLike))
116   Выбрасывает исключение — raise ValueError(f"File '{str(file)}' is not a path.")
117 Если mode not in self._ALLOWED_READ_MODES
118   Выбрасывает исключение — raise ValueError( f"Mode '{mode}' is not permitted. " f"Allowed modes: {sorted(self._ALLOWED_READ_MODES)}" )
122 Записывает в resolved_path значение self._resolve_project_path(str(file))
123 Записывает в safe_kwargs значение { k: kwargs[k] for k in self._ALLOWED_OPEN_KWARGS if k in kwargs }
128 Возвращает builtins.open(resolved_path, mode, **safe_kwargs)
```

<a id="sym-2110801"></a>

## _real_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 131 · function

```
str _real_path(ue_path: str)
```

AST · строки 131–133

```
132 Операция — """Return the realpath of a UE path string."""
133 Возвращает os.path.realpath(unreal.Paths.convert_relative_path_to_full(ue_path))
```

<a id="sym-2110802"></a>

## _is_under

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 136 · function

```
bool _is_under(root: str, path: str)
```

AST · строки 136–142

```
137 Операция — """Return True if *path* is contained within *root* (both realpath'd)."""
138 Защищённый блок — try
139   Возвращает os.path.commonpath([root, path]) == root
140   Обработчик исключения — except ValueError: # commonpath raises ValueError on Windows when paths are on different drives.
142     Возвращает False
```

<a id="sym-2110803"></a>

## _resolve_project_path

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 145 · function

```
str _resolve_project_path(cls, path: str)
```

AST · строки 145–188

```
146 Операция — """Resolve a path and validate it is contained within an allowed root.

    Relative paths are anchored to the project directory. Absolute paths are
    used as-is. Both forms are then checked against the allowed roots:

    - The project directory (`unreal.Paths.project_dir()`).
    - The project saved directory (`unreal.Paths.project_saved_dir()`).

    Args:
        path: Path to resolve.

    Returns:
        The resolved absolute path.

    Raises:
        ValueError: If the resolved path escapes all allowed directories.
    """
163 Записывает в real_project_root значение cls._real_path(unreal.Paths.project_dir())
164 Если os.path.isabs(path)
165   Записывает в resolved_path значение os.path.realpath(path)
166 Иначе
167   Записывает в resolved_path значение os.path.realpath(os.path.join(real_project_root, path))
169 Записывает в allowed_roots значение [ real_project_root, cls._real_path(unreal.Paths.project_saved_dir()), ]
176 Записывает в is_cross_drive_path значение ( not os.path.isabs(path) and re.match(r'^[A-Za-z]:[\\/]', path) )
179 Записывает в is_not_under_allowed_roots значение ( not any(cls._is_under(root, resolved_path) for root in allowed_roots) )
182 Если is_cross_drive_path or is_not_under_allowed_roots
183   Выбрасывает исключение — raise ValueError( f"Path '{path}' resolves to '{resolved_path}', which is outside all " f"allowed directories ({', '.join(repr(r) for r in allowed_roots)})." )
188 Возвращает resolved_path
```

<a id="sym-2110804"></a>

## __getitem__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 199 · function

```
__getitem__(self, key: Any)
```

AST · строки 199–206

```
200 Защищённый блок — try
201   Возвращает super().__getitem__(key)
202   Обработчик исключения — except KeyError
203     Записывает в available значение sorted(self.keys())
204     Выбрасывает исключение — raise KeyError( f"{key!r} not found. Available keys: {available}" ) from None
```

<a id="sym-2110805"></a>

## get

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 208 · function

```
get(self, key: Any, default: Any = None)
```

AST · строки 208–219

```
209 Если default is not None
210   Выбрасывает исключение — raise TypeError( "_StrictDict.get() does not support a default value. " "Use direct key access [] instead." )
214 Если key not in self
215   Записывает в available значение sorted(self.keys())
216   Выбрасывает исключение — raise KeyError( f"{key!r} not found. Available keys: {available}" )
219 Возвращает super().get(key, default)
```

<a id="sym-2110806"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 225 · function

```
__init__(self, loop: AbstractEventLoop)
```

AST · строки 225–232

```
226 Операция — """Initialize a tool executor.

    Args:
        loop: Asyncio event loop used to run tools. The provided loop must
            not be on the same thread that calls this executor.
    """
232 Записывает в self._loop значение loop
```

<a id="sym-2110807"></a>

## _split_full_tool_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 235 · function

```
tuple[str,str] _split_full_tool_name(full_tool_name: str)
```

AST · строки 235–263

```
236 Операция — """Split a dotted full tool name into (toolset_name, tool_name).

    Toolset names themselves contain dots (e.g. 'EditorToolset.AssetTools')
    and tool names do not, so the split is on the LAST dot.

    Args:
        full_tool_name: Dotted full name from the agent's tool list, e.g.
            'EditorToolset.AssetTools.find_assets'.

    Returns:
        Tuple of (toolset_name, tool_name).

    Raises:
        ValueError: If the name does not contain a dot or either side of
            the split is empty.
    """
252 Если '.' not in full_tool_name
253   Выбрасывает исключение — raise ValueError( f"Invalid tool name '{full_tool_name}'. Specify the tool " "name exactly as it appears in your tool list." )
257 Записывает в toolset_name, tool_name значение full_tool_name.rsplit('.', maxsplit=1)
258 Если not toolset_name or not tool_name
259   Выбрасывает исключение — raise ValueError( f"Invalid tool name '{full_tool_name}'. Specify the tool " "name exactly as it appears in your tool list." )
263 Возвращает toolset_name, tool_name
```

<a id="sym-2110808"></a>

## _execute_tool

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 265 · function

```
_StrictDict _execute_tool( self, toolset_name: str, tool_name: str, json_input: str )
```

AST · строки 265–293

```
268 Операция — """Execute a tool asynchronously.

    Args:
        toolset_name: Fully qualified toolset class name.
        tool_name: Name of the tool method to call.
        json_input: JSON string matching the tool's input schema.

    Returns:
        The parsed tool result.

    Raises:
        RuntimeError: If tool execution fails.
    """
281 Защищённый блок — try
282   Записывает в result значение await execute_tool( toolset_name, tool_name, json.loads(json_input) )
285   Обработчик исключения — except ToolsetToolInvocationError as error: # pylint: disable-next=raise-missing-from
287     Выбрасывает исключение — raise RuntimeError( f'Script error in {toolset_name}.{tool_name}:\n' f'{error}' )
293 Возвращает json.loads(json.dumps(result), object_hook=_StrictDict)
```

<a id="sym-2110809"></a>

## __call__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 295 · function

```
_StrictDict __call__(self, full_tool_name: str, json_input: str)
```

AST · строки 295–320

```
296 Операция — """Execute a registered tool by dotted full name.

    This function is injected into the script sandbox as a builtin,
    providing access to registered toolset operations without exposing the
    full unreal module.

    Args:
        full_tool_name: Dotted full name from the agent's tool list
            (e.g. ``'EditorToolset.AssetTools.find_assets'``).
        json_input: JSON string matching the tool's input schema.

    Returns:
        The parsed tool result.

    Raises:
        ValueError: If ``full_tool_name`` has no dot or has empty segments.
        RuntimeError: If the tool raises an error during execution.
    """
314 Записывает в toolset_name, tool_name значение self._split_full_tool_name(full_tool_name)
317 Возвращает run_async_on_loop( self._loop, self._execute_tool(toolset_name, tool_name, json_input) ).result()
```

<a id="sym-2110810"></a>

## _assert_module_allowed

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 323 · function

```
None _assert_module_allowed(module_name: str)
```

AST · строки 323–341

```
324 Операция — """Verify that a module name is in the allowlist.

    Checks the top-level package name against _ALLOWED_MODULE_NAMES. For
    dotted names like 'json.decoder', only the top-level name 'json' is
    checked.

    Args:
        module_name: Fully qualified module name to check.

    Raises:
        ValueError: If the top-level module is not in the allowlist.
    """
336 Записывает в top_level значение module_name.split(".")[0]
337 Если top_level not in _ALLOWED_MODULE_NAMES
338   Выбрасывает исключение — raise ValueError( f"Import of '{module_name}' is not permitted. " f"Allowed modules: {_ALLOWED_MODULE_NAMES}" )
```

<a id="sym-2110811"></a>

## _safe_import

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 344 · function

```
_safe_import(name: str, *args: Any, **kwargs: Any)
```

AST · строки 344–362

```
345 Операция — """Replacement for __import__ that enforces the module allowlist.

    Used as the __import__ builtin in the sandbox so that import statements
    are checked at runtime as a second layer of defense after the AST check.

    Args:
        name: Module name to import.
        *args: Forwarded to builtins.__import__.
        **kwargs: Forwarded to builtins.__import__.

    Returns:
        The imported module.

    Raises:
        ValueError: If the module is not in the allowlist.
    """
361 Вызывает _assert_module_allowed(name)
362 Возвращает builtins.__import__(name, *args, **kwargs)
```

<a id="sym-2110812"></a>

## _validate_and_compile

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 388 · function

```
CodeType _validate_and_compile(script: str, script_path: str)
```

AST · строки 388–418

```
389 Операция — """Parse, validate imports, and compile a script.

    The script is compiled with the given file path so that tracebacks
    reference a real file with readable source lines.

    Args:
        script: Python source to validate and compile.
        script_path: File path to associate with the compiled code for
            traceback display.

    Returns:
        A compiled code object ready for exec().

    Raises:
        SyntaxError: If the script cannot be parsed.
        ValueError: If the script imports a disallowed or relative module.
    """
406 Записывает в tree значение ast.parse(script)
408 Цикл — for node in ast.walk(tree)
409   Если isinstance(node, ast.Import)
410     Цикл — for alias in node.names
411       Вызывает _assert_module_allowed(alias.name)
412   Иначе, если isinstance(node, ast.ImportFrom)
413     Если node.level > 0
414       Выбрасывает исключение — raise ValueError("Relative imports are not permitted.")
415     Если node.module is not None
416       Вызывает _assert_module_allowed(node.module)
418 Возвращает compile(tree, script_path, "exec")
```

<a id="sym-2110813"></a>

## _format_script_traceback

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 425 · function

```
str _format_script_traceback(frames: list[traceback.FrameSummary])
```

AST · строки 425–441

```
426 Операция — """Format script frames, truncating the middle when too many.

    Deep recursion can produce hundreds of redundant frames. Keeping the head
    and tail with an explicit `[... N frames omitted ...]` marker bounds the
    output without losing the entry point or the failure site.
    """
432 Если len(frames) <= _MAX_SCRIPT_FRAMES
433   Возвращает "".join(traceback.format_list(frames)).rstrip()
434 Записывает в head значение frames[:_HEAD_FRAMES]
435 Записывает в tail значение frames[-(_MAX_SCRIPT_FRAMES - _HEAD_FRAMES):]
436 Записывает в omitted значение len(frames) - _MAX_SCRIPT_FRAMES
437 Возвращает ( "".join(traceback.format_list(head)) + f"  [... {omitted} frames omitted ...]\n" + "".join(traceback.format_list(tail)) ).rstrip()
```

<a id="sym-2110814"></a>

## _format_script_exception

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 444 · function

```
str|None _format_script_exception(exc: BaseException, script_path: str)
```

AST · строки 444–470

```
445 Операция — """Format an exception raised by a script for the model.

    Always includes the exception class name (even when `str(exc)` is empty)
    followed by a Python-style traceback restricted to script frames, so
    nested helper calls and the failing source line remain visible. The
    script's temporary path is normalized to `<script>` so paths stay
    stable across executions. Returns ``None`` when no script frames are
    present, signalling the caller to re-raise the original exception
    unchanged.
    """
455 Записывает в script_frames значение [f for f in traceback.extract_tb(exc.__traceback__) if f.filename == script_path]
457 Если not script_frames
458   Возвращает None
459 Записывает в last_frame значение script_frames[-1]
460 Записывает в exc_class значение type(exc).__name__
461 Записывает в exc_message значение str(exc)
462 Записывает в qualified значение f"{exc_class}: {exc_message}" if exc_message else exc_class
463 Записывает в formatted_traceback значение _format_script_traceback(script_frames).replace( script_path, "<script>", )
466 Возвращает ( f"line {last_frame.lineno}: {qualified}\n" f"Traceback (script frames only):\n" f"{formatted_traceback}" )
```

<a id="sym-2110815"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 548 · function

```
__init__(self, script: str)
```

AST · строки 548–560

```
549 Операция — """Initialize the runner.

    Args:
        script: Script to run.
    """
554 Записывает в self._exit_stack значение ExitStack()
555 Записывает в self._script значение script
556 Записывает в self._script_path значение ''
557 Обновляет self._loop операцией : AbstractEventLoop | None = с None
558 Обновляет self._tool_executor операцией : _ToolExecutor | None = с None
559 Обновляет self._file_opener операцией : _FileOpener | None = с None
560 Обновляет self._thread_executor операцией : ThreadPoolExecutor | None = с None
```

<a id="sym-2110816"></a>

## __enter__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 562 · function

```
'_ScriptRunner' __enter__(self)
```

AST · строки 562–573

```
563 Операция — """Setup the script runner."""
564 Операция — assert not self._script_path
565 Записывает в self._script_path значение self._exit_stack.enter_context( self._script_temp_file(self._script) )
568 Записывает в self._loop значение self._get_or_create_event_loop()
569 Записывает в self._tool_executor значение _ToolExecutor(self.loop)
570 Записывает в self._file_opener значение _FileOpener(self.loop)
571 Записывает в self._thread_executor значение ThreadPoolExecutor(max_workers=1)
572 Вызывает self._exit_stack.callback(self._shutdown_thread_executor)
573 Возвращает self
```

<a id="sym-2110817"></a>

## __exit__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 575 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, tb: TracebackType | None )
```

AST · строки 575–585

```
580 Операция — """Clean up the script runner."""
581 Записывает в _ значение (exc_type, exc_value, tb)
582 Вызывает self._exit_stack.close()
583 Записывает в self._script_path значение ''
584 Записывает в self._tool_executor значение None
585 Записывает в self._file_opener значение None
```

<a id="sym-2110818"></a>

## loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 588 · function

```
AbstractEventLoop loop(self)
```

AST · строки 588–591

```
589 Операция — """Asyncio loop used to execute tasks for the script."""
590 Операция — assert self._loop
591 Возвращает self._loop
```

<a id="sym-2110819"></a>

## __call__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 593 · function

```
Future[dict[str,Any]] __call__(self)
```

AST · строки 593–603

```
594 Операция — """Write the script to a file and run it on a background thread.

    Returns:
        Result of the script.

    Raises:
        TypeError: If the result was not a dict.
    """
602 Операция — assert self._thread_executor
603 Возвращает self._thread_executor.submit(self.__run)
```

<a id="sym-2110820"></a>

## chain_async_result

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 605 · function

```
unreal.ToolCallAsyncResultString chain_async_result( self, result_future: Future[dict[str, Any]], async_result: unreal.ToolCallAsyncResultString )
```

AST · строки 605–629

```
609 Операция — """Chain the completion of a future to an async result.

    Args:
        result_future: Future to copy the result or exception from.
        async_result: Async result to complete when the future
            completes.

    Returns:
        Provided async result instance.
    """
622 Вызывает result_future.add_done_callback( lambda future: ( self.loop.call_soon_threadsafe( self._complete_on_loop, future, async_result ) ) )
629 Возвращает async_result
```

<a id="sym-2110821"></a>

## _complete_on_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 631 · function

```
None _complete_on_loop( self, result_future: Future[dict[str, Any]], async_result: unreal.ToolCallAsyncResultString )
```

AST · строки 631–648

```
635 Операция — """Complete an async result from the specified future.

    Args:
        result_future: Future to copy the result or exception from.
        async_result: Async result to complete when the future
            completes.
    """
642 Если result_future.cancelled()
643   Вызывает async_result.set_error("Tool call cancelled")
644 Иначе, если (exception := result_future.exception()) is not None
645   Вызывает async_result.set_error(str(exception))
646 Иначе
647   Вызывает async_result.set_value(json.dumps(result_future.result()))
648 Вызывает self.__exit__(None, None, None)
```

<a id="sym-2110822"></a>

## _shutdown_thread_executor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 650 · function

```
None _shutdown_thread_executor(self)
```

AST · строки 650–654

```
651 Операция — """Shutdown the thread pool."""
652 Если self._thread_executor
653   Вызывает self._thread_executor.shutdown(wait=False)
654   Записывает в self._thread_executor значение None
```

<a id="sym-2110823"></a>

## __run

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 656 · function

```
dict[str,Any] __run(self)
```

AST · строки 656–677

```
657 Операция — """Write the script to a file and run it.

    Returns:
        Result of the script.

    Raises:
        TypeError: If the result was not a dict.
    """
665 Записывает в result значение self.__sandboxed_exec()
666 Если not isinstance(result, dict)
667   Выбрасывает исключение — raise TypeError( f"{self._RUN_RETURN_MESSAGE}, " f"returned {type(result).__name__}" )
671 Обновляет result_dict операцией : dict[Any, Any] = с cast(dict[Any, Any], result)
672 Если (result_dict and not all(isinstance(key, str) for key in result_dict.keys()))
674   Выбрасывает исключение — raise TypeError( f'{self._RUN_RETURN_MESSAGE}, ' 'returned dict with non-string keys.')
677 Возвращает result_dict
```

<a id="sym-2110824"></a>

## __sandboxed_exec

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 679 · function

```
Any __sandboxed_exec(self)
```

AST · строки 679–717

```
680 Операция — """Validate, compile, and execute a script inside the sandbox.

    The script must define a `run()` function. After compiling and executing
    the module-level code (which defines `run`), the function is called and its
    return value is returned.

    Returns:
        The return value of the script's `run()` function.

    Raises:
        SyntaxError: If the script cannot be parsed.
        ValueError: If the script imports a disallowed module, uses a
            relative import, or does not define a `run()` function.
        Exception: Any exception raised by the script itself.
    """
695 Операция — assert self._tool_executor
696 Операция — assert self._file_opener
698 Обновляет globals_dict операцией : dict[str, Any] = с { "__builtins__": { **_SAFE_BUILTINS, "execute_tool": self._tool_executor, # Replace built-in open with a restricted version that only allows # reading files under the project directory. "open": self._file_opener, } }
708 Вызывает exec(_validate_and_compile(self._script, self._script_path), globals_dict)
709 Если "run" not in globals_dict or not callable(globals_dict["run"])
710   Выбрасывает исключение — raise ValueError("Script must define a callable run() function.")
711 Защищённый блок — try
712   Возвращает globals_dict["run"]()
713   Обработчик исключения — except Exception as e
714     Записывает в formatted значение _format_script_exception(e, self._script_path)
715     Если formatted
716       Выбрасывает исключение — raise RuntimeError(formatted) from e
717     Выбрасывает исключение — raise
```

<a id="sym-2110825"></a>

## _script_temp_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 721 · function

```
Generator[str,None,None] _script_temp_file(script: str)
```

AST · строки 721–742

```
722 Операция — """Write a script to a temporary file and yield its path.

    The temporary file is kept alive for the duration of the context so that
    tracebacks can reference source lines for easier debugging.

    Args:
        script: Python source to write.

    Yields:
        Path to the temporary file containing the script.
    """
733 Обновляет script_path операцией : str = с unreal.Paths.create_temp_filename( unreal.Paths.project_saved_dir(), prefix="agent_script_", extension=".py" )
737 Защищённый блок — try
738   В контексте — with open(script_path, "w", encoding="utf-8") as f
739     Вызывает f.write(script)
740   Передаёт управление итератору — yield script_path
741 finally
742   Вызывает os.unlink(script_path)
```

<a id="sym-2110826"></a>

## _get_or_create_event_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 745 · function

```
AbstractEventLoop _get_or_create_event_loop(cls)
```

AST · строки 745–761

```
746 Операция — """Get or create an event loop on the editor thread.

    Returns:
        Event loop on the editor thread.
    """
751 В контексте — with cls._editor_event_loop_manager_lock
752   Если cls._editor_event_loop_manager is None
753     Записывает в cls._editor_event_loop_manager значение ( cls._editor_event_loop_manager_exit_stack.enter_context( EditorEventLoopManager() ) )
758     Вызывает atexit.register( cls._editor_event_loop_manager_exit_stack.close )
761   Возвращает cls._editor_event_loop_manager.loop
```

<a id="sym-2110827"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 778 · function

```
__init__(self, context: str, description: str)
```

AST · строки 778–783

```
779 Записывает в self._context значение context
780 Записывает в self._description значение description
781 Обновляет self._prior_active_count операцией : int | None = с None
782 Обновляет self._active_undo_count_on_enter операцией : int = с 0
783 Записывает в self._committed значение False
```

<a id="sym-2110828"></a>

## commit

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 785 · function

```
None commit(self)
```

AST · строки 785–787

```
786 Операция — """Suppress the undo that would otherwise fire on __exit__."""
787 Записывает в self._committed значение True
```

<a id="sym-2110829"></a>

## _is_outermost_transaction

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 790 · function

```
bool _is_outermost_transaction(self)
```

AST · строки 790–795

```
791 Операция — """True when this scope's begin_transaction was the outermost call
    (no enclosing transaction was already open). Only meaningful after
    __enter__ has run.
    """
795 Возвращает self._prior_active_count == 0
```

<a id="sym-2110830"></a>

## _has_new_undo_entries

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 797 · function

```
bool _has_new_undo_entries(self)
```

AST · строки 797–806

```
798 Операция — """True if end_transaction committed a record since __enter__.

    UTransBuffer::End silently drops a transaction with no UObject
    modifications, leaving the active undo count unchanged; without
    this check a blind undo_transaction() would pop whatever unrelated
    entry was previously on top of the stack.
    """
805 Возвращает (unreal.ToolsetLibrary.get_active_undo_count() > self._active_undo_count_on_enter)
```

<a id="sym-2110831"></a>

## __enter__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 808 · function

```
'_TransactionScope' __enter__(self)
```

AST · строки 808–815

```
811 Записывает в self._active_undo_count_on_enter значение ( unreal.ToolsetLibrary.get_active_undo_count())
813 Записывает в self._prior_active_count значение unreal.SystemLibrary.begin_transaction( self._context, self._description, None)
815 Возвращает self
```

<a id="sym-2110832"></a>

## __exit__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 817 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, tb: TracebackType | None, )
```

AST · строки 817–831

```
822 Записывает в _ значение (exc_type, exc_value, tb)
823 Если self._prior_active_count is None
824   Завершает вызов без значения
826 Вызывает unreal.SystemLibrary.end_transaction()
827 Если (not self._committed and self._is_outermost_transaction and self._has_new_undo_entries())
830   Вызывает unreal.ToolsetLibrary.undo_transaction()
831 Записывает в self._prior_active_count значение None
```

<a id="sym-2110833"></a>

## __init__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 851 · function

```
__init__(self, script: str)
```

AST · строки 851–853

```
852 Вызывает super().__init__(script)
853 Записывает в self._transaction значение _TransactionScope(self._CONTEXT, self._DESCRIPTION)
```

<a id="sym-2110834"></a>

## __enter__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 855 · function

```
'_TransactionalScriptRunner' __enter__(self)
```

AST · строки 855–858

```
856 Вызывает super().__enter__()
857 Вызывает self._transaction.__enter__()
858 Возвращает self
```

<a id="sym-2110835"></a>

## __exit__

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 860 · function

```
None __exit__( self, exc_type: type[BaseException] | None, exc_value: BaseException | None, tb: TracebackType | None, )
```

AST · строки 860–867

```
866 Вызывает self._transaction.__exit__(exc_type, exc_value, tb)
867 Вызывает super().__exit__(exc_type, exc_value, tb)
```

<a id="sym-2110836"></a>

## _complete_on_loop

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 869 · function

```
None _complete_on_loop( self, result_future: Future[dict[str, Any]], async_result: unreal.ToolCallAsyncResultString )
```

AST · строки 869–876

```
873 Операция — """Mark the transaction committed on clean success, then unwind."""
874 Если (not result_future.cancelled() and result_future.exception() is None)
875   Вызывает self._transaction.commit()
876 Вызывает super()._complete_on_loop(result_future, async_result)
```

<a id="sym-2110837"></a>

## get_execution_environment

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 887 · function

```
(ProgrammaticApiExecutionEnvironmentInfo) get_execution_environment()
```

AST · строки 887–902

```
889 Операция — """Get details about execution environment.

    This includes instructions on how to write scripts, and constraints,
    such as what modules may be imported and the script entrypoint and
    function signature.

    Returns:
        Returns the current execution environment.
    """
898 Записывает в info значение ProgrammaticApiExecutionEnvironmentInfo()
899 Записывает в info.language значение ProgrammaticApiLanguage.PYTHON.value
900 Записывает в info.supported_modules значение _SUPPORTED_MODULES
901 Записывает в info.instructions значение _TOOLSET_ENVIRONMENT_INSTRUCTIONS
902 Возвращает info
```

<a id="sym-2110838"></a>

## execute_tool_script

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/programmatic.py, строка 906 · function

```
unreal.ToolCallAsyncResultString execute_tool_script(script: str)
```

AST · строки 906–952

```
907 Операция — """Execute a Python script against the toolset APIs.

    Use this to batch multiple tool calls into a single script execution,
    reducing round-trips and context usage.

    IMPORTANT: Available modules and usage instructions are described by the
    value returned by `get_execution_environment`. You MUST call
    `get_execution_environment` once in the conversation before using this
    tool. Read the value in the `instructions` field in the returned
    environment info prior to calling this function, so that you understand
    what APIs are available and how to use them.

    Before writing a script that calls multiple tools, look up the output
    schemas (if available) for any tools you plan to use. This returns the
    JSON schema describing each tool's return value, so you know how to
    parse results and pass data between calls.

    Args:
        script: Python script to execute. Must define a `run()` function
            that returns a `Dict[str, Any]`.

    Returns:
        JSON-encoded dict returned by the script's `run()` function.

    Raises:
        SyntaxError: If the script has invalid syntax.
        ValueError: If the script imports a disallowed module or does not
            define a `run()` function.
        TypeError: If `run()` does not return a dict.
        Exception: Any unhandled exception raised by the script.
    """
938 Записывает в async_result значение unreal.ToolCallAsyncResultString()
939 Записывает в exit_stack значение ExitStack()
940 Защищённый блок — try
941   Записывает в script_runner значение exit_stack.enter_context(_ScriptRunner(script))
942   Записывает в result_future значение script_runner()
943   Обработчик исключения — except Exception as error: # pylint: disable=broad-except
944     Вызывает exit_stack.close()
945     Вызывает async_result.set_error(str(error))
946     Возвращает async_result
950 Записывает в _ значение exit_stack.pop_all()
952 Возвращает script_runner.chain_async_result(result_future, async_result)
```

<a id="sym-2110839"></a>

## load_level

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 28 · function

```
None load_level(level_path: str)
```

AST · строки 28–41

```
29 Операция — """Loads a level in the editor.

    Args:
        level_path: The path to the level asset.
    """
34 Если not AssetTools.exists(level_path)
35   Выбрасывает исключение — raise RuntimeError( f'Cannot load {level_path!r}: level does not exist.')
37 Если AssetTools.is_dirty(level_path)
38   Выбрасывает исключение — raise RuntimeError( f'Cannot load {level_path!r}: the level has unsaved changes. ' 'Save the level before loading it.')
41 Вызывает SceneTools._les().load_level(level_path)
```

<a id="sym-2110840"></a>

## get_current_level

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 45 · function

```
str get_current_level()
```

AST · строки 45–52

```
46 Операция — """Returns the path to the current level asset.

    Returns:
        The name of the loaded level, if any.
    """
51 Записывает в current_level значение SceneTools._les().get_current_level()
52 Возвращает current_level.get_outermost().get_name() if current_level else ''
```

<a id="sym-2110841"></a>

## get_collision_channels

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 56 · function

```
list[unreal.ObjectTypeQuery] get_collision_channels()
```

AST · строки 56–62

```
57 Операция — """Returns all available collision channels for use with find_actors.

    Returns:
        A list of all collision channels.
    """
62 Возвращает ALL_COLLISION_CHANNELS
```

<a id="sym-2110842"></a>

## find_actors

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 66 · function

```
list[unreal.Actor] find_actors( root: unreal.Actor | None = None, name: str = '', actor_type: unreal.Class | None = None, tag: str = '', bounds: unreal.Box | None = None, collision_channels: list[unreal.ObjectTypeQuery] = [])
```

AST · строки 66–98

```
72 Операция — """Searches the scene for actors that match specific criteria.

    Args:
        root: If set, will only search this actor and its children.
        name: If set, will only return actors whose label contains this string
            (case-insensitive).
        actor_type: If set, will only return actors that are of this type.
        tag: If set, will only return actors that have this tag.
        bounds: If set, only returns actors whose bounds overlap this world-space AABB.
        collision_channels: If set, bounds checks will uses a native physics overlap query
            restricted to these channels. Non-collision actors will be ignored.

    Returns:
        A list of actors that match the criteria.
    """
87 Записывает в root_candidates значение list(root.get_attached_actors()) + [root] if root else None
88 Записывает в candidates значение SceneTools._actors_in_bounds( bounds, actor_type, collision_channels, root_candidates)
90 Обновляет filtered_actors операцией : list[unreal.Actor] = с []
91 Записывает в name_lower значение name.lower()
92 Записывает в tag_name значение unreal.Name(tag) if tag else None
93 Цикл — for actor in candidates
94   Операция — assert isinstance(actor, unreal.Actor)
95   Если (name_lower in actor.get_actor_label().lower() and (not tag or actor.actor_has_tag(tag_name)))
97     Вызывает filtered_actors.append(actor)
98 Возвращает filtered_actors
```

<a id="sym-2110843"></a>

## add_to_scene_from_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 102 · function

```
unreal.Actor add_to_scene_from_class( actor_type: unreal.Class, name: str, xform: unreal.Transform, parent: unreal.Actor | None = None, snap_to_ground: bool = False)
```

AST · строки 102–123

```
105 Операция — """Creates a new instance of the specified object at the specified transform.

    Args:
        actor_type: The Actor class to instantiate.
        name: The name of the actor instance.
        xform: The transform for the new actor. Parent-local when `parent` is set;
            world-space otherwise.
        parent: If set, the new actor will be a child of this actor. If unset the Actor will
            be a child of the world.
        snap_to_ground: If set to true, will attempt to adjust the actors Z position so that
            the bottom of its bounding box is on the ground.

    Returns:
        The created actor or nothing if creation was unsuccessful.
    """
120 Записывает в new_actor значение SceneTools._add_actor(name, actor_type, xform, parent)
121 Если snap_to_ground
122   Вызывает SceneTools._snap_to_ground(new_actor)
123 Возвращает new_actor
```

<a id="sym-2110844"></a>

## add_to_scene_from_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 127 · function

```
unreal.Actor add_to_scene_from_asset( asset_path: str, name: str, xform: unreal.Transform, parent: unreal.Actor | None = None, snap_to_ground: bool = False)
```

AST · строки 127–150

```
130 Операция — """Creates a new actor in the scene from an asset.

    Args:
        asset_path: The path to the asset to spawn (e.g. '/Game/Blueprints/MyActor').
        name: The name of the actor instance.
        xform: The transform for the new actor. Parent-local when `parent` is set;
            world-space otherwise.
        parent: If set, the new actor will be a child of this actor. If unset the Actor will
            be a child of the world.
        snap_to_ground: If set to true, will attempt to adjust the actors Z position so that
            the bottom of its bounding box is on the ground.

    Returns:
        The created actor or nothing if creation was unsuccessful.
    """
145 Записывает в obj значение unreal.load_asset(asset_path)
146 Операция — assert obj, f'Could not load asset at path: {asset_path}'
147 Записывает в new_actor значение SceneTools._add_actor(name, obj, xform, parent)
148 Если snap_to_ground
149   Вызывает SceneTools._snap_to_ground(new_actor)
150 Возвращает new_actor
```

<a id="sym-2110845"></a>

## remove_from_scene

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 154 · function

```
bool remove_from_scene(actor: unreal.Actor)
```

AST · строки 154–166

```
155 Операция — """Deletes an actor from the scene.

    Args:
        actor: The actor to remove.

    Returns:
        True if the actor was removed.
    """
163 Если SceneTools._is_pie()
164   Выбрасывает исключение — raise RuntimeError('Cannot remove actors while PIE is active.')
165 Вызывает require_editable(actor)
166 Возвращает SceneTools._eas().destroy_actor(actor)
```

<a id="sym-2110846"></a>

## get_folders

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 170 · function

```
list[str] get_folders()
```

AST · строки 170–186

```
171 Операция — """Returns all folder paths currently in use in the outliner.

    Includes all intermediate parent paths. For example, if an actor is assigned to
    'Lighting/Spotlights', both 'Lighting' and 'Lighting/Spotlights' are returned.

    Returns:
        A sorted list of unique folder path strings.
    """
179 Обновляет folders операцией : set[str] = с set()
180 Цикл — for actor in SceneTools._eas().get_all_level_actors()
181   Записывает в path значение SceneTools._get_actor_folder(actor)
182   Если path
183     Записывает в parts значение path.split('/')
184     Цикл — for i in range(len(parts))
185       Вызывает folders.add('/'.join(parts[:i + 1]))
186 Возвращает sorted(folders)
```

<a id="sym-2110847"></a>

## get_actors_in_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 190 · function

```
list[unreal.Actor] get_actors_in_folder(folder_path: str, recursive: bool = False)
```

AST · строки 190–210

```
191 Операция — """Returns the actors in the specified outliner folder.

    Args:
        folder_path: The folder path to query (e.g. 'Lighting/Spotlights').
        recursive: If True, also includes actors in sub-folders.

    Returns:
        A list of actors in the specified folder.
    """
200 Вызывает SceneTools._require_folder(folder_path)
201 Обновляет result операцией : list[unreal.Actor] = с []
202 Цикл — for actor in SceneTools._eas().get_all_level_actors()
203   Записывает в path значение SceneTools._get_actor_folder(actor)
204   Если recursive
205     Если path == folder_path or path.startswith(folder_path + '/')
206       Вызывает result.append(actor)
207   Иначе
208     Если path == folder_path
209       Вызывает result.append(actor)
210 Возвращает result
```

<a id="sym-2110848"></a>

## set_actor_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 214 · function

```
None set_actor_folder(actor: unreal.Actor, folder_path: str)
```

AST · строки 214–225

```
215 Операция — """Assigns an actor to the specified folder in the outliner.

    Creates the folder implicitly if it does not already exist. Pass an empty string
    to move the actor to the root of the outliner.

    Args:
        actor: The actor to move.
        folder_path: The folder path to assign (e.g. 'Lighting/Spotlights').
                     Pass an empty string to move the actor to the root.
    """
225 Вызывает actor.set_folder_path(unreal.Name(folder_path))
```

<a id="sym-2110849"></a>

## rename_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 229 · function

```
int rename_folder(old_path: str, new_path: str)
```

AST · строки 229–259

```
230 Операция — """Renames a folder in the outliner.

    Updates the folder path for all actors in the folder and any sub-folders.
    For example, renaming 'Lighting' to 'Lights' also updates actors in
    'Lighting/Spotlights' to 'Lights/Spotlights'. If the new path already
    exists then the affected actors will be merged into it.

    Args:
        old_path: The current folder path (e.g. 'Lighting').
        new_path: The new folder path (e.g. 'Lights').

    Returns:
        The number of actors whose folder path was updated.
    """
244 Вызывает SceneTools._require_folder(old_path)
245 Если not new_path
246   Выбрасывает исключение — raise ValueError('new_path must not be empty.')
247 Записывает в old_folders значение sorted( [f for f in SceneTools.get_folders() if f == old_path or f.startswith(old_path + '/')], reverse=True)
250 Записывает в count значение 0
251 Цикл — for actor in SceneTools._eas().get_all_level_actors()
252   Записывает в path значение SceneTools._get_actor_folder(actor)
253   Если path == old_path or path.startswith(old_path + '/')
254     Записывает в updated значение new_path + path[len(old_path):]
255     Вызывает actor.set_folder_path(unreal.Name(updated))
256     Обновляет count операцией += с 1
257 Цикл — for old_folder in old_folders
258   Вызывает SceneTools._les().delete_actor_folder(unreal.Name(old_folder))
259 Возвращает count
```

<a id="sym-2110850"></a>

## delete_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 263 · function

```
int delete_folder(folder_path: str)
```

AST · строки 263–291

```
264 Операция — """Deletes a folder from the outliner.

    Actors directly in the folder are moved to the parent folder. Sub-folders and
    their actors are preserved by re-rooting them under the parent. For example,
    deleting 'Lighting' with a sub-folder 'Lighting/Spotlights' leaves 'Spotlights'
    intact under the parent.

    Args:
        folder_path: The folder path to delete (e.g. 'Lighting/Spotlights').

    Returns:
        The number of actors that were moved.
    """
277 Вызывает SceneTools._require_folder(folder_path)
278 Записывает в parent значение folder_path.rsplit('/', 1)[0] if '/' in folder_path else ''
279 Записывает в count значение 0
280 Цикл — for actor in SceneTools._eas().get_all_level_actors()
281   Записывает в path значение SceneTools._get_actor_folder(actor)
282   Если path == folder_path
283     Вызывает actor.set_folder_path(unreal.Name(parent))
284     Обновляет count операцией += с 1
285   Иначе, если path.startswith(folder_path + '/')
286     Записывает в sub_path значение path[len(folder_path) + 1:]
287     Записывает в new_path значение f'{parent}/{sub_path}' if parent else sub_path
288     Вызывает actor.set_folder_path(unreal.Name(new_path))
289     Обновляет count операцией += с 1
290 Вызывает SceneTools._les().delete_actor_folder(unreal.Name(folder_path))
291 Возвращает count
```

<a id="sym-2110851"></a>

## trace_world

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 295 · function

```
float|None trace_world(start: unreal.Vector, end: unreal.Vector)
```

AST · строки 295–308

```
296 Операция — """Traces a line through the world and returns the distance to the first hit.

    Args:
        start: The start point of the trace in world space.
        end: The end point of the trace in world space.

    Returns:
        The distance from start to the hit point, or None if nothing was hit.
    """
305 Записывает в hit_location значение SceneTools._trace_world(SceneTools._get_world(), start, end)
306 Если hit_location is None
307   Возвращает None
308 Возвращает start.distance(hit_location)
```

<a id="sym-2110852"></a>

## merge_actors

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 312 · function

```
unreal.StaticMeshActor merge_actors( actors: list[unreal.StaticMeshActor], output_path: str, name: str = '', destroy_source_actors: bool = False)
```

AST · строки 312–338

```
315 Операция — """Merges multiple StaticMesh actors into a single mesh asset and actor.

    Args:
        actors: The StaticMeshActors to merge. All must be in the same level.
        output_path: Content path for the merged mesh asset (e.g. '/Game/Meshes/Merged').
        name: Label for the new merged actor. Defaults to the last segment of output_path.
        destroy_source_actors: If True, removes the source actors after merging.

    Returns:
        The merged StaticMeshActor.
    """
326 Если SceneTools._is_pie()
327   Выбрасывает исключение — raise RuntimeError('Cannot merge actors while PIE is active.')
328 Записывает в options значение unreal.MergeStaticMeshActorsOptions()
329 Записывает в options.base_package_name значение output_path
330 Записывает в options.new_actor_label значение name or output_path.rsplit('/', 1)[-1]
331 Записывает в options.destroy_source_actors значение destroy_source_actors
332 Записывает в options.spawn_merged_actor значение True
333 Записывает в smes значение unreal.get_editor_subsystem(unreal.StaticMeshEditorSubsystem)
334 Операция — assert smes
335 Записывает в merged значение smes.merge_static_mesh_actors(actors, options)
336 Если merged is None
337   Выбрасывает исключение — raise RuntimeError('merge_actors failed to produce a merged actor.')
338 Возвращает merged
```

<a id="sym-2110853"></a>

## create_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 342 · function

```
unreal.LevelInstance create_level_instance( level_path: str, name: str, xform: unreal.Transform, parent: unreal.Actor | None = None)
```

AST · строки 342–366

```
345 Операция — """Creates a Level Instance actor in the scene referencing an existing level asset.

    Args:
        level_path: The content path to the level asset (e.g. '/Game/Maps/MyLevel').
        name: The label for the new Level Instance actor.
        xform: The transform for the new actor.
        parent: If set, the new actor will be a child of this actor.

    Returns:
        The created LevelInstance actor.
    """
356 Если not AssetTools.exists(level_path)
357   Выбрасывает исключение — raise RuntimeError( f'Cannot create level instance: {level_path!r} does not exist.')
359 Записывает в world_asset значение unreal.load_asset(level_path)
360 Записывает в actor значение SceneTools._add_actor(name, unreal.LevelInstance.static_class(), xform, parent)
361 Операция — assert isinstance(actor, unreal.LevelInstance)
362 Если not actor.set_world_asset(world_asset)
363   Вызывает SceneTools._eas().destroy_actor(actor)
364   Выбрасывает исключение — raise RuntimeError( f'Failed to assign level {level_path!r} to the level instance.')
366 Возвращает actor
```

<a id="sym-2110854"></a>

## edit_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 370 · function

```
None edit_level_instance(level_instance: unreal.LevelInstance)
```

AST · строки 370–384

```
371 Операция — """Opens a level instance for editing.

    While in edit mode, scene tools such as add_to_scene_from_class and
    remove_from_scene operate within the level instance's sub-level. Only one
    level instance can be in edit mode at a time. Call commit_level_instance
    when done to save or discard changes.

    Args:
        level_instance: The level instance actor to open for editing.
    """
381 Записывает в success значение unreal.InterchangeEditorScriptLibrary.level_instance_enter_edit_mode(level_instance)
382 Если not success
383   Выбрасывает исключение — raise RuntimeError(f"Failed to enter edit mode for level instance '{level_instance.get_name()}'. " "Another level instance may already be in edit mode.")
```

<a id="sym-2110855"></a>

## commit_level_instance

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 388 · function

```
None commit_level_instance( level_instance: unreal.LevelInstance, discard: bool = False)
```

AST · строки 388–412

```
390 Операция — """Saves or discards edits to a level instance and exits edit mode.

    Args:
        level_instance: The level instance actor to commit.
        discard: If True, discards all changes without saving. Defaults to False.
    """
396 Записывает в lib значение unreal.InterchangeEditorScriptLibrary
397 Если not discard
400   Вызывает unreal.EditorLoadingAndSavingUtils.save_dirty_packages(True, True)
401 Если not lib.level_instance_commit(level_instance, discard)
402   Выбрасывает исключение — raise RuntimeError( f'Failed to commit {level_instance.get_actor_label()!r}. ' 'The level instance may not be in edit mode.')
408 Если not discard and lib.level_instance_get_editable_actors(level_instance)
409   Если not lib.level_instance_commit(level_instance, True)
410     Выбрасывает исключение — raise RuntimeError( f'Failed to exit edit mode for {level_instance.get_actor_label()!r} ' 'after saving.')
```

<a id="sym-2110856"></a>

## can_edit

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 416 · function

```
bool can_edit(actor: unreal.Actor)
```

AST · строки 416–427

```
417 Операция — """Checks whether an actor can be edited.

    Args:
        actor: The actor to check.

    Returns:
        True if the actor can be edited, False if it is checked out
        or locked by another user in source control.
    """
426 Записывает в state значение SceneTools._sc_state(actor)
427 Возвращает True if state is None else not state.is_checked_out_other
```

<a id="sym-2110857"></a>

## is_checked_out

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 431 · function

```
bool is_checked_out(actor: unreal.Actor)
```

AST · строки 431–441

```
432 Операция — """Checks whether an actor is checked out by the current user.

    Args:
        actor: The actor to check.

    Returns:
        True if the actor is currently checked out by the current user.
    """
440 Записывает в state значение SceneTools._sc_state(actor)
441 Возвращает False if state is None else state.is_checked_out
```

<a id="sym-2110858"></a>

## save_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 445 · function

```
None save_actor(actor: unreal.Actor)
```

AST · строки 445–457

```
446 Операция — """Saves the actor to disk.

    Args:
        actor: The actor to save.
    """
451 Если not SceneTools._is_external_actor(actor)
452   Выбрасывает исключение — raise RuntimeError( f'{actor.get_actor_label()!r} is not an external actor asset and cannot ' 'be saved individually. Save the level instead.')
455 Записывает в actor_package значение actor.get_package()
456 Если not AssetTools.save_assets([actor_package.get_path_name()])
457   Выбрасывает исключение — raise RuntimeError(f'Failed to save {actor.get_actor_label()!r}.')
```

<a id="sym-2110859"></a>

## _is_external_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 460 · function

```
bool _is_external_actor(actor: unreal.Actor)
```

AST · строки 460–462

```
461 Операция — """Returns True if the actor has its own package (i.e. is a World Partition external actor)."""
462 Возвращает actor.get_package() != actor.get_outer().get_outermost()
```

<a id="sym-2110860"></a>

## _sc_state

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 465 · function

```
unreal.SourceControlState|None _sc_state(actor: unreal.Actor)
```

AST · строки 465–469

```
466 Операция — """Returns the source control state for the actor's package, or None if SC is not enabled."""
467 Если not unreal.SourceControl.is_enabled()
468   Возвращает None
469 Возвращает unreal.SourceControl.query_file_state(actor.get_package().get_path_name(), True)
```

<a id="sym-2110861"></a>

## _is_pie

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 472 · function

```
bool _is_pie()
```

AST · строки 472–474

```
473 Операция — """Returns True if PIE (Play In Editor) is currently active."""
474 Возвращает SceneTools._ues().get_game_world() is not None
```

<a id="sym-2110862"></a>

## _get_world

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 477 · function

```
unreal.World _get_world()
```

AST · строки 477–480

```
478 Операция — """Returns the active world: PIE world if PIE is running, otherwise the editor world."""
479 Записывает в ues значение SceneTools._ues()
480 Возвращает ues.get_game_world() if SceneTools._is_pie() else ues.get_editor_world()
```

<a id="sym-2110863"></a>

## _eas

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 483 · function

```
unreal.EditorActorSubsystem _eas()
```

AST · строки 483–486

```
484 Записывает в eas значение unreal.get_editor_subsystem(unreal.EditorActorSubsystem)
485 Операция — assert eas
486 Возвращает eas
```

<a id="sym-2110864"></a>

## _ues

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 489 · function

```
unreal.UnrealEditorSubsystem _ues()
```

AST · строки 489–492

```
490 Записывает в ues значение unreal.get_editor_subsystem(unreal.UnrealEditorSubsystem)
491 Операция — assert ues
492 Возвращает ues
```

<a id="sym-2110865"></a>

## _les

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 495 · function

```
unreal.LevelEditorSubsystem _les()
```

AST · строки 495–498

```
496 Записывает в les значение unreal.get_editor_subsystem(unreal.LevelEditorSubsystem)
497 Операция — assert les
498 Возвращает les
```

<a id="sym-2110866"></a>

## _add_actor

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 501 · function

```
unreal.Actor _add_actor( name: str, actor_type: unreal.Class | unreal.Object, transform: unreal.Transform, parent: unreal.Actor | None)
```

AST · строки 501–540

```
505 Если SceneTools._is_pie()
506   Выбрасывает исключение — raise RuntimeError('Cannot create actors while PIE is active.')
510 Если parent
511   Записывает в actor_position значение parent.get_actor_transform().transform_location(transform.translation)
512 Иначе
513   Записывает в actor_position значение transform.translation
517 Присваивание — new_actor: unreal.Actor
518 Если isinstance(actor_type, unreal.Class)
519   Записывает в new_actor значение SceneTools._eas().spawn_actor_from_class(actor_type, actor_position)
520   Операция — assert new_actor, f'Cannot create Actor from class {actor_type.get_class_path_name()}'
521 Иначе, если isinstance(actor_type, unreal.Object)
522   Записывает в new_actor значение SceneTools._eas().spawn_actor_from_object(actor_type, actor_position)
523   Операция — assert new_actor, f'Cannot create Actor from object {actor_type.get_path_name()}'
524 Иначе
525   Операция — assert False, f'Unable to create an Actor from {str(actor_type)}'
529 Если parent
530   Вызывает new_actor.attach_to_actor( parent, unreal.Name(), unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD, unreal.AttachmentRule.KEEP_WORLD)
533   Вызывает ActorTools.set_actor_transform(new_actor, transform, False)
534 Иначе
535   Вызывает ActorTools.set_actor_transform(new_actor, transform, True)
538 Вызывает new_actor.set_actor_label(name)
540 Возвращает new_actor
```

<a id="sym-2110867"></a>

## _trace_world

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 543 · function

```
unreal.Vector|None _trace_world( world: unreal.World, start: unreal.Vector, end: unreal.Vector, actors_to_ignore: list[unreal.Actor] | None = None)
```

AST · строки 543–557

```
546 Записывает в ue_to_ignore значение unreal.Array(unreal.Actor)
547 Вызывает ue_to_ignore.extend(actors_to_ignore or [])
548 Записывает в hit_result значение unreal.SystemLibrary.line_trace_single( world, start, end, unreal.TraceTypeQuery.ECC_VISIBILITY, True, ue_to_ignore, unreal.DrawDebugTrace.NONE, True )
557 Возвращает hit_result.to_dict()['location'] if hit_result else None
```

<a id="sym-2110868"></a>

## _require_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 560 · function

```
None _require_folder(folder_path: str)
```

AST · строки 560–563

```
561 Операция — """Raises ValueError if folder_path does not exist in the outliner."""
562 Если folder_path not in SceneTools.get_folders()
563   Выбрасывает исключение — raise ValueError(f'Folder does not exist: {folder_path!r}')
```

<a id="sym-2110869"></a>

## _get_actor_folder

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 566 · function

```
str _get_actor_folder(actor: unreal.Actor)
```

AST · строки 566–572

```
567 Операция — """Returns the actor's folder path as a normalized string.

    Returns an empty string for actors at the root of the outliner.
    """
571 Записывает в folder значение str(actor.get_folder_path())
572 Возвращает '' if folder == 'None' else folder
```

<a id="sym-2110870"></a>

## _actors_in_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 575 · function

```
list[unreal.Actor] _actors_in_bounds( bounds: unreal.Box | None, actor_class: unreal.Class | None, collision_channels: list[unreal.ObjectTypeQuery], candidates: list[unreal.Actor] | None)
```

AST · строки 575–625

```
580 Операция — """Returns actors matching the given criteria.

    Args:
        bounds: If set, only returns actors whose bounds overlap this box.
        actor_class: If set, only returns actors of this class.
        collision_channels: If non-empty (requires bounds), uses a physics overlap query
            restricted to these channels instead of checking all actor bounds.
        candidates: If provided, only these actors are considered. When None, all world
            actors matching actor_class are queried.
    """
590 Вложенное определение — def _matches_class(a: unreal.Actor) -> bool:
594 Если bounds is not None and collision_channels
595   Записывает в center значение bounds.min.add(bounds.max).multiply_float(0.5)
596   Записывает в extent значение bounds.max.subtract(bounds.min).multiply_float(0.5)
597   Записывает в result значение unreal.SystemLibrary.box_overlap_actors( SceneTools._get_world(), center, extent, collision_channels, actor_class or unreal.Actor.static_class(), unreal.Array(unreal.Actor))
602   Записывает в physics_result значение set(result) if result else set()
603   Если candidates is not None
604     Возвращает [a for a in candidates if _matches_class(a) and a in physics_result]
605   Возвращает list(physics_result)
607 Присваивание — actors: list[unreal.Actor]
608 Если candidates is not None
609   Записывает в actors значение [a for a in candidates if _matches_class(a)]
610 Иначе
611   Записывает в query_class значение actor_class or unreal.Actor.static_class()
612   Записывает в actors значение list(unreal.GameplayStatics.get_all_actors_of_class( SceneTools._get_world(), query_class) or [])
615 Если bounds is None
616   Возвращает actors
618 Записывает в result значение []
619 Цикл — for a in actors
620   Записывает в origin, box_extent значение a.get_actor_bounds(False)
621   Записывает в actor_box значение unreal.Box( min=origin.subtract(box_extent), max=origin.add(box_extent))
623   Если actor_box.test_box_box_intersection(bounds)
624     Вызывает result.append(a)
625 Возвращает result
```

<a id="sym-2110871"></a>

## _actors_in_bounds::_matches_class

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 590 · function

```
bool _actors_in_bounds::_matches_class(a: unreal.Actor)
```

AST · строки 590–592

```
591 Возвращает not actor_class or unreal.MathLibrary.class_is_child_of( a.get_class(), actor_class)
```

<a id="sym-2110872"></a>

## _snap_to_ground

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/scene.py, строка 628 · function

```
bool _snap_to_ground(actor: unreal.Actor)
```

AST · строки 628–645

```
629 Записывает в origin, extent значение actor.get_actor_bounds(False)
630 Операция — assert isinstance(extent.z, float)
631 Записывает в vertical_extent значение unreal.Vector(0, 0, extent.z)
632 Записывает в trace_start значение origin.add(vertical_extent.multiply_float(2))
633 Записывает в trace_end значение trace_start.subtract(vertical_extent.multiply_float(10))
634 Записывает в hit_location значение SceneTools._trace_world( SceneTools._get_world(), trace_start, trace_end, [actor])
636 Если hit_location
637   Записывает в root значение actor.root_component
638   Если root
639     Вызывает root.modify()
640   Записывает в position значение actor.get_actor_location()
641   Записывает в bounds_offset значение position.subtract(origin)
642   Вызывает actor.set_actor_location( hit_location.add(vertical_extent).add(bounds_offset), False, True)
644   Возвращает True
645 Возвращает False
```

<a id="sym-2110873"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 16 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str, skeleton: unreal.Skeleton | None = None, import_materials: bool = False, import_textures: bool = False, import_animations: bool = False, create_physics_asset: bool = False)
```

AST · строки 16–64

```
23 Операция — """Imports a mesh file from disk as a SkeletalMesh asset.

    The source file must contain a skeleton hierarchy and skinned mesh data.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source mesh file on disk.
        skeleton: An existing skeleton to bind the imported mesh to. When
            None, a new Skeleton asset is created alongside the mesh.
        import_materials: When True, create Material assets for any materials
            referenced in the file. When False, the imported mesh has no
            materials assigned.
        import_textures: When True, create Texture2D assets for any textures
            referenced by the imported materials. Only effective when
            import_materials is True.
        import_animations: When True, create AnimSequence assets for any
            animations contained in the file.
        create_physics_asset: When True, create a PhysicsAsset bound to the
            imported mesh's skeleton.

    Returns:
        The assets produced by the import. The first entry is the imported
        SkeletalMesh; additional entries may include a newly created
        Skeleton (when none was supplied), a PhysicsAsset, AnimSequences,
        Materials, and Texture2Ds, depending on which options are enabled.
    """
50 Записывает в options значение unreal.FbxImportUI()
51 Записывает в options.automated_import_should_detect_type значение False
52 Записывает в options.import_mesh значение True
53 Записывает в options.import_as_skeletal значение True
54 Записывает в options.mesh_type_to_import значение unreal.FBXImportType.FBXIT_SKELETAL_MESH
55 Записывает в options.original_import_type значение unreal.FBXImportType.FBXIT_SKELETAL_MESH
56 Записывает в options.import_materials значение import_materials
57 Записывает в options.import_textures значение import_textures
58 Записывает в options.import_animations значение import_animations
59 Записывает в options.create_physics_asset значение create_physics_asset
60 Если skeleton is not None
61   Записывает в options.skeleton значение skeleton
62 Возвращает import_asset( folder_path, asset_name, source_file, options=options, factory=unreal.FbxFactory())
```

<a id="sym-2110874"></a>

## get_lod_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 68 · function

```
int get_lod_count(mesh: unreal.SkeletalMesh)
```

AST · строки 68–77

```
69 Операция — """Returns the number of LODs in a skeletal mesh asset.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        The number of LODs.
    """
77 Возвращает SkeletalMeshTools._smes().get_lod_count(mesh)
```

<a id="sym-2110875"></a>

## get_vertex_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 81 · function

```
int get_vertex_count(mesh: unreal.SkeletalMesh, lod_index: int = 0)
```

AST · строки 81–92

```
82 Операция — """Returns the number of vertices in a specific LOD of a skeletal mesh.

    Args:
        mesh: The skeletal mesh asset to query.
        lod_index: The LOD index to query. Defaults to 0 (highest quality).

    Returns:
        The number of vertices in the specified LOD.
    """
91 Вызывает SkeletalMeshTools._validate_lod_index(mesh, lod_index)
92 Возвращает SkeletalMeshTools._smes().get_num_verts(mesh, lod_index)
```

<a id="sym-2110876"></a>

## get_section_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 96 · function

```
int get_section_count(mesh: unreal.SkeletalMesh, lod_index: int = 0)
```

AST · строки 96–111

```
97 Операция — """Returns the number of sections in a specific LOD of a skeletal mesh.

    Sections correspond to individual material slots rendered by a single draw call.
    A mesh may have more sections than material slots if multiple sections share
    the same material.

    Args:
        mesh: The skeletal mesh asset to query.
        lod_index: The LOD index to query. Defaults to 0 (highest quality).

    Returns:
        The number of sections in the specified LOD.
    """
110 Вызывает SkeletalMeshTools._validate_lod_index(mesh, lod_index)
111 Возвращает SkeletalMeshTools._smes().get_num_sections(mesh, lod_index)
```

<a id="sym-2110877"></a>

## get_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 115 · function

```
unreal.BoxSphereBounds get_bounds(mesh: unreal.SkeletalMesh)
```

AST · строки 115–126

```
116 Операция — """Returns the local-space bounding volume of a skeletal mesh.

    The bounds represent the reference pose and do not account for animation.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        The local-space bounding volume as a combined box and sphere.
    """
126 Возвращает mesh.get_bounds()
```

<a id="sym-2110878"></a>

## get_skeleton

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 130 · function

```
unreal.Skeleton get_skeleton(mesh: unreal.SkeletalMesh)
```

AST · строки 130–144

```
131 Операция — """Returns the skeleton asset associated with a skeletal mesh.

    The skeleton defines the bone hierarchy shared across all meshes and
    animations that use it.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        The skeleton asset bound to this mesh.
    """
142 Записывает в skeleton значение mesh.skeleton
143 Операция — assert skeleton, f'{mesh.get_name()} has no skeleton assigned.'
144 Возвращает skeleton
```

<a id="sym-2110879"></a>

## get_bone_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 148 · function

```
list[str] get_bone_names(mesh: unreal.SkeletalMesh)
```

AST · строки 148–162

```
149 Операция — """Returns the names of all bones in a skeletal mesh in hierarchy order.

    Bone names are used to target specific bones for socket attachment, physics
    constraints, and animation retargeting.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        A list of bone names in skeleton order (root first).
    """
160 Записывает в skeleton значение mesh.skeleton
161 Операция — assert skeleton, f'{mesh.get_name()} has no skeleton assigned.'
162 Возвращает [str(n) for n in skeleton.get_reference_pose().get_bone_names()]
```

<a id="sym-2110880"></a>

## get_bone_parent

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 166 · function

```
str get_bone_parent(mesh: unreal.SkeletalMesh, bone_name: str)
```

AST · строки 166–178

```
167 Операция — """Returns the name of a bone's parent, or an empty string for the root bone.

    Args:
        mesh: The skeletal mesh asset to query.
        bone_name: The name of the bone to query.

    Returns:
        The parent bone name, or '' if the bone is the root.
    """
176 Вызывает SkeletalMeshTools._validate_bone_name(mesh, bone_name)
177 Записывает в parent значение SkeletalMeshTools._smes().get_bone_parent(mesh, bone_name)
178 Возвращает str(parent) if str(parent) != 'None' else ''
```

<a id="sym-2110881"></a>

## get_bone_children

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 182 · function

```
list[str] get_bone_children(mesh: unreal.SkeletalMesh, bone_name: str)
```

AST · строки 182–193

```
183 Операция — """Returns the direct children of a bone.

    Args:
        mesh: The skeletal mesh asset to query.
        bone_name: The name of the bone to query.

    Returns:
        A list of direct child bone names, or an empty list for leaf bones.
    """
192 Вызывает SkeletalMeshTools._validate_bone_name(mesh, bone_name)
193 Возвращает [str(n) for n in SkeletalMeshTools._smes().get_bone_children(mesh, bone_name)]
```

<a id="sym-2110882"></a>

## get_material_slots

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 197 · function

```
list[str] get_material_slots(mesh: unreal.SkeletalMesh)
```

AST · строки 197–209

```
198 Операция — """Returns the names of all material slots in a skeletal mesh.

    Material slot names are used when assigning materials to specific parts of
    the mesh. Use these names with get_material and set_material.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        A list of material slot names.
    """
209 Возвращает [str(mat.material_slot_name) for mat in mesh.materials]
```

<a id="sym-2110883"></a>

## get_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 213 · function

```
unreal.MaterialInterface get_material( mesh: unreal.SkeletalMesh, slot_name: str)
```

AST · строки 213–227

```
215 Операция — """Returns the material assigned to a named slot on a skeletal mesh.

    Args:
        mesh: The skeletal mesh asset to query.
        slot_name: The name of the material slot to query.

    Returns:
        The material assigned to the slot.
    """
224 Записывает в slot_index значение SkeletalMeshTools._get_material_slot_index(mesh, slot_name)
225 Записывает в material значение mesh.materials[slot_index].material_interface
226 Операция — assert material, f'No material assigned to slot "{slot_name}" on {mesh.get_name()}.'
227 Возвращает material
```

<a id="sym-2110884"></a>

## set_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 231 · function

```
bool set_material( mesh: unreal.SkeletalMesh, slot_name: str, material: unreal.MaterialInterface)
```

AST · строки 231–256

```
234 Операция — """Assigns a material to a named slot on a skeletal mesh asset.

    This affects all instances of the mesh that do not override the slot material.

    Args:
        mesh: The skeletal mesh asset to modify.
        slot_name: The name of the material slot to assign to.
        material: The material to assign.

    Returns:
        True if the material was assigned successfully.
    """
246 Записывает в slot_index значение SkeletalMeshTools._get_material_slot_index(mesh, slot_name)
247 Вызывает mesh.modify()
248 Записывает в old значение mesh.materials[slot_index]
249 Записывает в new_slot значение unreal.SkeletalMaterial( material_interface=material, material_slot_name=old.material_slot_name, uv_channel_data=old.uv_channel_data)
253 Записывает в materials значение list(mesh.materials)
254 Записывает в materials[slot_index] значение new_slot
255 Записывает в mesh.materials значение materials
256 Возвращает mesh.materials[slot_index].material_interface == material
```

<a id="sym-2110885"></a>

## get_physics_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 260 · function

```
unreal.PhysicsAsset get_physics_asset(mesh: unreal.SkeletalMesh)
```

AST · строки 260–275

```
261 Операция — """Returns the physics asset assigned to a skeletal mesh.

    The physics asset defines the collision bodies and constraints used for
    ragdoll simulation and per-bone physics.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        The physics asset assigned to this mesh.
    """
272 Записывает в physics_asset значение mesh.physics_asset
273 Если not physics_asset
274   Выбрасывает исключение — raise RuntimeError(f'{mesh} has no physics asset assigned.')
275 Возвращает physics_asset
```

<a id="sym-2110886"></a>

## assign_physics_asset

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 279 · function

```
bool assign_physics_asset( mesh: unreal.SkeletalMesh, physics_asset: unreal.PhysicsAsset)
```

AST · строки 279–294

```
282 Операция — """Assigns a physics asset to a skeletal mesh.

    The physics asset must be compatible with the mesh's skeleton. Use this
    to swap physics assets or assign one to a mesh that has none.

    Args:
        mesh: The skeletal mesh asset to modify.
        physics_asset: The physics asset to assign.

    Returns:
        True if the physics asset was assigned successfully.
    """
294 Возвращает SkeletalMeshTools._smes().assign_physics_asset(mesh, physics_asset)
```

<a id="sym-2110887"></a>

## get_morph_target_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 298 · function

```
list[str] get_morph_target_names(mesh: unreal.SkeletalMesh)
```

AST · строки 298–310

```
299 Операция — """Returns the names of all morph targets on a skeletal mesh.

    Morph targets (blend shapes) are per-vertex offsets used to deform the mesh,
    commonly used for facial expressions and cloth simulation.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        A list of morph target names, or an empty list if none exist.
    """
310 Возвращает list(mesh.get_all_morph_target_names())
```

<a id="sym-2110888"></a>

## add_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 314 · function

```
unreal.SkeletalMeshSocket add_socket( mesh: unreal.SkeletalMesh, socket_name: str, bone_name: str)
```

AST · строки 314–350

```
317 Операция — """Adds a named socket to a skeletal mesh attached to a bone.

    Sockets are named attachment points used to attach weapons, accessories,
    or effects at a consistent position relative to a bone.

    Args:
        mesh: The skeletal mesh asset to modify.
        socket_name: The name to give the new socket.
        bone_name: The name of the bone to attach the socket to.

    Returns:
        The newly created socket.
    """
330 Вызывает SkeletalMeshTools._validate_bone_name(mesh, bone_name)
336 Записывает в new_socket значение unreal.new_object(unreal.SkeletalMeshSocket, outer=mesh)
337 Вызывает new_socket.set_socket_parent(mesh, bone_name)
338 Вызывает mesh.modify()
339 Записывает в prev_socket_names значение set(SkeletalMeshTools.get_socket_names(mesh))
340 Вызывает mesh.add_socket(new_socket, False)
341 Записывает в new_socket_names значение set(SkeletalMeshTools.get_socket_names(mesh))
342 Операция — assert len(new_socket_names) == len(prev_socket_names) + 1, ( f'Failed to add socket "{socket_name}" to {mesh}.')
344 Записывает в added_names значение new_socket_names.difference(prev_socket_names)
345 Записывает в added_name значение list(added_names)[0]
346 Если not SkeletalMeshTools._smes().rename_socket(mesh, added_name, socket_name)
347   Выбрасывает исключение — raise RuntimeError(f'Unable to rename {added_name} to {socket_name}')
348 Записывает в result значение mesh.find_socket(socket_name)
349 Операция — assert result, f'Socket "{socket_name}" not found after adding to {mesh.get_name()}.'
350 Возвращает result
```

<a id="sym-2110889"></a>

## get_socket_names

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 354 · function

```
list[str] get_socket_names(mesh: unreal.SkeletalMesh)
```

AST · строки 354–367

```
355 Операция — """Returns the names of all sockets on a skeletal mesh.

    Sockets are named attachment points parented to bones. They are used to
    attach weapons, accessories, or effects at a consistent location.

    Args:
        mesh: The skeletal mesh asset to query.

    Returns:
        A list of socket names, or an empty list if none exist.
    """
366 Возвращает [str(mesh.get_socket_by_index(i).socket_name) for i in range(mesh.num_sockets())]
```

<a id="sym-2110890"></a>

## get_socket_bone

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 371 · function

```
str get_socket_bone(mesh: unreal.SkeletalMesh, socket_name: str)
```

AST · строки 371–382

```
372 Операция — """Returns the name of the bone that a socket is attached to.

    Args:
        mesh: The skeletal mesh asset to query.
        socket_name: The name of the socket to query.

    Returns:
        The name of the parent bone.
    """
381 Записывает в socket значение SkeletalMeshTools._find_socket(mesh, socket_name)
382 Возвращает str(socket.bone_name)
```

<a id="sym-2110891"></a>

## get_socket_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 386 · function

```
unreal.Transform get_socket_transform( mesh: unreal.SkeletalMesh, socket_name: str)
```

AST · строки 386–402

```
388 Операция — """Returns the local transform of a socket relative to its parent bone.

    Args:
        mesh: The skeletal mesh asset to query.
        socket_name: The name of the socket to query.

    Returns:
        The socket's local transform (translation, rotation, scale).
    """
397 Записывает в socket значение SkeletalMeshTools._find_socket(mesh, socket_name)
398 Записывает в transform значение unreal.Transform()
399 Записывает в transform.translation значение socket.relative_location
400 Записывает в transform.rotation значение socket.relative_rotation.quaternion()
401 Записывает в transform.scale3d значение socket.relative_scale
402 Возвращает transform
```

<a id="sym-2110892"></a>

## set_socket_transform

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 406 · function

```
None set_socket_transform( mesh: unreal.SkeletalMesh, socket_name: str, transform: unreal.Transform)
```

AST · строки 406–417

```
409 Операция — """Sets the local transform of a socket relative to its parent bone.

    Args:
        mesh: The skeletal mesh asset to modify.
        socket_name: The name of the socket to modify.
        transform: The new local transform for the socket.
    """
416 Записывает в socket значение SkeletalMeshTools._find_socket(mesh, socket_name)
417 Вызывает socket.set_socket_local_transform(transform)
```

<a id="sym-2110893"></a>

## remove_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 421 · function

```
bool remove_socket(mesh: unreal.SkeletalMesh, socket_name: str)
```

AST · строки 421–432

```
422 Операция — """Removes a named socket from a skeletal mesh.

    Args:
        mesh: The skeletal mesh asset to modify.
        socket_name: The name of the socket to remove.

    Returns:
        True if the socket was removed successfully.
    """
431 Вызывает SkeletalMeshTools._find_socket(mesh, socket_name)
432 Возвращает SkeletalMeshTools._smes().remove_socket(mesh, socket_name)
```

<a id="sym-2110894"></a>

## rename_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 436 · function

```
bool rename_socket( mesh: unreal.SkeletalMesh, old_name: str, new_name: str)
```

AST · строки 436–449

```
438 Операция — """Renames a socket on a skeletal mesh.

    Args:
        mesh: The skeletal mesh asset to modify.
        old_name: The current name of the socket.
        new_name: The new name to give the socket.

    Returns:
        True if the socket was renamed successfully.
    """
448 Вызывает SkeletalMeshTools._find_socket(mesh, old_name)
449 Возвращает SkeletalMeshTools._smes().rename_socket(mesh, old_name, new_name)
```

<a id="sym-2110895"></a>

## _smes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 452 · function

```
unreal.SkeletalMeshEditorSubsystem _smes()
```

AST · строки 452–455

```
453 Записывает в smes значение unreal.get_editor_subsystem(unreal.SkeletalMeshEditorSubsystem)
454 Операция — assert smes
455 Возвращает smes
```

<a id="sym-2110896"></a>

## _validate_lod_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 458 · function

```
None _validate_lod_index(mesh: unreal.SkeletalMesh, lod_index: int)
```

AST · строки 458–468

```
459 Операция — """Ensures that lod_index is valid for the given mesh.

    Args:
        mesh: The skeletal mesh to validate against.
        lod_index: The LOD index to check.
    """
465 Записывает в lod_count значение SkeletalMeshTools._smes().get_lod_count(mesh)
466 Если not 0 <= lod_index < lod_count
467   Выбрасывает исключение — raise ValueError( f'LOD index {lod_index} is out of range. Mesh has {lod_count} LODs.')
```

<a id="sym-2110897"></a>

## _get_material_slot_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 471 · function

```
int _get_material_slot_index(mesh: unreal.SkeletalMesh, slot_name: str)
```

AST · строки 471–485

```
472 Операция — """Returns the index of a named material slot, raising an error if not found.

    Args:
        mesh: The skeletal mesh to query.
        slot_name: The name of the material slot.

    Returns:
        The index of the material slot.
    """
481 Цикл — for i, mat in enumerate(mesh.materials)
482   Если str(mat.material_slot_name) == slot_name
483     Возвращает i
484 Выбрасывает исключение — raise ValueError( f'Material slot "{slot_name}" not found on {mesh.get_name()}.')
```

<a id="sym-2110898"></a>

## _validate_bone_name

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 488 · function

```
None _validate_bone_name(mesh: unreal.SkeletalMesh, bone_name: str)
```

AST · строки 488–496

```
489 Операция — """Raises ValueError if bone_name does not exist in the mesh's skeleton.

    Args:
        mesh: The skeletal mesh to validate against.
        bone_name: The bone name to check.
    """
495 Если bone_name not in SkeletalMeshTools.get_bone_names(mesh)
496   Выбрасывает исключение — raise ValueError(f'Bone "{bone_name}" not found on {mesh.get_name()}.')
```

<a id="sym-2110899"></a>

## _find_socket

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/skeletal_mesh.py, строка 499 · function

```
unreal.SkeletalMeshSocket _find_socket( mesh: unreal.SkeletalMesh, socket_name: str)
```

AST · строки 499–513

```
501 Операция — """Returns the socket with the given name, raising an error if not found.

    Args:
        mesh: The skeletal mesh to query.
        socket_name: The name of the socket.

    Returns:
        The socket object.
    """
510 Записывает в socket значение mesh.find_socket(socket_name)
511 Если not socket
512   Выбрасывает исключение — raise ValueError(f'Socket "{socket_name}" not found on {mesh.get_name()}.')
513 Возвращает socket
```

<a id="sym-2110900"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 15 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str, import_materials: bool = False, import_textures: bool = False, combine_meshes: bool = True)
```

AST · строки 15–54

```
20 Операция — """Imports a mesh file from disk as a StaticMesh asset.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source mesh file on disk.
        import_materials: When True, create Material assets for any materials
            referenced in the file. When False, the imported meshes have no
            materials assigned.
        import_textures: When True, create Texture2D assets for any textures
            referenced by the imported materials. Only effective when
            import_materials is True.
        combine_meshes: When True, all meshes in the file are merged into a
            single StaticMesh. When False, each mesh in the file produces
            its own StaticMesh asset.

    Returns:
        The assets produced by the import. The first entry is the primary
        StaticMesh; additional entries may include extra StaticMeshes (when
        combine_meshes is False) and Material/Texture assets (when the
        corresponding import flags are True).
    """
42 Записывает в options значение unreal.FbxImportUI()
43 Записывает в options.automated_import_should_detect_type значение False
44 Записывает в options.import_mesh значение True
45 Записывает в options.import_as_skeletal значение False
46 Записывает в options.mesh_type_to_import значение unreal.FBXImportType.FBXIT_STATIC_MESH
47 Записывает в options.original_import_type значение unreal.FBXImportType.FBXIT_STATIC_MESH
48 Записывает в options.import_materials значение import_materials
49 Записывает в options.import_textures значение import_textures
50 Записывает в options.import_animations значение False
51 Записывает в options.static_mesh_import_data.combine_meshes значение combine_meshes
52 Возвращает import_asset( folder_path, asset_name, source_file, options=options, factory=unreal.FbxFactory())
```

<a id="sym-2110901"></a>

## get_lod_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 58 · function

```
int get_lod_count(mesh: unreal.StaticMesh)
```

AST · строки 58–67

```
59 Операция — """Returns the number of LODs in a static mesh asset.

    Args:
        mesh: The static mesh asset to query.

    Returns:
        The number of LODs.
    """
67 Возвращает StaticMeshTools._smes().get_lod_count(mesh)
```

<a id="sym-2110902"></a>

## get_triangle_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 71 · function

```
int get_triangle_count(mesh: unreal.StaticMesh, lod_index: int = 0)
```

AST · строки 71–82

```
72 Операция — """Returns the number of triangles in a specific LOD of a static mesh.

    Args:
        mesh: The static mesh asset to query.
        lod_index: The LOD index to query. Defaults to 0 (highest quality).

    Returns:
        The number of triangles in the specified LOD.
    """
81 Вызывает StaticMeshTools._validate_lod_index(mesh, lod_index)
82 Возвращает mesh.get_num_triangles(lod_index)
```

<a id="sym-2110903"></a>

## get_vertex_count

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 86 · function

```
int get_vertex_count(mesh: unreal.StaticMesh, lod_index: int = 0)
```

AST · строки 86–97

```
87 Операция — """Returns the number of vertices in a specific LOD of a static mesh.

    Args:
        mesh: The static mesh asset to query.
        lod_index: The LOD index to query. Defaults to 0 (highest quality).

    Returns:
        The number of vertices in the specified LOD.
    """
96 Вызывает StaticMeshTools._validate_lod_index(mesh, lod_index)
97 Возвращает StaticMeshTools._smes().get_number_verts(mesh, lod_index)
```

<a id="sym-2110904"></a>

## get_bounds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 101 · function

```
unreal.Box get_bounds(mesh: unreal.StaticMesh)
```

AST · строки 101–110

```
102 Операция — """Returns the local-space bounding box of a static mesh.

    Args:
        mesh: The static mesh asset to query.

    Returns:
        The local-space axis-aligned bounding box.
    """
110 Возвращает mesh.get_bounding_box()
```

<a id="sym-2110905"></a>

## get_material_slots

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 114 · function

```
list[str] get_material_slots(mesh: unreal.StaticMesh)
```

AST · строки 114–126

```
115 Операция — """Returns the names of all material slots in a static mesh.

    Material slot names are used when assigning materials to specific parts of
    the mesh. Use these names with get_material and set_material.

    Args:
        mesh: The static mesh asset to query.

    Returns:
        A list of material slot names.
    """
126 Возвращает [str(mat.material_slot_name) for mat in mesh.static_materials]
```

<a id="sym-2110906"></a>

## get_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 130 · function

```
unreal.MaterialInterface get_material(mesh: unreal.StaticMesh, slot_name: str)
```

AST · строки 130–143

```
131 Операция — """Returns the material assigned to a named slot on a static mesh.

    Args:
        mesh: The static mesh asset to query.
        slot_name: The name of the material slot to query.

    Returns:
        The material assigned to the slot.
    """
140 Записывает в slot_index значение StaticMeshTools._get_material_slot_index(mesh, slot_name)
141 Записывает в material значение mesh.get_material(slot_index)
142 Операция — assert material, f'No material assigned to slot "{slot_name}" on {mesh.get_name()}.'
143 Возвращает material
```

<a id="sym-2110907"></a>

## set_material

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 147 · function

```
bool set_material( mesh: unreal.StaticMesh, slot_name: str, material: unreal.MaterialInterface)
```

AST · строки 147–166

```
150 Операция — """Assigns a material to a named slot on a static mesh asset.

    This affects all instances of the mesh that do not override the slot material.
    Use set_component_material_override to change materials on a single instance.

    Args:
        mesh: The static mesh asset to modify.
        slot_name: The name of the material slot to assign to.
        material: The material to assign.

    Returns:
        True if the material was assigned successfully.
    """
163 Записывает в slot_index значение StaticMeshTools._get_material_slot_index(mesh, slot_name)
164 Вызывает mesh.modify()
165 Вызывает mesh.set_material(slot_index, material)
166 Возвращает mesh.get_material(slot_index) == material
```

<a id="sym-2110908"></a>

## get_lod_thresholds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 170 · function

```
list[float] get_lod_thresholds(mesh: unreal.StaticMesh)
```

AST · строки 170–184

```
171 Операция — """Returns the screen-size thresholds at which each LOD becomes active.

    Screen size is a ratio of the mesh's screen height to the viewport height. A value
    of 1.0 means the mesh fills the full viewport height; values above 1.0 are valid and
    mean the mesh must appear larger than the viewport before the next LOD activates.
    Each LOD activates when the mesh appears smaller than its threshold.

    Args:
        mesh: The static mesh asset to query.

    Returns:
        A list of screen-size threshold values, one per LOD.
    """
184 Возвращает list(StaticMeshTools._smes().get_lod_screen_sizes(mesh))
```

<a id="sym-2110909"></a>

## set_lod_thresholds

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 188 · function

```
bool set_lod_thresholds(mesh: unreal.StaticMesh, thresholds: list[float])
```

AST · строки 188–219

```
189 Операция — """Sets the screen-size thresholds at which each LOD becomes active.

    Screen size is a ratio of the mesh's screen height to the viewport height. A value
    of 1.0 means the mesh fills the full viewport height; values above 1.0 are valid and
    mean the mesh must appear larger than the viewport before the next LOD activates.
    Thresholds must be in strictly descending order (LOD 0 has the largest threshold),
    and there must be exactly one threshold per LOD.

    Args:
        mesh: The static mesh asset to modify.
        thresholds: Screen-size threshold values, one per LOD, in descending order.

    Returns:
        True if the thresholds were applied successfully.
    """
204 Записывает в smes значение StaticMeshTools._smes()
205 Записывает в lod_count значение smes.get_lod_count(mesh)
206 Если len(thresholds) != lod_count
207   Выбрасывает исключение — raise ValueError( f'Expected {lod_count} threshold(s) (one per LOD), got {len(thresholds)}.')
209 Цикл — for i, t in enumerate(thresholds)
210   Если t <= 0.0
211     Выбрасывает исключение — raise ValueError( f'Threshold at index {i} must be greater than 0.0, got {t}.')
213 Цикл — for i in range(1, len(thresholds))
214   Если thresholds[i] >= thresholds[i - 1]
215     Выбрасывает исключение — raise ValueError( f'Thresholds must be in strictly descending order. ' f'threshold[{i}]={thresholds[i]} is not less than ' f'threshold[{i - 1}]={thresholds[i - 1]}.')
219 Возвращает smes.set_lod_screen_sizes(mesh, thresholds)
```

<a id="sym-2110910"></a>

## generate_lods

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 223 · function

```
int generate_lods(mesh: unreal.StaticMesh, triangle_percents: list[float])
```

AST · строки 223–249

```
224 Операция — """Auto-generates LODs for a static mesh using triangle reduction.

    Each entry in triangle_percents creates one additional LOD. The value is the
    fraction of triangles to keep relative to LOD 0, from just above 0.0 (nearly
    empty) to 1.0 (full detail). For example, [0.5, 0.25] creates LOD1 with 50%
    of the original triangles and LOD2 with 25%.

    Args:
        mesh: The static mesh asset to modify.
        triangle_percents: Triangle retention fraction for each generated LOD.

    Returns:
        The total number of LODs after the operation, including LOD 0.
    """
238 Вызывает StaticMeshTools._validate_triangle_percents(triangle_percents)
241 Записывает в reduction_settings значение unreal.Array(unreal.StaticMeshReductionSettings)
242 Цикл — for pct in [1.0, *triangle_percents]
243   Записывает в setting значение unreal.StaticMeshReductionSettings()
244   Записывает в setting.percent_triangles значение pct
245   Вызывает reduction_settings.append(setting)
246 Записывает в options значение unreal.StaticMeshReductionOptions()
247 Записывает в options.auto_compute_lod_screen_size значение True
248 Записывает в options.reduction_settings значение reduction_settings
249 Возвращает StaticMeshTools._smes().set_lods(mesh, options)
```

<a id="sym-2110911"></a>

## remove_lods

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 253 · function

```
bool remove_lods(mesh: unreal.StaticMesh)
```

AST · строки 253–262

```
254 Операция — """Removes all auto-generated LODs from a static mesh, keeping only LOD 0.

    Args:
        mesh: The static mesh asset to modify.

    Returns:
        True if LODs were removed successfully.
    """
262 Возвращает StaticMeshTools._smes().remove_lods(mesh)
```

<a id="sym-2110912"></a>

## generate_convex_collisions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 266 · function

```
bool generate_convex_collisions( mesh: unreal.StaticMesh, hull_count: int = 4, max_hull_verts: int = 16, hull_precision: int = 100000)
```

AST · строки 266–284

```
269 Операция — """Generates convex hull collision shapes for a static mesh.

    Convex hulls provide accurate collision for physics simulation. More hulls
    improve accuracy but increase runtime cost. Replaces any existing collision.

    Args:
        mesh: The static mesh asset to modify.
        hull_count: The number of convex hulls to generate.
        max_hull_verts: The maximum number of vertices per hull.
        hull_precision: Controls the voxel precision of the decomposition.

    Returns:
        True if convex collision was generated successfully.
    """
283 Возвращает StaticMeshTools._smes().set_convex_decomposition_collisions( mesh, hull_count, max_hull_verts, hull_precision)
```

<a id="sym-2110913"></a>

## remove_collisions

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 288 · function

```
bool remove_collisions(mesh: unreal.StaticMesh)
```

AST · строки 288–297

```
289 Операция — """Removes all collision shapes from a static mesh.

    Args:
        mesh: The static mesh asset to modify.

    Returns:
        True if all collision shapes were removed.
    """
297 Возвращает StaticMeshTools._smes().remove_collisions(mesh)
```

<a id="sym-2110914"></a>

## is_nanite_enabled

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 301 · function

```
bool is_nanite_enabled(mesh: unreal.StaticMesh)
```

AST · строки 301–313

```
302 Операция — """Returns whether Nanite is enabled for a static mesh.

    Nanite is Unreal's virtualized geometry system that renders highly detailed
    meshes efficiently. It is most beneficial for meshes with many triangles.

    Args:
        mesh: The static mesh asset to query.

    Returns:
        True if Nanite is enabled for this mesh.
    """
313 Возвращает StaticMeshTools._smes().get_nanite_settings(mesh).enabled
```

<a id="sym-2110915"></a>

## set_nanite_enabled

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 317 · function

```
None set_nanite_enabled(mesh: unreal.StaticMesh, enabled: bool)
```

AST · строки 317–330

```
318 Операция — """Enables or disables Nanite for a static mesh.

    Changing this setting triggers a mesh rebuild. Nanite is most beneficial for
    high-polygon meshes. Low-polygon meshes may not benefit from Nanite.

    Args:
        mesh: The static mesh asset to modify.
        enabled: True to enable Nanite, False to disable it.
    """
327 Записывает в smes значение StaticMeshTools._smes()
328 Записывает в settings значение smes.get_nanite_settings(mesh)
329 Записывает в settings.enabled значение enabled
330 Вызывает smes.set_nanite_settings(mesh, settings)
```

<a id="sym-2110916"></a>

## _validate_triangle_percents

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 333 · function

```
None _validate_triangle_percents(triangle_percents: list[float])
```

AST · строки 333–344

```
334 Операция — """Validates triangle reduction percentages for LOD generation.

    Args:
        triangle_percents: Triangle retention fractions to validate.
    """
339 Если len(triangle_percents) == 0
340   Выбрасывает исключение — raise ValueError('triangle_percents must not be empty.')
341 Цикл — for pct in triangle_percents
342   Если not 0.0 < pct <= 1.0
343     Выбрасывает исключение — raise ValueError( f'Triangle percent {pct} must be between 0.0 (exclusive) and 1.0 (inclusive).')
```

<a id="sym-2110917"></a>

## _get_material_slot_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 347 · function

```
int _get_material_slot_index(mesh: unreal.StaticMesh, slot_name: str)
```

AST · строки 347–361

```
348 Операция — """Returns the index of a named material slot, raising an error if not found.

    Args:
        mesh: The static mesh to query.
        slot_name: The name of the material slot.

    Returns:
        The index of the material slot.
    """
357 Записывает в slot_index значение mesh.get_material_index(slot_name)
358 Если slot_index < 0
359   Выбрасывает исключение — raise ValueError( f'Material slot "{slot_name}" not found on {mesh.get_name()}.')
361 Возвращает slot_index
```

<a id="sym-2110918"></a>

## _validate_lod_index

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 364 · function

```
None _validate_lod_index(mesh: unreal.StaticMesh, lod_index: int)
```

AST · строки 364–374

```
365 Операция — """Ensures that lod_index is valid for the given mesh.

    Args:
        mesh: The static mesh to validate against.
        lod_index: The LOD index to check.
    """
371 Записывает в lod_count значение StaticMeshTools._smes().get_lod_count(mesh)
372 Если not 0 <= lod_index < lod_count
373   Выбрасывает исключение — raise ValueError( f'LOD index {lod_index} is out of range. Mesh has {lod_count} LODs.')
```

<a id="sym-2110919"></a>

## _smes

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/static_mesh.py, строка 377 · function

```
unreal.StaticMeshEditorSubsystem _smes()
```

AST · строки 377–380

```
378 Записывает в smes значение unreal.get_editor_subsystem(unreal.StaticMeshEditorSubsystem)
379 Операция — assert smes
380 Возвращает smes
```

<a id="sym-2110920"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 20 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str)
```

AST · строки 20–59

```
23 Операция — """Imports a file from disk as a StringTable asset.

    The file must have a header row with at least 'Key' and 'SourceString'
    columns. Additional meta-data columns are imported but the namespace
    is not - the StringTable's namespace is derived from its asset path.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source file on disk.

    Returns:
        The assets produced by the import (a single StringTable).
    """
37 Если not os.path.isfile(source_file)
38   Выбрасывает исключение — raise FileNotFoundError(f'Source file not found: {source_file}')
39 Записывает в ext значение os.path.splitext(source_file)[1].lower().lstrip('.')
40 Если ext != 'csv'
41   Выбрасывает исключение — raise ValueError( f'StringTable import only supports ".csv" files, got ".{ext}".')
43 Записывает в asset_path значение f'{folder_path}/{asset_name}'
44 Записывает в string_table значение StringTableTools.create(folder_path, asset_name)
45 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
46 Защищённый блок — try
47   Если not unreal.StringTableLibrary.import_table_from_csv_file( table_id, source_file)
49     Выбрасывает исключение — raise RuntimeError( f'Failed to import "{source_file}" into StringTable "{asset_path}".')
51   Обработчик исключения — except Exception: # Best-effort cleanup of the empty asset; never let a delete failure # replace the original import exception.
54     Защищённый блок — try
55       Вызывает AssetTools.delete(asset_path)
56       Обработчик исключения — except Exception
57         Операция — pass
58     Выбрасывает исключение — raise
59 Возвращает [string_table]
```

<a id="sym-2110921"></a>

## create

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 63 · function

```
unreal.StringTable create(folder_path: str, asset_name: str)
```

AST · строки 63–78

```
64 Операция — """Creates a new StringTable asset.

    Args:
        folder_path: The path to the folder that will contain the asset.
        asset_name: The name of the asset.

    Returns:
        The created StringTable.
    """
73 Записывает в asset значение create_asset( folder_path, asset_name, unreal.StringTable.static_class(), unreal.StringTableFactory())
76 Если not isinstance(asset, unreal.StringTable)
77   Выбрасывает исключение — raise ValueError(f'Unable to create StringTable in {folder_path}/{asset_name}')
78 Возвращает asset
```

<a id="sym-2110922"></a>

## get_table_id

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 82 · function

```
str get_table_id(string_table: unreal.StringTable)
```

AST · строки 82–94

```
83 Операция — """Returns the table ID for a StringTable asset.

    The table ID is derived from the asset's package path and is used
    to reference the string table in text properties and localisation.

    Args:
        string_table: The StringTable asset to query.

    Returns:
        The table ID as a string.
    """
94 Возвращает str(unreal.StringTableLibrary.get_table_id(string_table))
```

<a id="sym-2110923"></a>

## get_namespace

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 98 · function

```
str get_namespace(string_table: unreal.StringTable)
```

AST · строки 98–108

```
99 Операция — """Returns the namespace of a StringTable asset.

    Args:
        string_table: The StringTable asset to query.

    Returns:
        The namespace string.
    """
107 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
108 Возвращает unreal.StringTableLibrary.get_table_namespace(table_id)
```

<a id="sym-2110924"></a>

## list_keys

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 112 · function

```
list[str] list_keys(string_table: unreal.StringTable)
```

AST · строки 112–122

```
113 Операция — """Lists all keys in the string table.

    Args:
        string_table: The StringTable asset to query.

    Returns:
        A list of key strings.
    """
121 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
122 Возвращает list(unreal.StringTableLibrary.get_keys_from_string_table(table_id))
```

<a id="sym-2110925"></a>

## get_entry

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 126 · function

```
str get_entry(string_table: unreal.StringTable, key: str)
```

AST · строки 126–138

```
127 Операция — """Returns the source string for a specific key.

    Args:
        string_table: The StringTable asset to query.
        key: The key whose string value to retrieve.

    Returns:
        The source string for the key.
    """
136 Вызывает StringTableTools._ensure_key_exists(string_table, key)
137 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
138 Возвращает unreal.StringTableLibrary.get_table_entry_source_string(table_id, key)
```

<a id="sym-2110926"></a>

## set_entry

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 142 · function

```
None set_entry(string_table: unreal.StringTable, key: str, value: str)
```

AST · строки 142–155

```
143 Операция — """Adds or updates an entry in the string table.

    If the key already exists its value is replaced; otherwise a new entry
    is created.

    Args:
        string_table: The StringTable asset to modify.
        key: The key for the entry.
        value: The source string value for the entry.
    """
153 Записывает в entries значение StringTableTools._get_all_entries(string_table)
154 Записывает в entries[key] значение value
155 Вызывает StringTableTools._import_entries(string_table, entries)
```

<a id="sym-2110927"></a>

## remove_entry

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 159 · function

```
None remove_entry(string_table: unreal.StringTable, key: str)
```

AST · строки 159–173

```
160 Операция — """Removes an entry from the string table.

    Args:
        string_table: The StringTable asset to modify.
        key: The key of the entry to remove.
    """
166 Вызывает StringTableTools._ensure_key_exists(string_table, key)
167 Записывает в entries значение StringTableTools._get_all_entries(string_table)
168 Операция — del entries[key]
169 Если not entries
170   Выбрасывает исключение — raise RuntimeError( f'Cannot remove the last entry "{key}" from a StringTable. ' 'The API does not support clearing all entries programmatically.')
173 Вызывает StringTableTools._import_entries(string_table, entries)
```

<a id="sym-2110928"></a>

## _ensure_key_exists

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 176 · function

```
None _ensure_key_exists(string_table: unreal.StringTable, key: str)
```

AST · строки 176–178

```
177 Если key not in StringTableTools.list_keys(string_table)
178   Выбрасывает исключение — raise ValueError(f'Key "{key}" does not exist in the string table.')
```

<a id="sym-2110929"></a>

## _get_all_entries

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 181 · function

```
dict[str,str] _get_all_entries(string_table: unreal.StringTable)
```

AST · строки 181–186

```
182 Операция — """Returns all entries as a dict of key -> source string."""
183 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
184 Записывает в keys значение unreal.StringTableLibrary.get_keys_from_string_table(table_id)
185 Возвращает {k: unreal.StringTableLibrary.get_table_entry_source_string(table_id, k) for k in keys}
```

<a id="sym-2110930"></a>

## _import_entries

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/string_table.py, строка 189 · function

```
None _import_entries(string_table: unreal.StringTable, entries: dict[str, str])
```

AST · строки 189–197

```
190 Операция — """Replaces all entries in the string table via CSV import."""
191 Записывает в output значение io.StringIO()
192 Записывает в writer значение csv.writer(output)
193 Вызывает writer.writerow(['Key', 'SourceString'])
194 Цикл — for key, value in entries.items()
195   Вызывает writer.writerow([key, value])
196 Записывает в table_id значение unreal.StringTableLibrary.get_table_id(string_table)
197 Вызывает unreal.StringTableLibrary.import_table_from_csv_string(table_id, output.getvalue())
```

<a id="sym-2110931"></a>

## import_file

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/texture.py, строка 15 · function

```
list[unreal.Object] import_file( folder_path: str, asset_name: str, source_file: str)
```

AST · строки 15–31

```
18 Операция — """Imports an image file from disk as a Texture2D asset.

    Args:
        folder_path: The content-browser folder to create the asset in.
        asset_name: The name of the new asset.
        source_file: The absolute path to the source image file on disk.

    Returns:
        The assets produced by the import (typically a single Texture2D).
    """
30 Вызывает require_factory_supports(source_file, unreal.TextureFactory())
31 Возвращает import_asset(folder_path, asset_name, source_file)
```

<a id="sym-2110932"></a>

## get_size

Plugins/Experimental/Toolsets/EditorToolset/Content/Python/editor_toolset/toolsets/texture.py, строка 35 · function

```
unreal.IntPoint get_size(texture: unreal.Texture2D)
```

AST · строки 35–44

```
36 Операция — """Returns the dimensions of a Texture2D in pixels.

    Args:
        texture: The Texture2D to query.

    Returns:
        A vector x is the width and y is the height, both in pixels.
    """
44 Возвращает unreal.IntPoint(texture.blueprint_get_size_x(), texture.blueprint_get_size_y())
```

<a id="sym-2110933"></a>

## _reload

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/__init__.py, строка 3 · function

```
_reload()
```

AST · строки 3–33

```
4 Операция — """Reload metahuman_toolset package modules.

    Use during development to reload modules that have changed.

    Usage:
        import metahuman_toolset
        metahuman_toolset._reload()
    """
12 Операция — import importlib
13 Операция — import sys
14 Операция — import unreal
16 Записывает в package_name значение 'metahuman_toolset'
17 Записывает в modules_to_reload значение []
18 Записывает в package_to_reload значение None
20 Цикл — for module_name, module in sys.modules.items()
21   Если module_name == package_name
22     Записывает в package_to_reload значение module
23   Иначе, если module_name.startswith(package_name + '.')
24     Если hasattr(module, '__file__') and module.__file__ is not None
25       Вызывает modules_to_reload.append(module)
27 Цикл — for module in modules_to_reload
28   Вызывает importlib.reload(module)
29   Вызывает unreal.log(f"[MetaHumanGenerator] Reloaded {module}")
31 Если package_to_reload
32   Вызывает importlib.reload(package_to_reload)
33   Вызывает unreal.log(f"[MetaHumanGenerator] Reloaded {package_to_reload}")
```

<a id="sym-2110934"></a>

## _get_body_constraints_and_ranges

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 28 · function

```
tuple[list,dict[str,tuple[float,float]]] _get_body_constraints_and_ranges(character: unreal.Object)
```

AST · строки 28–46

```
29 Операция — """Get body constraints and extract parameter ranges."""
30 Записывает в body_constraints значение _METAHUMAN_SUBSYSTEM.get_body_constraints( character=character, scale_measurement_ranges_with_height=False )
34 Если not body_constraints
35   Выбрасывает исключение — raise RuntimeError("Failed to get body constraints from character")
37 Записывает в param_ranges значение {}
38 Цикл — for constraint in body_constraints
39   Записывает в constraint_name значение str(constraint.name)
40   Если constraint_name in _BODY_PARAM_NAMES
41     Записывает в param_ranges[constraint_name] значение (float(constraint.min_measurement), float(constraint.max_measurement))
43 Если not param_ranges
44   Выбрасывает исключение — raise RuntimeError("No body parameters found in character constraints")
46 Возвращает body_constraints, param_ranges
```

<a id="sym-2110935"></a>

## begin_edit

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 135 · function

```
MetaHumanEditSession begin_edit(object_path: str)
```

AST · строки 135–146

```
136 Операция — """Begin editing a MetaHuman character. Call this FIRST before any other MetaHuman tools.

    Args:
        object_path: Asset path

    Returns:
        Session to pass to other tools

    IMPORTANT: Always call end_edit() when done to commit changes.
    """
146 Возвращает get_or_create_session(object_path, cache=True)
```

<a id="sym-2110936"></a>

## end_edit

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 149 · function

```
None end_edit(session: MetaHumanEditSession)
```

AST · строки 149–155

```
150 Операция — """End editing a MetaHuman character. Call this LAST after all modifications.

    Args:
        session: Session from begin_edit()
    """
155 Вызывает session.finalize()
```

<a id="sym-2110937"></a>

## get_body_shape

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 158 · function

```
BodyShape get_body_shape(session: MetaHumanEditSession)
```

AST · строки 158–187

```
159 Операция — """Get MetaHuman body shape parameters.

    Args:
        session: Session from begin_edit()

    Returns:
        Current body shape parameters
    """
167 Записывает в body_constraints, param_ranges значение _get_body_constraints_and_ranges(session.character)
168 Записывает в params_scaled значение {}
169 Цикл — for constraint in body_constraints
170   Записывает в name значение str(constraint.name)
171   Если name not in _BODY_PARAM_NAMES
172     Переходит к следующей итерации — continue
174   Записывает в raw_value значение constraint.target_measurement
175   Если name == _BODY_PARAM_HEIGHT
176     Записывает в scaled_value значение unreal.MathLibrary.f_clamp(raw_value, param_ranges[name][0], param_ranges[name][1])
177   Иначе
178     Записывает в normalized значение unreal.MathLibrary.normalize_to_range(raw_value, param_ranges[name][0], param_ranges[name][1])
179     Записывает в scaled_value значение unreal.MathLibrary.f_clamp(normalized, 0.0, 1.0)
180   Записывает в params_scaled[name] значение scaled_value
182 Записывает в body_shape значение BodyShape()
183 Записывает в body_shape.masculine_feminine значение params_scaled.get(_BODY_PARAM_MASCULINE_FEMININE)
184 Записывает в body_shape.fat значение params_scaled.get(_BODY_PARAM_FAT)
185 Записывает в body_shape.muscularity значение params_scaled.get(_BODY_PARAM_MUSCULARITY)
186 Записывает в body_shape.height_cm значение params_scaled.get(_BODY_PARAM_HEIGHT)
187 Возвращает body_shape
```

<a id="sym-2110938"></a>

## set_body_shape

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 190 · function

```
None set_body_shape(session: MetaHumanEditSession, body_shape: BodyShape)
```

AST · строки 190–231

```
191 Операция — """Set MetaHuman body shape.

    Args:
        session: Session from begin_edit()
        body_shape: Body shape parameters to apply
    """
197 Если all(v is None for v in [body_shape.masculine_feminine, body_shape.fat, body_shape.muscularity, body_shape.height_cm])
198   Вызывает unreal.log_warning(f"[MetaHumanGenerator] set_body_shape called with no parameters for {session.object_path}")
199   Завершает вызов без значения
201 Записывает в body_constraints, param_ranges значение _get_body_constraints_and_ranges(session.character)
202 Записывает в constraints_dict значение {str(c.name): c for c in body_constraints}
204 Записывает в updates значение []
205 Если body_shape.masculine_feminine is not None
206   Вызывает updates.append((_BODY_PARAM_MASCULINE_FEMININE, body_shape.masculine_feminine))
207 Если body_shape.fat is not None
208   Вызывает updates.append((_BODY_PARAM_FAT, body_shape.fat))
209 Если body_shape.muscularity is not None
210   Вызывает updates.append((_BODY_PARAM_MUSCULARITY, body_shape.muscularity))
211 Если body_shape.height_cm is not None
212   Вызывает updates.append((_BODY_PARAM_HEIGHT, body_shape.height_cm))
214 Цикл — for name, value in updates
215   Если name not in constraints_dict
216     Переходит к следующей итерации — continue
217   Записывает в constraint значение constraints_dict[name]
218   Записывает в constraint.is_active значение True
219   Если name == _BODY_PARAM_HEIGHT
220     Записывает в constraint.target_measurement значение unreal.MathLibrary.f_clamp(value, param_ranges[name][0], param_ranges[name][1])
221   Иначе
222     Записывает в clamped значение unreal.MathLibrary.f_clamp(value, 0.0, 1.0)
223     Записывает в constraint.target_measurement значение unreal.MathLibrary.lerp(param_ranges[name][0], param_ranges[name][1], clamped)
225 Вызывает _METAHUMAN_SUBSYSTEM.set_body_constraints( character=session.character, body_constraints=list(constraints_dict.values()) )
229 Вызывает _METAHUMAN_SUBSYSTEM.commit_body_state(character=session.character)
230 Вызывает _METAHUMAN_WRAPPER.reset_neck_to_body(session.character)
231 Вызывает unreal.log(f"[MetaHumanGenerator] Body shape applied to {session.object_path}")
```

<a id="sym-2110939"></a>

## get_skin_tone

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 234 · function

```
SkinTone get_skin_tone(session: MetaHumanEditSession)
```

AST · строки 234–247

```
235 Операция — """Get MetaHuman skin tone.

    Args:
        session: Session from begin_edit()

    Returns:
        Current skin tone parameters
    """
243 Записывает в skin_settings значение session.character.skin_settings
244 Записывает в skin_tone значение SkinTone()
245 Записывает в skin_tone.lightness значение skin_settings.skin.u
246 Записывает в skin_tone.redness значение skin_settings.skin.v
247 Возвращает skin_tone
```

<a id="sym-2110940"></a>

## set_skin_tone

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 250 · function

```
None set_skin_tone(session: MetaHumanEditSession, skin_tone: SkinTone)
```

AST · строки 250–262

```
251 Операция — """Set MetaHuman skin tone.

    Args:
        session: Session from begin_edit()
        skin_tone: Skin tone parameters to apply
    """
257 Записывает в skin_settings значение session.character.skin_settings
258 Записывает в skin_settings.skin.u значение skin_tone.lightness
259 Записывает в skin_settings.skin.v значение skin_tone.redness
261 Вызывает _METAHUMAN_SUBSYSTEM.commit_skin_settings(character=session.character, skin_settings=skin_settings)
262 Вызывает unreal.log(f"[MetaHumanGenerator] Skin tone applied to {session.object_path}")
```

<a id="sym-2110941"></a>

## get_eye_color

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 265 · function

```
EyeColor get_eye_color(session: MetaHumanEditSession)
```

AST · строки 265–278

```
266 Операция — """Get MetaHuman eye color.

    Args:
        session: Session from begin_edit()

    Returns:
        Current eye color parameters
    """
274 Записывает в eyes_settings значение session.character.eyes_settings
275 Записывает в eye_color значение EyeColor()
276 Записывает в eye_color.temperature значение eyes_settings.eye_right.iris.primary_color_u
277 Записывает в eye_color.brightness значение eyes_settings.eye_right.iris.primary_color_v
278 Возвращает eye_color
```

<a id="sym-2110942"></a>

## set_eye_color

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 281 · function

```
None set_eye_color(session: MetaHumanEditSession, eye_color: EyeColor)
```

AST · строки 281–304

```
282 Операция — """Set MetaHuman eye color.

    Args:
        session: Session from begin_edit()
        eye_color: Eye color parameters to apply
    """
288 Записывает в eyes_settings значение session.character.eyes_settings
290 Записывает в eyes_settings.eye_right.iris.primary_color_u значение eye_color.temperature
291 Записывает в eyes_settings.eye_right.iris.primary_color_v значение eye_color.brightness
292 Записывает в eyes_settings.eye_right.iris.secondary_color_u значение eye_color.temperature
293 Записывает в eyes_settings.eye_right.iris.secondary_color_v значение eye_color.brightness
295 Записывает в eyes_settings.eye_left.iris.primary_color_u значение eye_color.temperature
296 Записывает в eyes_settings.eye_left.iris.primary_color_v значение eye_color.brightness
297 Записывает в eyes_settings.eye_left.iris.secondary_color_u значение eye_color.temperature
298 Записывает в eyes_settings.eye_left.iris.secondary_color_v значение eye_color.brightness
300 Вызывает _METAHUMAN_SUBSYSTEM.commit_eyes_settings( character=session.character, eyes_settings=eyes_settings )
304 Вызывает unreal.log(f"[MetaHumanGenerator] Eye color applied to {session.object_path}")
```

<a id="sym-2110943"></a>

## create

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/metahuman.py, строка 307 · function

```
unreal.MetaHumanCharacter create(asset_path: str)
```

AST · строки 307–331

```
308 Операция — """Create a new MetaHuman character asset.

    Args:
        asset_path: Asset path where the MetaHuman will be created

    Returns:
        Created MetaHuman character asset
    """
316 Записывает в asset_tools значение unreal.AssetToolsHelpers.get_asset_tools()
317 Записывает в asset_pkg значение unreal.Paths.get_path(asset_path)
318 Записывает в asset_name значение unreal.Paths.get_base_filename(asset_path)
320 Записывает в factory значение unreal.new_object(type=unreal.MetaHumanCharacterFactoryNew)
321 Записывает в asset значение asset_tools.create_asset( asset_name=asset_name, package_path=asset_pkg, asset_class=unreal.MetaHumanCharacter, factory=factory )
328 Если not asset
329   Выбрасывает исключение — raise RuntimeError(f"Failed to create MetaHuman asset at {asset_path}")
330 Вызывает unreal.log(f"[MetaHumanGenerator] Created MetaHuman asset at {asset_path}")
331 Возвращает asset
```

<a id="sym-2110944"></a>

## initialize

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/session.py, строка 18 · function

```
initialize(self)
```

AST · строки 18–26

```
19 Операция — """Enter edit mode for the character."""
20 Если not _METAHUMAN_SUBSYSTEM.is_object_added_for_editing(self.character)
21   Вызывает unreal.log(f"[MetaHumanGenerator] Entering edit mode for {self.object_path}")
22   Если not _METAHUMAN_SUBSYSTEM.try_add_object_to_edit(character=self.character)
23     Выбрасывает исключение — raise ValueError("Failed to add character to edit mode")
24   Записывает в self.is_in_edit_mode значение True
25 Иначе
26   Вызывает unreal.log(f"[MetaHumanGenerator] Character {self.object_path} already in edit mode")
```

<a id="sym-2110945"></a>

## finalize

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/session.py, строка 28 · function

```
finalize(self)
```

AST · строки 28–36

```
29 Операция — """Exit edit mode and remove from cache."""
30 Если self.is_in_edit_mode
31   Вызывает unreal.log(f"[MetaHumanGenerator] Exiting edit mode for {self.object_path}")
32   Если _METAHUMAN_SUBSYSTEM.is_object_added_for_editing(self.character)
33     Вызывает _METAHUMAN_SUBSYSTEM.remove_object_to_edit(self.character)
34   Записывает в self.is_in_edit_mode значение False
35 Если self.object_path in _session_cache
36   Операция — del _session_cache[self.object_path]
```

<a id="sym-2110946"></a>

## get_or_create_session

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/session.py, строка 41 · function

```
MetaHumanEditSession get_or_create_session(object_path: str, cache: bool = True)
```

AST · строки 41–71

```
42 Операция — """Get cached edit session or create new one.

    Args:
        object_path: Path to MetaHuman character asset
        cache: If True, cache the session for reuse (default: True)

    Returns:
        MetaHumanEditSession for the character.
    """
51 Если object_path in _session_cache
52   Вызывает unreal.log(f"[MetaHumanGenerator] Cache HIT for {object_path}, reusing session")
53   Возвращает _session_cache[object_path]
55 Вызывает unreal.log(f"[MetaHumanGenerator] Cache MISS for {object_path}, creating new session")
56 Записывает в character значение unreal.load_object(None, object_path)
57 Если not character
58   Выбрасывает исключение — raise ValueError(f"Failed to load MetaHuman asset at {object_path}")
60 Записывает в session значение unreal.new_object(MetaHumanEditSession)
61 Если not session
62   Выбрасывает исключение — raise RuntimeError("Failed to create MetaHumanEditSession object")
64 Записывает в session.object_path значение object_path
65 Записывает в session.character значение character
66 Записывает в session.is_in_edit_mode значение False
67 Вызывает session.initialize()
69 Если cache
70   Записывает в _session_cache[object_path] значение session
71 Возвращает session
```

<a id="sym-2110947"></a>

## clear_session_cache

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/session.py, строка 74 · function

```
None clear_session_cache()
```

AST · строки 74–82

```
75 Операция — """Clear all cached edit sessions and exit their edit modes.

    Useful for testing and cleanup. Exits edit mode for all cached sessions.
    """
79 Цикл — for session in list(_session_cache.values())
80   Вызывает session.finalize()
81 Вызывает _session_cache.clear()
82 Вызывает unreal.log("[MetaHumanGenerator] Session cache cleared")
```

<a id="sym-2110948"></a>

## _cleanup_on_shutdown

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/session.py, строка 85 · function

```
None _cleanup_on_shutdown()
```

AST · строки 85–91

```
86 Операция — """Cleanup function called on plugin shutdown."""
87 Защищённый блок — try
88   Если _METAHUMAN_SUBSYSTEM
89     Вызывает clear_session_cache()
90   Обработчик исключения — except
91     Операция — pass
```

<a id="sym-2110949"></a>

## run_tests

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/__init__.py, строка 7 · function

```
run_tests(test_name=None, vv=1)
```

AST · строки 7–32

```
8 Операция — """Run all tests.

    If param 'test_name' is not None, only run tests matching that name.
    Param 'vv' sets the test runner verbosity level.
    """
13 Записывает в pattern значение 'test*.py'
14 Если test_name
15   Записывает в pattern значение f'{test_name}*.py'
17 Записывает в suite значение unittest.defaultTestLoader.discover('metahuman_toolset.tests', pattern)
18 Записывает в test_runner значение unittest.TextTestRunner( verbosity=vv, stream=sys.stdout, buffer=True)
20 Записывает в test_result значение test_runner.run(suite)
24 Если not test_result.wasSuccessful()
25   Цикл — for error in test_result.errors
26     Записывает в test_case, traceback значение error
27     Вызывает print(f'ERROR: {test_case}', file=sys.stderr)
28     Вызывает print(traceback, file=sys.stderr)
29   Цикл — for failure in test_result.failures
30     Записывает в test_case, traceback значение failure
31     Вызывает print(f'FAIL: {test_case}', file=sys.stderr)
32     Вызывает print(traceback, file=sys.stderr)
```

<a id="sym-2110950"></a>

## setUp

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 13 · function

```
setUp(self)
```

AST · строки 13–32

```
14 Операция — """Create test MetaHuman character."""
15 Если not unreal.MetaHumanGeneratorSubsystemWrapper.is_optional_content_installed()
16   Вызывает self.skipTest("MetaHuman optional content not installed")
18 Записывает в self.test_path значение "/Game/TestMetaHuman"
20 Если unreal.EditorAssetLibrary.does_asset_exist(self.test_path)
21   Вызывает unreal.EditorAssetLibrary.delete_asset(self.test_path)
23 Записывает в asset_tools значение unreal.AssetToolsHelpers.get_asset_tools()
24 Записывает в factory значение unreal.new_object(type=unreal.MetaHumanCharacterFactoryNew)
25 Записывает в self.test_character значение asset_tools.create_asset( asset_name="TestMetaHuman", package_path="/Game", asset_class=unreal.MetaHumanCharacter, factory=factory )
31 Вызывает self.assertIsNotNone(self.test_character, "Failed to create test character")
32 Записывает в self.session значение MetaHumanToolset.begin_edit(self.test_path)
```

<a id="sym-2110951"></a>

## tearDown

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 34 · function

```
tearDown(self)
```

AST · строки 34–41

```
35 Операция — """Clean up test character."""
36 Если hasattr(self, 'session') and self.session
37   Вызывает MetaHumanToolset.end_edit(self.session)
38 Вызывает clear_session_cache()
39 Если self.test_character and unreal.EditorAssetLibrary.does_asset_exist(self.test_path)
40   Вызывает unreal.EditorAssetLibrary.delete_asset(self.test_path)
41 Вызывает unreal.SystemLibrary.collect_garbage()
```

<a id="sym-2110952"></a>

## test_get_skin_tone

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 43 · function

```
test_get_skin_tone(self)
```

AST · строки 43–50

```
44 Операция — """Test getting skin tone from MetaHuman character."""
45 Записывает в skin_tone значение MetaHumanToolset.get_skin_tone(self.session)
46 Вызывает self.assertIsInstance(skin_tone, SkinTone)
47 Вызывает self.assertGreaterEqual(skin_tone.lightness, 0.0)
48 Вызывает self.assertLessEqual(skin_tone.lightness, 1.0)
49 Вызывает self.assertGreaterEqual(skin_tone.redness, 0.0)
50 Вызывает self.assertLessEqual(skin_tone.redness, 1.0)
```

<a id="sym-2110953"></a>

## test_set_get_skin_tone

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 52 · function

```
test_set_get_skin_tone(self)
```

AST · строки 52–60

```
53 Операция — """Test setting and getting skin tone."""
54 Записывает в new_tone значение SkinTone()
55 Записывает в new_tone.lightness значение 0.5
56 Записывает в new_tone.redness значение 0.7
57 Вызывает MetaHumanToolset.set_skin_tone(self.session, new_tone)
58 Записывает в retrieved_tone значение MetaHumanToolset.get_skin_tone(self.session)
59 Вызывает self.assertAlmostEqual(retrieved_tone.lightness, 0.5, places=2)
60 Вызывает self.assertAlmostEqual(retrieved_tone.redness, 0.7, places=2)
```

<a id="sym-2110954"></a>

## test_get_body_shape

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 62 · function

```
test_get_body_shape(self)
```

AST · строки 62–77

```
63 Операция — """Test getting body shape from MetaHuman character."""
64 Записывает в body_shape значение MetaHumanToolset.get_body_shape(self.session)
65 Вызывает self.assertIsInstance(body_shape, BodyShape)
66 Если body_shape.masculine_feminine is not None
67   Вызывает self.assertGreaterEqual(body_shape.masculine_feminine, 0.0)
68   Вызывает self.assertLessEqual(body_shape.masculine_feminine, 1.0)
69 Если body_shape.fat is not None
70   Вызывает self.assertGreaterEqual(body_shape.fat, 0.0)
71   Вызывает self.assertLessEqual(body_shape.fat, 1.0)
72 Если body_shape.muscularity is not None
73   Вызывает self.assertGreaterEqual(body_shape.muscularity, 0.0)
74   Вызывает self.assertLessEqual(body_shape.muscularity, 1.0)
75 Если body_shape.height_cm is not None
76   Вызывает self.assertGreaterEqual(body_shape.height_cm, 135.0)
77   Вызывает self.assertLessEqual(body_shape.height_cm, 220.0)
```

<a id="sym-2110955"></a>

## test_set_get_body_shape

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 79 · function

```
test_set_get_body_shape(self)
```

AST · строки 79–91

```
80 Операция — """Test setting and getting body shape."""
81 Записывает в new_shape значение BodyShape()
82 Записывает в new_shape.masculine_feminine значение 0.3
83 Записывает в new_shape.fat значение 0.4
84 Записывает в new_shape.muscularity значение 0.6
85 Записывает в new_shape.height_cm значение 175.0
86 Вызывает MetaHumanToolset.set_body_shape(self.session, new_shape)
87 Записывает в retrieved_shape значение MetaHumanToolset.get_body_shape(self.session)
88 Вызывает self.assertAlmostEqual(retrieved_shape.masculine_feminine, 0.3, places=1)
89 Вызывает self.assertAlmostEqual(retrieved_shape.fat, 0.4, places=1)
90 Вызывает self.assertAlmostEqual(retrieved_shape.muscularity, 0.6, places=1)
91 Вызывает self.assertAlmostEqual(retrieved_shape.height_cm, 175.0, places=0)
```

<a id="sym-2110956"></a>

## test_get_eye_color

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 93 · function

```
test_get_eye_color(self)
```

AST · строки 93–100

```
94 Операция — """Test getting eye color from MetaHuman character."""
95 Записывает в eye_color значение MetaHumanToolset.get_eye_color(self.session)
96 Вызывает self.assertIsInstance(eye_color, EyeColor)
97 Вызывает self.assertGreaterEqual(eye_color.temperature, 0.0)
98 Вызывает self.assertLessEqual(eye_color.temperature, 1.0)
99 Вызывает self.assertGreaterEqual(eye_color.brightness, 0.0)
100 Вызывает self.assertLessEqual(eye_color.brightness, 1.0)
```

<a id="sym-2110957"></a>

## test_set_get_eye_color

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 102 · function

```
test_set_get_eye_color(self)
```

AST · строки 102–110

```
103 Операция — """Test setting and getting eye color."""
104 Записывает в new_color значение EyeColor()
105 Записывает в new_color.temperature значение 0.8
106 Записывает в new_color.brightness значение 0.6
107 Вызывает MetaHumanToolset.set_eye_color(self.session, new_color)
108 Записывает в retrieved_color значение MetaHumanToolset.get_eye_color(self.session)
109 Вызывает self.assertAlmostEqual(retrieved_color.temperature, 0.8, places=2)
110 Вызывает self.assertAlmostEqual(retrieved_color.brightness, 0.6, places=2)
```

<a id="sym-2110958"></a>

## test_instantiate_metahuman_asset

Plugins/Experimental/Toolsets/MetaHumanGenerator/Content/Python/metahuman_toolset/tests/test_metahuman.py, строка 112 · function

```
test_instantiate_metahuman_asset(self)
```

AST · строки 112–123

```
113 Операция — """Test creating a new MetaHuman asset."""
114 Записывает в test_asset_path значение "/Game/TestMetaHumanInstantiate"
115 Защищённый блок — try
116   Записывает в asset значение MetaHumanToolset.create(test_asset_path)
117   Вызывает self.assertIsNotNone(asset)
118   Вызывает self.assertEqual(asset.get_class().get_name(), "MetaHumanCharacter")
119   Вызывает self.assertTrue(unreal.EditorAssetLibrary.does_asset_exist(test_asset_path))
120 finally
121   Если unreal.EditorAssetLibrary.does_asset_exist(test_asset_path)
122     Вызывает unreal.EditorAssetLibrary.delete_asset(test_asset_path)
123   Вызывает unreal.SystemLibrary.collect_garbage()
```

<a id="sym-2110959"></a>

## setUp

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 27 · function

```
setUp(self)
```

AST · строки 27–63

```
28 Вызывает super().setUp()
29 Записывает в self._stack значение ExitStack()
30 Записывает в self._test_folder значение self._stack.enter_context(create_temp_folder())
32 Записывает в self.sequence значение SequencerTools.create_level_sequence( self._test_folder, 'MixerTestSequence' )
35 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence( self.sequence )
38 Вызывает SequencerTools.set_playback_range(self.sequence, 0, 120)
40 Записывает в mesh значение unreal.load_asset(_MANNEQUIN_MESH_PATH)
41 Если not mesh
42   Вызывает self.skipTest(f'Mannequin mesh not found at {_MANNEQUIN_MESH_PATH}')
43 Записывает в self.actor значение unreal.EditorLevelLibrary.spawn_actor_from_class( unreal.SkeletalMeshActor, unreal.Vector(0, 0, 0), unreal.Rotator(0, 0, 0), )
48 Если not self.actor
49   Вызывает self.skipTest('Failed to spawn SkeletalMeshActor')
50 Записывает в skel_comp значение self.actor.get_editor_property('skeletal_mesh_component')
51 Вызывает skel_comp.set_skeletal_mesh_asset(mesh)
53 Записывает в subsystem значение unreal.get_editor_subsystem( unreal.LevelSequenceEditorSubsystem )
56 Записывает в bindings значение subsystem.add_actors([self.actor])
57 Записывает в self.binding значение bindings[0]
60 Записывает в self.mixer_track значение SequencerTools.add_track_to_binding( self.binding, unreal.MovieSceneAnimationMixerTrack.static_class() )
```

<a id="sym-2110960"></a>

## tearDown

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 65 · function

```
None tearDown(self)
```

AST · строки 65–85

```
66 Защищённый блок — try
67   Вызывает unreal.LevelSequenceEditorBlueprintLibrary.empty_selection()
68   Обработчик исключения — except Exception
69     Операция — pass
70 Защищённый блок — try
71   Записывает в editor_actor_sub значение unreal.get_editor_subsystem( unreal.EditorActorSubsystem )
74   Вызывает editor_actor_sub.clear_actor_selection_set()
75   Обработчик исключения — except Exception
76     Операция — pass
77 Вызывает unreal.LevelSequenceEditorBlueprintLibrary.close_level_sequence()
78 Если self.actor
79   Вызывает self.actor.destroy_actor()
80 Записывает в self.sequence значение None
81 Записывает в self.binding значение None
82 Записывает в self.actor значение None
83 Записывает в self.mixer_track значение None
84 Вызывает self._stack.close()
85 Вызывает super().tearDown()
```

<a id="sym-2110961"></a>

## test_add_and_count_layers

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 91 · function

```
test_add_and_count_layers(self)
```

AST · строки 91–99

```
92 Операция — """Add layers and verify the count increases."""
93 Записывает в initial значение SequencerAnimMixerTools.get_mixer_layer_count(self.mixer_track)
94 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
95 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
96 Вызывает self.assertEqual( SequencerAnimMixerTools.get_mixer_layer_count(self.mixer_track), initial + 2 )
```

<a id="sym-2110962"></a>

## test_get_mixer_layers

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 101 · function

```
test_get_mixer_layers(self)
```

AST · строки 101–107

```
102 Операция — """get_mixer_layers returns layer objects matching the count."""
103 Записывает в initial_count значение SequencerAnimMixerTools.get_mixer_layer_count(self.mixer_track)
104 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
105 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
106 Записывает в layers значение SequencerAnimMixerTools.get_mixer_layers(self.mixer_track)
107 Вызывает self.assertEqual(len(layers), initial_count + 2)
```

<a id="sym-2110963"></a>

## test_insert_mixer_layer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 109 · function

```
test_insert_mixer_layer(self)
```

AST · строки 109–117

```
110 Операция — """Insert a layer at index 0 and verify count increases."""
111 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
112 Вызывает SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
113 Записывает в count_before значение SequencerAnimMixerTools.get_mixer_layer_count(self.mixer_track)
114 Записывает в layer значение SequencerAnimMixerTools.insert_mixer_layer(self.mixer_track, 0)
115 Вызывает self.assertIsNotNone(layer)
116 Записывает в count_after значение SequencerAnimMixerTools.get_mixer_layer_count(self.mixer_track)
117 Вызывает self.assertEqual(count_after, count_before + 1)
```

<a id="sym-2110964"></a>

## test_layer_name_roundtrip

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 119 · function

```
test_layer_name_roundtrip(self)
```

AST · строки 119–124

```
120 Операция — """Set and get a layer name."""
121 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
122 Вызывает SequencerAnimMixerTools.set_layer_name(layer, 'TestLayer')
123 Записывает в result значение SequencerAnimMixerTools.get_layer_name(layer)
124 Вызывает self.assertEqual(result, 'TestLayer')
```

<a id="sym-2110965"></a>

## test_is_layer_empty

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 126 · function

```
test_is_layer_empty(self)
```

AST · строки 126–129

```
127 Операция — """A newly created layer should be empty."""
128 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
129 Вызывает self.assertTrue(SequencerAnimMixerTools.is_layer_empty(layer))
```

<a id="sym-2110966"></a>

## test_get_layer_sections_empty

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 131 · function

```
test_get_layer_sections_empty(self)
```

AST · строки 131–135

```
132 Операция — """An empty layer should have no sections."""
133 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
134 Записывает в sections значение SequencerAnimMixerTools.get_layer_sections(layer)
135 Вызывает self.assertEqual(len(sections), 0)
```

<a id="sym-2110967"></a>

## test_get_layer_index

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 137 · function

```
test_get_layer_index(self)
```

AST · строки 137–143

```
138 Операция — """Layer index should match insertion order."""
139 Записывает в layer_a значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
140 Записывает в layer_b значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
141 Записывает в idx_a значение SequencerAnimMixerTools.get_layer_index(layer_a)
142 Записывает в idx_b значение SequencerAnimMixerTools.get_layer_index(layer_b)
143 Вызывает self.assertLess(idx_a, idx_b)
```

<a id="sym-2110968"></a>

## test_add_animation_to_mixer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 149 · function

```
test_add_animation_to_mixer(self)
```

AST · строки 149–163

```
150 Операция — """Add an animation to a layer and verify the layer is no longer empty."""
151 Записывает в anim значение unreal.load_asset(_ANIM_PATH)
152 Если not anim
153   Вызывает self.skipTest(f'Animation asset not found at {_ANIM_PATH}')
154 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
155 Записывает в layers значение SequencerAnimMixerTools.get_mixer_layers(self.mixer_track)
156 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
157 Записывает в section значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 0, anim )
160 Вызывает self.assertIsNotNone(section)
161 Вызывает self.assertFalse(SequencerAnimMixerTools.is_layer_empty(layer))
162 Записывает в sections значение SequencerAnimMixerTools.get_layer_sections(layer)
163 Вызывает self.assertEqual(len(sections), 1)
```

<a id="sym-2110969"></a>

## test_add_child_track_to_layer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 165 · function

```
test_add_child_track_to_layer(self)
```

AST · строки 165–177

```
166 Операция — """Add a child track to a mixer layer and verify the layer has content."""
167 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
168 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
169 Вызывает self.assertTrue(SequencerAnimMixerTools.is_layer_empty(layer))
170 Записывает в child значение SequencerAnimMixerTools.add_child_track_to_layer( self.mixer_track, self.binding, unreal.MovieSceneControlRigParameterTrack.static_class(), layer_index )
175 Вызывает self.assertIsNotNone(child)
177 Вызывает self.assertFalse(SequencerAnimMixerTools.is_layer_empty(layer))
```

<a id="sym-2110970"></a>

## test_get_transitions_for_section_with_overlap

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 183 · function

```
test_get_transitions_for_section_with_overlap(self)
```

AST · строки 183–204

```
184 Операция — """Overlapping sections should produce at least one transition."""
185 Записывает в anim значение unreal.load_asset(_ANIM_PATH)
186 Если not anim
187   Вызывает self.skipTest(f'Animation asset not found at {_ANIM_PATH}')
188 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
189 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
190 Записывает в sec_a значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 0, anim )
193 Записывает в sec_b значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 30, anim )
196 Записывает в transitions значение SequencerAnimMixerTools.get_transitions_for_section( self.mixer_track, sec_a )
199 Вызывает self.assertGreaterEqual(len(transitions), 1)
201 Цикл — for t in transitions
202   Вызывает self.assertTrue( SequencerAnimMixerTools.get_transition_info(t) is not None )
```

<a id="sym-2110971"></a>

## test_get_transition_between_overlapping

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 206 · function

```
test_get_transition_between_overlapping(self)
```

AST · строки 206–225

```
207 Операция — """get_transition_between returns a transition for overlapping sections."""
208 Записывает в anim значение unreal.load_asset(_ANIM_PATH)
209 Если not anim
210   Вызывает self.skipTest(f'Animation asset not found at {_ANIM_PATH}')
211 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
212 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
213 Записывает в sec_a значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 0, anim )
216 Записывает в sec_b значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 30, anim )
219 Записывает в transition значение SequencerAnimMixerTools.get_transition_between( self.mixer_track, sec_a, sec_b )
222 Вызывает self.assertIsNotNone(transition)
223 Записывает в name значение SequencerAnimMixerTools.get_transition_name(transition)
224 Вызывает self.assertIsInstance(name, str)
225 Вызывает self.assertGreater(len(name), 0)
```

<a id="sym-2110972"></a>

## test_transition_info_and_name

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 227 · function

```
test_transition_info_and_name(self)
```

AST · строки 227–256

```
228 Операция — """Verify transition info and name on overlapping sections."""
229 Записывает в anim значение unreal.load_asset(_ANIM_PATH)
230 Если not anim
231   Вызывает self.skipTest(f'Animation asset not found at {_ANIM_PATH}')
232 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
233 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
234 Записывает в sec_a значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 0, anim )
237 Записывает в sec_b значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 30, anim )
240 Записывает в transition значение SequencerAnimMixerTools.get_transition_between( self.mixer_track, sec_a, sec_b )
243 Если not transition
244   Записывает в transitions значение SequencerAnimMixerTools.get_transitions_for_section( self.mixer_track, sec_a )
247   Если transitions
248     Записывает в transition значение transitions[0]
249 Если transition
250   Записывает в info_str значение SequencerAnimMixerTools.get_transition_info(transition)
251   Записывает в info значение json.loads(info_str)
252   Вызывает self.assertIn('name', info)
253   Вызывает self.assertIn('is_valid', info)
254   Записывает в name значение SequencerAnimMixerTools.get_transition_name(transition)
255   Вызывает self.assertIsInstance(name, str)
256   Вызывает self.assertGreater(len(name), 0)
```

<a id="sym-2110973"></a>

## test_change_transition_type

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 258 · function

```
test_change_transition_type(self)
```

AST · строки 258–286

```
259 Операция — """Change a transition's type and verify it returns a new object."""
260 Записывает в anim значение unreal.load_asset(_ANIM_PATH)
261 Если not anim
262   Вызывает self.skipTest(f'Animation asset not found at {_ANIM_PATH}')
263 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
264 Записывает в layer_index значение SequencerAnimMixerTools.get_layer_index(layer)
265 Записывает в sec_a значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 0, anim )
268 Записывает в sec_b значение SequencerAnimMixerTools.add_animation_to_mixer( self.mixer_track, layer_index, 30, anim )
271 Записывает в transitions значение SequencerAnimMixerTools.get_transitions_for_section( self.mixer_track, sec_a )
274 Если not transitions
275   Записывает в transitions значение SequencerAnimMixerTools.get_transitions_for_section( self.mixer_track, sec_b )
278 Если transitions
279   Записывает в transition значение transitions[0]
280   Записывает в original_name значение SequencerAnimMixerTools.get_transition_name(transition)
281   Вызывает self.assertGreater(len(original_name), 0)
283   Записывает в new_t значение SequencerAnimMixerTools.change_transition_type( transition, transition.get_class() )
286   Вызывает self.assertIsNotNone(new_t)
```

<a id="sym-2110974"></a>

## test_get_compatible_decorations

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 292 · function

```
test_get_compatible_decorations(self)
```

AST · строки 292–299

```
293 Операция — """Compatible decorations should return a non-empty list of classes."""
294 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
295 Записывает в compat значение SequencerAnimMixerTools.get_compatible_decorations(layer)
296 Вызывает self.assertGreaterEqual(len(compat), 1)
298 Цикл — for cls in compat
299   Вызывает self.assertTrue(hasattr(cls, 'get_name'))
```

<a id="sym-2110975"></a>

## test_add_get_remove_decoration

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/tests/test_mixer_toolset.py, строка 301 · function

```
test_add_get_remove_decoration(self)
```

AST · строки 301–319

```
302 Операция — """Add, find, and remove a decoration on a mixer layer."""
303 Записывает в layer значение SequencerAnimMixerTools.add_mixer_layer(self.mixer_track)
304 Защищённый блок — try
305   Записывает в compat значение SequencerAnimMixerTools.get_compatible_decorations(layer)
306   Обработчик исключения — except Exception
307     Вызывает self.skipTest('Layer does not support decorations')
308 Если not compat
309   Вызывает self.skipTest('No compatible decoration types available')
310 Записывает в deco_class значение compat[0]
311 Записывает в decoration значение SequencerAnimMixerTools.add_decoration(layer, deco_class)
312 Вызывает self.assertIsNotNone(decoration)
313 Записывает в found значение SequencerAnimMixerTools.find_decoration(layer, deco_class)
314 Вызывает self.assertIsNotNone(found)
315 Записывает в all_decos значение SequencerAnimMixerTools.get_decorations(layer)
316 Вызывает self.assertGreaterEqual(len(all_decos), 1)
317 Вызывает SequencerAnimMixerTools.remove_decoration(layer, deco_class)
318 Записывает в found_after значение SequencerAnimMixerTools.find_decoration(layer, deco_class)
319 Вызывает self.assertIsNone(found_after)
```

<a id="sym-2110976"></a>

## get_mixer_layers

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 28 · function

```
list[unreal.MovieSceneAnimationMixerLayer] get_mixer_layers( track: unreal.MovieSceneAnimationMixerTrack )
```

AST · строки 28–41

```
31 Операция — """Get all layers in an Anim Mixer track.

    Args:
        track: The Anim Mixer track to query.

    Returns:
        List of MovieSceneAnimationMixerLayer objects.
    """
39 Если not track
40   Выбрасывает исключение — raise ValueError("Track is None.")
41 Возвращает list(track.get_layers())
```

<a id="sym-2110977"></a>

## get_mixer_layer_count

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 45 · function

```
int get_mixer_layer_count( track: unreal.MovieSceneAnimationMixerTrack )
```

AST · строки 45–58

```
48 Операция — """Get the number of layers in an Anim Mixer track.

    Args:
        track: The Anim Mixer track to query.

    Returns:
        The layer count.
    """
56 Если not track
57   Выбрасывает исключение — raise ValueError("Track is None.")
58 Возвращает track.get_layer_count()
```

<a id="sym-2110978"></a>

## add_mixer_layer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 62 · function

```
unreal.MovieSceneAnimationMixerLayer add_mixer_layer( track: unreal.MovieSceneAnimationMixerTrack )
```

AST · строки 62–78

```
65 Операция — """Add a new empty layer at the end of the Anim Mixer track.

    Args:
        track: The Anim Mixer track to add a layer to.

    Returns:
        The newly created MovieSceneAnimationMixerLayer.
    """
73 Если not track
74   Выбрасывает исключение — raise ValueError("Track is None.")
75 Записывает в layer значение track.add_layer()
76 Если not layer
77   Выбрасывает исключение — raise ValueError("Failed to add layer to Anim Mixer track.")
78 Возвращает layer
```

<a id="sym-2110979"></a>

## insert_mixer_layer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 82 · function

```
unreal.MovieSceneAnimationMixerLayer insert_mixer_layer( track: unreal.MovieSceneAnimationMixerTrack, index: int )
```

AST · строки 82–104

```
86 Операция — """Insert a new layer at a specific index in the Anim Mixer track.

    Args:
        track: The Anim Mixer track to insert a layer into.
        index: The zero-based index at which to insert the layer.

    Returns:
        The newly created MovieSceneAnimationMixerLayer.
    """
95 Если not track
96   Выбрасывает исключение — raise ValueError("Track is None.")
97 Если index < 0
98   Выбрасывает исключение — raise ValueError(f"Layer index must be non-negative, got {index}.")
99 Записывает в layer значение track.insert_layer(index)
100 Если not layer
101   Выбрасывает исключение — raise ValueError( f"Failed to insert layer at index {index} in Anim Mixer track." )
104 Возвращает layer
```

<a id="sym-2110980"></a>

## add_animation_to_mixer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 108 · function

```
unreal.MovieSceneSection add_animation_to_mixer( track: unreal.MovieSceneAnimationMixerTrack, layer_index: int, start_frame: int, anim_sequence: unreal.AnimSequenceBase )
```

AST · строки 108–139

```
114 Операция — """Add a skeletal animation to a specific layer in the Anim Mixer.

    Args:
        track: The Anim Mixer track.
        layer_index: The zero-based index of the target layer.
        start_frame: The frame at which the animation starts.
        anim_sequence: The AnimSequence asset to add.

    Returns:
        The newly created MovieSceneSection for the animation.
    """
125 Если not track
126   Выбрасывает исключение — raise ValueError("Track is None.")
127 Если not anim_sequence
128   Выбрасывает исключение — raise ValueError("Anim sequence is None.")
129 Если layer_index < 0
130   Выбрасывает исключение — raise ValueError( f"Layer index must be non-negative, got {layer_index}." )
133 Записывает в frame значение unreal.FrameNumber(value=start_frame)
134 Записывает в section значение track.add_animation(layer_index, frame, anim_sequence)
135 Если not section
136   Выбрасывает исключение — raise ValueError( f"Failed to add animation to layer {layer_index}." )
139 Возвращает section
```

<a id="sym-2110981"></a>

## add_child_track_to_layer

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 143 · function

```
unreal.MovieSceneTrack add_child_track_to_layer( track: unreal.MovieSceneAnimationMixerTrack, binding: unreal.SequencerBindingProxy, track_class: unreal.Class, layer_index: int )
```

AST · строки 143–175

```
149 Операция — """Add a child track (e.g. Control Rig) to a mixer layer.

    The child track occupies the entire layer. Layers support either
    animation sections or a single child track, not both. This is the
    UI operation of adding a track type to an empty mixer layer.

    Args:
        track: The Anim Mixer track.
        binding: The binding that owns this mixer track.
        track_class: The track class to add (e.g. MovieSceneControlRigParameterTrack).
        layer_index: The zero-based layer index to add the track to.

    Returns:
        The newly created child track.
    """
164 Если not track
165   Выбрасывает исключение — raise ValueError("Track is None.")
166 Если not binding
167   Выбрасывает исключение — raise ValueError("Binding is None.")
168 Записывает в child значение track.add_child_track_to_layer( binding.get_id(), track_class, layer_index )
171 Если not child
172   Выбрасывает исключение — raise ValueError( f"Failed to add child track to layer {layer_index}." )
175 Возвращает child
```

<a id="sym-2110982"></a>

## get_layer_name

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 179 · function

```
str get_layer_name( layer: unreal.MovieSceneAnimationMixerLayer )
```

AST · строки 179–192

```
182 Операция — """Get the display name of an Anim Mixer layer.

    Args:
        layer: The layer to query.

    Returns:
        The layer's display name.
    """
190 Если not layer
191   Выбрасывает исключение — raise ValueError("Layer is None.")
192 Возвращает str(layer.get_display_name())
```

<a id="sym-2110983"></a>

## set_layer_name

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 196 · function

```
bool set_layer_name( layer: unreal.MovieSceneAnimationMixerLayer, name: str )
```

AST · строки 196–211

```
200 Операция — """Set the display name of an Anim Mixer layer.

    Args:
        layer: The layer to rename.
        name: The new display name.
    """
206 Если not layer
207   Выбрасывает исключение — raise ValueError("Layer is None.")
208 Если not name
209   Выбрасывает исключение — raise ValueError("Name is empty.")
210 Вызывает layer.set_display_name(unreal.Text(name))
211 Возвращает True
```

<a id="sym-2110984"></a>

## get_layer_sections

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 215 · function

```
list[unreal.MovieSceneSection] get_layer_sections( layer: unreal.MovieSceneAnimationMixerLayer )
```

AST · строки 215–228

```
218 Операция — """Get all animation sections on an Anim Mixer layer.

    Args:
        layer: The layer to query.

    Returns:
        List of MovieSceneSection objects on the layer.
    """
226 Если not layer
227   Выбрасывает исключение — raise ValueError("Layer is None.")
228 Возвращает list(layer.get_sections())
```

<a id="sym-2110985"></a>

## get_layer_index

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 232 · function

```
int get_layer_index(layer: unreal.MovieSceneAnimationMixerLayer)
```

AST · строки 232–243

```
233 Операция — """Get the index of a mixer layer within its parent track.

    Args:
        layer: The mixer layer to query.

    Returns:
        The layer index.
    """
241 Если not layer
242   Выбрасывает исключение — raise ValueError("Layer is None.")
243 Возвращает layer.get_layer_index()
```

<a id="sym-2110986"></a>

## is_layer_empty

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 247 · function

```
bool is_layer_empty( layer: unreal.MovieSceneAnimationMixerLayer )
```

AST · строки 247–260

```
250 Операция — """Check whether an Anim Mixer layer has any content.

    Args:
        layer: The layer to check.

    Returns:
        True if the layer is empty, False if it has sections.
    """
258 Если not layer
259   Выбрасывает исключение — raise ValueError("Layer is None.")
260 Возвращает layer.is_empty()
```

<a id="sym-2110987"></a>

## get_transitions_for_section

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 268 · function

```
list[unreal.MovieSceneAnimTransitionSectionBase] get_transitions_for_section( track: unreal.MovieSceneAnimationMixerTrack, section: unreal.MovieSceneSection )
```

AST · строки 268–287

```
272 Операция — """Get all transitions associated with a section.

    Transitions are created automatically when sections overlap.

    Args:
        track: The Anim Mixer track containing the section.
        section: The section to query transitions for.

    Returns:
        List of transition objects touching this section.
    """
283 Если not track
284   Выбрасывает исключение — raise ValueError("Track is None.")
285 Если not section
286   Выбрасывает исключение — raise ValueError("Section is None.")
287 Возвращает list(track.get_transitions_for_section(section))
```

<a id="sym-2110988"></a>

## get_transition_between

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 291 · function

```
unreal.MovieSceneAnimTransitionSectionBase get_transition_between( track: unreal.MovieSceneAnimationMixerTrack, from_section: unreal.MovieSceneSection, to_section: unreal.MovieSceneSection )
```

AST · строки 291–312

```
296 Операция — """Get the transition between two specific sections.

    Args:
        track: The Anim Mixer track.
        from_section: The earlier section.
        to_section: The later section.

    Returns:
        The transition object, or None if no transition exists.
    """
306 Если not track
307   Выбрасывает исключение — raise ValueError("Track is None.")
308 Если not from_section
309   Выбрасывает исключение — raise ValueError("From section is None.")
310 Если not to_section
311   Выбрасывает исключение — raise ValueError("To section is None.")
312 Возвращает track.get_transition_between(from_section, to_section)
```

<a id="sym-2110989"></a>

## get_transition_info

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 316 · function

```
str get_transition_info( transition: unreal.MovieSceneAnimTransitionSectionBase )
```

AST · строки 316–337

```
319 Операция — """Get detailed information about a transition.

    Args:
        transition: The transition to inspect.

    Returns:
        JSON string with 'name', 'is_valid', 'from_section_name',
        and 'to_section_name'.
    """
328 Если not transition
329   Выбрасывает исключение — raise ValueError("Transition is None.")
330 Записывает в from_sec значение transition.get_from_section()
331 Записывает в to_sec значение transition.get_to_section()
332 Возвращает json.dumps({ "name": str(transition.get_transition_display_name()), "is_valid": transition.is_transition_valid(), "from_section": str(from_sec.get_name()) if from_sec else None, "to_section": str(to_sec.get_name()) if to_sec else None, })
```

<a id="sym-2110990"></a>

## change_transition_type

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 341 · function

```
unreal.MovieSceneAnimTransitionSectionBase change_transition_type( transition: unreal.MovieSceneAnimTransitionSectionBase, new_transition_class: unreal.Class )
```

AST · строки 341–363

```
345 Операция — """Change the type of a transition, preserving blend data where possible.

    Args:
        transition: The transition to change.
        new_transition_class: The new transition class to switch to.

    Returns:
        The new transition object (the old one becomes invalid).
    """
354 Если not transition
355   Выбрасывает исключение — raise ValueError("Transition is None.")
356 Если not new_transition_class
357   Выбрасывает исключение — raise ValueError("New transition class is None.")
358 Записывает в new_transition значение transition.change_transition_type(new_transition_class)
359 Если not new_transition
360   Выбрасывает исключение — raise ValueError( f"Failed to change transition to type '{new_transition_class}'." )
363 Возвращает new_transition
```

<a id="sym-2110991"></a>

## get_transition_name

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 367 · function

```
str get_transition_name( transition: unreal.MovieSceneAnimTransitionSectionBase )
```

AST · строки 367–380

```
370 Операция — """Get the display name of a transition.

    Args:
        transition: The transition to query.

    Returns:
        The transition's display name.
    """
378 Если not transition
379   Выбрасывает исключение — raise ValueError("Transition is None.")
380 Возвращает str(transition.get_transition_display_name())
```

<a id="sym-2110992"></a>

## get_compatible_decorations

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 388 · function

```
list[unreal.Class] get_compatible_decorations( container: unreal.MovieSceneDecorationContainerObject )
```

AST · строки 388–403

```
391 Операция — """Get all decoration classes that can be added to a container.

    Works on any decoration container, including Anim Mixer layers.

    Args:
        container: The decoration container to query.

    Returns:
        List of UClass objects representing compatible decoration types.
    """
401 Если not container
402   Выбрасывает исключение — raise ValueError("Container is None.")
403 Возвращает list(container.get_compatible_decorations())
```

<a id="sym-2110993"></a>

## get_decorations

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 407 · function

```
list[unreal.Object] get_decorations( container: unreal.MovieSceneDecorationContainerObject )
```

AST · строки 407–420

```
410 Операция — """Get all decorations currently on a container.

    Args:
        container: The decoration container to query.

    Returns:
        List of decoration objects.
    """
418 Если not container
419   Выбрасывает исключение — raise ValueError("Container is None.")
420 Возвращает list(container.get_decorations())
```

<a id="sym-2110994"></a>

## find_decoration

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 424 · function

```
unreal.Object find_decoration( container: unreal.MovieSceneDecorationContainerObject, decoration_class: unreal.Class )
```

AST · строки 424–441

```
428 Операция — """Find a specific decoration by class on a container.

    Args:
        container: The decoration container to search.
        decoration_class: The decoration class to find.

    Returns:
        The decoration object, or None if not present.
    """
437 Если not container
438   Выбрасывает исключение — raise ValueError("Container is None.")
439 Если not decoration_class
440   Выбрасывает исключение — raise ValueError("Decoration class is None.")
441 Возвращает container.find_decoration(decoration_class)
```

<a id="sym-2110995"></a>

## add_decoration

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 445 · function

```
unreal.Object add_decoration( container: unreal.MovieSceneDecorationContainerObject, decoration_class: unreal.Class )
```

AST · строки 445–469

```
449 Операция — """Add a decoration by class to a container.

    If the decoration already exists, returns the existing one.

    Args:
        container: The decoration container to add the decoration to.
        decoration_class: The decoration class to add.

    Returns:
        The decoration object (existing or newly created).
    """
460 Если not container
461   Выбрасывает исключение — raise ValueError("Container is None.")
462 Если not decoration_class
463   Выбрасывает исключение — raise ValueError("Decoration class is None.")
464 Записывает в decoration значение container.add_decoration(decoration_class)
465 Если not decoration
466   Выбрасывает исключение — raise ValueError( f"Failed to add decoration of type '{decoration_class}'." )
469 Возвращает decoration
```

<a id="sym-2110996"></a>

## remove_decoration

Plugins/Experimental/Toolsets/SequencerAnimMixerToolset/Content/Python/sequencer_animmixer_toolset/toolsets/mixer.py, строка 473 · function

```
bool remove_decoration( container: unreal.MovieSceneDecorationContainerObject, decoration_class: unreal.Class )
```

AST · строки 473–488

```
477 Операция — """Remove a decoration by class from a container.

    Args:
        container: The decoration container to modify.
        decoration_class: The decoration class to remove.
    """
483 Если not container
484   Выбрасывает исключение — raise ValueError("Container is None.")
485 Если not decoration_class
486   Выбрасывает исключение — raise ValueError("Decoration class is None.")
487 Вызывает container.remove_decoration(decoration_class)
488 Возвращает True
```

<a id="sym-2110997"></a>

## _has_conditions

Plugins/Experimental/Toolsets/StateTreeToolset/Content/Python/state_tree_toolset/tests/test_state_tree.py, строка 12 · function

```
bool _has_conditions(state)
```

AST · строки 12–19

```
13 Операция — """Recursively checks if a state or its children have enter conditions."""
14 Если len(list(state.enter_conditions)) > 0
15   Возвращает True
16 Цикл — for child in state.children
17   Если _has_conditions(child)
18     Возвращает True
19 Возвращает False
```

<a id="sym-2110998"></a>

## richness

Plugins/Experimental/Toolsets/StateTreeToolset/Content/Python/state_tree_toolset/tests/test_state_tree.py, строка 30 · function

```
int richness(self)
```

AST · строки 30–32

```
31 Возвращает (int(self.has_subtrees) + int(self.has_tasks) + int(self.has_conds))
```

<a id="sym-2110999"></a>

## is_rich

Plugins/Experimental/Toolsets/StateTreeToolset/Content/Python/state_tree_toolset/tests/test_state_tree.py, строка 35 · function

```
bool is_rich(self)
```

AST · строки 35–36

```
36 Возвращает self.has_subtrees and self.has_tasks and self.has_conds
```

<a id="sym-2111000"></a>

## _find_rich_state_tree

Plugins/Experimental/Toolsets/StateTreeToolset/Content/Python/state_tree_toolset/tests/test_state_tree.py, строка 39 · function

```
Optional[_StateTreeInfo] _find_rich_state_tree()
```

AST · строки 39–65

```
40 Операция — """Finds a StateTree with tasks and conditions."""
41 Записывает в registry значение unreal.AssetRegistryHelpers.get_asset_registry()
42 Записывает в assets значение list(registry.get_assets_by_class( unreal.TopLevelAssetPath( '/Script/StateTreeModule', 'StateTree')))
45 Обновляет best_state_tree_info операцией : _StateTreeInfo | None = с None
46 Цикл — for asset_data in assets
47   Записывает в st значение asset_data.get_asset()
48   Если st is None
49     Переходит к следующей итерации — continue
50   Записывает в state_tree_info значение _StateTreeInfo(st)
51   Записывает в ed значение unreal.StateTreeEditorData.get_editor_data(st)
52   Если ed is None
53     Переходит к следующей итерации — continue
54   Записывает в state_tree_info.has_subtrees значение bool(len(ed.sub_trees))
55   Записывает в state_tree_info.has_tasks значение any( len(list(r.tasks)) > 0 for r in ed.sub_trees)
57   Записывает в state_tree_info.has_conds значение any( _has_conditions(r) for r in ed.sub_trees)
60   Если (not best_state_tree_info or state_tree_info.richness > best_state_tree_info.richness)
62     Записывает в best_state_tree_info значение state_tree_info
63     Если best_state_tree_info.is_rich
64       Выходит из ближайшего цикла или switch — break
65 Возвращает best_state_tree_info
```

