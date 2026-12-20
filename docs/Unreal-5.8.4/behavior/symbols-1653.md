# Записи 1652001–1653000

[По модулям](README.md) · [Предыдущий том](symbols-1652.md) · [Следующий том](symbols-1654.md)

<a id="sym-1652001"></a>

## boost::geometry::detail::relate::linear_areal::set_turns_group_priority::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 608 · function

```
void boost::geometry::detail::relate::linear_areal::set_turns_group_priority::operator ()(TurnIt first,TurnIt last) const
```

AST · строки 608–625

```
610 Вызывает BOOST_GEOMETRY_ASSERT(first != last)
611 Объявляет — static OpToPriority op_to_priority;
613 Объявляет — int least_priority = op_to_priority(first->operations[0]);
614 Цикл — for ( TurnIt it = first + 1 ; it != last ; ++it )
616   Объявляет — int priority = op_to_priority(it->operations[0]);
617   Если ( priority < least_priority )
618     Записывает в least_priority значение priority
621 Цикл — for ( TurnIt it = first ; it != last ; ++it )
623   Записывает в it->priority значение least_priority
```

<a id="sym-1652002"></a>

## boost::geometry::detail::relate::linear_areal::sort_turns_group::less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 634 · function

```
bool boost::geometry::detail::relate::linear_areal::sort_turns_group::less::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 634–639

```
636 Возвращает left.operations[1].seg_id.multi_index == right.operations[1].seg_id.multi_index ? SingleLess()(left, right) : left.priority < right.priority
```

<a id="sym-1652003"></a>

## boost::geometry::detail::relate::linear_areal::sort_turns_group::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 643 · function

```
void boost::geometry::detail::relate::linear_areal::sort_turns_group::operator ()(TurnIt first,TurnIt last) const
```

AST · строки 643–646

```
645 Вызывает std::sort(first, last, less())
```

<a id="sym-1652004"></a>

## boost::geometry::detail::relate::linear_areal::sort_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 650 · function

```
void boost::geometry::detail::relate::linear_areal::sort_dispatch(TurnIt first,TurnIt last,Strategy const &,std::true_type const &)
```

AST · строки 650–672

```
654 Операция — using less_t = turns::less<0, turns::less_other_multi_index<0>, Strategy>;
655 Вызывает std::sort(first, last, less_t())
660 Операция — typedef turns::op_to_int<0,2,3,1,4,0> op_to_int_xuic;
661 Вызывает for_each_equal_range(first, last, set_turns_group_priority<op_to_int_xuic>(), // least operation in xuic order same_ip_and_multi_index())
668 Операция — using single_less_t = turns::less<0, turns::less_op_linear_areal_single<0>, Strategy>;
669 Вызывает for_each_equal_range(first, last, sort_turns_group<single_less_t>(), same_ip())
```

<a id="sym-1652005"></a>

## boost::geometry::detail::relate::linear_areal::sort_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 675 · function

```
void boost::geometry::detail::relate::linear_areal::sort_dispatch(TurnIt first,TurnIt last,Strategy const &,std::false_type const &)
```

AST · строки 675–683

```
681 Операция — using less_t = turns::less<0, turns::less_op_linear_areal_single<0>, Strategy>;
682 Вызывает std::sort(first, last, less_t())
```

<a id="sym-1652006"></a>

## boost::geometry::detail::relate::linear_areal::interrupt_policy_linear_areal::interrupt_policy_linear_areal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 694 · function

```
boost::geometry::detail::relate::linear_areal::interrupt_policy_linear_areal::interrupt_policy_linear_areal(Areal const & areal,Result & result)
```

AST · строки 694–697

```
695 Инициализирует — : m_result(result), m_areal(areal) , is_boundary_found(false)
697 Пустое тело функции.
```

<a id="sym-1652007"></a>

## boost::geometry::detail::relate::linear_areal::interrupt_policy_linear_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 702 · function

```
bool boost::geometry::detail::relate::linear_areal::interrupt_policy_linear_areal::apply(Range const & turns)
```

AST · строки 702–732

```
704 Цикл — for (auto it = boost::begin(turns) ; it != boost::end(turns) ; ++it)
706   Если ( it->operations[0].operation == overlay::operation_intersection )
708     Объявляет — bool const no_interior_rings = geometry::num_interior_rings( single_geometry(m_areal, it->operations[1].seg_id)) == 0;
714     Если ( no_interior_rings )
715       Вызывает update<interior, interior, '1', TransposeResult>(m_result)
717   Иначе
717     Если ( it->operations[0].operation == overlay::operation_continue )
719       Вызывает update<interior, boundary, '1', TransposeResult>(m_result)
720       Записывает в is_boundary_found значение true
722     Иначе
722       Если ( ( it->operations[0].operation == overlay::operation_union || it->operations[0].operation == overlay::operation_blocked ) && it->operations[0].position == overlay::position_middle )
727         Вызывает update<interior, boundary, '0', TransposeResult>(m_result)
731 Возвращает m_result.interrupt
```

<a id="sym-1652008"></a>

## boost::geometry::detail::relate::linear_areal::turns_analyser::turns_analyser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 753 · function

```
boost::geometry::detail::relate::linear_areal::turns_analyser::turns_analyser()
```

AST · строки 753–761

```
754 Инициализирует — : m_previous_turn_ptr(NULL) , m_previous_operation(overlay::operation_none) , m_boundary_counter(0) , m_interior_detected(false) , m_first_interior_other_id_ptr(NULL) , m_first_from_unknown(false) , m_first_from_unknown_boundary_detected(false)
761 Пустое тело функции.
```

<a id="sym-1652009"></a>

## boost::geometry::detail::relate::linear_areal::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 769 · function

```
void boost::geometry::detail::relate::linear_areal::turns_analyser::apply(Result & res,TurnIt it,Geometry const & geometry,OtherGeometry const & other_geometry,BoundaryChecker const & boundary_checker,Strategy const & strategy)
```

AST с фрагментами · строки 769–1178

```
775 Объявляет — overlay::operation_type op = it->operations[op_id].operation;
777 Если ( op != overlay::operation_union && op != overlay::operation_intersection && op != overlay::operation_blocked && op != overlay::operation_continue )
782   Завершает вызов без значения
785 Объявляет — segment_identifier const& seg_id = it->operations[op_id].seg_id;
786 Объявляет — segment_identifier const& other_id = it->operations[other_op_id].seg_id;
788 Объявляет — const bool first_in_range = m_seg_watcher.update(seg_id);
796 Объявляет — bool fake_enter_detected = false;
797 Если ( m_exit_watcher.get_exit_operation() == overlay::operation_union )
801   Если ( ! turn_on_the_same_ip<op_id>(m_exit_watcher.get_exit_turn(), *it, strategy) )
804     Вызывает m_exit_watcher.reset_detected_exit()
806     Вызывает update<interior, exterior, '1', TransposeResult>(res)
809     Если ( first_in_range && m_previous_turn_ptr )
812       Объявляет — segment_identifier const& prev_seg_id = m_previous_turn_ptr->operations[op_id].seg_id;
814       Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
818       Если ( prev_back_b )
820         Вызывает update<boundary, exterior, '0', TransposeResult>(res)
825   Иначе
825     Если ( op == overlay::operation_intersection || op == overlay::operation_continue )
828       Вызывает m_exit_watcher.reset_detected_exit()
829       Записывает в fake_enter_detected значение true
832 Иначе
832   Если ( m_exit_watcher.get_exit_operation() == overlay::operation_blocked )
835     Если ( op == overlay::operation_blocked && seg_id.multi_index == m_previous_turn_ptr->operations[op_id].seg_id.multi_index )
838       Завершает вызов без значения
841     Если ( ( op == overlay::operation_intersection || op == overlay::operation_continue ) && turn_on_the_same_ip<op_id>(m_exit_watcher.get_exit_turn(), *it, strategy) )
846       Записывает в fake_enter_detected значение true
849     Вызывает m_exit_watcher.reset_detected_exit()
852 Фрагмент с неоднозначным синтаксисом — if
852 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_multi<OtherGeometry>::value)
892 Если ( m_interior_detected )
894   Вызывает BOOST_GEOMETRY_ASSERT_MSG(m_previous_turn_ptr, "non-NULL ptr expected")
897   Если ( ! turn_on_the_same_ip<op_id>(*m_previous_turn_ptr, *it, strategy) )
900     Вызывает update<interior, interior, '1', TransposeResult>(res)
901     Записывает в m_interior_detected значение false
904     Если ( first_in_range )
906       Объявляет — segment_identifier const& prev_seg_id = m_previous_turn_ptr->operations[op_id].seg_id;
908       Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
912       Если ( prev_back_b )
914         Вызывает update<boundary, interior, '0', TransposeResult>(res)
922   Иначе
922     Если ( op == overlay::operation_continue )
924       Записывает в m_interior_detected значение false
926     Иначе
926       Если ( op == overlay::operation_union )
932         Если ( m_first_interior_other_id_ptr && m_first_interior_other_id_ptr->multi_index == other_id.multi_index )
935           Записывает в m_interior_detected значение false
941 Если ( first_in_range )
943   Вызывает m_exit_watcher.reset()
944   Записывает в m_boundary_counter значение 0
945   Записывает в m_first_from_unknown значение false
946   Записывает в m_first_from_unknown_boundary_detected значение false
950 Если ( op == overlay::operation_intersection || op == overlay::operation_continue )
953   Объявляет — bool const first_point = first_in_range || m_first_from_unknown;
954   Объявляет — bool no_enters_detected = m_exit_watcher.is_outside();
955   Вызывает m_exit_watcher.enter(*it)
957   Если ( op == overlay::operation_intersection )
959     Если ( m_boundary_counter > 0 && it->operations[op_id].is_collinear )
960       Операция — --m_boundary_counter
962     Если ( m_boundary_counter == 0 )
969       Если ( !m_interior_detected )
973         Записывает в m_interior_detected значение true
974         Записывает в m_first_interior_other_id_ptr значение boost::addressof(other_id)
978   Иначе
982     Если ( first_point || !it->operations[op_id].is_collinear )
983       Операция — ++m_boundary_counter
985     Вызывает update<interior, boundary, '1', TransposeResult>(res)
988   Объявляет — bool const this_b = is_ip_on_boundary(it->point, it->operations[op_id], boundary_checker);
991   Если ( this_b )
993     Вызывает update<boundary, boundary, '0', TransposeResult>(res)
996   Иначе
998     Вызывает update<interior, boundary, '0', TransposeResult>(res)
1001     Если ( no_enters_detected && ! fake_enter_detected && it->operations[op_id].position != overlay::position_front )
1006       Объявляет — bool const from_inside = first_point && calculate_from_inside<op_id>(geometry, other_geometry, *it, strategy);
1012       Если ( from_inside )
1013         Вызывает update<interior, interior, '1', TransposeResult>(res)
1014       Иначе
1015         Вызывает update<interior, exterior, '1', TransposeResult>(res)
1018       Если ( first_point )
1020         Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(sub_range(geometry, seg_id)));
1024         Если ( front_b )
1026           Если ( from_inside )
1027             Вызывает update<boundary, interior, '0', TransposeResult>(res)
1028           Иначе
1029             Вызывает update<boundary, exterior, '0', TransposeResult>(res)
1035   Фрагмент с неоднозначным синтаксисом — if
1035   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_multi<OtherGeometry>::value)
1042 Иначе
1042   Если ( op == overlay::operation_union || op == overlay::operation_blocked )
1044     Объявляет — bool const op_blocked = op == overlay::operation_blocked;
1045     Объявляет — bool const no_enters_detected = m_exit_watcher.is_outside() // TODO: is this condition ok? // TODO: move it into the exit_watcher? && m_exit_watcher.get_exit_operation() == overlay::operation_none;
1050     Если ( op == overlay::operation_union )
1052       Если ( m_boundary_counter > 0 && it->operations[op_id].is_collinear )
1053         Операция — --m_boundary_counter
1055     Иначе
1057       Записывает в m_boundary_counter значение 0
1061     Если ( ! no_enters_detected )
1063       Если ( op_blocked && it->operations[op_id].position == overlay::position_back )
1068         Если (boundary_checker.is_endpoint_boundary(it->point))
1070           Вызывает update<boundary, boundary, '0', TransposeResult>(res)
1081     Иначе
1083       Объявляет — bool const this_b = is_ip_on_boundary(it->point, it->operations[op_id], boundary_checker);
1086       Если ( this_b )
1088         Вызывает update<boundary, boundary, '0', TransposeResult>(res)
1091       Иначе
1093         Вызывает update<interior, boundary, '0', TransposeResult>(res)
1097       Если ( it->operations[op_id].position != overlay::position_front )
1103         Объявляет — bool const first_point = first_in_range || m_first_from_unknown;
1104         Объявляет — bool const first_from_inside = first_point && calculate_from_inside<op_id>(geometry, other_geometry, *it, strategy);
1109         Если ( first_from_inside )
1111           Вызывает update<interior, interior, '1', TransposeResult>(res)
1114           Вызывает m_exit_watcher.enter(*it)
1116           Записывает в m_first_from_unknown значение false
1117           Записывает в m_first_from_unknown_boundary_detected значение false
1119         Иначе
1121           Фрагмент с неоднозначным синтаксисом — if
1121           Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_multi<OtherGeometry>::value)
1127           Операция — else { update<interior, exterior, '1', TransposeResult>(res)
1134       Если ( first_point && ( !this_b || op_blocked ) )
1136         Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(sub_range(geometry, seg_id)));
1140         Если ( front_b )
1142           Если ( first_from_inside )
1144             Вызывает update<boundary, interior, '0', TransposeResult>(res)
1146           Иначе
1148             Фрагмент с неоднозначным синтаксисом — if
1148             Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_multi<OtherGeometry>::value)
1155             Операция — else { update<boundary, exterior, '0', TransposeResult>(res)
```

<a id="sym-1652010"></a>

## boost::geometry::detail::relate::linear_areal::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1186 · function

```
void boost::geometry::detail::relate::linear_areal::turns_analyser::apply(Result & res,TurnIt first,TurnIt last,Geometry const & geometry,OtherGeometry const &,BoundaryChecker const & boundary_checker)
```

AST с фрагментами · строки 1186–1290

```
1192 Вызывает boost::ignore_unused(first, last)
1198 Фрагмент с неоднозначным синтаксисом — if
1198 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_multi<OtherGeometry>::value)
1216 Если ( /*m_exit_watcher.get_exit_operation() == overlay::operation_union // THIS CHECK IS REDUNDANT ||*/ m_previous_operation == overlay::operation_union && !m_interior_detected )
1221   Вызывает update<interior, exterior, '1', TransposeResult>(res)
1223   Вызывает BOOST_GEOMETRY_ASSERT(first != last)
1224   Вызывает BOOST_GEOMETRY_ASSERT(m_previous_turn_ptr)
1226   Объявляет — segment_identifier const& prev_seg_id = m_previous_turn_ptr->operations[op_id].seg_id;
1228   Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
1232   Если ( prev_back_b )
1234     Вызывает update<boundary, exterior, '0', TransposeResult>(res)
1238 Иначе
1238   Если ( m_previous_operation == overlay::operation_intersection || m_interior_detected )
1242     Вызывает update<interior, interior, '1', TransposeResult>(res)
1243     Записывает в m_interior_detected значение false
1245     Вызывает BOOST_GEOMETRY_ASSERT(first != last)
1246     Вызывает BOOST_GEOMETRY_ASSERT(m_previous_turn_ptr)
1248     Объявляет — segment_identifier const& prev_seg_id = m_previous_turn_ptr->operations[op_id].seg_id;
1250     Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
1254     Если ( prev_back_b )
1256       Вызывает update<boundary, interior, '0', TransposeResult>(res)
1269 Если ( m_previous_operation == overlay::operation_continue )
1271   Вызывает update<interior, exterior, '1', TransposeResult>(res)
1273   Объявляет — segment_identifier const& prev_seg_id = m_previous_turn_ptr->operations[op_id].seg_id;
1275   Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
1279   Если ( prev_back_b )
1281     Вызывает update<boundary, exterior, '0', TransposeResult>(res)
1286 Вызывает m_exit_watcher.reset()
1287 Записывает в m_boundary_counter значение 0
1288 Записывает в m_first_from_unknown значение false
1289 Записывает в m_first_from_unknown_boundary_detected значение false
```

<a id="sym-1652011"></a>

## boost::geometry::detail::relate::linear_areal::analyse_each_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1313 · function

```
void boost::geometry::detail::relate::linear_areal::analyse_each_turn(Result & res,Analyser & analyser,TurnIt first,TurnIt last,Geometry const & geometry,OtherGeometry const & other_geometry,BoundaryChecker const & boundary_checker,Strategy const & strategy)
```

AST · строки 1313–1342

```
1321 Если ( first == last )
1323   Завершает вызов без значения
1326 Цикл — for ( TurnIt it = first ; it != last ; ++it )
1328   Вызывает analyser.apply(res, it, geometry, other_geometry, boundary_checker, strategy)
1333   Если ( BOOST_GEOMETRY_CONDITION( res.interrupt ) )
1335     Завершает вызов без значения
1339 Вызывает analyser.apply(res, first, last, geometry, other_geometry, boundary_checker)
```

<a id="sym-1652012"></a>

## boost::geometry::detail::relate::linear_areal::less_ring::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1349 · function

```
bool boost::geometry::detail::relate::linear_areal::less_ring::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 1349–1354

```
1351 Возвращает left.operations[1].seg_id.multi_index < right.operations[1].seg_id.multi_index || ( left.operations[1].seg_id.multi_index == right.operations[1].seg_id.multi_index && left.operations[1].seg_id.ring_index < right.operations[1].seg_id.ring_index )
```

<a id="sym-1652013"></a>

## boost::geometry::detail::relate::linear_areal::has_boundary_intersection::has_boundary_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1360 · function

```
boost::geometry::detail::relate::linear_areal::has_boundary_intersection::has_boundary_intersection()
```

AST · строки 1360–1361

```
1361 Инициализирует — : result(false)
1361 Пустое тело функции.
```

<a id="sym-1652014"></a>

## boost::geometry::detail::relate::linear_areal::has_boundary_intersection::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1364 · function

```
void boost::geometry::detail::relate::linear_areal::has_boundary_intersection::operator ()(Turn const & turn)
```

AST · строки 1364–1368

```
1366 Если ( turn.operations[1].operation == overlay::operation_continue )
1367   Записывает в result значение true
```

<a id="sym-1652015"></a>

## boost::geometry::detail::relate::linear_areal::find_next_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1376 · function

```
It boost::geometry::detail::relate::linear_areal::find_next_ring(It first,It last,Fun & fun)
```

AST · строки 1376–1399

```
1378 Если ( first == last )
1379   Возвращает last
1381 Объявляет — signed_size_type const multi_index = first->operations[1].seg_id.multi_index;
1382 Объявляет — signed_size_type const ring_index = first->operations[1].seg_id.ring_index;
1384 Вызывает fun(*first)
1385 Операция — ++first
1387 Цикл — for ( ; first != last ; ++first )
1389   Если ( multi_index != first->operations[1].seg_id.multi_index || ring_index != first->operations[1].seg_id.ring_index )
1392     Возвращает first
1395   Вызывает fun(*first)
1398 Возвращает last
```

<a id="sym-1652016"></a>

## boost::geometry::detail::relate::linear_areal::areal_boundary_analyser::areal_boundary_analyser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1408 · function

```
boost::geometry::detail::relate::linear_areal::areal_boundary_analyser::areal_boundary_analyser()
```

AST · строки 1408–1411

```
1409 Инициализирует — : is_union_detected(false) , m_previous_turn_ptr(NULL)
1411 Пустое тело функции.
```

<a id="sym-1652017"></a>

## boost::geometry::detail::relate::linear_areal::areal_boundary_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1414 · function

```
bool boost::geometry::detail::relate::linear_areal::areal_boundary_analyser::apply(TurnIt,TurnIt it,TurnIt last,Strategy const & strategy)
```

AST · строки 1414–1453

```
1417 Объявляет — overlay::operation_type op = it->operations[1].operation;
1419 Если ( it != last )
1421   Если ( op != overlay::operation_union && op != overlay::operation_continue )
1424     Возвращает true
1427   Если ( is_union_detected )
1429     Вызывает BOOST_GEOMETRY_ASSERT(m_previous_turn_ptr != NULL)
1430     Если ( !detail::equals::equals_point_point(it->point, m_previous_turn_ptr->point, strategy) )
1433       Возвращает false
1435     Иначе
1435       Если ( op == overlay::operation_continue )
1437         Записывает в is_union_detected значение false
1441   Если ( op == overlay::operation_union )
1443     Записывает в is_union_detected значение true
1444     Записывает в m_previous_turn_ptr значение boost::addressof(*it)
1447   Возвращает true
1449 Иначе
1451   Возвращает false
```

<a id="sym-1652018"></a>

## boost::geometry::detail::relate::areal_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1470 · function

```
void boost::geometry::detail::relate::areal_linear::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

Передаёт управление linear_areal_type::apply с аргументами geometry2, geometry1, result, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 1470–1475

```
1474 Вызывает linear_areal_type::apply(geometry2, geometry1, result, strategy)
```

<a id="sym-1652019"></a>

## boost::geometry::detail::relate::areal_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_areal.hpp, строка 1478 · function

```
void boost::geometry::detail::relate::areal_linear::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,BoundaryChecker2 const & boundary_checker2,Result & result,Strategy const & strategy)
```

Передаёт управление linear_areal_type::apply с аргументами geometry2, geometry1, boundary_checker2, result, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 1478–1484

```
1483 Вызывает linear_areal_type::apply(geometry2, geometry1, boundary_checker2, result, strategy)
```

<a id="sym-1652020"></a>

## boost::geometry::detail::relate::disjoint_linestring_pred::disjoint_linestring_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 48 · function

```
boost::geometry::detail::relate::disjoint_linestring_pred::disjoint_linestring_pred(Result & res,BoundaryChecker const & boundary_checker)
```

AST · строки 48–62

```
50 Инициализирует — : m_result(res) , m_boundary_checker(boundary_checker) , m_flags(0)
54 Если ( ! may_update<interior, exterior, '1', TransposeResult>(m_result) )
56   Обновляет m_flags операцией |= с 1
58 Если ( ! may_update<boundary, exterior, '0', TransposeResult>(m_result) )
60   Обновляет m_flags операцией |= с 2
```

<a id="sym-1652021"></a>

## boost::geometry::detail::relate::disjoint_linestring_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 65 · function

```
bool boost::geometry::detail::relate::disjoint_linestring_pred::operator ()(Linestring const & linestring)
```

AST · строки 65–107

```
67 Если ( m_flags == 3 )
69   Возвращает false
72 Объявляет — std::size_t const count = boost::size(linestring);
75 Если ( count < 2 )
79   Возвращает true
83 Если ( count == 2 && equals::equals_point_point(range::front(linestring), range::back(linestring), m_boundary_checker.strategy()) )
88   Вызывает update<interior, exterior, '0', TransposeResult>(m_result)
90 Иначе
92   Вызывает update<interior, exterior, '1', TransposeResult>(m_result)
93   Обновляет m_flags операцией |= с 1
96   Если (m_flags < 2 && (m_boundary_checker.is_endpoint_boundary(range::front(linestring)) || m_boundary_checker.is_endpoint_boundary(range::back(linestring))))
100     Вызывает update<boundary, exterior, '0', TransposeResult>(m_result)
101     Обновляет m_flags операцией |= с 2
105 Возвращает m_flags != 3 && ! m_result.interrupt
```

<a id="sym-1652022"></a>

## boost::geometry::detail::relate::linear_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 121 · function

```
void boost::geometry::detail::relate::linear_linear::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Result & result,Strategy const & strategy)
```

AST · строки 121–128

```
125 Объявляет — boundary_checker<Geometry1, Strategy> boundary_checker1(geometry1, strategy);
126 Объявляет — boundary_checker<Geometry2, Strategy> boundary_checker2(geometry2, strategy);
127 Вызывает apply(geometry1, geometry2, boundary_checker1, boundary_checker2, result, strategy)
```

<a id="sym-1652023"></a>

## boost::geometry::detail::relate::linear_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 131 · function

```
void boost::geometry::detail::relate::linear_linear::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,BoundaryChecker1 const & boundary_checker1,BoundaryChecker2 const & boundary_checker2,Result & result,Strategy const & strategy)
```

AST · строки 131–213

```
138 Вызывает update<exterior, exterior, result_dimension<Geometry1>::value>(result)
139 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
140   Завершает вызов без значения
143 Операция — using turn_type = typename turns::get_turns < Geometry1, Geometry2 >::template turn_info_type<Strategy>::type;
147 Объявляет — std::vector<turn_type> turns;
149 Объявляет — interrupt_policy_linear_linear<Result> interrupt_policy(result);
151 Вызывает turns::get_turns < Geometry1, Geometry2, detail::get_turns::get_turn_info_type<Geometry1, Geometry2, turns::assign_policy<true> > >::apply(turns, geometry1, geometry2, interrupt_policy, strategy)
158 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
159   Завершает вызов без значения
161 Объявляет — disjoint_linestring_pred<Result, BoundaryChecker1, false> pred1(result, boundary_checker1);
162 Вызывает for_each_disjoint_geometry_if<0, Geometry1>::apply(turns.begin(), turns.end(), geometry1, pred1)
163 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
164   Завершает вызов без значения
166 Объявляет — disjoint_linestring_pred<Result, BoundaryChecker2, true> pred2(result, boundary_checker2);
167 Вызывает for_each_disjoint_geometry_if<1, Geometry2>::apply(turns.begin(), turns.end(), geometry2, pred2)
168 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
169   Завершает вызов без значения
171 Если ( turns.empty() )
172   Завершает вызов без значения
177 Если ( may_update<interior, interior, '1'>(result) || may_update<interior, boundary, '0'>(result) || may_update<interior, exterior, '1'>(result) || may_update<boundary, interior, '0'>(result) || may_update<boundary, boundary, '0'>(result) || may_update<boundary, exterior, '0'>(result) )
184   Операция — using less_t = turns::less<0, turns::less_op_linear_linear<0>, Strategy>;
185   Вызывает std::sort(turns.begin(), turns.end(), less_t())
187   Объявляет — turns_analyser<turn_type, 0> analyser;
188   Вызывает analyse_each_turn(result, analyser, turns.begin(), turns.end(), geometry1, geometry2, boundary_checker1, boundary_checker2)
194 Если ( BOOST_GEOMETRY_CONDITION( result.interrupt ) )
195   Завершает вызов без значения
197 Если ( may_update<interior, interior, '1', true>(result) || may_update<interior, boundary, '0', true>(result) || may_update<interior, exterior, '1', true>(result) || may_update<boundary, interior, '0', true>(result) || may_update<boundary, boundary, '0', true>(result) || may_update<boundary, exterior, '0', true>(result) )
204   Операция — using less_t = turns::less<1, turns::less_op_linear_linear<1>, Strategy>;
205   Вызывает std::sort(turns.begin(), turns.end(), less_t())
207   Объявляет — turns_analyser<turn_type, 1> analyser;
208   Вызывает analyse_each_turn(result, analyser, turns.begin(), turns.end(), geometry2, geometry1, boundary_checker2, boundary_checker1)
```

<a id="sym-1652024"></a>

## boost::geometry::detail::relate::linear_linear::interrupt_policy_linear_linear::interrupt_policy_linear_linear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 221 · function

```
boost::geometry::detail::relate::linear_linear::interrupt_policy_linear_linear::interrupt_policy_linear_linear(Result & result)
```

AST · строки 221–223

```
222 Инициализирует — : m_result(result)
223 Пустое тело функции.
```

<a id="sym-1652025"></a>

## boost::geometry::detail::relate::linear_linear::interrupt_policy_linear_linear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 228 · function

```
bool boost::geometry::detail::relate::linear_linear::interrupt_policy_linear_linear::apply(Range const & turns)
```

AST · строки 228–250

```
230 Цикл — for (auto it = boost::begin(turns) ; it != boost::end(turns) ; ++it)
232   Если ( it->operations[0].operation == overlay::operation_intersection || it->operations[1].operation == overlay::operation_intersection )
235     Вызывает update<interior, interior, '1'>(m_result)
237   Иначе
237     Если ( ( it->operations[0].operation == overlay::operation_union || it->operations[0].operation == overlay::operation_blocked || it->operations[1].operation == overlay::operation_union || it->operations[1].operation == overlay::operation_blocked ) && it->operations[0].position == overlay::position_middle && it->operations[1].position == overlay::position_middle )
245       Вызывает update<interior, interior, '0'>(m_result)
249 Возвращает m_result.interrupt
```

<a id="sym-1652026"></a>

## boost::geometry::detail::relate::linear_linear::turns_analyser::turns_analyser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 267 · function

```
boost::geometry::detail::relate::linear_linear::turns_analyser::turns_analyser()
```

AST · строки 267–272

```
268 Инициализирует — : m_previous_turn_ptr(NULL) , m_previous_operation(overlay::operation_none) , m_degenerated_turn_ptr(NULL) , m_collinear_spike_exit(false)
272 Пустое тело функции.
```

<a id="sym-1652027"></a>

## boost::geometry::detail::relate::linear_linear::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 280 · function

```
void boost::geometry::detail::relate::linear_linear::turns_analyser::apply(Result & res,TurnIt it,Geometry const & geometry,OtherGeometry const & other_geometry,BoundaryChecker const & boundary_checker,OtherBoundaryChecker const & other_boundary_checker)
```

AST · строки 280–572

```
286 Объявляет — overlay::operation_type const op = it->operations[op_id].operation;
288 Объявляет — segment_identifier const& seg_id = it->operations[op_id].seg_id;
290 Объявляет — bool const first_in_range = m_seg_watcher.update(seg_id);
292 Если ( op != overlay::operation_union && op != overlay::operation_intersection && op != overlay::operation_blocked )
297   Если ( op == overlay::operation_continue && it->method == overlay::method_none && m_exit_watcher.is_outside(*it) /*&& ( m_exit_watcher.get_exit_operation() == overlay::operation_none || ! turn_on_the_same_ip<op_id>(m_exit_watcher.get_exit_turn(), *it) )*/ )
309     Вызывает handle_degenerated(res, *it, geometry, other_geometry, boundary_checker, other_boundary_checker, first_in_range)
315     Если ( it->operations[op_id].position == overlay::position_back )
317       Записывает в m_previous_operation значение overlay::operation_blocked
318       Вызывает m_exit_watcher.reset_detected_exit()
322   Завершает вызов без значения
326 Записывает в m_degenerated_turn_ptr значение NULL
329 Объявляет — bool fake_enter_detected = false;
330 Если ( m_exit_watcher.get_exit_operation() == overlay::operation_union )
334   Если ( ! turn_on_the_same_ip<op_id>(m_exit_watcher.get_exit_turn(), *it, boundary_checker.strategy()) )
338     Вызывает m_exit_watcher.reset_detected_exit()
341     Вызывает update<interior, exterior, '1', transpose_result>(res)
344   Иначе
344     Если ( op == overlay::operation_intersection )
346       Вызывает m_exit_watcher.reset_detected_exit()
347       Записывает в fake_enter_detected значение true
350 Иначе
350   Если ( m_exit_watcher.get_exit_operation() == overlay::operation_blocked )
353     Если ( op == overlay::operation_blocked )
354       Завершает вызов без значения
356     Если ( op == overlay::operation_intersection && turn_on_the_same_ip<op_id>(m_exit_watcher.get_exit_turn(), *it, boundary_checker.strategy()) )
361       Записывает в fake_enter_detected значение true
364     Вызывает m_exit_watcher.reset_detected_exit()
368 Если ( op == overlay::operation_intersection )
370   Объявляет — bool const was_outside = m_exit_watcher.is_outside();
371   Вызывает m_exit_watcher.enter(*it)
374   Вызывает update<interior, interior, '1', transpose_result>(res)
376   Объявляет — bool const this_b = it->operations[op_id].position == overlay::position_front // ignore spikes! && is_ip_on_boundary(it->point, it->operations[op_id], boundary_checker);
382   Если ( this_b )
385     Объявляет — bool const other_b = is_ip_on_boundary(it->point, it->operations[other_op_id], other_boundary_checker);
389     Если ( other_b )
391       Вызывает update<boundary, boundary, '0', transpose_result>(res)
393     Иначе
395       Вызывает update<boundary, interior, '0', transpose_result>(res)
399   Иначе
402     Если ( was_outside && ! fake_enter_detected && it->operations[op_id].position != overlay::position_front && ! m_collinear_spike_exit )
407       Вызывает update<interior, exterior, '1', transpose_result>(res)
410       Если ( first_in_range )
412         Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(sub_range(geometry, seg_id)));
416         Если ( front_b )
418           Вызывает update<boundary, exterior, '0', transpose_result>(res)
424   Записывает в m_collinear_spike_exit значение false
427 Иначе
427   Если ( op == overlay::operation_union || op == overlay::operation_blocked )
432     Объявляет — bool const is_collinear = it->operations[op_id].is_collinear;
433     Объявляет — bool const was_outside = m_exit_watcher.is_outside() && m_exit_watcher.get_exit_operation() == overlay::operation_none;
438     Если ( !was_outside && is_collinear )
440       Вызывает m_exit_watcher.exit(*it, false)
442       Если ( it->operations[op_id].position != overlay::position_back )
444         Записывает в m_collinear_spike_exit значение true
448     Объявляет — bool const op_blocked = op == overlay::operation_blocked;
452     Если ( ! was_outside && is_collinear )
454       Если ( op_blocked && it->operations[op_id].position == overlay::position_back )
459         Если (boundary_checker.is_endpoint_boundary(it->point))
462           Объявляет — bool const other_b = is_ip_on_boundary(it->point, it->operations[other_op_id], other_boundary_checker);
466           Если ( other_b )
468             Вызывает update<boundary, boundary, '0', transpose_result>(res)
470           Иначе
472             Вызывает update<boundary, interior, '0', transpose_result>(res)
478     Иначе
481       Если ( was_outside && it->operations[op_id].position != overlay::position_front && ! m_collinear_spike_exit /*&& !is_collinear*/ )
486         Вызывает update<interior, exterior, '1', transpose_result>(res)
490       Если ( it->method == overlay::method_crosses )
493         Вызывает update<interior, interior, '0', transpose_result>(res)
496         Если ( first_in_range )
498           Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(sub_range(geometry, seg_id)));
502           Если ( front_b )
504             Вызывает update<boundary, exterior, '0', transpose_result>(res)
509       Иначе
511         Объявляет — bool const this_b = is_ip_on_boundary(it->point, it->operations[op_id], boundary_checker);
515         Объявляет — bool const other_b = is_ip_on_boundary(it->point, it->operations[other_op_id], other_boundary_checker);
520         Если ( this_b )
523           Если ( other_b )
525             Вызывает update<boundary, boundary, '0', transpose_result>(res)
527           Иначе
529             Вызывает update<boundary, interior, '0', transpose_result>(res)
533         Иначе
536           Если ( other_b )
538             Вызывает update<interior, boundary, '0', transpose_result>(res)
540           Иначе
542             Вызывает update<interior, interior, '0', transpose_result>(res)
547         Если ( first_in_range && ( !this_b || op_blocked ) && was_outside && it->operations[op_id].position != overlay::position_front && ! m_collinear_spike_exit /*&& !is_collinear*/ )
554           Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(sub_range(geometry, seg_id)));
558           Если ( front_b )
560             Вызывает update<boundary, exterior, '0', transpose_result>(res)
569 Записывает в m_previous_turn_ptr значение boost::addressof(*it)
571 Записывает в m_previous_operation значение op
```

<a id="sym-1652028"></a>

## boost::geometry::detail::relate::linear_linear::turns_analyser::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 581 · function

```
void boost::geometry::detail::relate::linear_linear::turns_analyser::apply(Result & res,TurnIt first,TurnIt last,Geometry const & geometry,OtherGeometry const &,BoundaryChecker const & boundary_checker,OtherBoundaryChecker const &)
```

AST · строки 581–635

```
588 Вызывает boost::ignore_unused(first, last)
593 Если ( /*m_exit_watcher.get_exit_operation() == overlay::operation_union // THIS CHECK IS REDUNDANT ||*/ m_previous_operation == overlay::operation_union || m_degenerated_turn_ptr )
597   Вызывает update<interior, exterior, '1', transpose_result>(res)
599   Вызывает BOOST_GEOMETRY_ASSERT(first != last)
601   Объявляет — const TurnInfo * turn_ptr = NULL;
602   Если ( m_degenerated_turn_ptr )
603     Записывает в turn_ptr значение m_degenerated_turn_ptr
604   Иначе
604     Если ( m_previous_turn_ptr )
605       Записывает в turn_ptr значение m_previous_turn_ptr
607   Если ( turn_ptr )
609     Объявляет — segment_identifier const& prev_seg_id = turn_ptr->operations[op_id].seg_id;
612     Объявляет — bool const prev_back_b = boundary_checker.is_endpoint_boundary( range::back(sub_range(geometry, prev_seg_id)));
616     Если ( prev_back_b )
618       Вызывает update<boundary, exterior, '0', transpose_result>(res)
626 Вызывает m_exit_watcher.reset()
628 Записывает в m_previous_turn_ptr значение NULL
629 Записывает в m_previous_operation значение overlay::operation_none
630 Записывает в m_degenerated_turn_ptr значение NULL
634 Записывает в m_collinear_spike_exit значение false
```

<a id="sym-1652029"></a>

## boost::geometry::detail::relate::linear_linear::turns_analyser::handle_degenerated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 643 · function

```
void boost::geometry::detail::relate::linear_linear::turns_analyser::handle_degenerated(Result & res,Turn const & turn,Geometry const & geometry,OtherGeometry const & other_geometry,BoundaryChecker const & boundary_checker,OtherBoundaryChecker const & other_boundary_checker,bool first_in_range)
```

AST · строки 643–746

```
651 Объявляет — auto const& ls1 = detail::single_geometry(geometry, turn.operations[op_id].seg_id);
652 Объявляет — auto const& ls2 = detail::single_geometry(other_geometry, turn.operations[other_op_id].seg_id);
656 Если ( turn.operations[op_id].position == overlay::position_front )
659   Если ( boost::size(ls2) == 2 )
661     Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary(turn.point);
663     Если ( front_b )
665       Вызывает update<boundary, interior, '0', transpose_result>(res)
667     Иначе
669       Вызывает update<interior, interior, '0', transpose_result>(res)
673     Вызывает update<interior, exterior, '1', transpose_result>(res)
675     Записывает в m_degenerated_turn_ptr значение boost::addressof(turn)
678 Иначе
678   Если ( turn.operations[op_id].position == overlay::position_back )
681     Если ( boost::size(ls2) == 2 )
683       Вызывает update<interior, exterior, '1', transpose_result>(res)
685       Объявляет — bool const back_b = boundary_checker.is_endpoint_boundary(turn.point);
687       Если ( back_b )
689         Вызывает update<boundary, interior, '0', transpose_result>(res)
691       Иначе
693         Вызывает update<interior, interior, '0', transpose_result>(res)
696       Если ( first_in_range )
699         Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(ls1));
701         Если ( front_b )
703           Вызывает update<boundary, exterior, '0', transpose_result>(res)
708   Иначе
708     Если ( turn.operations[op_id].position == overlay::position_middle && turn.operations[other_op_id].position == overlay::position_middle )
711       Вызывает update<interior, interior, '0', transpose_result>(res)
715       Объявляет — bool const is_point1 = boost::size(ls1) == 2 && equals::equals_point_point(range::front(ls1), range::back(ls1), boundary_checker.strategy());
719       Объявляет — bool const is_point2 = boost::size(ls2) == 2 && equals::equals_point_point(range::front(ls2), range::back(ls2), other_boundary_checker.strategy());
725       Если ( !is_point1 && is_point2 )
727         Вызывает update<interior, exterior, '1', transpose_result>(res)
729         Если ( first_in_range )
732           Объявляет — bool const front_b = boundary_checker.is_endpoint_boundary( range::front(ls1));
734           Если ( front_b )
736             Вызывает update<boundary, exterior, '0', transpose_result>(res)
740         Записывает в m_degenerated_turn_ptr значение boost::addressof(turn)
```

<a id="sym-1652030"></a>

## boost::geometry::detail::relate::linear_linear::analyse_each_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/linear_linear.hpp, строка 764 · function

```
void boost::geometry::detail::relate::linear_linear::analyse_each_turn(Result & res,Analyser & analyser,TurnIt first,TurnIt last,Geometry const & geometry,OtherGeometry const & other_geometry,BoundaryChecker const & boundary_checker,OtherBoundaryChecker const & other_boundary_checker)
```

AST · строки 764–788

```
772 Если ( first == last )
773   Завершает вызов без значения
775 Цикл — for ( TurnIt it = first ; it != last ; ++it )
777   Вызывает analyser.apply(res, it, geometry, other_geometry, boundary_checker, other_boundary_checker)
781   Если ( BOOST_GEOMETRY_CONDITION( res.interrupt ) )
782     Завершает вызов без значения
785 Вызывает analyser.apply(res, first, last, geometry, other_geometry, boundary_checker, other_boundary_checker)
```

<a id="sym-1652031"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 59 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::apply(MultiPoint const &,detail::relate::topology_check<Geometry,Strategy> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–63

```
62 Возвращает true
```

<a id="sym-1652032"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::boundary_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 72 · function

```
boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::boundary_visitor(Points const & points)
```

AST · строки 72–75

```
73 Инициализирует — : m_points(points) , m_boundary_found(false)
75 Пустое тело функции.
```

<a id="sym-1652033"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::find_pred::find_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 80 · function

```
boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::find_pred::find_pred(Point const & point,Strategy const & strategy)
```

AST · строки 80–83

```
81 Инициализирует — : m_point(point) , m_strategy(strategy)
83 Пустое тело функции.
```

<a id="sym-1652034"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::find_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 86 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::find_pred::operator ()(Pt const & pt) const
```

Возвращает результат detail::equals::equals_point_point с аргументами pt, m_point, m_strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает detail::equals::equals_point_point(pt, m_point, m_strategy)
```

<a id="sym-1652035"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 96 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::apply(Point const & boundary_point,Strategy const & strategy)
```

AST · строки 96–105

```
98 Если ( std::none_of(m_points.begin(), m_points.end(), find_pred<Point, Strategy>(boundary_point, strategy)))
101   Записывает в m_boundary_found значение true
102   Возвращает false
104 Возвращает true
```

<a id="sym-1652036"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 107 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::result() const
```

AST · строки 107–107

```
107 Возвращает m_boundary_found
```

<a id="sym-1652037"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 115 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::apply(MultiPoint const & multi_point,detail::relate::topology_check<Geometry,Strategy> const & tc)
```

AST · строки 115–121

```
118 Объявляет — boundary_visitor<MultiPoint> visitor(multi_point);
119 Вызывает tc.for_each_boundary_point(visitor)
120 Возвращает visitor.result()
```

<a id="sym-1652038"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::boundary_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 130 · function

```
boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::boundary_visitor(Points const & points)
```

AST · строки 130–133

```
131 Инициализирует — : m_points(points) , m_boundary_found(false)
133 Пустое тело функции.
```

<a id="sym-1652039"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 136 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::apply(Point const & boundary_point,Strategy const &)
```

AST · строки 136–147

```
138 Операция — typedef geometry::less<void, -1, Strategy> less_type;
140 Если (! std::binary_search(m_points.begin(), m_points.end(), boundary_point, less_type()) )
143   Записывает в m_boundary_found значение true
144   Возвращает false
146 Возвращает true
```

<a id="sym-1652040"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 149 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::boundary_visitor::result() const
```

AST · строки 149–149

```
149 Возвращает m_boundary_found
```

<a id="sym-1652041"></a>

## boost::geometry::detail::relate::multi_point_geometry_eb::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 157 · function

```
bool boost::geometry::detail::relate::multi_point_geometry_eb::apply(MultiPoint const & multi_point,detail::relate::topology_check<Geometry,Strategy> const & tc)
```

AST · строки 157–170

```
160 Операция — typedef typename boost::range_value<MultiPoint>::type point_type;
161 Операция — typedef std::vector<point_type> points_type;
162 Операция — typedef geometry::less<void, -1, Strategy> less_type;
164 Объявляет — points_type points(boost::begin(multi_point), boost::end(multi_point));
165 Вызывает std::sort(points.begin(), points.end(), less_type())
167 Объявляет — boundary_visitor<points_type> visitor(points);
168 Вызывает tc.for_each_boundary_point(visitor)
169 Возвращает visitor.result()
```

<a id="sym-1652042"></a>

## boost::geometry::detail::relate::multi_point_single_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 180 · function

```
void boost::geometry::detail::relate::multi_point_single_geometry::apply(MultiPoint const & multi_point,SingleGeometry const & single_geometry,Result & result,Strategy const & strategy)
```

AST · строки 180–255

```
185 Операция — using box2_type = model::box<point_type_t<SingleGeometry>> ;
187 Объявляет — box2_type box2;
188 Вызывает geometry::envelope(single_geometry, box2, strategy)
189 Вызывает geometry::detail::expand_by_epsilon(box2)
191 Цикл — for (auto it = boost::begin(multi_point); it != boost::end(multi_point); ++it)
193   Если (! (relate::may_update<interior, interior, '0', Transpose>(result) || relate::may_update<interior, boundary, '0', Transpose>(result) || relate::may_update<interior, exterior, '0', Transpose>(result) ) )
197     Выходит из ближайшего цикла или switch — break;
201   Если (detail::disjoint::disjoint_point_box(*it, box2, strategy))
203     Вызывает update<interior, exterior, '0', Transpose>(result)
205   Иначе
207     Объявляет — int in_val = detail::within::point_in_geometry(*it, single_geometry, strategy);
209     Если (in_val > 0)
211       Вызывает update<interior, interior, '0', Transpose>(result)
213     Иначе
213       Если (in_val == 0)
215         Вызывает update<interior, boundary, '0', Transpose>(result)
217       Иначе
219         Вызывает update<interior, exterior, '0', Transpose>(result)
223   Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
225     Завершает вызов без значения
229 Операция — typedef detail::relate::topology_check<SingleGeometry, Strategy> tc_t;
231 Если ( relate::may_update<exterior, interior, tc_t::interior, Transpose>(result) || relate::may_update<exterior, boundary, tc_t::boundary, Transpose>(result) )
234   Объявляет — tc_t tc(single_geometry, strategy);
236   Если ( relate::may_update<exterior, interior, tc_t::interior, Transpose>(result) && tc.has_interior() )
241     Вызывает update<exterior, interior, tc_t::interior, Transpose>(result)
244   Если ( relate::may_update<exterior, boundary, tc_t::boundary, Transpose>(result) && tc.has_boundary() )
247     Если (multi_point_geometry_eb<SingleGeometry>::apply(multi_point, tc))
249       Вызывает update<exterior, boundary, tc_t::boundary, Transpose>(result)
254 Вызывает update<exterior, exterior, result_dimension<MultiPoint>::value, Transpose>(result)
```

<a id="sym-1652043"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_point::expand_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 268 · function

```
boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_point::expand_box_point(Strategy const & strategy)
```

AST · строки 268–270

```
269 Инициализирует — : m_strategy(strategy)
270 Пустое тело функции.
```

<a id="sym-1652044"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 273 · function

```
void boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_point::apply(Box & total,Point const & point) const
```

Передаёт управление geometry::expand с аргументами total, point, m_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает geometry::expand(total, point, m_strategy)
```

<a id="sym-1652045"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_box_pair::expand_box_box_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 285 · function

```
boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_box_pair::expand_box_box_pair(Strategy const & strategy)
```

AST · строки 285–287

```
286 Инициализирует — : m_strategy(strategy)
287 Пустое тело функции.
```

<a id="sym-1652046"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_box_pair::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 290 · function

```
void boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::expand_box_box_pair::apply(Box & total,BoxPair const & box_pair) const
```

Передаёт управление geometry::expand с аргументами total, box_pair.first, m_strategy. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает geometry::expand(total, box_pair.first, m_strategy)
```

<a id="sym-1652047"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_point::overlaps_box_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 302 · function

```
boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_point::overlaps_box_point(Strategy const & strategy)
```

AST · строки 302–304

```
303 Инициализирует — : m_strategy(strategy)
304 Пустое тело функции.
```

<a id="sym-1652048"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 307 · function

```
bool boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_point::apply(Box const & box,Point const & point) const
```

AST · строки 307–312

```
310 Возвращает ! detail::disjoint::disjoint_point_box(point, box, m_strategy)
```

<a id="sym-1652049"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_box_pair::overlaps_box_box_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 321 · function

```
boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_box_pair::overlaps_box_box_pair(Strategy const & strategy)
```

AST · строки 321–323

```
322 Инициализирует — : m_strategy(strategy)
323 Пустое тело функции.
```

<a id="sym-1652050"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_box_pair::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 326 · function

```
bool boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::overlaps_box_box_pair::apply(Box const & box,BoxPair const & box_pair) const
```

AST · строки 326–331

```
329 Возвращает ! detail::disjoint::disjoint_box_box(box_pair.first, box, m_strategy)
```

<a id="sym-1652051"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::item_visitor_type::item_visitor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 343 · function

```
boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::item_visitor_type::item_visitor_type(MultiGeometry const & multi_geometry,topology_check_type const & tc,Result & result,Strategy const & strategy)
```

AST · строки 343–351

```
347 Инициализирует — : m_multi_geometry(multi_geometry) , m_tc(tc) , m_result(result) , m_strategy(strategy)
351 Пустое тело функции.
```

<a id="sym-1652052"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::item_visitor_type::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 354 · function

```
bool boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::item_visitor_type::apply(Point const & point,BoxPair const & box_pair)
```

AST · строки 354–393

```
357 Если (! detail::disjoint::disjoint_point_box(point, box_pair.first, m_strategy) )
359   Объявляет — typename boost::range_value<MultiGeometry>::type const& single = range::at(m_multi_geometry, box_pair.second);
362   Объявляет — int in_val = detail::within::point_in_geometry(point, single, m_strategy);
364   Если (in_val > 0)
366     Вызывает update<interior, interior, '0', Transpose>(m_result)
368   Иначе
368     Если (in_val == 0)
370       Если (m_tc.check_boundary_point(point))
372         Вызывает update<interior, boundary, '0', Transpose>(m_result)
374       Иначе
376         Вызывает update<interior, interior, '0', Transpose>(m_result)
381 Если ( BOOST_GEOMETRY_CONDITION(m_result.interrupt) )
383   Возвращает false
386 Если (! (relate::may_update<interior, interior, '0', Transpose>(m_result) || relate::may_update<interior, boundary, '0', Transpose>(m_result) ) )
389   Возвращает false
392 Возвращает true
```

<a id="sym-1652053"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 409 · function

```
void boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib::apply(MultiPoint const & multi_point,MultiGeometry const & multi_geometry,std::vector<box_pair_type> const & boxes,detail::relate::topology_check<MultiGeometry,Strategy> const & tc,Result & result,Strategy const & strategy)
```

AST · строки 409–429

```
419 Объявляет — item_visitor_type<Result, Strategy> visitor(multi_geometry, tc, result, strategy);
421 Вызывает geometry::partition < box1_type >::apply(multi_point, boxes, visitor, expand_box_point<Strategy>(strategy), overlaps_box_point<Strategy>(strategy), expand_box_box_pair<Strategy>(strategy), overlaps_box_box_pair<Strategy>(strategy))
```

<a id="sym-1652054"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib_ie::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 445 · function

```
void boost::geometry::detail::relate::multi_point_multi_geometry_ii_ib_ie::apply(MultiPoint const & multi_point,MultiGeometry const & multi_geometry,std::vector<box_pair_type> const & boxes,detail::relate::topology_check<MultiGeometry,Strategy> const & tc,Result & result,Strategy const & strategy)
```

AST · строки 445–515

```
455 Операция — typedef index::parameters < index::rstar<4>, Strategy > index_parameters_type;
459 Объявляет — index::rtree<box_pair_type, index_parameters_type> rtree(boxes.begin(), boxes.end(), index_parameters_type(index::rstar<4>(), strategy));
463 Цикл — for (auto it = boost::begin(multi_point); it != boost::end(multi_point); ++it)
465   Если (! (relate::may_update<interior, interior, '0', Transpose>(result) || relate::may_update<interior, boundary, '0', Transpose>(result) || relate::may_update<interior, exterior, '0', Transpose>(result) ) )
469     Завершает вызов без значения
472   Объявляет — typename boost::range_value<MultiPoint>::type const& point = *it;
474   Объявляет — boxes_type boxes_found;
475   Вызывает rtree.query(index::intersects(point), std::back_inserter(boxes_found))
477   Объявляет — bool found_ii_or_ib = false;
478   Перебор — for (auto const& box_found : boxes_found)
480     Объявляет — typename boost::range_value<MultiGeometry>::type const& single = range::at(multi_geometry, box_found.second);
483     Объявляет — int in_val = detail::within::point_in_geometry(point, single, strategy);
485     Если (in_val > 0)
487       Вызывает update<interior, interior, '0', Transpose>(result)
488       Записывает в found_ii_or_ib значение true
490     Иначе
490       Если (in_val == 0)
492         Если (tc.check_boundary_point(point))
494           Вызывает update<interior, boundary, '0', Transpose>(result)
496         Иначе
498           Вызывает update<interior, interior, '0', Transpose>(result)
500         Записывает в found_ii_or_ib значение true
505   Если (found_ii_or_ib == false)
507     Вызывает update<interior, exterior, '0', Transpose>(result)
510   Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
512     Завершает вызов без значения
```

<a id="sym-1652055"></a>

## boost::geometry::detail::relate::multi_point_multi_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 525 · function

```
void boost::geometry::detail::relate::multi_point_multi_geometry::apply(MultiPoint const & multi_point,MultiGeometry const & multi_geometry,Result & result,Strategy const & strategy)
```

AST · строки 525–588

```
530 Операция — using box_pair_type = std::pair<model::box<point_type_t<MultiGeometry>>, std::size_t>;
532 Объявляет — std::size_t count2 = boost::size(multi_geometry);
533 Объявляет — std::vector<box_pair_type> boxes(count2);
534 Цикл — for (std::size_t i = 0 ; i < count2 ; ++i)
536   Вызывает geometry::envelope(range::at(multi_geometry, i), boxes[i].first, strategy)
537   Вызывает geometry::detail::expand_by_epsilon(boxes[i].first)
538   Записывает в boxes[i].second значение i
541 Операция — typedef detail::relate::topology_check<MultiGeometry, Strategy> tc_t;
542 Объявляет — tc_t tc(multi_geometry, strategy);
544 Если ( relate::may_update<interior, interior, '0', Transpose>(result) || relate::may_update<interior, boundary, '0', Transpose>(result) || relate::may_update<interior, exterior, '0', Transpose>(result) )
549   Если (! relate::may_update<interior, exterior, '0', Transpose>(result) )
551     Вызывает multi_point_multi_geometry_ii_ib<MultiPoint, MultiGeometry, Transpose> ::apply(multi_point, multi_geometry, boxes, tc, result, strategy)
554   Иначе
556     Вызывает multi_point_multi_geometry_ii_ib_ie<MultiPoint, MultiGeometry, Transpose> ::apply(multi_point, multi_geometry, boxes, tc, result, strategy)
561 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
563   Завершает вызов без значения
566 Если ( relate::may_update<exterior, interior, tc_t::interior, Transpose>(result) || relate::may_update<exterior, boundary, tc_t::boundary, Transpose>(result) )
569   Если ( relate::may_update<exterior, interior, tc_t::interior, Transpose>(result) && tc.has_interior() )
574     Вызывает update<exterior, interior, tc_t::interior, Transpose>(result)
577   Если ( relate::may_update<exterior, boundary, tc_t::boundary, Transpose>(result) && tc.has_boundary() )
580     Если (multi_point_geometry_eb<MultiGeometry>::apply(multi_point, tc))
582       Вызывает update<exterior, boundary, tc_t::boundary, Transpose>(result)
587 Вызывает update<exterior, exterior, result_dimension<MultiPoint>::value, Transpose>(result)
```

<a id="sym-1652056"></a>

## boost::geometry::detail::relate::geometry_multi_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/multi_point_geometry.hpp, строка 616 · function

```
void boost::geometry::detail::relate::geometry_multi_point::apply(Geometry const & geometry,MultiPoint const & multi_point,Result & result,Strategy const & strategy)
```

AST · строки 616–620

```
619 Вызывает multi_point_geometry<MultiPoint, Geometry, true>::apply(multi_point, geometry, result, strategy)
```

<a id="sym-1652057"></a>

## boost::geometry::detail::relate::point_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_geometry.hpp, строка 38 · function

```
void boost::geometry::detail::relate::point_geometry::apply(Point const & point,Geometry const & geometry,Result & result,Strategy const & strategy)
```

AST · строки 38–87

```
40 Объявляет — int pig = detail::within::point_in_geometry(point, geometry, strategy);
42 Если ( pig > 0 )
44   Вызывает update<interior, interior, '0', Transpose>(result)
46 Иначе
46   Если ( pig == 0 )
48     Вызывает update<interior, boundary, '0', Transpose>(result)
50   Иначе
52     Вызывает update<interior, exterior, '0', Transpose>(result)
55 Вызывает update<exterior, exterior, result_dimension<Point>::value, Transpose>(result)
57 Если ( BOOST_GEOMETRY_CONDITION(result.interrupt) )
58   Завершает вызов без значения
60 Операция — typedef detail::relate::topology_check<Geometry, Strategy> tc_t;
62 Если ( relate::may_update<exterior, interior, tc_t::interior, Transpose>(result) || relate::may_update<exterior, boundary, tc_t::boundary, Transpose>(result) )
66   Если ( pig == 0 )
70     Вызывает update<exterior, interior, tc_t::interior, Transpose>(result)
71     Вызывает update<exterior, boundary, tc_t::boundary, Transpose>(result)
73   Иначе
76     Объявляет — tc_t tc(geometry, strategy);
77     Если ( tc.has_interior() )
79       Вызывает update<exterior, interior, tc_t::interior, Transpose>(result)
81     Если ( tc.has_boundary() )
83       Вызывает update<exterior, boundary, tc_t::boundary, Transpose>(result)
```

<a id="sym-1652058"></a>

## boost::geometry::detail::relate::geometry_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_geometry.hpp, строка 99 · function

```
void boost::geometry::detail::relate::geometry_point::apply(Geometry const & geometry,Point const & point,Result & result,Strategy const & strategy)
```

AST · строки 99–102

```
101 Вызывает point_geometry<Point, Geometry, true>::apply(point, geometry, result, strategy)
```

<a id="sym-1652059"></a>

## boost::geometry::detail::relate::point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 42 · function

```
void boost::geometry::detail::relate::point_point::apply(Point1 const & point1,Point2 const & point2,Result & result,Strategy const & strategy)
```

AST · строки 42–58

```
46 Объявляет — bool equal = detail::equals::equals_point_point(point1, point2, strategy);
47 Если ( equal )
49   Вызывает update<interior, interior, '0'>(result)
51 Иначе
53   Вызывает update<interior, exterior, '0'>(result)
54   Вызывает update<exterior, interior, '0'>(result)
57 Вызывает update<exterior, exterior, result_dimension<Point1>::value>(result)
```

<a id="sym-1652060"></a>

## boost::geometry::detail::relate::point_multipoint_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 62 · function

```
std::pair<bool,bool> boost::geometry::detail::relate::point_multipoint_check(Point const & point,MultiPoint const & multi_point,EqPPStrategy const & strategy)
```

AST · строки 62–94

```
66 Объявляет — bool found_inside = false;
67 Объявляет — bool found_outside = false;
73 Объявляет — auto const end = boost::end(multi_point);
74 Цикл — for (auto it = boost::begin(multi_point); it != end; ++it)
76   Объявляет — bool ii = detail::equals::equals_point_point(point, *it, strategy);
78   Если (ii)
80     Записывает в found_inside значение true
82   Иначе
84     Записывает в found_outside значение true
87   Если (found_inside && found_outside)
89     Выходит из ближайшего цикла или switch — break;
93 Возвращает std::make_pair(found_inside, found_outside)
```

<a id="sym-1652061"></a>

## boost::geometry::detail::relate::point_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 102 · function

```
void boost::geometry::detail::relate::point_multipoint::apply(Point const & point,MultiPoint const & multi_point,Result & result,Strategy const & strategy)
```

AST · строки 102–131

```
106 Если ( boost::empty(multi_point) )
109   Вызывает update<interior, exterior, '0', Transpose>(result)
110   Завершает вызов без значения
113 Объявляет — std::pair<bool, bool> rel = point_multipoint_check(point, multi_point, strategy);
115 Если ( rel.first )
117   Вызывает update<interior, interior, '0', Transpose>(result)
119   Если ( rel.second )
121     Вызывает update<exterior, interior, '0', Transpose>(result)
124 Иначе
126   Вызывает update<interior, exterior, '0', Transpose>(result)
127   Вызывает update<exterior, interior, '0', Transpose>(result)
130 Вызывает update<exterior, exterior, result_dimension<Point>::value, Transpose>(result)
```

<a id="sym-1652062"></a>

## boost::geometry::detail::relate::multipoint_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 140 · function

```
void boost::geometry::detail::relate::multipoint_point::apply(MultiPoint const & multi_point,Point const & point,Result & result,Strategy const & strategy)
```

AST · строки 140–145

```
144 Вызывает point_multipoint<Point, MultiPoint, true>::apply(point, multi_point, result, strategy)
```

<a id="sym-1652063"></a>

## boost::geometry::detail::relate::multipoint_multipoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 154 · function

```
void boost::geometry::detail::relate::multipoint_multipoint::apply(MultiPoint1 const & multi_point1,MultiPoint2 const & multi_point2,Result & result,Strategy const &)
```

AST · строки 154–189

```
160 Объявляет — bool empty1 = boost::empty(multi_point1);
161 Объявляет — bool empty2 = boost::empty(multi_point2);
162 Если ( empty1 && empty2 )
164   Завершает вызов без значения
166 Иначе
166   Если ( empty1 )
168     Вызывает update<exterior, interior, '0'>(result)
169     Завершает вызов без значения
171   Иначе
171     Если ( empty2 )
173       Вызывает update<interior, exterior, '0'>(result)
174       Завершает вызов без значения
179 Если ( boost::size(multi_point1) < boost::size(multi_point2) )
181   Вызывает search_both<false, Strategy>(multi_point1, multi_point2, result)
183 Иначе
185   Вызывает search_both<true, Strategy>(multi_point2, multi_point1, result)
188 Вызывает update<exterior, exterior, result_dimension<MultiPoint1>::value>(result)
```

<a id="sym-1652064"></a>

## boost::geometry::detail::relate::multipoint_multipoint::search_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 192 · function

```
void boost::geometry::detail::relate::multipoint_multipoint::search_both(MPt1 const & first_sorted_mpt,MPt2 const & first_iterated_mpt,Result & result)
```

AST · строки 192–215

```
195 Если ( relate::may_update<interior, interior, '0'>(result) || relate::may_update<interior, exterior, '0'>(result) || relate::may_update<exterior, interior, '0'>(result) )
200   Объявляет — bool const is_disjoint = search<Transpose, Strategy>(first_sorted_mpt, first_iterated_mpt, result);
202   Если (is_disjoint || BOOST_GEOMETRY_CONDITION(result.interrupt) )
204     Завершает вызов без значения
208 Если ( relate::may_update<interior, interior, '0'>(result) || relate::may_update<interior, exterior, '0'>(result) || relate::may_update<exterior, interior, '0'>(result) )
213   Вызывает search<! Transpose, Strategy>(first_iterated_mpt, first_sorted_mpt, result)
```

<a id="sym-1652065"></a>

## boost::geometry::detail::relate::multipoint_multipoint::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/point_point.hpp, строка 222 · function

```
bool boost::geometry::detail::relate::multipoint_multipoint::search(SortedMultiPoint const & sorted_mpt,IteratedMultiPoint const & iterated_mpt,Result & result)
```

AST · строки 222–277

```
227 Операция — using point_type = geometry::point_type_t<SortedMultiPoint>;
228 Операция — using less_type = geometry::less<void, -1, Strategy>;
230 Объявляет — std::vector<point_type> points(boost::begin(sorted_mpt), boost::end(sorted_mpt));
232 Объявляет — less_type const less = less_type();
233 Вызывает std::sort(points.begin(), points.end(), less)
235 Объявляет — bool found_inside = false;
236 Объявляет — bool found_outside = false;
239 Цикл — for (auto it = boost::begin(iterated_mpt); it != boost::end(iterated_mpt); ++it)
241   Объявляет — bool ii = std::binary_search(points.begin(), points.end(), *it, less);
242   Если (ii)
244     Записывает в found_inside значение true
246   Иначе
248     Записывает в found_outside значение true
251   Если (found_inside && found_outside)
253     Выходит из ближайшего цикла или switch — break;
257 Если ( found_inside )
262   Вызывает update<interior, interior, '0', Transpose>(result)
264   Если ( found_outside )
266     Вызывает update<exterior, interior, '0', Transpose>(result)
269 Иначе
271   Вызывает update<interior, exterior, '0', Transpose>(result)
272   Вызывает update<exterior, interior, '0', Transpose>(result)
276 Возвращает ! found_inside
```

<a id="sym-1652066"></a>

## boost::geometry::detail::relate::relate_impl_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/relate_impl.hpp, строка 63 · function

```
bool boost::geometry::detail::relate::relate_impl_dispatch::apply(Geometry1 const & g1,Geometry2 const & g2,Strategy const & strategy)
```

AST · строки 63–75

```
65 Объявляет — typename detail::relate::result_handler_type < Geometry1, Geometry2, StaticMask >::type handler;
72 Вызывает dispatch::relate<Geometry1, Geometry2>::apply(g1, g2, handler, strategy)
74 Возвращает handler.result()
```

<a id="sym-1652067"></a>

## boost::geometry::detail::relate::relate_impl_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/relate_impl.hpp, строка 83 · function

```
bool boost::geometry::detail::relate::relate_impl_dispatch::apply(Geometry1 const &,Geometry2 const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1652068"></a>

## boost::geometry::detail::relate::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 70 · function

```
boost::geometry::detail::relate::matrix::matrix()
```

Передаёт управление std::fill_n с аргументами m_array, static_size, 'F'. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает std::fill_n(m_array, static_size, 'F')
```

<a id="sym-1652069"></a>

## boost::geometry::detail::relate::matrix::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 80 · function

```
char boost::geometry::detail::relate::matrix::get() const
```

AST · строки 80–85

```
82 Объявляет — static const std::size_t index = F1 * Width + F2;
83 Вызывает BOOST_STATIC_ASSERT(index < static_size)
84 Возвращает m_array[index]
```

<a id="sym-1652070"></a>

## boost::geometry::detail::relate::matrix::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 92 · function

```
void boost::geometry::detail::relate::matrix::set()
```

AST · строки 92–97

```
94 Объявляет — static const std::size_t index = F1 * Width + F2;
95 Вызывает BOOST_STATIC_ASSERT(index < static_size)
96 Записывает в m_array[index] значение V
```

<a id="sym-1652071"></a>

## boost::geometry::detail::relate::matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 99 · function

```
char boost::geometry::detail::relate::matrix::operator [](std::size_t index) const
```

AST · строки 99–103

```
101 Вызывает BOOST_GEOMETRY_ASSERT(index < static_size)
102 Возвращает m_array[index]
```

<a id="sym-1652072"></a>

## boost::geometry::detail::relate::matrix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 105 · function

```
const_iterator boost::geometry::detail::relate::matrix::begin() const
```

AST · строки 105–108

```
107 Возвращает m_array
```

<a id="sym-1652073"></a>

## boost::geometry::detail::relate::matrix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 110 · function

```
const_iterator boost::geometry::detail::relate::matrix::end() const
```

AST · строки 110–113

```
112 Возвращает m_array + static_size
```

<a id="sym-1652074"></a>

## boost::geometry::detail::relate::matrix::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 115 · function

```
std::size_t boost::geometry::detail::relate::matrix::size()
```

AST · строки 115–118

```
117 Возвращает static_size
```

<a id="sym-1652075"></a>

## boost::geometry::detail::relate::matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 120 · function

```
const char * boost::geometry::detail::relate::matrix::data() const
```

AST · строки 120–123

```
122 Возвращает m_array
```

<a id="sym-1652076"></a>

## boost::geometry::detail::relate::matrix::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 125 · function

```
std::string boost::geometry::detail::relate::matrix::str() const
```

Возвращает результат std::string с аргументами m_array, static_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает std::string(m_array, static_size)
```

<a id="sym-1652077"></a>

## boost::geometry::detail::relate::matrix_handler::matrix_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 144 · function

```
boost::geometry::detail::relate::matrix_handler::matrix_handler()
```

AST · строки 144–145

```
145 Пустое тело функции.
```

<a id="sym-1652078"></a>

## boost::geometry::detail::relate::matrix_handler::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 147 · function

```
result_type const & boost::geometry::detail::relate::matrix_handler::result() const
```

Границы Ctags · строки 147–150

```
149 Возвращает m_matrix
```

<a id="sym-1652079"></a>

## boost::geometry::detail::relate::matrix_handler::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 152 · function

```
result_type const & boost::geometry::detail::relate::matrix_handler::matrix() const
```

Границы Ctags · строки 152–155

```
154 Возвращает m_matrix
```

<a id="sym-1652080"></a>

## boost::geometry::detail::relate::matrix_handler::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 157 · function

```
result_type & boost::geometry::detail::relate::matrix_handler::matrix()
```

Границы Ctags · строки 157–160

```
159 Возвращает m_matrix
```

<a id="sym-1652081"></a>

## boost::geometry::detail::relate::matrix_handler::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 163 · function

```
bool boost::geometry::detail::relate::matrix_handler::may_update() const
```

AST · строки 163–168

```
165 Вызывает BOOST_STATIC_ASSERT('0' <= D && D <= '9')
166 Объявляет — char const c = m_matrix.template get<F1, F2>();
167 Возвращает D > c || c > '9'
```

<a id="sym-1652082"></a>

## boost::geometry::detail::relate::matrix_handler::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 171 · function

```
void boost::geometry::detail::relate::matrix_handler::update()
```

AST · строки 171–180

```
173 Вызывает BOOST_STATIC_ASSERT(('0' <= V && V <= '9') || V == 'T')
174 Объявляет — char const c = m_matrix.template get<F1, F2>();
176 Если (V > c || c > '9')
178   Вызывает m_matrix.template set<F1, F2, V>()
```

<a id="sym-1652083"></a>

## boost::geometry::detail::relate::matrix_handler::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 183 · function

```
void boost::geometry::detail::relate::matrix_handler::set()
```

AST · строки 183–187

```
185 Вызывает BOOST_STATIC_ASSERT(('0' <= V && V <= '9') || V == 'T')
186 Вызывает m_matrix.template set<F1, F2, V>()
```

<a id="sym-1652084"></a>

## boost::geometry::detail::relate::matrix_handler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 190 · function

```
char boost::geometry::detail::relate::matrix_handler::get() const
```

AST · строки 190–193

```
192 Возвращает m_matrix.template get<F1, F2>()
```

<a id="sym-1652085"></a>

## boost::geometry::detail::relate::mask::mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 211 · function

```
boost::geometry::detail::relate::mask::mask(const char * s)
```

AST · строки 211–225

```
213 Объявляет — char * it = m_array;
214 Объявляет — char * const last = m_array + static_size;
215 Цикл — for ( ; it != last && *s != '\0' ; ++it, ++s )
217   Объявляет — char c = *s;
218   Вызывает check_char(c)
219   Записывает в *it значение c
221 Если ( it != last )
223   Вызывает std::fill(it, last, '*')
```

<a id="sym-1652086"></a>

## boost::geometry::detail::relate::mask::mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 227 · function

```
boost::geometry::detail::relate::mask::mask(const char * s,std::size_t count)
```

AST · строки 227–242

```
229 Если ( count > static_size )
231   Записывает в count значение static_size
233 Если ( count > 0 )
235   Вызывает std::for_each(s, s + count, check_char)
236   Вызывает std::copy_n(s, count, m_array)
238 Если ( count < static_size )
240   Вызывает std::fill_n(m_array + count, static_size - count, '*')
```

<a id="sym-1652087"></a>

## boost::geometry::detail::relate::mask::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 249 · function

```
char boost::geometry::detail::relate::mask::get() const
```

AST · строки 249–254

```
251 Объявляет — static const std::size_t index = F1 * Width + F2;
252 Вызывает BOOST_STATIC_ASSERT(index < static_size)
253 Возвращает m_array[index]
```

<a id="sym-1652088"></a>

## boost::geometry::detail::relate::mask::check_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 257 · function

```
void boost::geometry::detail::relate::mask::check_char(char c)
```

AST · строки 257–265

```
259 Объявляет — bool const is_valid = c == '*' || c == 'T' || c == 'F' || ( c >= '0' && c <= '9' );
261 Если ( !is_valid )
263   Вызывает BOOST_THROW_EXCEPTION(geometry::invalid_input_exception())
```

<a id="sym-1652089"></a>

## boost::geometry::detail::relate::interrupt_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 276 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch::apply(Mask const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–279

```
278 Возвращает false
```

<a id="sym-1652090"></a>

## boost::geometry::detail::relate::interrupt_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 286 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch::apply(Mask const & mask)
```

AST · строки 286–290

```
288 Объявляет — char m = mask.template get<F1, F2>();
289 Возвращает check_element<V>(m)
```

<a id="sym-1652091"></a>

## boost::geometry::detail::relate::interrupt_dispatch::check_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 293 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch::check_element(char m)
```

AST с фрагментами · строки 293–307

```
295 Если (V >= '0' && V <= '9')
297   Возвращает m == 'F' || ( m < V && m >= '0' && m <= '9' )
299 Иначе
299   Если (V == 'T')
301     Возвращает m == 'F'
303   Иначе
305     Возвращает false
```

<a id="sym-1652092"></a>

## boost::geometry::detail::relate::interrupt_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 314 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch_tuple::apply(Masks const & masks)
```

AST · строки 314–320

```
316 Операция — typedef typename std::tuple_element<I, Masks>::type mask_type;
317 Объявляет — mask_type const& mask = std::get<I>(masks);
318 Возвращает interrupt_dispatch<mask_type, true>::template apply<F1, F2, V>(mask) && interrupt_dispatch_tuple<Masks, I+1>::template apply<F1, F2, V>(masks)
```

<a id="sym-1652093"></a>

## boost::geometry::detail::relate::interrupt_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 327 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch_tuple::apply(Masks const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 327–330

```
329 Возвращает true
```

<a id="sym-1652094"></a>

## boost::geometry::detail::relate::interrupt_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 339 · function

```
bool boost::geometry::detail::relate::interrupt_dispatch::apply(mask_type const & mask)
```

AST · строки 339–342

```
341 Возвращает interrupt_dispatch_tuple<mask_type>::template apply<F1, F2, V>(mask)
```

<a id="sym-1652095"></a>

## boost::geometry::detail::relate::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 346 · function

```
bool boost::geometry::detail::relate::interrupt(Mask const & mask)
```

AST · строки 346–350

```
348 Возвращает interrupt_dispatch<Mask, InterruptEnabled> ::template apply<F1, F2, V>(mask)
```

<a id="sym-1652096"></a>

## boost::geometry::detail::relate::may_update_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 358 · function

```
bool boost::geometry::detail::relate::may_update_dispatch::apply(Mask const & mask,Matrix const & matrix)
```

AST · строки 358–380

```
360 Вызывает BOOST_STATIC_ASSERT('0' <= D && D <= '9')
362 Объявляет — char const m = mask.template get<F1, F2>();
364 Если ( m == 'F' )
366   Возвращает true
368 Иначе
368   Если ( m == 'T' )
370     Объявляет — char const c = matrix.template get<F1, F2>();
371     Возвращает c == 'F'
373   Иначе
373     Если ( m >= '0' && m <= '9' )
375       Объявляет — char const c = matrix.template get<F1, F2>();
376       Возвращает D > c || c > '9'
379 Возвращает false
```

<a id="sym-1652097"></a>

## boost::geometry::detail::relate::may_update_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 387 · function

```
bool boost::geometry::detail::relate::may_update_dispatch_tuple::apply(Masks const & masks,Matrix const & matrix)
```

AST · строки 387–393

```
389 Операция — typedef typename std::tuple_element<I, Masks>::type mask_type;
390 Объявляет — mask_type const& mask = std::get<I>(masks);
391 Возвращает may_update_dispatch<mask_type>::template apply<F1, F2, D>(mask, matrix) || may_update_dispatch_tuple<Masks, I+1>::template apply<F1, F2, D>(masks, matrix)
```

<a id="sym-1652098"></a>

## boost::geometry::detail::relate::may_update_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 400 · function

```
bool boost::geometry::detail::relate::may_update_dispatch_tuple::apply(Masks const &,Matrix const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 400–403

```
402 Возвращает false
```

<a id="sym-1652099"></a>

## boost::geometry::detail::relate::may_update_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 412 · function

```
bool boost::geometry::detail::relate::may_update_dispatch::apply(mask_type const & mask,Matrix const & matrix)
```

AST · строки 412–415

```
414 Возвращает may_update_dispatch_tuple<mask_type>::template apply<F1, F2, D>(mask, matrix)
```

<a id="sym-1652100"></a>

## boost::geometry::detail::relate::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 419 · function

```
bool boost::geometry::detail::relate::may_update(Mask const & mask,Matrix const & matrix)
```

AST · строки 419–423

```
421 Возвращает may_update_dispatch<Mask> ::template apply<F1, F2, D>(mask, matrix)
```

<a id="sym-1652101"></a>

## boost::geometry::detail::relate::check_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 431 · function

```
bool boost::geometry::detail::relate::check_dispatch::apply(Mask const & mask,Matrix const & matrix)
```

AST · строки 431–442

```
433 Возвращает per_one<interior, interior>(mask, matrix) && per_one<interior, boundary>(mask, matrix) && per_one<interior, exterior>(mask, matrix) && per_one<boundary, interior>(mask, matrix) && per_one<boundary, boundary>(mask, matrix) && per_one<boundary, exterior>(mask, matrix) && per_one<exterior, interior>(mask, matrix) && per_one<exterior, boundary>(mask, matrix) && per_one<exterior, exterior>(mask, matrix)
```

<a id="sym-1652102"></a>

## boost::geometry::detail::relate::check_dispatch::per_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 445 · function

```
bool boost::geometry::detail::relate::check_dispatch::per_one(Mask const & mask,Matrix const & matrix)
```

AST · строки 445–464

```
447 Объявляет — const char mask_el = mask.template get<F1, F2>();
448 Объявляет — const char el = matrix.template get<F1, F2>();
450 Если ( mask_el == 'F' )
452   Возвращает el == 'F'
454 Иначе
454   Если ( mask_el == 'T' )
456     Возвращает el == 'T' || ( el >= '0' && el <= '9' )
458   Иначе
458     Если ( mask_el >= '0' && mask_el <= '9' )
460       Возвращает el == mask_el
463 Возвращает true
```

<a id="sym-1652103"></a>

## boost::geometry::detail::relate::check_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 471 · function

```
bool boost::geometry::detail::relate::check_dispatch_tuple::apply(Masks const & masks,Matrix const & matrix)
```

AST · строки 471–477

```
473 Операция — typedef typename std::tuple_element<I, Masks>::type mask_type;
474 Объявляет — mask_type const& mask = std::get<I>(masks);
475 Возвращает check_dispatch<mask_type>::apply(mask, matrix) || check_dispatch_tuple<Masks, I+1>::apply(masks, matrix)
```

<a id="sym-1652104"></a>

## boost::geometry::detail::relate::check_dispatch_tuple::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 484 · function

```
bool boost::geometry::detail::relate::check_dispatch_tuple::apply(Masks const &,Matrix const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 484–487

```
486 Возвращает false
```

<a id="sym-1652105"></a>

## boost::geometry::detail::relate::check_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 496 · function

```
bool boost::geometry::detail::relate::check_dispatch::apply(mask_type const & mask,Matrix const & matrix)
```

AST · строки 496–499

```
498 Возвращает check_dispatch_tuple<mask_type>::apply(mask, matrix)
```

<a id="sym-1652106"></a>

## boost::geometry::detail::relate::check_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 503 · function

```
bool boost::geometry::detail::relate::check_matrix(Mask const & mask,Matrix const & matrix)
```

AST · строки 503–506

```
505 Возвращает check_dispatch<Mask>::apply(mask, matrix)
```

<a id="sym-1652107"></a>

## boost::geometry::detail::relate::mask_handler::mask_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 562 · function

```
boost::geometry::detail::relate::mask_handler::mask_handler(Mask const & m)
```

AST · строки 562–565

```
563 Инициализирует — : interrupt(false) , m_mask(m)
565 Пустое тело функции.
```

<a id="sym-1652108"></a>

## boost::geometry::detail::relate::mask_handler::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 567 · function

```
result_type boost::geometry::detail::relate::mask_handler::result() const
```

AST · строки 567–571

```
569 Возвращает !interrupt && check_matrix(m_mask, base_t::matrix())
```

<a id="sym-1652109"></a>

## boost::geometry::detail::relate::mask_handler::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 574 · function

```
bool boost::geometry::detail::relate::mask_handler::may_update() const
```

AST · строки 574–577

```
576 Возвращает detail::relate::may_update<F1, F2, D>(m_mask, base_t::matrix())
```

<a id="sym-1652110"></a>

## boost::geometry::detail::relate::mask_handler::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 580 · function

```
void boost::geometry::detail::relate::mask_handler::update()
```

AST · строки 580–590

```
582 Если (relate::interrupt<F1, F2, V, Interrupt>(m_mask))
584   Записывает в interrupt значение true
586 Иначе
588   Вызывает base_t::template update<F1, F2, V>()
```

<a id="sym-1652111"></a>

## boost::geometry::detail::relate::mask_handler::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 593 · function

```
void boost::geometry::detail::relate::mask_handler::set()
```

AST · строки 593–603

```
595 Если (relate::interrupt<F1, F2, V, Interrupt>(m_mask))
597   Записывает в interrupt значение true
599 Иначе
601   Вызывает base_t::template set<F1, F2, V>()
```

<a id="sym-1652112"></a>

## boost::geometry::detail::relate::mask_handler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 606 · function

```
char boost::geometry::detail::relate::mask_handler::get() const
```

AST · строки 606–609

```
608 Возвращает base_t::template get<F1, F2>()
```

<a id="sym-1652113"></a>

## boost::geometry::detail::relate::static_mask::std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 651 · prototype

```
BOOST_STATIC_ASSERT (==static_size) boost::geometry::detail::relate::static_mask::std::size_t(util::sequence_size<Seq>::value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1652114"></a>

## boost::geometry::detail::relate::static_mask::static_get::std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 656 · prototype

```
BOOST_STATIC_ASSERT (<static_height) boost::geometry::detail::relate::static_mask::static_get::std::size_t(F1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1652115"></a>

## boost::geometry::detail::relate::static_mask::static_get::std::size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 657 · prototype

```
BOOST_STATIC_ASSERT (<static_width) boost::geometry::detail::relate::static_mask::static_get::std::size_t(F2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1652116"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 820 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply(Matrix const & matrix)
```

AST · строки 820–823

```
822 Возвращает apply_dispatch(matrix, std::integral_constant<int, version>())
```

<a id="sym-1652117"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 827 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch(Matrix const &,std::integral_constant<int,0>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 827–830

```
829 Возвращает true
```

<a id="sym-1652118"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 833 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch(Matrix const & matrix,std::integral_constant<int,1>)
```

AST · строки 833–837

```
835 Объявляет — char const c = matrix.template get<F1, F2>();
836 Возвращает c == 'F'
```

<a id="sym-1652119"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 840 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch(Matrix const & matrix,std::integral_constant<int,2>)
```

AST · строки 840–844

```
842 Объявляет — char const c = matrix.template get<F1, F2>();
843 Возвращает D > c || c > '9'
```

<a id="sym-1652120"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 847 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply_dispatch(Matrix const &,std::integral_constant<int,3>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 847–850

```
849 Возвращает false
```

<a id="sym-1652121"></a>

## boost::geometry::detail::relate::static_may_update_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 864 · function

```
bool boost::geometry::detail::relate::static_may_update_sequence::apply(Matrix const & matrix)
```

AST · строки 864–874

```
866 Возвращает static_may_update_dispatch < StaticMask, D, F1, F2 >::apply(matrix) || static_may_update_sequence < Seq, D, F1, F2, I + 1 >::apply(matrix)
```

<a id="sym-1652122"></a>

## boost::geometry::detail::relate::static_may_update_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 881 · function

```
bool boost::geometry::detail::relate::static_may_update_sequence::apply(Matrix const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 881–884

```
883 Возвращает false
```

<a id="sym-1652123"></a>

## boost::geometry::detail::relate::static_may_update_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 891 · function

```
bool boost::geometry::detail::relate::static_may_update_dispatch::apply(Matrix const & matrix)
```

AST · строки 891–897

```
893 Возвращает static_may_update_sequence < StaticMask, D, F1, F2 >::apply(matrix)
```

<a id="sym-1652124"></a>

## boost::geometry::detail::relate::static_may_update::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 904 · function

```
bool boost::geometry::detail::relate::static_may_update::apply(Matrix const & matrix)
```

AST · строки 904–910

```
906 Возвращает static_may_update_dispatch < StaticMask, D, F1, F2 >::apply(matrix)
```

<a id="sym-1652125"></a>

## boost::geometry::detail::relate::static_check_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 923 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::apply(Matrix const & matrix)
```

AST · строки 923–934

```
925 Возвращает per_one<interior, interior>::apply(matrix) && per_one<interior, boundary>::apply(matrix) && per_one<interior, exterior>::apply(matrix) && per_one<boundary, interior>::apply(matrix) && per_one<boundary, boundary>::apply(matrix) && per_one<boundary, exterior>::apply(matrix) && per_one<exterior, interior>::apply(matrix) && per_one<exterior, boundary>::apply(matrix) && per_one<exterior, exterior>::apply(matrix)
```

<a id="sym-1652126"></a>

## boost::geometry::detail::relate::static_check_dispatch::per_one::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 949 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::per_one::apply(Matrix const & matrix)
```

AST · строки 949–953

```
951 Объявляет — const char el = matrix.template get<F1, F2>();
952 Возвращает apply_dispatch(el, std::integral_constant<int, version>())
```

<a id="sym-1652127"></a>

## boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 956 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch(char el,std::integral_constant<int,0>)
```

AST · строки 956–959

```
958 Возвращает el == 'F'
```

<a id="sym-1652128"></a>

## boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 961 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch(char el,std::integral_constant<int,1>)
```

AST · строки 961–964

```
963 Возвращает el == 'T' || ( el >= '0' && el <= '9' )
```

<a id="sym-1652129"></a>

## boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 966 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch(char el,std::integral_constant<int,2>)
```

Результат определяет оператор == для левого операнда el и правого операнда mask_el.

AST · строки 966–969

```
968 Возвращает el == mask_el
```

<a id="sym-1652130"></a>

## boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 971 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::per_one::apply_dispatch(char,std::integral_constant<int,3>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 971–974

```
973 Возвращает true
```

<a id="sym-1652131"></a>

## boost::geometry::detail::relate::static_check_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 989 · function

```
bool boost::geometry::detail::relate::static_check_sequence::apply(Matrix const & matrix)
```

AST · строки 989–999

```
991 Возвращает static_check_dispatch < StaticMask >::apply(matrix) || static_check_sequence < Seq, I + 1 >::apply(matrix)
```

<a id="sym-1652132"></a>

## boost::geometry::detail::relate::static_check_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1006 · function

```
bool boost::geometry::detail::relate::static_check_sequence::apply(Matrix const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1006–1009

```
1008 Возвращает false
```

<a id="sym-1652133"></a>

## boost::geometry::detail::relate::static_check_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1016 · function

```
bool boost::geometry::detail::relate::static_check_dispatch::apply(Matrix const & matrix)
```

AST · строки 1016–1022

```
1018 Возвращает static_check_sequence < StaticMask >::apply(matrix)
```

<a id="sym-1652134"></a>

## boost::geometry::detail::relate::static_check_matrix::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1029 · function

```
bool boost::geometry::detail::relate::static_check_matrix::apply(Matrix const & matrix)
```

AST · строки 1029–1035

```
1031 Возвращает static_check_dispatch < StaticMask >::apply(matrix)
```

<a id="sym-1652135"></a>

## boost::geometry::detail::relate::static_mask_handler::static_mask_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1051 · function

```
boost::geometry::detail::relate::static_mask_handler::static_mask_handler()
```

AST · строки 1051–1053

```
1052 Инициализирует — : interrupt(false)
1053 Пустое тело функции.
```

<a id="sym-1652136"></a>

## boost::geometry::detail::relate::static_mask_handler::static_mask_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1055 · function

```
boost::geometry::detail::relate::static_mask_handler::static_mask_handler(StaticMask const &)
```

AST · строки 1055–1057

```
1056 Инициализирует — : interrupt(false)
1057 Пустое тело функции.
```

<a id="sym-1652137"></a>

## boost::geometry::detail::relate::static_mask_handler::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1059 · function

```
result_type boost::geometry::detail::relate::static_mask_handler::result() const
```

AST · строки 1059–1063

```
1061 Возвращает (!Interrupt || !interrupt) && static_check_matrix<StaticMask>::apply(base_type::matrix())
```

<a id="sym-1652138"></a>

## boost::geometry::detail::relate::static_mask_handler::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1066 · function

```
bool boost::geometry::detail::relate::static_mask_handler::may_update() const
```

AST · строки 1066–1070

```
1068 Возвращает static_may_update<StaticMask, D, F1, F2>:: apply(base_type::matrix())
```

<a id="sym-1652139"></a>

## boost::geometry::detail::relate::static_mask_handler::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1073 · function

```
void boost::geometry::detail::relate::static_mask_handler::update()
```

AST · строки 1073–1082

```
1075 Объявляет — static const bool interrupt_c = static_interrupt<StaticMask, V, F1, F2, Interrupt>::value;
1076 Объявляет — static const bool should_handle = static_should_handle_element<StaticMask, F1, F2>::value;
1077 Объявляет — static const int version = interrupt_c ? 0 : should_handle ? 1 : 2;
1081 Вызывает update_dispatch<F1, F2, V>(integral_constant<int, version>())
```

<a id="sym-1652140"></a>

## boost::geometry::detail::relate::static_mask_handler::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1089 · function

```
void boost::geometry::detail::relate::static_mask_handler::set()
```

Выполняет присваивание interrupt из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1089–1092

```
1091 Записывает в interrupt значение true
```

<a id="sym-1652141"></a>

## boost::geometry::detail::relate::static_mask_handler::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1099 · function

```
void boost::geometry::detail::relate::static_mask_handler::set()
```

AST · строки 1099–1102

```
1101 Вызывает base_type::template set<F1, F2, V>()
```

<a id="sym-1652142"></a>

## boost::geometry::detail::relate::static_mask_handler::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1105 · function

```
char boost::geometry::detail::relate::static_mask_handler::get() const
```

AST · строки 1105–1108

```
1107 Возвращает base_type::template get<F1, F2>()
```

<a id="sym-1652143"></a>

## boost::geometry::detail::relate::static_mask_handler::update_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1113 · function

```
void boost::geometry::detail::relate::static_mask_handler::update_dispatch(integral_constant<int,0>)
```

Выполняет присваивание interrupt из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1113–1116

```
1115 Записывает в interrupt значение true
```

<a id="sym-1652144"></a>

## boost::geometry::detail::relate::static_mask_handler::update_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1119 · function

```
void boost::geometry::detail::relate::static_mask_handler::update_dispatch(integral_constant<int,1>)
```

AST · строки 1119–1122

```
1121 Вызывает base_type::template update<F1, F2, V>()
```

<a id="sym-1652145"></a>

## boost::geometry::detail::relate::static_mask_handler::update_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1125 · function

```
void boost::geometry::detail::relate::static_mask_handler::update_dispatch(integral_constant<int,2>)
```

AST · строки 1125–1126

```
1126 Пустое тело функции.
```

<a id="sym-1652146"></a>

## boost::geometry::detail::relate::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1134 · function

```
void boost::geometry::detail::relate::update(Result & res)
```

AST · строки 1134–1137

```
1136 Вызывает res.template update<F1, F2, D>()
```

<a id="sym-1652147"></a>

## boost::geometry::detail::relate::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1144 · function

```
void boost::geometry::detail::relate::update(Result & res)
```

AST · строки 1144–1147

```
1146 Вызывает res.template update<F1, F2, D>()
```

<a id="sym-1652148"></a>

## boost::geometry::detail::relate::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1154 · function

```
void boost::geometry::detail::relate::update(Result & res)
```

AST · строки 1154–1157

```
1156 Вызывает res.template update<F2, F1, D>()
```

<a id="sym-1652149"></a>

## boost::geometry::detail::relate::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1162 · function

```
bool boost::geometry::detail::relate::may_update(Result const & res)
```

AST · строки 1162–1165

```
1164 Возвращает res.template may_update<F1, F2, D>()
```

<a id="sym-1652150"></a>

## boost::geometry::detail::relate::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1172 · function

```
bool boost::geometry::detail::relate::may_update(Result const & res)
```

AST · строки 1172–1175

```
1174 Возвращает res.template may_update<F1, F2, D>()
```

<a id="sym-1652151"></a>

## boost::geometry::detail::relate::may_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/result.hpp, строка 1182 · function

```
bool boost::geometry::detail::relate::may_update(Result const & res)
```

AST · строки 1182–1185

```
1184 Возвращает res.template may_update<F2, F1, D>()
```

<a id="sym-1652152"></a>

## boost::geometry::detail::relate::topology_check::topology_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 63 · function

```
boost::geometry::detail::relate::topology_check::topology_check(Linestring const & ls,Strategy const & strategy)
```

AST · строки 63–67

```
64 Инициализирует — : m_ls(ls) , m_strategy(strategy) , m_is_initialized(false)
67 Пустое тело функции.
```

<a id="sym-1652153"></a>

## boost::geometry::detail::relate::topology_check::has_interior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 69 · function

```
bool boost::geometry::detail::relate::topology_check::has_interior() const
```

AST · строки 69–73

```
71 Вызывает init()
72 Возвращает m_has_interior
```

<a id="sym-1652154"></a>

## boost::geometry::detail::relate::topology_check::has_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 75 · function

```
bool boost::geometry::detail::relate::topology_check::has_boundary() const
```

AST · строки 75–79

```
77 Вызывает init()
78 Возвращает m_has_boundary
```

<a id="sym-1652155"></a>

## boost::geometry::detail::relate::topology_check::for_each_boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 91 · function

```
void boost::geometry::detail::relate::topology_check::for_each_boundary_point(Visitor & visitor) const
```

AST · строки 91–99

```
93 Вызывает init()
94 Если (m_has_boundary)
96   Если (visitor.apply(range::front(m_ls), m_strategy))
97     Вызывает visitor.apply(range::back(m_ls), m_strategy)
```

<a id="sym-1652156"></a>

## boost::geometry::detail::relate::topology_check::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 102 · function

```
void boost::geometry::detail::relate::topology_check::init() const
```

AST · строки 102–116

```
104 Если (m_is_initialized)
105   Завершает вызов без значения
107 Объявляет — std::size_t count = boost::size(m_ls);
108 Записывает в m_has_interior значение count > 0
110 Записывает в m_has_boundary значение count > 1 && ! detail::equals::equals_point_point(range::front(m_ls), range::back(m_ls), m_strategy)
115 Записывает в m_is_initialized значение true
```

<a id="sym-1652157"></a>

## boost::geometry::detail::relate::topology_check::topology_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 133 · function

```
boost::geometry::detail::relate::topology_check::topology_check(MultiLinestring const & mls,Strategy const & strategy)
```

AST · строки 133–137

```
134 Инициализирует — : m_mls(mls) , m_strategy(strategy) , m_is_initialized(false)
137 Пустое тело функции.
```

<a id="sym-1652158"></a>

## boost::geometry::detail::relate::topology_check::has_interior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 139 · function

```
bool boost::geometry::detail::relate::topology_check::has_interior() const
```

AST · строки 139–143

```
141 Вызывает init()
142 Возвращает m_has_interior
```

<a id="sym-1652159"></a>

## boost::geometry::detail::relate::topology_check::has_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 145 · function

```
bool boost::geometry::detail::relate::topology_check::has_boundary() const
```

AST · строки 145–149

```
147 Вызывает init()
148 Возвращает m_has_boundary
```

<a id="sym-1652160"></a>

## boost::geometry::detail::relate::topology_check::check_boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 152 · function

```
bool boost::geometry::detail::relate::topology_check::check_boundary_point(Point const & point) const
```

AST · строки 152–162

```
154 Вызывает init()
156 Если (! m_has_boundary)
157   Возвращает false
159 Объявляет — std::size_t count = count_equal(m_endpoints.begin(), m_endpoints.end(), point);
161 Возвращает count % 2 != 0
```

<a id="sym-1652161"></a>

## boost::geometry::detail::relate::topology_check::for_each_boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 165 · function

```
void boost::geometry::detail::relate::topology_check::for_each_boundary_point(Visitor & visitor) const
```

AST · строки 165–172

```
167 Вызывает init()
168 Если (m_has_boundary)
170   Вызывает for_each_boundary_point(m_endpoints.begin(), m_endpoints.end(), visitor)
```

<a id="sym-1652162"></a>

## boost::geometry::detail::relate::topology_check::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 177 · function

```
void boost::geometry::detail::relate::topology_check::init() const
```

AST · строки 177–233

```
179 Если (m_is_initialized)
181   Завершает вызов без значения
184 Вызывает m_endpoints.reserve(boost::size(m_mls) * 2)
186 Записывает в m_has_interior значение false
188 Цикл — for (auto it = boost::begin(m_mls); it != boost::end(m_mls); ++it)
190   Объявляет — auto const& ls = *it;
192   Объявляет — std::size_t count = boost::size(ls);
194   Если (count > 0)
196     Записывает в m_has_interior значение true
199   Если (count > 1)
201     Объявляет — auto const& front_pt = range::front(ls);
202     Объявляет — auto const& back_pt = range::back(ls);
205     Если (! equals::equals_point_point(front_pt, back_pt, m_strategy))
212       Если (! geometry::has_nan_coordinate(front_pt))
214         Вызывает m_endpoints.push_back(front_pt)
216       Если (! geometry::has_nan_coordinate(back_pt))
218         Вызывает m_endpoints.push_back(back_pt)
224 Записывает в m_has_boundary значение false
226 Если (! m_endpoints.empty())
228   Вызывает std::sort(m_endpoints.begin(), m_endpoints.end(), less_type())
229   Записывает в m_has_boundary значение find_odd_count(m_endpoints.begin(), m_endpoints.end())
232 Записывает в m_is_initialized значение true
```

<a id="sym-1652163"></a>

## boost::geometry::detail::relate::topology_check::count_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 236 · function

```
std::size_t boost::geometry::detail::relate::topology_check::count_equal(It first,It last,Point const & point)
```

AST · строки 236–240

```
238 Объявляет — std::pair<It, It> rng = std::equal_range(first, last, point, less_type());
239 Возвращает (std::size_t)std::distance(rng.first, rng.second)
```

<a id="sym-1652164"></a>

## boost::geometry::detail::relate::topology_check::find_odd_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 243 · function

```
bool boost::geometry::detail::relate::topology_check::find_odd_count(It first,It last) const
```

AST · строки 243–248

```
245 Объявляет — interrupting_visitor visitor;
246 Вызывает for_each_boundary_point(first, last, visitor)
247 Возвращает visitor.found
```

<a id="sym-1652165"></a>

## boost::geometry::detail::relate::topology_check::interrupting_visitor::interrupting_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 253 · function

```
boost::geometry::detail::relate::topology_check::interrupting_visitor::interrupting_visitor()
```

AST · строки 253–253

```
253 Инициализирует — : found(false)
253 Пустое тело функции.
```

<a id="sym-1652166"></a>

## boost::geometry::detail::relate::topology_check::interrupting_visitor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 255 · function

```
bool boost::geometry::detail::relate::topology_check::interrupting_visitor::apply(Point const &,Strategy const &)
```

AST · строки 255–259

```
257 Записывает в found значение true
258 Возвращает false
```

<a id="sym-1652167"></a>

## boost::geometry::detail::relate::topology_check::for_each_boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 263 · function

```
void boost::geometry::detail::relate::topology_check::for_each_boundary_point(It first,It last,Visitor & visitor) const
```

AST · строки 263–298

```
265 Если ( first == last )
266   Завершает вызов без значения
268 Объявляет — std::size_t count = 1;
269 Объявляет — It prev = first;
270 Операция — ++first
271 Цикл — for ( ; first != last ; ++first, ++prev )
274   Если ( ! equals::equals_point_point(*first, *prev, m_strategy) )
277     Если ( count % 2 != 0 )
279       Если (! visitor.apply(*prev, m_strategy))
281         Завершает вызов без значения
285     Записывает в count значение 1
287   Иначе
289     Операция — ++count
294 Если ( count % 2 != 0 )
296   Вызывает visitor.apply(*prev, m_strategy)
```

<a id="sym-1652168"></a>

## boost::geometry::detail::relate::topology_check_areal::has_interior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 318 · function

```
bool boost::geometry::detail::relate::topology_check_areal::has_interior()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–318

```
318 Возвращает true
```

<a id="sym-1652169"></a>

## boost::geometry::detail::relate::topology_check_areal::has_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 319 · function

```
bool boost::geometry::detail::relate::topology_check_areal::has_boundary()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–319

```
319 Возвращает true
```

<a id="sym-1652170"></a>

## boost::geometry::detail::relate::topology_check::topology_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 326 · function

```
boost::geometry::detail::relate::topology_check::topology_check(Ring const &,Strategy const &)
```

AST · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-1652171"></a>

## boost::geometry::detail::relate::topology_check::topology_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 333 · function

```
boost::geometry::detail::relate::topology_check::topology_check(Polygon const &,Strategy const &)
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-1652172"></a>

## boost::geometry::detail::relate::topology_check::topology_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 340 · function

```
boost::geometry::detail::relate::topology_check::topology_check(MultiPolygon const &,Strategy const &)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1652173"></a>

## boost::geometry::detail::relate::topology_check::check_boundary_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/topology_check.hpp, строка 343 · function

```
bool boost::geometry::detail::relate::topology_check::check_boundary_point(Point const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 343–343

```
343 Возвращает true
```

<a id="sym-1652174"></a>

## boost::geometry::detail::relate::turns::get_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 79 · function

```
void boost::geometry::detail::relate::turns::get_turns::apply(Turns & turns,Geometry1 const & geometry1,Geometry2 const & geometry2,InterruptPolicy & interrupt_policy,Strategy const & strategy)
```

AST · строки 79–107

```
85 Объявляет — static const bool reverse1 = detail::overlay::do_reverse < geometry::point_order<Geometry1>::value >::value;
90 Объявляет — static const bool reverse2 = detail::overlay::do_reverse < geometry::point_order<Geometry2>::value >::value;
95 Вызывает dispatch::get_turns < geometry::tag_t<Geometry1>, geometry::tag_t<Geometry2>, Geometry1, Geometry2, reverse1, reverse2, GetTurnPolicy >::apply(0, geometry1, 1, geometry2, strategy, turns, interrupt_policy)
```

<a id="sym-1652175"></a>

## boost::geometry::detail::relate::turns::op_to_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 116 · function

```
int boost::geometry::detail::relate::turns::op_to_int::operator ()(Operation const & op) const
```

AST · строки 116–128

```
118 Выбор ветви — switch(op.operation)
120   Ветка detail::overlay::operation_none
120     Возвращает N
121   Ветка detail::overlay::operation_union
121     Возвращает U
122   Ветка detail::overlay::operation_intersection
122     Возвращает I
123   Ветка detail::overlay::operation_blocked
123     Возвращает B
124   Ветка detail::overlay::operation_continue
124     Возвращает C
125   Ветка detail::overlay::operation_opposite
125     Возвращает O
127 Возвращает -1
```

<a id="sym-1652176"></a>

## boost::geometry::detail::relate::turns::less_op_xxx_linear::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 135 · function

```
bool boost::geometry::detail::relate::turns::less_op_xxx_linear::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 135–139

```
137 Объявляет — static OpToInt op_to_int;
138 Возвращает op_to_int(left.operations[OpId]) < op_to_int(right.operations[OpId])
```

<a id="sym-1652177"></a>

## boost::geometry::detail::relate::turns::less_op_linear_areal_single::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 151 · function

```
bool boost::geometry::detail::relate::turns::less_op_linear_areal_single::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 151–174

```
153 Объявляет — static const std::size_t other_op_id = (OpId + 1) % 2;
154 Объявляет — static turns::op_to_int<0,2,3,1,4,0> op_to_int_xuic;
155 Объявляет — static turns::op_to_int<0,3,2,1,4,0> op_to_int_xiuc;
157 Объявляет — segment_identifier const& left_other_seg_id = left.operations[other_op_id].seg_id;
158 Объявляет — segment_identifier const& right_other_seg_id = right.operations[other_op_id].seg_id;
160 Операция — typedef typename Turn::turn_operation_type operation_type;
161 Объявляет — operation_type const& left_operation = left.operations[OpId];
162 Объявляет — operation_type const& right_operation = right.operations[OpId];
164 Если ( left_other_seg_id.ring_index == right_other_seg_id.ring_index )
166   Возвращает op_to_int_xuic(left_operation) < op_to_int_xuic(right_operation)
169 Иначе
171   Возвращает op_to_int_xiuc(left_operation) < op_to_int_xiuc(right_operation)
```

<a id="sym-1652178"></a>

## boost::geometry::detail::relate::turns::less_op_areal_areal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 186 · function

```
bool boost::geometry::detail::relate::turns::less_op_areal_areal::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 186–229

```
188 Объявляет — static const std::size_t other_op_id = (OpId + 1) % 2;
189 Объявляет — static op_to_int<0, 1, 2, 3, 4, 0> op_to_int_uixc;
190 Объявляет — static op_to_int<0, 2, 1, 3, 4, 0> op_to_int_iuxc;
192 Объявляет — segment_identifier const& left_other_seg_id = left.operations[other_op_id].seg_id;
193 Объявляет — segment_identifier const& right_other_seg_id = right.operations[other_op_id].seg_id;
195 Операция — typedef typename Turn::turn_operation_type operation_type;
196 Объявляет — operation_type const& left_operation = left.operations[OpId];
197 Объявляет — operation_type const& right_operation = right.operations[OpId];
199 Если ( left_other_seg_id.multi_index == right_other_seg_id.multi_index )
201   Если ( left_other_seg_id.ring_index == right_other_seg_id.ring_index )
203     Возвращает op_to_int_uixc(left_operation) < op_to_int_uixc(right_operation)
205   Иначе
207     Если ( left_other_seg_id.ring_index == -1 )
209       Если ( left_operation.operation == overlay::operation_union )
210         Возвращает false
211       Иначе
211         Если ( left_operation.operation == overlay::operation_intersection )
212           Возвращает true
214     Иначе
214       Если ( right_other_seg_id.ring_index == -1 )
216         Если ( right_operation.operation == overlay::operation_union )
217           Возвращает true
218         Иначе
218           Если ( right_operation.operation == overlay::operation_intersection )
219             Возвращает false
222     Возвращает op_to_int_iuxc(left_operation) < op_to_int_iuxc(right_operation)
225 Иначе
227   Возвращает op_to_int_uixc(left_operation) < op_to_int_uixc(right_operation)
```

<a id="sym-1652179"></a>

## boost::geometry::detail::relate::turns::less_other_multi_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 238 · function

```
bool boost::geometry::detail::relate::turns::less_other_multi_index::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 238–242

```
240 Возвращает left.operations[other_op_id].seg_id.multi_index < right.operations[other_op_id].seg_id.multi_index
```

<a id="sym-1652180"></a>

## boost::geometry::detail::relate::turns::less::use_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 253 · function

```
bool boost::geometry::detail::relate::turns::less::use_fraction(Turn const & left,Turn const & right)
```

AST · строки 253–270

```
255 Операция — using eq_pp_strategy_type = decltype(std::declval<Strategy>().relate( detail::dummy_point(), detail::dummy_point()));
258 Объявляет — static LessOp less_op;
262 Возвращает geometry::math::equals(left.operations[OpId].fraction, right.operations[OpId].fraction) && eq_pp_strategy_type::apply(left.point, right.point) ? less_op(left, right) : (left.operations[OpId].fraction < right.operations[OpId].fraction)
```

<a id="sym-1652181"></a>

## boost::geometry::detail::relate::turns::less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relate/turns.hpp, строка 273 · function

```
bool boost::geometry::detail::relate::turns::less::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 273–279

```
275 Объявляет — segment_identifier const& sl = left.operations[OpId].seg_id;
276 Объявляет — segment_identifier const& sr = right.operations[OpId].seg_id;
278 Возвращает sl < sr || ( sl == sr && use_fraction(left, right) )
```

<a id="sym-1652182"></a>

## boost::geometry::resolve_dynamic::relation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 50 · function

```
Matrix boost::geometry::resolve_dynamic::relation::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 50–71

```
54 Вызывает concepts::check<Geometry1 const>()
55 Вызывает concepts::check<Geometry2 const>()
56 Вызывает assert_dimension_equal<Geometry1, Geometry2>()
58 Объявляет — typename detail::relate::result_handler_type < Geometry1, Geometry2, Matrix >::type handler;
65 Вызывает resolve_strategy::relate < Strategy >::apply(geometry1, geometry2, handler, strategy)
70 Возвращает handler.result()
```

<a id="sym-1652183"></a>

## boost::geometry::resolve_dynamic::relation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 78 · function

```
Matrix boost::geometry::resolve_dynamic::relation::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 78–92

```
82 Объявляет — Matrix result;
83 Вызывает traits::visit<Geometry1>::apply([&](auto const& g1) { result = relation < util::remove_cref_t<decltype(g1)>, Geometry2 >::template apply<Matrix>(g1, geometry2, strategy); }, geometry1)
91 Возвращает result
```

<a id="sym-1652184"></a>

## boost::geometry::resolve_dynamic::relation::apply::__anoneef663440102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 84 · function

```
boost::geometry::resolve_dynamic::relation::apply::__anoneef663440102(auto const& g1)
```

Лямбда AST · строки 84–90

```
83 Захват лямбды — [&]
85 Записывает в result значение relation < util::remove_cref_t<decltype(g1)>, Geometry2 >::template apply<Matrix>(g1, geometry2, strategy)
```

<a id="sym-1652185"></a>

## boost::geometry::resolve_dynamic::relation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 99 · function

```
Matrix boost::geometry::resolve_dynamic::relation::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 99–113

```
103 Объявляет — Matrix result;
104 Вызывает traits::visit<Geometry2>::apply([&](auto const& g2) { result = relation < Geometry1, util::remove_cref_t<decltype(g2)> >::template apply<Matrix>(geometry1, g2, strategy); }, geometry2)
112 Возвращает result
```

<a id="sym-1652186"></a>

## boost::geometry::resolve_dynamic::relation::apply::__anoneef663440202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 105 · function

```
boost::geometry::resolve_dynamic::relation::apply::__anoneef663440202(auto const& g2)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [&]
106 Записывает в result значение relation < Geometry1, util::remove_cref_t<decltype(g2)> >::template apply<Matrix>(geometry1, g2, strategy)
```

<a id="sym-1652187"></a>

## boost::geometry::resolve_dynamic::relation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 120 · function

```
Matrix boost::geometry::resolve_dynamic::relation::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 120–134

```
124 Объявляет — Matrix result;
125 Вызывает traits::visit<Geometry1, Geometry2>::apply([&](auto const& g1, auto const& g2) { result = relation < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::template apply<Matrix>(g1, g2, strategy); }, geometry1, geometry2)
133 Возвращает result
```

<a id="sym-1652188"></a>

## boost::geometry::resolve_dynamic::relation::apply::__anoneef663440302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 126 · function

```
boost::geometry::resolve_dynamic::relation::apply::__anoneef663440302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [&]
127 Записывает в result значение relation < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::template apply<Matrix>(g1, g2, strategy)
```

<a id="sym-1652189"></a>

## boost::geometry::relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 155 · function

```
de9im::matrix boost::geometry::relation(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 155–164

```
159 Возвращает resolve_dynamic::relation < Geometry1, Geometry2 >::template apply<de9im::matrix>(geometry1, geometry2, strategy)
```

<a id="sym-1652190"></a>

## boost::geometry::relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/relation/interface.hpp, строка 179 · function

```
de9im::matrix boost::geometry::relation(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 179–187

```
182 Возвращает resolve_dynamic::relation < Geometry1, Geometry2 >::template apply<de9im::matrix>(geometry1, geometry2, default_strategy())
```

<a id="sym-1652191"></a>

## boost::geometry::ring_identifier::ring_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 29 · function

```
boost::geometry::ring_identifier::ring_identifier()
```

AST · строки 29–33

```
30 Инициализирует — : source_index(-1) , multi_index(-1) , ring_index(-1)
33 Пустое тело функции.
```

<a id="sym-1652192"></a>

## boost::geometry::ring_identifier::ring_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 35 · function

```
boost::geometry::ring_identifier::ring_identifier(signed_size_type src,signed_size_type mul,signed_size_type rin)
```

AST · строки 35–41

```
38 Инициализирует — : source_index(src) , multi_index(mul) , ring_index(rin)
41 Пустое тело функции.
```

<a id="sym-1652193"></a>

## boost::geometry::ring_identifier::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 43 · function

```
bool boost::geometry::ring_identifier::operator <(ring_identifier const & other) const
```

AST · строки 43–49

```
45 Возвращает source_index != other.source_index ? source_index < other.source_index : multi_index !=other.multi_index ? multi_index < other.multi_index : ring_index < other.ring_index
```

<a id="sym-1652194"></a>

## boost::geometry::ring_identifier::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 51 · function

```
bool boost::geometry::ring_identifier::operator ==(ring_identifier const & other) const
```

AST · строки 51–57

```
53 Возвращает source_index == other.source_index && ring_index == other.ring_index && multi_index == other.multi_index
```

<a id="sym-1652195"></a>

## boost::geometry::ring_identifier::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 59 · function

```
bool boost::geometry::ring_identifier::operator !=(ring_identifier const & other) const
```

AST · строки 59–62

```
61 Возвращает ! operator==(other)
```

<a id="sym-1652196"></a>

## boost::geometry::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/ring_identifier.hpp, строка 65 · function

```
std::ostream & boost::geometry::operator <<(std::ostream & os,ring_identifier const & ring_id)
```

Границы Ctags · строки 65–72

```
67 Операция — os << "(s:" << ring_id.source_index
68 Если (ring_id.ring_index >= 0)
68   Операция — os << ", r:" << ring_id.ring_index
69 Если (ring_id.multi_index >= 0)
69   Операция — os << ", m:" << ring_id.multi_index
70 Операция — os << ")"
71 Возвращает os
```

<a id="sym-1652197"></a>

## boost::geometry::detail::section::full_section_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/range_by_section.hpp, строка 46 · function

```
Range const & boost::geometry::detail::section::full_section_range::apply(Range const & range,Section const &)
```

Границы Ctags · строки 46–49

```
48 Возвращает range
```

<a id="sym-1652198"></a>

## boost::geometry::detail::section::full_section_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/range_by_section.hpp, строка 56 · function

```
ring_return_type_t<Polygon const> boost::geometry::detail::section::full_section_polygon::apply(Polygon const & polygon,Section const & section)
```

AST · строки 56–62

```
58 Возвращает section.ring_id.ring_index < 0 ? geometry::exterior_ring(polygon) : range::at(geometry::interior_rings(polygon), static_cast<std::size_t>(section.ring_id.ring_index))
```

<a id="sym-1652199"></a>

## boost::geometry::detail::section::full_section_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/range_by_section.hpp, строка 74 · function

```
ring_return_type_t<MultiGeometry const> boost::geometry::detail::section::full_section_multi::apply(MultiGeometry const & multi,Section const & section)
```

AST · строки 74–86

```
77 Операция — using size_type = typename boost::range_size<MultiGeometry>::type;
79 Вызывает BOOST_GEOMETRY_ASSERT ( section.ring_id.multi_index >= 0 && size_type(section.ring_id.multi_index) < boost::size(multi) )
85 Возвращает Policy::apply(range::at(multi, size_type(section.ring_id.multi_index)), section)
```

<a id="sym-1652200"></a>

## boost::geometry::range_by_section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/range_by_section.hpp, строка 175 · function

```
ring_return_type_t<Geometry const> boost::geometry::range_by_section(Geometry const & geometry,Section const & section)
```

AST · строки 175–185

```
177 Вызывает concepts::check<Geometry const>()
179 Возвращает dispatch::range_by_section < tag_t<Geometry>, Geometry, Section >::apply(geometry, section)
```

<a id="sym-1652201"></a>

## boost::geometry::detail::section::get_section_box::get_section_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_box_policies.hpp, строка 32 · function

```
boost::geometry::detail::section::get_section_box::get_section_box(Strategy const & strategy)
```

AST · строки 32–34

```
33 Инициализирует — : m_strategy(strategy)
34 Пустое тело функции.
```

<a id="sym-1652202"></a>

## boost::geometry::detail::section::get_section_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_box_policies.hpp, строка 37 · function

```
void boost::geometry::detail::section::get_section_box::apply(Box & total,Section const & section) const
```

AST · строки 37–41

```
39 Вызывает assert_coordinate_type_equal(total, section.bounding_box)
40 Вызывает geometry::expand(total, section.bounding_box, m_strategy)
```

<a id="sym-1652203"></a>

## boost::geometry::detail::section::overlaps_section_box::overlaps_section_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_box_policies.hpp, строка 49 · function

```
boost::geometry::detail::section::overlaps_section_box::overlaps_section_box(Strategy const & strategy)
```

AST · строки 49–51

```
50 Инициализирует — : m_strategy(strategy)
51 Пустое тело функции.
```

<a id="sym-1652204"></a>

## boost::geometry::detail::section::overlaps_section_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_box_policies.hpp, строка 54 · function

```
bool boost::geometry::detail::section::overlaps_section_box::apply(Box const & box,Section const & section) const
```

AST · строки 54–59

```
56 Вызывает assert_coordinate_type_equal(box, section.bounding_box)
57 Возвращает ! detail::disjoint::disjoint_box_box(box, section.bounding_box, m_strategy)
```

<a id="sym-1652205"></a>

## boost::geometry::detail::section::preceding_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_functions.hpp, строка 45 · function

```
bool boost::geometry::detail::section::preceding_check::apply(int dir,Point const & point,Box const &,Box const & other_box)
```

AST · строки 45–49

```
47 Возвращает (dir == 1 && get<Dimension>(point) < get<min_corner, Dimension>(other_box)) || (dir == -1 && get<Dimension>(point) > get<max_corner, Dimension>(other_box))
```

<a id="sym-1652206"></a>

## boost::geometry::detail::section::preceding_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_functions.hpp, строка 56 · function

```
bool boost::geometry::detail::section::preceding_check::apply(int dir,Point const & point,Box const & point_box,Box const & other_box)
```

AST · строки 56–109

```
58 Операция — using calc_t = typename select_coordinate_type<Point, Box>::type;
59 Операция — using units_t = detail::coordinate_system_units_t<Point>;
61 Объявляет — calc_t const c0 = 0;
63 Объявляет — calc_t const value = get<0>(point);
64 Объявляет — calc_t const other_min = get<min_corner, 0>(other_box);
65 Объявляет — calc_t const other_max = get<max_corner, 0>(other_box);
67 Объявляет — bool const pt_covered = strategy::within::detail::covered_by_range < Point, 0, spherical_tag >::apply(value, other_min, other_max);
74 Если (pt_covered)
76   Возвращает false
79 Если (dir == 1)
81   Объявляет — calc_t const diff_min = math::longitude_distance_signed < units_t, calc_t >(other_min, value);
86   Объявляет — calc_t const diff_min_min = math::longitude_distance_signed < units_t, calc_t >(other_min, get<min_corner, 0>(point_box));
91   Возвращает diff_min < c0 && diff_min_min <= c0 && diff_min_min <= diff_min
93 Иначе
93   Если (dir == -1)
95     Объявляет — calc_t const diff_max = math::longitude_distance_signed < units_t, calc_t >(other_max, value);
100     Объявляет — calc_t const diff_max_max = math::longitude_distance_signed < units_t, calc_t >(other_max, get<max_corner, 0>(point_box));
105     Возвращает diff_max > c0 && diff_max_max >= c0 && diff_max <= diff_max_max
108 Возвращает false
```

<a id="sym-1652207"></a>

## boost::geometry::detail::section::preceding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_functions.hpp, строка 119 · function

```
bool boost::geometry::detail::section::preceding(int dir,Point const & point,Box const & point_box,Box const & other_box)
```

AST · строки 119–125

```
124 Возвращает preceding_check<Dimension, Box>::apply(dir, point, point_box, other_box)
```

<a id="sym-1652208"></a>

## boost::geometry::detail::section::exceeding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/section_functions.hpp, строка 133 · function

```
bool boost::geometry::detail::section::exceeding(int dir,Point const & point,Box const & point_box,Box const & other_box)
```

AST · строки 133–139

```
138 Возвращает preceding<Dimension>(-dir, point, point_box, other_box)
```

<a id="sym-1652209"></a>

## boost::geometry::section::section

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 105 · function

```
boost::geometry::section::section()
```

AST · строки 105–120

```
106 Инициализирует — : begin_index(-1) , end_index(-1) , count(0) , range_count(0) , duplicate(false) , non_duplicate_index(-1) , is_non_duplicate_first(false) , is_non_duplicate_last(false)
115 Вызывает assign_inverse(bounding_box)
116 Цикл — for (std::size_t i = 0; i < DimensionCount; i++)
118   Записывает в directions[i] значение 0
```

<a id="sym-1652210"></a>

## boost::geometry::detail::sectionalize::get_direction_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 159 · function

```
void boost::geometry::detail::sectionalize::get_direction_loop::apply(Segment const & seg,int directions[Count])
```

AST · строки 159–175

```
162 Объявляет — auto const& c0 = geometry::get<0, dimension::value>(seg);
163 Объявляет — auto const& c1 = geometry::get<1, dimension::value>(seg);
165 Записывает в directions[Index] значение c1 > c0 ? 1 : c1 < c0 ? -1 : 0
167 Вызывает get_direction_loop < Point, DimensionVector, Index + 1, Count, CastedCSTag >::apply(seg, directions)
```

<a id="sym-1652211"></a>

## boost::geometry::detail::sectionalize::get_direction_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 189 · function

```
void boost::geometry::detail::sectionalize::get_direction_loop::apply(Segment const & seg,int directions[Count])
```

AST · строки 189–212

```
192 Операция — using coordinate_type = coordinate_type_t<Segment>;
193 Операция — using units_t = detail::coordinate_system_units_t<Point>;
195 Объявляет — coordinate_type const diff = math::longitude_distance_signed < units_t, coordinate_type >(geometry::get<0, 0>(seg), geometry::get<1, 0>(seg));
201 Объявляет — coordinate_type zero = coordinate_type();
202 Записывает в directions[0] значение diff > zero ? 1 : diff < zero ? -1 : 0
204 Вызывает get_direction_loop < Point, DimensionVector, 1, Count, spherical_tag >::apply(seg, directions)
```

<a id="sym-1652212"></a>

## boost::geometry::detail::sectionalize::get_direction_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 225 · function

```
void boost::geometry::detail::sectionalize::get_direction_loop::apply(Segment const &,int[Count])
```

AST · строки 225–226

```
226 Пустое тело функции.
```

<a id="sym-1652213"></a>

## boost::geometry::detail::sectionalize::copy_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 234 · function

```
void boost::geometry::detail::sectionalize::copy_loop::apply(T const source[Count],T target[Count])
```

AST · строки 234–238

```
236 Записывает в target[Index] значение source[Index]
237 Вызывает copy_loop<T, Index + 1, Count>::apply(source, target)
```

<a id="sym-1652214"></a>

## boost::geometry::detail::sectionalize::copy_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 244 · function

```
void boost::geometry::detail::sectionalize::copy_loop::apply(T const[Count],T[Count])
```

AST · строки 244–245

```
245 Пустое тело функции.
```

<a id="sym-1652215"></a>

## boost::geometry::detail::sectionalize::compare_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 252 · function

```
bool boost::geometry::detail::sectionalize::compare_loop::apply(T const array1[Count],T const array2[Count])
```

AST · строки 252–260

```
254 Возвращает array1[Index] != array2[Index] ? false : compare_loop < T, Index + 1, Count >::apply(array1, array2)
```

<a id="sym-1652216"></a>

## boost::geometry::detail::sectionalize::compare_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 266 · function

```
bool boost::geometry::detail::sectionalize::compare_loop::apply(T const[Count],T const[Count])
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 266–270

```
269 Возвращает true
```

<a id="sym-1652217"></a>

## boost::geometry::detail::sectionalize::check_duplicate_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 278 · function

```
bool boost::geometry::detail::sectionalize::check_duplicate_loop::apply(Segment const & seg)
```

AST · строки 278–294

```
280 Если (! geometry::math::equals ( geometry::get<0, Dimension>(seg), geometry::get<1, Dimension>(seg) ) )
287   Возвращает false
290 Возвращает check_duplicate_loop < Dimension + 1, DimensionCount >::apply(seg)
```

<a id="sym-1652218"></a>

## boost::geometry::detail::sectionalize::check_duplicate_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 301 · function

```
bool boost::geometry::detail::sectionalize::check_duplicate_loop::apply(Segment const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–304

```
303 Возвращает true
```

<a id="sym-1652219"></a>

## boost::geometry::detail::sectionalize::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 311 · function

```
void boost::geometry::detail::sectionalize::assign_loop::apply(T dims[Count],T const value)
```

AST · строки 311–315

```
313 Записывает в dims[Index] значение value
314 Вызывает assign_loop<T, Index + 1, Count>::apply(dims, value)
```

<a id="sym-1652220"></a>

## boost::geometry::detail::sectionalize::assign_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 321 · function

```
void boost::geometry::detail::sectionalize::assign_loop::apply(T[Count],T const)
```

AST · строки 321–323

```
322 Пустое тело функции.
```

<a id="sym-1652221"></a>

## boost::geometry::detail::sectionalize::box_first_in_section::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 330 · function

```
void boost::geometry::detail::sectionalize::box_first_in_section::apply(Box & box,Point const & prev,Point const & curr,Strategy const & strategy)
```

AST · строки 330–335

```
333 Объявляет — geometry::model::referring_segment<Point const> seg(prev, curr);
334 Вызывает geometry::envelope(seg, box, strategy)
```

<a id="sym-1652222"></a>

## boost::geometry::detail::sectionalize::box_first_in_section::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 342 · function

```
void boost::geometry::detail::sectionalize::box_first_in_section::apply(Box & box,Point const & prev,Point const & curr,Strategy const & strategy)
```

AST · строки 342–347

```
345 Вызывает geometry::envelope(prev, box, strategy)
346 Вызывает geometry::expand(box, curr, strategy)
```

<a id="sym-1652223"></a>

## boost::geometry::detail::sectionalize::box_next_in_section::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 354 · function

```
void boost::geometry::detail::sectionalize::box_next_in_section::apply(Box & box,Point const & prev,Point const & curr,Strategy const & strategy)
```

AST · строки 354–359

```
357 Объявляет — geometry::model::referring_segment<Point const> seg(prev, curr);
358 Вызывает geometry::expand(box, seg, strategy)
```

<a id="sym-1652224"></a>

## boost::geometry::detail::sectionalize::box_next_in_section::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 366 · function

```
void boost::geometry::detail::sectionalize::box_next_in_section::apply(Box & box,Point const &,Point const & curr,Strategy const & strategy)
```

Передаёт управление geometry::expand с аргументами box, curr, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 366–370

```
369 Вызывает geometry::expand(box, curr, strategy)
```

<a id="sym-1652225"></a>

## boost::geometry::detail::sectionalize::sectionalize_part::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 386 · function

```
void boost::geometry::detail::sectionalize::sectionalize_part::apply(Sections & sections,Iterator begin,Iterator end,Strategy const & strategy,ring_identifier ring_id,std::size_t max_count)
```

AST · строки 386–533

```
392 Операция — using section_type = typename boost::range_value<Sections>::type;
393 Операция — using box_type = typename section_type::box_type;
394 Операция — using point_type = geometry::point_type_t<box_type>;
396 Вызывает BOOST_STATIC_ASSERT ( section_type::dimension_count == util::sequence_size<DimensionVector>::value )
402 Объявляет — std::size_t const count = std::distance(begin, end);
403 Если (count == 0)
405   Завершает вызов без значения
408 Объявляет — signed_size_type index = 0;
409 Объявляет — signed_size_type ndi = 0;
410 Объявляет — section_type section;
412 Объявляет — bool mark_first_non_duplicated = true;
413 Объявляет — std::size_t last_non_duplicate_index = sections.size();
415 Объявляет — Iterator it = begin;
416 Объявляет — point_type previous_point;
417 Вызывает geometry::detail::conversion::convert_point_to_point(*it, previous_point)
419 Цикл — for (Iterator previous = it++; it != end; ++previous, ++it, index++)
421   Объявляет — point_type current_point;
422   Вызывает geometry::detail::conversion::convert_point_to_point(*it, current_point)
423   Объявляет — model::referring_segment<point_type> segment(previous_point, current_point);
425   Объявляет — int direction_classes[dimension_count] = {0};
426   Вызывает get_direction_loop < point_type, DimensionVector, 0, dimension_count >::apply(segment, direction_classes)
433   Объявляет — bool duplicate = false;
435   Если (direction_classes[0] == 0)
440     Если (check_duplicate_loop < 0, geometry::dimension<point_type>::type::value >::apply(segment) )
446       Записывает в duplicate значение true
452       Вызывает assign_loop < int, 0, dimension_count >::apply(direction_classes, -99)
459   Если (section.count > 0 && (! compare_loop < int, 0, dimension_count >::apply(direction_classes, section.directions) || section.count > max_count) )
467     Если (! section.duplicate)
469       Записывает в last_non_duplicate_index значение sections.size()
472     Вызывает sections.push_back(section)
473     Записывает в section значение section_type()
476   Если (section.count == 0)
478     Записывает в section.begin_index значение index
479     Записывает в section.ring_id значение ring_id
480     Записывает в section.duplicate значение duplicate
481     Записывает в section.non_duplicate_index значение ndi
482     Записывает в section.range_count значение count
484     Если (mark_first_non_duplicated && ! duplicate)
486       Записывает в section.is_non_duplicate_first значение true
487       Записывает в mark_first_non_duplicated значение false
490     Вызывает copy_loop < int, 0, dimension_count >::apply(direction_classes, section.directions)
497     Вызывает box_first_in_section<cs_tag_t<point_type>> ::apply(section.bounding_box, previous_point, current_point, strategy)
500   Иначе
504     Вызывает box_next_in_section<cs_tag_t<point_type>> ::apply(section.bounding_box, previous_point, current_point, strategy)
508   Записывает в section.end_index значение index + 1
509   Операция — section.count++
510   Если (! duplicate)
512     Операция — ndi++
514   Записывает в previous_point значение current_point
518 Если (section.count > 0)
520   Если (! section.duplicate)
522     Записывает в last_non_duplicate_index значение sections.size()
525   Вызывает sections.push_back(section)
528 Если (last_non_duplicate_index < sections.size() && ! sections[last_non_duplicate_index].duplicate)
531   Записывает в sections[last_non_duplicate_index].is_non_duplicate_last значение true
```

<a id="sym-1652226"></a>

## boost::geometry::detail::sectionalize::sectionalize_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 551 · function

```
void boost::geometry::detail::sectionalize::sectionalize_range::apply(Range const & range,Sections & sections,Strategy const & strategy,ring_identifier ring_id,std::size_t max_count)
```

AST · строки 551–581

```
557 Объявляет — detail::closed_clockwise_view < Range const, Closure, Reverse ? counterclockwise : clockwise > const view(range);
564 Объявляет — std::size_t const n = boost::size(view);
565 Если (n == 0)
568   Завершает вызов без значения
571 Если (n == 1)
574   Завершает вызов без значения
577 Вызывает sectionalize_part<DimensionVector>::apply(sections, boost::begin(view), boost::end(view), strategy, ring_id, max_count)
```

<a id="sym-1652227"></a>

## boost::geometry::detail::sectionalize::sectionalize_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 597 · function

```
void boost::geometry::detail::sectionalize::sectionalize_polygon::apply(Polygon const & poly,Sections & sections,Strategy const & strategy,ring_identifier ring_id,std::size_t max_count)
```

AST · строки 597–620

```
603 Операция — using sectionalizer = sectionalize_range < closure<Polygon>::value, Reverse, DimensionVector >;
608 Записывает в ring_id.ring_index значение -1
609 Вызывает sectionalizer::apply(exterior_ring(poly), sections, strategy, ring_id, max_count)
612 Операция — ring_id.ring_index++
613 Объявляет — auto const& rings = interior_rings(poly);
614 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it, ++ring_id.ring_index)
617   Вызывает sectionalizer::apply(*it, sections, strategy, ring_id, max_count)
```

<a id="sym-1652228"></a>

## boost::geometry::detail::sectionalize::sectionalize_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 632 · function

```
void boost::geometry::detail::sectionalize::sectionalize_box::apply(Box const & box,Sections & sections,Strategy const & strategy,ring_identifier const & ring_id,std::size_t max_count)
```

AST · строки 632–666

```
637 Операция — using point_type = point_type_t<Box>;
639 Вызывает assert_dimension<Box, 2>()
649 Объявляет — point_type ll, lr, ul, ur;
650 Вызывает geometry::detail::assign_box_corners(box, ll, lr, ul, ur)
652 Объявляет — std::vector<point_type> points;
653 Вызывает points.push_back(ll)
654 Вызывает points.push_back(ul)
655 Вызывает points.push_back(ur)
656 Вызывает points.push_back(lr)
657 Вызывает points.push_back(ll)
661 Вызывает sectionalize_range < closed, false, DimensionVector >::apply(points, sections, strategy, ring_id, max_count)
```

<a id="sym-1652229"></a>

## boost::geometry::detail::sectionalize::sectionalize_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 678 · function

```
void boost::geometry::detail::sectionalize::sectionalize_multi::apply(MultiGeometry const & multi,Sections & sections,Strategy const & strategy,ring_identifier ring_id,std::size_t max_count)
```

AST · строки 678–691

```
684 Записывает в ring_id.multi_index значение 0
685 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it, ++ring_id.multi_index)
687   Вызывает Policy::apply(*it, sections, strategy, ring_id, max_count)
```

<a id="sym-1652230"></a>

## boost::geometry::detail::sectionalize::enlarge_sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 695 · function

```
void boost::geometry::detail::sectionalize::enlarge_sections(Sections & sections,Strategy const &)
```

AST · строки 695–724

```
714 Операция — using section_t = typename boost::range_value<Sections>::type;
715 Операция — using box_t = typename section_t::box_type;
716 Операция — using coor_t = geometry::coordinate_type_t<box_t>;
718 Объявляет — static auto const eps = math::scaled_epsilon<coor_t>(1000);
720 Перебор — for (auto& section : sections)
722   Вызывает expand_by_epsilon(section.bounding_box, eps)
```

<a id="sym-1652231"></a>

## boost::geometry::sectionalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 860 · function

```
void boost::geometry::sectionalize(Geometry const & geometry,Sections & sections,Strategy const & strategy,int source_index=0,std::size_t max_count=10)
```

AST · строки 860–884

```
866 Вызывает concepts::check<Geometry const>()
868 Вызывает sections.clear()
870 Объявляет — ring_identifier ring_id;
871 Записывает в ring_id.source_index значение source_index
873 Вызывает dispatch::sectionalize < tag_t<Geometry>, Geometry, Reverse, DimensionVector >::apply(geometry, sections, strategy, ring_id, max_count)
883 Вызывает detail::sectionalize::enlarge_sections(sections, strategy)
```

<a id="sym-1652232"></a>

## boost::geometry::sectionalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sections/sectionalize.hpp, строка 894 · function

```
void boost::geometry::sectionalize(Geometry const & geometry,Sections & sections,int source_index=0,std::size_t max_count=10)
```

AST · строки 894–912

```
899 Операция — using box_type = typename Sections::box_type;
900 Операция — using strategy_type = typename strategies::envelope::services::default_strategy < Geometry, box_type >::type;
906 Вызывает boost::geometry::sectionalize < Reverse, DimensionVector >(geometry, sections, strategy_type(), source_index, max_count)
```

<a id="sym-1652233"></a>

## boost::geometry::detail_dispatch::single_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/single_geometry.hpp, строка 40 · function

```
return_type boost::geometry::detail_dispatch::single_geometry::apply(Geometry & g,Id const &)
```

AST · строки 40–40

```
40 Возвращает g
```

<a id="sym-1652234"></a>

## boost::geometry::detail_dispatch::single_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/single_geometry.hpp, строка 50 · function

```
return_type boost::geometry::detail_dispatch::single_geometry::apply(Geometry & g,Id const & id)
```

AST · строки 50–55

```
52 Вызывает BOOST_GEOMETRY_ASSERT(id.multi_index >= 0)
53 Операция — typedef typename boost::range_size<Geometry>::type size_type;
54 Возвращает range::at(g, static_cast<size_type>(id.multi_index))
```

<a id="sym-1652235"></a>

## boost::geometry::detail::single_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/single_geometry.hpp, строка 73 · function

```
single_geometry_return_type<Geometry>::type boost::geometry::detail::single_geometry(Geometry & geometry,Id const & id)
```

AST · строки 73–76

```
75 Возвращает detail_dispatch::single_geometry<Geometry>::apply(geometry, id)
```

<a id="sym-1652236"></a>

## boost::geometry::detail::single_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/single_geometry.hpp, строка 81 · function

```
single_geometry_return_type<Geometry const>::type boost::geometry::detail::single_geometry(Geometry const & geometry,Id const & id)
```

AST · строки 81–84

```
83 Возвращает detail_dispatch::single_geometry<Geometry const>::apply(geometry, id)
```

<a id="sym-1652237"></a>

## boost::geometry::detail_dispatch::sub_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sub_range.hpp, строка 52 · function

```
return_type boost::geometry::detail_dispatch::sub_range::apply(Geometry & geometry,Id const &)
```

AST · строки 52–55

```
54 Возвращает geometry
```

<a id="sym-1652238"></a>

## boost::geometry::detail_dispatch::sub_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sub_range.hpp, строка 64 · function

```
return_type boost::geometry::detail_dispatch::sub_range::apply(Geometry & geometry,Id const & id)
```

AST · строки 64–79

```
66 Если ( id.ring_index < 0 )
68   Возвращает geometry::exterior_ring(geometry)
70 Иначе
72   Операция — using size_type = typename boost::range_size < typename geometry::interior_type<Geometry>::type >::type;
76   Объявляет — size_type const ri = static_cast<size_type>(id.ring_index);
77   Возвращает range::at(geometry::interior_rings(geometry), ri)
```

<a id="sym-1652239"></a>

## boost::geometry::detail_dispatch::sub_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sub_range.hpp, строка 99 · function

```
return_type boost::geometry::detail_dispatch::sub_range::apply(Geometry & geometry,Id const & id)
```

AST · строки 99–105

```
101 Вызывает BOOST_GEOMETRY_ASSERT(0 <= id.multi_index)
102 Операция — typedef typename boost::range_size<Geometry>::type size_type;
103 Объявляет — size_type const mi = static_cast<size_type>(id.multi_index);
104 Возвращает sub_sub_range::apply(range::at(geometry, mi), id)
```

<a id="sym-1652240"></a>

## boost::geometry::detail::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sub_range.hpp, строка 123 · function

```
sub_range_return_type<Geometry>::type boost::geometry::detail::sub_range(Geometry & geometry,Id const & id)
```

AST · строки 123–126

```
125 Возвращает detail_dispatch::sub_range<Geometry>::apply(geometry, id)
```

<a id="sym-1652241"></a>

## boost::geometry::detail::sub_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sub_range.hpp, строка 130 · function

```
sub_range_return_type<Geometry const>::type boost::geometry::detail::sub_range(Geometry const & geometry,Id const & id)
```

AST · строки 130–133

```
132 Возвращает detail_dispatch::sub_range<Geometry const>::apply(geometry, id)
```

<a id="sym-1652242"></a>

## boost::geometry::detail::sweep::no_interrupt_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sweep.hpp, строка 31 · function

```
bool boost::geometry::detail::sweep::no_interrupt_policy::apply(Event const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-1652243"></a>

## boost::geometry::sweep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sweep.hpp, строка 49 · function

```
void boost::geometry::sweep(Range const & range,PriorityQueue & queue,InitializationVisitor & initialization_visitor,EventVisitor & event_visitor,InterruptPolicy const & interrupt_policy)
```

AST · строки 49–69

```
54 Операция — typedef typename PriorityQueue::value_type event_type;
56 Вызывает initialization_visitor.apply(range, queue, event_visitor)
57 Цикл с условием — while (! queue.empty())
59   Объявляет — event_type event = queue.top();
60   Вызывает queue.pop()
61   Вызывает event_visitor.apply(event, queue)
62   Если (BOOST_GEOMETRY_CONDITION(interrupt_policy.enabled) && interrupt_policy.apply(event))
64     Выходит из ближайшего цикла или switch — break;
68 Вызывает boost::ignore_unused(interrupt_policy)
```

<a id="sym-1652244"></a>

## boost::geometry::sweep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/sweep.hpp, строка 79 · function

```
void boost::geometry::sweep(Range const & range,PriorityQueue & queue,InitializationVisitor & initialization_visitor,EventVisitor & event_visitor)
```

AST · строки 79–85

```
83 Вызывает sweep(range, queue, initialization_visitor, event_visitor, detail::sweep::no_interrupt_policy())
```

<a id="sym-1652245"></a>

## boost::geometry::detail::throw_on_empty_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/throw_on_empty_input.hpp, строка 49 · function

```
void boost::geometry::detail::throw_on_empty_input(Geometry const & geometry)
```

AST · строки 49–59

```
51 Ветка препроцессора — #if ! defined(BOOST_GEOMETRY_EMPTY_INPUT_NO_THROW)
52   Если (geometry::is_empty(geometry))
54     Вызывает BOOST_THROW_EXCEPTION(empty_input_exception())
56   Ветка препроцессора — #else
57     Вызывает boost::ignore_unused(geometry)
```

<a id="sym-1652246"></a>

## boost::geometry::detail::touches::box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 66 · function

```
bool boost::geometry::detail::touches::box_box_loop::apply(Box1 const & b1,Box2 const & b2,bool & touch)
```

AST · строки 66–94

```
68 Операция — using coordinate_type1 = coordinate_type_t<Box1>;
69 Операция — using coordinate_type2 = coordinate_type_t<Box2>;
71 Объявляет — coordinate_type1 const& min1 = get<min_corner, Dimension>(b1);
72 Объявляет — coordinate_type1 const& max1 = get<max_corner, Dimension>(b1);
73 Объявляет — coordinate_type2 const& min2 = get<min_corner, Dimension>(b2);
74 Объявляет — coordinate_type2 const& max2 = get<max_corner, Dimension>(b2);
79 Если (max1 < min2 || max2 < min1)
81   Возвращает false
84 Если (max1 == min2 || max2 == min1)
86   Записывает в touch значение true
89 Возвращает box_box_loop < Dimension + 1, DimensionCount >::apply(b1, b2, touch)
```

<a id="sym-1652247"></a>

## boost::geometry::detail::touches::box_box_loop::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 104 · function

```
bool boost::geometry::detail::touches::box_box_loop::apply(Box1 const &,Box2 const &,bool &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–107

```
106 Возвращает true
```

<a id="sym-1652248"></a>

## boost::geometry::detail::touches::box_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 113 · function

```
bool boost::geometry::detail::touches::box_box::apply(Box1 const & b1,Box2 const & b2,Strategy const &)
```

AST · строки 113–131

```
115 Вызывает BOOST_STATIC_ASSERT((std::is_same < geometry::coordinate_system_t<Box1>, geometry::coordinate_system_t<Box2> >::value ))
121 Вызывает assert_dimension_equal<Box1, Box2>()
123 Объявляет — bool touches = false;
124 Объявляет — bool ok = box_box_loop < 0, dimension<Box1>::type::value >::apply(b1, b2, touches);
130 Возвращает ok && touches
```

<a id="sym-1652249"></a>

## boost::geometry::detail::touches::areal_interrupt_policy::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 145 · function

```
bool boost::geometry::detail::touches::areal_interrupt_policy::result()
```

AST · строки 145–148

```
147 Возвращает found_touch && !found_not_touch
```

<a id="sym-1652250"></a>

## boost::geometry::detail::touches::areal_interrupt_policy::areal_interrupt_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 150 · function

```
boost::geometry::detail::touches::areal_interrupt_policy::areal_interrupt_policy()
```

AST · строки 150–152

```
151 Инициализирует — : found_touch(false), found_not_touch(false)
152 Пустое тело функции.
```

<a id="sym-1652251"></a>

## boost::geometry::detail::touches::areal_interrupt_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 155 · function

```
bool boost::geometry::detail::touches::areal_interrupt_policy::apply(Range const & range)
```

AST · строки 155–203

```
158 Если (found_not_touch)
160   Возвращает true
163 Цикл — for (auto it = boost::begin(range); it != boost::end(range); ++it)
165   Если (it->has(overlay::operation_intersection))
167     Записывает в found_not_touch значение true
168     Возвращает true
171   Выбор ветви — switch (it->method)
173     Ветка overlay::method_crosses
174       Записывает в found_not_touch значение true
175       Возвращает true
176     Ветка overlay::method_equal
179       Записывает в found_not_touch значение true
180       Возвращает true
181     Ветка overlay::method_touch
182     Ветка overlay::method_touch_interior
183     Ветка overlay::method_collinear
184       Если ( ok_for_touch(*it) )
186         Записывает в found_touch значение true
188       Иначе
190         Записывает в found_not_touch значение true
191         Возвращает true
193       Выходит из ближайшего цикла или switch — break;
194     Ветка overlay::method_start
195     Ветка overlay::method_none
196     Ветка overlay::method_disjoint
197     Ветка overlay::method_error
198       Выходит из ближайшего цикла или switch — break;
202 Возвращает false
```

<a id="sym-1652252"></a>

## boost::geometry::detail::touches::areal_interrupt_policy::ok_for_touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 206 · function

```
bool boost::geometry::detail::touches::areal_interrupt_policy::ok_for_touch(Turn const & turn)
```

AST · строки 206–212

```
208 Возвращает turn.both(overlay::operation_union) || turn.both(overlay::operation_blocked) || turn.combination(overlay::operation_union, overlay::operation_blocked)
```

<a id="sym-1652253"></a>

## boost::geometry::detail::touches::point_on_border_within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 216 · function

```
bool boost::geometry::detail::touches::point_on_border_within(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 216–224

```
220 Операция — using point_type = geometry::point_type_t<Geometry1>;
221 Объявляет — typename helper_geometry<point_type>::type pt;
222 Возвращает geometry::point_on_border(pt, geometry1) && geometry::within(pt, geometry2, strategy)
```

<a id="sym-1652254"></a>

## boost::geometry::detail::touches::rings_containing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 227 · function

```
bool boost::geometry::detail::touches::rings_containing(FirstGeometry const & geometry1,SecondGeometry const & geometry2,Strategy const & strategy)
```

AST · строки 227–235

```
231 Возвращает geometry::detail::any_range_of(geometry2, [&](auto const& range) { return point_on_border_within(range, geometry1, strategy); })
```

<a id="sym-1652255"></a>

## boost::geometry::detail::touches::rings_containing::__anon0c8c5e160102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 232 · function

```
boost::geometry::detail::touches::rings_containing::__anon0c8c5e160102(auto const& range)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [&]
233 Возвращает point_on_border_within(range, geometry1, strategy)
```

<a id="sym-1652256"></a>

## boost::geometry::detail::touches::areal_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 241 · function

```
bool boost::geometry::detail::touches::areal_areal::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 241–261

```
245 Операция — using point_type = geometry::point_type_t<Geometry1>;
246 Операция — using mutable_point_type = typename helper_geometry<point_type>::type;
247 Операция — using turn_info = detail::overlay::turn_info<mutable_point_type>;
249 Объявляет — std::deque<turn_info> turns;
250 Объявляет — detail::touches::areal_interrupt_policy policy;
251 Вызывает geometry::get_turns < detail::overlay::do_reverse<geometry::point_order<Geometry1>::value>::value, detail::overlay::do_reverse<geometry::point_order<Geometry2>::value>::value, detail::overlay::assign_null_policy >(geometry1, geometry2, strategy, turns, policy)
258 Возвращает policy.result() && ! geometry::detail::touches::rings_containing(geometry1, geometry2, strategy) && ! geometry::detail::touches::rings_containing(geometry2, geometry1, strategy)
```

<a id="sym-1652257"></a>

## boost::geometry::detail::touches::use_point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 269 · function

```
bool boost::geometry::detail::touches::use_point_in_geometry::apply(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 269–272

```
271 Возвращает detail::within::point_in_geometry(point, geometry, strategy) == 0
```

<a id="sym-1652258"></a>

## boost::geometry::detail::touches::gc_gc::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 280 · function

```
bool boost::geometry::detail::touches::gc_gc::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 280–299

```
283 Объявляет — int const dimension1 = detail::gc_topological_dimension(geometry1);
284 Объявляет — int const dimension2 = detail::gc_topological_dimension(geometry2);
286 Если (dimension1 == 0 && dimension2 == 0)
288   Возвращает false
290 Иначе
292   Возвращает detail::relate::relate_impl < detail::de9im::static_mask_touches_not_pp_type, Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652259"></a>

## boost::geometry::detail::touches::notgc_gc::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 305 · function

```
bool boost::geometry::detail::touches::notgc_gc::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 305–310

```
308 Операция — using gc1_view_t = detail::geometry_collection_view<Geometry1>;
309 Возвращает gc_gc::apply(gc1_view_t(geometry1), geometry2, strategy)
```

<a id="sym-1652260"></a>

## boost::geometry::detail::touches::gc_notgc::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 316 · function

```
bool boost::geometry::detail::touches::gc_notgc::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 316–321

```
319 Операция — using gc2_view_t = detail::geometry_collection_view<Geometry2>;
320 Возвращает gc_gc::apply(geometry1, gc2_view_t(geometry2), strategy)
```

<a id="sym-1652261"></a>

## boost::geometry::dispatch::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 337 · function

```
bool boost::geometry::dispatch::touches::apply(Geometry1 const &,Geometry2 const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 337–340

```
339 Возвращает false
```

<a id="sym-1652262"></a>

## boost::geometry::dispatch::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 347 · function

```
bool boost::geometry::dispatch::touches::apply(Geometry1 const &,Geometry2 const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–350

```
349 Возвращает false
```

<a id="sym-1652263"></a>

## boost::geometry::dispatch::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 357 · function

```
bool boost::geometry::dispatch::touches::apply(Geometry1 const &,Geometry2 const &,Strategy const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–360

```
359 Возвращает false
```

<a id="sym-1652264"></a>

## boost::geometry::resolve_dynamic::self_touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/implementation.hpp, строка 504 · function

```
bool boost::geometry::resolve_dynamic::self_touches::apply(Geometry const & geometry)
```

AST · строки 504–531

```
506 Вызывает concepts::check<Geometry const>()
508 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry, Geometry >::type;
512 Операция — using point_type = geometry::point_type_t<Geometry>;
513 Операция — using turn_info = detail::overlay::turn_info<point_type>;
515 Операция — using policy_type = detail::overlay::get_turn_info < detail::overlay::assign_null_policy >;
520 Объявляет — std::deque<turn_info> turns;
521 Объявляет — detail::touches::areal_interrupt_policy policy;
522 Объявляет — strategy_type strategy;
524 Вызывает detail::self_get_turn_points::get_turns < false, policy_type >::apply(geometry, strategy, turns, policy, 0, true)
530 Возвращает policy.result()
```

<a id="sym-1652265"></a>

## boost::geometry::dispatch::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 73 · function

```
bool boost::geometry::dispatch::touches::apply(Geometry1 const & g1,Geometry2 const & g2,Strategy const & strategy)
```

AST · строки 73–76

```
75 Возвращает touches<Geometry2, Geometry1>::apply(g2, g1, strategy)
```

<a id="sym-1652266"></a>

## boost::geometry::resolve_strategy::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 94 · function

```
bool boost::geometry::resolve_strategy::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 94–102

```
98 Возвращает dispatch::touches < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652267"></a>

## boost::geometry::resolve_strategy::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 109 · function

```
bool boost::geometry::resolve_strategy::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 109–120

```
113 Объявляет — using strategies::relate::services::strategy_converter;
115 Возвращает dispatch::touches < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652268"></a>

## boost::geometry::resolve_strategy::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 127 · function

```
bool boost::geometry::resolve_strategy::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,default_strategy)
```

AST · строки 127–141

```
131 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
137 Возвращает dispatch::touches < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_type())
```

<a id="sym-1652269"></a>

## boost::geometry::resolve_dynamic::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 158 · function

```
bool boost::geometry::resolve_dynamic::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 158–168

```
161 Вызывает concepts::check<Geometry1 const>()
162 Вызывает concepts::check<Geometry2 const>()
164 Возвращает resolve_strategy::touches < Strategy >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652270"></a>

## boost::geometry::resolve_dynamic::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 175 · function

```
bool boost::geometry::resolve_dynamic::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 175–188

```
178 Объявляет — bool result = false;
179 Вызывает traits::visit<Geometry1>::apply([&](auto const& g1) { result = touches < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, strategy); }, geometry1)
187 Возвращает result
```

<a id="sym-1652271"></a>

## boost::geometry::resolve_dynamic::touches::apply::__anon012bef210102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 180 · function

```
boost::geometry::resolve_dynamic::touches::apply::__anon012bef210102(auto const& g1)
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [&]
181 Записывает в result значение touches < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, strategy)
```

<a id="sym-1652272"></a>

## boost::geometry::resolve_dynamic::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 195 · function

```
bool boost::geometry::resolve_dynamic::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 195–208

```
198 Объявляет — bool result = false;
199 Вызывает traits::visit<Geometry2>::apply([&](auto const& g2) { result = touches < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, strategy); }, geometry2)
207 Возвращает result
```

<a id="sym-1652273"></a>

## boost::geometry::resolve_dynamic::touches::apply::__anon012bef210202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 200 · function

```
boost::geometry::resolve_dynamic::touches::apply::__anon012bef210202(auto const& g2)
```

Лямбда AST · строки 200–206

```
199 Захват лямбды — [&]
201 Записывает в result значение touches < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, strategy)
```

<a id="sym-1652274"></a>

## boost::geometry::resolve_dynamic::touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 215 · function

```
bool boost::geometry::resolve_dynamic::touches::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 215–228

```
218 Объявляет — bool result = false;
219 Вызывает traits::visit<Geometry1, Geometry2>::apply([&](auto const& g1, auto const& g2) { result = touches < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, strategy); }, geometry1, geometry2)
227 Возвращает result
```

<a id="sym-1652275"></a>

## boost::geometry::resolve_dynamic::touches::apply::__anon012bef210302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 220 · function

```
boost::geometry::resolve_dynamic::touches::apply::__anon012bef210302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [&]
221 Записывает в result значение touches < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, strategy)
```

<a id="sym-1652276"></a>

## boost::geometry::resolve_dynamic::self_touches::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 237 · function

```
bool boost::geometry::resolve_dynamic::self_touches::apply(Geometry const & geometry)
```

AST · строки 237–248

```
239 Объявляет — bool result = false;
240 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = self_touches < util::remove_cref_t<decltype(g)> >::apply(g); }, geometry)
247 Возвращает result
```

<a id="sym-1652277"></a>

## boost::geometry::resolve_dynamic::self_touches::apply::__anon012bef210402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 241 · function

```
boost::geometry::resolve_dynamic::self_touches::apply::__anon012bef210402(auto const& g)
```

Лямбда AST · строки 241–246

```
240 Захват лямбды — [&]
242 Записывает в result значение self_touches < util::remove_cref_t<decltype(g)> >::apply(g)
```

<a id="sym-1652278"></a>

## boost::geometry::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 273 · function

```
bool boost::geometry::touches(Geometry const & geometry)
```

AST · строки 273–276

```
275 Возвращает resolve_dynamic::self_touches<Geometry>::apply(geometry)
```

<a id="sym-1652279"></a>

## boost::geometry::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 297 · function

```
bool boost::geometry::touches(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 297–303

```
299 Возвращает resolve_dynamic::touches < Geometry1, Geometry2 >::apply(geometry1, geometry2, default_strategy())
```

<a id="sym-1652280"></a>

## boost::geometry::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/touches/interface.hpp, строка 320 · function

```
bool boost::geometry::touches(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 320–328

```
324 Возвращает resolve_dynamic::touches < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652281"></a>

## boost::geometry::detail::tupled_output_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 162 · function

```
geometry::tuples::element<tupled_output_find_index<Output,Tag>::value,Output>::type & boost::geometry::detail::tupled_output_get(Output & output)
```

AST · строки 162–165

```
164 Возвращает geometry::tuples::get<tupled_output_find_index<Output, Tag>::value>(output)
```

<a id="sym-1652282"></a>

## boost::geometry::detail::tupled_back_inserters_st::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 239 · function

```
type boost::geometry::detail::tupled_back_inserters_st::apply(std::tuple<Ts...> & tup)
```

AST · строки 239–242

```
241 Возвращает type(geometry::range::back_inserter(std::get<Is>(tup))...)
```

<a id="sym-1652283"></a>

## boost::geometry::detail::tupled_back_inserters::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 263 · function

```
type boost::geometry::detail::tupled_back_inserters::apply(std::pair<F,S> & p)
```

AST · строки 263–267

```
265 Возвращает type(geometry::range::back_inserter(p.first), geometry::range::back_inserter(p.second))
```

<a id="sym-1652284"></a>

## boost::geometry::detail::tupled_back_inserters_bt::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 284 · function

```
type boost::geometry::detail::tupled_back_inserters_bt::apply(Tuple & tup)
```

AST · строки 284–288

```
286 Возвращает type(geometry::range::back_inserter(boost::get<I>(tup)), tupled_back_inserters_bt<Tuple, I+1, N>::apply(tup))
```

<a id="sym-1652285"></a>

## boost::geometry::detail::tupled_back_inserters_bt::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 296 · function

```
type boost::geometry::detail::tupled_back_inserters_bt::apply(Tuple const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает type()
```

<a id="sym-1652286"></a>

## boost::geometry::detail::output_geometry_back_inserter_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 337 · function

```
type boost::geometry::detail::output_geometry_back_inserter_::apply(GeometryOut & out)
```

Возвращает результат geometry::range::back_inserter с аргументами out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает geometry::range::back_inserter(out)
```

<a id="sym-1652287"></a>

## boost::geometry::detail::output_geometry_back_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 350 · function

```
output_geometry_back_inserter_<GeometryOut>::type boost::geometry::detail::output_geometry_back_inserter(GeometryOut & out)
```

AST · строки 350–353

```
352 Возвращает output_geometry_back_inserter_<GeometryOut>::apply(out)
```

<a id="sym-1652288"></a>

## boost::geometry::detail::output_geometry_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 393 · function

```
geometry::tuples::element<index,Tuple>::type & boost::geometry::detail::output_geometry_access::get(Tuple & tup)
```

AST · строки 393–396

```
395 Возвращает geometry::tuples::get<index>(tup)
```

<a id="sym-1652289"></a>

## boost::geometry::detail::output_geometry_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 405 · function

```
T & boost::geometry::detail::output_geometry_access::get(T & v)
```

Границы Ctags · строки 405–408

```
407 Возвращает v
```

<a id="sym-1652290"></a>

## boost::geometry::detail::output_geometry_concept_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 415 · function

```
void boost::geometry::detail::output_geometry_concept_check::apply()
```

AST · строки 415–418

```
417 Вызывает concepts::check<Geometry>()
```

<a id="sym-1652291"></a>

## boost::geometry::detail::output_geometry_concept_check::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 424 · function

```
void boost::geometry::detail::output_geometry_concept_check::apply()
```

AST · строки 424–428

```
426 Вызывает concepts::check<First>()
427 Вызывает concepts::check<Second>()
```

<a id="sym-1652292"></a>

## boost::geometry::detail::output_geometry_concept_check_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 436 · function

```
void boost::geometry::detail::output_geometry_concept_check_t::apply()
```

AST · строки 436–440

```
438 Вызывает concepts::check<typename geometry::tuples::element<I, Tuple>::type>()
439 Вызывает output_geometry_concept_check_t<Tuple, I + 1, N>::apply()
```

<a id="sym-1652293"></a>

## boost::geometry::detail::output_geometry_concept_check_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 446 · function

```
void boost::geometry::detail::output_geometry_concept_check_t::apply()
```

AST · строки 446–447

```
447 Пустое тело функции.
```

<a id="sym-1652294"></a>

## boost::geometry::detail::convert_to_output::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 550 · function

```
OutputIterator boost::geometry::detail::convert_to_output::apply(Geometry const & geometry,OutputIterator oit)
```

AST · строки 550–557

```
553 Объявляет — SingleOut single_out;
554 Вызывает geometry::convert(geometry, single_out)
555 Записывает в *oit++ значение single_out
556 Возвращает oit
```

<a id="sym-1652295"></a>

## boost::geometry::detail::convert_to_output::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/tupled_output.hpp, строка 568 · function

```
OutputIterator boost::geometry::detail::convert_to_output::apply(Geometry const & geometry,OutputIterator oit)
```

AST · строки 568–578

```
571 Цикл — for (auto it = boost::begin(geometry); it != boost::end(geometry); ++it)
573   Объявляет — SingleOut single_out;
574   Вызывает geometry::convert(*it, single_out)
575   Записывает в *oit++ значение single_out
577 Возвращает oit
```

<a id="sym-1652296"></a>

## boost::geometry::detail::turns::less_seg_fraction_other_op::order_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/compare_turns.hpp, строка 43 · function

```
int boost::geometry::detail::turns::less_seg_fraction_other_op::order_op(Op const & op)
```

AST · строки 43–55

```
45 Выбор ветви — switch (op.operation)
47   Ветка detail::overlay::operation_none
47     Возвращает N
48   Ветка detail::overlay::operation_union
48     Возвращает U
49   Ветка detail::overlay::operation_intersection
49     Возвращает I
50   Ветка detail::overlay::operation_blocked
50     Возвращает B
51   Ветка detail::overlay::operation_continue
51     Возвращает C
52   Ветка detail::overlay::operation_opposite
52     Возвращает O
54 Возвращает -1
```

<a id="sym-1652297"></a>

## boost::geometry::detail::turns::less_seg_fraction_other_op::use_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/compare_turns.hpp, строка 58 · function

```
bool boost::geometry::detail::turns::less_seg_fraction_other_op::use_operation(Op const & left,Op const & right)
```

AST · строки 58–61

```
60 Возвращает order_op(left) < order_op(right)
```

<a id="sym-1652298"></a>

## boost::geometry::detail::turns::less_seg_fraction_other_op::use_other_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/compare_turns.hpp, строка 64 · function

```
bool boost::geometry::detail::turns::less_seg_fraction_other_op::use_other_id(Turn const & left,Turn const & right)
```

AST · строки 64–83

```
66 Объявляет — segment_identifier const& left_other_seg_id = left.operations[other_op_id].seg_id;
67 Объявляет — segment_identifier const& right_other_seg_id = right.operations[other_op_id].seg_id;
69 Если ( left_other_seg_id.multi_index != right_other_seg_id.multi_index )
71   Возвращает left_other_seg_id.multi_index < right_other_seg_id.multi_index
73 Если ( left_other_seg_id.ring_index != right_other_seg_id.ring_index )
75   Возвращает left_other_seg_id.ring_index != right_other_seg_id.ring_index
77 Если ( left_other_seg_id.segment_index != right_other_seg_id.segment_index )
79   Возвращает IdLess()(left_other_seg_id.segment_index, right_other_seg_id.segment_index)
82 Возвращает use_operation(left.operations[OpId], right.operations[OpId])
```

<a id="sym-1652299"></a>

## boost::geometry::detail::turns::less_seg_fraction_other_op::use_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/compare_turns.hpp, строка 86 · function

```
bool boost::geometry::detail::turns::less_seg_fraction_other_op::use_fraction(Turn const & left,Turn const & right)
```

AST · строки 86–96

```
88 Возвращает geometry::math::equals(left.operations[OpId].fraction, right.operations[OpId].fraction) ? use_other_id(left, right) : (left.operations[OpId].fraction < right.operations[OpId].fraction)
```

<a id="sym-1652300"></a>

## boost::geometry::detail::turns::less_seg_fraction_other_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/compare_turns.hpp, строка 99 · function

```
bool boost::geometry::detail::turns::less_seg_fraction_other_op::operator ()(Turn const & left,Turn const & right) const
```

AST · строки 99–105

```
101 Объявляет — segment_identifier const& sl = left.operations[OpId].seg_id;
102 Объявляет — segment_identifier const& sr = right.operations[OpId].seg_id;
104 Возвращает sl < sr || ( sl == sr && use_fraction(left, right) )
```

<a id="sym-1652301"></a>

## boost::geometry::detail::turns::debug_turn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/debug_turn.hpp, строка 34 · function

```
void boost::geometry::detail::turns::debug_turn(Turn const & turn,Operation op,std::string const & header)
```

AST · строки 34–50

```
37 Операция — std::cout << header << " at " << op.seg_id << " meth: " << method_char(turn.method) << " op: " << operation_char(op.operation) << " of: " << operation_char(turn.operations[0].operation) << operation_char(turn.operations[1].operation) << " " << geometry::wkt(turn.point) << std::endl
46 Если (boost::contains(header, "Finished"))
48   Операция — std::cout << std::endl
```

<a id="sym-1652302"></a>

## boost::geometry::detail::turns::filter_continue_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/filter_continue_turns.hpp, строка 27 · function

```
void boost::geometry::detail::turns::filter_continue_turns::apply(Turns &)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1652303"></a>

## boost::geometry::detail::turns::filter_continue_turns::IsContinueTurn::is_continue_or_opposite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/filter_continue_turns.hpp, строка 39 · function

```
bool boost::geometry::detail::turns::filter_continue_turns::IsContinueTurn::is_continue_or_opposite(Operation const & operation) const
```

AST · строки 39–43

```
41 Возвращает operation == detail::overlay::operation_continue || operation == detail::overlay::operation_opposite
```

<a id="sym-1652304"></a>

## boost::geometry::detail::turns::filter_continue_turns::IsContinueTurn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/filter_continue_turns.hpp, строка 47 · function

```
bool boost::geometry::detail::turns::filter_continue_turns::IsContinueTurn::operator ()(Turn const & turn) const
```

AST · строки 47–57

```
49 Если ( turn.method != detail::overlay::method_collinear && turn.method != detail::overlay::method_equal )
52   Возвращает false
55 Возвращает is_continue_or_opposite(turn.operations[0].operation) && is_continue_or_opposite(turn.operations[1].operation)
```

<a id="sym-1652305"></a>

## boost::geometry::detail::turns::filter_continue_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/filter_continue_turns.hpp, строка 62 · function

```
void boost::geometry::detail::turns::filter_continue_turns::apply(Turns & turns)
```

AST · строки 62–68

```
64 Вызывает turns.erase( std::remove_if(turns.begin(), turns.end(), IsContinueTurn()), turns.end() )
```

<a id="sym-1652306"></a>

## boost::geometry::detail::turns::turn_printer::turn_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/print_turns.hpp, строка 33 · function

```
boost::geometry::detail::turns::turn_printer::turn_printer(std::ostream & os)
```

AST · строки 33–36

```
34 Инициализирует — : index(0) , out(os)
36 Пустое тело функции.
```

<a id="sym-1652307"></a>

## boost::geometry::detail::turns::turn_printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/print_turns.hpp, строка 39 · function

```
void boost::geometry::detail::turns::turn_printer::operator ()(Turn const & turn)
```

AST · строки 39–81

```
41 Операция — out << index << ": " << geometry::method_char(turn.method)
44 Если ( turn.discarded )
45   Операция — out << " (discarded)\n"
46 Иначе
46   Если ( turn.blocked() )
47     Операция — out << " (blocked)\n"
48   Иначе
49     Операция — out << '\n'
51 Объявляет — double fraction[2];
53 Записывает в fraction[0] значение turn.operations[0].fraction.numerator() / turn.operations[0].fraction.denominator()
56 Операция — out << geometry::operation_char(turn.operations[0].operation) <<": seg: " << turn.operations[0].seg_id.source_index << ", m: " << turn.operations[0].seg_id.multi_index << ", r: " << turn.operations[0].seg_id.ring_index << ", s: " << turn.operations[0].seg_id.segment_index
61 Операция — out << ", fr: " << fraction[0]
62 Операция — out << ", col?: " << turn.operations[0].is_collinear
63 Операция — out << ' ' << geometry::dsv(turn.point) << ' '
65 Операция — out << '\n'
67 Записывает в fraction[1] значение turn.operations[1].fraction.numerator() / turn.operations[1].fraction.denominator()
70 Операция — out << geometry::operation_char(turn.operations[1].operation) << ": seg: " << turn.operations[1].seg_id.source_index << ", m: " << turn.operations[1].seg_id.multi_index << ", r: " << turn.operations[1].seg_id.ring_index << ", s: " << turn.operations[1].seg_id.segment_index
75 Операция — out << ", fr: " << fraction[1]
76 Операция — out << ", col?: " << turn.operations[1].is_collinear
77 Операция — out << ' ' << geometry::dsv(turn.point) << ' '
79 Операция — ++index
80 Операция — out << std::endl
```

<a id="sym-1652308"></a>

## boost::geometry::detail::turns::print_turns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/print_turns.hpp, строка 88 · function

```
void boost::geometry::detail::turns::print_turns(Geometry1 const & g1,Geometry2 const & g2,Turns const & turns)
```

AST · строки 88–96

```
92 Операция — std::cout << geometry::wkt(g1) << std::endl
93 Операция — std::cout << geometry::wkt(g2) << std::endl
95 Вызывает std::for_each(boost::begin(turns), boost::end(turns), turn_printer(std::cout))
```

<a id="sym-1652309"></a>

## boost::geometry::detail::turns::remove_duplicate_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/remove_duplicate_turns.hpp, строка 28 · function

```
void boost::geometry::detail::turns::remove_duplicate_turns::apply(Turns const &,Strategy const &)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1652310"></a>

## boost::geometry::detail::turns::remove_duplicate_turns::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/remove_duplicate_turns.hpp, строка 37 · function

```
void boost::geometry::detail::turns::remove_duplicate_turns::apply(Turns & turns,Strategy const & strategy)
```

AST · строки 37–48

```
39 Вызывает turns.erase( std::unique(turns.begin(), turns.end(), [&](auto const& t1, auto const& t2) { return detail::equals::equals_point_point(t1.point, t2.point, strategy) && t1.operations[0].seg_id == t2.operations[0].seg_id && t1.operations[1].seg_id == t2.operations[1].seg_id; }), turns.end())
```

<a id="sym-1652311"></a>

## boost::geometry::detail::turns::remove_duplicate_turns::apply::__anonf185da140102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/turns/remove_duplicate_turns.hpp, строка 42 · function

```
boost::geometry::detail::turns::remove_duplicate_turns::apply::__anonf185da140102(auto const& t1, auto const& t2)
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [&]
43 Возвращает detail::equals::equals_point_point(t1.point, t2.point, strategy) && t1.operations[0].seg_id == t2.operations[0].seg_id && t1.operations[1].seg_id == t2.operations[1].seg_id
```

<a id="sym-1652312"></a>

## boost::geometry::dispatch::visit_one::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 37 · function

```
void boost::geometry::dispatch::visit_one::apply(F && f,G && g)
```

AST · строки 37–40

```
39 Вызывает f(std::forward<G>(g))
```

<a id="sym-1652313"></a>

## boost::geometry::dispatch::visit_one::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 55 · function

```
void boost::geometry::dispatch::visit_one::apply(F && function,Geom && geom)
```

AST · строки 55–61

```
57 Вызывает traits::visit < util::remove_cref_t<Geom> >::apply(std::forward<F>(function), std::forward<Geom>(geom))
```

<a id="sym-1652314"></a>

## boost::geometry::dispatch::visit_two::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 74 · function

```
void boost::geometry::dispatch::visit_two::apply(F && f,G1 && geom1,G2 && geom2)
```

AST · строки 74–77

```
76 Вызывает f(std::forward<G1>(geom1), std::forward<G2>(geom2))
```

<a id="sym-1652315"></a>

## boost::geometry::dispatch::visit_two::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 108 · function

```
void boost::geometry::dispatch::visit_two::apply(F && f,G1 && geom1,G2 && geom2)
```

AST · строки 108–114

```
110 Вызывает traits::visit<util::remove_cref_t<G1>>::apply([&](auto && g1) { f(std::forward<decltype(g1)>(g1), std::forward<G2>(geom2)); }, std::forward<G1>(geom1))
```

<a id="sym-1652316"></a>

## boost::geometry::dispatch::visit_two::apply::__anonfee068350102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 111 · function

```
boost::geometry::dispatch::visit_two::apply::__anonfee068350102(auto && g1)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&]
112 Вызывает f(std::forward<decltype(g1)>(g1), std::forward<G2>(geom2))
```

<a id="sym-1652317"></a>

## boost::geometry::dispatch::visit_two::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 121 · function

```
void boost::geometry::dispatch::visit_two::apply(F && f,G1 && geom1,G2 && geom2)
```

AST · строки 121–127

```
123 Вызывает traits::visit<util::remove_cref_t<G2>>::apply([&](auto && g2) { f(std::forward<G1>(geom1), std::forward<decltype(g2)>(g2)); }, std::forward<G2>(geom2))
```

<a id="sym-1652318"></a>

## boost::geometry::dispatch::visit_two::apply::__anonfee068350202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 124 · function

```
boost::geometry::dispatch::visit_two::apply::__anonfee068350202(auto && g2)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&]
125 Вызывает f(std::forward<G1>(geom1), std::forward<decltype(g2)>(g2))
```

<a id="sym-1652319"></a>

## boost::geometry::dispatch::visit_two::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 134 · function

```
void boost::geometry::dispatch::visit_two::apply(F && f,G1 && geom1,G2 && geom2)
```

AST · строки 134–143

```
136 Вызывает traits::visit < util::remove_cref_t<G1>, util::remove_cref_t<G2> >::apply([&](auto && g1, auto && g2) { f(std::forward<decltype(g1)>(g1), std::forward<decltype(g2)>(g2)); }, std::forward<G1>(geom1), std::forward<G2>(geom2))
```

<a id="sym-1652320"></a>

## boost::geometry::dispatch::visit_two::apply::__anonfee068350302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 140 · function

```
boost::geometry::dispatch::visit_two::apply::__anonfee068350302(auto && g1, auto && g2)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [&]
141 Вызывает f(std::forward<decltype(g1)>(g1), std::forward<decltype(g2)>(g2))
```

<a id="sym-1652321"></a>

## boost::geometry::dispatch::visit_breadth_first::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 151 · function

```
bool boost::geometry::dispatch::visit_breadth_first::apply(F f,G && g)
```

AST · строки 151–154

```
153 Возвращает f(std::forward<G>(g))
```

<a id="sym-1652322"></a>

## boost::geometry::dispatch::visit_breadth_first::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 169 · function

```
bool boost::geometry::dispatch::visit_breadth_first::apply(F function,Geom && geom)
```

AST · строки 169–181

```
171 Объявляет — bool result = true;
172 Вызывает traits::visit<util::remove_cref_t<Geom>>::apply([&](auto && g) { result = visit_breadth_first < std::remove_reference_t<decltype(g)> >::apply(function, std::forward<decltype(g)>(g)); }, std::forward<Geom>(geom))
180 Возвращает result
```

<a id="sym-1652323"></a>

## boost::geometry::dispatch::visit_breadth_first::apply::__anonfee068350402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 173 · function

```
boost::geometry::dispatch::visit_breadth_first::apply::__anonfee068350402(auto && g)
```

Лямбда AST · строки 173–179

```
172 Захват лямбды — [&]
174 Записывает в result значение visit_breadth_first < std::remove_reference_t<decltype(g)> >::apply(function, std::forward<decltype(g)>(g))
```

<a id="sym-1652324"></a>

## boost::geometry::detail::visit_breadth_first_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 196 · function

```
bool boost::geometry::detail::visit_breadth_first_impl::apply(F function,Geom && geom)
```

AST · строки 196–241

```
198 Операция — using iter_t = std::conditional_t < std::is_rvalue_reference<decltype(geom)>::value, std::move_iterator<typename boost::range_iterator<Geom>::type>, typename boost::range_iterator<Geom>::type >;
205 Объявляет — std::deque<iter_t> queue;
207 Объявляет — iter_t it = iter_t{ boost::begin(geom) };
208 Объявляет — iter_t end = iter_t{ boost::end(geom) };
209 Цикл — for(;;)
211   Цикл — for (; it != end; ++it)
213     Объявляет — bool result = true;
214     Вызывает traits::iter_visit<util::remove_cref_t<Geom>>::apply([&](auto && g) { result = visit_breadth_first_impl::visit_or_enqueue<PassIterator>( function, std::forward<decltype(g)>(g), queue, it); }, it)
220     Если (! result)
222       Возвращает false
226   Если (queue.empty())
228     Выходит из ближайшего цикла или switch — break;
233   Вызывает traits::iter_visit<util::remove_cref_t<Geom>>::apply([&](auto && g) { visit_breadth_first_impl::set_iterators(std::forward<decltype(g)>(g), it, end); }, queue.front())
237   Вызывает queue.pop_front()
240 Возвращает true
```

<a id="sym-1652325"></a>

## boost::geometry::detail::visit_breadth_first_impl::apply::__anonfee068350502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 215 · function

```
boost::geometry::detail::visit_breadth_first_impl::apply::__anonfee068350502(auto && g)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [&]
216 Записывает в result значение visit_breadth_first_impl::visit_or_enqueue<PassIterator>( function, std::forward<decltype(g)>(g), queue, it)
```

<a id="sym-1652326"></a>

## boost::geometry::detail::visit_breadth_first_impl::apply::__anonfee068350602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 234 · function

```
boost::geometry::detail::visit_breadth_first_impl::apply::__anonfee068350602(auto && g)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [&]
235 Вызывает visit_breadth_first_impl::set_iterators(std::forward<decltype(g)>(g), it, end)
```

<a id="sym-1652327"></a>

## boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 249 · function

```
bool boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue(F &,Geom &&,std::deque<Iterator> & queue,Iterator iter)
```

AST · строки 249–253

```
251 Вызывает queue.push_back(iter)
252 Возвращает true
```

<a id="sym-1652328"></a>

## boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 259 · function

```
bool boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue(F & f,Geom && g,std::deque<Iterator> &,Iterator)
```

AST · строки 259–262

```
261 Возвращает f(std::forward<Geom>(g))
```

<a id="sym-1652329"></a>

## boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 268 · function

```
bool boost::geometry::detail::visit_breadth_first_impl::visit_or_enqueue(F & f,Geom && g,std::deque<Iterator> &,Iterator iter)
```

AST · строки 268–271

```
270 Возвращает f(std::forward<Geom>(g), iter)
```

<a id="sym-1652330"></a>

## boost::geometry::detail::visit_breadth_first_impl::set_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 278 · function

```
void boost::geometry::detail::visit_breadth_first_impl::set_iterators(Geom && g,Iterator & first,Iterator & last)
```

AST · строки 278–282

```
280 Записывает в first значение Iterator{ boost::begin(g) }
281 Записывает в last значение Iterator{ boost::end(g) }
```

<a id="sym-1652331"></a>

## boost::geometry::detail::visit_breadth_first_impl::set_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 288 · function

```
void boost::geometry::detail::visit_breadth_first_impl::set_iterators(Geom &&,Iterator &,Iterator &)
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-1652332"></a>

## boost::geometry::detail::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 328 · function

```
void boost::geometry::detail::visit(UnaryFunction && function,Geometry && geometry)
```

AST · строки 328–334

```
330 Вызывает dispatch::visit_one < std::remove_reference_t<Geometry> >::apply(std::forward<UnaryFunction>(function), std::forward<Geometry>(geometry))
```

<a id="sym-1652333"></a>

## boost::geometry::detail::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 338 · function

```
void boost::geometry::detail::visit(UnaryFunction && function,Geometry1 && geometry1,Geometry2 && geometry2)
```

AST · строки 338–347

```
340 Вызывает dispatch::visit_two < std::remove_reference_t<Geometry1>, std::remove_reference_t<Geometry2> >::apply(std::forward<UnaryFunction>(function), std::forward<Geometry1>(geometry1), std::forward<Geometry2>(geometry2))
```

<a id="sym-1652334"></a>

## boost::geometry::detail::visit_breadth_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/visit.hpp, строка 351 · function

```
void boost::geometry::detail::visit_breadth_first(UnaryFunction function,Geometry && geometry)
```

AST · строки 351–357

```
353 Вызывает dispatch::visit_breadth_first < std::remove_reference_t<Geometry> >::apply(function, std::forward<Geometry>(geometry))
```

<a id="sym-1652335"></a>

## boost::geometry::detail::within::use_point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/implementation.hpp, строка 61 · function

```
bool boost::geometry::detail::within::use_point_in_geometry::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

Возвращает результат detail::within::within_point_geometry с аргументами geometry1, geometry2, strategy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает detail::within::within_point_geometry(geometry1, geometry2, strategy)
```

<a id="sym-1652336"></a>

## boost::geometry::detail::within::use_relate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/implementation.hpp, строка 70 · function

```
bool boost::geometry::detail::within::use_relate::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 70–78

```
72 Возвращает detail::relate::relate_impl < detail::de9im::static_mask_within_type, Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652337"></a>

## boost::geometry::dispatch::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/implementation.hpp, строка 92 · function

```
bool boost::geometry::dispatch::within::apply(Point const & point,Box const & box,Strategy const & strategy)
```

AST · строки 92–95

```
94 Возвращает strategy.within(point, box).apply(point, box)
```

<a id="sym-1652338"></a>

## boost::geometry::dispatch::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/implementation.hpp, строка 102 · function

```
bool boost::geometry::dispatch::within::apply(Box1 const & box1,Box2 const & box2,Strategy const & strategy)
```

AST · строки 102–106

```
104 Вызывает assert_dimension_equal<Box1, Box2>()
105 Возвращает strategy.within(box1, box2).apply(box1, box2)
```

<a id="sym-1652339"></a>

## boost::geometry::resolve_strategy::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 72 · function

```
bool boost::geometry::resolve_strategy::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 72–82

```
76 Вызывает concepts::within::check<Geometry1, Geometry2, Strategy>()
78 Возвращает dispatch::within < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652340"></a>

## boost::geometry::resolve_strategy::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 89 · function

```
bool boost::geometry::resolve_strategy::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 89–100

```
93 Объявляет — using strategies::relate::services::strategy_converter;
95 Возвращает within < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry1, geometry2, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652341"></a>

## boost::geometry::resolve_strategy::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 107 · function

```
bool boost::geometry::resolve_strategy::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,default_strategy)
```

AST · строки 107–121

```
111 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
117 Возвращает within < strategy_type >::apply(geometry1, geometry2, strategy_type())
```

<a id="sym-1652342"></a>

## boost::geometry::resolve_dynamic::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 139 · function

```
bool boost::geometry::resolve_dynamic::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 139–151

```
143 Вызывает concepts::check<Geometry1 const>()
144 Вызывает concepts::check<Geometry2 const>()
145 Вызывает assert_dimension_equal<Geometry1, Geometry2>()
147 Возвращает resolve_strategy::within < Strategy >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652343"></a>

## boost::geometry::resolve_dynamic::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 158 · function

```
bool boost::geometry::resolve_dynamic::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 158–172

```
162 Объявляет — bool result = false;
163 Вызывает traits::visit<Geometry1>::apply([&](auto const& g1) { result = within < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, strategy); }, geometry1)
171 Возвращает result
```

<a id="sym-1652344"></a>

## boost::geometry::resolve_dynamic::within::apply::__anonc82c19990102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 164 · function

```
boost::geometry::resolve_dynamic::within::apply::__anonc82c19990102(auto const& g1)
```

Лямбда AST · строки 164–170

```
163 Захват лямбды — [&]
165 Записывает в result значение within < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, strategy)
```

<a id="sym-1652345"></a>

## boost::geometry::resolve_dynamic::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 179 · function

```
bool boost::geometry::resolve_dynamic::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 179–193

```
183 Объявляет — bool result = false;
184 Вызывает traits::visit<Geometry2>::apply([&](auto const& g2) { result = within < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, strategy); }, geometry2)
192 Возвращает result
```

<a id="sym-1652346"></a>

## boost::geometry::resolve_dynamic::within::apply::__anonc82c19990202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 185 · function

```
boost::geometry::resolve_dynamic::within::apply::__anonc82c19990202(auto const& g2)
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [&]
186 Записывает в result значение within < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, strategy)
```

<a id="sym-1652347"></a>

## boost::geometry::resolve_dynamic::within::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 200 · function

```
bool boost::geometry::resolve_dynamic::within::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 200–214

```
204 Объявляет — bool result = false;
205 Вызывает traits::visit<Geometry1, Geometry2>::apply([&](auto const& g1, auto const& g2) { result = within < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, strategy); }, geometry1, geometry2)
213 Возвращает result
```

<a id="sym-1652348"></a>

## boost::geometry::resolve_dynamic::within::apply::__anonc82c19990302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 206 · function

```
boost::geometry::resolve_dynamic::within::apply::__anonc82c19990302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [&]
207 Записывает в result значение within < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, strategy)
```

<a id="sym-1652349"></a>

## boost::geometry::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 242 · function

```
bool boost::geometry::within(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 242–249

```
244 Возвращает resolve_dynamic::within < Geometry1, Geometry2 >::apply(geometry1, geometry2, default_strategy())
```

<a id="sym-1652350"></a>

## boost::geometry::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/interface.hpp, строка 278 · function

```
bool boost::geometry::within(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 278–287

```
282 Возвращает resolve_dynamic::within < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652351"></a>

## boost::geometry::detail::within::multi_point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/multi_point.hpp, строка 56 · function

```
bool boost::geometry::detail::within::multi_point_point::apply(MultiPoint const & multi_point,Point const & point,Strategy const & strategy)
```

AST · строки 56–72

```
60 Объявляет — auto const s = strategy.relate(multi_point, point);
62 Цикл — for (auto it = boost::begin(multi_point); it != boost::end(multi_point); ++it)
64   Если (! s.apply(*it, point))
66     Возвращает false
71 Возвращает true
```

<a id="sym-1652352"></a>

## boost::geometry::detail::within::multi_point_multi_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/multi_point.hpp, строка 79 · function

```
bool boost::geometry::detail::within::multi_point_multi_point::apply(MultiPoint1 const & multi_point1,MultiPoint2 const & multi_point2,Strategy const &)
```

AST · строки 79–106

```
83 Операция — typedef typename boost::range_value<MultiPoint2>::type point2_type;
84 Операция — typedef geometry::less<void, -1, Strategy> less_type;
86 Объявляет — less_type const less = less_type();
88 Объявляет — std::vector<point2_type> points2(boost::begin(multi_point2), boost::end(multi_point2));
89 Вызывает std::sort(points2.begin(), points2.end(), less)
91 Объявляет — bool result = false;
93 Цикл — for (auto it = boost::begin(multi_point1); it != boost::end(multi_point1); ++it)
95   Если (! std::binary_search(points2.begin(), points2.end(), *it, less))
97     Возвращает false
99   Иначе
101     Записывает в result значение true
105 Возвращает result
```

<a id="sym-1652353"></a>

## boost::geometry::detail::within::multi_point_single_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/multi_point.hpp, строка 121 · function

```
bool boost::geometry::detail::within::multi_point_single_geometry::apply(MultiPoint const & multi_point,LinearOrAreal const & linear_or_areal,Strategy const & strategy)
```

AST · строки 121–156

```
126 Объявляет — model::box<point_type_t<LinearOrAreal>> box;
127 Вызывает geometry::envelope(linear_or_areal, box, strategy)
128 Вызывает geometry::detail::expand_by_epsilon(box)
132 Объявляет — bool result = false;
134 Цикл — for (auto it = boost::begin(multi_point); it != boost::end(multi_point); ++it )
136   Операция — typedef decltype(strategy.covered_by(*it, box)) point_in_box_type;
138   Объявляет — int in_val = 0;
141   Если (! point_in_box_type::apply(*it, box) || (in_val = point_in_geometry(*it, linear_or_areal, strategy)) < 0)
144     Записывает в result значение false
145     Выходит из ближайшего цикла или switch — break;
149   Если (Within ? in_val > 0 : in_val >= 0)
151     Записывает в result значение true
155 Возвращает result
```

<a id="sym-1652354"></a>

## boost::geometry::detail::within::multi_point_multi_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/multi_point.hpp, строка 165 · function

```
bool boost::geometry::detail::within::multi_point_multi_geometry::apply(MultiPoint const & multi_point,LinearOrAreal const & linear_or_areal,Strategy const & strategy)
```

AST с фрагментами · строки 165–269

```
169 Операция — using point2_type = point_type_t<LinearOrAreal>;
170 Операция — using box2_type = model::box<point2_type>;
171 Операция — using box_pair_type = std::pair<box2_type, std::size_t>;
172 Операция — using box_pair_vector = std::vector<box_pair_type>;
174 Объявляет — static const bool is_linear = util::is_linear<LinearOrAreal>::value;
179 Объявляет — std::size_t count2 = boost::size(linear_or_areal);
180 Объявляет — box_pair_vector boxes(count2);
181 Цикл — for (std::size_t i = 0 ; i < count2 ; ++i)
183   Вызывает geometry::envelope(linear_or_areal, boxes[i].first, strategy)
184   Вызывает geometry::detail::expand_by_epsilon(boxes[i].first)
185   Записывает в boxes[i].second значение i
189 Операция — typedef index::parameters<index::rstar<4>, Strategy> index_parameters_type;
190 Объявляет — index::rtree<box_pair_type, index_parameters_type> rtree(boxes.begin(), boxes.end(), index_parameters_type(index::rstar<4>(), strategy));
196 Объявляет — bool result = false;
198 Цикл — for (auto it = boost::begin(multi_point); it != boost::end(multi_point); ++it)
202   Объявляет — box_pair_vector inters_boxes;
203   Вызывает rtree.query(index::intersects(*it), std::back_inserter(inters_boxes))
205   Объявляет — bool found_interior = false;
206   Объявляет — bool found_boundary = false;
207   Объявляет — int boundaries = 0;
209   Операция — typedef typename box_pair_vector::const_iterator box_iterator;
210   Цикл — for (box_iterator box_it = inters_boxes.begin() ; box_it != inters_boxes.end() ; ++box_it )
213     Объявляет — int const in_val = point_in_geometry(*it, range::at(linear_or_areal, box_it->second), strategy);
216     Если (in_val > 0)
218       Записывает в found_interior значение true
220     Иначе
220       Если (in_val == 0)
222         Операция — ++boundaries
229     Если (result && in_val >= 0)
231       Выходит из ближайшего цикла или switch — break;
235   Если (boundaries > 0)
237     Если (is_linear)
239       Если (boundaries % 2 == 0)
241         Записывает в found_interior значение true
243       Иначе
245         Записывает в found_boundary значение true
248     Иначе
250       Записывает в found_boundary значение true
255   Если (! found_interior && ! found_boundary)
257     Записывает в result значение false
258     Выходит из ближайшего цикла или switch — break;
262   Если (Within ? found_interior : (found_interior || found_boundary))
264     Записывает в result значение true
268 Возвращает result
```

<a id="sym-1652355"></a>

## boost::geometry::detail::within::point_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 47 · function

```
int boost::geometry::detail::within::point_in_range(Point const & point,Range const & range,Strategy const & strategy)
```

AST · строки 47–63

```
49 Объявляет — typename Strategy::state_type state;
51 Объявляет — auto it = boost::begin(range);
52 Объявляет — auto const end = boost::end(range);
54 Цикл — for (auto previous = it++; it != end; ++previous, ++it)
56   Если (! strategy.apply(point, *previous, *it, state))
58     Выходит из ближайшего цикла или switch — break;
62 Возвращает strategy.result(state)
```

<a id="sym-1652356"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 83 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point1 const & point1,Point2 const & point2,Strategy const & strategy)
```

AST · строки 83–87

```
85 Операция — typedef decltype(strategy.relate(point1, point2)) strategy_type;
86 Возвращает strategy_type::apply(point1, point2) ? 1 : -1
```

<a id="sym-1652357"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 94 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Segment const & segment,Strategy const & strategy)
```

AST · строки 94–116

```
96 Операция — using point_type = geometry::point_type_t<Segment>;
97 Объявляет — point_type p0, p1;
99 Вызывает detail::assign_point_from_index<0>(segment, p0)
100 Вызывает detail::assign_point_from_index<1>(segment, p1)
102 Объявляет — auto const s = strategy.relate(point, segment);
103 Объявляет — typename decltype(s)::state_type state;
104 Вызывает s.apply(point, p0, p1, state)
105 Объявляет — int r = s.result(state);
107 Если ( r != 0 )
108   Возвращает -1
111 Если ( detail::equals::equals_point_point(point, p0, strategy) || detail::equals::equals_point_point(point, p1, strategy) )
113   Возвращает 0
114 Иначе
115   Возвращает 1
```

<a id="sym-1652358"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 124 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Linestring const & linestring,Strategy const & strategy)
```

AST · строки 124–164

```
126 Объявляет — std::size_t count = boost::size(linestring);
127 Если ( count > 1 )
129   Если ( detail::within::point_in_range(point, linestring, strategy.relate(point, linestring)) != 0 )
132     Возвращает -1
135   Операция — typedef typename boost::range_value<Linestring>::type point_type;
136   Объявляет — point_type const& front = range::front(linestring);
137   Объявляет — point_type const& back = range::back(linestring);
140   Если ( detail::equals::equals_point_point(front, back, strategy) )
142     Возвращает 1
145   Иначе
145     Если ( detail::equals::equals_point_point(point, front, strategy) || detail::equals::equals_point_point(point, back, strategy) )
148       Возвращает 0
150     Иначе
152       Возвращает 1
163 Возвращает -1
```

<a id="sym-1652359"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 171 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Ring const & ring,Strategy const & strategy)
```

AST · строки 171–184

```
173 Если ( boost::size(ring) < core_detail::closure::minimum_ring_size < geometry::closure<Ring>::value >::value )
178   Возвращает -1
181 Объявляет — detail::closed_clockwise_view<Ring const> view(ring);
182 Возвращает detail::within::point_in_range(point, view, strategy.relate(point, ring))
```

<a id="sym-1652360"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 192 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Polygon const & polygon,Strategy const & strategy)
```

AST · строки 192–220

```
195 Объявляет — int const code = point_in_geometry < ring_type_t<Polygon> >::apply(point, exterior_ring(polygon), strategy);
200 Если (code == 1)
202   Объявляет — auto const& rings = interior_rings(polygon);
203   Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
205     Объявляет — int const interior_code = point_in_geometry < ring_type_t<Polygon> >::apply(point, *it, strategy);
210     Если (interior_code != -1)
215       Возвращает -interior_code
219 Возвращает code
```

<a id="sym-1652361"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 227 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 227–243

```
229 Операция — typedef typename boost::range_value<Geometry>::type point_type;
230 Цикл — for (auto it = boost::begin(geometry); it != boost::end(geometry); ++it)
232   Объявляет — int pip = point_in_geometry<point_type>::apply(point, *it, strategy);
235   Если (pip > 0)
238     Возвращает 1
242 Возвращает -1
```

<a id="sym-1652362"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 250 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 250–305

```
252 Объявляет — int pip = -1;
254 Операция — typedef typename boost::range_value<Geometry>::type linestring_type;
255 Операция — typedef typename boost::range_value<linestring_type>::type point_type;
256 Объявляет — auto it = boost::begin(geometry);
257 Цикл — for ( ; it != boost::end(geometry); ++it)
259   Записывает в pip значение point_in_geometry<linestring_type>::apply(point, *it, strategy)
262   Если (pip >= 0)
264     Операция — ++it
265     Выходит из ближайшего цикла или switch — break;
270 Если (pip < 0)
272   Возвращает -1
277 Объявляет — unsigned boundaries = pip == 0 ? 1 : 0;
279 Цикл — for (; it != boost::end(geometry); ++it)
281   Если (boost::size(*it) < 2)
283     Переходит к следующей итерации — continue;
286   Объявляет — point_type const& front = range::front(*it);
287   Объявляет — point_type const& back = range::back(*it);
290   Если (detail::equals::equals_point_point(front, back, strategy))
292     Переходит к следующей итерации — continue;
296   Если ( detail::equals::equals_point_point(point, front, strategy) || detail::equals::equals_point_point(point, back, strategy) )
299     Операция — ++boundaries
304 Возвращает boundaries % 2 ? 0 : 1
```

<a id="sym-1652363"></a>

## boost::geometry::detail_dispatch::within::point_in_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 312 · function

```
int boost::geometry::detail_dispatch::within::point_in_geometry::apply(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 312–337

```
317 Операция — typedef typename boost::range_value<Geometry>::type polygon_type;
318 Цикл — for (auto it = boost::begin(geometry); it != boost::end(geometry); ++it)
320   Объявляет — int pip = point_in_geometry<polygon_type>::apply(point, *it, strategy);
323   Если (pip >= 0)
325     Возвращает pip
335 Возвращает -1
```

<a id="sym-1652364"></a>

## boost::geometry::detail::within::point_in_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 348 · function

```
int boost::geometry::detail::within::point_in_geometry(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 348–353

```
350 Вызывает concepts::within::check<Point, Geometry, Strategy>()
352 Возвращает detail_dispatch::within::point_in_geometry<Geometry>::apply(point, geometry, strategy)
```

<a id="sym-1652365"></a>

## boost::geometry::detail::within::within_point_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 356 · function

```
bool boost::geometry::detail::within::within_point_geometry(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 356–359

```
358 Возвращает point_in_geometry(point, geometry, strategy) > 0
```

<a id="sym-1652366"></a>

## boost::geometry::detail::within::covered_by_point_geometry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/detail/within/point_in_geometry.hpp, строка 362 · function

```
bool boost::geometry::detail::within::covered_by_point_geometry(Point const & point,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 362–365

```
364 Возвращает point_in_geometry(point, geometry, strategy) >= 0
```

<a id="sym-1652367"></a>

## boost::geometry::detail::difference::call_intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 68 · function

```
OutputIterator boost::geometry::detail::difference::call_intersection_insert::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 68–81

```
73 Возвращает geometry::dispatch::intersection_insert < Geometry1, Geometry2, SingleOut, overlay_difference, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry1>::value>::value, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry2>::value, true>::value >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1652368"></a>

## boost::geometry::detail::difference::call_intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 89 · function

```
OutputIterator boost::geometry::detail::difference::call_intersection_insert::apply(Geometry1 const & geometry1,Geometry2 const &,OutputIterator out,Strategy const &)
```

AST · строки 89–99

```
94 Возвращает geometry::detail::convert_to_output < Geometry1, SingleOut >::apply(geometry1, out)
```

<a id="sym-1652369"></a>

## boost::geometry::detail::difference::call_intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 148 · function

```
OutputIterator boost::geometry::detail::difference::call_intersection_insert::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 148–161

```
153 Записывает в base_t::access::get(out) значение call_intersection_insert < Geometry1, Geometry2, typename base_t::access::type >::apply(geometry1, geometry2, base_t::access::get(out), strategy)
160 Возвращает out
```

<a id="sym-1652370"></a>

## boost::geometry::detail::difference::call_intersection_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 185 · function

```
OutputIterator boost::geometry::detail::difference::call_intersection_insert::apply(Geometry1 const & geometry1,Geometry2 const &,OutputIterator out,Strategy const &)
```

AST · строки 185–197

```
190 Записывает в base_t::access::get(out) значение geometry::detail::convert_to_output < Geometry1, typename base_t::access::type >::apply(geometry1, base_t::access::get(out))
196 Возвращает out
```

<a id="sym-1652371"></a>

## boost::geometry::detail::difference::difference_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 227 · function

```
OutputIterator boost::geometry::detail::difference::difference_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 227–241

```
232 Вызывает concepts::check<Geometry1 const>()
233 Вызывает concepts::check<Geometry2 const>()
235 Вызывает geometry::detail::output_geometry_concept_check<GeometryOut>::apply()
237 Возвращает geometry::detail::difference::call_intersection_insert < Geometry1, Geometry2, GeometryOut >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1652372"></a>

## boost::geometry::detail::difference::difference_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 266 · function

```
OutputIterator boost::geometry::detail::difference::difference_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out)
```

AST · строки 266–278

```
270 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
276 Возвращает difference_insert<GeometryOut>(geometry1, geometry2, out, strategy_type())
```

<a id="sym-1652373"></a>

## boost::geometry::resolve_collection::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 342 · function

```
void boost::geometry::resolve_collection::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 342–356

```
347 Операция — using single_out = typename geometry::detail::output_geometry_value < Collection >::type;
352 Вызывает detail::difference::difference_insert<single_out>( geometry1, geometry2, geometry::detail::output_geometry_back_inserter(output_collection), strategy)
```

<a id="sym-1652374"></a>

## boost::geometry::resolve_collection::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 367 · function

```
void boost::geometry::resolve_collection::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 367–387

```
372 Объявляет — auto const rtree2 = detail::gc_make_rtree_iterators(geometry2, strategy);
373 Вызывает detail::visit_breadth_first([&](auto const& g1) { // multi-point, multi-linestring or multi_polygon typename detail::difference::multi_output_type < util::remove_cref_t<decltype(g1)>, Collection >::type out; g1_minus_gc2(g1, rtree2, out, strategy); detail::intersection::gc_move_multi_back(output_collection, out); return true; }, geometry1)
```

<a id="sym-1652375"></a>

## boost::geometry::resolve_collection::difference::apply::__anonfb91284f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 374 · function

```
boost::geometry::resolve_collection::difference::apply::__anonfb91284f0102(auto const& g1)
```

Лямбда AST · строки 374–386

```
373 Захват лямбды — [&]
376 Объявляет — typename detail::difference::multi_output_type < util::remove_cref_t<decltype(g1)>, Collection >::type out;
381 Вызывает g1_minus_gc2(g1, rtree2, out, strategy)
383 Вызывает detail::intersection::gc_move_multi_back(output_collection, out)
385 Возвращает true
```

<a id="sym-1652376"></a>

## boost::geometry::resolve_collection::difference::g1_minus_gc2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 392 · function

```
void boost::geometry::resolve_collection::difference::g1_minus_gc2(G1 const & g1,Rtree2 const & rtree2,MultiOut & out,Strategy const & strategy)
```

AST · строки 392–416

```
395 Операция — using single_out_t = typename geometry::detail::output_geometry_value<MultiOut>::type;
396 Объявляет — auto out_it = geometry::detail::output_geometry_back_inserter(out);
397 Вызывает geometry::detail::convert_to_output<G1, single_out_t>::apply(g1, out_it)
400 Операция — using box1_t = detail::gc_make_rtree_box_t<G1>;
401 Объявляет — box1_t b1 = geometry::return_envelope<box1_t>(g1, strategy);
402 Вызывает detail::expand_by_epsilon(b1)
404 Цикл — for (auto qit = rtree2.qbegin(index::intersects(b1)); qit != rtree2.qend(); ++qit)
406   Вызывает traits::iter_visit<Geometry2>::apply([&](auto const& g2) { multi_out_minus_g2(out, g2, strategy); }, qit->second)
411   Если (boost::empty(out))
413     Завершает вызов без значения
```

<a id="sym-1652377"></a>

## boost::geometry::resolve_collection::difference::g1_minus_gc2::__anonfb91284f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 407 · function

```
boost::geometry::resolve_collection::difference::g1_minus_gc2::__anonfb91284f0202(auto const& g2)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [&]
408 Вызывает multi_out_minus_g2(out, g2, strategy)
```

<a id="sym-1652378"></a>

## boost::geometry::resolve_collection::difference::multi_out_minus_g2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 423 · function

```
void boost::geometry::resolve_collection::difference::multi_out_minus_g2(MultiOut & out,G2 const & g2,Strategy const & strategy)
```

AST · строки 423–428

```
425 Объявляет — MultiOut result;
426 Вызывает difference<MultiOut, G2, MultiOut>::apply(out, g2, result, strategy)
427 Записывает в out значение std::move(result)
```

<a id="sym-1652379"></a>

## boost::geometry::resolve_collection::difference::multi_out_minus_g2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 435 · function

```
void boost::geometry::resolve_collection::difference::multi_out_minus_g2(MultiOut &,G2 const &,Strategy const &)
```

AST · строки 435–436

```
436 Пустое тело функции.
```

<a id="sym-1652380"></a>

## boost::geometry::resolve_collection::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 448 · function

```
void boost::geometry::resolve_collection::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 448–458

```
453 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry1>;
454 Вызывает difference < gc_view_t, Geometry2, Collection >::apply(gc_view_t(geometry1), geometry2, output_collection, strategy)
```

<a id="sym-1652381"></a>

## boost::geometry::resolve_collection::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 469 · function

```
void boost::geometry::resolve_collection::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 469–479

```
474 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry2>;
475 Вызывает difference < Geometry1, gc_view_t, Collection >::apply(geometry1, gc_view_t(geometry2), output_collection, strategy)
```

<a id="sym-1652382"></a>

## boost::geometry::resolve_collection::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 490 · function

```
void boost::geometry::resolve_collection::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 490–501

```
495 Операция — using gc1_view_t = geometry::detail::geometry_collection_view<Geometry1>;
496 Операция — using gc2_view_t = geometry::detail::geometry_collection_view<Geometry2>;
497 Вызывает difference < gc1_view_t, gc2_view_t, Collection >::apply(gc1_view_t(geometry1), gc2_view_t(geometry2), output_collection, strategy)
```

<a id="sym-1652383"></a>

## boost::geometry::resolve_strategy::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 518 · function

```
void boost::geometry::resolve_strategy::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 518–527

```
523 Вызывает resolve_collection::difference < Geometry1, Geometry2, Collection >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652384"></a>

## boost::geometry::resolve_strategy::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 534 · function

```
void boost::geometry::resolve_strategy::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 534–546

```
539 Объявляет — using strategies::relate::services::strategy_converter;
541 Вызывает difference < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry1, geometry2, output_collection, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652385"></a>

## boost::geometry::resolve_strategy::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 553 · function

```
void boost::geometry::resolve_strategy::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,default_strategy)
```

AST · строки 553–568

```
558 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
564 Вызывает difference < strategy_type >::apply(geometry1, geometry2, output_collection, strategy_type())
```

<a id="sym-1652386"></a>

## boost::geometry::resolve_dynamic::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 586 · function

```
void boost::geometry::resolve_dynamic::difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 586–593

```
589 Вызывает resolve_strategy::difference < Strategy >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652387"></a>

## boost::geometry::resolve_dynamic::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 600 · function

```
void boost::geometry::resolve_dynamic::difference::apply(DynamicGeometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 600–610

```
603 Вызывает traits::visit<DynamicGeometry1>::apply([&](auto const& g1) { resolve_strategy::difference < Strategy >::apply(g1, geometry2, output_collection, strategy); }, geometry1)
```

<a id="sym-1652388"></a>

## boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 604 · function

```
boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0302(auto const& g1)
```

Лямбда AST · строки 604–609

```
603 Захват лямбды — [&]
605 Вызывает resolve_strategy::difference < Strategy >::apply(g1, geometry2, output_collection, strategy)
```

<a id="sym-1652389"></a>

## boost::geometry::resolve_dynamic::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 617 · function

```
void boost::geometry::resolve_dynamic::difference::apply(Geometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 617–627

```
620 Вызывает traits::visit<DynamicGeometry2>::apply([&](auto const& g2) { resolve_strategy::difference < Strategy >::apply(geometry1, g2, output_collection, strategy); }, geometry2)
```

<a id="sym-1652390"></a>

## boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 621 · function

```
boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0402(auto const& g2)
```

Лямбда AST · строки 621–626

```
620 Захват лямбды — [&]
622 Вызывает resolve_strategy::difference < Strategy >::apply(geometry1, g2, output_collection, strategy)
```

<a id="sym-1652391"></a>

## boost::geometry::resolve_dynamic::difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 634 · function

```
void boost::geometry::resolve_dynamic::difference::apply(DynamicGeometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 634–644

```
637 Вызывает traits::visit<DynamicGeometry1, DynamicGeometry2>::apply([&](auto const& g1, auto const& g2) { resolve_strategy::difference < Strategy >::apply(g1, g2, output_collection, strategy); }, geometry1, geometry2)
```

<a id="sym-1652392"></a>

## boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 638 · function

```
boost::geometry::resolve_dynamic::difference::apply::__anonfb91284f0502(auto const& g1, auto const& g2)
```

Лямбда AST · строки 638–643

```
637 Захват лямбды — [&]
639 Вызывает resolve_strategy::difference < Strategy >::apply(g1, g2, output_collection, strategy)
```

<a id="sym-1652393"></a>

## boost::geometry::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 673 · function

```
void boost::geometry::difference(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 673–683

```
678 Вызывает resolve_dynamic::difference < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652394"></a>

## boost::geometry::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/difference.hpp, строка 705 · function

```
void boost::geometry::difference(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection)
```

AST · строки 705–714

```
709 Вызывает resolve_dynamic::difference < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, default_strategy())
```

<a id="sym-1652395"></a>

## boost::geometry::detail::discrete_frechet_distance::coup_mat::coup_mat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 55 · function

```
boost::geometry::detail::discrete_frechet_distance::coup_mat::coup_mat(SizeType1 w,SizeType2 h)
```

AST · строки 55–57

```
56 Инициализирует — : m_data(w * h,-1), m_width(w), m_height(h)
57 Пустое тело функции.
```

<a id="sym-1652396"></a>

## boost::geometry::detail::discrete_frechet_distance::coup_mat::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 59 · function

```
ResultType & boost::geometry::detail::discrete_frechet_distance::coup_mat::operator ()(SizeType1 i,SizeType2 j)
```

Границы Ctags · строки 59–63

```
61 Вызывает BOOST_GEOMETRY_ASSERT(i < m_width && j < m_height)
62 Возвращает m_data[j * m_width + i]
```

<a id="sym-1652397"></a>

## boost::geometry::detail::discrete_frechet_distance::linestring_linestring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 74 · function

```
auto boost::geometry::detail::discrete_frechet_distance::linestring_linestring::apply(Linestring1 const & ls1,Linestring2 const & ls2,Strategies const & strategies)
```

AST · строки 74–135

```
77 Операция — typedef typename distance_result < point_type_t<Linestring1>, point_type_t<Linestring2>, Strategies >::type result_type;
83 Операция — typedef typename boost::range_size<Linestring1>::type size_type1;
84 Операция — typedef typename boost::range_size<Linestring2>::type size_type2;
86 Вызывает boost::geometry::detail::throw_on_empty_input(ls1)
87 Вызывает boost::geometry::detail::throw_on_empty_input(ls2)
90 Объявляет — auto const strategy = strategies.distance(dummy_point(), dummy_point());
92 Объявляет — size_type1 const a = boost::size(ls1);
93 Объявляет — size_type2 const b = boost::size(ls2);
96 Объявляет — coup_mat<size_type1, size_type2, result_type> coup_matrix(a, b);
98 Объявляет — result_type const not_feasible = -100;
100 Цикл — for (size_type1 i = 0 ; i < a ; i++ )
102   Цикл — for (size_type2 j = 0 ; j < b ; j++ )
104     Объявляет — result_type dis = strategy.apply(range::at(ls1,i), range::at(ls2,j));
105     Если (i==0 && j==0)
106       Записывает в coup_matrix(i,j) значение dis
107     Иначе
107       Если (i==0 && j>0)
108         Записывает в coup_matrix(i,j) значение (std::max)(coup_matrix(i,j-1), dis)
110       Иначе
110         Если (i>0 && j==0)
111           Записывает в coup_matrix(i,j) значение (std::max)(coup_matrix(i-1,j), dis)
113         Иначе
113           Если (i>0 && j>0)
114             Записывает в coup_matrix(i,j) значение (std::max)((std::min)(coup_matrix(i,j-1), (std::min)(coup_matrix(i-1,j), coup_matrix(i-1,j-1))), dis)
119           Иначе
120             Записывает в coup_matrix(i,j) значение not_feasible
124 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_FRECHET_DISTANCE
126   Цикл — for(size_type i = 0; i <a; i++)
128     Цикл — for(size_type j = 0; j <b; j++)
129       Операция — std::cout << coup_matrix(i,j) << " "
130     Операция — std::cout << std::endl
134 Возвращает coup_matrix(a-1,b-1)
```

<a id="sym-1652398"></a>

## boost::geometry::resolve_strategy::discrete_frechet_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 179 · function

```
auto boost::geometry::resolve_strategy::discrete_frechet_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategies const & strategies)
```

AST · строки 179–186

```
182 Возвращает dispatch::discrete_frechet_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategies)
```

<a id="sym-1652399"></a>

## boost::geometry::resolve_strategy::discrete_frechet_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 193 · function

```
auto boost::geometry::resolve_strategy::discrete_frechet_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 193–202

```
196 Объявляет — using strategies::discrete_distance::services::strategy_converter;
197 Возвращает dispatch::discrete_frechet_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652400"></a>

## boost::geometry::resolve_strategy::discrete_frechet_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 209 · function

```
auto boost::geometry::resolve_strategy::discrete_frechet_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,default_strategy const &)
```

AST · строки 209–221

```
212 Операция — typedef typename strategies::discrete_distance::services::default_strategy < Geometry1, Geometry2 >::type strategies_type;
217 Возвращает dispatch::discrete_frechet_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategies_type())
```

<a id="sym-1652401"></a>

## boost::geometry::discrete_frechet_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 254 · function

```
auto boost::geometry::discrete_frechet_distance(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 254–262

```
258 Возвращает resolve_strategy::discrete_frechet_distance < Strategy >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652402"></a>

## boost::geometry::discrete_frechet_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_frechet_distance.hpp, строка 284 · function

```
auto boost::geometry::discrete_frechet_distance(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 284–291

```
287 Возвращает resolve_strategy::discrete_frechet_distance < default_strategy >::apply(geometry1, geometry2, default_strategy())
```

<a id="sym-1652403"></a>

## boost::geometry::detail::discrete_hausdorff_distance::point_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 62 · function

```
auto boost::geometry::detail::discrete_hausdorff_distance::point_range::apply(Point const & pnt,Range const & range,Strategies const & strategies)
```

AST · строки 62–92

```
65 Операция — typedef typename distance_result < Point, point_type_t<Range>, Strategies >::type result_type;
72 Операция — typedef typename boost::range_size<Range>::type size_type;
74 Вызывает boost::geometry::detail::throw_on_empty_input(range)
76 Объявляет — auto const strategy = strategies.distance(dummy_point(), dummy_point());
78 Объявляет — size_type const n = boost::size(range);
79 Объявляет — result_type dis_min = 0;
80 Объявляет — bool is_dis_min_set = false;
82 Цикл — for (size_type i = 0 ; i < n ; i++)
84   Объявляет — result_type dis_temp = strategy.apply(pnt, range::at(range, i));
85   Если (! is_dis_min_set || dis_temp < dis_min)
87     Записывает в dis_min значение dis_temp
88     Записывает в is_dis_min_set значение true
91 Возвращает dis_min
```

<a id="sym-1652404"></a>

## boost::geometry::detail::discrete_hausdorff_distance::range_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 98 · function

```
auto boost::geometry::detail::discrete_hausdorff_distance::range_range::apply(Range1 const & r1,Range2 const & r2,Strategies const & strategies)
```

AST · строки 98–138

```
101 Операция — typedef typename distance_result < point_type_t<Range1>, point_type_t<Range2>, Strategies >::type result_type;
108 Операция — typedef typename boost::range_size<Range1>::type size_type;
110 Вызывает boost::geometry::detail::throw_on_empty_input(r1)
111 Вызывает boost::geometry::detail::throw_on_empty_input(r2)
113 Объявляет — size_type const n = boost::size(r1);
114 Объявляет — result_type dis_max = 0;
116 Ветка препроцессора — #ifdef BOOST_GEOMETRY_ENABLE_SIMILARITY_RTREE
117   Операция — namespace bgi = boost::geometry::index;
118   Операция — using point_t = point_type_t<Range1>;
119   Операция — using rtree_type = bgi::rtree<point_t, bgi::linear<4> >;
120   Объявляет — rtree_type rtree(boost::begin(r2), boost::end(r2));
121   Объявляет — point_t res;
124 Цикл — for (size_type i = 0 ; i < n ; i++)
126   Ветка препроцессора — #ifdef BOOST_GEOMETRY_ENABLE_SIMILARITY_RTREE
127     Объявляет — size_type found = rtree.query(bgi::nearest(range::at(r1, i), 1), &res);
128     Объявляет — result_type dis_min = strategy.apply(range::at(r1,i), res);
129     Ветка препроцессора — #else
130       Объявляет — result_type dis_min = point_range::apply(range::at(r1, i), r2, strategies);
132   Если (dis_min > dis_max )
134     Записывает в dis_max значение dis_min
137 Возвращает dis_max
```

<a id="sym-1652405"></a>

## boost::geometry::detail::discrete_hausdorff_distance::range_multi_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 145 · function

```
auto boost::geometry::detail::discrete_hausdorff_distance::range_multi_range::apply(Range const & range,MultiRange const & multi_range,Strategies const & strategies)
```

AST · строки 145–172

```
148 Операция — typedef typename distance_result < point_type_t<Range>, point_type_t<MultiRange>, Strategies >::type result_type;
154 Операция — typedef typename boost::range_size<MultiRange>::type size_type;
156 Вызывает boost::geometry::detail::throw_on_empty_input(range)
157 Вызывает boost::geometry::detail::throw_on_empty_input(multi_range)
159 Объявляет — size_type b = boost::size(multi_range);
160 Объявляет — result_type haus_dis = 0;
162 Цикл — for (size_type j = 0 ; j < b ; j++)
164   Объявляет — result_type dis_max = range_range::apply(range, range::at(multi_range, j), strategies);
165   Если (dis_max > haus_dis)
167     Записывает в haus_dis значение dis_max
171 Возвращает haus_dis
```

<a id="sym-1652406"></a>

## boost::geometry::detail::discrete_hausdorff_distance::multi_range_multi_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 179 · function

```
auto boost::geometry::detail::discrete_hausdorff_distance::multi_range_multi_range::apply(MultiRange1 const & multi_range1,MultiRange2 const & multi_range2,Strategies const & strategies)
```

AST · строки 179–205

```
182 Операция — typedef typename distance_result < point_type_t<MultiRange1>, point_type_t<MultiRange2>, Strategies >::type result_type;
188 Операция — typedef typename boost::range_size<MultiRange1>::type size_type;
190 Вызывает boost::geometry::detail::throw_on_empty_input(multi_range1)
191 Вызывает boost::geometry::detail::throw_on_empty_input(multi_range2)
193 Объявляет — size_type n = boost::size(multi_range1);
194 Объявляет — result_type haus_dis = 0;
196 Цикл — for (size_type i = 0 ; i < n ; i++)
198   Объявляет — result_type dis_max = range_multi_range::apply(range::at(multi_range1, i), multi_range2, strategies);
199   Если (dis_max > haus_dis)
201     Записывает в haus_dis значение dis_max
204 Возвращает haus_dis
```

<a id="sym-1652407"></a>

## boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 268 · function

```
auto boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategies const & strategies)
```

AST · строки 268–275

```
271 Возвращает dispatch::discrete_hausdorff_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategies)
```

<a id="sym-1652408"></a>

## boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 282 · function

```
auto boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 282–291

```
285 Объявляет — using strategies::discrete_distance::services::strategy_converter;
286 Возвращает dispatch::discrete_hausdorff_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652409"></a>

## boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 298 · function

```
auto boost::geometry::resolve_strategy::discrete_hausdorff_distance::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,default_strategy const &)
```

AST · строки 298–310

```
301 Операция — typedef typename strategies::discrete_distance::services::default_strategy < Geometry1, Geometry2 >::type strategies_type;
306 Возвращает dispatch::discrete_hausdorff_distance < Geometry1, Geometry2 >::apply(geometry1, geometry2, strategies_type())
```

<a id="sym-1652410"></a>

## boost::geometry::discrete_hausdorff_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 342 · function

```
auto boost::geometry::discrete_hausdorff_distance(Geometry1 const & geometry1,Geometry2 const & geometry2,Strategy const & strategy)
```

AST · строки 342–350

```
346 Возвращает resolve_strategy::discrete_hausdorff_distance < Strategy >::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652411"></a>

## boost::geometry::discrete_hausdorff_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/discrete_hausdorff_distance.hpp, строка 370 · function

```
auto boost::geometry::discrete_hausdorff_distance(Geometry1 const & geometry1,Geometry2 const & geometry2)
```

AST · строки 370–377

```
373 Возвращает resolve_strategy::discrete_hausdorff_distance < default_strategy >::apply(geometry1, geometry2, default_strategy())
```

<a id="sym-1652412"></a>

## boost::geometry::dispatch::disjoint::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/dispatch/disjoint.hpp, строка 75 · function

```
bool boost::geometry::dispatch::disjoint::apply(Geometry1 const & g1,Geometry2 const & g2,Strategy const & strategy)
```

AST · строки 75–83

```
77 Возвращает disjoint < Geometry2, Geometry1, DimensionCount, Tag2, Tag1 >::apply(g2, g1, strategy)
```

<a id="sym-1652413"></a>

## boost::geometry::detail::for_each::fe_point_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 56 · function

```
bool boost::geometry::detail::for_each::fe_point_point::apply(Point & point,Functor && f)
```

Возвращает результат f с аргументами point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает f(point)
```

<a id="sym-1652414"></a>

## boost::geometry::detail::for_each::fe_segment_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 66 · function

```
bool boost::geometry::detail::for_each::fe_segment_point::apply(Point &,Functor &&)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–75

```
74 Возвращает true
```

<a id="sym-1652415"></a>

## boost::geometry::detail::for_each::fe_point_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 82 · function

```
bool boost::geometry::detail::for_each::fe_point_segment::apply(Segment & s,Functor && f)
```

AST · строки 82–89

```
86 Объявляет — geometry::detail::indexed_point_view<Segment, 0> p0(s);
87 Объявляет — geometry::detail::indexed_point_view<Segment, 1> p1(s);
88 Возвращает f(p0) && f(p1)
```

<a id="sym-1652416"></a>

## boost::geometry::detail::for_each::fe_segment_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 95 · function

```
bool boost::geometry::detail::for_each::fe_segment_segment::apply(Segment & s,Functor && f)
```

Возвращает результат f с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–100

```
99 Возвращает f(s)
```

<a id="sym-1652417"></a>

## boost::geometry::detail::for_each::fe_point_call_f::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 146 · function

```
bool boost::geometry::detail::for_each::fe_point_call_f::apply(Iterator it,Functor && f)
```

AST · строки 146–153

```
150 Операция — typedef typename fe_point_type<Range>::type point_type;
151 Объявляет — point_type& p = *it;
152 Возвращает f(p)
```

<a id="sym-1652418"></a>

## boost::geometry::detail::for_each::fe_point_call_f::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 160 · function

```
bool boost::geometry::detail::for_each::fe_point_call_f::apply(Iterator it,Functor && f)
```

AST · строки 160–169

```
164 Операция — typedef typename fe_point_type<Range>::type point_type;
165 Объявляет — point_type p = *it;
166 Объявляет — bool result = f(p);
167 Записывает в *it значение p
168 Возвращает result
```

<a id="sym-1652419"></a>

## boost::geometry::detail::for_each::fe_point_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 176 · function

```
bool boost::geometry::detail::for_each::fe_point_range::apply(Range & range,Functor && f)
```

AST · строки 176–188

```
178 Объявляет — auto const end = boost::end(range);
179 Цикл — for (auto it = boost::begin(range); it != end; ++it)
181   Если (! fe_point_call_f<Range>::apply(it, f))
183     Возвращает false
187 Возвращает true
```

<a id="sym-1652420"></a>

## boost::geometry::detail::for_each::fe_segment_call_f::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 200 · function

```
bool boost::geometry::detail::for_each::fe_segment_call_f::apply(Iterator it0,Iterator it1,Functor && f)
```

AST · строки 200–212

```
207 Операция — typedef typename fe_point_type<Range>::type point_type;
208 Объявляет — point_type& p0 = *it0;
209 Объявляет — point_type& p1 = *it1;
210 Объявляет — model::referring_segment<point_type> s(p0, p1);
211 Возвращает f(s)
```

<a id="sym-1652421"></a>

## boost::geometry::detail::for_each::fe_segment_call_f::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 219 · function

```
bool boost::geometry::detail::for_each::fe_segment_call_f::apply(Iterator it0,Iterator it1,Functor && f)
```

AST · строки 219–231

```
223 Операция — typedef typename fe_point_type<Range>::type point_type;
224 Объявляет — point_type p0 = *it0;
225 Объявляет — point_type p1 = *it1;
226 Объявляет — model::referring_segment<point_type> s(p0, p1);
227 Объявляет — bool result = f(s);
228 Записывает в *it0 значение p0
229 Записывает в *it1 значение p1
230 Возвращает result
```

<a id="sym-1652422"></a>

## boost::geometry::detail::for_each::fe_segment_range_with_closure::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 239 · function

```
bool boost::geometry::detail::for_each::fe_segment_range_with_closure::apply(Range & range,Functor && f)
```

AST · строки 239–264

```
241 Объявляет — auto it = boost::begin(range);
242 Объявляет — auto const end = boost::end(range);
243 Если (it == end)
245   Возвращает true
248 Объявляет — auto previous = it++;
249 Если (it == end)
251   Возвращает fe_segment_call_f<Range>::apply(previous, previous, f)
254 Цикл с условием — while (it != end)
256   Если (! fe_segment_call_f<Range>::apply(previous, it, f))
258     Возвращает false
260   Записывает в previous значение it++
263 Возвращает true
```

<a id="sym-1652423"></a>

## boost::geometry::detail::for_each::fe_segment_range_with_closure::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 272 · function

```
bool boost::geometry::detail::for_each::fe_segment_range_with_closure::apply(Range & range,Functor && f)
```

AST · строки 272–295

```
274 Если (! fe_segment_range_with_closure<closed>::apply(range, f))
276   Возвращает false
279 Объявляет — auto const begin = boost::begin(range);
280 Объявляет — auto end = boost::end(range);
281 Если (begin == end)
283   Возвращает true
286 Операция — --end
288 Если (begin == end)
291   Возвращает true
294 Возвращает fe_segment_call_f<Range>::apply(end, begin, f)
```

<a id="sym-1652424"></a>

## boost::geometry::detail::for_each::fe_segment_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 302 · function

```
bool boost::geometry::detail::for_each::fe_segment_range::apply(Range & range,Functor && f)
```

AST · строки 302–308

```
304 Возвращает fe_segment_range_with_closure < closure<Range>::value >::apply(range, f)
```

<a id="sym-1652425"></a>

## boost::geometry::detail::for_each::for_each_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 316 · function

```
bool boost::geometry::detail::for_each::for_each_polygon::apply(Polygon & poly,Functor && f)
```

AST · строки 316–335

```
318 Если (! RangePolicy::apply(exterior_ring(poly), f))
320   Возвращает false
323 Объявляет — auto&& rings = interior_rings(poly);
324 Объявляет — auto const end = boost::end(rings);
325 Цикл — for (auto it = boost::begin(rings); it != end; ++it)
328   Если (! RangePolicy::apply(*it, f))
330     Возвращает false
334 Возвращает true
```

<a id="sym-1652426"></a>

## boost::geometry::detail::for_each::for_each_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 345 · function

```
bool boost::geometry::detail::for_each::for_each_multi::apply(MultiGeometry & multi,Functor && f)
```

AST · строки 345–358

```
347 Объявляет — auto const end = boost::end(multi);
348 Цикл — for (auto it = boost::begin(multi); it != end; ++it)
351   Если (! SinglePolicy::apply(*it, f))
353     Возвращает false
357 Возвращает true
```

<a id="sym-1652427"></a>

## boost::geometry::all_points_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 499 · function

```
bool boost::geometry::all_points_of(Geometry & geometry,UnaryPredicate p)
```

AST · строки 499–504

```
501 Вызывает concepts::check<Geometry>()
503 Возвращает dispatch::for_each_point<Geometry>::apply(geometry, p)
```

<a id="sym-1652428"></a>

## boost::geometry::all_segments_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 508 · function

```
bool boost::geometry::all_segments_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 508–513

```
510 Вызывает concepts::check<Geometry const>()
512 Возвращает dispatch::for_each_segment<Geometry const>::apply(geometry, p)
```

<a id="sym-1652429"></a>

## boost::geometry::any_point_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 517 · function

```
bool boost::geometry::any_point_of(Geometry & geometry,UnaryPredicate p)
```

AST · строки 517–525

```
519 Вызывает concepts::check<Geometry>()
521 Возвращает ! dispatch::for_each_point<Geometry>::apply(geometry, [&](auto&& pt) { return ! p(pt); })
```

<a id="sym-1652430"></a>

## boost::geometry::any_point_of::__anon11a6ba9b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 522 · function

```
boost::geometry::any_point_of::__anon11a6ba9b0102(auto&& pt)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [&]
523 Возвращает ! p(pt)
```

<a id="sym-1652431"></a>

## boost::geometry::any_segment_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 529 · function

```
bool boost::geometry::any_segment_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 529–537

```
531 Вызывает concepts::check<Geometry const>()
533 Возвращает ! dispatch::for_each_segment<Geometry const>::apply(geometry, [&](auto&& s) { return ! p(s); })
```

<a id="sym-1652432"></a>

## boost::geometry::any_segment_of::__anon11a6ba9b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 534 · function

```
boost::geometry::any_segment_of::__anon11a6ba9b0202(auto&& s)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [&]
535 Возвращает ! p(s)
```

<a id="sym-1652433"></a>

## boost::geometry::none_point_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 540 · function

```
bool boost::geometry::none_point_of(Geometry & geometry,UnaryPredicate p)
```

AST · строки 540–548

```
542 Вызывает concepts::check<Geometry>()
544 Возвращает dispatch::for_each_point<Geometry>::apply(geometry, [&](auto&& pt) { return ! p(pt); })
```

<a id="sym-1652434"></a>

## boost::geometry::none_point_of::__anon11a6ba9b0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 545 · function

```
boost::geometry::none_point_of::__anon11a6ba9b0302(auto&& pt)
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — [&]
546 Возвращает ! p(pt)
```

<a id="sym-1652435"></a>

## boost::geometry::none_segment_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 552 · function

```
bool boost::geometry::none_segment_of(Geometry const & geometry,UnaryPredicate p)
```

AST · строки 552–560

```
554 Вызывает concepts::check<Geometry const>()
556 Возвращает dispatch::for_each_segment<Geometry const>::apply(geometry, [&](auto&& s) { return ! p(s); })
```

<a id="sym-1652436"></a>

## boost::geometry::none_segment_of::__anon11a6ba9b0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 557 · function

```
boost::geometry::none_segment_of::__anon11a6ba9b0402(auto&& s)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [&]
558 Возвращает ! p(s)
```

<a id="sym-1652437"></a>

## boost::geometry::for_each_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 578 · function

```
Functor boost::geometry::for_each_point(Geometry & geometry,Functor f)
```

AST · строки 578–589

```
580 Вызывает concepts::check<Geometry>()
582 Вызывает dispatch::for_each_point<Geometry>::apply(geometry, [&](auto&& pt) { f(pt); // TODO: Implement separate function? return true; })
588 Возвращает f
```

<a id="sym-1652438"></a>

## boost::geometry::for_each_point::__anon11a6ba9b0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 583 · function

```
boost::geometry::for_each_point::__anon11a6ba9b0502(auto&& pt)
```

Лямбда AST · строки 583–587

```
582 Захват лямбды — [&]
584 Вызывает f(pt)
586 Возвращает true
```

<a id="sym-1652439"></a>

## boost::geometry::for_each_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 606 · function

```
Functor boost::geometry::for_each_segment(Geometry & geometry,Functor f)
```

AST · строки 606–617

```
608 Вызывает concepts::check<Geometry>()
610 Вызывает dispatch::for_each_segment<Geometry>::apply(geometry, [&](auto&& s) { f(s); // TODO: Implement separate function? return true; })
616 Возвращает f
```

<a id="sym-1652440"></a>

## boost::geometry::for_each_segment::__anon11a6ba9b0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/for_each.hpp, строка 611 · function

```
boost::geometry::for_each_segment::__anon11a6ba9b0602(auto&& s)
```

Лямбда AST · строки 611–615

```
610 Захват лямбды — [&]
612 Вызывает f(s)
614 Возвращает true
```

<a id="sym-1652441"></a>

## boost::geometry::detail::is_convex::ring_is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 49 · function

```
bool boost::geometry::detail::is_convex::ring_is_convex::apply(Ring const & ring,Strategies const & strategies)
```

AST · строки 49–119

```
51 Объявляет — std::size_t n = boost::size(ring);
52 Если (n < detail::minimum_ring_size<Ring>::value)
55   Возвращает true
61 Операция — using view_type = detail::closed_clockwise_view<Ring const>;
62 Объявляет — view_type const view(ring);
64 Операция — using it_type = geometry::ever_circling_range_iterator<view_type const>;
65 Объявляет — it_type previous(view);
66 Объявляет — it_type current(view);
67 Операция — current++
69 Объявляет — auto const equals_strategy = strategies.relate(dummy_point(), dummy_point());
71 Объявляет — std::size_t index = 1;
72 Цикл с условием — while (equals::equals_point_point(*current, *previous, equals_strategy) && index < n)
75   Операция — current++
76   Операция — index++
79 Если (index == n)
82   Возвращает true
85 Объявляет — it_type next = current;
86 Операция — next++
87 Цикл с условием — while (equals::equals_point_point(*current, *next, equals_strategy))
89   Операция — next++
92 Объявляет — auto const side_strategy = strategies.side();
97 Цикл — for (std::size_t i = 0; i < n; i++)
99   Объявляет — int const side = side_strategy.apply(*previous, *current, *next);
100   Если (side == 1)
104     Возвращает false
107   Записывает в previous значение current
108   Записывает в current значение next
112   Операция — next++
113   Цикл с условием — while (equals::equals_point_point(*current, *next, equals_strategy))
115     Операция — next++
118 Возвращает true
```

<a id="sym-1652442"></a>

## boost::geometry::detail::is_convex::polygon_is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 126 · function

```
bool boost::geometry::detail::is_convex::polygon_is_convex::apply(Polygon const & polygon,Strategies const & strategies)
```

AST · строки 126–130

```
128 Возвращает boost::empty(interior_rings(polygon)) && ring_is_convex::apply(exterior_ring(polygon), strategies)
```

<a id="sym-1652443"></a>

## boost::geometry::detail::is_convex::multi_polygon_is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 136 · function

```
bool boost::geometry::detail::is_convex::multi_polygon_is_convex::apply(MultiPolygon const & multi_polygon,Strategies const & strategies)
```

AST · строки 136–142

```
138 Объявляет — auto const size = boost::size(multi_polygon);
140 Возвращает size == 0 // For consistency with ring_is_convex || (size == 1 && polygon_is_convex::apply(range::front(multi_polygon), strategies))
```

<a id="sym-1652444"></a>

## boost::geometry::dispatch::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 162 · function

```
bool boost::geometry::dispatch::is_convex::apply(Geometry const &,Strategies const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–174

```
173 Возвращает false
```

<a id="sym-1652445"></a>

## boost::geometry::dispatch::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 181 · function

```
bool boost::geometry::dispatch::is_convex::apply(Box const &,Strategies const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–199

```
198 Возвращает true
```

<a id="sym-1652446"></a>

## boost::geometry::resolve_strategy::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 228 · function

```
bool boost::geometry::resolve_strategy::is_convex::apply(Geometry const & geometry,Strategies const & strategies)
```

AST · строки 228–231

```
230 Возвращает dispatch::is_convex<Geometry>::apply(geometry, strategies)
```

<a id="sym-1652447"></a>

## boost::geometry::resolve_strategy::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 238 · function

```
bool boost::geometry::resolve_strategy::is_convex::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 238–245

```
240 Объявляет — using strategies::is_convex::services::strategy_converter;
241 Возвращает dispatch::is_convex < Geometry >::apply(geometry, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652448"></a>

## boost::geometry::resolve_strategy::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 252 · function

```
bool boost::geometry::resolve_strategy::is_convex::apply(Geometry const & geometry,default_strategy const &)
```

AST · строки 252–260

```
254 Операция — typedef typename strategies::is_convex::services::default_strategy < Geometry >::type strategy_type;
259 Возвращает dispatch::is_convex<Geometry>::apply(geometry, strategy_type())
```

<a id="sym-1652449"></a>

## boost::geometry::resolve_dynamic::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 271 · function

```
bool boost::geometry::resolve_dynamic::is_convex::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 271–275

```
273 Вызывает concepts::check<Geometry const>()
274 Возвращает resolve_strategy::is_convex<Strategy>::apply(geometry, strategy)
```

<a id="sym-1652450"></a>

## boost::geometry::resolve_dynamic::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 282 · function

```
bool boost::geometry::resolve_dynamic::is_convex::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 282–290

```
284 Объявляет — bool result = false;
285 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = is_convex<util::remove_cref_t<decltype(g)>>::apply(g, strategy); }, geometry)
289 Возвращает result
```

<a id="sym-1652451"></a>

## boost::geometry::resolve_dynamic::is_convex::apply::__anon6393d8520102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 286 · function

```
boost::geometry::resolve_dynamic::is_convex::apply::__anon6393d8520102(auto const& g)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&]
287 Записывает в result значение is_convex<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
```

<a id="sym-1652452"></a>

## boost::geometry::resolve_dynamic::is_convex::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 300 · function

```
bool boost::geometry::resolve_dynamic::is_convex::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 300–312

```
302 Объявляет — bool result = false;
303 Объявляет — bool is_first = true;
304 Вызывает detail::visit_breadth_first([&](auto const& g) { result = is_first && is_convex<util::remove_cref_t<decltype(g)>>::apply(g, strategy); is_first = false; return result; }, geometry)
311 Возвращает result
```

<a id="sym-1652453"></a>

## boost::geometry::resolve_dynamic::is_convex::apply::__anon6393d8520202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 305 · function

```
boost::geometry::resolve_dynamic::is_convex::apply::__anon6393d8520202(auto const& g)
```

Лямбда AST · строки 305–310

```
304 Захват лямбды — [&]
306 Записывает в result значение is_first && is_convex<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
308 Записывает в is_first значение false
309 Возвращает result
```

<a id="sym-1652454"></a>

## boost::geometry::is_convex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 319 · function

```
bool boost::geometry::is_convex(Geometry const & geometry)
```

AST · строки 319–325

```
321 Возвращает resolve_dynamic::is_convex < Geometry >::apply(geometry, geometry::default_strategy())
```

<a id="sym-1652455"></a>

## boost::geometry::is_convex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_convex.hpp, строка 329 · function

```
bool boost::geometry::is_convex(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 329–332

```
331 Возвращает resolve_dynamic::is_convex<Geometry>::apply(geometry, strategy)
```

<a id="sym-1652456"></a>

## boost::geometry::detail::is_empty::always_not_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 44 · function

```
bool boost::geometry::detail::is_empty::always_not_empty::apply(Geometry const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-1652457"></a>

## boost::geometry::detail::is_empty::range_is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 53 · function

```
bool boost::geometry::detail::is_empty::range_is_empty::apply(Range const & range)
```

Возвращает результат boost::empty с аргументами range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает boost::empty(range)
```

<a id="sym-1652458"></a>

## boost::geometry::detail::is_empty::polygon_is_empty::check_interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 62 · function

```
bool boost::geometry::detail::is_empty::polygon_is_empty::check_interior_rings(InteriorRings const & interior_rings)
```

AST · строки 62–66

```
64 Возвращает std::all_of(boost::begin(interior_rings), boost::end(interior_rings), []( auto const& range ){ return boost::empty(range); })
```

<a id="sym-1652459"></a>

## boost::geometry::detail::is_empty::polygon_is_empty::check_interior_rings::__anon35a911ee0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 65 · function

```
boost::geometry::detail::is_empty::polygon_is_empty::check_interior_rings::__anon35a911ee0102( auto const& range )
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает boost::empty(range)
```

<a id="sym-1652460"></a>

## boost::geometry::detail::is_empty::polygon_is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 70 · function

```
bool boost::geometry::detail::is_empty::polygon_is_empty::apply(Polygon const & polygon)
```

AST · строки 70–74

```
72 Возвращает boost::empty(exterior_ring(polygon)) && check_interior_rings(interior_rings(polygon))
```

<a id="sym-1652461"></a>

## boost::geometry::detail::is_empty::multi_is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 81 · function

```
bool boost::geometry::detail::is_empty::multi_is_empty::apply(MultiGeometry const & multigeometry)
```

AST · строки 81–86

```
83 Возвращает std::all_of(boost::begin(multigeometry), boost::end(multigeometry), []( auto const& range ){ return Policy::apply(range); })
```

<a id="sym-1652462"></a>

## boost::geometry::detail::is_empty::multi_is_empty::apply::__anon35a911ee0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 85 · function

```
boost::geometry::detail::is_empty::multi_is_empty::apply::__anon35a911ee0202( auto const& range )
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает Policy::apply(range)
```

<a id="sym-1652463"></a>

## boost::geometry::resolve_dynamic::is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 156 · function

```
bool boost::geometry::resolve_dynamic::is_empty::apply(Geometry const & geometry)
```

AST · строки 156–161

```
158 Вызывает concepts::check<Geometry const>()
160 Возвращает dispatch::is_empty<Geometry>::apply(geometry)
```

<a id="sym-1652464"></a>

## boost::geometry::resolve_dynamic::is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 167 · function

```
bool boost::geometry::resolve_dynamic::is_empty::apply(Geometry const & geometry)
```

AST · строки 167–175

```
169 Объявляет — bool result = true;
170 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = is_empty<util::remove_cref_t<decltype(g)>>::apply(g); }, geometry)
174 Возвращает result
```

<a id="sym-1652465"></a>

## boost::geometry::resolve_dynamic::is_empty::apply::__anon35a911ee0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 171 · function

```
boost::geometry::resolve_dynamic::is_empty::apply::__anon35a911ee0302(auto const& g)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [&]
172 Записывает в result значение is_empty<util::remove_cref_t<decltype(g)>>::apply(g)
```

<a id="sym-1652466"></a>

## boost::geometry::resolve_dynamic::is_empty::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 181 · function

```
bool boost::geometry::resolve_dynamic::is_empty::apply(Geometry const & geometry)
```

AST · строки 181–190

```
183 Объявляет — bool result = true;
184 Вызывает detail::visit_breadth_first([&](auto const& g) { result = is_empty<util::remove_cref_t<decltype(g)>>::apply(g); return result; }, geometry)
189 Возвращает result
```

<a id="sym-1652467"></a>

## boost::geometry::resolve_dynamic::is_empty::apply::__anon35a911ee0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 185 · function

```
boost::geometry::resolve_dynamic::is_empty::apply::__anon35a911ee0402(auto const& g)
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [&]
186 Записывает в result значение is_empty<util::remove_cref_t<decltype(g)>>::apply(g)
187 Возвращает result
```

<a id="sym-1652468"></a>

## boost::geometry::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/is_empty.hpp, строка 206 · function

```
bool boost::geometry::is_empty(Geometry const & geometry)
```

AST · строки 206–209

```
208 Возвращает resolve_dynamic::is_empty<Geometry>::apply(geometry)
```

<a id="sym-1652469"></a>

## boost::geometry::detail::length::segment_length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 65 · function

```
default_length_result<Segment>::type boost::geometry::detail::length::segment_length::apply(Segment const & segment,Strategies const & strategies)
```

AST · строки 65–71

```
67 Объявляет — point_type_t<Segment> p1, p2;
68 Вызывает geometry::detail::assign_point_from_index<0>(segment, p1)
69 Вызывает geometry::detail::assign_point_from_index<1>(segment, p2)
70 Возвращает strategies.distance(p1, p2).apply(p1, p2)
```

<a id="sym-1652470"></a>

## boost::geometry::detail::length::range_length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 87 · function

```
return_type boost::geometry::detail::length::range_length::apply(Range const & range,Strategies const & strategies)
```

AST · строки 87–106

```
89 Объявляет — return_type sum = return_type();
90 Объявляет — detail::closed_view<Range const> const view(range);
91 Объявляет — auto it = boost::begin(view);
92 Объявляет — auto const end = boost::end(view);
93 Если (it != end)
95   Объявляет — auto const strategy = strategies.distance(dummy_point(), dummy_point());
97   Цикл — for(auto previous = it++; it != end; ++previous, ++it)
101     Обновляет sum операцией += с strategy.apply(*previous, *it)
105 Возвращает sum
```

<a id="sym-1652471"></a>

## boost::geometry::dispatch::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 125 · function

```
return_type boost::geometry::dispatch::length::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 125–128

```
127 Возвращает calculate_null::apply<return_type>(geometry, strategy)
```

<a id="sym-1652472"></a>

## boost::geometry::dispatch::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 152 · function

```
default_length_result<MultiLinestring>::type boost::geometry::dispatch::length::apply(MultiLinestring const & multi,Strategy const & strategy)
```

AST · строки 152–164

```
154 Возвращает multi_sum::apply < typename default_length_result<MultiLinestring>::type, detail::length::range_length < typename boost::range_value<MultiLinestring>::type, closed // no need to close it explicitly > >(multi, strategy)
```

<a id="sym-1652473"></a>

## boost::geometry::resolve_strategy::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 183 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::length::apply(Geometry const & geometry,Strategies const & strategies)
```

AST · строки 183–186

```
185 Возвращает dispatch::length<Geometry>::apply(geometry, strategies)
```

<a id="sym-1652474"></a>

## boost::geometry::resolve_strategy::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 194 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::length::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 194–199

```
196 Объявляет — using strategies::length::services::strategy_converter;
197 Возвращает dispatch::length<Geometry>::apply( geometry, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652475"></a>

## boost::geometry::resolve_strategy::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 207 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::length::apply(Geometry const & geometry,default_strategy const &)
```

AST · строки 207–215

```
209 Операция — typedef typename strategies::length::services::default_strategy < Geometry >::type strategies_type;
214 Возвращает dispatch::length<Geometry>::apply(geometry, strategies_type())
```

<a id="sym-1652476"></a>

## boost::geometry::resolve_dynamic::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 228 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::length::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 228–231

```
230 Возвращает resolve_strategy::length<Strategy>::apply(geometry, strategy)
```

<a id="sym-1652477"></a>

## boost::geometry::resolve_dynamic::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 239 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::length::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 239–247

```
241 Объявляет — typename default_length_result<Geometry>::type result = 0;
242 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = length<util::remove_cref_t<decltype(g)>>::apply(g, strategy); }, geometry)
246 Возвращает result
```

<a id="sym-1652478"></a>

## boost::geometry::resolve_dynamic::length::apply::__anonac8f15a60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 243 · function

```
boost::geometry::resolve_dynamic::length::apply::__anonac8f15a60102(auto const& g)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&]
244 Записывает в result значение length<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
```

<a id="sym-1652479"></a>

## boost::geometry::resolve_dynamic::length::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 255 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::length::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 255–264

```
257 Объявляет — typename default_length_result<Geometry>::type result = 0;
258 Вызывает detail::visit_breadth_first([&](auto const& g) { result += length<util::remove_cref_t<decltype(g)>>::apply(g, strategy); return true; }, geometry)
263 Возвращает result
```

<a id="sym-1652480"></a>

## boost::geometry::resolve_dynamic::length::apply::__anonac8f15a60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 259 · function

```
boost::geometry::resolve_dynamic::length::apply::__anonac8f15a60202(auto const& g)
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [&]
260 Обновляет result операцией += с length<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
261 Возвращает true
```

<a id="sym-1652481"></a>

## boost::geometry::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 283 · function

```
default_length_result<Geometry>::type boost::geometry::length(Geometry const & geometry)
```

AST · строки 283–290

```
285 Вызывает concepts::check<Geometry const>()
289 Возвращает resolve_dynamic::length<Geometry>::apply(geometry, default_strategy())
```

<a id="sym-1652482"></a>

## boost::geometry::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/length.hpp, строка 309 · function

```
default_length_result<Geometry>::type boost::geometry::length(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 309–316

```
311 Вызывает concepts::check<Geometry const>()
315 Возвращает resolve_dynamic::length<Geometry>::apply(geometry, strategy)
```

<a id="sym-1652483"></a>

## boost::geometry::detail::line_interpolate::convert_and_push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 57 · function

```
void boost::geometry::detail::line_interpolate::convert_and_push_back::apply(Point const & p,Range & range)
```

AST · строки 57–62

```
59 Объявляет — typename boost::range_value<Range>::type p2;
60 Вызывает geometry::detail::conversion::convert_point_to_point(p, p2)
61 Вызывает range::push_back(range, p2)
```

<a id="sym-1652484"></a>

## boost::geometry::detail::line_interpolate::convert_and_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 68 · function

```
void boost::geometry::detail::line_interpolate::convert_and_assign::apply(Point1 const & p1,Point2 & p2)
```

Передаёт управление geometry::detail::conversion::convert_point_to_point с аргументами p1, p2. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает geometry::detail::conversion::convert_point_to_point(p1, p2)
```

<a id="sym-1652485"></a>

## boost::geometry::detail::line_interpolate::interpolate_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 90 · function

```
void boost::geometry::detail::line_interpolate::interpolate_range::apply(Range const & range,Distance const & max_distance,PointLike & pointlike,Strategies const & strategies)
```

AST с фрагментами · строки 90–160

```
95 Операция — typedef typename boost::range_value<Range const>::type point_t;
97 Объявляет — auto it = boost::begin(range);
98 Объявляет — auto const end = boost::end(range);
100 Если (it == end)
102   Вызывает BOOST_THROW_EXCEPTION(empty_input_exception())
103   Завершает вызов без значения
105 Если (max_distance <= 0)
107   Вызывает Policy::apply(*it, pointlike)
108   Завершает вызов без значения
111 Объявляет — auto const pp_strategy = strategies.distance(dummy_point(), dummy_point());
112 Объявляет — auto const strategy = strategies.line_interpolate(range);
114 Операция — typedef decltype(pp_strategy.apply( std::declval<point_t>(), std::declval<point_t>())) distance_type;
117 Объявляет — auto prev = it++;
118 Объявляет — distance_type repeated_distance = max_distance;
119 Объявляет — distance_type prev_distance = 0;
120 Объявляет — distance_type current_distance = 0;
121 Объявляет — point_t start_p = *prev;
123 Цикл — for ( ; it != end ; ++it)
125   Объявляет — distance_type dist = pp_strategy.apply(*prev, *it);
126   Записывает в current_distance значение prev_distance + dist
128   Цикл с условием — while (current_distance >= repeated_distance)
130     Объявляет — point_t p;
131     Объявляет — distance_type diff_distance = current_distance - prev_distance;
132     Вызывает BOOST_ASSERT(diff_distance != distance_type(0))
133     Вызывает strategy.apply(start_p, *it, (repeated_distance - prev_distance)/diff_distance, p, diff_distance)
137     Вызывает Policy::apply(p, pointlike)
138     Фрагмент с неоднозначным синтаксисом — if
138     Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (util::is_point<PointLike>::value)
142     Операция — else // else prevents unreachable code warning { start_p = p
145     Записывает в prev_distance значение repeated_distance
146     Обновляет repeated_distance операцией += с max_distance
149 Записывает в prev_distance значение current_distance
150 Записывает в prev значение it
151 Записывает в start_p значение *prev
```

<a id="sym-1652486"></a>

## boost::geometry::detail::line_interpolate::interpolate_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 167 · function

```
void boost::geometry::detail::line_interpolate::interpolate_segment::apply(Segment const & segment,Distance const & max_distance,Pointlike & point,Strategy const & strategy)
```

AST · строки 167–174

```
172 Вызывает interpolate_range<Policy>().apply(segment_view<Segment>(segment), max_distance, point, strategy)
```

<a id="sym-1652487"></a>

## boost::geometry::resolve_strategy::line_interpolate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 247 · function

```
void boost::geometry::resolve_strategy::line_interpolate::apply(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike,Strategies const & strategies)
```

AST · строки 247–256

```
252 Вызывает dispatch::line_interpolate < Geometry, Pointlike >::apply(geometry, max_distance, pointlike, strategies)
```

<a id="sym-1652488"></a>

## boost::geometry::resolve_strategy::line_interpolate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 263 · function

```
void boost::geometry::resolve_strategy::line_interpolate::apply(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike,Strategy const & strategy)
```

AST · строки 263–275

```
268 Объявляет — using strategies::line_interpolate::services::strategy_converter;
270 Вызывает dispatch::line_interpolate < Geometry, Pointlike >::apply(geometry, max_distance, pointlike, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652489"></a>

## boost::geometry::resolve_strategy::line_interpolate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 282 · function

```
void boost::geometry::resolve_strategy::line_interpolate::apply(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike,default_strategy)
```

AST · строки 282–296

```
287 Операция — typedef typename strategies::line_interpolate::services::default_strategy < Geometry >::type strategy_type;
292 Вызывает dispatch::line_interpolate < Geometry, Pointlike >::apply(geometry, max_distance, pointlike, strategy_type())
```

<a id="sym-1652490"></a>

## boost::geometry::resolve_variant::line_interpolate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 308 · function

```
void boost::geometry::resolve_variant::line_interpolate::apply(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike,Strategy const & strategy)
```

AST · строки 308–317

```
313 Возвращает resolve_strategy::line_interpolate < Strategy >::apply(geometry, max_distance, pointlike, strategy)
```

<a id="sym-1652491"></a>

## boost::geometry::resolve_variant::line_interpolate::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 329 · function

```
boost::geometry::resolve_variant::line_interpolate::visitor::visitor(Pointlike const & pointlike,Strategy const & strategy)
```

AST · строки 329–332

```
330 Инициализирует — : m_pointlike(pointlike) , m_strategy(strategy)
332 Пустое тело функции.
```

<a id="sym-1652492"></a>

## boost::geometry::resolve_variant::line_interpolate::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 335 · function

```
void boost::geometry::resolve_variant::line_interpolate::visitor::operator ()(Geometry const & geometry,Distance const & max_distance) const
```

AST · строки 335–339

```
337 Вызывает line_interpolate<Geometry>::apply(geometry, max_distance, m_pointlike, m_strategy)
```

<a id="sym-1652493"></a>

## boost::geometry::resolve_variant::line_interpolate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 344 · function

```
void boost::geometry::resolve_variant::line_interpolate::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & geometry,Distance const & max_distance,Pointlike & pointlike,Strategy const & strategy)
```

AST · строки 344–354

```
349 Вызывает boost::apply_visitor( visitor<Pointlike, Strategy>(pointlike, strategy), geometry, max_distance )
```

<a id="sym-1652494"></a>

## boost::geometry::line_interpolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 399 · function

```
void boost::geometry::line_interpolate(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike,Strategy const & strategy)
```

AST · строки 399–410

```
404 Вызывает concepts::check<Geometry const>()
408 Возвращает resolve_variant::line_interpolate<Geometry> ::apply(geometry, max_distance, pointlike, strategy)
```

<a id="sym-1652495"></a>

## boost::geometry::line_interpolate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/line_interpolate.hpp, строка 436 · function

```
void boost::geometry::line_interpolate(Geometry const & geometry,Distance const & max_distance,Pointlike & pointlike)
```

AST · строки 436–446

```
440 Вызывает concepts::check<Geometry const>()
444 Возвращает resolve_variant::line_interpolate<Geometry> ::apply(geometry, max_distance, pointlike, default_strategy())
```

<a id="sym-1652496"></a>

## boost::geometry::detail::make::make_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 52 · function

```
Geometry boost::geometry::detail::make::make_points(Range const & range)
```

AST · строки 52–59

```
54 Вызывает concepts::check<Geometry>()
56 Объявляет — Geometry geometry;
57 Вызывает geometry::append(geometry, range)
58 Возвращает geometry
```

<a id="sym-1652497"></a>

## boost::geometry::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 90 · function

```
Geometry boost::geometry::make(Type const & c1,Type const & c2)
```

AST · строки 90–102

```
92 Вызывает concepts::check<Geometry>()
94 Объявляет — Geometry geometry;
95 Вызывает dispatch::assign < tag_t<Geometry>, Geometry, geometry::dimension<Geometry>::type::value >::apply(geometry, c1, c2)
101 Возвращает geometry
```

<a id="sym-1652498"></a>

## boost::geometry::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 111 · function

```
Geometry boost::geometry::make(Type const & c1,Type const & c2)
```

AST · строки 111–118

```
113 Вызывает concepts::check<Geometry>()
117 Возвращает traits::make<Geometry>::apply(c1, c2)
```

<a id="sym-1652499"></a>

## boost::geometry::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 146 · function

```
Geometry boost::geometry::make(Type const & c1,Type const & c2,Type const & c3)
```

AST · строки 146–158

```
148 Вызывает concepts::check<Geometry>()
150 Объявляет — Geometry geometry;
151 Вызывает dispatch::assign < tag_t<Geometry>, Geometry, geometry::dimension<Geometry>::type::value >::apply(geometry, c1, c2, c3)
157 Возвращает geometry
```

<a id="sym-1652500"></a>

## boost::geometry::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 166 · function

```
Geometry boost::geometry::make(Type const & c1,Type const & c2,Type const & c3)
```

AST · строки 166–173

```
168 Вызывает concepts::check<Geometry>()
172 Возвращает traits::make<Geometry>::apply(c1, c2, c3)
```

<a id="sym-1652501"></a>

## boost::geometry::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 177 · function

```
Geometry boost::geometry::make(Type const & c1,Type const & c2,Type const & c3,Type const & c4)
```

AST · строки 177–189

```
179 Вызывает concepts::check<Geometry>()
181 Объявляет — Geometry geometry;
182 Вызывает dispatch::assign < tag_t<Geometry>, Geometry, geometry::dimension<Geometry>::type::value >::apply(geometry, c1, c2, c3, c4)
188 Возвращает geometry
```

<a id="sym-1652502"></a>

## boost::geometry::make_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 213 · function

```
Geometry boost::geometry::make_inverse()
```

AST · строки 213–224

```
215 Вызывает concepts::check<Geometry>()
217 Объявляет — Geometry geometry;
218 Вызывает dispatch::assign_inverse < tag_t<Geometry>, Geometry >::apply(geometry)
223 Возвращает geometry
```

<a id="sym-1652503"></a>

## boost::geometry::make_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/make.hpp, строка 234 · function

```
Geometry boost::geometry::make_zero()
```

AST · строки 234–245

```
236 Вызывает concepts::check<Geometry>()
238 Объявляет — Geometry geometry;
239 Вызывает dispatch::assign_zero < tag_t<Geometry>, Geometry >::apply(geometry)
244 Возвращает geometry
```

<a id="sym-1652504"></a>

## boost::geometry::detail::merge_elements::distribute_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 67 · function

```
void boost::geometry::detail::merge_elements::distribute_element(Geometry const & geometry,It it,PointLike &,Linear &,Areal & areal)
```

AST · строки 67–75

```
69 Объявляет — geometry::point_type_t<Geometry> point;
70 Если (geometry::point_on_border(point, geometry))
72   Операция — using point_t = typename Areal::value_type::first_type;
73   Вызывает areal.emplace_back(point_t(geometry::get<0>(point), geometry::get<1>(point)), it)
```

<a id="sym-1652505"></a>

## boost::geometry::detail::merge_elements::distribute_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 82 · function

```
void boost::geometry::detail::merge_elements::distribute_element(Geometry const & geometry,It it,PointLike &,Linear & linear,Areal &)
```

AST · строки 82–90

```
84 Объявляет — geometry::point_type_t<Geometry> point;
85 Если (geometry::point_on_border(point, geometry))
87   Операция — using point_t = typename Linear::value_type::first_type;
88   Вызывает linear.emplace_back(point_t(geometry::get<0>(point), geometry::get<1>(point)), it)
```

<a id="sym-1652506"></a>

## boost::geometry::detail::merge_elements::distribute_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 97 · function

```
void boost::geometry::detail::merge_elements::distribute_element(Geometry const & geometry,It it,PointLike & pointlike,Linear &,Areal &)
```

AST · строки 97–105

```
99 Объявляет — geometry::point_type_t<Geometry> point;
100 Если (geometry::point_on_border(point, geometry))
102   Операция — using point_t = typename Linear::value_type::first_type;
103   Вызывает pointlike.emplace_back(point_t(geometry::get<0>(point), geometry::get<1>(point)), it)
```

<a id="sym-1652507"></a>

## boost::geometry::detail::merge_elements::distribute_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 112 · function

```
void boost::geometry::detail::merge_elements::distribute_element(Geometry const &,It const &,PointLike const &,Linear const &,Areal const &)
```

AST · строки 112–113

```
113 Пустое тело функции.
```

<a id="sym-1652508"></a>

## boost::geometry::detail::merge_elements::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 121 · function

```
void boost::geometry::detail::merge_elements::convert(Geometry const & geometry,MultiGeometry & result)
```

Передаёт управление geometry::convert с аргументами geometry, result. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает geometry::convert(geometry, result)
```

<a id="sym-1652509"></a>

## boost::geometry::detail::merge_elements::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 131 · function

```
void boost::geometry::detail::merge_elements::convert(Geometry const &,MultiGeometry const &)
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-1652510"></a>

## boost::geometry::detail::merge_elements::union_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 140 · function

```
void boost::geometry::detail::merge_elements::union_(Geometry1 const & geometry1,Geometry2 const & geometry2,MultiGeometry & result,Strategy const & strategy)
```

Передаёт управление geometry::union_ с аргументами geometry1, geometry2, result, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает geometry::union_(geometry1, geometry2, result, strategy)
```

<a id="sym-1652511"></a>

## boost::geometry::detail::merge_elements::union_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 150 · function

```
void boost::geometry::detail::merge_elements::union_(Geometry1 const &,Geometry2 const &,MultiGeometry const &,Strategy const &)
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-1652512"></a>

## boost::geometry::detail::merge_elements::merge_data::merge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 157 · function

```
boost::geometry::detail::merge_elements::merge_data::merge_data(It first_,It last_)
```

AST · строки 157–159

```
158 Инициализирует — : first(first_), last(last_)
159 Пустое тело функции.
```

<a id="sym-1652513"></a>

## boost::geometry::detail::merge_elements::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 165 · function

```
void boost::geometry::detail::merge_elements::merge(RandomIt const first,RandomIt const last,MultiGeometry & out,Strategy const & strategy)
```

AST · строки 165–254

```
167 Объявляет — auto const size = last - first;
168 Если (size <= 0)
170   Завершает вызов без значения
173 Объявляет — auto const less = [](auto const& l, auto const& r) { return geometry::less<void, -1, Strategy>()(l.first, r.first); };
178 Объявляет — std::vector<merge_data<RandomIt>> stack_in;
179 Объявляет — std::vector<MultiGeometry> stack_out;
180 Вызывает stack_in.reserve(size / 2 + 1)
181 Вызывает stack_out.reserve(size / 2 + 1)
183 Вызывает stack_in.emplace_back(first, last)
185 Цикл с условием — while (! stack_in.empty())
187   Объявляет — auto & b = stack_in.back();
188   Если (! b.merge_results)
190     Объявляет — auto const s = b.last - b.first;
191     Если (s > 2)
193       Объявляет — RandomIt const mid = b.first + s / 2;
194       Вызывает std::nth_element(b.first, mid, b.last, less)
195       Объявляет — RandomIt const fir = b.first;
196       Объявляет — RandomIt const las = b.last;
197       Записывает в b.merge_results значение true
198       Вызывает stack_in.emplace_back(fir, mid)
199       Вызывает stack_in.emplace_back(mid, las)
201     Иначе
201       Если (s == 2)
203         Объявляет — MultiGeometry result;
215         Объявляет — MultiGeometry temp1, temp2;
216         Вызывает traits::iter_visit<GeometryCollection>::apply([&](auto const& g1) { merge_elements::convert(g1, temp1); }, b.first->second)
220         Вызывает traits::iter_visit<GeometryCollection>::apply([&](auto const& g2) { merge_elements::convert(g2, temp2); }, (b.first + 1)->second)
224         Вызывает geometry::union_(temp1, temp2, result, strategy)
226         Вызывает stack_out.push_back(std::move(result))
227         Вызывает stack_in.pop_back()
229       Иначе
229         Если (s == 1)
231           Объявляет — MultiGeometry result;
232           Вызывает traits::iter_visit<GeometryCollection>::apply([&](auto const& g) { merge_elements::convert(g, result); }, b.first->second)
236           Вызывает stack_out.push_back(std::move(result))
237           Вызывает stack_in.pop_back()
240   Иначе
240     Если (b.merge_results)
242       Объявляет — MultiGeometry m2 = std::move(stack_out.back());
243       Вызывает stack_out.pop_back()
244       Объявляет — MultiGeometry m1 = std::move(stack_out.back());
245       Вызывает stack_out.pop_back()
246       Объявляет — MultiGeometry result;
247       Вызывает geometry::union_(m1, m2, result, strategy)
248       Вызывает stack_out.push_back(std::move(result))
249       Вызывает stack_in.pop_back()
253 Записывает в out значение std::move(stack_out.back())
```

<a id="sym-1652514"></a>

## boost::geometry::detail::merge_elements::merge::__anond5793a100102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 174 · function

```
boost::geometry::detail::merge_elements::merge::__anond5793a100102(auto const& l, auto const& r)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает geometry::less<void, -1, Strategy>()(l.first, r.first)
```

<a id="sym-1652515"></a>

## boost::geometry::detail::merge_elements::merge::__anond5793a100202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 217 · function

```
boost::geometry::detail::merge_elements::merge::__anond5793a100202(auto const& g1)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [&]
218 Вызывает merge_elements::convert(g1, temp1)
```

<a id="sym-1652516"></a>

## boost::geometry::detail::merge_elements::merge::__anond5793a100302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 221 · function

```
boost::geometry::detail::merge_elements::merge::__anond5793a100302(auto const& g2)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [&]
222 Вызывает merge_elements::convert(g2, temp2)
```

<a id="sym-1652517"></a>

## boost::geometry::detail::merge_elements::merge::__anond5793a100402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 233 · function

```
boost::geometry::detail::merge_elements::merge::__anond5793a100402(auto const& g)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&]
234 Вызывает merge_elements::convert(g, result)
```

<a id="sym-1652518"></a>

## boost::geometry::detail::merge_elements::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 257 · function

```
void boost::geometry::detail::merge_elements::subtract(MultiGeometry & multi,Geometry const & geometry,Strategy const & strategy)
```

AST · строки 257–262

```
259 Объявляет — MultiGeometry temp;
260 Вызывает geometry::difference(multi, geometry, temp, strategy)
261 Записывает в multi значение std::move(temp)
```

<a id="sym-1652519"></a>

## boost::geometry::detail::merge_elements::merge_gc::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 267 · function

```
void boost::geometry::detail::merge_elements::merge_gc::apply(GeometryCollection const & geometry_collection,GeometryCollection & out,Strategy const & strategy)
```

AST · строки 267–336

```
271 Операция — using original_point_t = geometry::point_type_t<GeometryCollection>;
272 Операция — using iterator_t = typename boost::range_iterator<GeometryCollection const>::type;
273 Операция — using coor_t = geometry::coordinate_type_t<original_point_t>;
274 Операция — using cs_t = geometry::coordinate_system_t<original_point_t>;
275 Операция — using point_t = model::point<coor_t, 2, cs_t>;
277 Операция — using multi_point_t = typename util::sequence_find_if < typename traits::geometry_types<std::remove_const_t<GeometryCollection>>::type, util::is_multi_point >::type;
282 Операция — using multi_linestring_t = typename util::sequence_find_if < typename traits::geometry_types<std::remove_const_t<GeometryCollection>>::type, util::is_multi_linestring >::type;
287 Операция — using multi_polygon_t = typename util::sequence_find_if < typename traits::geometry_types<std::remove_const_t<GeometryCollection>>::type, util::is_multi_polygon >::type;
297 Объявляет — multi_point_t multi_point;
298 Объявляет — multi_linestring_t multi_linestring;
299 Объявляет — multi_polygon_t multi_polygon;
301 Объявляет — std::vector<std::pair<point_t, iterator_t>> pointlike;
302 Объявляет — std::vector<std::pair<point_t, iterator_t>> linear;
303 Объявляет — std::vector<std::pair<point_t, iterator_t>> areal;
305 Вызывает detail::visit_breadth_first_impl<true>::apply([&](auto const& g, auto it) { merge_elements::distribute_element(g, it, pointlike, linear, areal); return true; }, geometry_collection)
313 Вызывает merge<GeometryCollection>(pointlike.begin(), pointlike.end(), multi_point, strategy)
314 Вызывает merge<GeometryCollection>(linear.begin(), linear.end(), multi_linestring, strategy)
315 Вызывает merge<GeometryCollection>(areal.begin(), areal.end(), multi_polygon, strategy)
318 Вызывает subtract(multi_linestring, multi_polygon, strategy)
320 Вызывает subtract(multi_point, multi_polygon, strategy)
322 Вызывает subtract(multi_point, multi_linestring, strategy)
324 Если (! geometry::is_empty(multi_point))
326   Вызывает range::emplace_back(out, std::move(multi_point))
328 Если (! geometry::is_empty(multi_linestring))
330   Вызывает range::emplace_back(out, std::move(multi_linestring))
332 Если (! geometry::is_empty(multi_polygon))
334   Вызывает range::emplace_back(out, std::move(multi_polygon))
```

<a id="sym-1652520"></a>

## boost::geometry::detail::merge_elements::merge_gc::apply::__anond5793a100502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 306 · function

```
boost::geometry::detail::merge_elements::merge_gc::apply::__anond5793a100502(auto const& g, auto it)
```

Лямбда AST · строки 306–309

```
305 Захват лямбды — [&]
307 Вызывает merge_elements::distribute_element(g, it, pointlike, linear, areal)
308 Возвращает true
```

<a id="sym-1652521"></a>

## boost::geometry::resolve_strategy::merge_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 371 · function

```
void boost::geometry::resolve_strategy::merge_elements::apply(Geometry const & geometry,Geometry & out,Strategy const & strategy)
```

AST · строки 371–377

```
373 Вызывает dispatch::merge_elements < Geometry >::apply(geometry, out, strategy)
```

<a id="sym-1652522"></a>

## boost::geometry::resolve_strategy::merge_elements::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 384 · function

```
void boost::geometry::resolve_strategy::merge_elements::apply(Geometry const & geometry,Geometry & out,default_strategy)
```

AST · строки 384–395

```
386 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry, Geometry >::type;
391 Вызывает dispatch::merge_elements < Geometry >::apply(geometry, out, strategy_type())
```

<a id="sym-1652523"></a>

## boost::geometry::merge_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 402 · function

```
void boost::geometry::merge_elements(Geometry const & geometry,Geometry & out,Strategy const & strategy)
```

AST · строки 402–408

```
404 Вызывает resolve_strategy::merge_elements < Strategy >::apply(geometry, out, strategy)
```

<a id="sym-1652524"></a>

## boost::geometry::merge_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/merge_elements.hpp, строка 412 · function

```
void boost::geometry::merge_elements(Geometry const & geometry,Geometry & out)
```

AST · строки 412–418

```
414 Вызывает resolve_strategy::merge_elements < default_strategy >::apply(geometry, out, default_strategy())
```

<a id="sym-1652525"></a>

## boost::geometry::dispatch::num_geometries::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_geometries.hpp, строка 69 · function

```
std::size_t boost::geometry::dispatch::num_geometries::apply(MultiGeometry const & multi_geometry)
```

Возвращает результат boost::size с аргументами multi_geometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает boost::size(multi_geometry)
```

<a id="sym-1652526"></a>

## boost::geometry::resolve_variant::num_geometries::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_geometries.hpp, строка 86 · function

```
std::size_t boost::geometry::resolve_variant::num_geometries::apply(Geometry const & geometry)
```

AST · строки 86–91

```
88 Вызывает concepts::check<Geometry const>()
90 Возвращает dispatch::num_geometries<Geometry>::apply(geometry)
```

<a id="sym-1652527"></a>

## boost::geometry::resolve_variant::num_geometries::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_geometries.hpp, строка 100 · function

```
std::size_t boost::geometry::resolve_variant::num_geometries::visitor::operator ()(Geometry const & geometry) const
```

AST · строки 100–103

```
102 Возвращает num_geometries<Geometry>::apply(geometry)
```

<a id="sym-1652528"></a>

## boost::geometry::resolve_variant::num_geometries::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_geometries.hpp, строка 107 · function

```
std::size_t boost::geometry::resolve_variant::num_geometries::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & geometry)
```

AST · строки 107–110

```
109 Возвращает boost::apply_visitor(visitor(), geometry)
```

<a id="sym-1652529"></a>

## boost::geometry::num_geometries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_geometries.hpp, строка 127 · function

```
std::size_t boost::geometry::num_geometries(Geometry const & geometry)
```

AST · строки 127–130

```
129 Возвращает resolve_variant::num_geometries<Geometry>::apply(geometry)
```

<a id="sym-1652530"></a>

## boost::geometry::dispatch::num_interior_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_interior_rings.hpp, строка 59 · function

```
std::size_t boost::geometry::dispatch::num_interior_rings::apply(Polygon const & polygon)
```

AST · строки 59–62

```
61 Возвращает boost::size(geometry::interior_rings(polygon))
```

<a id="sym-1652531"></a>

## boost::geometry::resolve_variant::num_interior_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_interior_rings.hpp, строка 89 · function

```
std::size_t boost::geometry::resolve_variant::num_interior_rings::apply(Geometry const & geometry)
```

AST · строки 89–94

```
91 Вызывает concepts::check<Geometry const>()
93 Возвращает dispatch::num_interior_rings<Geometry>::apply(geometry)
```

<a id="sym-1652532"></a>

## boost::geometry::resolve_variant::num_interior_rings::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_interior_rings.hpp, строка 103 · function

```
std::size_t boost::geometry::resolve_variant::num_interior_rings::visitor::operator ()(Geometry const & geometry) const
```

AST · строки 103–106

```
105 Возвращает num_interior_rings<Geometry>::apply(geometry)
```

<a id="sym-1652533"></a>

## boost::geometry::resolve_variant::num_interior_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_interior_rings.hpp, строка 110 · function

```
std::size_t boost::geometry::resolve_variant::num_interior_rings::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & geometry)
```

AST · строки 110–113

```
112 Возвращает boost::apply_visitor(visitor(), geometry)
```

<a id="sym-1652534"></a>

## boost::geometry::num_interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_interior_rings.hpp, строка 133 · function

```
std::size_t boost::geometry::num_interior_rings(Geometry const & geometry)
```

AST · строки 133–136

```
135 Возвращает resolve_variant::num_interior_rings<Geometry>::apply(geometry)
```

<a id="sym-1652535"></a>

## boost::geometry::detail::num_points::range_count::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 63 · function

```
std::size_t boost::geometry::detail::num_points::range_count::apply(Range const & range)
```

AST · строки 63–74

```
65 Объявляет — std::size_t n = boost::size(range);
66 Если (AddForOpen && n > 0 && geometry::closure<Range>::value == open )
71   Возвращает n + 1
73 Возвращает n
```

<a id="sym-1652536"></a>

## boost::geometry::resolve_dynamic::num_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 145 · function

```
std::size_t boost::geometry::resolve_dynamic::num_points::apply(Geometry const & geometry,bool add_for_open)
```

AST · строки 145–152

```
147 Вызывает concepts::check<Geometry const>()
149 Возвращает add_for_open ? dispatch::num_points<Geometry, true>::apply(geometry) : dispatch::num_points<Geometry, false>::apply(geometry)
```

<a id="sym-1652537"></a>

## boost::geometry::resolve_dynamic::num_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 158 · function

```
std::size_t boost::geometry::resolve_dynamic::num_points::apply(Geometry const & geometry,bool add_for_open)
```

AST · строки 158–166

```
160 Объявляет — std::size_t result = 0;
161 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = num_points<util::remove_cref_t<decltype(g)>>::apply(g, add_for_open); }, geometry)
165 Возвращает result
```

<a id="sym-1652538"></a>

## boost::geometry::resolve_dynamic::num_points::apply::__anon5e51ba300102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 162 · function

```
boost::geometry::resolve_dynamic::num_points::apply::__anon5e51ba300102(auto const& g)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [&]
163 Записывает в result значение num_points<util::remove_cref_t<decltype(g)>>::apply(g, add_for_open)
```

<a id="sym-1652539"></a>

## boost::geometry::resolve_dynamic::num_points::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 173 · function

```
std::size_t boost::geometry::resolve_dynamic::num_points::apply(Geometry const & geometry,bool add_for_open)
```

AST · строки 173–182

```
175 Объявляет — std::size_t result = 0;
176 Вызывает detail::visit_breadth_first([&](auto const& g) { result += num_points<util::remove_cref_t<decltype(g)>>::apply(g, add_for_open); return true; }, geometry)
181 Возвращает result
```

<a id="sym-1652540"></a>

## boost::geometry::resolve_dynamic::num_points::apply::__anon5e51ba300202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 177 · function

```
boost::geometry::resolve_dynamic::num_points::apply::__anon5e51ba300202(auto const& g)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [&]
178 Обновляет result операцией += с num_points<util::remove_cref_t<decltype(g)>>::apply(g, add_for_open)
179 Возвращает true
```

<a id="sym-1652541"></a>

## boost::geometry::num_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_points.hpp, строка 201 · function

```
std::size_t boost::geometry::num_points(Geometry const & geometry,bool add_for_open=false)
```

AST · строки 201–204

```
203 Возвращает resolve_dynamic::num_points<Geometry>::apply(geometry, add_for_open)
```

<a id="sym-1652542"></a>

## boost::geometry::detail::num_segments::range_count::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 43 · function

```
std::size_t boost::geometry::detail::num_segments::range_count::apply(Range const & range)
```

AST · строки 43–57

```
45 Объявляет — std::size_t n = boost::size(range);
46 Если ( n <= 1 )
48   Возвращает 0
51 Возвращает geometry::closure<Range>::value == open ? n : static_cast<std::size_t>(n - 1)
```

<a id="sym-1652543"></a>

## boost::geometry::resolve_dynamic::num_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 146 · function

```
std::size_t boost::geometry::resolve_dynamic::num_segments::apply(Geometry const & geometry)
```

AST · строки 146–151

```
148 Вызывает concepts::check<Geometry const>()
150 Возвращает dispatch::num_segments<Geometry>::apply(geometry)
```

<a id="sym-1652544"></a>

## boost::geometry::resolve_dynamic::num_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 158 · function

```
std::size_t boost::geometry::resolve_dynamic::num_segments::apply(Geometry const & geometry)
```

AST · строки 158–166

```
160 Объявляет — std::size_t result = 0;
161 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = num_segments<util::remove_cref_t<decltype(g)>>::apply(g); }, geometry)
165 Возвращает result
```

<a id="sym-1652545"></a>

## boost::geometry::resolve_dynamic::num_segments::apply::__anon657fb2f90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 162 · function

```
boost::geometry::resolve_dynamic::num_segments::apply::__anon657fb2f90102(auto const& g)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [&]
163 Записывает в result значение num_segments<util::remove_cref_t<decltype(g)>>::apply(g)
```

<a id="sym-1652546"></a>

## boost::geometry::resolve_dynamic::num_segments::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 173 · function

```
std::size_t boost::geometry::resolve_dynamic::num_segments::apply(Geometry const & geometry)
```

AST · строки 173–182

```
175 Объявляет — std::size_t result = 0;
176 Вызывает detail::visit_breadth_first([&](auto const& g) { result += num_segments<util::remove_cref_t<decltype(g)>>::apply(g); return true; }, geometry)
181 Возвращает result
```

<a id="sym-1652547"></a>

## boost::geometry::resolve_dynamic::num_segments::apply::__anon657fb2f90202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 177 · function

```
boost::geometry::resolve_dynamic::num_segments::apply::__anon657fb2f90202(auto const& g)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [&]
178 Обновляет result операцией += с num_segments<util::remove_cref_t<decltype(g)>>::apply(g)
179 Возвращает true
```

<a id="sym-1652548"></a>

## boost::geometry::num_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/num_segments.hpp, строка 201 · function

```
std::size_t boost::geometry::num_segments(Geometry const & geometry)
```

AST · строки 201–204

```
203 Возвращает resolve_dynamic::num_segments<Geometry>::apply(geometry)
```

<a id="sym-1652549"></a>

## boost::geometry::dispatch::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 60 · function

```
return_type boost::geometry::dispatch::perimeter::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 60–63

```
62 Возвращает calculate_null::apply<return_type>(geometry, strategy)
```

<a id="sym-1652550"></a>

## boost::geometry::dispatch::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 86 · function

```
return_type boost::geometry::dispatch::perimeter::apply(Polygon const & polygon,Strategy const & strategy)
```

AST · строки 86–89

```
88 Возвращает calculate_polygon_sum::apply<return_type, policy>(polygon, strategy)
```

<a id="sym-1652551"></a>

## boost::geometry::dispatch::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 98 · function

```
return_type boost::geometry::dispatch::perimeter::apply(MultiPolygon const & multi,Strategy const & strategy)
```

AST · строки 98–105

```
100 Возвращает multi_sum::apply < return_type, perimeter<typename boost::range_value<MultiPolygon>::type> >(multi, strategy)
```

<a id="sym-1652552"></a>

## boost::geometry::resolve_strategy::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 126 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::perimeter::apply(Geometry const & geometry,Strategies const & strategies)
```

AST · строки 126–129

```
128 Возвращает dispatch::perimeter<Geometry>::apply(geometry, strategies)
```

<a id="sym-1652553"></a>

## boost::geometry::resolve_strategy::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 137 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::perimeter::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 137–142

```
139 Объявляет — using strategies::length::services::strategy_converter;
140 Возвращает dispatch::perimeter<Geometry>::apply( geometry, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652554"></a>

## boost::geometry::resolve_strategy::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 150 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_strategy::perimeter::apply(Geometry const & geometry,default_strategy const &)
```

AST · строки 150–158

```
152 Операция — typedef typename strategies::length::services::default_strategy < Geometry >::type strategies_type;
157 Возвращает dispatch::perimeter<Geometry>::apply(geometry, strategies_type())
```

<a id="sym-1652555"></a>

## boost::geometry::resolve_dynamic::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 171 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::perimeter::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 171–175

```
173 Вызывает concepts::check<Geometry const>()
174 Возвращает resolve_strategy::perimeter<Strategy>::apply(geometry, strategy)
```

<a id="sym-1652556"></a>

## boost::geometry::resolve_dynamic::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 183 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::perimeter::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 183–191

```
185 Объявляет — typename default_length_result<Geometry>::type result = 0;
186 Вызывает traits::visit<Geometry>::apply([&](auto const& g) { result = perimeter<util::remove_cref_t<decltype(g)>>::apply(g, strategy); }, geometry)
190 Возвращает result
```

<a id="sym-1652557"></a>

## boost::geometry::resolve_dynamic::perimeter::apply::__anon0e546fb10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 187 · function

```
boost::geometry::resolve_dynamic::perimeter::apply::__anon0e546fb10102(auto const& g)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [&]
188 Записывает в result значение perimeter<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
```

<a id="sym-1652558"></a>

## boost::geometry::resolve_dynamic::perimeter::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 199 · function

```
default_length_result<Geometry>::type boost::geometry::resolve_dynamic::perimeter::apply(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 199–208

```
201 Объявляет — typename default_length_result<Geometry>::type result = 0;
202 Вызывает detail::visit_breadth_first([&](auto const& g) { result += perimeter<util::remove_cref_t<decltype(g)>>::apply(g, strategy); return true; }, geometry)
207 Возвращает result
```

<a id="sym-1652559"></a>

## boost::geometry::resolve_dynamic::perimeter::apply::__anon0e546fb10202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 203 · function

```
boost::geometry::resolve_dynamic::perimeter::apply::__anon0e546fb10202(auto const& g)
```

Лямбда AST · строки 203–206

```
202 Захват лямбды — [&]
204 Обновляет result операцией += с perimeter<util::remove_cref_t<decltype(g)>>::apply(g, strategy)
205 Возвращает true
```

<a id="sym-1652560"></a>

## boost::geometry::perimeter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 231 · function

```
default_length_result<Geometry>::type boost::geometry::perimeter(Geometry const & geometry)
```

AST · строки 231–236

```
235 Возвращает resolve_dynamic::perimeter<Geometry>::apply(geometry, default_strategy())
```

<a id="sym-1652561"></a>

## boost::geometry::perimeter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/perimeter.hpp, строка 253 · function

```
default_length_result<Geometry>::type boost::geometry::perimeter(Geometry const & geometry,Strategy const & strategy)
```

AST · строки 253–258

```
257 Возвращает resolve_dynamic::perimeter<Geometry>::apply(geometry, strategy)
```

<a id="sym-1652562"></a>

## boost::geometry::detail::point_on_surface::specific_coordinate_first::specific_coordinate_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 46 · function

```
boost::geometry::detail::point_on_surface::specific_coordinate_first::specific_coordinate_first(CoordinateType value_to_be_skipped)
```

AST · строки 46–48

```
47 Инициализирует — : m_value_to_be_first(value_to_be_skipped)
48 Пустое тело функции.
```

<a id="sym-1652563"></a>

## boost::geometry::detail::point_on_surface::specific_coordinate_first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 51 · function

```
bool boost::geometry::detail::point_on_surface::specific_coordinate_first::operator ()(Point const & lhs,Point const & rhs)
```

AST · строки 51–72

```
53 Объявляет — CoordinateType const lh = geometry::get<Dimension>(lhs);
54 Объявляет — CoordinateType const rh = geometry::get<Dimension>(rhs);
59 Если (geometry::math::equals(rh, m_value_to_be_first))
62   Возвращает false
65 Если (geometry::math::equals(lh, m_value_to_be_first))
68   Возвращает true
71 Возвращает lh < rh
```

<a id="sym-1652564"></a>

## boost::geometry::detail::point_on_surface::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 76 · function

```
bool boost::geometry::detail::point_on_surface::max_value(Collection const & collection,Value & the_max,Predicate const & predicate)
```

AST · строки 76–92

```
78 Объявляет — bool first = true;
79 Перебор — for (auto const& item : collection)
81   Если (! item.empty())
83     Объявляет — Value the_value = geometry::get<Dimension>(*std::max_element(item.begin(), item.end(), predicate));
84     Если (first || the_value > the_max)
86       Записывает в the_max значение the_value
87       Записывает в first значение false
91 Возвращает ! first
```

<a id="sym-1652565"></a>

## boost::geometry::detail::point_on_surface::select_below::select_below

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 99 · function

```
boost::geometry::detail::point_on_surface::select_below::select_below(Value const & v)
```

AST · строки 99–101

```
100 Инициализирует — : m_value(v)
101 Пустое тело функции.
```

<a id="sym-1652566"></a>

## boost::geometry::detail::point_on_surface::select_below::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 104 · function

```
bool boost::geometry::detail::point_on_surface::select_below::operator ()(Intruder const & intruder) const
```

AST · строки 104–112

```
106 Если (intruder.empty())
108   Возвращает true
110 Объявляет — Value max = geometry::get<Dimension>(*std::max_element(intruder.begin(), intruder.end(), detail::extreme_points::compare<Dimension>()));
111 Возвращает geometry::math::equals(max, m_value) || max < m_value
```

<a id="sym-1652567"></a>

## boost::geometry::detail::point_on_surface::adapt_base::adapt_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 119 · function

```
boost::geometry::detail::point_on_surface::adapt_base::adapt_base(Value const & v)
```

AST · строки 119–121

```
120 Инициализирует — : m_value(v)
121 Пустое тело функции.
```

<a id="sym-1652568"></a>

## boost::geometry::detail::point_on_surface::adapt_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 124 · function

```
void boost::geometry::detail::point_on_surface::adapt_base::operator ()(Intruder & intruder) const
```

AST · строки 124–130

```
126 Если (intruder.size() >= 3)
128   Вызывает detail::extreme_points::move_along_vector<Dimension>(intruder, m_value)
```

<a id="sym-1652569"></a>

## boost::geometry::detail::point_on_surface::min_of_intruder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 137 · function

```
bool boost::geometry::detail::point_on_surface::min_of_intruder::operator ()(Intruder const & lhs,Intruder const & rhs) const
```

AST · строки 137–142

```
139 Объявляет — Value lhs_min = geometry::get<Dimension>(*std::min_element(lhs.begin(), lhs.end(), detail::extreme_points::compare<Dimension>()));
140 Объявляет — Value rhs_min = geometry::get<Dimension>(*std::min_element(rhs.begin(), rhs.end(), detail::extreme_points::compare<Dimension>()));
141 Возвращает lhs_min < rhs_min
```

<a id="sym-1652570"></a>

## boost::geometry::detail::point_on_surface::calculate_average

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 147 · function

```
void boost::geometry::detail::point_on_surface::calculate_average(Point & point,std::vector<P> const & points)
```

AST · строки 147–163

```
149 Операция — using coordinate_type = geometry::coordinate_type_t<Point>;
151 Объявляет — coordinate_type x = 0;
152 Объявляет — coordinate_type y = 0;
154 Перебор — for (auto const& p : points)
156   Обновляет x операцией += с geometry::get<0>(p)
157   Обновляет y операцией += с geometry::get<1>(p)
160 Объявляет — signed_size_type const count = points.size();
161 Вызывает geometry::set<0>(point, x / count)
162 Вызывает geometry::set<1>(point, y / count)
```

<a id="sym-1652571"></a>

## boost::geometry::detail::point_on_surface::replace_extremes_for_self_tangencies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 167 · function

```
void boost::geometry::detail::point_on_surface::replace_extremes_for_self_tangencies(Extremes & extremes,Intruders & intruders,CoordinateType const & max_intruder)
```

AST · строки 167–234

```
200 Объявляет — CoordinateType penultimate_value;
201 Объявляет — specific_coordinate_first<CoordinateType, Dimension> pu_compare(max_intruder);
202 Если (max_value<Dimension>(intruders, penultimate_value, pu_compare))
205   Объявляет — select_below<Dimension, CoordinateType> predicate(penultimate_value);
206   Вызывает intruders.erase ( std::remove_if(boost::begin(intruders), boost::end(intruders), predicate), boost::end(intruders) )
211   Объявляет — adapt_base<Dimension, CoordinateType> fe_predicate(penultimate_value);
213   Вызывает std::for_each(boost::begin(intruders), boost::end(intruders), fe_predicate)
216   Вызывает detail::extreme_points::move_along_vector<Dimension>(extremes, penultimate_value)
219 Вызывает std::sort(boost::begin(intruders), boost::end(intruders), min_of_intruder<1 - Dimension, CoordinateType>())
221 Объявляет — Extremes triangle;
222 Вызывает triangle.reserve(3)
225 Вызывает std::copy(extremes.begin(), extremes.begin() + 2, std::back_inserter(triangle))
226 Вызывает triangle.push_back(intruders.front().back())
233 Записывает в extremes значение triangle
```

<a id="sym-1652572"></a>

## boost::geometry::detail::point_on_surface::calculate_point_on_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 237 · function

```
bool boost::geometry::detail::point_on_surface::calculate_point_on_surface(Geometry const & geometry,Point & point,SideStrategy const & strategy)
```

AST · строки 237–276

```
240 Операция — using point_type = geometry::point_type_t<Geometry>;
241 Операция — using coordinate_type = geometry::coordinate_type_t<Geometry>;
242 Объявляет — std::vector<point_type> extremes;
244 Операция — typedef std::vector<std::vector<point_type> > intruders_type;
245 Объявляет — intruders_type intruders;
246 Вызывает geometry::extreme_points<Dimension>(geometry, extremes, intruders, strategy)
248 Если (extremes.size() < 3)
250   Возвращает false
254 Если (! intruders.empty())
256   Объявляет — coordinate_type max_intruder;
257   Объявляет — detail::extreme_points::compare<Dimension> compare;
258   Если (max_value<Dimension>(intruders, max_intruder, compare))
260     Объявляет — coordinate_type max_extreme = geometry::get<Dimension>(*std::max_element(extremes.begin(), extremes.end(), detail::extreme_points::compare<Dimension>()));
261     Если (max_extreme > max_intruder)
263       Вызывает detail::extreme_points::move_along_vector<Dimension>(extremes, max_intruder)
265     Иначе
267       Вызывает replace_extremes_for_self_tangencies<Dimension>(extremes, intruders, max_intruder)
273 Вызывает calculate_average(point, extremes)
275 Возвращает true
```

<a id="sym-1652573"></a>

## boost::geometry::point_on_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 290 · function

```
void boost::geometry::point_on_surface(Geometry const & geometry,Point & point,SideStrategy const & strategy)
```

AST · строки 290–302

```
293 Вызывает concepts::check<Point>()
294 Вызывает concepts::check<Geometry const>()
297 Если (! detail::point_on_surface::calculate_point_on_surface<1>(geometry, point, strategy))
300   Вызывает detail::point_on_surface::calculate_point_on_surface<0>(geometry, point, strategy)
```

<a id="sym-1652574"></a>

## boost::geometry::point_on_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 311 · function

```
void boost::geometry::point_on_surface(Geometry const & geometry,Point & point)
```

AST · строки 311–319

```
313 Операция — using strategy_type = typename strategy::side::services::default_strategy < cs_tag_t<Geometry> >::type;
318 Вызывает point_on_surface(geometry, point, strategy_type())
```

<a id="sym-1652575"></a>

## boost::geometry::return_point_on_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 331 · function

```
geometry::point_type_t<Geometry> boost::geometry::return_point_on_surface(Geometry const & geometry,SideStrategy const & strategy)
```

AST · строки 331–336

```
333 Объявляет — geometry::point_type_t<Geometry> result;
334 Вызывает geometry::point_on_surface(geometry, result, strategy)
335 Возвращает result
```

<a id="sym-1652576"></a>

## boost::geometry::return_point_on_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/point_on_surface.hpp, строка 346 · function

```
geometry::point_type_t<Geometry> boost::geometry::return_point_on_surface(Geometry const & geometry)
```

AST · строки 346–351

```
348 Объявляет — geometry::point_type_t<Geometry> result;
349 Вызывает geometry::point_on_surface(geometry, result)
350 Возвращает result
```

<a id="sym-1652577"></a>

## boost::geometry::detail::remove_spikes::range_remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 69 · function

```
void boost::geometry::detail::remove_spikes::range_remove_spikes::apply(Range & range,SideStrategy const & strategy)
```

AST с фрагментами · строки 69–160

```
71 Объявляет — std::size_t const n = boost::size(range);
72 Объявляет — std::size_t const min_num_points = core_detail::closure::minimum_ring_size < geometry::closure<Range>::value >::value - 1;
76 Если (n < min_num_points)
78   Завершает вызов без значения
81 Объявляет — std::vector<point_type_t<Range>> cleaned;
82 Вызывает cleaned.reserve(n)
84 Перебор — for (auto const& p : range)
87   Вызывает cleaned.push_back(p)
89   Цикл с условием — while(cleaned.size() >= 3 && detail::is_spike_or_equal(range::at(cleaned, cleaned.size() - 3), range::at(cleaned, cleaned.size() - 2), range::back(cleaned), strategy))
96     Вызывает cleaned.erase(cleaned.end() - 2)
100 Объявляет — auto cleaned_b = cleaned.begin();
101 Объявляет — auto cleaned_e = cleaned.end();
102 Объявляет — std::size_t cleaned_count = cleaned.size();
105 Фрагмент с неоднозначным синтаксисом — if
105 Вызывает BOOST_GEOMETRY_CONSTEXPR (geometry::closure<Range>::value == geometry::closed)
107 Операция — --cleaned_e
108 Операция — --cleaned_count
111 Объявляет — bool found = false;
112 Тело цикла — do
114   Записывает в found значение false
116   Цикл с условием — while(cleaned_count >= 3 && detail::is_spike_or_equal(*(cleaned_e - 2), // prev *(cleaned_e - 1), // back *(cleaned_b), // front strategy))
122     Операция — --cleaned_e
123     Операция — --cleaned_count
124     Записывает в found значение true
127   Цикл с условием — while(cleaned_count >= 3 && detail::is_spike_or_equal(*(cleaned_e - 1), // back *(cleaned_b), // front *(cleaned_b + 1), // next strategy))
133     Операция — ++cleaned_b
134     Операция — --cleaned_count
135     Записывает в found значение true
112 Условие продолжения — (found)
140 Если (cleaned_count == 2)
144   Операция — --cleaned_e
149 Фрагмент с неоднозначным синтаксисом — if BOOST_GEOMETRY_CONSTEXPR (geometry::closure<Range>::value == geometry::closed) {
151 Вызывает BOOST_GEOMETRY_ASSERT(cleaned_e != cleaned.end())
152 Записывает в *cleaned_e значение *cleaned_b
153 Операция — ++cleaned_e
```

<a id="sym-1652578"></a>

## boost::geometry::detail::remove_spikes::polygon_remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 167 · function

```
void boost::geometry::detail::remove_spikes::polygon_remove_spikes::apply(Polygon & polygon,SideStrategy const & strategy)
```

AST · строки 167–178

```
169 Операция — typedef range_remove_spikes per_range;
170 Вызывает per_range::apply(exterior_ring(polygon), strategy)
172 Объявляет — auto&& rings = interior_rings(polygon);
174 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
176   Вызывает per_range::apply(*it, strategy)
```

<a id="sym-1652579"></a>

## boost::geometry::detail::remove_spikes::multi_remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 186 · function

```
void boost::geometry::detail::remove_spikes::multi_remove_spikes::apply(MultiGeometry & multi,SideStrategy const & strategy)
```

AST · строки 186–192

```
188 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
190   Вызывает SingleVersion::apply(*it, strategy)
```

<a id="sym-1652580"></a>

## boost::geometry::dispatch::remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 214 · function

```
void boost::geometry::dispatch::remove_spikes::apply(Geometry &,SideStrategy const &)
```

AST · строки 214–215

```
215 Пустое тело функции.
```

<a id="sym-1652581"></a>

## boost::geometry::resolve_variant::remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 251 · function

```
void boost::geometry::resolve_variant::remove_spikes::apply(Geometry & geometry,Strategy const & strategy)
```

AST · строки 251–255

```
253 Вызывает concepts::check<Geometry>()
254 Вызывает dispatch::remove_spikes<Geometry>::apply(geometry, strategy)
```

<a id="sym-1652582"></a>

## boost::geometry::resolve_variant::remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 257 · function

```
void boost::geometry::resolve_variant::remove_spikes::apply(Geometry & geometry,geometry::default_strategy const &)
```

AST · строки 257–265

```
259 Операция — using side_strategy = typename strategy::side::services::default_strategy < cs_tag_t<Geometry> >::type;
264 Вызывает apply(geometry, side_strategy())
```

<a id="sym-1652583"></a>

## boost::geometry::resolve_variant::remove_spikes::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 276 · function

```
boost::geometry::resolve_variant::remove_spikes::visitor::visitor(Strategy const & strategy)
```

AST · строки 276–276

```
276 Инициализирует — : m_strategy(strategy)
276 Пустое тело функции.
```

<a id="sym-1652584"></a>

## boost::geometry::resolve_variant::remove_spikes::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 279 · function

```
void boost::geometry::resolve_variant::remove_spikes::visitor::operator ()(Geometry & geometry) const
```

AST · строки 279–282

```
281 Вызывает remove_spikes<Geometry>::apply(geometry, m_strategy)
```

<a id="sym-1652585"></a>

## boost::geometry::resolve_variant::remove_spikes::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 286 · function

```
void boost::geometry::resolve_variant::remove_spikes::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & geometry,Strategy const & strategy)
```

AST · строки 286–290

```
289 Вызывает boost::apply_visitor(visitor<Strategy>(strategy), geometry)
```

<a id="sym-1652586"></a>

## boost::geometry::remove_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 302 · function

```
void boost::geometry::remove_spikes(Geometry & geometry)
```

AST · строки 302–305

```
304 Вызывает resolve_variant::remove_spikes<Geometry>::apply(geometry, geometry::default_strategy())
```

<a id="sym-1652587"></a>

## boost::geometry::remove_spikes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/remove_spikes.hpp, строка 315 · function

```
void boost::geometry::remove_spikes(Geometry & geometry,Strategy const & strategy)
```

AST · строки 315–318

```
317 Вызывает resolve_variant::remove_spikes<Geometry>::apply(geometry, strategy)
```

<a id="sym-1652588"></a>

## boost::geometry::detail::reverse::range_reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 49 · function

```
void boost::geometry::detail::reverse::range_reverse::apply(Range & range)
```

AST · строки 49–52

```
51 Вызывает std::reverse(boost::begin(range), boost::end(range))
```

<a id="sym-1652589"></a>

## boost::geometry::detail::reverse::polygon_reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 59 · function

```
void boost::geometry::detail::reverse::polygon_reverse::apply(Polygon & polygon)
```

AST · строки 59–69

```
61 Вызывает range_reverse::apply(exterior_ring(polygon))
63 Объявляет — auto&& rings = interior_rings(polygon);
64 Объявляет — auto const end = boost::end(rings);
65 Цикл — for (auto it = boost::begin(rings); it != end; ++it)
67   Вызывает range_reverse::apply(*it)
```

<a id="sym-1652590"></a>

## boost::geometry::dispatch::reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 85 · function

```
void boost::geometry::dispatch::reverse::apply(Geometry &)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-1652591"></a>

## boost::geometry::resolve_dynamic::reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 131 · function

```
void boost::geometry::resolve_dynamic::reverse::apply(Geometry & geometry)
```

AST · строки 131–135

```
133 Вызывает concepts::check<Geometry>()
134 Вызывает dispatch::reverse<Geometry>::apply(geometry)
```

<a id="sym-1652592"></a>

## boost::geometry::resolve_dynamic::reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 141 · function

```
void boost::geometry::resolve_dynamic::reverse::apply(Geometry & geometry)
```

AST · строки 141–147

```
143 Вызывает traits::visit<Geometry>::apply([](auto & g) { reverse<util::remove_cref_t<decltype(g)>>::apply(g); }, geometry)
```

<a id="sym-1652593"></a>

## boost::geometry::resolve_dynamic::reverse::apply::__anonad7581c00102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 144 · function

```
boost::geometry::resolve_dynamic::reverse::apply::__anonad7581c00102(auto & g)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Вызывает reverse<util::remove_cref_t<decltype(g)>>::apply(g)
```

<a id="sym-1652594"></a>

## boost::geometry::resolve_dynamic::reverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 153 · function

```
void boost::geometry::resolve_dynamic::reverse::apply(Geometry & geometry)
```

AST · строки 153–160

```
155 Вызывает detail::visit_breadth_first([](auto & g) { reverse<util::remove_cref_t<decltype(g)>>::apply(g); return true; }, geometry)
```

<a id="sym-1652595"></a>

## boost::geometry::resolve_dynamic::reverse::apply::__anonad7581c00202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 156 · function

```
boost::geometry::resolve_dynamic::reverse::apply::__anonad7581c00202(auto & g)
```

Лямбда AST · строки 156–159

```
155 Захват лямбды — []
157 Вызывает reverse<util::remove_cref_t<decltype(g)>>::apply(g)
158 Возвращает true
```

<a id="sym-1652596"></a>

## boost::geometry::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/reverse.hpp, строка 178 · function

```
void boost::geometry::reverse(Geometry & geometry)
```

AST · строки 178–181

```
180 Вызывает resolve_dynamic::reverse<Geometry>::apply(geometry)
```

<a id="sym-1652597"></a>

## boost::geometry::detail::simplify::douglas_peucker_point::douglas_peucker_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 92 · function

```
boost::geometry::detail::simplify::douglas_peucker_point::douglas_peucker_point(Point const & ap)
```

AST · строки 92–95

```
93 Инициализирует — : p(boost::addressof(ap)) , included(false)
95 Пустое тело функции.
```

<a id="sym-1652598"></a>

## boost::geometry::detail::simplify::douglas_peucker::consider

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 116 · function

```
void boost::geometry::detail::simplify::douglas_peucker::consider(Iterator begin,Iterator end,Distance const & max_dist,int & n,PSDistanceStrategy const & ps_distance_strategy)
```

AST · строки 116–189

```
122 Операция — typedef typename std::iterator_traits<Iterator>::value_type::point_type point_type;
123 Операция — typedef decltype(ps_distance_strategy.apply(std::declval<point_type>(), std::declval<point_type>(), std::declval<point_type>())) distance_type;
126 Объявляет — std::size_t size = end - begin;
130 Если (size <= 2)
132   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_DOUGLAS_PEUCKER
133     Если (begin != end)
135       Операция — std::cout << "ignore between " << dsv(*(begin->p)) << " and " << dsv(*((end - 1)->p)) << " size=" << size << std::endl
139     Операция — std::cout << "return because size=" << size << std::endl
141   Завершает вызов без значения
144 Объявляет — Iterator last = end - 1;
146 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_DOUGLAS_PEUCKER
147   Операция — std::cout << "find between " << dsv(*(begin->p)) << " and " << dsv(*(last->p)) << " size=" << size << std::endl
155 Объявляет — distance_type md(-1.0);
156 Объявляет — Iterator candidate = end;
157 Цикл — for (Iterator it = begin + 1; it != last; ++it)
159   Объявляет — distance_type dist = ps_distance_strategy.apply(*(it->p), *(begin->p), *(last->p));
161   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_DOUGLAS_PEUCKER
162     Операция — std::cout << "consider " << dsv(*(it->p)) << " at " << double(dist) << ((dist > max_dist) ? " maybe" : " no") << std::endl
168   Если (md < dist)
170     Записывает в md значение dist
171     Записывает в candidate значение it
177 Если (max_dist < md && candidate != end)
179   Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_DOUGLAS_PEUCKER
180     Операция — std::cout << "use " << dsv(candidate->p) << std::endl
183   Записывает в candidate->included значение true
184   Операция — n++
186   Вызывает consider(begin, candidate + 1, max_dist, n, ps_distance_strategy)
187   Вызывает consider(candidate, end, max_dist, n, ps_distance_strategy)
```

<a id="sym-1652599"></a>

## boost::geometry::detail::simplify::douglas_peucker::apply_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 196 · function

```
OutputIterator boost::geometry::detail::simplify::douglas_peucker::apply_(Range const & range,OutputIterator out,Distance const & max_distance,PSDistanceStrategy const & ps_distance_strategy)
```

AST · строки 196–237

```
201 Ветка препроцессора — #ifdef BOOST_GEOMETRY_DEBUG_DOUGLAS_PEUCKER
202   Операция — std::cout << "max distance: " << max_distance << std::endl << std::endl
206 Операция — typedef typename boost::range_value<Range>::type point_type;
207 Операция — typedef douglas_peucker_point<point_type> dp_point_type;
210 Объявляет — std::vector<dp_point_type> ref_candidates(boost::begin(range), boost::end(range));
215 Объявляет — int n = 2;
216 Записывает в ref_candidates.front().included значение true
217 Записывает в ref_candidates.back().included значение true
221 Вызывает consider(boost::begin(ref_candidates), boost::end(ref_candidates), max_distance, n, ps_distance_strategy)
225 Цикл — for (auto it = boost::begin(ref_candidates); it != boost::end(ref_candidates); ++it)
227   Если (it->included)
232     Записывает в *out значение *(it->p)
233     Операция — ++out
236 Возвращает out
```

<a id="sym-1652600"></a>

## boost::geometry::detail::simplify::douglas_peucker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 241 · function

```
OutputIterator boost::geometry::detail::simplify::douglas_peucker::apply(Range const & range,OutputIterator out,Distance const & max_distance,Strategies const & strategies)
```

AST · строки 241–265

```
246 Операция — typedef typename boost::range_value<Range>::type point_type;
247 Операция — typedef decltype(strategies.distance(detail::dummy_point(), detail::dummy_segment())) distance_strategy_type;
249 Операция — typedef typename strategy::distance::services::comparable_type < distance_strategy_type >::type comparable_distance_strategy_type;
254 Объявляет — comparable_distance_strategy_type cstrategy = strategy::distance::services::get_comparable < distance_strategy_type >::apply(strategies.distance(detail::dummy_point(), detail::dummy_segment()));
259 Возвращает apply_(range, out, strategy::distance::services::result_from_distance < comparable_distance_strategy_type, point_type, point_type >::apply(cstrategy, max_distance), cstrategy)
```

<a id="sym-1652601"></a>

## boost::geometry::detail::simplify::is_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 270 · function

```
bool boost::geometry::detail::simplify::is_degenerate(Range const & range,Strategies const & strategies)
```

AST · строки 270–276

```
272 Возвращает boost::size(range) == 2 && detail::equals::equals_point_point(geometry::range::front(range), geometry::range::back(range), strategies)
```

<a id="sym-1652602"></a>

## boost::geometry::detail::simplify::simplify_range_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 285 · function

```
void boost::geometry::detail::simplify::simplify_range_insert::apply(Range const & range,OutputIterator out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 285–302

```
290 Если (is_degenerate(range, strategies))
292   Вызывает std::copy(boost::begin(range), boost::begin(range) + 1, out)
294 Иначе
294   Если (boost::size(range) <= 2 || max_distance < 0)
296     Вызывает std::copy(boost::begin(range), boost::end(range), out)
298   Иначе
300     Вызывает impl.apply(range, out, max_distance, strategies)
```

<a id="sym-1652603"></a>

## boost::geometry::detail::simplify::simplify_copy_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 313 · function

```
void boost::geometry::detail::simplify::simplify_copy_assign::apply(In const & in,Out & out,Distance const &,Impl const &,Strategies const &)
```

Выполняет присваивание out из in. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–319

```
318 Записывает в out значение in
```

<a id="sym-1652604"></a>

## boost::geometry::detail::simplify::simplify_copy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 330 · function

```
void boost::geometry::detail::simplify::simplify_copy::apply(RangeIn const & range,RangeOut & out,Distance const &,Impl const &,Strategies const &)
```

AST · строки 330–337

```
335 Вызывает std::copy(boost::begin(range), boost::end(range), geometry::range::back_inserter(out))
```

<a id="sym-1652605"></a>

## boost::geometry::detail::simplify::simplify_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 349 · function

```
void boost::geometry::detail::simplify::simplify_range::apply(RangeIn const & range,RangeOut & out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 349–375

```
359 Если (boost::size(range) <= MinimumToUseStrategy || max_distance < 0)
361   Вызывает simplify_copy::apply(range, out, max_distance, impl, strategies)
363 Иначе
365   Вызывает simplify_range_insert::apply(range, geometry::range::back_inserter(out), max_distance, impl, strategies)
371 Если (is_degenerate(out, strategies))
373   Вызывает range::resize(out, 1)
```

<a id="sym-1652606"></a>

## boost::geometry::detail::simplify::simplify_ring::area_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 382 · function

```
int boost::geometry::detail::simplify::simplify_ring::area_sign(Area const & area)
```

AST · строки 382–385

```
384 Возвращает area > 0 ? 1 : area < 0 ? -1 : 0
```

<a id="sym-1652607"></a>

## boost::geometry::detail::simplify::simplify_ring::get_opposite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 388 · function

```
std::size_t boost::geometry::detail::simplify::simplify_ring::get_opposite(std::size_t index,Ring const & ring,Strategies const & strategies)
```

AST · строки 388–416

```
393 Объявляет — auto const cdistance_strategy = strategies::distance::detail::make_comparable(strategies) .distance(detail::dummy_point(), detail::dummy_point());
396 Операция — using point_type = geometry::point_type_t<Ring>;
397 Операция — using cdistance_type = decltype(cdistance_strategy.apply( std::declval<point_type>(), std::declval<point_type>()));
402 Объявляет — cdistance_type max_cdistance(-1);
404 Объявляет — point_type const& point = range::at(ring, index);
405 Объявляет — std::size_t i = 0;
406 Цикл — for (auto it = boost::begin(ring); it != boost::end(ring); ++it, ++i)
408   Объявляет — cdistance_type const cdistance = cdistance_strategy.apply(*it, point);
409   Если (cdistance > max_cdistance)
411     Записывает в max_cdistance значение cdistance
412     Записывает в index значение i
415 Возвращает index
```

<a id="sym-1652608"></a>

## boost::geometry::detail::simplify::simplify_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 424 · function

```
void boost::geometry::detail::simplify::simplify_ring::apply(RingIn const & ring,RingOut & out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST с фрагментами · строки 424–546

```
427 Объявляет — std::size_t const size = boost::size(ring);
428 Если (size == 0)
430   Завершает вызов без значения
433 Объявляет — constexpr bool is_closed_in = geometry::closure<RingIn>::value == closed;
434 Объявляет — constexpr bool is_closed_out = geometry::closure<RingOut>::value == closed;
435 Объявляет — constexpr bool is_clockwise_in = geometry::point_order<RingIn>::value == clockwise;
436 Объявляет — constexpr bool is_clockwise_out = geometry::point_order<RingOut>::value == clockwise;
440 Объявляет — int const input_sign = area_sign(geometry::area(ring, strategies));
442 Объявляет — std::set<std::size_t> visited_indexes;
447 Операция — using point_type = geometry::point_type_t<RingIn>;
449 Объявляет — std::vector<point_type> rotated;
450 Вызывает rotated.reserve(size + 1)
453 Объявляет — std::size_t index = 0;
456 Цикл — for (std::size_t iteration = 0; iteration < 4u; iteration++)
469   Выбор ветви — switch (iteration)
471     Ветка 1
471       Записывает в index значение (index + size / 4) % size
471       Выходит из ближайшего цикла или switch — break;
472     Ветка 2
472       Записывает в index значение (index + size / 8) % size
472       Выходит из ближайшего цикла или switch — break;
473     Ветка 3
473       Записывает в index значение (index + size / 4) % size
473       Выходит из ближайшего цикла или switch — break;
475   Записывает в index значение get_opposite(index, ring, strategies)
477   Если (visited_indexes.count(index) > 0)
480     Переходит к следующей итерации — continue;
484   Объявляет — auto rot_end = boost::end(ring);
485   Объявляет — std::size_t rot_index = index;
486   Фрагмент с неоднозначным синтаксисом — if
486   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (is_closed_in)
495   Вызывает std::rotate_copy(boost::begin(ring), range::pos(ring, rot_index), rot_end, std::back_inserter(rotated))
499   Вызывает rotated.push_back(range::at(ring, rot_index))
501   Вызывает simplify_range<0>::apply(rotated, out, max_distance, impl, strategies)
504   Если (! is_closed_out)
506     Если (boost::size(out) > 1)
508       Вызывает range::pop_back(out)
516   Объявляет — int const output_sign = area_sign(geometry::area(out, strategies));
517   Если (output_sign == input_sign)
522     Завершает вызов без значения
527   Вызывает geometry::clear(out)
529   Если (iteration == 0 && geometry::perimeter(ring, strategies) < 3 * max_distance)
534     Завершает вызов без значения
538   Вызывает visited_indexes.insert(index)
539   Вызывает rotated.clear()
542 Если (is_clockwise_in != is_clockwise_out)
544   Вызывает std::reverse(boost::begin(out), boost::end(out))
```

<a id="sym-1652609"></a>

## boost::geometry::detail::simplify::simplify_polygon::iterate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 562 · function

```
void boost::geometry::detail::simplify::simplify_polygon::iterate(IteratorIn begin,IteratorIn end,InteriorRingsOut & interior_rings_out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 562–577

```
567 Операция — typedef typename boost::range_value<InteriorRingsOut>::type single_type;
568 Цикл — for (IteratorIn it = begin; it != end; ++it)
570   Объявляет — single_type out;
571   Вызывает simplify_ring::apply(*it, out, max_distance, impl, strategies)
572   Если (! geometry::is_empty(out))
574     Вызывает range::push_back(interior_rings_out, std::move(out))
```

<a id="sym-1652610"></a>

## boost::geometry::detail::simplify::simplify_polygon::apply_interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 587 · function

```
void boost::geometry::detail::simplify::simplify_polygon::apply_interior_rings(InteriorRingsIn const & interior_rings_in,InteriorRingsOut & interior_rings_out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 587–598

```
592 Вызывает range::clear(interior_rings_out)
594 Вызывает iterate(boost::begin(interior_rings_in), boost::end(interior_rings_in), interior_rings_out, max_distance, impl, strategies)
```

<a id="sym-1652611"></a>

## boost::geometry::detail::simplify::simplify_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 606 · function

```
void boost::geometry::detail::simplify::simplify_polygon::apply(PolygonIn const & poly_in,PolygonOut & poly_out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 606–618

```
613 Вызывает simplify_ring::apply(exterior_ring(poly_in), exterior_ring(poly_out), max_distance, impl, strategies)
616 Вызывает apply_interior_rings(interior_rings(poly_in), interior_rings(poly_out), max_distance, impl, strategies)
```

<a id="sym-1652612"></a>

## boost::geometry::detail::simplify::simplify_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 630 · function

```
void boost::geometry::detail::simplify::simplify_multi::apply(MultiGeometryIn const & multi,MultiGeometryOut & out,Distance const & max_distance,Impl const & impl,Strategies const & strategies)
```

AST · строки 630–647

```
634 Вызывает range::clear(out)
636 Операция — using single_type = typename boost::range_value<MultiGeometryOut>::type;
638 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
640   Объявляет — single_type single_out;
641   Вызывает Policy::apply(*it, single_out, max_distance, impl, strategies)
642   Если (! geometry::is_empty(single_out))
644     Вызывает range::push_back(out, std::move(single_out))
```

<a id="sym-1652613"></a>

## boost::geometry::dispatch::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 698 · function

```
void boost::geometry::dispatch::simplify::apply(PointIn const & point,PointOut & out,Distance const &,Impl const &,Strategy const &)
```

Передаёт управление geometry::convert с аргументами point, out. Сам вызов записан как отдельная инструкция.

AST · строки 698–702

```
701 Вызывает geometry::convert(point, out)
```

<a id="sym-1652614"></a>

## boost::geometry::resolve_strategy::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 782 · function

```
void boost::geometry::resolve_strategy::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,Strategies const & strategies)
```

AST · строки 782–793

```
787 Вызывает dispatch::simplify < GeometryIn, GeometryOut >::apply(geometry, out, max_distance, detail::simplify::douglas_peucker(), strategies)
```

<a id="sym-1652615"></a>

## boost::geometry::resolve_strategy::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 800 · function

```
void boost::geometry::resolve_strategy::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 800–812

```
805 Объявляет — using strategies::simplify::services::strategy_converter;
807 Вызывает simplify < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry, out, max_distance, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652616"></a>

## boost::geometry::resolve_strategy::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 819 · function

```
void boost::geometry::resolve_strategy::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,default_strategy)
```

AST · строки 819–841

```
825 Операция — using cs_tag1_t = geometry::cs_tag_t<GeometryIn>;
826 Операция — using cs_tag2_t = geometry::cs_tag_t<GeometryOut>;
827 Вызывает BOOST_GEOMETRY_STATIC_ASSERT( (std::is_same<cs_tag1_t, cs_tag2_t>::value), "Incompatible coordinate systems", cs_tag1_t, cs_tag2_t)
832 Операция — typedef typename strategies::simplify::services::default_strategy < GeometryIn >::type strategy_type;
837 Вызывает simplify < strategy_type >::apply(geometry, out, max_distance, strategy_type())
```

<a id="sym-1652617"></a>

## boost::geometry::resolve_strategy::simplify_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 852 · function

```
void boost::geometry::resolve_strategy::simplify_insert::apply(Geometry const & geometry,OutputIterator & out,Distance const & max_distance,Strategies const & strategies)
```

AST · строки 852–863

```
857 Вызывает dispatch::simplify_insert < Geometry >::apply(geometry, out, max_distance, detail::simplify::douglas_peucker(), strategies)
```

<a id="sym-1652618"></a>

## boost::geometry::resolve_strategy::simplify_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 870 · function

```
void boost::geometry::resolve_strategy::simplify_insert::apply(Geometry const & geometry,OutputIterator & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 870–882

```
875 Объявляет — using strategies::simplify::services::strategy_converter;
877 Вызывает simplify_insert < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry, out, max_distance, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652619"></a>

## boost::geometry::resolve_strategy::simplify_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 889 · function

```
void boost::geometry::resolve_strategy::simplify_insert::apply(Geometry const & geometry,OutputIterator & out,Distance const & max_distance,default_strategy)
```

AST · строки 889–903

```
894 Операция — typedef typename strategies::simplify::services::default_strategy < Geometry >::type strategy_type;
899 Вызывает simplify_insert < strategy_type >::apply(geometry, out, max_distance, strategy_type())
```

<a id="sym-1652620"></a>

## boost::geometry::resolve_dynamic::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 920 · function

```
void boost::geometry::resolve_dynamic::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 920–926

```
925 Вызывает resolve_strategy::simplify<Strategy>::apply(geometry, out, max_distance, strategy)
```

<a id="sym-1652621"></a>

## boost::geometry::resolve_dynamic::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 933 · function

```
void boost::geometry::resolve_dynamic::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 933–947

```
938 Вызывает traits::visit<GeometryIn>::apply([&](auto const& g) { using geom_t = util::remove_cref_t<decltype(g)>; using detail::simplify::static_geometry_type; using geom_out_t = typename static_geometry_type<geom_t, GeometryOut>::type; geom_out_t o; simplify<geom_t, geom_out_t>::apply(g, o, max_distance, strategy); out = std::move(o); }, geometry)
```

<a id="sym-1652622"></a>

## boost::geometry::resolve_dynamic::simplify::apply::__anonfbb6b7110102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 939 · function

```
boost::geometry::resolve_dynamic::simplify::apply::__anonfbb6b7110102(auto const& g)
```

Лямбда AST · строки 939–946

```
938 Захват лямбды — [&]
940 Операция — using geom_t = util::remove_cref_t<decltype(g)>;
941 Объявляет — using detail::simplify::static_geometry_type;
942 Операция — using geom_out_t = typename static_geometry_type<geom_t, GeometryOut>::type;
943 Объявляет — geom_out_t o;
944 Вызывает simplify<geom_t, geom_out_t>::apply(g, o, max_distance, strategy)
945 Записывает в out значение std::move(o)
```

<a id="sym-1652623"></a>

## boost::geometry::resolve_dynamic::simplify::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 954 · function

```
void boost::geometry::resolve_dynamic::simplify::apply(GeometryIn const & geometry,GeometryOut & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 954–969

```
959 Вызывает detail::visit_breadth_first([&](auto const& g) { using geom_t = util::remove_cref_t<decltype(g)>; using detail::simplify::static_geometry_type; using geom_out_t = typename static_geometry_type<geom_t, GeometryOut>::type; geom_out_t o; simplify<geom_t, geom_out_t>::apply(g, o, max_distance, strategy); traits::emplace_back<GeometryOut>::apply(out, std::move(o)); return true; }, geometry)
```

<a id="sym-1652624"></a>

## boost::geometry::resolve_dynamic::simplify::apply::__anonfbb6b7110202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 960 · function

```
boost::geometry::resolve_dynamic::simplify::apply::__anonfbb6b7110202(auto const& g)
```

Лямбда AST · строки 960–968

```
959 Захват лямбды — [&]
961 Операция — using geom_t = util::remove_cref_t<decltype(g)>;
962 Объявляет — using detail::simplify::static_geometry_type;
963 Операция — using geom_out_t = typename static_geometry_type<geom_t, GeometryOut>::type;
964 Объявляет — geom_out_t o;
965 Вызывает simplify<geom_t, geom_out_t>::apply(g, o, max_distance, strategy)
966 Вызывает traits::emplace_back<GeometryOut>::apply(out, std::move(o))
967 Возвращает true
```

<a id="sym-1652625"></a>

## boost::geometry::simplify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 993 · function

```
void boost::geometry::simplify(Geometry const & geometry,GeometryOut & out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 993–1002

```
996 Вызывает concepts::check<Geometry const>()
997 Вызывает concepts::check<GeometryOut>()
999 Вызывает geometry::clear(out)
1001 Вызывает resolve_dynamic::simplify<Geometry, GeometryOut>::apply(geometry, out, max_distance, strategy)
```

<a id="sym-1652626"></a>

## boost::geometry::simplify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 1022 · function

```
void boost::geometry::simplify(Geometry const & geometry,GeometryOut & out,Distance const & max_distance)
```

AST · строки 1022–1029

```
1025 Вызывает concepts::check<Geometry const>()
1026 Вызывает concepts::check<GeometryOut>()
1028 Вызывает geometry::simplify(geometry, out, max_distance, default_strategy())
```

<a id="sym-1652627"></a>

## boost::geometry::detail::simplify::simplify_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 1052 · function

```
void boost::geometry::detail::simplify::simplify_insert(Geometry const & geometry,OutputIterator out,Distance const & max_distance,Strategy const & strategy)
```

AST · строки 1052–1058

```
1055 Вызывает concepts::check<Geometry const>()
1057 Вызывает resolve_strategy::simplify_insert<Strategy>::apply(geometry, out, max_distance, strategy)
```

<a id="sym-1652628"></a>

## boost::geometry::detail::simplify::simplify_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/simplify.hpp, строка 1072 · function

```
void boost::geometry::detail::simplify::simplify_insert(Geometry const & geometry,OutputIterator out,Distance const & max_distance)
```

AST · строки 1072–1080

```
1076 Вызывает concepts::check<Geometry const>()
1077 Вызывает concepts::check<point_type_t<Geometry>>()
1079 Вызывает simplify_insert(geometry, out, max_distance, default_strategy())
```

<a id="sym-1652629"></a>

## boost::geometry::detail::sym_difference::compute_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 52 · function

```
OutputIterator boost::geometry::detail::sym_difference::compute_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 52–72

```
57 Возвращает geometry::dispatch::intersection_insert < Geometry1, Geometry2, GeometryOut, overlay_difference, geometry::detail::overlay::do_reverse < geometry::point_order<Geometry1>::value >::value, geometry::detail::overlay::do_reverse < geometry::point_order<Geometry2>::value, true >::value >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1652630"></a>

## boost::geometry::detail::sym_difference::sym_difference_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 85 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_generic::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 85–99

```
90 Записывает в out значение compute_difference < GeometryOut >::apply(geometry1, geometry2, out, strategy)
95 Возвращает compute_difference < GeometryOut >::apply(geometry2, geometry1, out, strategy)
```

<a id="sym-1652631"></a>

## boost::geometry::detail::sym_difference::sym_difference_areal_areal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 111 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_areal_areal::apply(Areal1 const & areal1,Areal2 const & areal2,OutputIterator out,Strategy const & strategy)
```

AST · строки 111–142

```
116 Операция — typedef geometry::model::multi_polygon < GeometryOut > helper_geometry_type;
121 Объявляет — helper_geometry_type diff12, diff21;
123 Объявляет — std::back_insert_iterator<helper_geometry_type> oit12(diff12);
124 Объявляет — std::back_insert_iterator<helper_geometry_type> oit21(diff21);
126 Вызывает compute_difference < GeometryOut >::apply(areal1, areal2, oit12, strategy)
131 Вызывает compute_difference < GeometryOut >::apply(areal2, areal1, oit21, strategy)
136 Возвращает geometry::dispatch::union_insert < helper_geometry_type, helper_geometry_type, GeometryOut >::apply(diff12, diff21, out, strategy)
```

<a id="sym-1652632"></a>

## boost::geometry::detail::sym_difference::sym_difference_same_inputs_tupled_output::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 161 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_same_inputs_tupled_output::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 161–177

```
166 Операция — typedef typename geometry::detail::output_geometry_access < GeometryOut, SingleTag, SingleTag > access;
171 Записывает в access::get(out) значение Algorithm < typename access::type, Geometry1, Geometry2 >::apply(geometry1, geometry2, access::get(out), strategy)
176 Возвращает out
```

<a id="sym-1652633"></a>

## boost::geometry::detail::sym_difference::sym_difference_different_inputs_tupled_output::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 198 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_different_inputs_tupled_output::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 198–207

```
203 Возвращает sym_difference_different_inputs_tupled_output < GeometryOut, SingleTag2, SingleTag1 >::apply(geometry2, geometry1, out, strategy)
```

<a id="sym-1652634"></a>

## boost::geometry::detail::sym_difference::sym_difference_different_inputs_tupled_output::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 228 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_different_inputs_tupled_output::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 228–254

```
233 Операция — typedef typename geometry::detail::output_geometry_access < GeometryOut, SingleTag1, SingleTag1 > access1;
237 Операция — typedef typename geometry::detail::output_geometry_access < GeometryOut, SingleTag2, SingleTag2 > access2;
242 Записывает в access1::get(out) значение compute_difference < typename access1::type >::apply(geometry1, geometry2, access1::get(out), strategy)
247 Записывает в access2::get(out) значение geometry::detail::convert_to_output < Geometry2, typename access2::type >::apply(geometry2, access2::get(out))
253 Возвращает out
```

<a id="sym-1652635"></a>

## boost::geometry::detail::sym_difference::sym_difference_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 430 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out,Strategy const & strategy)
```

AST · строки 430–444

```
435 Вызывает concepts::check<Geometry1 const>()
436 Вызывает concepts::check<Geometry2 const>()
438 Вызывает geometry::detail::output_geometry_concept_check<GeometryOut>::apply()
440 Возвращает dispatch::sym_difference_insert < Geometry1, Geometry2, GeometryOut >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1652636"></a>

## boost::geometry::detail::sym_difference::sym_difference_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 468 · function

```
OutputIterator boost::geometry::detail::sym_difference::sym_difference_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out)
```

AST · строки 468–477

```
471 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
476 Возвращает sym_difference_insert<GeometryOut>(geometry1, geometry2, out, strategy_type())
```

<a id="sym-1652637"></a>

## boost::geometry::resolve_collection::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 496 · function

```
void boost::geometry::resolve_collection::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 496–510

```
501 Операция — typedef typename geometry::detail::output_geometry_value < Collection >::type single_out;
506 Вызывает detail::sym_difference::sym_difference_insert<single_out>( geometry1, geometry2, geometry::detail::output_geometry_back_inserter(output_collection), strategy)
```

<a id="sym-1652638"></a>

## boost::geometry::resolve_collection::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 522 · function

```
void boost::geometry::resolve_collection::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 522–540

```
527 Объявляет — Collection temp1, temp2;
528 Вызывает resolve_collection::difference < Geometry1, Geometry2, Collection >::apply(geometry1, geometry2, temp1, strategy)
532 Вызывает resolve_collection::difference < Geometry2, Geometry1, Collection >::apply(geometry2, geometry1, temp2, strategy)
536 Вызывает resolve_collection::union_ < Collection, Collection, Collection >::apply(temp1, temp2, output_collection, strategy)
```

<a id="sym-1652639"></a>

## boost::geometry::resolve_collection::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 551 · function

```
void boost::geometry::resolve_collection::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 551–561

```
556 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry1>;
557 Вызывает sym_difference < gc_view_t, Geometry2, Collection >::apply(gc_view_t(geometry1), geometry2, output_collection, strategy)
```

<a id="sym-1652640"></a>

## boost::geometry::resolve_collection::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 572 · function

```
void boost::geometry::resolve_collection::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 572–582

```
577 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry2>;
578 Вызывает sym_difference < Geometry1, gc_view_t, Collection >::apply(geometry1, gc_view_t(geometry2), output_collection, strategy)
```

<a id="sym-1652641"></a>

## boost::geometry::resolve_collection::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 593 · function

```
void boost::geometry::resolve_collection::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 593–604

```
598 Операция — using gc1_view_t = geometry::detail::geometry_collection_view<Geometry1>;
599 Операция — using gc2_view_t = geometry::detail::geometry_collection_view<Geometry2>;
600 Вызывает sym_difference < gc1_view_t, gc2_view_t, Collection >::apply(gc1_view_t(geometry1), gc2_view_t(geometry2), output_collection, strategy)
```

<a id="sym-1652642"></a>

## boost::geometry::resolve_strategy::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 622 · function

```
void boost::geometry::resolve_strategy::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 622–631

```
627 Вызывает resolve_collection::sym_difference < Geometry1, Geometry2, Collection >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652643"></a>

## boost::geometry::resolve_strategy::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 638 · function

```
void boost::geometry::resolve_strategy::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 638–650

```
643 Объявляет — using strategies::relate::services::strategy_converter;
645 Вызывает sym_difference < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry1, geometry2, output_collection, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652644"></a>

## boost::geometry::resolve_strategy::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 657 · function

```
void boost::geometry::resolve_strategy::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,default_strategy)
```

AST · строки 657–671

```
662 Операция — typedef typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy_type;
667 Вызывает sym_difference < strategy_type >::apply(geometry1, geometry2, output_collection, strategy_type())
```

<a id="sym-1652645"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 689 · function

```
void boost::geometry::resolve_dynamic::sym_difference::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 689–698

```
694 Вызывает resolve_strategy::sym_difference < Strategy >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652646"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 706 · function

```
void boost::geometry::resolve_dynamic::sym_difference::apply(DynamicGeometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 706–716

```
709 Вызывает traits::visit<DynamicGeometry1>::apply([&](auto const& g1) { resolve_strategy::sym_difference < Strategy >::apply(g1, geometry2, output_collection, strategy); }, geometry1)
```

<a id="sym-1652647"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 710 · function

```
boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070102(auto const& g1)
```

Лямбда AST · строки 710–715

```
709 Захват лямбды — [&]
711 Вызывает resolve_strategy::sym_difference < Strategy >::apply(g1, geometry2, output_collection, strategy)
```

<a id="sym-1652648"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 724 · function

```
void boost::geometry::resolve_dynamic::sym_difference::apply(Geometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 724–734

```
727 Вызывает traits::visit<DynamicGeometry2>::apply([&](auto const& g2) { resolve_strategy::sym_difference < Strategy >::apply(geometry1, g2, output_collection, strategy); }, geometry2)
```

<a id="sym-1652649"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 728 · function

```
boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070202(auto const& g2)
```

Лямбда AST · строки 728–733

```
727 Захват лямбды — [&]
729 Вызывает resolve_strategy::sym_difference < Strategy >::apply(geometry1, g2, output_collection, strategy)
```

<a id="sym-1652650"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 742 · function

```
void boost::geometry::resolve_dynamic::sym_difference::apply(DynamicGeometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 742–752

```
745 Вызывает traits::visit<DynamicGeometry1, DynamicGeometry2>::apply([&](auto const& g1, auto const& g2) { resolve_strategy::sym_difference < Strategy >::apply(g1, g2, output_collection, strategy); }, geometry1, geometry2)
```

<a id="sym-1652651"></a>

## boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 746 · function

```
boost::geometry::resolve_dynamic::sym_difference::apply::__anon98c4f2070302(auto const& g1, auto const& g2)
```

Лямбда AST · строки 746–751

```
745 Захват лямбды — [&]
747 Вызывает resolve_strategy::sym_difference < Strategy >::apply(g1, g2, output_collection, strategy)
```

<a id="sym-1652652"></a>

## boost::geometry::sym_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 782 · function

```
void boost::geometry::sym_difference(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 782–792

```
787 Вызывает resolve_dynamic::sym_difference < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652653"></a>

## boost::geometry::sym_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/sym_difference.hpp, строка 815 · function

```
void boost::geometry::sym_difference(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection)
```

AST · строки 815–824

```
819 Вызывает resolve_dynamic::sym_difference < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, default_strategy())
```

<a id="sym-1652654"></a>

## boost::geometry::detail::transform::transform_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 59 · function

```
bool boost::geometry::detail::transform::transform_point::apply(Point1 const & p1,Point2 & p2,Strategy const & strategy)
```

Возвращает результат strategy.apply с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает strategy.apply(p1, p2)
```

<a id="sym-1652655"></a>

## boost::geometry::detail::transform::transform_box::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 70 · function

```
bool boost::geometry::detail::transform::transform_box::apply(Box1 const & b1,Box2 & b2,Strategy const & strategy)
```

AST · строки 70–103

```
73 Операция — using point_type1 = point_type_t<Box1>;
74 Операция — using point_type2 = point_type_t<Box2>;
76 Объявляет — point_type1 lower_left, upper_right;
77 Вызывает geometry::detail::assign::assign_box_2d_corner<min_corner, min_corner>( b1, lower_left)
79 Вызывает geometry::detail::assign::assign_box_2d_corner<max_corner, max_corner>( b1, upper_right)
82 Объявляет — point_type2 p1, p2;
83 Если (strategy.apply(lower_left, p1) && strategy.apply(upper_right, p2))
86   Операция — using coordinate_type = coordinate_type_t<point_type2>;
87   Объявляет — coordinate_type x1 = geometry::get<0>(p1);
88   Объявляет — coordinate_type y1 = geometry::get<1>(p1);
89   Объявляет — coordinate_type x2 = geometry::get<0>(p2);
90   Объявляет — coordinate_type y2 = geometry::get<1>(p2);
92   Если (x1 > x2)
92     Вызывает std::swap(x1, x2)
93   Если (y1 > y2)
93     Вызывает std::swap(y1, y2)
95   Вызывает geometry::set<min_corner, 0>(b2, x1)
96   Вызывает geometry::set<min_corner, 1>(b2, y1)
97   Вызывает geometry::set<max_corner, 0>(b2, x2)
98   Вызывает geometry::set<max_corner, 1>(b2, y2)
100   Возвращает true
102 Возвращает false
```

<a id="sym-1652656"></a>

## boost::geometry::detail::transform::transform_box_or_segment::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 109 · function

```
bool boost::geometry::detail::transform::transform_box_or_segment::apply(Geometry1 const & source,Geometry2 & target,Strategy const & strategy)
```

AST · строки 109–125

```
112 Объявляет — point_type_t<Geometry1> source_point[2];
113 Вызывает geometry::detail::assign_point_from_index<0>(source, source_point[0])
114 Вызывает geometry::detail::assign_point_from_index<1>(source, source_point[1])
116 Объявляет — point_type_t<Geometry2> target_point[2];
117 Если (strategy.apply(source_point[0], target_point[0]) && strategy.apply(source_point[1], target_point[1]))
120   Вызывает geometry::detail::assign_point_to_index<0>(target_point[0], target)
121   Вызывает geometry::detail::assign_point_to_index<1>(target_point[1], target)
122   Возвращает true
124 Возвращает false
```

<a id="sym-1652657"></a>

## boost::geometry::detail::transform::transform_range_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 136 · function

```
bool boost::geometry::detail::transform::transform_range_out(Range const & range,OutputIterator out,Strategy const & strategy)
```

AST · строки 136–149

```
139 Объявляет — PointOut point_out;
140 Цикл — for (auto it = boost::begin(range); it != boost::end(range); ++it)
142   Если (! transform_point::apply(*it, point_out, strategy))
144     Возвращает false
146   Записывает в *out++ значение point_out
148 Возвращает true
```

<a id="sym-1652658"></a>

## boost::geometry::detail::transform::transform_polygon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 155 · function

```
bool boost::geometry::detail::transform::transform_polygon::apply(Polygon1 const & poly1,Polygon2 & poly2,Strategy const & strategy)
```

AST · строки 155–194

```
158 Операция — using point2_type = point_type_t<Polygon2>;
160 Вызывает geometry::clear(poly2)
162 Если (!transform_range_out<point2_type>(geometry::exterior_ring(poly1), range::back_inserter(geometry::exterior_ring(poly2)), strategy))
165   Возвращает false
169 Вызывает traits::resize < typename std::remove_reference < typename traits::interior_mutable_type<Polygon2>::type >::type >::apply(geometry::interior_rings(poly2), geometry::num_interior_rings(poly1))
178 Объявляет — auto const& rings1 = geometry::interior_rings(poly1);
179 Объявляет — auto&& rings2 = geometry::interior_rings(poly2);
181 Объявляет — auto it1 = boost::begin(rings1);
182 Объявляет — auto it2 = boost::begin(rings2);
183 Цикл — for ( ; it1 != boost::end(rings1); ++it1, ++it2)
185   Если ( ! transform_range_out<point2_type>(*it1, range::back_inserter(*it2), strategy) )
189     Возвращает false
193 Возвращает true
```

<a id="sym-1652659"></a>

## boost::geometry::detail::transform::transform_range::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 217 · function

```
bool boost::geometry::detail::transform::transform_range::apply(Range1 const & range1,Range2 & range2,Strategy const & strategy)
```

AST · строки 217–224

```
222 Возвращает transform_range_out<point_type_t<Range2>>(range1, range::back_inserter(range2), strategy)
```

<a id="sym-1652660"></a>

## boost::geometry::detail::transform::transform_multi::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 235 · function

```
bool boost::geometry::detail::transform::transform_multi::apply(Multi1 const & multi1,Multi2 & multi2,S const & strategy)
```

AST · строки 235–251

```
237 Вызывает traits::resize<Multi2>::apply(multi2, boost::size(multi1))
239 Объявляет — auto it1 = boost::begin(multi1);
240 Объявляет — auto it2 = boost::begin(multi2);
242 Цикл — for (; it1 != boost::end(multi1); ++it1, ++it2)
244   Если (! Policy::apply(*it1, *it2, strategy))
246     Возвращает false
250 Возвращает true
```

<a id="sym-1652661"></a>

## boost::geometry::resolve_strategy::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 338 · function

```
bool boost::geometry::resolve_strategy::transform::apply(Geometry1 const & geometry1,Geometry2 & geometry2,Strategy const & strategy)
```

AST · строки 338–350

```
342 Вызывает concepts::check<Geometry1 const>()
343 Вызывает concepts::check<Geometry2>()
345 Возвращает dispatch::transform<Geometry1, Geometry2>::apply( geometry1, geometry2, strategy )
```

<a id="sym-1652662"></a>

## boost::geometry::resolve_strategy::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 353 · function

```
bool boost::geometry::resolve_strategy::transform::apply(Geometry1 const & geometry1,Geometry2 & geometry2,default_strategy)
```

AST с фрагментами · строки 353–362

```
357 Возвращает apply( geometry1, geometry2, typename detail::transform::select_strategy<Geometry1, Geometry2>::type() )
```

<a id="sym-1652663"></a>

## boost::geometry::resolve_variant::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 374 · function

```
bool boost::geometry::resolve_variant::transform::apply(Geometry1 const & geometry1,Geometry2 & geometry2,Strategy const & strategy)
```

Возвращает результат resolve_strategy::transform::apply с аргументами  geometry1, geometry2, strategy . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–383

```
378 Возвращает resolve_strategy::transform::apply( geometry1, geometry2, strategy )
```

<a id="sym-1652664"></a>

## boost::geometry::resolve_variant::transform::visitor::visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 395 · function

```
boost::geometry::resolve_variant::transform::visitor::visitor(Geometry2 & geometry2,Strategy const & strategy)
```

AST · строки 395–398

```
396 Инициализирует — : m_geometry2(geometry2) , m_strategy(strategy)
398 Пустое тело функции.
```

<a id="sym-1652665"></a>

## boost::geometry::resolve_variant::transform::visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 401 · function

```
bool boost::geometry::resolve_variant::transform::visitor::operator ()(Geometry1 const & geometry1) const
```

AST · строки 401–408

```
403 Возвращает transform<Geometry1, Geometry2>::apply( geometry1, m_geometry2, m_strategy )
```

<a id="sym-1652666"></a>

## boost::geometry::resolve_variant::transform::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 412 · function

```
bool boost::geometry::resolve_variant::transform::apply(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & geometry1,Geometry2 & geometry2,Strategy const & strategy)
```

AST · строки 412–419

```
418 Возвращает boost::apply_visitor(visitor<Strategy>(geometry2, strategy), geometry1)
```

<a id="sym-1652667"></a>

## boost::geometry::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 441 · function

```
bool boost::geometry::transform(Geometry1 const & geometry1,Geometry2 & geometry2,Strategy const & strategy)
```

AST · строки 441–446

```
444 Возвращает resolve_variant::transform<Geometry1, Geometry2> ::apply(geometry1, geometry2, strategy)
```

<a id="sym-1652668"></a>

## boost::geometry::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/transform.hpp, строка 461 · function

```
bool boost::geometry::transform(Geometry1 const & geometry1,Geometry2 & geometry2)
```

AST · строки 461–464

```
463 Возвращает geometry::transform(geometry1, geometry2, default_strategy())
```

<a id="sym-1652669"></a>

## boost::geometry::dispatch::union_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 81 · function

```
OutputIterator boost::geometry::dispatch::union_insert::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 81–90

```
86 Возвращает union_insert < Geometry2, Geometry1, GeometryOut >::apply(g2, g1, out, strategy)
```

<a id="sym-1652670"></a>

## boost::geometry::dispatch::union_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 182 · function

```
OutputIterator boost::geometry::dispatch::union_insert::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 182–193

```
187 Записывает в access::get(out) значение union_insert < Geometry2, Geometry1, typename access::type >::apply(g2, g1, access::get(out), strategy)
192 Возвращает out
```

<a id="sym-1652671"></a>

## boost::geometry::dispatch::union_insert_tupled_different::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 217 · function

```
OutputIterator boost::geometry::dispatch::union_insert_tupled_different::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 217–238

```
222 Записывает в access1::get(out) значение geometry::dispatch::intersection_insert < Geometry1, Geometry2, typename access1::type, overlay_difference, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry1>::value>::value, geometry::detail::overlay::do_reverse<geometry::point_order<Geometry2>::value, true>::value >::apply(g1, g2, access1::get(out), strategy)
231 Записывает в access2::get(out) значение geometry::detail::convert_to_output < Geometry2, typename access2::type >::apply(g2, access2::get(out))
237 Возвращает out
```

<a id="sym-1652672"></a>

## boost::geometry::dispatch::union_insert_tupled_different::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 253 · function

```
OutputIterator boost::geometry::dispatch::union_insert_tupled_different::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 253–262

```
258 Возвращает union_insert_tupled_different < Geometry2, Geometry1, SingleTupledOut, SingleTag2, SingleTag1, true >::apply(g2, g1, out, strategy)
```

<a id="sym-1652673"></a>

## boost::geometry::dispatch::union_insert::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 295 · function

```
OutputIterator boost::geometry::dispatch::union_insert::apply(Geometry1 const & g1,Geometry2 const & g2,OutputIterator out,Strategy const & strategy)
```

AST · строки 295–304

```
300 Возвращает union_insert_tupled_different < Geometry1, Geometry2, SingleTupledOut, single_tag1, single_tag2 >::apply(g1, g2, out, strategy)
```

<a id="sym-1652674"></a>

## boost::geometry::detail::union_::union_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 336 · function

```
OutputIterator boost::geometry::detail::union_::union_insert(Geometry1 const & geometry1,Geometry2 const & geometry2,OutputIterator out)
```

AST · строки 336–353

```
340 Вызывает concepts::check<Geometry1 const>()
341 Вызывает concepts::check<Geometry2 const>()
342 Вызывает geometry::detail::output_geometry_concept_check<GeometryOut>::apply()
344 Объявляет — typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type strategy;
349 Возвращает dispatch::union_insert < Geometry1, Geometry2, GeometryOut >::apply(geometry1, geometry2, out, strategy)
```

<a id="sym-1652675"></a>

## boost::geometry::resolve_collection::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 373 · function

```
void boost::geometry::resolve_collection::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 373–387

```
376 Операция — using single_out = typename geometry::detail::output_geometry_value < GeometryOut >::type;
381 Вызывает dispatch::union_insert < Geometry1, Geometry2, single_out >::apply(geometry1, geometry2, geometry::detail::output_geometry_back_inserter(geometry_out), strategy)
```

<a id="sym-1652676"></a>

## boost::geometry::resolve_collection::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 420 · function

```
void boost::geometry::resolve_collection::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 420–442

```
425 Объявляет — detail::random_access_view<Geometry1 const> gc1_view(geometry1);
426 Объявляет — detail::random_access_view<Geometry2 const> gc2_view(geometry2);
428 Вызывает detail::gc_group_elements(gc1_view, gc2_view, strategy, [&](auto const& inters_group) { tuple_out_t out; merge_group(gc1_view, gc2_view, strategy, inters_group, out); detail::intersection::gc_move_multi_back(geometry_out, boost::get<0>(out)); detail::intersection::gc_move_multi_back(geometry_out, boost::get<1>(out)); detail::intersection::gc_move_multi_back(geometry_out, boost::get<2>(out)); return true; }, [&](auto const& disjoint_group) { copy_disjoint(gc1_view, gc2_view, disjoint_group, geometry_out); })
```

<a id="sym-1652677"></a>

## boost::geometry::resolve_collection::union_::apply::__anon2bb1676d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 430 · function

```
boost::geometry::resolve_collection::union_::apply::__anon2bb1676d0102(auto const& inters_group)
```

Лямбда AST · строки 430–437

```
429 Захват лямбды — [&]
431 Объявляет — tuple_out_t out;
432 Вызывает merge_group(gc1_view, gc2_view, strategy, inters_group, out)
433 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<0>(out))
434 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<1>(out))
435 Вызывает detail::intersection::gc_move_multi_back(geometry_out, boost::get<2>(out))
436 Возвращает true
```

<a id="sym-1652678"></a>

## boost::geometry::resolve_collection::union_::apply::__anon2bb1676d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 439 · function

```
boost::geometry::resolve_collection::union_::apply::__anon2bb1676d0202(auto const& disjoint_group)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [&]
440 Вызывает copy_disjoint(gc1_view, gc2_view, disjoint_group, geometry_out)
```

<a id="sym-1652679"></a>

## boost::geometry::resolve_collection::union_::merge_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 446 · function

```
void boost::geometry::resolve_collection::union_::merge_group(GC1View const & gc1_view,GC2View const & gc2_view,Strategy const & strategy,Group const & inters_group,tuple_out_t & out)
```

AST · строки 446–487

```
450 Перебор — for (auto const& id : inters_group)
452   Если (id.source_id == 0)
454     Вызывает traits::iter_visit<GC1View>::apply([&](auto const& g1) { merge_one(out, g1, strategy); }, boost::begin(gc1_view) + id.gc_id)
459   Иначе
461     Вызывает traits::iter_visit<GC2View>::apply([&](auto const& g2) { merge_one(out, g2, strategy); }, boost::begin(gc2_view) + id.gc_id)
```

<a id="sym-1652680"></a>

## boost::geometry::resolve_collection::union_::merge_group::__anon2bb1676d0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 455 · function

```
boost::geometry::resolve_collection::union_::merge_group::__anon2bb1676d0302(auto const& g1)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [&]
456 Вызывает merge_one(out, g1, strategy)
```

<a id="sym-1652681"></a>

## boost::geometry::resolve_collection::union_::merge_group::__anon2bb1676d0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 462 · function

```
boost::geometry::resolve_collection::union_::merge_group::__anon2bb1676d0402(auto const& g2)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&]
463 Вызывает merge_one(out, g2, strategy)
```

<a id="sym-1652682"></a>

## boost::geometry::resolve_collection::union_::merge_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 490 · function

```
void boost::geometry::resolve_collection::union_::merge_one(tuple_out_t & out,G const & g,Strategy const & strategy)
```

AST · строки 490–495

```
492 Объявляет — multi_point_t p;
493 Вызывает union_<multi_point_t, G, multi_point_t>::apply(boost::get<0>(out), g, p, strategy)
494 Записывает в boost::get<0>(out) значение std::move(p)
```

<a id="sym-1652683"></a>

## boost::geometry::resolve_collection::union_::merge_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 498 · function

```
void boost::geometry::resolve_collection::union_::merge_one(tuple_out_t & out,G const & g,Strategy const & strategy)
```

AST · строки 498–503

```
500 Объявляет — multi_linestring_t l;
501 Вызывает union_<multi_linestring_t, G, multi_linestring_t>::apply(boost::get<1>(out), g, l, strategy)
502 Записывает в boost::get<1>(out) значение std::move(l)
```

<a id="sym-1652684"></a>

## boost::geometry::resolve_collection::union_::merge_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 506 · function

```
void boost::geometry::resolve_collection::union_::merge_one(tuple_out_t & out,G const & g,Strategy const & strategy)
```

AST · строки 506–511

```
508 Объявляет — multi_polygon_t a;
509 Вызывает union_<multi_polygon_t, G, multi_polygon_t>::apply(boost::get<2>(out), g, a, strategy)
510 Записывает в boost::get<2>(out) значение std::move(a)
```

<a id="sym-1652685"></a>

## boost::geometry::resolve_collection::union_::copy_disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 514 · function

```
void boost::geometry::resolve_collection::union_::copy_disjoint(GC1View const & gc1_view,GC2View const & gc2_view,Group const & disjoint_group,GeometryOut & geometry_out)
```

AST · строки 514–534

```
517 Перебор — for (auto const& id : disjoint_group)
519   Если (id.source_id == 0)
521     Вызывает traits::iter_visit<GC1View>::apply([&](auto const& g1) { copy_one(g1, geometry_out); }, boost::begin(gc1_view) + id.gc_id)
526   Иначе
528     Вызывает traits::iter_visit<GC2View>::apply([&](auto const& g2) { copy_one(g2, geometry_out); }, boost::begin(gc2_view) + id.gc_id)
```

<a id="sym-1652686"></a>

## boost::geometry::resolve_collection::union_::copy_disjoint::__anon2bb1676d0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 522 · function

```
boost::geometry::resolve_collection::union_::copy_disjoint::__anon2bb1676d0502(auto const& g1)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [&]
523 Вызывает copy_one(g1, geometry_out)
```

<a id="sym-1652687"></a>

## boost::geometry::resolve_collection::union_::copy_disjoint::__anon2bb1676d0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 529 · function

```
boost::geometry::resolve_collection::union_::copy_disjoint::__anon2bb1676d0602(auto const& g2)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [&]
530 Вызывает copy_one(g2, geometry_out)
```

<a id="sym-1652688"></a>

## boost::geometry::resolve_collection::union_::copy_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 537 · function

```
void boost::geometry::resolve_collection::union_::copy_one(G const & g,GeometryOut & geometry_out)
```

AST · строки 537–542

```
539 Объявляет — multi_point_t p;
540 Вызывает geometry::convert(g, p)
541 Вызывает detail::intersection::gc_move_multi_back(geometry_out, p)
```

<a id="sym-1652689"></a>

## boost::geometry::resolve_collection::union_::copy_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 545 · function

```
void boost::geometry::resolve_collection::union_::copy_one(G const & g,GeometryOut & geometry_out)
```

AST · строки 545–550

```
547 Объявляет — multi_linestring_t l;
548 Вызывает geometry::convert(g, l)
549 Вызывает detail::intersection::gc_move_multi_back(geometry_out, l)
```

<a id="sym-1652690"></a>

## boost::geometry::resolve_collection::union_::copy_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 553 · function

```
void boost::geometry::resolve_collection::union_::copy_one(G const & g,GeometryOut & geometry_out)
```

AST · строки 553–558

```
555 Объявляет — multi_polygon_t a;
556 Вызывает geometry::convert(g, a)
557 Вызывает detail::intersection::gc_move_multi_back(geometry_out, a)
```

<a id="sym-1652691"></a>

## boost::geometry::resolve_collection::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 586 · function

```
void boost::geometry::resolve_collection::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 586–596

```
591 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry1>;
592 Вызывает union_ < gc_view_t, Geometry2, GeometryOut >::apply(gc_view_t(geometry1), geometry2, geometry_out, strategy)
```

<a id="sym-1652692"></a>

## boost::geometry::resolve_collection::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 610 · function

```
void boost::geometry::resolve_collection::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 610–620

```
615 Операция — using gc_view_t = geometry::detail::geometry_collection_view<Geometry2>;
616 Вызывает union_ < Geometry1, gc_view_t, GeometryOut >::apply(geometry1, gc_view_t(geometry2), geometry_out, strategy)
```

<a id="sym-1652693"></a>

## boost::geometry::resolve_collection::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 634 · function

```
void boost::geometry::resolve_collection::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,GeometryOut & geometry_out,Strategy const & strategy)
```

AST · строки 634–645

```
639 Операция — using gc1_view_t = geometry::detail::geometry_collection_view<Geometry1>;
640 Операция — using gc2_view_t = geometry::detail::geometry_collection_view<Geometry2>;
641 Вызывает union_ < gc1_view_t, gc2_view_t, GeometryOut >::apply(gc1_view_t(geometry1), gc2_view_t(geometry2), geometry_out, strategy)
```

<a id="sym-1652694"></a>

## boost::geometry::resolve_strategy::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 661 · function

```
void boost::geometry::resolve_strategy::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 661–670

```
666 Вызывает resolve_collection::union_ < Geometry1, Geometry2, Collection >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652695"></a>

## boost::geometry::resolve_strategy::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 677 · function

```
void boost::geometry::resolve_strategy::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 677–689

```
682 Объявляет — using strategies::relate::services::strategy_converter;
684 Вызывает union_ < decltype(strategy_converter<Strategy>::get(strategy)) >::apply(geometry1, geometry2, output_collection, strategy_converter<Strategy>::get(strategy))
```

<a id="sym-1652696"></a>

## boost::geometry::resolve_strategy::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 696 · function

```
void boost::geometry::resolve_strategy::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,default_strategy)
```

AST · строки 696–711

```
701 Операция — using strategy_type = typename strategies::relate::services::default_strategy < Geometry1, Geometry2 >::type;
707 Вызывает union_ < strategy_type >::apply(geometry1, geometry2, output_collection, strategy_type())
```

<a id="sym-1652697"></a>

## boost::geometry::resolve_dynamic::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 729 · function

```
void boost::geometry::resolve_dynamic::union_::apply(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 729–749

```
734 Вызывает concepts::check<Geometry1 const>()
735 Вызывает concepts::check<Geometry2 const>()
737 Вызывает geometry::detail::output_geometry_concept_check < typename geometry::detail::output_geometry_value < Collection >::type >::apply()
745 Вызывает resolve_strategy::union_ < Strategy >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652698"></a>

## boost::geometry::resolve_dynamic::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 757 · function

```
void boost::geometry::resolve_dynamic::union_::apply(DynamicGeometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 757–768

```
760 Вызывает traits::visit<DynamicGeometry1>::apply([&](auto const& g1) { union_ < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, output_collection, strategy); }, geometry1)
```

<a id="sym-1652699"></a>

## boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 761 · function

```
boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0702(auto const& g1)
```

Лямбда AST · строки 761–767

```
760 Захват лямбды — [&]
762 Вызывает union_ < util::remove_cref_t<decltype(g1)>, Geometry2 >::apply(g1, geometry2, output_collection, strategy)
```

<a id="sym-1652700"></a>

## boost::geometry::resolve_dynamic::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 776 · function

```
void boost::geometry::resolve_dynamic::union_::apply(Geometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 776–787

```
779 Вызывает traits::visit<DynamicGeometry2>::apply([&](auto const& g2) { union_ < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, output_collection, strategy); }, geometry2)
```

<a id="sym-1652701"></a>

## boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 780 · function

```
boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0802(auto const& g2)
```

Лямбда AST · строки 780–786

```
779 Захват лямбды — [&]
781 Вызывает union_ < Geometry1, util::remove_cref_t<decltype(g2)> >::apply(geometry1, g2, output_collection, strategy)
```

<a id="sym-1652702"></a>

## boost::geometry::resolve_dynamic::union_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 795 · function

```
void boost::geometry::resolve_dynamic::union_::apply(DynamicGeometry1 const & geometry1,DynamicGeometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 795–806

```
798 Вызывает traits::visit<DynamicGeometry1, DynamicGeometry2>::apply([&](auto const& g1, auto const& g2) { union_ < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, output_collection, strategy); }, geometry1, geometry2)
```

<a id="sym-1652703"></a>

## boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 799 · function

```
boost::geometry::resolve_dynamic::union_::apply::__anon2bb1676d0902(auto const& g1, auto const& g2)
```

Лямбда AST · строки 799–805

```
798 Захват лямбды — [&]
800 Вызывает union_ < util::remove_cref_t<decltype(g1)>, util::remove_cref_t<decltype(g2)> >::apply(g1, g2, output_collection, strategy)
```

<a id="sym-1652704"></a>

## boost::geometry::union_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 838 · function

```
void boost::geometry::union_(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection,Strategy const & strategy)
```

AST · строки 838–848

```
843 Вызывает resolve_dynamic::union_ < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, strategy)
```

<a id="sym-1652705"></a>

## boost::geometry::union_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/union.hpp, строка 872 · function

```
void boost::geometry::union_(Geometry1 const & geometry1,Geometry2 const & geometry2,Collection & output_collection)
```

AST · строки 872–881

```
876 Вызывает resolve_dynamic::union_ < Geometry1, Geometry2 >::apply(geometry1, geometry2, output_collection, default_strategy())
```

<a id="sym-1652706"></a>

## boost::geometry::detail::unique::range_unique::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/unique.hpp, строка 46 · function

```
void boost::geometry::detail::unique::range_unique::apply(Range & range,ComparePolicy const & policy)
```

AST · строки 46–57

```
48 Объявляет — auto it = std::unique ( boost::begin(range), boost::end(range), policy );
56 Вызывает traits::resize<Range>::apply(range, it - boost::begin(range))
```

<a id="sym-1652707"></a>

## boost::geometry::detail::unique::polygon_unique::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/unique.hpp, строка 64 · function

```
void boost::geometry::detail::unique::polygon_unique::apply(Polygon & polygon,ComparePolicy const & policy)
```

AST · строки 64–74

```
66 Вызывает range_unique::apply(exterior_ring(polygon), policy)
68 Объявляет — auto&& rings = interior_rings(polygon);
70 Цикл — for (auto it = boost::begin(rings); it != boost::end(rings); ++it)
72   Вызывает range_unique::apply(*it, policy)
```

<a id="sym-1652708"></a>

## boost::geometry::detail::unique::multi_unique::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/unique.hpp, строка 82 · function

```
void boost::geometry::detail::unique::multi_unique::apply(MultiGeometry & multi,ComparePolicy const & compare)
```

AST · строки 82–88

```
84 Цикл — for (auto it = boost::begin(multi); it != boost::end(multi); ++it)
86   Вызывает Policy::apply(*it, compare)
```

<a id="sym-1652709"></a>

## boost::geometry::dispatch::unique::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/unique.hpp, строка 110 · function

```
void boost::geometry::dispatch::unique::apply(Geometry &,ComparePolicy const &)
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-1652710"></a>

## boost::geometry::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/algorithms/unique.hpp, строка 165 · function

```
void boost::geometry::unique(Geometry & geometry)
```

AST · строки 165–177

```
167 Вызывает concepts::check<Geometry>()
170 Операция — using policy = geometry::equal_to < geometry::point_type_t<Geometry> >;
176 Вызывает dispatch::unique<Geometry>::apply(geometry, policy())
```

<a id="sym-1652711"></a>

## boost::geometry::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 44 · function

```
void boost::geometry::add_value(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 44–52

```
46 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
48 Вызывает detail::for_each_dimension<Point>([&](auto index) { set<index>(p, get<index>(p) + value); })
```

<a id="sym-1652712"></a>

## boost::geometry::add_value::__anonfe5da25e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 49 · function

```
boost::geometry::add_value::__anonfe5da25e0102(auto index)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&]
50 Вызывает set<index>(p, get<index>(p) + value)
```

<a id="sym-1652713"></a>

## boost::geometry::add_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 65 · function

```
void boost::geometry::add_point(Point1 & p1,Point2 const & p2)
```

AST · строки 65–75

```
67 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point1>) )
68 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
70 Вызывает detail::for_each_dimension<Point1>([&](auto index) { using calc_t = typename select_coordinate_type<Point1, Point2>::type; set<index>(p1, calc_t(get<index>(p1)) + calc_t(get<index>(p2))); })
```

<a id="sym-1652714"></a>

## boost::geometry::add_point::__anonfe5da25e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 71 · function

```
boost::geometry::add_point::__anonfe5da25e0202(auto index)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [&]
72 Операция — using calc_t = typename select_coordinate_type<Point1, Point2>::type;
73 Вызывает set<index>(p1, calc_t(get<index>(p1)) + calc_t(get<index>(p2)))
```

<a id="sym-1652715"></a>

## boost::geometry::subtract_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 86 · function

```
void boost::geometry::subtract_value(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 86–94

```
88 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
90 Вызывает detail::for_each_dimension<Point>([&](auto index) { set<index>(p, get<index>(p) - value); })
```

<a id="sym-1652716"></a>

## boost::geometry::subtract_value::__anonfe5da25e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 91 · function

```
boost::geometry::subtract_value::__anonfe5da25e0302(auto index)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&]
92 Вызывает set<index>(p, get<index>(p) - value)
```

<a id="sym-1652717"></a>

## boost::geometry::subtract_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 107 · function

```
void boost::geometry::subtract_point(Point1 & p1,Point2 const & p2)
```

AST · строки 107–117

```
109 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point1>) )
110 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
112 Вызывает detail::for_each_dimension<Point1>([&](auto index) { using calc_t = typename select_coordinate_type<Point1, Point2>::type; set<index>(p1, calc_t(get<index>(p1)) - calc_t(get<index>(p2))); })
```

<a id="sym-1652718"></a>

## boost::geometry::subtract_point::__anonfe5da25e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 113 · function

```
boost::geometry::subtract_point::__anonfe5da25e0402(auto index)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [&]
114 Операция — using calc_t = typename select_coordinate_type<Point1, Point2>::type;
115 Вызывает set<index>(p1, calc_t(get<index>(p1)) - calc_t(get<index>(p2)))
```

<a id="sym-1652719"></a>

## boost::geometry::multiply_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 128 · function

```
void boost::geometry::multiply_value(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 128–136

```
130 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
132 Вызывает detail::for_each_dimension<Point>([&](auto index) { set<index>(p, get<index>(p) * value); })
```

<a id="sym-1652720"></a>

## boost::geometry::multiply_value::__anonfe5da25e0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 133 · function

```
boost::geometry::multiply_value::__anonfe5da25e0502(auto index)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [&]
134 Вызывает set<index>(p, get<index>(p) * value)
```

<a id="sym-1652721"></a>

## boost::geometry::multiply_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 150 · function

```
void boost::geometry::multiply_point(Point1 & p1,Point2 const & p2)
```

AST · строки 150–160

```
152 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point1>) )
153 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
155 Вызывает detail::for_each_dimension<Point1>([&](auto index) { using calc_t = typename select_coordinate_type<Point1, Point2>::type; set<index>(p1, calc_t(get<index>(p1)) * calc_t(get<index>(p2))); })
```

<a id="sym-1652722"></a>

## boost::geometry::multiply_point::__anonfe5da25e0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 156 · function

```
boost::geometry::multiply_point::__anonfe5da25e0602(auto index)
```

Лямбда AST · строки 156–159

```
155 Захват лямбды — [&]
157 Операция — using calc_t = typename select_coordinate_type<Point1, Point2>::type;
158 Вызывает set<index>(p1, calc_t(get<index>(p1)) * calc_t(get<index>(p2)))
```

<a id="sym-1652723"></a>

## boost::geometry::divide_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 171 · function

```
void boost::geometry::divide_value(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 171–179

```
173 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
175 Вызывает detail::for_each_dimension<Point>([&](auto index) { set<index>(p, get<index>(p) / value); })
```

<a id="sym-1652724"></a>

## boost::geometry::divide_value::__anonfe5da25e0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 176 · function

```
boost::geometry::divide_value::__anonfe5da25e0702(auto index)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [&]
177 Вызывает set<index>(p, get<index>(p) / value)
```

<a id="sym-1652725"></a>

## boost::geometry::divide_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 192 · function

```
void boost::geometry::divide_point(Point1 & p1,Point2 const & p2)
```

AST · строки 192–202

```
194 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point1>) )
195 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
197 Вызывает detail::for_each_dimension<Point1>([&](auto index) { using calc_t = typename select_coordinate_type<Point1, Point2>::type; set<index>(p1, calc_t(get<index>(p1)) / calc_t(get<index>(p2))); })
```

<a id="sym-1652726"></a>

## boost::geometry::divide_point::__anonfe5da25e0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 198 · function

```
boost::geometry::divide_point::__anonfe5da25e0802(auto index)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&]
199 Операция — using calc_t = typename select_coordinate_type<Point1, Point2>::type;
200 Вызывает set<index>(p1, calc_t(get<index>(p1)) / calc_t(get<index>(p2)))
```

<a id="sym-1652727"></a>

## boost::geometry::assign_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 213 · function

```
void boost::geometry::assign_value(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 213–221

```
215 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point>) )
217 Вызывает detail::for_each_dimension<Point>([&](auto index) { set<index>(p, value); })
```

<a id="sym-1652728"></a>

## boost::geometry::assign_value::__anonfe5da25e0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 218 · function

```
boost::geometry::assign_value::__anonfe5da25e0902(auto index)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [&]
219 Вызывает set<index>(p, value)
```

<a id="sym-1652729"></a>

## boost::geometry::assign_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 234 · function

```
void boost::geometry::assign_point(Point1 & p1,Point2 const & p2)
```

AST · строки 234–243

```
236 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<Point1>) )
237 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
239 Вызывает detail::for_each_dimension<Point1>([&](auto index) { set<index>(p1, get<index>(p2)); })
```

<a id="sym-1652730"></a>

## boost::geometry::assign_point::__anonfe5da25e0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/arithmetic.hpp, строка 240 · function

```
boost::geometry::assign_point::__anonfe5da25e0a02(auto index)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&]
241 Вызывает set<index>(p1, get<index>(p2))
```

<a id="sym-1652731"></a>

## boost::geometry::detail::cross_product::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 53 · function

```
void boost::geometry::detail::cross_product::apply(P1 const & p1,P2 const & p2,ResultP & result)
```

AST · строки 53–63

```
55 Вызывает assert_dimension<P1, 2>()
56 Вызывает assert_dimension<P2, 2>()
57 Вызывает assert_dimension<ResultP, 2>()
62 Вызывает set<0>(result, get<0>(p1) * get<1>(p2) - get<1>(p1) * get<0>(p2))
```

<a id="sym-1652732"></a>

## boost::geometry::detail::cross_product::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 70 · function

```
void boost::geometry::detail::cross_product::apply(P1 const & p1,P2 const & p2,ResultP & result)
```

AST · строки 70–79

```
72 Вызывает assert_dimension<P1, 3>()
73 Вызывает assert_dimension<P2, 3>()
74 Вызывает assert_dimension<ResultP, 3>()
76 Вызывает set<0>(result, get<1>(p1) * get<2>(p2) - get<2>(p1) * get<1>(p2))
77 Вызывает set<1>(result, get<2>(p1) * get<0>(p2) - get<0>(p1) * get<2>(p2))
78 Вызывает set<2>(result, get<0>(p1) * get<1>(p2) - get<1>(p1) * get<0>(p2))
```

<a id="sym-1652733"></a>

## boost::geometry::detail::cross_product::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 82 · function

```
ResultP boost::geometry::detail::cross_product::apply(P1 const & p1,P2 const & p2)
```

AST · строки 82–92

```
84 Вызывает assert_dimension<P1, 3>()
85 Вызывает assert_dimension<P2, 3>()
86 Вызывает assert_dimension<ResultP, 3>()
88 Возвращает traits::make<ResultP>::apply( get<1>(p1) * get<2>(p2) - get<2>(p1) * get<1>(p2), get<2>(p1) * get<0>(p2) - get<0>(p1) * get<2>(p2), get<0>(p1) * get<1>(p2) - get<1>(p1) * get<0>(p2))
```

<a id="sym-1652734"></a>

## boost::geometry::cross_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 119 · function

```
ResultP boost::geometry::cross_product(P1 const & p1,P2 const & p2)
```

AST · строки 119–128

```
121 Вызывает BOOST_CONCEPT_ASSERT( (concepts::Point<ResultP>) )
122 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<P1>) )
123 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<P2>) )
125 Объявляет — ResultP result;
126 Вызывает detail::cross_product<dimension<ResultP>::value>::apply(p1, p2, result)
127 Возвращает result
```

<a id="sym-1652735"></a>

## boost::geometry::cross_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 144 · function

```
ResultP boost::geometry::cross_product(P1 const & p1,P2 const & p2)
```

AST · строки 144–151

```
146 Вызывает BOOST_CONCEPT_ASSERT((concepts::Point<ResultP>))
147 Вызывает BOOST_CONCEPT_ASSERT((concepts::ConstPoint<P1>))
148 Вызывает BOOST_CONCEPT_ASSERT((concepts::ConstPoint<P2>))
150 Возвращает detail::cross_product<3>::apply<ResultP>(p1, p2)
```

<a id="sym-1652736"></a>

## boost::geometry::cross_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 174 · function

```
P boost::geometry::cross_product(P const & p1,P const & p2)
```

AST · строки 174–182

```
176 Вызывает BOOST_CONCEPT_ASSERT((concepts::Point<P>))
177 Вызывает BOOST_CONCEPT_ASSERT((concepts::ConstPoint<P>))
179 Объявляет — P result;
180 Вызывает detail::cross_product<dimension<P>::value>::apply(p1, p2, result)
181 Возвращает result
```

<a id="sym-1652737"></a>

## boost::geometry::cross_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/cross_product.hpp, строка 199 · function

```
P boost::geometry::cross_product(P const & p1,P const & p2)
```

AST · строки 199–205

```
201 Вызывает BOOST_CONCEPT_ASSERT((concepts::Point<P>))
202 Вызывает BOOST_CONCEPT_ASSERT((concepts::ConstPoint<P>))
204 Возвращает detail::cross_product<3>::apply<P>(p1, p2)
```

<a id="sym-1652738"></a>

## boost::geometry::detail::calculate_determinant::rt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/determinant.hpp, строка 34 · function

```
ReturnType boost::geometry::detail::calculate_determinant::rt(T const & v)
```

AST · строки 34–37

```
36 Возвращает util::numeric_cast<ReturnType>(v)
```

<a id="sym-1652739"></a>

## boost::geometry::detail::calculate_determinant::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/determinant.hpp, строка 41 · function

```
ReturnType boost::geometry::detail::calculate_determinant::apply(U const & ux,U const & uy,V const & vx,V const & vy)
```

AST · строки 41–45

```
44 Возвращает rt(ux) * rt(vy) - rt(uy) * rt(vx)
```

<a id="sym-1652740"></a>

## boost::geometry::detail::determinant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/determinant.hpp, строка 49 · function

```
ReturnType boost::geometry::detail::determinant(U const & ux,U const & uy,V const & vx,V const & vy)
```

AST · строки 49–56

```
52 Возвращает calculate_determinant < ReturnType, U, V >::apply(ux, uy, vx, vy)
```

<a id="sym-1652741"></a>

## boost::geometry::detail::determinant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/determinant.hpp, строка 60 · function

```
ReturnType boost::geometry::detail::determinant(U const & u,V const & v)
```

AST · строки 60–71

```
62 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<U>) )
63 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<V>) )
65 Возвращает calculate_determinant < ReturnType, geometry::coordinate_type_t<U>, geometry::coordinate_type_t<V> >::apply(get<0>(u), get<1>(u), get<0>(v), get<1>(v))
```

<a id="sym-1652742"></a>

## boost::geometry::detail::dot_product_maker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/dot_product.hpp, строка 41 · function

```
coordinate_type boost::geometry::detail::dot_product_maker::apply(P1 const & p1,P2 const & p2)
```

AST · строки 41–45

```
43 Возвращает get<Dimension>(p1) * get<Dimension>(p2) + dot_product_maker<P1, P2, Dimension+1, DimensionCount>::apply(p1, p2)
```

<a id="sym-1652743"></a>

## boost::geometry::detail::dot_product_maker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/dot_product.hpp, строка 53 · function

```
coordinate_type boost::geometry::detail::dot_product_maker::apply(P1 const & p1,P2 const & p2)
```

AST · строки 53–56

```
55 Возвращает get<DimensionCount>(p1) * get<DimensionCount>(p2)
```

<a id="sym-1652744"></a>

## boost::geometry::dot_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/dot_product.hpp, строка 81 · function

```
select_coordinate_type<Point1,Point2>::type boost::geometry::dot_product(Point1 const & p1,Point2 const & p2)
```

AST · строки 81–92

```
84 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point1>) )
85 Вызывает BOOST_CONCEPT_ASSERT( (concepts::ConstPoint<Point2>) )
87 Возвращает detail::dot_product_maker < Point1, Point2, 0, dimension<Point1>::type::value - 1 >::apply(p1, p2)
```

<a id="sym-1652745"></a>

## boost::geometry::arithmetic::determinant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 27 · function

```
auto boost::geometry::arithmetic::determinant(Line const & p,Line const & q)
```

AST · строки 27–31

```
29 Возвращает geometry::detail::determinant<typename Line::type>(p.*member1, p.*member2, q.*member1, q.*member2)
```

<a id="sym-1652746"></a>

## boost::geometry::arithmetic::assign_intersection_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 34 · function

```
Point boost::geometry::arithmetic::assign_intersection_point(Line const & p,Line const & q,Type const & denominator)
```

AST · строки 34–45

```
36 Вызывает BOOST_ASSERT(denominator != Type(0))
41 Объявляет — Point result;
42 Вызывает geometry::set<0>(result, determinant<Line, &Line::b, &Line::c>(p, q) / denominator)
43 Вызывает geometry::set<1>(result, determinant<Line, &Line::c, &Line::a>(p, q) / denominator)
44 Возвращает result
```

<a id="sym-1652747"></a>

## boost::geometry::arithmetic::intersection_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 51 · function

```
bool boost::geometry::arithmetic::intersection_point(Line const & p,Line const & q,Point & ip)
```

AST · строки 51–65

```
53 Объявляет — auto const denominator = determinant<Line, &Line::a, &Line::b>(p, q);
54 Объявляет — constexpr decltype(denominator) const zero = 0;
56 Если (math::equals(denominator, zero))
59   Возвращает false
62 Записывает в ip значение assign_intersection_point<Point>(p, q, denominator)
64 Возвращает true
```

<a id="sym-1652748"></a>

## boost::geometry::arithmetic::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 74 · function

```
select_most_precise<Type,CoordinateType>::type boost::geometry::arithmetic::side_value(model::infinite_line<Type> const & line,CoordinateType const & x,CoordinateType const & y)
```

AST · строки 74–85

```
84 Возвращает line.a * x + line.b * y + line.c
```

<a id="sym-1652749"></a>

## boost::geometry::arithmetic::side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 94 · function

```
select_most_precise<Type,geometry::coordinate_type_t<Point>>::type boost::geometry::arithmetic::side_value(model::infinite_line<Type> const & line,Point const & p)
```

AST · строки 94–97

```
96 Возвращает side_value(line, geometry::get<0>(p), geometry::get<1>(p))
```

<a id="sym-1652750"></a>

## boost::geometry::arithmetic::is_degenerate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/infinite_line_functions.hpp, строка 100 · function

```
bool boost::geometry::arithmetic::is_degenerate(model::infinite_line<Type> const & line)
```

AST · строки 100–104

```
102 Объявляет — static Type const zero = 0;
103 Возвращает math::equals(line.a, zero) && math::equals(line.b, zero)
```

<a id="sym-1652751"></a>

## boost::geometry::detail::vec_length_sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/normalize.hpp, строка 29 · function

```
coordinate_type_t<Point> boost::geometry::detail::vec_length_sqr(Point const & pt)
```

Возвращает результат dot_product с аргументами pt, pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает dot_product(pt, pt)
```

<a id="sym-1652752"></a>

## boost::geometry::detail::vec_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/normalize.hpp, строка 35 · function

```
coordinate_type_t<Point> boost::geometry::detail::vec_length(Point const & pt)
```

AST · строки 35–39

```
38 Возвращает math::sqrt(dot_product(pt, pt))
```

<a id="sym-1652753"></a>

## boost::geometry::detail::vec_normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/normalize.hpp, строка 42 · function

```
bool boost::geometry::detail::vec_normalize(Point & pt,coordinate_type_t<Point> & len)
```

AST · строки 42–56

```
44 Операция — using coord_t = coordinate_type_t<Point>;
46 Объявляет — coord_t const c0 = 0;
47 Записывает в len значение vec_length(pt)
49 Если (math::equals(len, c0))
51   Возвращает false
54 Вызывает divide_value(pt, len)
55 Возвращает true
```

<a id="sym-1652754"></a>

## boost::geometry::detail::vec_normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/arithmetic/normalize.hpp, строка 59 · function

```
bool boost::geometry::detail::vec_normalize(Point & pt)
```

AST · строки 59–64

```
61 Операция — using coord_t = coordinate_type_t<Point>;
62 Объявляет — coord_t len;
63 Возвращает vec_normalize(pt, len)
```

<a id="sym-1652755"></a>

## boost::geometry::detail::indexed_access_non_pointer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 101 · function

```
coordinate_type_t<Geometry> boost::geometry::detail::indexed_access_non_pointer::get(Geometry const & geometry)
```

AST · строки 101–104

```
103 Возвращает traits::indexed_access<Geometry, Index, Dimension>::get(geometry)
```

<a id="sym-1652756"></a>

## boost::geometry::detail::indexed_access_non_pointer::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 105 · function

```
void boost::geometry::detail::indexed_access_non_pointer::set(Geometry & b,coordinate_type_t<Geometry> const & value)
```

AST · строки 105–108

```
107 Вызывает traits::indexed_access<Geometry, Index, Dimension>::set(b, value)
```

<a id="sym-1652757"></a>

## boost::geometry::detail::indexed_access_pointer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 119 · function

```
coordinate_type_t<Geometry> boost::geometry::detail::indexed_access_pointer::get(Geometry const * geometry)
```

AST · строки 119–122

```
121 Возвращает traits::indexed_access<std::remove_pointer_t<Geometry>, Index, Dimension>::get(*geometry)
```

<a id="sym-1652758"></a>

## boost::geometry::detail::indexed_access_pointer::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 123 · function

```
void boost::geometry::detail::indexed_access_pointer::set(Geometry * geometry,coordinate_type_t<Geometry> const & value)
```

AST · строки 123–126

```
125 Вызывает traits::indexed_access<std::remove_pointer_t<Geometry>, Index, Dimension>::set(*geometry, value)
```

<a id="sym-1652759"></a>

## boost::geometry::core_dispatch::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 174 · function

```
coordinate_type_t<Point> boost::geometry::core_dispatch::access::get(Point const & point)
```

AST · строки 174–177

```
176 Возвращает traits::access<Point, Dimension>::get(point)
```

<a id="sym-1652760"></a>

## boost::geometry::core_dispatch::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 178 · function

```
void boost::geometry::core_dispatch::access::set(Point & p,coordinate_type_t<Point> const & value)
```

AST · строки 178–181

```
180 Вызывает traits::access<Point, Dimension>::set(p, value)
```

<a id="sym-1652761"></a>

## boost::geometry::core_dispatch::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 187 · function

```
coordinate_type_t<Point> boost::geometry::core_dispatch::access::get(Point const * point)
```

AST · строки 187–190

```
189 Возвращает traits::access<std::remove_pointer_t<Point>, Dimension>::get(*point)
```

<a id="sym-1652762"></a>

## boost::geometry::core_dispatch::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 191 · function

```
void boost::geometry::core_dispatch::access::set(Point * p,coordinate_type_t<Point> const & value)
```

AST · строки 191–194

```
193 Вызывает traits::access<std::remove_pointer_t<Point>, Dimension>::set(*p, value)
```

<a id="sym-1652763"></a>

## boost::geometry::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 271 · function

```
coordinate_type_t<Geometry> boost::geometry::get(Geometry const & geometry,detail::signature_getset_dimension * =0)
```

AST · строки 271–284

```
277 Возвращает core_dispatch::access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, Dimension, std::is_pointer<Geometry>::value >::get(geometry)
```

<a id="sym-1652764"></a>

## boost::geometry::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 299 · function

```
void boost::geometry::set(Geometry & geometry,coordinate_type_t<Geometry> const & value,detail::signature_getset_dimension * =0)
```

AST · строки 299–313

```
306 Вызывает core_dispatch::access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, Dimension, std::is_pointer<Geometry>::value >::set(geometry, value)
```

<a id="sym-1652765"></a>

## boost::geometry::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 330 · function

```
coordinate_type_t<Geometry> boost::geometry::get(Geometry const & geometry,detail::signature_getset_index_dimension * =0)
```

AST · строки 330–344

```
336 Возвращает core_dispatch::indexed_access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, Index, Dimension, std::is_pointer<Geometry>::value >::get(geometry)
```

<a id="sym-1652766"></a>

## boost::geometry::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/access.hpp, строка 360 · function

```
void boost::geometry::set(Geometry & geometry,coordinate_type_t<Geometry> const & value,detail::signature_getset_index_dimension * =0)
```

AST · строки 360–375

```
367 Вызывает core_dispatch::indexed_access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, Index, Dimension, std::is_pointer<Geometry>::value >::set(geometry, value)
```

<a id="sym-1652767"></a>

## boost::geometry::assertion_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/assert.hpp, строка 29 · prototype

```
void boost::geometry::assertion_failed(char const * expr,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1652768"></a>

## boost::geometry::assertion_failed_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/assert.hpp, строка 30 · prototype

```
void boost::geometry::assertion_failed_msg(char const * expr,char const * msg,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1652769"></a>

## boost::geometry::assert_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/coordinate_dimension.hpp, строка 109 · function

```
void boost::geometry::assert_dimension()
```

AST · строки 109–112

```
111 Вызывает BOOST_STATIC_ASSERT(( dimension<Geometry>::value == Dimensions ))
```

<a id="sym-1652770"></a>

## boost::geometry::assert_dimension_less_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/coordinate_dimension.hpp, строка 119 · function

```
void boost::geometry::assert_dimension_less_equal()
```

AST · строки 119–122

```
121 Вызывает BOOST_STATIC_ASSERT(( dimension<Geometry>::value <= Dimensions ))
```

<a id="sym-1652771"></a>

## boost::geometry::assert_dimension_greater_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/coordinate_dimension.hpp, строка 125 · function

```
void boost::geometry::assert_dimension_greater_equal()
```

AST · строки 125–128

```
127 Вызывает BOOST_STATIC_ASSERT(( dimension<Geometry>::value >= Dimensions ))
```

<a id="sym-1652772"></a>

## boost::geometry::assert_dimension_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/coordinate_dimension.hpp, строка 135 · function

```
void boost::geometry::assert_dimension_equal()
```

AST · строки 135–138

```
137 Вызывает BOOST_STATIC_ASSERT(( dimension<G1>::value == dimension<G2>::value ))
```

<a id="sym-1652773"></a>

## boost::geometry::assert_coordinate_type_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/coordinate_type.hpp, строка 109 · function

```
void boost::geometry::assert_coordinate_type_equal(Geometry1 const &,Geometry2 const &)
```

AST · строки 109–113

```
111 Операция — static_assert(std::is_same<coordinate_type_t<Geometry1>, coordinate_type_t<Geometry2>>::value, "Coordinate types in geometries should be the same");
```

<a id="sym-1652774"></a>

## boost::geometry::exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 36 · function

```
char const * boost::geometry::exception::what() const
```

AST · строки 36–39

```
38 Возвращает "Boost.Geometry exception"
```

<a id="sym-1652775"></a>

## boost::geometry::invalid_input_exception::invalid_input_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 53 · function

```
boost::geometry::invalid_input_exception::invalid_input_exception()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1652776"></a>

## boost::geometry::invalid_input_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 55 · function

```
char const * boost::geometry::invalid_input_exception::what() const
```

AST · строки 55–58

```
57 Возвращает "Boost.Geometry Invalid-Input exception"
```

<a id="sym-1652777"></a>

## boost::geometry::empty_input_exception::empty_input_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 78 · function

```
boost::geometry::empty_input_exception::empty_input_exception()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1652778"></a>

## boost::geometry::empty_input_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 80 · function

```
char const * boost::geometry::empty_input_exception::what() const
```

AST · строки 80–83

```
82 Возвращает "Boost.Geometry Empty-Input exception"
```

<a id="sym-1652779"></a>

## boost::geometry::invalid_output_exception::invalid_output_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 97 · function

```
boost::geometry::invalid_output_exception::invalid_output_exception()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1652780"></a>

## boost::geometry::invalid_output_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exception.hpp, строка 99 · function

```
char const * boost::geometry::invalid_output_exception::what() const
```

AST · строки 99–102

```
101 Возвращает "Boost.Geometry Invalid-Output exception"
```

<a id="sym-1652781"></a>

## boost::geometry::core_dispatch::exterior_ring::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exterior_ring.hpp, строка 78 · function

```
geometry::ring_return_type_t<Polygon> boost::geometry::core_dispatch::exterior_ring::apply(Polygon & polygon)
```

AST · строки 78–81

```
80 Возвращает traits::exterior_ring<std::remove_const_t<Polygon>>::get(polygon)
```

<a id="sym-1652782"></a>

## boost::geometry::exterior_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exterior_ring.hpp, строка 98 · function

```
ring_return_type_t<Polygon> boost::geometry::exterior_ring(Polygon & polygon)
```

AST · строки 98–105

```
100 Возвращает core_dispatch::exterior_ring < tag_t<Polygon>, Polygon >::apply(polygon)
```

<a id="sym-1652783"></a>

## boost::geometry::exterior_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/exterior_ring.hpp, строка 119 · function

```
ring_return_type_t<Polygon const> boost::geometry::exterior_ring(Polygon const & polygon)
```

AST · строки 119–126

```
121 Возвращает core_dispatch::exterior_ring < tag_t<Polygon>, Polygon const >::apply(polygon)
```

<a id="sym-1652784"></a>

## boost::geometry::core_dispatch::interior_rings::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/interior_rings.hpp, строка 80 · function

```
geometry::interior_return_type<Polygon>::type boost::geometry::core_dispatch::interior_rings::apply(Polygon & polygon)
```

AST · строки 80–86

```
82 Возвращает traits::interior_rings < typename std::remove_const<Polygon>::type >::get(polygon)
```

<a id="sym-1652785"></a>

## boost::geometry::interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/interior_rings.hpp, строка 116 · function

```
interior_return_type_t<Polygon> boost::geometry::interior_rings(Polygon & polygon)
```

AST · строки 116–123

```
118 Возвращает core_dispatch::interior_rings < tag_t<Polygon>, Polygon >::apply(polygon)
```

<a id="sym-1652786"></a>

## boost::geometry::interior_rings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/interior_rings.hpp, строка 137 · function

```
interior_return_type_t<Polygon const> boost::geometry::interior_rings(Polygon const & polygon)
```

AST · строки 137–144

```
139 Возвращает core_dispatch::interior_rings < tag_t<Polygon>, Polygon const >::apply(polygon)
```

<a id="sym-1652787"></a>

## boost::geometry::traits::clear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/mutable_range.hpp, строка 55 · function

```
void boost::geometry::traits::clear::apply(typename rvalue_type<Range>::type range)
```

Передаёт управление range.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает range.clear()
```

<a id="sym-1652788"></a>

## boost::geometry::traits::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/mutable_range.hpp, строка 74 · function

```
void boost::geometry::traits::push_back::apply(typename rvalue_type<Range>::type range,item_type const & item)
```

Передаёт управление range.push_back с аргументами item. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает range.push_back(item)
```

<a id="sym-1652789"></a>

## boost::geometry::traits::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/mutable_range.hpp, строка 80 · function

```
void boost::geometry::traits::push_back::apply(typename rvalue_type<Range>::type range,item_type && item)
```

AST · строки 80–84

```
83 Вызывает range.push_back(std::move(item))
```

<a id="sym-1652790"></a>

## boost::geometry::traits::emplace_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/mutable_range.hpp, строка 99 · function

```
void boost::geometry::traits::emplace_back::apply(typename rvalue_type<Range>::type range,Args &&...args)
```

AST · строки 99–103

```
102 Вызывает range.emplace_back(std::forward<Args>(args)...)
```

<a id="sym-1652791"></a>

## boost::geometry::traits::resize::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/mutable_range.hpp, строка 119 · function

```
void boost::geometry::traits::resize::apply(typename rvalue_type<Range>::type range,size_type new_size)
```

Передаёт управление range.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 119–123

```
122 Вызывает range.resize(new_size)
```

<a id="sym-1652792"></a>

## boost::geometry::detail::degree_radian_converter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 48 · function

```
coordinate_type boost::geometry::detail::degree_radian_converter::get(Geometry const & geometry)
```

AST · строки 48–55

```
50 Возвращает util::numeric_cast < coordinate_type >(geometry::get<Dimension>(geometry) * math::d2r<coordinate_type>())
```

<a id="sym-1652793"></a>

## boost::geometry::detail::degree_radian_converter::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 57 · function

```
void boost::geometry::detail::degree_radian_converter::set(Geometry & geometry,coordinate_type const & radians)
```

AST · строки 57–63

```
59 Вызывает geometry::set<Dimension>(geometry, util::numeric_cast < coordinate_type >(radians * math::r2d<coordinate_type>()))
```

<a id="sym-1652794"></a>

## boost::geometry::detail::radian_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 74 · function

```
coordinate_type boost::geometry::detail::radian_access::get(Geometry const & geometry)
```

AST · строки 74–77

```
76 Возвращает geometry::get<Dimension>(geometry)
```

<a id="sym-1652795"></a>

## boost::geometry::detail::radian_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 79 · function

```
void boost::geometry::detail::radian_access::set(Geometry & geometry,coordinate_type const & radians)
```

AST · строки 79–82

```
81 Вызывает geometry::set<Dimension>(geometry, radians)
```

<a id="sym-1652796"></a>

## boost::geometry::detail::degree_radian_converter_box_segment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 113 · function

```
coordinate_type boost::geometry::detail::degree_radian_converter_box_segment::get(Geometry const & geometry)
```

AST · строки 113–120

```
115 Возвращает util::numeric_cast < coordinate_type >(geometry::get<Index, Dimension>(geometry) * math::d2r<coordinate_type>())
```

<a id="sym-1652797"></a>

## boost::geometry::detail::degree_radian_converter_box_segment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 122 · function

```
void boost::geometry::detail::degree_radian_converter_box_segment::set(Geometry & geometry,coordinate_type const & radians)
```

AST · строки 122–128

```
124 Вызывает geometry::set<Index, Dimension>(geometry, util::numeric_cast < coordinate_type >(radians * math::r2d<coordinate_type>()))
```

<a id="sym-1652798"></a>

## boost::geometry::detail::radian_access_box_segment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 139 · function

```
coordinate_type boost::geometry::detail::radian_access_box_segment::get(Geometry const & geometry)
```

AST · строки 139–142

```
141 Возвращает geometry::get<Index, Dimension>(geometry)
```

<a id="sym-1652799"></a>

## boost::geometry::detail::radian_access_box_segment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 144 · function

```
void boost::geometry::detail::radian_access_box_segment::set(Geometry & geometry,coordinate_type const & radians)
```

AST · строки 144–147

```
146 Вызывает geometry::set<Index, Dimension>(geometry, radians)
```

<a id="sym-1652800"></a>

## boost::geometry::get_as_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 191 · function

```
fp_coordinate_type<Geometry>::type boost::geometry::get_as_radian(Geometry const & geometry)
```

AST · строки 191–195

```
193 Возвращает detail::radian_access<Dimension, Geometry, coordinate_system_t<Geometry>>::get(geometry)
```

<a id="sym-1652801"></a>

## boost::geometry::set_from_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 210 · function

```
void boost::geometry::set_from_radian(Geometry & geometry,typename fp_coordinate_type<Geometry>::type const & radians)
```

AST · строки 210–215

```
213 Вызывает detail::radian_access<Dimension, Geometry, coordinate_system_t<Geometry>>::set(geometry, radians)
```

<a id="sym-1652802"></a>

## boost::geometry::get_as_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 231 · function

```
fp_coordinate_type<Geometry>::type boost::geometry::get_as_radian(Geometry const & geometry)
```

AST · строки 231–235

```
233 Возвращает detail::radian_access_box_segment<Index, Dimension, Geometry, coordinate_system_t<Geometry>>::get(geometry)
```

<a id="sym-1652803"></a>

## boost::geometry::set_from_radian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radian_access.hpp, строка 251 · function

```
void boost::geometry::set_from_radian(Geometry & geometry,typename fp_coordinate_type<Geometry>::type const & radians)
```

AST · строки 251–256

```
254 Вызывает detail::radian_access_box_segment<Index, Dimension, Geometry, coordinate_system_t<Geometry>>::set(geometry, radians)
```

<a id="sym-1652804"></a>

## boost::geometry::get_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 139 · function

```
radius_type_t<Geometry> boost::geometry::get_radius(Geometry const & geometry)
```

AST · строки 139–148

```
141 Возвращает core_dispatch::radius_access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, I, std::is_pointer<Geometry>::value >::get(geometry)
```

<a id="sym-1652805"></a>

## boost::geometry::set_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 158 · function

```
void boost::geometry::set_radius(Geometry & geometry,radius_type_t<Geometry> const & radius)
```

AST · строки 158–168

```
161 Вызывает core_dispatch::radius_access < tag_t<Geometry>, util::remove_cptrref_t<Geometry>, I, std::is_pointer<Geometry>::value >::set(geometry, radius)
```

<a id="sym-1652806"></a>

## boost::geometry::detail::radius_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 179 · function

```
radius_type_t<Geometry> boost::geometry::detail::radius_access::get(Geometry const & geometry)
```

AST · строки 179–182

```
181 Возвращает traits::radius_access<Geometry, Dimension>::get(geometry)
```

<a id="sym-1652807"></a>

## boost::geometry::detail::radius_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 183 · function

```
void boost::geometry::detail::radius_access::set(Geometry & geometry,radius_type_t<Geometry> const & value)
```

AST · строки 183–187

```
186 Вызывает traits::radius_access<Geometry, Dimension>::set(geometry, value)
```

<a id="sym-1652808"></a>

## boost::geometry::core_dispatch::radius_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 206 · function

```
radius_type_t<Geometry> boost::geometry::core_dispatch::radius_access::get(const Geometry * geometry)
```

AST · строки 206–215

```
208 Возвращает radius_access < Tag, Geometry, Dimension, std::is_pointer<Geometry>::value >::get(*geometry)
```

<a id="sym-1652809"></a>

## boost::geometry::core_dispatch::radius_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/radius.hpp, строка 217 · function

```
void boost::geometry::core_dispatch::radius_access::set(Geometry * geometry,radius_type_t<Geometry> const & value)
```

AST · строки 217–226

```
219 Возвращает radius_access < Tag, Geometry, Dimension, std::is_pointer<Geometry>::value >::set(*geometry, value)
```

<a id="sym-1652810"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/visit.hpp, строка 46 · function

```
void boost::geometry::traits::visit::apply(Function && function,Variant1 && variant1,Variant2 && variant2)
```

AST · строки 46–57

```
48 Вызывает visit<util::remove_cref_t<Variant1>>::apply([&](auto && g1) { using ref1_t = decltype(g1); visit<util::remove_cref_t<Variant2>>::apply([&](auto && g2) { function(std::forward<ref1_t>(g1), std::forward<decltype(g2)>(g2)); }, std::forward<Variant2>(variant2)); }, std::forward<Variant1>(variant1))
```

<a id="sym-1652811"></a>

## boost::geometry::traits::visit::apply::__anon0a5a15020102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/visit.hpp, строка 49 · function

```
boost::geometry::traits::visit::apply::__anon0a5a15020102(auto && g1)
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [&]
50 Операция — using ref1_t = decltype(g1);
51 Вызывает visit<util::remove_cref_t<Variant2>>::apply([&](auto && g2) { function(std::forward<ref1_t>(g1), std::forward<decltype(g2)>(g2)); }, std::forward<Variant2>(variant2))
```

<a id="sym-1652812"></a>

## boost::geometry::traits::visit::apply::__anon0a5a15020102::__anon0a5a15020202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/visit.hpp, строка 52 · function

```
boost::geometry::traits::visit::apply::__anon0a5a15020102::__anon0a5a15020202(auto && g2)
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [&]
53 Вызывает function(std::forward<ref1_t>(g1), std::forward<decltype(g2)>(g2))
```

<a id="sym-1652813"></a>

## boost::geometry::traits::iter_visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/core/visit.hpp, строка 65 · function

```
void boost::geometry::traits::iter_visit::apply(Function && function,Iterator iterator)
```

AST · строки 65–71

```
67 Операция — using value_t = typename boost::range_value<GeometryCollection>::type;
68 Операция — using reference_t = typename std::iterator_traits<Iterator>::reference;
69 Вызывает visit<value_t>::apply(std::forward<Function>(function), std::forward<reference_t>(*iterator))
```

<a id="sym-1652814"></a>

## boost::geometry::formula::andoyer_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/andoyer_inverse.hpp, строка 59 · function

```
result_type boost::geometry::formula::andoyer_inverse::apply(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2,Spheroid const & spheroid)
```

AST с фрагментами · строки 59–243

```
65 Объявляет — result_type result;
69 Если ( math::equals(lon1, lon2) && math::equals(lat1, lat2) )
71   Возвращает result
74 Объявляет — CT const c0 = CT(0);
75 Объявляет — CT const c1 = CT(1);
76 Объявляет — CT const pi = math::pi<CT>();
77 Объявляет — CT const f = formula::flattening<CT>(spheroid);
79 Объявляет — CT const dlon = lon2 - lon1;
80 Объявляет — CT const sin_dlon = sin(dlon);
81 Объявляет — CT const cos_dlon = cos(dlon);
82 Объявляет — CT const sin_lat1 = sin(lat1);
83 Объявляет — CT const cos_lat1 = cos(lat1);
84 Объявляет — CT const sin_lat2 = sin(lat2);
85 Объявляет — CT const cos_lat2 = cos(lat2);
90 Объявляет — CT cos_d = sin_lat1*sin_lat2 + cos_lat1*cos_lat2*cos_dlon;
92 Если (cos_d < -c1)
93   Записывает в cos_d значение -c1
94 Иначе
94   Если (cos_d > c1)
95     Записывает в cos_d значение c1
97 Объявляет — CT const d = acos(cos_d);
98 Объявляет — CT const sin_d = sin(d);
100 Фрагмент с неоднозначным синтаксисом — if
100 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableDistance)
125 Фрагмент с неоднозначным синтаксисом — if
125 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcAzimuths)
231 Фрагмент с неоднозначным синтаксисом — if
231 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
242 Возвращает result
```

<a id="sym-1652815"></a>

## boost::geometry::formula::andoyer_inverse::normalize_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/andoyer_inverse.hpp, строка 246 · function

```
void boost::geometry::formula::andoyer_inverse::normalize_azimuth(CT & azimuth,CT const & A,CT const & dA)
```

AST · строки 246–286

```
248 Объявляет — CT const c0 = 0;
250 Если (A >= c0)
252   Если (dA >= c0)
254     Если (azimuth < c0)
256       Записывает в azimuth значение c0
259   Иначе
261     Объявляет — CT const pi = math::pi<CT>();
262     Если (azimuth > pi)
264       Записывает в azimuth значение pi
268 Иначе
270   Если (dA <= c0)
272     Если (azimuth > c0)
274       Записывает в azimuth значение c0
277   Иначе
279     Объявляет — CT const minus_pi = -math::pi<CT>();
280     Если (azimuth < minus_pi)
282       Записывает в azimuth значение minus_pi
```

<a id="sym-1652816"></a>

## boost::geometry::formula::area_formulas::horner_evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 55 · function

```
NT boost::geometry::formula::area_formulas::horner_evaluate(NT const & x,IteratorType begin,IteratorType end)
```

AST · строки 55–67

```
59 Объявляет — NT result(0);
60 Объявляет — IteratorType it = end;
61 Тело цикла — do
63   Записывает в result значение result * x + *--it
61 Условие продолжения — (it != begin)
66 Возвращает result
```

<a id="sym-1652817"></a>

## boost::geometry::formula::area_formulas::clenshaw_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 74 · function

```
NT boost::geometry::formula::area_formulas::clenshaw_sum(NT const & cosx,IteratorType begin,IteratorType end)
```

AST · строки 74–92

```
78 Объявляет — IteratorType it = end;
79 Объявляет — bool odd = true;
80 Объявляет — CT b_k, b_k1(0), b_k2(0);
81 Тело цикла — do
83   Объявляет — CT c_k = odd ? *--it : NT(0);
84   Записывает в b_k значение c_k + NT(2) * cosx * b_k1 - b_k2
85   Записывает в b_k2 значение b_k1
86   Записывает в b_k1 значение b_k
87   Записывает в odd значение !odd
81 Условие продолжения — (it != begin)
91 Возвращает *begin + b_k1 * cosx - b_k2
```

<a id="sym-1652818"></a>

## boost::geometry::formula::area_formulas::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 95 · function

```
void boost::geometry::formula::area_formulas::normalize(T & x,T & y)
```

AST · строки 95–100

```
97 Объявляет — T h = boost::math::hypot(x, y);
98 Обновляет x операцией /= с h
99 Обновляет y операцией /= с h
```

<a id="sym-1652819"></a>

## boost::geometry::formula::area_formulas::evaluate_coeffs_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 176 · function

```
void boost::geometry::formula::area_formulas::evaluate_coeffs_n(CT const & n,CT coeffs_n[])
```

AST · строки 176–249

```
178 Выбор ветви — switch (SeriesOrder)
179   Ветка 0
180     Записывает в coeffs_n[0] значение CT(2)/CT(3)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка 1
183     Записывает в coeffs_n[0] значение (CT(10)-CT(4)*n)/CT(15)
184     Записывает в coeffs_n[1] значение -CT(1)/CT(5)
185     Записывает в coeffs_n[2] значение CT(1)/CT(45)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка 2
188     Записывает в coeffs_n[0] значение (n*(CT(8)*n-CT(28))+CT(70))/CT(105)
189     Записывает в coeffs_n[1] значение (CT(16)*n-CT(7))/CT(35)
190     Записывает в coeffs_n[2] значение -CT(2)/CT(105)
191     Записывает в coeffs_n[3] значение (CT(7)-CT(16)*n)/CT(315)
192     Записывает в coeffs_n[4] значение -CT(2)/CT(105)
193     Записывает в coeffs_n[5] значение CT(4)/CT(525)
194     Выходит из ближайшего цикла или switch — break;
195   Ветка 3
196     Записывает в coeffs_n[0] значение (n*(n*(CT(4)*n+CT(24))-CT(84))+CT(210))/CT(315)
197     Записывает в coeffs_n[1] значение ((CT(48)-CT(32)*n)*n-CT(21))/CT(105)
198     Записывает в coeffs_n[2] значение (-CT(32)*n-CT(6))/CT(315)
199     Записывает в coeffs_n[3] значение CT(11)/CT(315)
200     Записывает в coeffs_n[4] значение (n*(CT(32)*n-CT(48))+CT(21))/CT(945)
201     Записывает в coeffs_n[5] значение (CT(64)*n-CT(18))/CT(945)
202     Записывает в coeffs_n[6] значение -CT(1)/CT(105)
203     Записывает в coeffs_n[7] значение (CT(12)-CT(32)*n)/CT(1575)
204     Записывает в coeffs_n[8] значение -CT(8)/CT(1575)
205     Записывает в coeffs_n[9] значение CT(8)/CT(2205)
206     Выходит из ближайшего цикла или switch — break;
207   Ветка 4
208     Записывает в coeffs_n[0] значение (n*(n*(n*(CT(16)*n+CT(44))+CT(264))-CT(924))+CT(2310))/CT(3465)
209     Записывает в coeffs_n[1] значение (n*(n*(CT(48)*n-CT(352))+CT(528))-CT(231))/CT(1155)
210     Записывает в coeffs_n[2] значение (n*(CT(1088)*n-CT(352))-CT(66))/CT(3465)
211     Записывает в coeffs_n[3] значение (CT(121)-CT(368)*n)/CT(3465)
212     Записывает в coeffs_n[4] значение CT(4)/CT(1155)
213     Записывает в coeffs_n[5] значение (n*((CT(352)-CT(48)*n)*n-CT(528))+CT(231))/CT(10395)
214     Записывает в coeffs_n[6] значение ((CT(704)-CT(896)*n)*n-CT(198))/CT(10395)
215     Записывает в coeffs_n[7] значение (CT(80)*n-CT(99))/CT(10395)
216     Записывает в coeffs_n[8] значение CT(4)/CT(1155)
217     Записывает в coeffs_n[9] значение (n*(CT(320)*n-CT(352))+CT(132))/CT(17325)
218     Записывает в coeffs_n[10] значение (CT(384)*n-CT(88))/CT(17325)
219     Записывает в coeffs_n[11] значение -CT(8)/CT(1925)
220     Записывает в coeffs_n[12] значение (CT(88)-CT(256)*n)/CT(24255)
221     Записывает в coeffs_n[13] значение -CT(16)/CT(8085)
222     Записывает в coeffs_n[14] значение CT(64)/CT(31185)
223     Выходит из ближайшего цикла или switch — break;
224   Ветка 5
225     Записывает в coeffs_n[0] значение (n*(n*(n*(n*(CT(100)*n+CT(208))+CT(572))+CT(3432))-CT(12012))+CT(30030)) /CT(45045)
227     Записывает в coeffs_n[1] значение (n*(n*(n*(CT(64)*n+CT(624))-CT(4576))+CT(6864))-CT(3003))/CT(15015)
228     Записывает в coeffs_n[2] значение (n*((CT(14144)-CT(10656)*n)*n-CT(4576))-CT(858))/CT(45045)
229     Записывает в coeffs_n[3] значение ((-CT(224)*n-CT(4784))*n+CT(1573))/CT(45045)
230     Записывает в coeffs_n[4] значение (CT(1088)*n+CT(156))/CT(45045)
231     Записывает в coeffs_n[5] значение CT(97)/CT(15015)
232     Записывает в coeffs_n[6] значение (n*(n*((-CT(64)*n-CT(624))*n+CT(4576))-CT(6864))+CT(3003))/CT(135135)
233     Записывает в coeffs_n[7] значение (n*(n*(CT(5952)*n-CT(11648))+CT(9152))-CT(2574))/CT(135135)
234     Записывает в coeffs_n[8] значение (n*(CT(5792)*n+CT(1040))-CT(1287))/CT(135135)
235     Записывает в coeffs_n[9] значение (CT(468)-CT(2944)*n)/CT(135135)
236     Записывает в coeffs_n[10] значение CT(1)/CT(9009)
237     Записывает в coeffs_n[11] значение (n*((CT(4160)-CT(1440)*n)*n-CT(4576))+CT(1716))/CT(225225)
238     Записывает в coeffs_n[12] значение ((CT(4992)-CT(8448)*n)*n-CT(1144))/CT(225225)
239     Записывает в coeffs_n[13] значение (CT(1856)*n-CT(936))/CT(225225)
240     Записывает в coeffs_n[14] значение CT(8)/CT(10725)
241     Записывает в coeffs_n[15] значение (n*(CT(3584)*n-CT(3328))+CT(1144))/CT(315315)
242     Записывает в coeffs_n[16] значение (CT(1024)*n-CT(208))/CT(105105)
243     Записывает в coeffs_n[17] значение -CT(136)/CT(63063)
244     Записывает в coeffs_n[18] значение (CT(832)-CT(2560)*n)/CT(405405)
245     Записывает в coeffs_n[19] значение -CT(128)/CT(135135)
246     Записывает в coeffs_n[20] значение CT(128)/CT(99099)
247     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1652820"></a>

## boost::geometry::formula::area_formulas::evaluate_coeffs_ep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 254 · function

```
void boost::geometry::formula::area_formulas::evaluate_coeffs_ep(CT const & ep,CT coeffs_n[])
```

AST · строки 254–326

```
256 Выбор ветви — switch (SeriesOrder)
257   Ветка 0
258     Записывает в coeffs_n[0] значение CT(2)/CT(3)
259     Выходит из ближайшего цикла или switch — break;
260   Ветка 1
261     Записывает в coeffs_n[0] значение (CT(10)-ep)/CT(15)
262     Записывает в coeffs_n[1] значение -CT(1)/CT(20)
263     Записывает в coeffs_n[2] значение CT(1)/CT(180)
264     Выходит из ближайшего цикла или switch — break;
265   Ветка 2
266     Записывает в coeffs_n[0] значение (ep*(CT(4)*ep-CT(7))+CT(70))/CT(105)
267     Записывает в coeffs_n[1] значение (CT(4)*ep-CT(7))/CT(140)
268     Записывает в coeffs_n[2] значение CT(1)/CT(42)
269     Записывает в coeffs_n[3] значение (CT(7)-CT(4)*ep)/CT(1260)
270     Записывает в coeffs_n[4] значение -CT(1)/CT(252)
271     Записывает в coeffs_n[5] значение CT(1)/CT(2100)
272     Выходит из ближайшего цикла или switch — break;
273   Ветка 3
274     Записывает в coeffs_n[0] значение (ep*((CT(12)-CT(8)*ep)*ep-CT(21))+CT(210))/CT(315)
275     Записывает в coeffs_n[1] значение ((CT(12)-CT(8)*ep)*ep-CT(21))/CT(420)
276     Записывает в coeffs_n[2] значение (CT(3)-CT(2)*ep)/CT(126)
277     Записывает в coeffs_n[3] значение -CT(1)/CT(72)
278     Записывает в coeffs_n[4] значение (ep*(CT(8)*ep-CT(12))+CT(21))/CT(3780)
279     Записывает в coeffs_n[5] значение (CT(2)*ep-CT(3))/CT(756)
280     Записывает в coeffs_n[6] значение CT(1)/CT(360)
281     Записывает в coeffs_n[7] значение (CT(3)-CT(2)*ep)/CT(6300)
282     Записывает в coeffs_n[8] значение -CT(1)/CT(1800)
283     Записывает в coeffs_n[9] значение CT(1)/CT(17640)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка 4
286     Записывает в coeffs_n[0] значение (ep*(ep*(ep*(CT(64)*ep-CT(88))+CT(132))-CT(231))+CT(2310))/CT(3465)
287     Записывает в coeffs_n[1] значение (ep*(ep*(CT(64)*ep-CT(88))+CT(132))-CT(231))/CT(4620)
288     Записывает в coeffs_n[2] значение (ep*(CT(16)*ep-CT(22))+CT(33))/CT(1386)
289     Записывает в coeffs_n[3] значение (CT(8)*ep-CT(11))/CT(792)
290     Записывает в coeffs_n[4] значение CT(1)/CT(110)
291     Записывает в coeffs_n[5] значение (ep*((CT(88)-CT(64)*ep)*ep-CT(132))+CT(231))/CT(41580)
292     Записывает в coeffs_n[6] значение ((CT(22)-CT(16)*ep)*ep-CT(33))/CT(8316)
293     Записывает в coeffs_n[7] значение (CT(11)-CT(8)*ep)/CT(3960)
294     Записывает в coeffs_n[8] значение -CT(1)/CT(495)
295     Записывает в coeffs_n[9] значение (ep*(CT(16)*ep-CT(22))+CT(33))/CT(69300)
296     Записывает в coeffs_n[10] значение (CT(8)*ep-CT(11))/CT(19800)
297     Записывает в coeffs_n[11] значение CT(1)/CT(1925)
298     Записывает в coeffs_n[12] значение (CT(11)-CT(8)*ep)/CT(194040)
299     Записывает в coeffs_n[13] значение -CT(1)/CT(10780)
300     Записывает в coeffs_n[14] значение CT(1)/CT(124740)
301     Выходит из ближайшего цикла или switch — break;
302   Ветка 5
303     Записывает в coeffs_n[0] значение (ep*(ep*(ep*((CT(832)-CT(640)*ep)*ep-CT(1144))+CT(1716))-CT(3003))+CT(30030))/CT(45045)
304     Записывает в coeffs_n[1] значение (ep*(ep*((CT(832)-CT(640)*ep)*ep-CT(1144))+CT(1716))-CT(3003))/CT(60060)
305     Записывает в coeffs_n[2] значение (ep*((CT(208)-CT(160)*ep)*ep-CT(286))+CT(429))/CT(18018)
306     Записывает в coeffs_n[3] значение ((CT(104)-CT(80)*ep)*ep-CT(143))/CT(10296)
307     Записывает в coeffs_n[4] значение (CT(13)-CT(10)*ep)/CT(1430)
308     Записывает в coeffs_n[5] значение -CT(1)/CT(156)
309     Записывает в coeffs_n[6] значение (ep*(ep*(ep*(CT(640)*ep-CT(832))+CT(1144))-CT(1716))+CT(3003))/CT(540540)
310     Записывает в coeffs_n[7] значение (ep*(ep*(CT(160)*ep-CT(208))+CT(286))-CT(429))/CT(108108)
311     Записывает в coeffs_n[8] значение (ep*(CT(80)*ep-CT(104))+CT(143))/CT(51480)
312     Записывает в coeffs_n[9] значение (CT(10)*ep-CT(13))/CT(6435)
313     Записывает в coeffs_n[10] значение CT(5)/CT(3276)
314     Записывает в coeffs_n[11] значение (ep*((CT(208)-CT(160)*ep)*ep-CT(286))+CT(429))/CT(900900)
315     Записывает в coeffs_n[12] значение ((CT(104)-CT(80)*ep)*ep-CT(143))/CT(257400)
316     Записывает в coeffs_n[13] значение (CT(13)-CT(10)*ep)/CT(25025)
317     Записывает в coeffs_n[14] значение -CT(1)/CT(2184)
318     Записывает в coeffs_n[15] значение (ep*(CT(80)*ep-CT(104))+CT(143))/CT(2522520)
319     Записывает в coeffs_n[16] значение (CT(10)*ep-CT(13))/CT(140140)
320     Записывает в coeffs_n[17] значение CT(5)/CT(45864)
321     Записывает в coeffs_n[18] значение (CT(13)-CT(10)*ep)/CT(1621620)
322     Записывает в coeffs_n[19] значение -CT(1)/CT(58968)
323     Записывает в coeffs_n[20] значение CT(1)/CT(792792)
324     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1652821"></a>

## boost::geometry::formula::area_formulas::evaluate_coeffs_var2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 333 · function

```
void boost::geometry::formula::area_formulas::evaluate_coeffs_var2(CT const & var2,CoeffsType const coeffs1[],CT coeffs2[])
```

AST · строки 333–345

```
337 Объявляет — std::size_t begin(0), end(0);
338 Цикл — for(std::size_t i = 0; i <= SeriesOrder; i++)
340   Записывает в end значение begin + SeriesOrder + 1 - i
341   Записывает в coeffs2[i] значение ((i==0) ? CT(1) : math::pow(var2, int(i))) * horner_evaluate(var2, coeffs1 + begin, coeffs1 + end)
343   Записывает в begin значение end
```

<a id="sym-1652822"></a>

## boost::geometry::formula::area_formulas::trapezoidal_formula

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 347 · function

```
CT boost::geometry::formula::area_formulas::trapezoidal_formula(CT lat1r,CT lat2r,CT lon21r)
```

AST · строки 347–355

```
349 Объявляет — CT const c1 = CT(1);
350 Объявляет — CT const c2 = CT(2);
351 Объявляет — CT const tan_lat1 = tan(lat1r / c2);
352 Объявляет — CT const tan_lat2 = tan(lat2r / c2);
354 Возвращает c2 * atan(((tan_lat1 + tan_lat2) / (c1 + tan_lat1 * tan_lat2))* tan(lon21r / c2))
```

<a id="sym-1652823"></a>

## boost::geometry::formula::area_formulas::spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 365 · function

```
CT boost::geometry::formula::area_formulas::spherical(PointOfSegment const & p1,PointOfSegment const & p2)
```

AST с фрагментами · строки 365–416

```
368 Объявляет — CT const pi = math::pi<CT>();
370 Объявляет — CT excess;
372 Объявляет — CT const lon1r = get_as_radian<0>(p1);
373 Объявляет — CT const lat1r = get_as_radian<1>(p1);
374 Объявляет — CT const lon2r = get_as_radian<0>(p2);
375 Объявляет — CT const lat2r = get_as_radian<1>(p2);
377 Объявляет — CT lon12r = lon2r - lon1r;
378 Вызывает math::normalize_longitude<radian, CT>(lon12r)
380 Если (lon12r == pi || lon12r == -pi)
382   Возвращает pi
385 Фрагмент с неоднозначным синтаксисом — if
385 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (LongSegment)
410 Операция — else { excess = trapezoidal_formula(lat1r, lat2r, lon12r)
```

<a id="sym-1652824"></a>

## boost::geometry::formula::area_formulas::return_type_ellipsoidal::return_type_ellipsoidal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 420 · function

```
boost::geometry::formula::area_formulas::return_type_ellipsoidal::return_type_ellipsoidal()
```

AST · строки 420–423

```
421 Инициализирует — : spherical_term(0), ellipsoidal_term(0)
423 Пустое тело функции.
```

<a id="sym-1652825"></a>

## boost::geometry::formula::area_formulas::ellipsoidal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 438 · function

```
auto boost::geometry::formula::area_formulas::ellipsoidal(PointOfSegment const & p1,PointOfSegment const & p2,SpheroidConst const & spheroid_const)
```

AST · строки 438–586

```
442 Объявляет — return_type_ellipsoidal result;
444 Объявляет — CT const lon1r = get_as_radian<0>(p1);
445 Объявляет — CT const lat1r = get_as_radian<1>(p1);
446 Объявляет — CT const lon2r = get_as_radian<0>(p2);
447 Объявляет — CT const lat2r = get_as_radian<1>(p2);
451 Операция — using inverse_type = Inverse<CT, true, true, true, false, false>;
452 Объявляет — auto i_res = inverse_type::apply(lon1r, lat1r, lon2r, lat2r, spheroid_const.m_spheroid);
454 Объявляет — CT const alp1 = i_res.azimuth;
455 Объявляет — CT const alp2 = i_res.reverse_azimuth;
459 Объявляет — CT const c0 = CT(0);
460 Объявляет — CT const c1 = CT(1);
461 Объявляет — CT const c2 = CT(2);
462 Объявляет — CT const pi = math::pi<CT>();
463 Объявляет — CT const half_pi = pi / c2;
464 Объявляет — CT const ep = spheroid_const.m_ep;
465 Объявляет — CT const one_minus_f = c1 - spheroid_const.m_f;
483 Объявляет — CT const tan_bet1 = tan(lat1r) * one_minus_f;
484 Объявляет — CT const tan_bet2 = tan(lat2r) * one_minus_f;
485 Объявляет — CT const cos_bet1 = cos(atan(tan_bet1));
486 Объявляет — CT const cos_bet2 = cos(atan(tan_bet2));
487 Объявляет — CT const sin_bet1 = tan_bet1 * cos_bet1;
488 Объявляет — CT const sin_bet2 = tan_bet2 * cos_bet2;
490 Объявляет — CT const sin_alp1 = sin(alp1);
491 Объявляет — CT const cos_alp1 = cos(alp1);
492 Объявляет — CT const cos_alp2 = cos(alp2);
493 Объявляет — CT const sin_alp0 = sin_alp1 * cos_bet1;
497 Объявляет — CT excess;
499 Объявляет — CT lon12r = lon2r - lon1r;
500 Вызывает math::normalize_longitude<radian, CT>(lon12r)
503 Если (lon12r == pi || lon12r == -pi)
505   Записывает в result.spherical_term значение pi
507 Иначе
509   Объявляет — bool const meridian = lon12r == c0 || lat1r == half_pi || lat1r == -half_pi || lat2r == half_pi || lat2r == -half_pi;
513   Если (!meridian && (i_res.distance) < mean_radius<CT>(spheroid_const.m_spheroid) / CT(638))
516     Записывает в excess значение trapezoidal_formula(lat1r, lat2r, lon12r)
518   Иначе
531     Записывает в excess значение alp2 - alp1
534   Записывает в result.spherical_term значение excess
539 Объявляет — CT const cos_alp0 = math::sqrt(c1 - math::sqr(sin_alp0));
541 Объявляет — CT cos_sig1 = cos_alp1 * cos_bet1;
542 Объявляет — CT cos_sig2 = cos_alp2 * cos_bet2;
543 Объявляет — CT sin_sig1 = sin_bet1;
544 Объявляет — CT sin_sig2 = sin_bet2;
546 Вызывает normalize(sin_sig1, cos_sig1)
547 Вызывает normalize(sin_sig2, cos_sig2)
549 Объявляет — CT coeffs[SeriesOrder + 1];
551 Если (ExpandEpsN)
553   Объявляет — CT const k2 = math::sqr(ep * cos_alp0);
554   Объявляет — CT const sqrt_k2_plus_one = math::sqrt(c1 + k2);
555   Объявляет — CT const eps = (sqrt_k2_plus_one - c1) / (sqrt_k2_plus_one + c1);
559   Вызывает evaluate_coeffs_var2(eps, spheroid_const.m_coeffs_var, coeffs)
561 Иначе
564   Объявляет — CT const k2 = math::sqr(ep * cos_alp0);
565   Объявляет — CT const ep2 = math::sqr(ep);
567   Объявляет — CT coeffs_var[((SeriesOrder+2)*(SeriesOrder+1))/2];
570   Вызывает evaluate_coeffs_ep(ep2, coeffs_var)
573   Вызывает evaluate_coeffs_var2(k2, coeffs_var, coeffs)
577 Объявляет — constexpr auto series_order_plus_one = SeriesOrder + 1;
578 Объявляет — CT const I12 = clenshaw_sum(cos_sig2, coeffs, coeffs + series_order_plus_one) - clenshaw_sum(cos_sig1, coeffs, coeffs + series_order_plus_one);
583 Записывает в result.ellipsoidal_term значение cos_alp0 * sin_alp0 * I12
585 Возвращает result
```

<a id="sym-1652826"></a>

## boost::geometry::formula::area_formulas::crosses_prime_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/area_formulas.hpp, строка 591 · function

```
bool boost::geometry::formula::area_formulas::crosses_prime_meridian(PointOfSegment const & p1,PointOfSegment const & p2)
```

AST · строки 591–616

```
594 Объявляет — CT const pi = geometry::math::pi<CT>();
595 Объявляет — CT const two_pi = geometry::math::two_pi<CT>();
597 Объявляет — CT const lon1r = get_as_radian<0>(p1);
598 Объявляет — CT const lon2r = get_as_radian<0>(p2);
600 Объявляет — CT lon12 = lon2r - lon1r;
601 Вызывает math::normalize_longitude<radian, CT>(lon12)
604 Если (lon12 == pi || lon12 == -pi)
606   Возвращает true
609 Объявляет — CT const p1_lon = lon1r - ( std::floor( lon1r / two_pi ) * two_pi );
610 Объявляет — CT const p2_lon = lon2r - ( std::floor( lon2r / two_pi ) * two_pi );
612 Объявляет — CT const max_lon = (std::max)(p1_lon, p2_lon);
613 Объявляет — CT const min_lon = (std::min)(p1_lon, p2_lon);
615 Возвращает max_lon > pi && min_lon < pi && max_lon - min_lon > pi
```

<a id="sym-1652827"></a>

## boost::geometry::formula_dispatch::authalic_radius_sqr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/authalic_radius_sqr.hpp, строка 41 · function

```
ResultType boost::geometry::formula_dispatch::authalic_radius_sqr::apply(Geometry const & geometry)
```

AST · строки 41–44

```
43 Возвращает math::sqr<ResultType>(get_radius<0>(geometry))
```

<a id="sym-1652828"></a>

## boost::geometry::formula_dispatch::authalic_radius_sqr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/authalic_radius_sqr.hpp, строка 50 · function

```
ResultType boost::geometry::formula_dispatch::authalic_radius_sqr::apply(Geometry const & geometry)
```

AST · строки 50–56

```
52 Объявляет — ResultType const a2 = math::sqr<ResultType>(get_radius<0>(geometry));
53 Объявляет — ResultType const e2 = formula::eccentricity_sqr<ResultType>(geometry);
55 Возвращает apply(a2, e2)
```

<a id="sym-1652829"></a>

## boost::geometry::formula_dispatch::authalic_radius_sqr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/authalic_radius_sqr.hpp, строка 58 · function

```
ResultType boost::geometry::formula_dispatch::authalic_radius_sqr::apply(ResultType const & a2,ResultType const & e2)
```

AST · строки 58–75

```
60 Объявляет — ResultType const c0 = 0;
62 Если (math::equals(e2, c0))
64   Возвращает a2
67 Объявляет — ResultType const e = math::sqrt(e2);
68 Объявляет — ResultType const c2 = 2;
73 Объявляет — ResultType const c1 = 1;
74 Возвращает (a2 / c2) * ( c1 + (c1 - e2) * boost::math::atanh(e) / e )
```

<a id="sym-1652830"></a>

## boost::geometry::formula::authalic_radius_sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/authalic_radius_sqr.hpp, строка 86 · function

```
ResultType boost::geometry::formula::authalic_radius_sqr(Geometry const & geometry)
```

AST · строки 86–89

```
88 Возвращает formula_dispatch::authalic_radius_sqr<ResultType, Geometry>::apply(geometry)
```

<a id="sym-1652831"></a>

## boost::geometry::formula::differential_quantities::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/differential_quantities.hpp, строка 40 · function

```
void boost::geometry::formula::differential_quantities::apply(CT const & lon1,CT const & lat1,CT const & lon2,CT const & lat2,CT const & azimuth,CT const & reverse_azimuth,CT const & b,CT const & f,CT & reduced_length,CT & geodesic_scale)
```

AST · строки 40–56

```
46 Объявляет — CT const dlon = lon2 - lon1;
47 Объявляет — CT const sin_lat1 = sin(lat1);
48 Объявляет — CT const cos_lat1 = cos(lat1);
49 Объявляет — CT const sin_lat2 = sin(lat2);
50 Объявляет — CT const cos_lat2 = cos(lat2);
52 Вызывает apply(dlon, sin_lat1, cos_lat1, sin_lat2, cos_lat2, azimuth, reverse_azimuth, b, f, reduced_length, geodesic_scale)
```

<a id="sym-1652832"></a>

## boost::geometry::formula::differential_quantities::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/differential_quantities.hpp, строка 58 · function

```
void boost::geometry::formula::differential_quantities::apply(CT const & dlon,CT const & sin_lat1,CT const & cos_lat1,CT const & sin_lat2,CT const & cos_lat2,CT const & azimuth,CT const & reverse_azimuth,CT const & b,CT const & f,CT & reduced_length,CT & geodesic_scale)
```

AST с фрагментами · строки 58–145

```
65 Объявляет — CT const c0 = 0;
66 Объявляет — CT const c1 = 1;
67 Объявляет — CT const one_minus_f = c1 - f;
69 Объявляет — CT sin_bet1 = one_minus_f * sin_lat1;
70 Объявляет — CT sin_bet2 = one_minus_f * sin_lat2;
73 Если (math::equals(sin_bet1, c0) && math::equals(sin_bet2, c0))
75   Объявляет — CT const sig_12 = dlon / one_minus_f;
76   Фрагмент с неоднозначным синтаксисом — if
76   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableReducedLength)
85   Фрагмент с неоднозначным синтаксисом — if
85   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableGeodesicScale)
91 Иначе
93   Объявляет — CT const c2 = 2;
94   Объявляет — CT const e2 = f * (c2 - f);
95   Объявляет — CT const ep2 = e2 / math::sqr(one_minus_f);
97   Объявляет — CT const sin_alp1 = sin(azimuth);
98   Объявляет — CT const cos_alp1 = cos(azimuth);
100   Объявляет — CT const cos_alp2 = cos(reverse_azimuth);
102   Объявляет — CT cos_bet1 = cos_lat1;
103   Объявляет — CT cos_bet2 = cos_lat2;
105   Вызывает normalize(sin_bet1, cos_bet1)
106   Вызывает normalize(sin_bet2, cos_bet2)
108   Объявляет — CT sin_sig1 = sin_bet1;
109   Объявляет — CT cos_sig1 = cos_alp1 * cos_bet1;
110   Объявляет — CT sin_sig2 = sin_bet2;
111   Объявляет — CT cos_sig2 = cos_alp2 * cos_bet2;
113   Вызывает normalize(sin_sig1, cos_sig1)
114   Вызывает normalize(sin_sig2, cos_sig2)
116   Объявляет — CT const sin_alp0 = sin_alp1 * cos_bet1;
117   Объявляет — CT const cos_alp0_sqr = c1 - math::sqr(sin_alp0);
119   Объявляет — CT const J12 = BOOST_GEOMETRY_CONDITION(ApproxF) ? J12_f(sin_sig1, cos_sig1, sin_sig2, cos_sig2, cos_alp0_sqr, f) : J12_ep_sqr(sin_sig1, cos_sig1, sin_sig2, cos_sig2, cos_alp0_sqr, ep2) ;
123   Объявляет — CT const dn1 = math::sqrt(c1 + ep2 * math::sqr(sin_bet1));
124   Объявляет — CT const dn2 = math::sqrt(c1 + ep2 * math::sqr(sin_bet2));
126   Фрагмент с неоднозначным синтаксисом — if
126   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableReducedLength)
136   Фрагмент с неоднозначным синтаксисом — if
136   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableGeodesicScale)
```

<a id="sym-1652833"></a>

## boost::geometry::formula::differential_quantities::J12_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/differential_quantities.hpp, строка 162 · function

```
CT boost::geometry::formula::differential_quantities::J12_f(CT const & sin_sig1,CT const & cos_sig1,CT const & sin_sig2,CT const & cos_sig2,CT const & cos_alp0_sqr,CT const & f)
```

AST · строки 162–227

```
166 Если (BOOST_GEOMETRY_CONDITION(Order == 0))
168   Возвращает 0
171 Объявляет — CT const c2 = 2;
173 Объявляет — CT const sig_12 = atan2(cos_sig1 * sin_sig2 - sin_sig1 * cos_sig2, cos_sig1 * cos_sig2 + sin_sig1 * sin_sig2);
175 Объявляет — CT const sin_2sig1 = c2 * cos_sig1 * sin_sig1;
176 Объявляет — CT const sin_2sig2 = c2 * cos_sig2 * sin_sig2;
177 Объявляет — CT const sin_2sig_12 = sin_2sig2 - sin_2sig1;
178 Объявляет — CT const L1 = sig_12 - sin_2sig_12 / c2;
180 Если (BOOST_GEOMETRY_CONDITION(Order == 1))
182   Возвращает cos_alp0_sqr * f * L1
185 Объявляет — CT const sin_4sig1 = c2 * sin_2sig1 * (math::sqr(cos_sig1) - math::sqr(sin_sig1));
186 Объявляет — CT const sin_4sig2 = c2 * sin_2sig2 * (math::sqr(cos_sig2) - math::sqr(sin_sig2));
187 Объявляет — CT const sin_4sig_12 = sin_4sig2 - sin_4sig1;
189 Объявляет — CT const c8 = 8;
190 Объявляет — CT const c12 = 12;
191 Объявляет — CT const c16 = 16;
192 Объявляет — CT const c24 = 24;
194 Объявляет — CT const L2 = -( cos_alp0_sqr * sin_4sig_12 + (-c8 * cos_alp0_sqr + c12) * sin_2sig_12 + (c12 * cos_alp0_sqr - c24) * sig_12) / c16;
199 Если (BOOST_GEOMETRY_CONDITION(Order == 2))
201   Возвращает cos_alp0_sqr * f * (L1 + f * L2)
204 Объявляет — CT const c4 = 4;
205 Объявляет — CT const c9 = 9;
206 Объявляет — CT const c48 = 48;
207 Объявляет — CT const c60 = 60;
208 Объявляет — CT const c64 = 64;
209 Объявляет — CT const c96 = 96;
210 Объявляет — CT const c128 = 128;
211 Объявляет — CT const c144 = 144;
213 Объявляет — CT const cos_alp0_quad = math::sqr(cos_alp0_sqr);
214 Объявляет — CT const sin3_2sig1 = math::sqr(sin_2sig1) * sin_2sig1;
215 Объявляет — CT const sin3_2sig2 = math::sqr(sin_2sig2) * sin_2sig2;
216 Объявляет — CT const sin3_2sig_12 = sin3_2sig2 - sin3_2sig1;
218 Объявляет — CT const A = (c9 * cos_alp0_quad - c12 * cos_alp0_sqr) * sin_4sig_12;
219 Объявляет — CT const B = c4 * cos_alp0_quad * sin3_2sig_12;
220 Объявляет — CT const C = (-c48 * cos_alp0_quad + c96 * cos_alp0_sqr - c64) * sin_2sig_12;
221 Объявляет — CT const D = (c60 * cos_alp0_quad - c144 * cos_alp0_sqr + c128) * sig_12;
223 Объявляет — CT const L3 = (A + B + C + D) / c64;
226 Возвращает cos_alp0_sqr * f * (L1 + f * (L2 + f * L3))
```

<a id="sym-1652834"></a>

## boost::geometry::formula::differential_quantities::J12_ep_sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/differential_quantities.hpp, строка 241 · function

```
CT boost::geometry::formula::differential_quantities::J12_ep_sqr(CT const & sin_sig1,CT const & cos_sig1,CT const & sin_sig2,CT const & cos_sig2,CT const & cos_alp0_sqr,CT const & ep_sqr)
```

AST · строки 241–295

```
245 Если (BOOST_GEOMETRY_CONDITION(Order == 0))
247   Возвращает 0
250 Объявляет — CT const c2 = 2;
251 Объявляет — CT const c4 = 4;
253 Объявляет — CT const c2a0ep2 = cos_alp0_sqr * ep_sqr;
255 Объявляет — CT const sig_12 = atan2(cos_sig1 * sin_sig2 - sin_sig1 * cos_sig2, cos_sig1 * cos_sig2 + sin_sig1 * sin_sig2);
257 Объявляет — CT const sin_2sig1 = c2 * cos_sig1 * sin_sig1;
258 Объявляет — CT const sin_2sig2 = c2 * cos_sig2 * sin_sig2;
259 Объявляет — CT const sin_2sig_12 = sin_2sig2 - sin_2sig1;
261 Объявляет — CT const L1 = (c2 * sig_12 - sin_2sig_12) / c4;
263 Если (BOOST_GEOMETRY_CONDITION(Order == 1))
265   Возвращает c2a0ep2 * L1
268 Объявляет — CT const c8 = 8;
269 Объявляет — CT const c64 = 64;
271 Объявляет — CT const sin_4sig1 = c2 * sin_2sig1 * (math::sqr(cos_sig1) - math::sqr(sin_sig1));
272 Объявляет — CT const sin_4sig2 = c2 * sin_2sig2 * (math::sqr(cos_sig2) - math::sqr(sin_sig2));
273 Объявляет — CT const sin_4sig_12 = sin_4sig2 - sin_4sig1;
275 Объявляет — CT const L2 = (sin_4sig_12 - c8 * sin_2sig_12 + 12 * sig_12) / c64;
277 Если (BOOST_GEOMETRY_CONDITION(Order == 2))
279   Возвращает c2a0ep2 * (L1 + c2a0ep2 * L2)
282 Объявляет — CT const sin3_2sig1 = math::sqr(sin_2sig1) * sin_2sig1;
283 Объявляет — CT const sin3_2sig2 = math::sqr(sin_2sig2) * sin_2sig2;
284 Объявляет — CT const sin3_2sig_12 = sin3_2sig2 - sin3_2sig1;
286 Объявляет — CT const c9 = 9;
287 Объявляет — CT const c48 = 48;
288 Объявляет — CT const c60 = 60;
289 Объявляет — CT const c512 = 512;
291 Объявляет — CT const L3 = (c9 * sin_4sig_12 + c4 * sin3_2sig_12 - c48 * sin_2sig_12 + c60 * sig_12) / c512;
294 Возвращает c2a0ep2 * (L1 + c2a0ep2 * (L2 + c2a0ep2 * L3))
```

<a id="sym-1652835"></a>

## boost::geometry::formula::differential_quantities::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/differential_quantities.hpp, строка 297 · function

```
void boost::geometry::formula::differential_quantities::normalize(CT & x,CT & y)
```

AST · строки 297–302

```
299 Объявляет — CT const len = math::sqrt(math::sqr(x) + math::sqr(y));
300 Обновляет x операцией /= с len
301 Обновляет y операцией /= с len
```

<a id="sym-1652836"></a>

## boost::geometry::formula_dispatch::eccentricity_sqr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/eccentricity_sqr.hpp, строка 37 · function

```
ResultType boost::geometry::formula_dispatch::eccentricity_sqr::apply(Geometry const &)
```

Возвращает результат ResultType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ResultType(0)
```

<a id="sym-1652837"></a>

## boost::geometry::formula_dispatch::eccentricity_sqr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/eccentricity_sqr.hpp, строка 46 · function

```
ResultType boost::geometry::formula_dispatch::eccentricity_sqr::apply(Geometry const & geometry)
```

AST · строки 46–51

```
49 Возвращает ResultType(1) - math::sqr(ResultType(get_radius<2>(geometry)) / ResultType(get_radius<0>(geometry)))
```

<a id="sym-1652838"></a>

## boost::geometry::formula::eccentricity_sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/eccentricity_sqr.hpp, строка 62 · function

```
ResultType boost::geometry::formula::eccentricity_sqr(Geometry const & geometry)
```

AST · строки 62–65

```
64 Возвращает formula_dispatch::eccentricity_sqr<ResultType, Geometry>::apply(geometry)
```

<a id="sym-1652839"></a>

## boost::geometry::formula_dispatch::flattening::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/flattening.hpp, строка 35 · function

```
ResultType boost::geometry::formula_dispatch::flattening::apply(Geometry const &)
```

Возвращает результат ResultType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ResultType(0)
```

<a id="sym-1652840"></a>

## boost::geometry::formula_dispatch::flattening::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/flattening.hpp, строка 44 · function

```
ResultType boost::geometry::formula_dispatch::flattening::apply(Geometry const & geometry)
```

AST · строки 44–49

```
47 Возвращает ResultType(get_radius<0>(geometry) - get_radius<2>(geometry)) / ResultType(get_radius<0>(geometry))
```

<a id="sym-1652841"></a>

## boost::geometry::formula::flattening

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/flattening.hpp, строка 60 · function

```
ResultType boost::geometry::formula::flattening(Geometry const & geometry)
```

AST · строки 60–63

```
62 Возвращает formula_dispatch::flattening<ResultType, Geometry>::apply(geometry)
```

<a id="sym-1652842"></a>

## boost::geometry::formula::geo_to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 36 · function

```
Point3d boost::geometry::formula::geo_to_cart3d(PointGeo const & point_geo,Spheroid const & spheroid)
```

AST · строки 36–59

```
38 Операция — using calc_t = coordinate_type_t<Point3d>;
40 Объявляет — calc_t const c1 = 1;
41 Объявляет — calc_t const e_sqr = eccentricity_sqr<calc_t>(spheroid);
43 Объявляет — calc_t const lon = get_as_radian<0>(point_geo);
44 Объявляет — calc_t const lat = get_as_radian<1>(point_geo);
46 Объявляет — Point3d res;
48 Объявляет — calc_t const sin_lat = sin(lat);
51 Объявляет — calc_t const N = c1 / math::sqrt(c1 - e_sqr * math::sqr(sin_lat));
52 Объявляет — calc_t const N_cos_lat = N * cos(lat);
54 Вызывает set<0>(res, N_cos_lat * cos(lon))
55 Вызывает set<1>(res, N_cos_lat * sin(lon))
56 Вызывает set<2>(res, N * (c1 - e_sqr) * sin_lat)
58 Возвращает res
```

<a id="sym-1652843"></a>

## boost::geometry::formula::geo_to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 62 · function

```
void boost::geometry::formula::geo_to_cart3d(PointGeo const & point_geo,Point3d & result,Point3d & north,Point3d & east,Spheroid const & spheroid)
```

AST · строки 62–92

```
64 Операция — using calc_t = coordinate_type_t<Point3d>;
66 Объявляет — calc_t const c1 = 1;
67 Объявляет — calc_t const e_sqr = eccentricity_sqr<calc_t>(spheroid);
69 Объявляет — calc_t const lon = get_as_radian<0>(point_geo);
70 Объявляет — calc_t const lat = get_as_radian<1>(point_geo);
72 Объявляет — calc_t const sin_lon = sin(lon);
73 Объявляет — calc_t const cos_lon = cos(lon);
74 Объявляет — calc_t const sin_lat = sin(lat);
75 Объявляет — calc_t const cos_lat = cos(lat);
78 Объявляет — calc_t const N = c1 / math::sqrt(c1 - e_sqr * math::sqr(sin_lat));
79 Объявляет — calc_t const N_cos_lat = N * cos_lat;
81 Вызывает set<0>(result, N_cos_lat * cos_lon)
82 Вызывает set<1>(result, N_cos_lat * sin_lon)
83 Вызывает set<2>(result, N * (c1 - e_sqr) * sin_lat)
85 Вызывает set<0>(east, -sin_lon)
86 Вызывает set<1>(east, cos_lon)
87 Вызывает set<2>(east, 0)
89 Вызывает set<0>(north, -sin_lat * cos_lon)
90 Вызывает set<1>(north, -sin_lat * sin_lon)
91 Вызывает set<2>(north, cos_lat)
```

<a id="sym-1652844"></a>

## boost::geometry::formula::cart3d_to_geo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 95 · function

```
PointGeo boost::geometry::formula::cart3d_to_geo(Point3d const & point_3d,Spheroid const & spheroid)
```

AST · строки 95–139

```
97 Операция — using coord_t = coordinate_type_t<PointGeo>;
98 Операция — using calc_t = coordinate_type_t<Point3d>;
100 Объявляет — calc_t const c1 = 1;
102 Объявляет — calc_t const e_sqr = eccentricity_sqr<calc_t>(spheroid);
104 Объявляет — calc_t const x = get<0>(point_3d);
105 Объявляет — calc_t const y = get<1>(point_3d);
106 Объявляет — calc_t const z = get<2>(point_3d);
107 Объявляет — calc_t const xy_l = math::sqrt(math::sqr(x) + math::sqr(y));
109 Объявляет — calc_t const lonr = atan2(y, x);
115 Объявляет — calc_t const latr = atan2(z, (c1 - e_sqr) * xy_l);
121 Объявляет — PointGeo res;
123 Вызывает set_from_radian<0>(res, lonr)
124 Вызывает set_from_radian<1>(res, latr)
126 Объявляет — coord_t lon = get<0>(res);
127 Объявляет — coord_t lat = get<1>(res);
129 Вызывает math::normalize_spheroidal_coordinates < geometry::detail::coordinate_system_units_t<PointGeo>, coord_t >(lon, lat)
135 Вызывает set<0>(res, lon)
136 Вызывает set<1>(res, lat)
138 Возвращает res
```

<a id="sym-1652845"></a>

## boost::geometry::formula::projected_to_xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 142 · function

```
Point3d boost::geometry::formula::projected_to_xy(Point3d const & point_3d,Spheroid const & spheroid)
```

AST · строки 142–165

```
144 Операция — using coord_t = coordinate_type_t<Point3d>;
155 Объявляет — coord_t const c0 = 0;
156 Объявляет — coord_t const e_sqr = formula::eccentricity_sqr<coord_t>(spheroid);
158 Объявляет — Point3d res;
160 Вызывает set<0>(res, e_sqr * get<0>(point_3d))
161 Вызывает set<1>(res, e_sqr * get<1>(point_3d))
162 Вызывает set<2>(res, c0)
164 Возвращает res
```

<a id="sym-1652846"></a>

## boost::geometry::formula::projected_to_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 168 · function

```
Point3d boost::geometry::formula::projected_to_surface(Point3d const & direction,Spheroid const & spheroid)
```

AST · строки 168–202

```
170 Операция — using coord_t = coordinate_type_t<Point3d>;
173 Объявляет — coord_t const c2 = 2;
174 Объявляет — coord_t const c4 = 4;
182 Объявляет — coord_t const dx = get<0>(direction);
183 Объявляет — coord_t const dy = get<1>(direction);
184 Объявляет — coord_t const dz = get<2>(direction);
189 Объявляет — coord_t const a_sqr = 1;
190 Объявляет — coord_t const b_sqr = math::sqr(formula::unit_spheroid_b<coord_t>(spheroid));
192 Объявляет — coord_t const param_a = (dx*dx + dy*dy) / a_sqr + dz*dz / b_sqr;
193 Объявляет — coord_t const delta = c4 * param_a;
195 Объявляет — coord_t const t = math::sqrt(delta) / (c2 * param_a);
198 Объявляет — Point3d result = direction;
199 Вызывает multiply_value(result, t)
201 Возвращает result
```

<a id="sym-1652847"></a>

## boost::geometry::formula::projected_to_surface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 205 · function

```
bool boost::geometry::formula::projected_to_surface(Point3d const & origin,Point3d const & direction,Point3d & result1,Point3d & result2,Spheroid const & spheroid)
```

AST · строки 205–260

```
209 Операция — using coord_t = coordinate_type_t<Point3d>;
211 Объявляет — coord_t const c0 = 0;
212 Объявляет — coord_t const c1 = 1;
213 Объявляет — coord_t const c2 = 2;
214 Объявляет — coord_t const c4 = 4;
221 Объявляет — coord_t const ox = get<0>(origin);
222 Объявляет — coord_t const oy = get<1>(origin);
223 Объявляет — coord_t const oz = get<2>(origin);
224 Объявляет — coord_t const dx = get<0>(direction);
225 Объявляет — coord_t const dy = get<1>(direction);
226 Объявляет — coord_t const dz = get<2>(direction);
231 Объявляет — coord_t const a_sqr = 1;
232 Объявляет — coord_t const b_sqr = math::sqr(formula::unit_spheroid_b<coord_t>(spheroid));
234 Объявляет — coord_t const param_a = (dx*dx + dy*dy) / a_sqr + dz*dz / b_sqr;
235 Объявляет — coord_t const param_b = c2 * ((ox*dx + oy*dy) / a_sqr + oz*dz / b_sqr);
236 Объявляет — coord_t const param_c = (ox*ox + oy*oy) / a_sqr + oz*oz / b_sqr - c1;
238 Объявляет — coord_t const delta = math::sqr(param_b) - c4 * param_a*param_c;
241 Если (delta < c0 || param_a == 0)
243   Возвращает false
248 Объявляет — coord_t const sqrt_delta = math::sqrt(delta);
249 Объявляет — coord_t const two_a = c2 * param_a;
251 Объявляет — coord_t const t1 = (-param_b + sqrt_delta) / two_a;
252 Объявляет — coord_t const t2 = (-param_b - sqrt_delta) / two_a;
253 Вызывает geometry::detail::for_each_dimension<Point3d>([&](auto index) { set<index>(result1, get<index>(origin) + get<index>(direction) * t1); set<index>(result2, get<index>(origin) + get<index>(direction) * t2); })
259 Возвращает true
```

<a id="sym-1652848"></a>

## boost::geometry::formula::projected_to_surface::__anone495104c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 254 · function

```
boost::geometry::formula::projected_to_surface::__anone495104c0102(auto index)
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — [&]
255 Вызывает set<index>(result1, get<index>(origin) + get<index>(direction) * t1)
256 Вызывает set<index>(result2, get<index>(origin) + get<index>(direction) * t2)
```

<a id="sym-1652849"></a>

## boost::geometry::formula::great_elliptic_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 263 · function

```
bool boost::geometry::formula::great_elliptic_intersection(Point3d const & a1,Point3d const & a2,Point3d const & b1,Point3d const & b2,Point3d & result,Spheroid const & spheroid)
```

AST · строки 263–306

```
268 Операция — using coord_t = coordinate_type_t<Point3d>;
270 Объявляет — coord_t c0 = 0;
271 Объявляет — coord_t c1 = 1;
273 Объявляет — Point3d n1 = cross_product(a1, a2);
274 Объявляет — Point3d n2 = cross_product(b1, b2);
277 Объявляет — Point3d id = cross_product(n1, n2);
278 Объявляет — coord_t id_len_sqr = dot_product(id, id);
280 Если (math::equals(id_len_sqr, c0))
282   Возвращает false
287 Объявляет — coord_t cos_a1i = dot_product(a1, id);
288 Объявляет — coord_t cos_a2i = dot_product(a2, id);
289 Объявляет — coord_t gri = math::detail::greatest(cos_a1i, cos_a2i);
290 Объявляет — Point3d neg_id = id;
291 Вызывает multiply_value(neg_id, -c1)
292 Объявляет — coord_t cos_a1ni = dot_product(a1, neg_id);
293 Объявляет — coord_t cos_a2ni = dot_product(a2, neg_id);
294 Объявляет — coord_t grni = math::detail::greatest(cos_a1ni, cos_a2ni);
296 Если (gri >= grni)
298   Записывает в result значение projected_to_surface(id, spheroid)
300 Иначе
302   Записывает в result значение projected_to_surface(neg_id, spheroid)
305 Возвращает true
```

<a id="sym-1652850"></a>

## boost::geometry::formula::elliptic_side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 309 · function

```
int boost::geometry::formula::elliptic_side_value(Point3d1 const & origin,Point3d1 const & norm,Point3d2 const & pt)
```

AST · строки 309–325

```
311 Операция — using calc_t = coordinate_type_t<Point3d1>;
312 Объявляет — calc_t c0 = 0;
316 Объявляет — Point3d1 vec = origin;
317 Вызывает subtract_point(vec, pt)
319 Объявляет — calc_t d = dot_product(norm, vec);
322 Возвращает math::equals(d, c0) ? 0 : d < c0 ? 1 : -1
```

<a id="sym-1652851"></a>

## boost::geometry::formula::planes_spheroid_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 328 · function

```
bool boost::geometry::formula::planes_spheroid_intersection(Point3d const & o1,Point3d const & n1,Point3d const & o2,Point3d const & n2,Point3d & ip1,Point3d & ip2,Spheroid const & spheroid)
```

AST · строки 328–375

```
333 Операция — using coord_t = coordinate_type_t<Point3d>;
335 Объявляет — coord_t c0 = 0;
336 Объявляет — coord_t c1 = 1;
345 Объявляет — Point3d id = cross_product(n1, n2);
347 Если (math::equals(dot_product(id, id), c0))
349   Возвращает false
352 Объявляет — coord_t dot_n1_n2 = dot_product(n1, n2);
353 Объявляет — coord_t dot_n1_n2_sqr = math::sqr(dot_n1_n2);
355 Объявляет — coord_t h1 = dot_product(n1, o1);
356 Объявляет — coord_t h2 = dot_product(n2, o2);
358 Объявляет — coord_t denom = c1 - dot_n1_n2_sqr;
359 Объявляет — coord_t C1 = (h1 - h2 * dot_n1_n2) / denom;
360 Объявляет — coord_t C2 = (h2 - h1 * dot_n1_n2) / denom;
363 Объявляет — Point3d io;
364 Вызывает geometry::detail::for_each_dimension<Point3d>([&](auto index) { set<index>(io, C1 * get<index>(n1) + C2 * get<index>(n2)); })
369 Если (! projected_to_surface(io, id, ip1, ip2, spheroid))
371   Возвращает false
374 Возвращает true
```

<a id="sym-1652852"></a>

## boost::geometry::formula::planes_spheroid_intersection::__anone495104c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 365 · function

```
boost::geometry::formula::planes_spheroid_intersection::__anone495104c0202(auto index)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [&]
366 Вызывает set<index>(io, C1 * get<index>(n1) + C2 * get<index>(n2))
```

<a id="sym-1652853"></a>

## boost::geometry::formula::experimental_elliptic_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 379 · function

```
void boost::geometry::formula::experimental_elliptic_plane(Point3d const & p1,Point3d const & p2,Point3d & v1,Point3d & v2,Point3d & origin,Point3d & normal,Spheroid const & spheroid)
```

AST · строки 379–402

```
384 Операция — using coord_t = coordinate_type_t<Point3d>;
386 Объявляет — Point3d xy1 = projected_to_xy(p1, spheroid);
387 Объявляет — Point3d xy2 = projected_to_xy(p2, spheroid);
392 Объявляет — coord_t const half = coord_t(0.5);
393 Вызывает geometry::detail::for_each_dimension<Point3d>([&](auto index) { coord_t const o = (get<index>(xy1) + get<index>(xy2)) * half; set<index>(origin, o); set<index>(v1, get<index>(p1) - o); set<index>(v2, get<index>(p1) - o); })
401 Записывает в normal значение cross_product(v1, v2)
```

<a id="sym-1652854"></a>

## boost::geometry::formula::experimental_elliptic_plane::__anone495104c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 394 · function

```
boost::geometry::formula::experimental_elliptic_plane::__anone495104c0302(auto index)
```

Лямбда AST · строки 394–399

```
393 Захват лямбды — [&]
395 Объявляет — coord_t const o = (get<index>(xy1) + get<index>(xy2)) * half;
396 Вызывает set<index>(origin, o)
397 Вызывает set<index>(v1, get<index>(p1) - o)
398 Вызывает set<index>(v2, get<index>(p1) - o)
```

<a id="sym-1652855"></a>

## boost::geometry::formula::experimental_elliptic_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 405 · function

```
void boost::geometry::formula::experimental_elliptic_plane(Point3d const & p1,Point3d const & p2,Point3d & origin,Point3d & normal,Spheroid const & spheroid)
```

AST · строки 405–411

```
409 Объявляет — Point3d v1, v2;
410 Вызывает experimental_elliptic_plane(p1, p2, v1, v2, origin, normal, spheroid)
```

<a id="sym-1652856"></a>

## boost::geometry::formula::experimental_elliptic_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/geographic.hpp, строка 414 · function

```
bool boost::geometry::formula::experimental_elliptic_intersection(Point3d const & a1,Point3d const & a2,Point3d const & b1,Point3d const & b2,Point3d & result,Spheroid const & spheroid)
```

AST · строки 414–451

```
419 Операция — using coord_t = coordinate_type_t<Point3d>;
421 Объявляет — coord_t c0 = 0;
422 Объявляет — coord_t c1 = 1;
424 Объявляет — Point3d a1v, a2v, o1, n1;
425 Вызывает experimental_elliptic_plane(a1, a2, a1v, a2v, o1, n1, spheroid)
426 Объявляет — Point3d b1v, b2v, o2, n2;
427 Вызывает experimental_elliptic_plane(b1, b2, b1v, b2v, o2, n2, spheroid)
429 Если (! geometry::detail::vec_normalize(n1) || ! geometry::detail::vec_normalize(n2))
431   Возвращает false
434 Объявляет — Point3d ip1_s, ip2_s;
435 Если (! planes_spheroid_intersection(o1, n1, o2, n2, ip1_s, ip2_s, spheroid))
437   Возвращает false
441 Объявляет — coord_t dot_a1i1 = dot_product(a1, ip1_s);
442 Объявляет — coord_t dot_a2i1 = dot_product(a2, ip1_s);
443 Объявляет — coord_t gri1 = math::detail::greatest(dot_a1i1, dot_a2i1);
444 Объявляет — coord_t dot_a1i2 = dot_product(a1, ip2_s);
445 Объявляет — coord_t dot_a2i2 = dot_product(a2, ip2_s);
446 Объявляет — coord_t gri2 = math::detail::greatest(dot_a1i2, dot_a2i2);
448 Записывает в result значение gri1 >= gri2 ? ip1_s : ip2_s
450 Возвращает true
```

<a id="sym-1652857"></a>

## boost::geometry::formula::gnomonic_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/gnomonic_intersection.hpp, строка 46 · function

```
bool boost::geometry::formula::gnomonic_intersection::apply(T1 const & lona1,T1 const & lata1,T1 const & lona2,T1 const & lata2,T2 const & lonb1,T2 const & latb1,T2 const & lonb2,T2 const & latb2,CT & lon,CT & lat,Spheroid const & spheroid)
```

AST · строки 46–63

```
53 Объявляет — CT const lon_a1 = lona1;
54 Объявляет — CT const lat_a1 = lata1;
55 Объявляет — CT const lon_a2 = lona2;
56 Объявляет — CT const lat_a2 = lata2;
57 Объявляет — CT const lon_b1 = lonb1;
58 Объявляет — CT const lat_b1 = latb1;
59 Объявляет — CT const lon_b2 = lonb2;
60 Объявляет — CT const lat_b2 = latb2;
62 Возвращает apply(lon_a1, lat_a1, lon_a2, lat_a2, lon_b1, lat_b1, lon_b2, lat_b2, lon, lat, spheroid)
```

<a id="sym-1652858"></a>

## boost::geometry::formula::gnomonic_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/gnomonic_intersection.hpp, строка 66 · function

```
bool boost::geometry::formula::gnomonic_intersection::apply(CT const & lona1,CT const & lata1,CT const & lona2,CT const & lata2,CT const & lonb1,CT const & latb1,CT const & lonb2,CT const & latb2,CT & lon,CT & lat,Spheroid const & spheroid)
```

AST · строки 66–110

```
73 Операция — typedef gnomonic_spheroid<CT, Inverse, Direct> gnom_t;
75 Записывает в lon значение (lona1 + lona2 + lonb1 + lonb2) / 4
76 Записывает в lat значение (lata1 + lata2 + latb1 + latb2) / 4
79 Цикл — for (int i = 0; i < 10; ++i)
81   Объявляет — CT xa1, ya1, xa2, ya2;
82   Объявляет — CT xb1, yb1, xb2, yb2;
83   Объявляет — CT x, y;
84   Объявляет — CT lon1, lat1;
86   Объявляет — bool ok = gnom_t::forward(lon, lat, lona1, lata1, xa1, ya1, spheroid) && gnom_t::forward(lon, lat, lona2, lata2, xa2, ya2, spheroid) && gnom_t::forward(lon, lat, lonb1, latb1, xb1, yb1, spheroid) && gnom_t::forward(lon, lat, lonb2, latb2, xb2, yb2, spheroid) && intersect(xa1, ya1, xa2, ya2, xb1, yb1, xb2, yb2, x, y) && gnom_t::inverse(lon, lat, x, y, lon1, lat1, spheroid);
93   Если (! ok)
95     Возвращает false
98   Если (math::equals(lat1, lat) && math::equals(lon1, lon))
100     Выходит из ближайшего цикла или switch — break;
103   Записывает в lat значение lat1
104   Записывает в lon значение lon1
109 Возвращает true
```

<a id="sym-1652859"></a>

## boost::geometry::formula::gnomonic_intersection::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/gnomonic_intersection.hpp, строка 113 · function

```
bool boost::geometry::formula::gnomonic_intersection::intersect(CT const & xa1,CT const & ya1,CT const & xa2,CT const & ya2,CT const & xb1,CT const & yb1,CT const & xb2,CT const & yb2,CT & x,CT & y)
```

AST · строки 113–143

```
117 Операция — typedef model::point<CT, 3, cs::cartesian> v3d_t;
119 Объявляет — CT const c0 = 0;
120 Объявляет — CT const c1 = 1;
122 Объявляет — v3d_t const va1(xa1, ya1, c1);
123 Объявляет — v3d_t const va2(xa2, ya2, c1);
124 Объявляет — v3d_t const vb1(xb1, yb1, c1);
125 Объявляет — v3d_t const vb2(xb2, yb2, c1);
127 Объявляет — v3d_t const la = cross_product(va1, va2);
128 Объявляет — v3d_t const lb = cross_product(vb1, vb2);
129 Объявляет — v3d_t const p = cross_product(la, lb);
131 Объявляет — CT const z = get<2>(p);
133 Если (math::equals(z, c0))
136   Возвращает false
139 Записывает в x значение get<0>(p) / z
140 Записывает в y значение get<1>(p) / z
142 Возвращает true
```

<a id="sym-1652860"></a>

## boost::geometry::formula::gnomonic_spheroid::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/gnomonic_spheroid.hpp, строка 52 · function

```
bool boost::geometry::formula::gnomonic_spheroid::forward(CT const & lon0,CT const & lat0,CT const & lon,CT const & lat,CT & x,CT & y,Spheroid const & spheroid)
```

AST · строки 52–71

```
57 Объявляет — inverse_result i_res = inverse_type::apply(lon0, lat0, lon, lat, spheroid);
58 Объявляет — CT const& m = i_res.reduced_length;
59 Объявляет — CT const& M = i_res.geodesic_scale;
61 Если (math::smaller_or_equals(M, CT(0)))
63   Возвращает false
66 Объявляет — CT rho = m / M;
67 Записывает в x значение sin(i_res.azimuth) * rho
68 Записывает в y значение cos(i_res.azimuth) * rho
70 Возвращает true
```

<a id="sym-1652861"></a>

## boost::geometry::formula::gnomonic_spheroid::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/gnomonic_spheroid.hpp, строка 74 · function

```
bool boost::geometry::formula::gnomonic_spheroid::inverse(CT const & lon0,CT const & lat0,CT const & x,CT const & y,CT & lon,CT & lat,Spheroid const & spheroid)
```

AST · строки 74–119

```
79 Объявляет — CT const a = get_radius<0>(spheroid);
80 Объявляет — CT const ds_threshold = a * std::numeric_limits<CT>::epsilon();
82 Объявляет — CT const azimuth = atan2(x, y);
83 Объявляет — CT const rho = math::sqrt(math::sqr(x) + math::sqr(y));
84 Объявляет — CT distance = a * atan(rho / a);
86 Объявляет — bool found = false;
87 Цикл — for (int i = 0 ; i < 10 ; ++i)
89   Объявляет — direct_result d_res = direct_quantities_type::apply(lon0, lat0, distance, azimuth, spheroid);
90   Объявляет — CT const& m = d_res.reduced_length;
91   Объявляет — CT const& M = d_res.geodesic_scale;
93   Если (math::smaller_or_equals(M, CT(0)))
96     Возвращает found
99   Объявляет — CT const drho = m / M - rho;
100   Объявляет — CT const ds = drho * math::sqr(M);
101   Обновляет distance операцией -= с ds
104   Если (math::abs(ds) <= ds_threshold)
106     Записывает в found значение true
107     Выходит из ближайшего цикла или switch — break;
111 Если (found)
113   Объявляет — direct_result d_res = direct_coordinates_type::apply(lon0, lat0, distance, azimuth, spheroid);
114   Записывает в lon значение d_res.lon2
115   Записывает в lat значение d_res.lat2
118 Возвращает found
```

<a id="sym-1652862"></a>

## boost::geometry::formula::interpolate_point_spherical::compute_angle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/interpolate_point_spherical.hpp, строка 30 · function

```
void boost::geometry::formula::interpolate_point_spherical::compute_angle(Point const & p0,Point const & p1,CalculationType & angle01)
```

AST · строки 30–38

```
34 Записывает в m_xyz0 значение formula::sph_to_cart3d<point3d_t>(p0)
35 Записывает в m_xyz1 значение formula::sph_to_cart3d<point3d_t>(p1)
36 Объявляет — CalculationType const dot01 = geometry::dot_product(m_xyz0, m_xyz1);
37 Записывает в angle01 значение acos(dot01)
```

<a id="sym-1652863"></a>

## boost::geometry::formula::interpolate_point_spherical::compute_axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/interpolate_point_spherical.hpp, строка 41 · function

```
void boost::geometry::formula::interpolate_point_spherical::compute_axis(Point const & p0,CalculationType const & angle01)
```

AST · строки 41–74

```
44 Объявляет — CalculationType const c0 = 0, c1 = 1;
45 Объявляет — CalculationType const pi = math::pi<CalculationType>();
47 Если (! math::equals(angle01, pi))
49   Записывает в m_axis значение geometry::cross_product(m_xyz0, m_xyz1)
50   Вызывает geometry::detail::vec_normalize(m_axis)
52 Иначе
54   Объявляет — CalculationType const half_pi = math::half_pi<CalculationType>();
55   Объявляет — CalculationType const lat = geometry::get_as_radian<1>(p0);
57   Если (math::equals(lat, half_pi))
60     Записывает в m_axis значение point3d_t(c0, c1, c0)
62   Иначе
62     Если (math::equals(lat, -half_pi))
65       Записывает в m_axis значение point3d_t(c0, -c1, c0)
67     Иначе
70       Объявляет — CalculationType const lon = geometry::get_as_radian<0>(p0);
71       Записывает в m_axis значение point3d_t(sin(lon), -cos(lon), c0)
```

<a id="sym-1652864"></a>

## boost::geometry::formula::interpolate_point_spherical::compute_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/interpolate_point_spherical.hpp, строка 77 · function

```
void boost::geometry::formula::interpolate_point_spherical::compute_point(CalculationType const & a,Point & p)
```

AST · строки 77–101

```
79 Объявляет — CalculationType const c1 = 1;
83 Объявляет — CalculationType const cos_a = cos(a);
84 Объявляет — CalculationType const sin_a = sin(a);
86 Объявляет — point3d_t s1 = m_xyz0;
87 Вызывает geometry::multiply_value(s1, cos_a)
89 Объявляет — point3d_t s2 = geometry::cross_product(m_axis, m_xyz0);
90 Вызывает geometry::multiply_value(s2, sin_a)
92 Объявляет — point3d_t s3 = m_axis;
93 Вызывает geometry::multiply_value(s3, (c1 - cos_a) * geometry::dot_product(m_axis, m_xyz0))
96 Объявляет — point3d_t v_rot = s1;
97 Вызывает geometry::add_point(v_rot, s2)
98 Вызывает geometry::add_point(v_rot, s3)
100 Записывает в p значение formula::cart3d_to_sph<Point>(v_rot)
```

<a id="sym-1652865"></a>

## boost::geometry::formula::karney_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_direct.hpp, строка 77 · function

```
result_type boost::geometry::formula::karney_direct::apply(T const & lo1,T const & la1,Dist const & distance,Azi const & azimuth12,Spheroid const & spheroid)
```

AST с фрагментами · строки 77–253

```
83 Объявляет — result_type result;
85 Объявляет — CT lon1 = lo1 * math::r2d<CT>();
86 Объявляет — CT const lat1 = la1 * math::r2d<CT>();
88 Объявляет — Azi azi12 = azimuth12 * math::r2d<CT>();
89 Вызывает math::normalize_azimuth<degree, Azi>(azi12)
91 Объявляет — CT const c0 = 0;
92 Объявляет — CT const c1 = 1;
93 Объявляет — CT const c2 = 2;
95 Объявляет — CT const b = CT(get_radius<2>(spheroid));
96 Объявляет — CT const f = formula::flattening<CT>(spheroid);
97 Объявляет — CT const one_minus_f = c1 - f;
98 Объявляет — CT const two_minus_f = c2 - f;
100 Объявляет — CT const n = f / two_minus_f;
101 Объявляет — CT const e2 = f * two_minus_f;
102 Объявляет — CT const ep2 = e2 / math::sqr(one_minus_f);
104 Объявляет — CT sin_alpha1, cos_alpha1;
105 Вызывает math::sin_cos_degrees<CT>(azi12, sin_alpha1, cos_alpha1)
108 Объявляет — CT sin_beta1, cos_beta1;
109 Вызывает math::sin_cos_degrees<CT>(lat1, sin_beta1, cos_beta1)
110 Обновляет sin_beta1 операцией *= с one_minus_f
112 Вызывает math::normalize_unit_vector<CT>(sin_beta1, cos_beta1)
114 Записывает в cos_beta1 значение (std::max)(c0, cos_beta1)
117 Объявляет — CT const sin_alpha0 = sin_alpha1 * cos_beta1;
118 Объявляет — CT const cos_alpha0 = boost::math::hypot(cos_alpha1, sin_alpha1 * sin_beta1);
120 Объявляет — CT const k2 = math::sqr(cos_alpha0) * ep2;
122 Объявляет — CT const epsilon = k2 / (c2 * (c1 + math::sqrt(c1 + k2)) + k2);
126 Объявляет — CT const expansion_A1 = se::evaluate_A1<SeriesOrder>(epsilon);
129 Объявляет — se::coeffs_C1<SeriesOrder, CT> const coeffs_C1(epsilon);
132 Объявляет — CT const tau12 = distance / (b * (c1 + expansion_A1));
134 Объявляет — CT const sin_tau12 = sin(tau12);
135 Объявляет — CT const cos_tau12 = cos(tau12);
137 Объявляет — CT sin_sigma1 = sin_beta1;
138 Объявляет — CT sin_omega1 = sin_alpha0 * sin_beta1;
140 Объявляет — CT cos_sigma1, cos_omega1;
141 Записывает в cos_sigma1 значение cos_omega1 = sin_beta1 != c0 || cos_alpha1 != c0 ? cos_beta1 * cos_alpha1 : c1
142 Вызывает math::normalize_unit_vector<CT>(sin_sigma1, cos_sigma1)
144 Объявляет — CT const B11 = se::sin_cos_series(sin_sigma1, cos_sigma1, coeffs_C1);
145 Объявляет — CT const sin_B11 = sin(B11);
146 Объявляет — CT const cos_B11 = cos(B11);
148 Объявляет — CT const sin_tau1 = sin_sigma1 * cos_B11 + cos_sigma1 * sin_B11;
149 Объявляет — CT const cos_tau1 = cos_sigma1 * cos_B11 - sin_sigma1 * sin_B11;
152 Объявляет — se::coeffs_C1p<SeriesOrder, CT> const coeffs_C1p(epsilon);
154 Объявляет — CT const B12 = - se::sin_cos_series(sin_tau1 * cos_tau12 + cos_tau1 * sin_tau12, cos_tau1 * cos_tau12 - sin_tau1 * sin_tau12, coeffs_C1p);
158 Объявляет — CT const sigma12 = tau12 - (B12 - B11);
159 Объявляет — CT const sin_sigma12 = sin(sigma12);
160 Объявляет — CT const cos_sigma12 = cos(sigma12);
162 Объявляет — CT const sin_sigma2 = sin_sigma1 * cos_sigma12 + cos_sigma1 * sin_sigma12;
163 Объявляет — CT const cos_sigma2 = cos_sigma1 * cos_sigma12 - sin_sigma1 * sin_sigma12;
165 Фрагмент с неоднозначным синтаксисом — if
165 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcRevAzimuth)
173 Фрагмент с неоднозначным синтаксисом — if
173 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
220 Фрагмент с неоднозначным синтаксисом — if
220 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
252 Возвращает result
```

<a id="sym-1652866"></a>

## boost::geometry::math::difference_angle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 55 · function

```
T boost::geometry::math::difference_angle(T const & x,T const & y,T & e)
```

AST · строки 55–71

```
57 Объявляет — auto res1 = boost::geometry::detail::precise_math::two_sum( std::remainder(-x, T(360)), std::remainder(y, T(360)));
60 Вызывает normalize_azimuth<degree, T>(res1[0])
67 Объявляет — auto res2 = boost::geometry::detail::precise_math::two_sum( res1[0] == 180 && res1[1] > 0 ? -180 : res1[0], res1[1]);
69 Записывает в e значение res2[1]
70 Возвращает res2[0]
```

<a id="sym-1652867"></a>

## boost::geometry::formula::detail::karney_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 104 · function

```
result_type boost::geometry::formula::detail::karney_inverse::apply(T1 const & lo1,T1 const & la1,T2 const & lo2,T2 const & la2,Spheroid const & spheroid)
```

AST с фрагментами · строки 104–486

```
110 Объявляет — static CT const c0 = 0;
111 Объявляет — static CT const c0_001 = 0.001;
112 Объявляет — static CT const c0_1 = 0.1;
113 Объявляет — static CT const c1 = 1;
114 Объявляет — static CT const c2 = 2;
115 Объявляет — static CT const c3 = 3;
116 Объявляет — static CT const c8 = 8;
117 Объявляет — static CT const c16 = 16;
118 Объявляет — static CT const c90 = 90;
119 Объявляет — static CT const c180 = 180;
120 Объявляет — static CT const c200 = 200;
121 Объявляет — static CT const pi = math::pi<CT>();
122 Объявляет — static CT const d2r = math::d2r<CT>();
123 Объявляет — static CT const r2d = math::r2d<CT>();
125 Объявляет — result_type result;
127 Объявляет — CT lat1 = la1 * r2d;
128 Объявляет — CT lat2 = la2 * r2d;
130 Объявляет — CT lon1 = lo1 * r2d;
131 Объявляет — CT lon2 = lo2 * r2d;
133 Объявляет — CT const a = CT(get_radius<0>(spheroid));
134 Объявляет — CT const b = CT(get_radius<2>(spheroid));
135 Объявляет — CT const f = formula::flattening<CT>(spheroid);
136 Объявляет — CT const one_minus_f = c1 - f;
137 Объявляет — CT const two_minus_f = c2 - f;
139 Объявляет — CT const tol0 = std::numeric_limits<CT>::epsilon();
140 Объявляет — CT const tol1 = c200 * tol0;
141 Объявляет — CT const tol2 = sqrt(tol0);
144 Объявляет — CT const tol_bisection = tol0 * tol2;
146 Объявляет — CT const etol2 = c0_1 * tol2 / sqrt((std::max)(c0_001, std::abs(f)) * (std::min)(c1, c1 - f / c2) / c2);
149 Объявляет — CT tiny = std::sqrt((std::numeric_limits<CT>::min)());
151 Объявляет — CT const n = f / two_minus_f;
152 Объявляет — CT const e2 = f * two_minus_f;
153 Объявляет — CT const ep2 = e2 / math::sqr(one_minus_f);
156 Объявляет — CT lon12_error;
157 Объявляет — CT lon12 = math::difference_angle(lon1, lon2, lon12_error);
159 Объявляет — int lon12_sign = lon12 >= 0 ? 1 : -1;
162 Записывает в lon12 значение lon12_sign * lon12
163 Записывает в lon12_error значение (c180 - lon12) - lon12_sign * lon12_error
166 Объявляет — CT lam12 = lon12 * d2r;
167 Объявляет — CT sin_lam12;
168 Объявляет — CT cos_lam12;
170 Если (lon12 > c90)
172   Вызывает math::sin_cos_degrees(lon12_error, sin_lam12, cos_lam12)
173   Обновляет cos_lam12 операцией *= с -c1
175 Иначе
177   Вызывает math::sin_cos_degrees(lon12, sin_lam12, cos_lam12)
181 Записывает в lat1 значение math::round_angle(std::abs(lat1) > c90 ? c90 : lat1)
182 Записывает в lat2 значение math::round_angle(std::abs(lat2) > c90 ? c90 : lat2)
190 Объявляет — int swap_point = std::abs(lat1) < std::abs(lat2) ? -1 : 1;
192 Если (swap_point < 0)
194   Обновляет lon12_sign операцией *= с -1
195   Вызывает boost::core::invoke_swap(lat1, lat2)
199 Объявляет — int lat_sign = lat1 < 0 ? 1 : -1;
200 Обновляет lat1 операцией *= с lat_sign
201 Обновляет lat2 операцией *= с lat_sign
203 Объявляет — CT sin_beta1, cos_beta1;
204 Вызывает math::sin_cos_degrees(lat1, sin_beta1, cos_beta1)
205 Обновляет sin_beta1 операцией *= с one_minus_f
207 Вызывает math::normalize_unit_vector<CT>(sin_beta1, cos_beta1)
208 Записывает в cos_beta1 значение (std::max)(tiny, cos_beta1)
210 Объявляет — CT sin_beta2, cos_beta2;
211 Вызывает math::sin_cos_degrees(lat2, sin_beta2, cos_beta2)
212 Обновляет sin_beta2 операцией *= с one_minus_f
214 Вызывает math::normalize_unit_vector<CT>(sin_beta2, cos_beta2)
215 Записывает в cos_beta2 значение (std::max)(tiny, cos_beta2)
223 Если (cos_beta1 < -sin_beta1)
225   Если (cos_beta1 == cos_beta2)
227     Записывает в sin_beta2 значение sin_beta2 < 0 ? sin_beta1 : -sin_beta1
230 Иначе
232   Если (std::abs(sin_beta2) == -sin_beta1)
234     Записывает в cos_beta2 значение cos_beta1
238 Объявляет — CT const dn1 = sqrt(c1 + ep2 * math::sqr(sin_beta1));
239 Объявляет — CT const dn2 = sqrt(c1 + ep2 * math::sqr(sin_beta2));
241 Объявляет — CT sigma12;
242 Объявляет — CT m12x = c0;
243 Объявляет — CT s12x;
244 Объявляет — CT M21;
247 Объявляет — se::coeffs_C1<SeriesOrder, CT> const coeffs_C1(n);
249 Объявляет — bool meridian = lat1 == -90 || sin_lam12 == 0;
251 Объявляет — CT cos_alpha1, sin_alpha1;
252 Объявляет — CT cos_alpha2, sin_alpha2;
254 Если (meridian)
259   Записывает в cos_alpha1 значение cos_lam12
260   Записывает в sin_alpha1 значение sin_lam12
263   Записывает в cos_alpha2 значение c1
264   Записывает в sin_alpha2 значение c0
266   Объявляет — CT sin_sigma1 = sin_beta1;
267   Объявляет — CT cos_sigma1 = cos_alpha1 * cos_beta1;
269   Объявляет — CT sin_sigma2 = sin_beta2;
270   Объявляет — CT cos_sigma2 = cos_alpha2 * cos_beta2;
272   Записывает в sigma12 значение std::atan2((std::max)(c0, cos_sigma1 * sin_sigma2 - sin_sigma1 * cos_sigma2), cos_sigma1 * cos_sigma2 + sin_sigma1 * sin_sigma2)
275   Объявляет — CT dummy;
276   Вызывает meridian_length(n, ep2, sigma12, sin_sigma1, cos_sigma1, dn1, sin_sigma2, cos_sigma2, dn2, cos_beta1, cos_beta2, s12x, m12x, dummy, result.geodesic_scale, M21, coeffs_C1)
282   Если (sigma12 < c1 || m12x >= c0)
284     Если (sigma12 < c3 * tiny)
286       Записывает в sigma12 значение m12x = s12x = c0
289     Обновляет m12x операцией *= с b
290     Обновляет s12x операцией *= с b
292   Иначе
295     Записывает в meridian значение false
299 Объявляет — CT omega12;
301 Если (!meridian && sin_beta1 == c0 && (f <= c0 || lon12_error >= f * c180))
305   Записывает в cos_alpha1 значение cos_alpha2 = c0
306   Записывает в sin_alpha1 значение sin_alpha2 = c1
308   Записывает в s12x значение a * lam12
309   Записывает в sigma12 значение omega12 = lam12 / one_minus_f
310   Записывает в m12x значение b * sin(sigma12)
312   Фрагмент с неоднозначным синтаксисом — if
312   Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableGeodesicScale)
317 Иначе
317   Если (!meridian)
323     Объявляет — CT dnm = c1;
324     Записывает в sigma12 значение newton_start(sin_beta1, cos_beta1, dn1, sin_beta2, cos_beta2, dn2, lam12, sin_lam12, cos_lam12, sin_alpha1, cos_alpha1, sin_alpha2, cos_alpha2, dnm, coeffs_C1, ep2, tol1, tol2, etol2, n, f)
333     Если (sigma12 >= c0)
336       Записывает в s12x значение sigma12 * b * dnm
337       Записывает в m12x значение math::sqr(dnm) * b * sin(sigma12 / dnm)
338       Фрагмент с неоднозначным синтаксисом — if
338       Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableGeodesicScale)
344       Записывает в omega12 значение lam12 / (one_minus_f * dnm)
346     Иначе
349       Объявляет — CT sin_sigma1 = c0, cos_sigma1 = c0;
350       Объявляет — CT sin_sigma2 = c0, cos_sigma2 = c0;
351       Объявляет — CT eps = c0, diff_omega12 = c0;
354       Объявляет — CT sin_alpha1a = tiny, cos_alpha1a = c1;
355       Объявляет — CT sin_alpha1b = tiny, cos_alpha1b = -c1;
357       Объявляет — size_t iteration = 0;
358       Объявляет — size_t max_iterations = 20 + std::numeric_limits<size_t>::digits + 10;
360       Цикл — for (bool tripn = false, tripb = false; iteration < max_iterations; ++iteration)
364         Объявляет — CT dv = c0;
365         Объявляет — CT v = lambda12(sin_beta1, cos_beta1, dn1, sin_beta2, cos_beta2, dn2, sin_alpha1, cos_alpha1, sin_lam12, cos_lam12, sin_alpha2, cos_alpha2, sigma12, sin_sigma1, cos_sigma1, sin_sigma2, cos_sigma2, eps, diff_omega12, dv, f, n, ep2, tiny, coeffs_C1);
377         Если (tripb || !(std::abs(v) >= (tripn ? c8 : c1) * tol0))
378           Выходит из ближайшего цикла или switch — break;
381         Если (v > c0 && (iteration > max_iterations || cos_alpha1 / sin_alpha1 > cos_alpha1b / sin_alpha1b))
384           Записывает в sin_alpha1b значение sin_alpha1
385           Записывает в cos_alpha1b значение cos_alpha1
387         Иначе
387           Если (v < c0 && (iteration > max_iterations || cos_alpha1 / sin_alpha1 < cos_alpha1a / sin_alpha1a))
390             Записывает в sin_alpha1a значение sin_alpha1
391             Записывает в cos_alpha1a значение cos_alpha1
394         Если (dv > c0)
396           Объявляет — CT diff_alpha1 = -v / dv;
398           Объявляет — CT sin_diff_alpha1 = sin(diff_alpha1);
399           Объявляет — CT cos_diff_alpha1 = cos(diff_alpha1);
401           Объявляет — CT nsin_alpha1 = sin_alpha1 * cos_diff_alpha1 + cos_alpha1 * sin_diff_alpha1;
404           Если (nsin_alpha1 > c0 && std::abs(diff_alpha1) < pi)
406             Записывает в cos_alpha1 значение cos_alpha1 * cos_diff_alpha1 - sin_alpha1 * sin_diff_alpha1
407             Записывает в sin_alpha1 значение nsin_alpha1
408             Вызывает math::normalize_unit_vector<CT>(sin_alpha1, cos_alpha1)
413             Записывает в tripn значение std::abs(v) <= c16 * tol0
414             Переходит к следующей итерации — continue;
426         Записывает в sin_alpha1 значение (sin_alpha1a + sin_alpha1b) / c2
427         Записывает в cos_alpha1 значение (cos_alpha1a + cos_alpha1b) / c2
428         Вызывает math::normalize_unit_vector<CT>(sin_alpha1, cos_alpha1)
429         Записывает в tripn значение false
430         Записывает в tripb значение (std::abs(sin_alpha1a - sin_alpha1) + (cos_alpha1a - cos_alpha1) < tol_bisection || std::abs(sin_alpha1 - sin_alpha1b) + (cos_alpha1 - cos_alpha1b) < tol_bisection)
434       Объявляет — CT dummy;
435       Объявляет — se::coeffs_C1<SeriesOrder, CT> const coeffs_C1_eps(eps);
438       Вызывает meridian_length(eps, ep2, sigma12, sin_sigma1, cos_sigma1, dn1, sin_sigma2, cos_sigma2, dn2, cos_beta1, cos_beta2, s12x, m12x, dummy, result.geodesic_scale, M21, coeffs_C1_eps)
444       Обновляет m12x операцией *= с b
445       Обновляет s12x операцией *= с b
449 Если (swap_point < 0)
451   Вызывает boost::core::invoke_swap(sin_alpha1, sin_alpha2)
452   Вызывает boost::core::invoke_swap(cos_alpha1, cos_alpha2)
453   Вызывает boost::core::invoke_swap(result.geodesic_scale, M21)
456 Обновляет sin_alpha1 операцией *= с swap_point * lon12_sign
457 Обновляет cos_alpha1 операцией *= с swap_point * lat_sign
459 Обновляет sin_alpha2 операцией *= с swap_point * lon12_sign
460 Обновляет cos_alpha2 операцией *= с swap_point * lat_sign
462 Фрагмент с неоднозначным синтаксисом — if
462 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableReducedLength)
467 Фрагмент с неоднозначным синтаксисом — if
467 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcAzimuths)
480 Фрагмент с неоднозначным синтаксисом — if
480 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableDistance)
485 Возвращает result
```

<a id="sym-1652868"></a>

## boost::geometry::formula::detail::karney_inverse::meridian_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 489 · function

```
void boost::geometry::formula::detail::karney_inverse::meridian_length(CT const & epsilon,CT const & ep2,CT const & sigma12,CT const & sin_sigma1,CT const & cos_sigma1,CT const & dn1,CT const & sin_sigma2,CT const & cos_sigma2,CT const & dn2,CT const & cos_beta1,CT const & cos_beta2,CT & s12x,CT & m12x,CT & m0,CT & M12,CT & M21,CoeffsC1 const & coeffs_C1)
```

AST с фрагментами · строки 489–569

```
497 Объявляет — static CT const c1 = 1;
499 Объявляет — CT A12x = 0, J12 = 0;
500 Объявляет — CT expansion_A1, expansion_A2;
503 Объявляет — se::coeffs_C2<SeriesOrder, CT> coeffs_C2(epsilon);
505 Если (EnableDistance || EnableReducedLength || EnableGeodesicScale)
509   Записывает в expansion_A1 значение se::evaluate_A1<SeriesOrder>(epsilon)
511   Если (EnableReducedLength || EnableGeodesicScale)
515     Записывает в expansion_A2 значение se::evaluate_A2<SeriesOrder>(epsilon)
517     Записывает в A12x значение expansion_A1 - expansion_A2
518     Обновляет expansion_A2 операцией += с c1
520   Обновляет expansion_A1 операцией += с c1
523 Фрагмент с неоднозначным синтаксисом — if
523 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableDistance)
538 Объявляет — else if BOOST_GEOMETRY_CONSTEXPR (EnableReducedLength || EnableGeodesicScale)
540 Цикл — for (size_t i = 1; i <= SeriesOrder; ++i)
542   Записывает в coeffs_C2[i] значение expansion_A1 * coeffs_C1[i] - expansion_A2 * coeffs_C2[i]
546 Записывает в J12 значение A12x * sigma12 + (se::sin_cos_series(sin_sigma2, cos_sigma2, coeffs_C2) - se::sin_cos_series(sin_sigma1, cos_sigma1, coeffs_C2))
551 Фрагмент с неоднозначным синтаксисом — if
551 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableReducedLength)
560 Фрагмент с неоднозначным синтаксисом — if
560 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableGeodesicScale)
```

<a id="sym-1652869"></a>

## boost::geometry::formula::detail::karney_inverse::newton_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 578 · function

```
CT boost::geometry::formula::detail::karney_inverse::newton_start(CT const & sin_beta1,CT const & cos_beta1,CT const & dn1,CT const & sin_beta2,CT const & cos_beta2,CT dn2,CT const & lam12,CT const & sin_lam12,CT const & cos_lam12,CT & sin_alpha1,CT & cos_alpha1,CT & sin_alpha2,CT & cos_alpha2,CT & dnm,CoeffsC1 const & coeffs_C1,CT const & ep2,CT const & tol1,CT const & tol2,CT const & etol2,CT const & n,CT const & f)
```

AST · строки 578–754

```
587 Объявляет — static CT const c0 = 0;
588 Объявляет — static CT const c0_01 = 0.01;
589 Объявляет — static CT const c0_1 = 0.1;
590 Объявляет — static CT const c0_5 = 0.5;
591 Объявляет — static CT const c1 = 1;
592 Объявляет — static CT const c2 = 2;
593 Объявляет — static CT const c6 = 6;
594 Объявляет — static CT const c1000 = 1000;
595 Объявляет — static CT const pi = math::pi<CT>();
597 Объявляет — CT const one_minus_f = c1 - f;
598 Объявляет — CT const x_thresh = c1000 * tol2;
604 Объявляет — CT sig12 = -c1;
607 Объявляет — CT sin_beta12 = sin_beta2 * cos_beta1 - cos_beta2 * sin_beta1;
608 Объявляет — CT cos_beta12 = cos_beta2 * cos_beta1 + sin_beta2 * sin_beta1;
610 Объявляет — CT sin_beta12a = sin_beta2 * cos_beta1 + cos_beta2 * sin_beta1;
612 Объявляет — bool shortline = cos_beta12 >= c0 && sin_beta12 < c0_5 && cos_beta2 * lam12 < c0_5;
615 Объявляет — CT sin_omega12, cos_omega12;
617 Если (shortline)
619   Объявляет — CT sin_beta_m2 = math::sqr(sin_beta1 + sin_beta2);
621   Обновляет sin_beta_m2 операцией /= с sin_beta_m2 + math::sqr(cos_beta1 + cos_beta2)
622   Записывает в dnm значение math::sqrt(c1 + ep2 * sin_beta_m2)
624   Объявляет — CT omega12 = lam12 / (one_minus_f * dnm);
626   Записывает в sin_omega12 значение sin(omega12)
627   Записывает в cos_omega12 значение cos(omega12)
629 Иначе
631   Записывает в sin_omega12 значение sin_lam12
632   Записывает в cos_omega12 значение cos_lam12
635 Записывает в sin_alpha1 значение cos_beta2 * sin_omega12
636 Записывает в cos_alpha1 значение cos_omega12 >= c0 ? sin_beta12 + cos_beta2 * sin_beta1 * math::sqr(sin_omega12) / (c1 + cos_omega12) : sin_beta12a - cos_beta2 * sin_beta1 * math::sqr(sin_omega12) / (c1 - cos_omega12)
640 Объявляет — CT sin_sigma12 = boost::math::hypot(sin_alpha1, cos_alpha1);
641 Объявляет — CT cos_sigma12 = sin_beta1 * sin_beta2 + cos_beta1 * cos_beta2 * cos_omega12;
643 Если (shortline && sin_sigma12 < etol2)
645   Записывает в sin_alpha2 значение cos_beta1 * sin_omega12
646   Записывает в cos_alpha2 значение sin_beta12 - cos_beta1 * sin_beta2 * (cos_omega12 >= c0 ? math::sqr(sin_omega12) / (c1 + cos_omega12) : c1 - cos_omega12)
650   Вызывает math::normalize_unit_vector<CT>(sin_alpha2, cos_alpha2)
652   Записывает в sig12 значение atan2(sin_sigma12, cos_sigma12)
655 Иначе
655   Если (std::abs(n) > c0_1 || cos_sigma12 >= c0 || sin_sigma12 >= c6 * std::abs(n) * pi * math::sqr(cos_beta1))
662   Иначе
666     Объявляет — CT lambda_scale, beta_scale;
668     Объявляет — CT y;
669     Объявляет — volatile CT x;
671     Объявляет — CT lam12x = atan2(-sin_lam12, -cos_lam12);
672     Если (f >= c0)
674       Объявляет — CT k2 = math::sqr(sin_beta1) * ep2;
675       Объявляет — CT eps = k2 / (c2 * (c1 + sqrt(c1 + k2)) + k2);
677       Объявляет — se::coeffs_A3<SeriesOrder, CT> const coeffs_A3(n);
679       Объявляет — CT const A3 = math::horner_evaluate(eps, coeffs_A3.begin(), coeffs_A3.end());
681       Записывает в lambda_scale значение f * cos_beta1 * A3 * pi
682       Записывает в beta_scale значение lambda_scale * cos_beta1
684       Записывает в x значение lam12x / lambda_scale
685       Записывает в y значение sin_beta12a / beta_scale
687     Иначе
689       Объявляет — CT cos_beta12a = cos_beta2 * cos_beta1 - sin_beta2 * sin_beta1;
690       Объявляет — CT beta12a = atan2(sin_beta12a, cos_beta12a);
692       Объявляет — CT m12b = c0;
693       Объявляет — CT m0 = c1;
694       Объявляет — CT dummy;
695       Вызывает meridian_length(n, ep2, pi + beta12a, sin_beta1, -cos_beta1, dn1, sin_beta2, cos_beta2, dn2, cos_beta1, cos_beta2, dummy, m12b, m0, dummy, dummy, coeffs_C1)
701       Записывает в x значение -c1 + m12b / (cos_beta1 * cos_beta2 * m0 * pi)
702       Записывает в beta_scale значение x < -c0_01 ? sin_beta12a / x : -f * math::sqr(cos_beta1) * pi
705       Записывает в lambda_scale значение beta_scale / cos_beta1
707       Записывает в y значение lam12x / lambda_scale
710     Если (y > -tol1 && x > -c1 - x_thresh)
713       Если (f >= c0)
715         Записывает в sin_alpha1 значение (std::min)(c1, -CT(x))
716         Записывает в cos_alpha1 значение - math::sqrt(c1 - math::sqr(sin_alpha1))
718       Иначе
720         Записывает в cos_alpha1 значение (std::max)(CT(x > -tol1 ? c0 : -c1), CT(x))
721         Записывает в sin_alpha1 значение math::sqrt(c1 - math::sqr(cos_alpha1))
724     Иначе
727       Объявляет — CT k = astroid(CT(x), y);
729       Объявляет — CT omega12a = lambda_scale * (f >= c0 ? -x * k / (c1 + k) : -y * (c1 + k) / k);
732       Записывает в sin_omega12 значение sin(omega12a)
733       Записывает в cos_omega12 значение -cos(omega12a)
736       Записывает в sin_alpha1 значение cos_beta2 * sin_omega12
737       Записывает в cos_alpha1 значение sin_beta12a - cos_beta2 * sin_beta1 * math::sqr(sin_omega12) / (c1 - cos_omega12)
743 Если (!(sin_alpha1 <= c0))
745   Вызывает math::normalize_unit_vector<CT>(sin_alpha1, cos_alpha1)
747 Иначе
749   Записывает в sin_alpha1 значение c1
750   Записывает в cos_alpha1 значение c0
753 Возвращает sig12
```

<a id="sym-1652870"></a>

## boost::geometry::formula::detail::karney_inverse::astroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 764 · function

```
CT boost::geometry::formula::detail::karney_inverse::astroid(CT const & x,CT const & y)
```

AST · строки 764–833

```
766 Объявляет — static CT const c0 = 0;
767 Объявляет — static CT const c1 = 1;
768 Объявляет — static CT const c2 = 2;
769 Объявляет — static CT const c3 = 3;
770 Объявляет — static CT const c4 = 4;
771 Объявляет — static CT const c6 = 6;
773 Объявляет — CT k;
775 Объявляет — CT p = math::sqr(x);
776 Объявляет — CT q = math::sqr(y);
777 Объявляет — CT r = (p + q - c1) / c6;
779 Если (!(q == c0 && r <= c0))
783   Объявляет — CT S = p * q / c4;
784   Объявляет — CT r2 = math::sqr(r);
785   Объявляет — CT r3 = r * r2;
789   Объявляет — CT discriminant = S * (S + c2 * r3);
791   Объявляет — CT u = r;
793   Если (discriminant >= c0)
795     Объявляет — CT T3 = S + r3;
800     Обновляет T3 операцией += с T3 < c0 ? -std::sqrt(discriminant) : std::sqrt(discriminant)
802     Объявляет — CT T = std::cbrt(T3);
805     Обновляет u операцией += с T + (T != c0 ? r2 / T : c0)
807   Иначе
809     Объявляет — CT ang = std::atan2(std::sqrt(-discriminant), -(S + r3));
813     Обновляет u операцией += с c2 * r * cos(ang / c3)
816   Объявляет — CT v = std::sqrt(math::sqr(u) + q);
819   Объявляет — CT uv = u < c0 ? q / (v - u) : u + v;
820   Объявляет — CT w = (uv - q) / (c2 * v);
824   Записывает в k значение uv / (std::sqrt(uv + math::sqr(w)) + w)
826 Иначе
830   Записывает в k значение c0
832 Возвращает k
```

<a id="sym-1652871"></a>

## boost::geometry::formula::detail::karney_inverse::lambda12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/karney_inverse.hpp, строка 836 · function

```
CT boost::geometry::formula::detail::karney_inverse::lambda12(CT const & sin_beta1,CT const & cos_beta1,CT const & dn1,CT const & sin_beta2,CT const & cos_beta2,CT const & dn2,CT const & sin_alpha1,CT cos_alpha1,CT const & sin_lam120,CT const & cos_lam120,CT & sin_alpha2,CT & cos_alpha2,CT & sigma12,CT & sin_sigma1,CT & cos_sigma1,CT & sin_sigma2,CT & cos_sigma2,CT & eps,CT & diff_omega12,CT & diff_lam12,CT const & f,CT const & n,CT const & ep2,CT const & tiny,CoeffsC1 const & coeffs_C1)
```

AST · строки 836–948

```
849 Объявляет — static CT const c0 = 0;
850 Объявляет — static CT const c1 = 1;
851 Объявляет — static CT const c2 = 2;
853 Объявляет — CT const one_minus_f = c1 - f;
855 Если (sin_beta1 == c0 && cos_alpha1 == c0)
858   Записывает в cos_alpha1 значение -tiny
862 Объявляет — CT sin_alpha0 = sin_alpha1 * cos_beta1;
863 Объявляет — CT cos_alpha0 = boost::math::hypot(cos_alpha1, sin_alpha1 * sin_beta1);
865 Объявляет — CT sin_omega1, cos_omega1;
866 Объявляет — CT sin_omega2, cos_omega2;
867 Объявляет — CT sin_omega12, cos_omega12;
869 Объявляет — CT lam12;
871 Записывает в sin_sigma1 значение sin_beta1
872 Записывает в sin_omega1 значение sin_alpha0 * sin_beta1
874 Записывает в cos_sigma1 значение cos_omega1 = cos_alpha1 * cos_beta1
876 Вызывает math::normalize_unit_vector<CT>(sin_sigma1, cos_sigma1)
882 Записывает в sin_alpha2 значение cos_beta2 != cos_beta1 ? sin_alpha0 / cos_beta2 : sin_alpha1
885 Записывает в cos_alpha2 значение cos_beta2 != cos_beta1 || std::abs(sin_beta2) != -sin_beta1 ? sqrt(math::sqr(cos_alpha1 * cos_beta1) + (cos_beta1 < -sin_beta1 ? (cos_beta2 - cos_beta1) * (cos_beta1 + cos_beta2) : (sin_beta1 - sin_beta2) * (sin_beta1 + sin_beta2))) / cos_beta2 : std::abs(cos_alpha1)
892 Записывает в sin_sigma2 значение sin_beta2
893 Записывает в sin_omega2 значение sin_alpha0 * sin_beta2
895 Записывает в cos_sigma2 значение cos_omega2 = (cos_alpha2 * cos_beta2)
899 Вызывает math::normalize_unit_vector<CT>(sin_sigma2, cos_sigma2)
903 Записывает в sigma12 значение atan2((std::max)(c0, cos_sigma1 * sin_sigma2 - sin_sigma1 * cos_sigma2), cos_sigma1 * cos_sigma2 + sin_sigma1 * sin_sigma2)
907 Записывает в sin_omega12 значение (std::max)(c0, cos_omega1 * sin_omega2 - sin_omega1 * cos_omega2)
908 Записывает в cos_omega12 значение cos_omega1 * cos_omega2 + sin_omega1 * sin_omega2
911 Объявляет — CT eta = atan2(sin_omega12 * cos_lam120 - cos_omega12 * sin_lam120, cos_omega12 * cos_lam120 + sin_omega12 * sin_lam120);
914 Объявляет — CT B312;
915 Объявляет — CT k2 = math::sqr(cos_alpha0) * ep2;
917 Записывает в eps значение k2 / (c2 * (c1 + std::sqrt(c1 + k2)) + k2)
919 Объявляет — se::coeffs_C3<SeriesOrder, CT> const coeffs_C3(n, eps);
921 Записывает в B312 значение se::sin_cos_series(sin_sigma2, cos_sigma2, coeffs_C3) - se::sin_cos_series(sin_sigma1, cos_sigma1, coeffs_C3)
924 Объявляет — se::coeffs_A3<SeriesOrder, CT> const coeffs_A3(n);
926 Объявляет — CT const A3 = math::horner_evaluate(eps, coeffs_A3.begin(), coeffs_A3.end());
928 Записывает в diff_omega12 значение -f * A3 * sin_alpha0 * (sigma12 + B312)
929 Записывает в lam12 значение eta + diff_omega12
931 Если (cos_alpha2 == c0)
933   Записывает в diff_lam12 значение - c2 * one_minus_f * dn1 / sin_beta1
935 Иначе
937   Объявляет — CT dummy;
938   Вызывает meridian_length(eps, ep2, sigma12, sin_sigma1, cos_sigma1, dn1, sin_sigma2, cos_sigma2, dn2, cos_beta1, cos_beta2, dummy, diff_lam12, dummy, dummy, dummy, coeffs_C1)
944   Обновляет diff_lam12 операцией *= с one_minus_f / (cos_alpha2 * cos_beta2)
947 Возвращает lam12
```

<a id="sym-1652872"></a>

## boost::geometry::formula_dispatch::mean_radius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/mean_radius.hpp, строка 35 · function

```
ResultType boost::geometry::formula_dispatch::mean_radius::apply(Geometry const & geometry)
```

AST · строки 35–38

```
37 Возвращает ResultType(get_radius<0>(geometry))
```

<a id="sym-1652873"></a>

## boost::geometry::formula_dispatch::mean_radius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/mean_radius.hpp, строка 44 · function

```
ResultType boost::geometry::formula_dispatch::mean_radius::apply(Geometry const & geometry)
```

AST · строки 44–50

```
47 Возвращает (ResultType(2) * ResultType(get_radius<0>(geometry)) + ResultType(get_radius<2>(geometry))) / ResultType(3)
```

<a id="sym-1652874"></a>

## boost::geometry::formula::mean_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/mean_radius.hpp, строка 61 · function

```
ResultType boost::geometry::formula::mean_radius(Geometry const & geometry)
```

AST · строки 61–64

```
63 Возвращает formula_dispatch::mean_radius<ResultType, Geometry>::apply(geometry)
```

<a id="sym-1652875"></a>

## boost::geometry::formula::meridian_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_direct.hpp, строка 54 · function

```
result_type boost::geometry::formula::meridian_direct::apply(T const & lo1,T const & la1,Dist const & distance,bool north,Spheroid const & spheroid)
```

AST с фрагментами · строки 54–119

```
60 Объявляет — result_type result;
62 Объявляет — CT const half_pi = math::half_pi<CT>();
63 Объявляет — CT const pi = math::pi<CT>();
64 Объявляет — CT const one_and_a_half_pi = pi + half_pi;
65 Объявляет — CT const c0 = 0;
67 Объявляет — CT azimuth = north ? c0 : pi;
69 Фрагмент с неоднозначным синтаксисом — if
69 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
77 Фрагмент с неоднозначным синтаксисом — if
77 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcRevAzimuth)
95 Фрагмент с неоднозначным синтаксисом — if
95 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
118 Возвращает result
```

<a id="sym-1652876"></a>

## boost::geometry::formula::meridian_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_direct.hpp, строка 124 · function

```
CT boost::geometry::formula::meridian_direct::apply(T m,Spheroid const & spheroid)
```

AST · строки 124–166

```
126 Объявляет — CT const f = formula::flattening<CT>(spheroid);
127 Объявляет — CT n = f / (CT(2) - f);
128 Объявляет — CT mp = formula::quarter_meridian<CT>(spheroid);
129 Объявляет — CT mu = geometry::math::pi<CT>()/CT(2) * m / mp;
131 Если (BOOST_GEOMETRY_CONDITION(Order == 0))
133   Возвращает mu
136 Объявляет — CT H2 = 1.5 * n;
138 Если (BOOST_GEOMETRY_CONDITION(Order == 1))
140   Возвращает mu + H2 * sin(2*mu)
143 Объявляет — CT n2 = n * n;
144 Объявляет — CT H4 = 1.3125 * n2;
146 Если (BOOST_GEOMETRY_CONDITION(Order == 2))
148   Возвращает mu + H2 * sin(2*mu) + H4 * sin(4*mu)
151 Объявляет — CT n3 = n2 * n;
152 Обновляет H2 операцией -= с 0.84375 * n3
153 Объявляет — CT H6 = 1.572916667 * n3;
155 Если (BOOST_GEOMETRY_CONDITION(Order == 3))
157   Возвращает mu + H2 * sin(2*mu) + H4 * sin(4*mu) + H6 * sin(6*mu)
160 Объявляет — CT n4 = n2 * n2;
161 Обновляет H4 операцией -= с 1.71875 * n4
162 Объявляет — CT H8 = 2.142578125 * n4;
165 Возвращает mu + H2 * sin(2*mu) + H4 * sin(4*mu) + H6 * sin(6*mu) + H8 * sin(8*mu)
```

<a id="sym-1652877"></a>

## boost::geometry::formula::meridian_inverse::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 41 · function

```
boost::geometry::formula::meridian_inverse::result::result()
```

AST · строки 41–44

```
42 Инициализирует — : distance(0) , meridian(false)
44 Пустое тело функции.
```

<a id="sym-1652878"></a>

## boost::geometry::formula::meridian_inverse::meridian_not_crossing_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 51 · function

```
bool boost::geometry::formula::meridian_inverse::meridian_not_crossing_pole(T lat1,T lat2,CT diff)
```

AST · строки 51–56

```
53 Объявляет — CT half_pi = math::pi<CT>()/CT(2);
54 Возвращает math::equals(diff, CT(0)) || (math::equals(lat2, half_pi) && math::equals(lat1, -half_pi))
```

<a id="sym-1652879"></a>

## boost::geometry::formula::meridian_inverse::meridian_crossing_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 58 · function

```
bool boost::geometry::formula::meridian_inverse::meridian_crossing_pole(CT diff)
```

AST · строки 58–61

```
60 Возвращает math::equals(math::abs(diff), math::pi<CT>())
```

<a id="sym-1652880"></a>

## boost::geometry::formula::meridian_inverse::meridian_not_crossing_pole_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 65 · function

```
CT boost::geometry::formula::meridian_inverse::meridian_not_crossing_pole_dist(T lat1,T lat2,Spheroid const & spheroid)
```

AST · строки 65–68

```
67 Возвращает math::abs(apply(lat2, spheroid) - apply(lat1, spheroid))
```

<a id="sym-1652881"></a>

## boost::geometry::formula::meridian_inverse::meridian_crossing_pole_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 71 · function

```
CT boost::geometry::formula::meridian_inverse::meridian_crossing_pole_dist(T lat1,T lat2,Spheroid const & spheroid)
```

AST · строки 71–82

```
73 Объявляет — CT c0 = 0;
74 Объявляет — CT half_pi = math::pi<CT>()/CT(2);
75 Объявляет — CT lat_sign = 1;
76 Если (lat1+lat2 < c0)
78   Записывает в lat_sign значение CT(-1)
80 Возвращает math::abs(lat_sign * CT(2) * apply(half_pi, spheroid) - apply(lat1, spheroid) - apply(lat2, spheroid))
```

<a id="sym-1652882"></a>

## boost::geometry::formula::meridian_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 85 · function

```
result boost::geometry::formula::meridian_inverse::apply(T lon1,T lat1,T lon2,T lat2,Spheroid const & spheroid)
```

AST · строки 85–107

```
87 Объявляет — result res;
89 Объявляет — CT diff = geometry::math::longitude_distance_signed<geometry::radian>(lon1, lon2);
91 Если (lat1 > lat2)
93   Вызывает std::swap(lat1, lat2)
96 Если ( meridian_not_crossing_pole(lat1, lat2, diff) )
98   Записывает в res.distance значение meridian_not_crossing_pole_dist(lat1, lat2, spheroid)
99   Записывает в res.meridian значение true
101 Иначе
101   Если ( meridian_crossing_pole(diff) )
103     Записывает в res.distance значение meridian_crossing_pole_dist(lat1, lat2, spheroid)
104     Записывает в res.meridian значение true
106 Возвращает res
```

<a id="sym-1652883"></a>

## boost::geometry::formula::meridian_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_inverse.hpp, строка 114 · function

```
CT boost::geometry::formula::meridian_inverse::apply(T lat,Spheroid const & spheroid)
```

AST · строки 114–171

```
116 Объявляет — CT const a = geometry::get_radius<0>(spheroid);
117 Объявляет — CT const f = flattening<CT>(spheroid);
118 Объявляет — CT n = f / (CT(2) - f);
119 Объявляет — CT M = a/(1+n);
120 Объявляет — CT C0 = 1;
122 Если (BOOST_GEOMETRY_CONDITION(Order == 0))
124   Возвращает M * C0 * lat
127 Объявляет — CT C2 = -1.5 * n;
129 Если (BOOST_GEOMETRY_CONDITION(Order == 1))
131   Возвращает M * (C0 * lat + C2 * sin(2*lat))
134 Объявляет — CT n2 = n * n;
135 Обновляет C0 операцией += с .25 * n2
136 Объявляет — CT C4 = 0.9375 * n2;
138 Если (BOOST_GEOMETRY_CONDITION(Order == 2))
140   Возвращает M * (C0 * lat + C2 * sin(2*lat) + C4 * sin(4*lat))
143 Объявляет — CT n3 = n2 * n;
144 Обновляет C2 операцией += с 0.1875 * n3
145 Объявляет — CT C6 = -0.729166667 * n3;
147 Если (BOOST_GEOMETRY_CONDITION(Order == 3))
149   Возвращает M * (C0 * lat + C2 * sin(2*lat) + C4 * sin(4*lat) + C6 * sin(6*lat))
153 Объявляет — CT n4 = n2 * n2;
154 Обновляет C4 операцией -= с 0.234375 * n4
155 Объявляет — CT C8 = 0.615234375 * n4;
157 Если (BOOST_GEOMETRY_CONDITION(Order == 4))
159   Возвращает M * (C0 * lat + C2 * sin(2*lat) + C4 * sin(4*lat) + C6 * sin(6*lat) + C8 * sin(8*lat))
163 Объявляет — CT n5 = n4 * n;
164 Обновляет C6 операцией += с 0.227864583 * n5
165 Объявляет — CT C10 = -0.54140625 * n5;
168 Возвращает M * (C0 * lat + C2 * sin(2*lat) + C4 * sin(4*lat) + C6 * sin(6*lat) + C8 * sin(8*lat) + C10 * sin(10*lat))
```

<a id="sym-1652884"></a>

## boost::geometry::formula::meridian_segment::is_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_segment.hpp, строка 38 · function

```
SegmentType boost::geometry::formula::meridian_segment::is_meridian(T lon1,T lat1,T lon2,T lat2)
```

AST · строки 38–52

```
40 Объявляет — SegmentType res = NonMeridian;
41 Объявляет — T diff = geometry::math::longitude_distance_signed<geometry::radian>(lon1, lon2);
43 Если ( meridian_not_crossing_pole(lat1, lat2, diff) )
45   Записывает в res значение MeridianNotCrossingPole
47 Иначе
47   Если ( meridian_crossing_pole(diff) )
49     Записывает в res значение MeridianCrossingPole
51 Возвращает res
```

<a id="sym-1652885"></a>

## boost::geometry::formula::meridian_segment::meridian_not_crossing_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_segment.hpp, строка 55 · function

```
bool boost::geometry::formula::meridian_segment::meridian_not_crossing_pole(T lat1,T lat2,T diff)
```

AST · строки 55–60

```
57 Объявляет — T half_pi = math::half_pi<T>();
58 Возвращает math::equals(diff, T(0)) || (math::equals(lat2, half_pi) && math::equals(lat1, -half_pi))
```

<a id="sym-1652886"></a>

## boost::geometry::formula::meridian_segment::meridian_crossing_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/meridian_segment.hpp, строка 63 · function

```
bool boost::geometry::formula::meridian_segment::meridian_crossing_pole(T diff)
```

AST · строки 63–66

```
65 Возвращает math::equals(math::abs(diff), math::pi<T>())
```

<a id="sym-1652887"></a>

## boost::geometry::formula_dispatch::quarter_meridian::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/quarter_meridian.hpp, строка 42 · function

```
ResultType boost::geometry::formula_dispatch::quarter_meridian::apply(Geometry const & geometry)
```

AST · строки 42–66

```
45 Объявляет — ResultType const C[] = { 1073741824, 268435456, 16777216, 4194304, 1638400, 802816, 451584, 278784, 184041 };
58 Объявляет — ResultType const c2 = 2;
59 Объявляет — ResultType const c4 = 4;
60 Объявляет — ResultType const f = formula::flattening<ResultType>(geometry);
61 Объявляет — ResultType const n = f / (c2 - f);
62 Объявляет — ResultType const ab4 = (get_radius<0>(geometry) + get_radius<2>(geometry)) / c4;
64 Возвращает geometry::math::pi<ResultType>() * ab4 * horner_evaluate(n*n, C, C+8) / C[0]
```

<a id="sym-1652888"></a>

## boost::geometry::formula_dispatch::quarter_meridian::horner_evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/quarter_meridian.hpp, строка 75 · function

```
NT boost::geometry::formula_dispatch::quarter_meridian::horner_evaluate(NT x,IteratorType begin,IteratorType end)
```

AST · строки 75–91

```
79 Объявляет — NT result(0);
80 Если (begin == end)
82   Возвращает result
84 Объявляет — IteratorType it = end;
85 Тело цикла — do
87   Записывает в result значение result * x + *--it
85 Условие продолжения — (it != begin)
90 Возвращает result
```

<a id="sym-1652889"></a>

## boost::geometry::formula::quarter_meridian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/quarter_meridian.hpp, строка 102 · function

```
ResultType boost::geometry::formula::quarter_meridian(Geometry const & geometry)
```

AST · строки 102–105

```
104 Возвращает formula_dispatch::quarter_meridian<ResultType, Geometry>::apply(geometry)
```

<a id="sym-1652890"></a>

## boost::geometry::formula::result_direct::result_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/result_direct.hpp, строка 21 · function

```
boost::geometry::formula::result_direct::result_direct()
```

AST · строки 21–27

```
22 Инициализирует — : lon2(0) , lat2(0) , reverse_azimuth(0) , reduced_length(0) , geodesic_scale(1)
27 Пустое тело функции.
```

<a id="sym-1652891"></a>

## boost::geometry::formula::result_inverse::result_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/result_inverse.hpp, строка 21 · function

```
boost::geometry::formula::result_inverse::result_inverse()
```

AST · строки 21–27

```
22 Инициализирует — : distance(0) , azimuth(0) , reverse_azimuth(0) , reduced_length(0) , geodesic_scale(1)
27 Пустое тело функции.
```

<a id="sym-1652892"></a>

## boost::geometry::formula::sjoberg_intersection_spherical_02::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 43 · function

```
bool boost::geometry::formula::sjoberg_intersection_spherical_02::apply(CT const & lon1,CT const & lat1,CT const & lon_a2,CT const & lat_a2,CT const & lon2,CT const & lat2,CT const & lon_b2,CT const & lat_b2,CT & lon,CT & lat)
```

AST · строки 43–58

```
47 Объявляет — CT tan_lat = 0;
48 Объявляет — bool res = apply_alt(lon1, lat1, lon_a2, lat_a2, lon2, lat2, lon_b2, lat_b2, lon, tan_lat);
52 Если (res)
54   Записывает в lat значение atan(tan_lat)
57 Возвращает res
```

<a id="sym-1652893"></a>

## boost::geometry::formula::sjoberg_intersection_spherical_02::apply_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 60 · function

```
bool boost::geometry::formula::sjoberg_intersection_spherical_02::apply_alt(CT const & lon1,CT const & lat1,CT const & lon_a2,CT const & lat_a2,CT const & lon2,CT const & lat2,CT const & lon_b2,CT const & lat_b2,CT & lon,CT & tan_lat)
```

AST · строки 60–81

```
64 Объявляет — CT const cos_lon1 = cos(lon1);
65 Объявляет — CT const sin_lon1 = sin(lon1);
66 Объявляет — CT const cos_lon2 = cos(lon2);
67 Объявляет — CT const sin_lon2 = sin(lon2);
68 Объявляет — CT const sin_lat1 = sin(lat1);
69 Объявляет — CT const sin_lat2 = sin(lat2);
70 Объявляет — CT const cos_lat1 = cos(lat1);
71 Объявляет — CT const cos_lat2 = cos(lat2);
73 Объявляет — CT const tan_lat_a2 = tan(lat_a2);
74 Объявляет — CT const tan_lat_b2 = tan(lat_b2);
76 Возвращает apply(lon1, lon_a2, lon2, lon_b2, sin_lon1, cos_lon1, sin_lat1, cos_lat1, sin_lon2, cos_lon2, sin_lat2, cos_lat2, tan_lat_a2, tan_lat_b2, lon, tan_lat)
```

<a id="sym-1652894"></a>

## boost::geometry::formula::sjoberg_intersection_spherical_02::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 84 · function

```
bool boost::geometry::formula::sjoberg_intersection_spherical_02::apply(CT const & lon1,CT const & lon_a2,CT const & lon2,CT const & lon_b2,CT const & sin_lon1,CT const & cos_lon1,CT const & sin_lat1,CT const & cos_lat1,CT const & sin_lon2,CT const & cos_lon2,CT const & sin_lat2,CT const & cos_lat2,CT const & tan_lat_a2,CT const & tan_lat_b2,CT & lon,CT & tan_lat)
```

AST · строки 84–183

```
94 Объявляет — CT const tan_lat1 = sin_lat1 / cos_lat1;
95 Объявляет — CT const tan_lat2 = sin_lat2 / cos_lat2;
97 Объявляет — CT const dlon1 = lon_a2 - lon1;
98 Объявляет — CT const sin_dlon1 = sin(dlon1);
99 Объявляет — CT const dlon2 = lon_b2 - lon2;
100 Объявляет — CT const sin_dlon2 = sin(dlon2);
102 Объявляет — CT const cos_dlon1 = cos(dlon1);
103 Объявляет — CT const cos_dlon2 = cos(dlon2);
105 Объявляет — CT const tan_alpha1_x = cos_lat1 * tan_lat_a2 - sin_lat1 * cos_dlon1;
106 Объявляет — CT const tan_alpha2_x = cos_lat2 * tan_lat_b2 - sin_lat2 * cos_dlon2;
108 Объявляет — CT const c0 = 0;
109 Объявляет — bool const is_vertical1 = math::equals(sin_dlon1, c0) || math::equals(tan_alpha1_x, c0);
110 Объявляет — bool const is_vertical2 = math::equals(sin_dlon2, c0) || math::equals(tan_alpha2_x, c0);
112 Объявляет — CT tan_alpha1 = 0;
113 Объявляет — CT tan_alpha2 = 0;
115 Если (is_vertical1 && is_vertical2)
118   Возвращает false
120 Иначе
120   Если (is_vertical1)
122     Записывает в tan_alpha2 значение sin_dlon2 / tan_alpha2_x
124     Записывает в lon значение lon1
126   Иначе
126     Если (is_vertical2)
128       Записывает в tan_alpha1 значение sin_dlon1 / tan_alpha1_x
130       Записывает в lon значение lon2
132     Иначе
134       Записывает в tan_alpha1 значение sin_dlon1 / tan_alpha1_x
135       Записывает в tan_alpha2 значение sin_dlon2 / tan_alpha2_x
137       Объявляет — CT const T1 = tan_alpha1 * cos_lat1;
138       Объявляет — CT const T2 = tan_alpha2 * cos_lat2;
139       Объявляет — CT const T1T2 = T1*T2;
140       Объявляет — CT const tan_lon_y = T1 * sin_lon2 - T2 * sin_lon1 + T1T2 * (tan_lat1 * cos_lon1 - tan_lat2 * cos_lon2);
141       Объявляет — CT const tan_lon_x = T1 * cos_lon2 - T2 * cos_lon1 - T1T2 * (tan_lat1 * sin_lon1 - tan_lat2 * sin_lon2);
143       Записывает в lon значение atan2(tan_lon_y, tan_lon_x)
147 Объявляет — CT const pi = math::pi<CT>();
148 Объявляет — CT const lon_2 = lon > c0 ? lon - pi : lon + pi;
149 Объявляет — CT const lon_dist1 = (std::max)((std::min)(math::longitude_difference<radian>(lon1, lon), math::longitude_difference<radian>(lon_a2, lon)), (std::min)(math::longitude_difference<radian>(lon2, lon), math::longitude_difference<radian>(lon_b2, lon)));
153 Объявляет — CT const lon_dist2 = (std::max)((std::min)(math::longitude_difference<radian>(lon1, lon_2), math::longitude_difference<radian>(lon_a2, lon_2)), (std::min)(math::longitude_difference<radian>(lon2, lon_2), math::longitude_difference<radian>(lon_b2, lon_2)));
157 Если (lon_dist2 < lon_dist1)
159   Записывает в lon значение lon_2
162 Объявляет — CT const sin_lon = sin(lon);
163 Объявляет — CT const cos_lon = cos(lon);
165 Если (math::abs(tan_alpha1) >= math::abs(tan_alpha2))
167   Объявляет — CT const sin_dlon_1 = sin_lon * cos_lon1 - cos_lon * sin_lon1;
168   Объявляет — CT const cos_dlon_1 = cos_lon * cos_lon1 + sin_lon * sin_lon1;
169   Объявляет — CT const lat_y_1 = sin_dlon_1 + tan_alpha1 * sin_lat1 * cos_dlon_1;
170   Объявляет — CT const lat_x_1 = tan_alpha1 * cos_lat1;
171   Записывает в tan_lat значение lat_y_1 / lat_x_1
173 Иначе
175   Объявляет — CT const sin_dlon_2 = sin_lon * cos_lon2 - cos_lon * sin_lon2;
176   Объявляет — CT const cos_dlon_2 = cos_lon * cos_lon2 + sin_lon * sin_lon2;
177   Объявляет — CT const lat_y_2 = sin_dlon_2 + tan_alpha2 * sin_lat2 * cos_dlon_2;
178   Объявляет — CT const lat_x_2 = tan_alpha2 * cos_lat2;
179   Записывает в tan_lat значение lat_y_2 / lat_x_2
182 Возвращает true
```

<a id="sym-1652895"></a>

## boost::geometry::formula::sjoberg_d_lambda_e_sqr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 204 · function

```
CT boost::geometry::formula::sjoberg_d_lambda_e_sqr(CT const & sin_betaj,CT const & sin_beta,CT const & Cj,CT const & sqrt_1_Cj_sqr,CT const & e_sqr)
```

AST · строки 204–278

```
208 Объявляет — using math::detail::bounded;
210 Если (BOOST_GEOMETRY_CONDITION(Order == 0))
212   Возвращает 0
215 Объявляет — CT const c1 = 1;
216 Объявляет — CT const c2 = 2;
218 Объявляет — CT const asin_B = asin(bounded(sin_beta / sqrt_1_Cj_sqr, -c1, c1));
219 Объявляет — CT const asin_Bj = asin(sin_betaj / sqrt_1_Cj_sqr);
220 Объявляет — CT const L0 = (asin_B - asin_Bj) / c2;
222 Если (BOOST_GEOMETRY_CONDITION(Order == 1))
224   Возвращает -Cj * e_sqr * L0
227 Объявляет — CT const c0 = 0;
228 Объявляет — CT const c16 = 16;
230 Объявляет — CT const X = sin_beta;
231 Объявляет — CT const Xj = sin_betaj;
232 Объявляет — CT const X_sqr = math::sqr(X);
233 Объявляет — CT const Xj_sqr = math::sqr(Xj);
234 Объявляет — CT const Cj_sqr = math::sqr(Cj);
235 Объявляет — CT const Cj_sqr_plus_one = Cj_sqr + c1;
236 Объявляет — CT const one_minus_Cj_sqr = c1 - Cj_sqr;
237 Объявляет — CT const sqrt_Y = math::sqrt(bounded(-X_sqr + one_minus_Cj_sqr, c0));
238 Объявляет — CT const sqrt_Yj = math::sqrt(-Xj_sqr + one_minus_Cj_sqr);
239 Объявляет — CT const L1 = (Cj_sqr_plus_one * (asin_B - asin_Bj) + X * sqrt_Y - Xj * sqrt_Yj) / c16;
241 Если (BOOST_GEOMETRY_CONDITION(Order == 2))
243   Возвращает -Cj * e_sqr * (L0 + e_sqr * L1)
246 Объявляет — CT const c3 = 3;
247 Объявляет — CT const c5 = 5;
248 Объявляет — CT const c128 = 128;
250 Объявляет — CT const E = Cj_sqr * (c3 * Cj_sqr + c2) + c3;
251 Объявляет — CT const F = X * (-c2 * X_sqr + c3 * Cj_sqr + c5);
252 Объявляет — CT const Fj = Xj * (-c2 * Xj_sqr + c3 * Cj_sqr + c5);
253 Объявляет — CT const L2 = (E * (asin_B - asin_Bj) + F * sqrt_Y - Fj * sqrt_Yj) / c128;
255 Если (BOOST_GEOMETRY_CONDITION(Order == 3))
257   Возвращает -Cj * e_sqr * (L0 + e_sqr * (L1 + e_sqr * L2))
260 Объявляет — CT const c8 = 8;
261 Объявляет — CT const c9 = 9;
262 Объявляет — CT const c10 = 10;
263 Объявляет — CT const c15 = 15;
264 Объявляет — CT const c24 = 24;
265 Объявляет — CT const c26 = 26;
266 Объявляет — CT const c33 = 33;
267 Объявляет — CT const c6144 = 6144;
269 Объявляет — CT const G = Cj_sqr * (Cj_sqr * (Cj_sqr * c15 + c9) + c9) + c15;
270 Объявляет — CT const H = -c10 * Cj_sqr - c26;
271 Объявляет — CT const I = Cj_sqr * (Cj_sqr * c15 + c24) + c33;
272 Объявляет — CT const J = X_sqr * (X * (c8 * X_sqr + H)) + X * I;
273 Объявляет — CT const Jj = Xj_sqr * (Xj * (c8 * Xj_sqr + H)) + Xj * I;
274 Объявляет — CT const L3 = (G * (asin_B - asin_Bj) + J * sqrt_Y - Jj * sqrt_Yj) / c6144;
277 Возвращает -Cj * e_sqr * (L0 + e_sqr * (L1 + e_sqr * (L2 + e_sqr * L3)))
```

<a id="sym-1652896"></a>

## boost::geometry::formula::sjoberg_geodesic::sjoberg_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 292 · function

```
boost::geometry::formula::sjoberg_geodesic::sjoberg_geodesic()
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-1652897"></a>

## boost::geometry::formula::sjoberg_geodesic::sign_C

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 294 · function

```
int boost::geometry::formula::sjoberg_geodesic::sign_C(CT const & alphaj)
```

AST · строки 294–302

```
296 Объявляет — CT const c0 = 0;
297 Объявляет — CT const c2 = 2;
298 Объявляет — CT const pi = math::pi<CT>();
299 Объявляет — CT const pi_half = pi / c2;
301 Возвращает (pi_half < alphaj && alphaj < pi) || (-pi_half < alphaj && alphaj < c0) ? -1 : 1
```

<a id="sym-1652898"></a>

## boost::geometry::formula::sjoberg_geodesic::sjoberg_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 305 · function

```
boost::geometry::formula::sjoberg_geodesic::sjoberg_geodesic(CT const & lon,CT const & lat,CT const & alpha,CT const & f)
```

AST · строки 305–350

```
306 Инициализирует — : lonj(lon) , latj(lat) , alphaj(alpha)
310 Объявляет — CT const c0 = 0;
311 Объявляет — CT const c1 = 1;
312 Объявляет — CT const c2 = 2;
316 Записывает в one_minus_f значение c1 - f
317 Записывает в e_sqr значение f * (c2 - f)
319 Записывает в tan_latj значение tan(lat)
320 Записывает в tan_betaj значение one_minus_f * tan_latj
321 Записывает в betaj значение atan(tan_betaj)
322 Записывает в sin_betaj значение sin(betaj)
324 Записывает в cos_betaj значение cos(betaj)
325 Записывает в sin_alphaj значение sin(alphaj)
327 Записывает в Cj значение sign_C(alphaj) * cos_betaj * sin_alphaj
328 Записывает в Cj_sqr значение math::sqr(Cj)
329 Записывает в sqrt_1_Cj_sqr значение math::sqrt(c1 - Cj_sqr)
331 Записывает в sign_lon_diff значение alphaj >= 0 ? 1 : -1
334 Записывает в is_on_equator значение math::equals(sqrt_1_Cj_sqr, c0)
335 Записывает в is_Cj_zero значение math::equals(Cj, c0)
337 Записывает в t0j значение c0
338 Записывает в asin_tj_t0j значение c0
340 Если (! is_Cj_zero)
342   Записывает в t0j значение sqrt_1_Cj_sqr / Cj
345 Если (! is_on_equator)
348   Записывает в asin_tj_t0j значение asin(tan_betaj * Cj / sqrt_1_Cj_sqr)
```

<a id="sym-1652899"></a>

## boost::geometry::formula::sjoberg_geodesic::get_vertex_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 360 · function

```
vertex_data boost::geometry::formula::sjoberg_geodesic::get_vertex_data() const
```

AST · строки 360–386

```
362 Объявляет — CT const c2 = 2;
363 Объявляет — CT const pi = math::pi<CT>();
364 Объявляет — CT const pi_half = pi / c2;
366 Объявляет — vertex_data res;
368 Если (! is_Cj_zero)
372   Записывает в res.sin_beta0j значение math::sign(t0j) * sqrt_1_Cj_sqr
373   Записывает в res.dL0j значение d_lambda(res.sin_beta0j)
374   Записывает в res.lon0j значение lonj + sign_lon_diff * (pi_half - asin_tj_t0j + res.dL0j)
376 Иначе
380   Записывает в res.sin_beta0j значение 1
381   Записывает в res.dL0j значение 0
382   Записывает в res.lon0j значение lonj
385 Возвращает res
```

<a id="sym-1652900"></a>

## boost::geometry::formula::sjoberg_geodesic::is_sin_beta_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 388 · function

```
bool boost::geometry::formula::sjoberg_geodesic::is_sin_beta_ok(CT const & sin_beta) const
```

AST · строки 388–392

```
390 Объявляет — CT const c1 = 1;
391 Возвращает math::abs(sin_beta / sqrt_1_Cj_sqr) <= c1
```

<a id="sym-1652901"></a>

## boost::geometry::formula::sjoberg_geodesic::k_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 394 · function

```
bool boost::geometry::formula::sjoberg_geodesic::k_diff(CT const & sin_beta,CT & delta_k) const
```

AST · строки 394–415

```
397 Если (is_Cj_zero)
399   Записывает в delta_k значение 0
400   Возвращает true
404 Если (! (is_sin_beta_ok(sin_beta) || math::equals(math::abs(sin_beta), sqrt_1_Cj_sqr)) )
407   Возвращает false
411 Объявляет — CT const dLj = d_lambda(sin_beta);
412 Записывает в delta_k значение sign_lon_diff * (/*asin_t_t0j*/ - asin_tj_t0j + dLj)
414 Возвращает true
```

<a id="sym-1652902"></a>

## boost::geometry::formula::sjoberg_geodesic::lon_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 417 · function

```
bool boost::geometry::formula::sjoberg_geodesic::lon_diff(CT const & sin_beta,CT const & t,CT & delta_lon) const
```

AST · строки 417–441

```
420 Объявляет — using math::detail::bounded;
421 Объявляет — CT const c1 = 1;
423 Если (is_Cj_zero)
425   Записывает в delta_lon значение 0
426   Возвращает true
429 Объявляет — CT delta_k = 0;
430 Если (! k_diff(sin_beta, delta_k))
432   Возвращает false
435 Объявляет — CT const t_t0j = t / t0j;
437 Объявляет — CT const asin_t_t0j = asin(bounded(t_t0j, -c1, c1));
438 Записывает в delta_lon значение sign_lon_diff * asin_t_t0j + delta_k
440 Возвращает true
```

<a id="sym-1652903"></a>

## boost::geometry::formula::sjoberg_geodesic::k_diffs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 443 · function

```
bool boost::geometry::formula::sjoberg_geodesic::k_diffs(CT const & sin_beta,vertex_data const & vd,CT & delta_k_before,CT & delta_k_behind,bool check_sin_beta=true) const
```

AST · строки 443–478

```
447 Объявляет — CT const pi = math::pi<CT>();
449 Если (is_Cj_zero)
451   Записывает в delta_k_before значение 0
452   Записывает в delta_k_behind значение sign_lon_diff * pi
453   Возвращает true
457 Если (check_sin_beta && ! (is_sin_beta_ok(sin_beta) || math::equals(math::abs(sin_beta), sqrt_1_Cj_sqr)) )
461   Возвращает false
465 Объявляет — CT const dLj = d_lambda(sin_beta);
466 Записывает в delta_k_before значение sign_lon_diff * (/*asin_t_t0j*/ - asin_tj_t0j + dLj)
469 Записывает в delta_k_behind значение sign_lon_diff * (pi /*- asin_t_t0j*/ - asin_tj_t0j + vd.dL0j + (vd.dL0j - dLj))
477 Возвращает true
```

<a id="sym-1652904"></a>

## boost::geometry::formula::sjoberg_geodesic::lon_diffs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 480 · function

```
bool boost::geometry::formula::sjoberg_geodesic::lon_diffs(CT const & sin_beta,CT const & t,vertex_data const & vd,CT & delta_lon_before,CT & delta_lon_behind) const
```

AST · строки 480–508

```
483 Объявляет — using math::detail::bounded;
484 Объявляет — CT const c1 = 1;
485 Объявляет — CT const pi = math::pi<CT>();
487 Если (is_Cj_zero)
489   Записывает в delta_lon_before значение 0
490   Записывает в delta_lon_behind значение sign_lon_diff * pi
491   Возвращает true
494 Объявляет — CT delta_k_before = 0, delta_k_behind = 0;
495 Если (! k_diffs(sin_beta, vd, delta_k_before, delta_k_behind))
497   Возвращает false
500 Объявляет — CT const t_t0j = t / t0j;
502 Объявляет — CT const asin_t_t0j = asin(bounded(t_t0j, -c1, c1));
503 Объявляет — CT const sign_asin_t_t0j = sign_lon_diff * asin_t_t0j;
504 Записывает в delta_lon_before значение sign_asin_t_t0j + delta_k_before
505 Записывает в delta_lon_behind значение -sign_asin_t_t0j + delta_k_behind
507 Возвращает true
```

<a id="sym-1652905"></a>

## boost::geometry::formula::sjoberg_geodesic::lon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 510 · function

```
bool boost::geometry::formula::sjoberg_geodesic::lon(CT const & sin_beta,CT const & t,vertex_data const & vd,CT & lon_before,CT & lon_behind) const
```

AST · строки 510–537

```
513 Объявляет — using math::detail::bounded;
514 Объявляет — CT const c1 = 1;
515 Объявляет — CT const pi = math::pi<CT>();
517 Если (is_Cj_zero)
519   Записывает в lon_before значение lonj
520   Записывает в lon_behind значение lonj + sign_lon_diff * pi
521   Возвращает true
524 Если (! (is_sin_beta_ok(sin_beta) || math::equals(math::abs(sin_beta), sqrt_1_Cj_sqr)) )
527   Возвращает false
530 Объявляет — CT const t_t0j = t / t0j;
531 Объявляет — CT const asin_t_t0j = asin(bounded(t_t0j, -c1, c1));
532 Объявляет — CT const dLj = d_lambda(sin_beta);
533 Записывает в lon_before значение lonj + sign_lon_diff * (asin_t_t0j - asin_tj_t0j + dLj)
534 Записывает в lon_behind значение vd.lon0j + (vd.lon0j - lon_before)
536 Возвращает true
```

<a id="sym-1652906"></a>

## boost::geometry::formula::sjoberg_geodesic::lon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 540 · function

```
CT boost::geometry::formula::sjoberg_geodesic::lon(CT const & delta_lon) const
```

AST · строки 540–543

```
542 Возвращает lonj + delta_lon
```

<a id="sym-1652907"></a>

## boost::geometry::formula::sjoberg_geodesic::lat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 545 · function

```
CT boost::geometry::formula::sjoberg_geodesic::lat(CT const & t) const
```

Возвращает результат atan с аргументами t / one_minus_f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–549

```
548 Возвращает atan(t / one_minus_f)
```

<a id="sym-1652908"></a>

## boost::geometry::formula::sjoberg_geodesic::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 551 · function

```
void boost::geometry::formula::sjoberg_geodesic::vertex(CT & lon,CT & lat) const
```

AST · строки 551–563

```
553 Записывает в lon значение get_vertex_data().lon0j
554 Если (! is_Cj_zero)
556   Записывает в lat значение sjoberg_geodesic::lat(t0j)
558 Иначе
560   Объявляет — CT const c2 = 2;
561   Записывает в lat значение math::pi<CT>() / c2
```

<a id="sym-1652909"></a>

## boost::geometry::formula::sjoberg_geodesic::lon_of_equator_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 565 · function

```
CT boost::geometry::formula::sjoberg_geodesic::lon_of_equator_intersection() const
```

AST · строки 565–570

```
567 Объявляет — CT const c0 = 0;
568 Объявляет — CT const dLj = d_lambda(c0);
569 Возвращает lonj - asin_tj_t0j + dLj
```

<a id="sym-1652910"></a>

## boost::geometry::formula::sjoberg_geodesic::d_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 572 · function

```
CT boost::geometry::formula::sjoberg_geodesic::d_lambda(CT const & sin_beta) const
```

AST · строки 572–575

```
574 Возвращает sjoberg_d_lambda_e_sqr<Order>(sin_betaj, sin_beta, Cj, sqrt_1_Cj_sqr, e_sqr)
```

<a id="sym-1652911"></a>

## boost::geometry::formula::sjoberg_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 639 · function

```
bool boost::geometry::formula::sjoberg_intersection::apply(T1 const & lona1,T1 const & lata1,T1 const & lona2,T1 const & lata2,T2 const & lonb1,T2 const & latb1,T2 const & lonb2,T2 const & latb2,CT & lon,CT & lat,Spheroid const & spheroid)
```

AST · строки 639–661

```
646 Объявляет — CT const lon_a1 = lona1;
647 Объявляет — CT const lat_a1 = lata1;
648 Объявляет — CT const lon_a2 = lona2;
649 Объявляет — CT const lat_a2 = lata2;
650 Объявляет — CT const lon_b1 = lonb1;
651 Объявляет — CT const lat_b1 = latb1;
652 Объявляет — CT const lon_b2 = lonb2;
653 Объявляет — CT const lat_b2 = latb2;
655 Объявляет — inverse_result const res1 = inverse_type::apply(lon_a1, lat_a1, lon_a2, lat_a2, spheroid);
656 Объявляет — inverse_result const res2 = inverse_type::apply(lon_b1, lat_b1, lon_b2, lat_b2, spheroid);
658 Возвращает apply(lon_a1, lat_a1, lon_a2, lat_a2, res1.azimuth, lon_b1, lat_b1, lon_b2, lat_b2, res2.azimuth, lon, lat, spheroid)
```

<a id="sym-1652912"></a>

## boost::geometry::formula::sjoberg_intersection::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 665 · function

```
bool boost::geometry::formula::sjoberg_intersection::apply(CT const & lon_a1,CT const & lat_a1,CT const & lon_a2,CT const & lat_a2,CT const & alpha_a1,CT const & lon_b1,CT const & lat_b1,CT const & lon_b2,CT const & lat_b2,CT const & alpha_b1,CT & lon,CT & lat,Spheroid const & spheroid)
```

AST · строки 665–794

```
672 Объявляет — CT const c0 = 0;
673 Объявляет — CT const c1 = 1;
675 Объявляет — CT const f = formula::flattening<CT>(spheroid);
676 Объявляет — CT const one_minus_f = c1 - f;
678 Объявляет — geodesic_type const geod1(lon_a1, lat_a1, alpha_a1, f);
679 Объявляет — geodesic_type const geod2(lon_b1, lat_b1, alpha_b1, f);
684 Если (geod1.is_on_equator && geod2.is_on_equator)
686   Возвращает false
688 Иначе
688   Если (geod1.is_on_equator)
690     Записывает в lon значение geod2.lon_of_equator_intersection()
691     Записывает в lat значение c0
692     Возвращает true
694   Иначе
694     Если (geod2.is_on_equator)
696       Записывает в lon значение geod1.lon_of_equator_intersection()
697       Записывает в lat значение c0
698       Возвращает true
702 Объявляет — CT const lon1_minus_lon2 = math::longitude_distance_signed<radian>(geod2.lonj, geod1.lonj);
705 Если (geod1.is_Cj_zero && geod2.is_Cj_zero)
707   Объявляет — CT const pi = math::pi<CT>();
710   Если ( math::equals(lon1_minus_lon2, c0) || math::equals(lon1_minus_lon2 + (lon1_minus_lon2 < c0 ? pi : -pi), c0) )
713     Возвращает false
716   Записывает в lon значение c0
719   Объявляет — CT const pi_half = pi / CT(2);
720   Объявляет — CT const abs_lat_a1 = math::abs(lat_a1);
721   Объявляет — CT const abs_lat_a2 = math::abs(lat_a2);
722   Если (math::equals(abs_lat_a1, abs_lat_a2))
724     Записывает в lat значение pi_half
726   Иначе
729     Объявляет — CT const& closer_lat = abs_lat_a1 > abs_lat_a2 ? lat_a1 : lat_a2;
730     Записывает в lat значение closer_lat >= 0 ? pi_half : -pi_half
733   Возвращает true
736 Объявляет — CT lon_sph = 0;
739 Объявляет — CT t = 0;
757 Объявляет — CT tan_lat_sph = 0;
758 Вызывает sjoberg_intersection_spherical_02<CT>::apply_alt(lon_a1, lat_a1, lon_a2, lat_a2, lon_b1, lat_b1, lon_b2, lat_b2, lon_sph, tan_lat_sph)
763 Если (math::equals(f, c0))
765   Записывает в lon значение lon_sph
766   Записывает в lat значение atan(tan_lat_sph)
767   Возвращает true
770 Записывает в t значение one_minus_f * tan_lat_sph
775 Объявляет — CT const beta = atan(t);
777 Если (enable_02 && newton_method(geod1, geod2, beta, t, lon1_minus_lon2, lon_sph, lon, lat))
786   Если ( is_result_longitude_ok(geod1, lon_a1, lon_a2, lon) && is_result_longitude_ok(geod2, lon_b1, lon_b2, lon) )
789     Возвращает true
793 Возвращает converge_07(geod1, geod2, beta, t, lon1_minus_lon2, lon_sph, lon, lat)
```

<a id="sym-1652913"></a>

## boost::geometry::formula::sjoberg_intersection::newton_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 797 · function

```
bool boost::geometry::formula::sjoberg_intersection::newton_method(geodesic_type const & geod1,geodesic_type const & geod2,CT beta,CT t,CT const & lon1_minus_lon2,CT const & lon_sph,CT & lon,CT & lat)
```

AST · строки 797–928

```
801 Объявляет — CT const c0 = 0;
802 Объявляет — CT const c1 = 1;
804 Объявляет — CT const e_sqr = geod1.e_sqr;
806 Объявляет — CT lon1_diff = 0;
807 Объявляет — CT lon2_diff = 0;
811 Если (geod1.is_Cj_zero && math::abs(geod1.lonj - lon_sph) > math::half_pi<CT>())
812   Возвращает false
813 Если (geod2.is_Cj_zero && math::abs(geod2.lonj - lon_sph) > math::half_pi<CT>())
814   Возвращает false
816 Объявляет — CT abs_dbeta_last = 0;
820 Цикл — for (int i = 0; i < max_iterations_02; ++i)
822   Объявляет — CT const cos_beta = cos(beta);
824   Если (math::equals(cos_beta, c0))
826     Возвращает false
829   Объявляет — CT const sin_beta = sin(beta);
830   Объявляет — CT const cos_beta_sqr = math::sqr(cos_beta);
831   Объявляет — CT const G = c1 - e_sqr * cos_beta_sqr;
833   Объявляет — CT f1 = 0;
834   Объявляет — CT f2 = 0;
836   Если (!geod1.is_Cj_zero)
838     Объявляет — bool is_beta_ok = geod1.lon_diff(sin_beta, t, lon1_diff);
840     Если (is_beta_ok)
842       Объявляет — CT const H = cos_beta_sqr - geod1.Cj_sqr;
843       Если (math::equals(H, c0))
845         Возвращает false
847       Записывает в f1 значение geod1.Cj / cos_beta * math::sqrt(G / H)
849     Иначе
851       Возвращает false
855   Если (!geod2.is_Cj_zero)
857     Объявляет — bool is_beta_ok = geod2.lon_diff(sin_beta, t, lon2_diff);
859     Если (is_beta_ok)
861       Объявляет — CT const H = cos_beta_sqr - geod2.Cj_sqr;
862       Если (math::equals(H, c0))
869         Возвращает false
871       Записывает в f2 значение geod2.Cj / cos_beta * math::sqrt(G / H)
873     Иначе
875       Возвращает false
889   Объявляет — CT const dbeta_denom = f1 - f2;
892   Если (math::equals(dbeta_denom, c0))
894     Возвращает false
898   Объявляет — CT const dbeta = (lon1_minus_lon2 + lon1_diff - lon2_diff) / dbeta_denom;
900   Объявляет — CT const abs_dbeta = math::abs(dbeta);
901   Если (i > 0 && abs_dbeta > abs_dbeta_last)
905     Возвращает false
907   Записывает в abs_dbeta_last значение abs_dbeta
909   Если (math::equals(dbeta, c0))
912     Выходит из ближайшего цикла или switch — break;
916   Записывает в beta значение beta - dbeta
918   Записывает в t значение tan(beta)
921 Записывает в lat значение geod1.lat(t)
923 Записывает в lon значение ! geod1.is_Cj_zero ? geod1.lon(lon1_diff) : geod2.lon(lon2_diff)
927 Возвращает true
```

<a id="sym-1652914"></a>

## boost::geometry::formula::sjoberg_intersection::is_result_longitude_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 930 · function

```
bool boost::geometry::formula::sjoberg_intersection::is_result_longitude_ok(geodesic_type const & geod,CT const & lon1,CT const & lon2,CT const & lon)
```

AST · строки 930–950

```
933 Объявляет — CT const c0 = 0;
935 Если (geod.is_Cj_zero)
936   Возвращает true
938 Объявляет — CT dist1p = math::longitude_distance_signed<radian>(lon1, lon);
939 Объявляет — CT dist12 = math::longitude_distance_signed<radian>(lon1, lon2);
941 Если (dist12 < c0)
943   Записывает в dist1p значение -dist1p
944   Записывает в dist12 значение -dist12
947 Возвращает (c0 <= dist1p && dist1p <= dist12) || math::equals(dist1p, c0) || math::equals(dist1p, dist12)
```

<a id="sym-1652915"></a>

## boost::geometry::formula::sjoberg_intersection::geodesics_type::geodesics_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 954 · function

```
boost::geometry::formula::sjoberg_intersection::geodesics_type::geodesics_type(geodesic_type const & g1,geodesic_type const & g2)
```

AST · строки 954–959

```
955 Инициализирует — : geod1(g1) , geod2(g2) , vertex1(geod1.get_vertex_data()) , vertex2(geod2.get_vertex_data())
959 Пустое тело функции.
```

<a id="sym-1652916"></a>

## boost::geometry::formula::sjoberg_intersection::converge_07_result::converge_07_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 969 · function

```
boost::geometry::formula::sjoberg_intersection::converge_07_result::converge_07_result()
```

AST · строки 969–971

```
970 Инициализирует — : lon1(0), lon2(0), k1_diff(0), k2_diff(0), t1(0), t2(0)
971 Пустое тело функции.
```

<a id="sym-1652917"></a>

## boost::geometry::formula::sjoberg_intersection::converge_07

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 978 · function

```
bool boost::geometry::formula::sjoberg_intersection::converge_07(geodesic_type const & geod1,geodesic_type const & geod2,CT beta,CT t,CT const & lon1_minus_lon2,CT const & lon_sph,CT & lon,CT & lat)
```

AST · строки 978–1104

```
988 Объявляет — geodesics_type geodesics(geod1, geod2);
989 Объявляет — converge_07_result result;
992 Если (!converge_07_step_one(CT(sin(beta)), t, lon1_minus_lon2, geodesics, lon_sph, result, false))
994   Возвращает false
997 Объявляет — int t_direction = 0;
999 Объявляет — CT lon_diff_prev = math::longitude_difference<radian>(result.lon1, result.lon2);
1002 Цикл — for (int i = 2; i < max_iterations_07; ++i)
1005   Объявляет — CT t_cand1 = result.t1;
1006   Объявляет — CT t_cand2 = result.t2;
1008   Если (t_direction < 0)
1010     Записывает в t_cand1 значение (std::min)(result.t1, result.t2)
1011     Записывает в t_cand2 значение (std::max)(result.t1, result.t2)
1013   Иначе
1013     Если (t_direction > 0)
1015       Записывает в t_cand1 значение (std::max)(result.t1, result.t2)
1016       Записывает в t_cand2 значение (std::min)(result.t1, result.t2)
1018     Иначе
1020       Записывает в t_direction значение t_cand1 < t_cand2 ? -1 : 1
1023   Объявляет — CT t1 = t;
1024   Объявляет — CT beta1 = beta;
1026   Если (converge_07_update(t1, beta1, t_cand1))
1028     Выходит из ближайшего цикла или switch — break;
1031   Объявляет — bool try_t2 = false;
1032   Объявляет — converge_07_result result_curr;
1033   Если (converge_07_step_one(CT(sin(beta1)), t1, lon1_minus_lon2, geodesics, lon_sph, result_curr))
1035     Объявляет — CT const lon_diff1 = math::longitude_difference<radian>(result_curr.lon1, result_curr.lon2);
1036     Если (lon_diff_prev > lon_diff1)
1038       Записывает в t значение t1
1039       Записывает в beta значение beta1
1040       Записывает в lon_diff_prev значение lon_diff1
1041       Записывает в result значение result_curr
1043     Иначе
1043       Если (t_cand1 != t_cand2)
1045         Записывает в try_t2 значение true
1047       Иначе
1050         Выходит из ближайшего цикла или switch — break;
1054   Иначе
1056     Если (t_cand1 != t_cand2)
1058       Записывает в try_t2 значение true
1060     Иначе
1062       Возвращает false
1067   Если (try_t2)
1069     Объявляет — CT t2 = t;
1070     Объявляет — CT beta2 = beta;
1072     Если (converge_07_update(t2, beta2, t_cand2))
1074       Выходит из ближайшего цикла или switch — break;
1077     Если (! converge_07_step_one(CT(sin(beta2)), t2, lon1_minus_lon2, geodesics, lon_sph, result_curr))
1079       Возвращает false
1082     Объявляет — CT const lon_diff2 = math::longitude_difference<radian>(result_curr.lon1, result_curr.lon2);
1083     Если (lon_diff_prev > lon_diff2)
1085       Обновляет t_direction операцией *= с -1
1086       Записывает в t значение t2
1087       Записывает в beta значение beta2
1088       Записывает в lon_diff_prev значение lon_diff2
1089       Записывает в result значение result_curr
1091     Иначе
1094       Выходит из ближайшего цикла или switch — break;
1099 Записывает в lat значение geod1.lat(t)
1100 Записывает в lon значение ! geod1.is_Cj_zero ? result.lon1 : result.lon2
1101 Вызывает math::normalize_longitude<radian>(lon)
1103 Возвращает true
```

<a id="sym-1652918"></a>

## boost::geometry::formula::sjoberg_intersection::converge_07_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1106 · function

```
bool boost::geometry::formula::sjoberg_intersection::converge_07_update(CT & t,CT & beta,CT const & t_new)
```

AST · строки 1106–1116

```
1108 Объявляет — CT const c0 = 0;
1110 Объявляет — CT const beta_new = atan(t_new);
1111 Объявляет — CT const dbeta = beta_new - beta;
1112 Записывает в beta значение beta_new
1113 Записывает в t значение t_new
1115 Возвращает math::equals(dbeta, c0)
```

<a id="sym-1652919"></a>

## boost::geometry::formula::sjoberg_intersection::pick_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1118 · function

```
CT const & boost::geometry::formula::sjoberg_intersection::pick_t(CT const & t1,CT const & t2,int direction)
```

Границы Ctags · строки 1118–1121

```
1120 Возвращает direction < 0 ? (std::min)(t1, t2) : (std::max)(t1, t2)
```

<a id="sym-1652920"></a>

## boost::geometry::formula::sjoberg_intersection::converge_07_step_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1123 · function

```
bool boost::geometry::formula::sjoberg_intersection::converge_07_step_one(CT const & sin_beta,CT const & t,CT const & lon1_minus_lon2,geodesics_type const & geodesics,CT const & lon_sph,converge_07_result & result,bool check_sin_beta=true)
```

AST · строки 1123–1148

```
1131 Объявляет — bool ok = converge_07_one_geod(sin_beta, t, geodesics.geod1, geodesics.vertex1, lon_sph, result.lon1, result.k1_diff, check_sin_beta) && converge_07_one_geod(sin_beta, t, geodesics.geod2, geodesics.vertex2, lon_sph, result.lon2, result.k2_diff, check_sin_beta);
1136 Если (!ok)
1138   Возвращает false
1141 Объявляет — CT const k = lon1_minus_lon2 + result.k1_diff - result.k2_diff;
1145 Вызывает calc_ts(t, k, geodesics.geod1, geodesics.geod2, result.t1, result.t2)
1147 Возвращает true
```

<a id="sym-1652921"></a>

## boost::geometry::formula::sjoberg_intersection::converge_07_one_geod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1150 · function

```
bool boost::geometry::formula::sjoberg_intersection::converge_07_one_geod(CT const & sin_beta,CT const & t,geodesic_type const & geod,typename geodesic_type::vertex_data const & vertex,CT const & lon_sph,CT & lon,CT & k_diff,bool check_sin_beta)
```

AST · строки 1150–1190

```
1157 Объявляет — using math::detail::bounded;
1158 Объявляет — CT const c1 = 1;
1160 Объявляет — CT k_diff_before = 0;
1161 Объявляет — CT k_diff_behind = 0;
1163 Объявляет — bool is_beta_ok = geod.k_diffs(sin_beta, vertex, k_diff_before, k_diff_behind, check_sin_beta);
1165 Если (! is_beta_ok)
1167   Возвращает false
1170 Объявляет — CT const asin_t_t0j = ! geod.is_Cj_zero ? asin(bounded(t / geod.t0j, -c1, c1)) : 0;
1171 Объявляет — CT const sign_asin_t_t0j = geod.sign_lon_diff * asin_t_t0j;
1173 Объявляет — CT const lon_before = geod.lonj + sign_asin_t_t0j + k_diff_before;
1174 Объявляет — CT const lon_behind = geod.lonj - sign_asin_t_t0j + k_diff_behind;
1176 Объявляет — CT const lon_dist_before = math::longitude_distance_signed<radian>(lon_before, lon_sph);
1177 Объявляет — CT const lon_dist_behind = math::longitude_distance_signed<radian>(lon_behind, lon_sph);
1178 Если (math::abs(lon_dist_before) <= math::abs(lon_dist_behind))
1180   Записывает в k_diff значение k_diff_before
1181   Записывает в lon значение lon_before
1183 Иначе
1185   Записывает в k_diff значение k_diff_behind
1186   Записывает в lon значение lon_behind
1189 Возвращает true
```

<a id="sym-1652922"></a>

## boost::geometry::formula::sjoberg_intersection::calc_ts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1192 · function

```
void boost::geometry::formula::sjoberg_intersection::calc_ts(CT const & t,CT const & k,geodesic_type const & geod1,geodesic_type const & geod2,CT & t1,CT & t2)
```

AST · строки 1192–1261

```
1196 Объявляет — CT const c0 = 0;
1197 Объявляет — CT const c1 = 1;
1198 Объявляет — CT const c2 = 2;
1200 Объявляет — CT const K = sin(k);
1202 Вызывает BOOST_GEOMETRY_ASSERT(!geod1.is_Cj_zero || !geod2.is_Cj_zero)
1203 Если (geod1.is_Cj_zero)
1205   Записывает в t1 значение K * geod2.t0j
1206   Записывает в t2 значение -t1
1208 Иначе
1208   Если (geod2.is_Cj_zero)
1210     Записывает в t1 значение -K * geod1.t0j
1211     Записывает в t2 значение -t1
1213   Иначе
1215     Объявляет — CT const A = math::sqr(geod1.t0j) + math::sqr(geod2.t0j);
1216     Объявляет — CT const B = c2 * geod1.t0j * geod2.t0j * math::sqrt(c1 - math::sqr(K));
1218     Объявляет — CT const K_t01_t02 = K * geod1.t0j * geod2.t0j;
1219     Объявляет — CT const D1 = math::sqrt(A + B);
1220     Объявляет — CT const D2 = math::sqrt(A - B);
1221     Объявляет — CT const t_new1 = math::equals(D1, c0) ? c0 : K_t01_t02 / D1;
1222     Объявляет — CT const t_new2 = math::equals(D2, c0) ? c0 : K_t01_t02 / D2;
1223     Объявляет — CT const t_new3 = -t_new1;
1224     Объявляет — CT const t_new4 = -t_new2;
1227     Объявляет — CT const abs_t_new1 = math::abs(t_new1);
1228     Объявляет — CT const abs_t_new2 = math::abs(t_new2);
1229     Объявляет — CT const abs_t_max = (std::max)(abs_t_new1, abs_t_new2);
1230     Записывает в t1 значение -abs_t_max
1231     Записывает в t2 значение abs_t_max
1232     Если (t1 < t)
1234       Если (t_new1 < t && t_new1 > t1)
1235         Записывает в t1 значение t_new1
1236       Если (t_new2 < t && t_new2 > t1)
1237         Записывает в t1 значение t_new2
1238       Если (t_new3 < t && t_new3 > t1)
1239         Записывает в t1 значение t_new3
1240       Если (t_new4 < t && t_new4 > t1)
1241         Записывает в t1 значение t_new4
1243     Если (t2 > t)
1245       Если (t_new1 > t && t_new1 < t2)
1246         Записывает в t2 значение t_new1
1247       Если (t_new2 > t && t_new2 < t2)
1248         Записывает в t2 значение t_new2
1249       Если (t_new3 > t && t_new3 < t2)
1250         Записывает в t2 значение t_new3
1251       Если (t_new4 > t && t_new4 < t2)
1252         Записывает в t2 значение t_new4
1257 Если (math::abs(t - t2) < math::abs(t - t1))
1259   Вызывает std::swap(t2, t1)
```

<a id="sym-1652923"></a>

## boost::geometry::formula::sjoberg_intersection::fj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/sjoberg_intersection.hpp, строка 1263 · function

```
CT boost::geometry::formula::sjoberg_intersection::fj(CT const & cos_beta,CT const & cos2_beta,CT const & Cj,CT const & e_sqr)
```

AST · строки 1263–1268

```
1265 Объявляет — CT const c1 = 1;
1266 Объявляет — CT const Cj_sqr = math::sqr(Cj);
1267 Возвращает Cj / cos_beta * math::sqrt((c1 - e_sqr * cos2_beta) / (cos2_beta - Cj_sqr))
```

<a id="sym-1652924"></a>

## boost::geometry::formula::result_spherical::result_spherical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 38 · function

```
boost::geometry::formula::result_spherical::result_spherical()
```

AST · строки 38–41

```
39 Инициализирует — : azimuth(0) , reverse_azimuth(0)
41 Пустое тело функции.
```

<a id="sym-1652925"></a>

## boost::geometry::formula::sph_to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 48 · function

```
void boost::geometry::formula::sph_to_cart3d(T const & lon,T const & lat,T & x,T & y,T & z)
```

AST · строки 48–54

```
50 Объявляет — T const cos_lat = cos(lat);
51 Записывает в x значение cos_lat * cos(lon)
52 Записывает в y значение cos_lat * sin(lon)
53 Записывает в z значение sin(lat)
```

<a id="sym-1652926"></a>

## boost::geometry::formula::sph_to_cart3d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 57 · function

```
Point3d boost::geometry::formula::sph_to_cart3d(PointSph const & point_sph)
```

AST · строки 57–72

```
59 Операция — using calc_t = coordinate_type_t<Point3d>;
61 Объявляет — calc_t const lon = get_as_radian<0>(point_sph);
62 Объявляет — calc_t const lat = get_as_radian<1>(point_sph);
63 Объявляет — calc_t x, y, z;
64 Вызывает sph_to_cart3d(lon, lat, x, y, z)
66 Объявляет — Point3d res;
67 Вызывает set<0>(res, x)
68 Вызывает set<1>(res, y)
69 Вызывает set<2>(res, z)
71 Возвращает res
```

<a id="sym-1652927"></a>

## boost::geometry::formula::cart3d_to_sph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 75 · function

```
void boost::geometry::formula::cart3d_to_sph(T const & x,T const & y,T const & z,T & lon,T & lat)
```

AST · строки 75–79

```
77 Записывает в lon значение atan2(y, x)
78 Записывает в lat значение asin(z)
```

<a id="sym-1652928"></a>

## boost::geometry::formula::cart3d_to_sph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 82 · function

```
PointSph boost::geometry::formula::cart3d_to_sph(Point3d const & point_3d)
```

AST · строки 82–110

```
84 Операция — using coord_t = coordinate_type_t<PointSph>;
85 Операция — using calc_t = coordinate_type_t<Point3d>;
87 Объявляет — calc_t const x = get<0>(point_3d);
88 Объявляет — calc_t const y = get<1>(point_3d);
89 Объявляет — calc_t const z = get<2>(point_3d);
90 Объявляет — calc_t lonr, latr;
91 Вызывает cart3d_to_sph(x, y, z, lonr, latr)
93 Объявляет — PointSph res;
94 Вызывает set_from_radian<0>(res, lonr)
95 Вызывает set_from_radian<1>(res, latr)
97 Объявляет — coord_t lon = get<0>(res);
98 Объявляет — coord_t lat = get<1>(res);
100 Вызывает math::normalize_spheroidal_coordinates < typename geometry::detail::cs_angular_units<PointSph>::type, coord_t >(lon, lat)
106 Вызывает set<0>(res, lon)
107 Вызывает set<1>(res, lat)
109 Возвращает res
```

<a id="sym-1652929"></a>

## boost::geometry::formula::sph_side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 116 · function

```
int boost::geometry::formula::sph_side_value(Point3d1 const & norm,Point3d2 const & pt)
```

AST · строки 116–124

```
118 Операция — typedef typename select_coordinate_type<Point3d1, Point3d2>::type calc_t;
119 Объявляет — calc_t c0 = 0;
120 Объявляет — calc_t d = dot_product(norm, pt);
121 Возвращает math::equals(d, c0) ? 0 : d > c0 ? 1 : -1
```

<a id="sym-1652930"></a>

## boost::geometry::formula::spherical_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 127 · function

```
result_spherical<CT> boost::geometry::formula::spherical_azimuth(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2)
```

AST · строки 127–169

```
132 Операция — typedef result_spherical<CT> result_type;
133 Объявляет — result_type result;
137 Объявляет — CT dlon = lon2 - lon1;
146 Объявляет — CT const cos_dlon = cos(dlon);
147 Объявляет — CT const sin_dlon = sin(dlon);
148 Объявляет — CT const cos_lat1 = cos(lat1);
149 Объявляет — CT const cos_lat2 = cos(lat2);
150 Объявляет — CT const sin_lat1 = sin(lat1);
151 Объявляет — CT const sin_lat2 = sin(lat2);
156 Объявляет — CT const y = sin_dlon * cos_lat2;
157 Объявляет — CT const x = cos_lat1 * sin_lat2 - sin_lat1 * cos_lat2 * cos_dlon;
158 Записывает в result.azimuth значение atan2(y, x)
161 Если (ReverseAzimuth)
163   Объявляет — CT const y = sin_dlon * cos_lat1;
164   Объявляет — CT const x = sin_lat2 * cos_lat1 * cos_dlon - cos_lat2 * sin_lat1;
165   Записывает в result.reverse_azimuth значение atan2(y, x)
168 Возвращает result
```

<a id="sym-1652931"></a>

## boost::geometry::formula::spherical_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 172 · function

```
ReturnType boost::geometry::formula::spherical_azimuth(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2)
```

AST · строки 172–176

```
175 Возвращает spherical_azimuth<ReturnType, false>(lon1, lat1, lon2, lat2).azimuth
```

<a id="sym-1652932"></a>

## boost::geometry::formula::spherical_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 179 · function

```
T boost::geometry::formula::spherical_azimuth(T const & lon1,T const & lat1,T const & lon2,T const & lat2)
```

AST · строки 179–182

```
181 Возвращает spherical_azimuth<T, false>(lon1, lat1, lon2, lat2).azimuth
```

<a id="sym-1652933"></a>

## boost::geometry::formula::azimuth_side_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 185 · function

```
int boost::geometry::formula::azimuth_side_value(T const & azi_a1_p,T const & azi_a1_a2)
```

AST · строки 185–219

```
187 Объявляет — T const c0 = 0;
188 Объявляет — T const pi = math::pi<T>();
193 Объявляет — T a_diff = azi_a1_p - azi_a1_a2;
195 Вызывает math::detail::normalize_angle_loop<radian>(a_diff)
214 Возвращает math::equals(a_diff, c0) || math::equals(a_diff, pi) || math::equals(a_diff, -pi) ? 0 : a_diff > 0 ? -1 // right : 1
```

<a id="sym-1652934"></a>

## boost::geometry::formula::spherical_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/spherical.hpp, строка 228 · function

```
result_direct<CT> boost::geometry::formula::spherical_direct(CT const & lon1,CT const & lat1,CT const & sig12,CT const & alp1,Sphere const & sphere)
```

AST · строки 228–279

```
234 Объявляет — result_direct<CT> result;
236 Объявляет — CT const sin_alp1 = sin(alp1);
237 Объявляет — CT const sin_lat1 = sin(lat1);
238 Объявляет — CT const cos_alp1 = cos(alp1);
239 Объявляет — CT const cos_lat1 = cos(lat1);
241 Объявляет — CT const norm = math::sqrt(cos_alp1 * cos_alp1 + sin_alp1 * sin_alp1 * sin_lat1 * sin_lat1);
243 Объявляет — CT const alp0 = atan2(sin_alp1 * cos_lat1, norm);
244 Объявляет — CT const sig1 = atan2(sin_lat1, cos_alp1 * cos_lat1);
245 Объявляет — CT const sig2 = sig1 + sig12 / get_radius<0>(sphere);
247 Объявляет — CT const cos_sig2 = cos(sig2);
248 Объявляет — CT const sin_alp0 = sin(alp0);
249 Объявляет — CT const cos_alp0 = cos(alp0);
251 Если (Coordinates)
253   Объявляет — CT const sin_sig2 = sin(sig2);
254   Объявляет — CT const sin_sig1 = sin(sig1);
255   Объявляет — CT const cos_sig1 = cos(sig1);
257   Объявляет — CT const norm2 = math::sqrt(cos_alp0 * cos_alp0 * cos_sig2 * cos_sig2 + sin_alp0 * sin_alp0);
259   Объявляет — CT const lat2 = atan2(cos_alp0 * sin_sig2, norm2);
261   Объявляет — CT const omg1 = atan2(sin_alp0 * sin_sig1, cos_sig1);
262   Объявляет — CT const lon2 = atan2(sin_alp0 * sin_sig2, cos_sig2);
264   Записывает в result.lon2 значение lon1 + lon2 - omg1
265   Записывает в result.lat2 значение lat2
269   Вызывает math::detail::normalize_angle_cond<radian>(result.lon2)
272 Если (ReverseAzimuth)
274   Объявляет — CT const alp2 = atan2(sin_alp0, cos_alp0 * cos_sig2);
275   Записывает в result.reverse_azimuth значение alp2
278 Возвращает result
```

<a id="sym-1652935"></a>

## boost::geometry::formula::thomas_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/thomas_direct.hpp, строка 62 · function

```
result_type boost::geometry::formula::thomas_direct::apply(T const & lo1,T const & la1,Dist const & distance,Azi const & azimuth12,Spheroid const & spheroid)
```

AST с фрагментами · строки 62–219

```
68 Объявляет — result_type result;
70 Объявляет — CT const lon1 = lo1;
71 Объявляет — CT const lat1 = la1;
73 Объявляет — CT const c0 = 0;
74 Объявляет — CT const c1 = 1;
75 Объявляет — CT const c2 = 2;
76 Объявляет — CT const c4 = 4;
78 Объявляет — CT const a = CT(get_radius<0>(spheroid));
79 Объявляет — CT const b = CT(get_radius<2>(spheroid));
80 Объявляет — CT const f = formula::flattening<CT>(spheroid);
81 Объявляет — CT const one_minus_f = c1 - f;
83 Объявляет — CT const pi = math::pi<CT>();
84 Объявляет — CT const pi_half = pi / c2;
86 Вызывает BOOST_GEOMETRY_ASSERT(-pi <= azimuth12 && azimuth12 <= pi)
90 Объявляет — CT azi12_alt = azimuth12;
91 Объявляет — CT lat1_alt = lat1;
92 Объявляет — bool alter_result = vflip_if_south(lat1, azimuth12, lat1_alt, azi12_alt);
94 Объявляет — CT const theta1 = math::equals(lat1_alt, pi_half) ? lat1_alt : math::equals(lat1_alt, -pi_half) ? lat1_alt : atan(one_minus_f * tan(lat1_alt));
97 Объявляет — CT const sin_theta1 = sin(theta1);
98 Объявляет — CT const cos_theta1 = cos(theta1);
100 Объявляет — CT const sin_a12 = sin(azi12_alt);
101 Объявляет — CT const cos_a12 = cos(azi12_alt);
103 Объявляет — CT const M = cos_theta1 * sin_a12;
104 Объявляет — CT const theta0 = acos(M);
105 Объявляет — CT const sin_theta0 = sin(theta0);
107 Объявляет — CT const N = cos_theta1 * cos_a12;
108 Объявляет — CT const C1 = f * M;
109 Объявляет — CT const C2 = f * (c1 - math::sqr(M)) / c4;
110 Объявляет — CT D = 0;
111 Объявляет — CT P = 0;
112 Если (SecondOrder)
114   Записывает в D значение (c1 - C2) * (c1 - C2 - C1 * M)
115   Записывает в P значение C2 * (c1 + C1 * M / c2) / D
117 Иначе
119   Записывает в D значение c1 - c2 * C2 - C1 * M
120   Записывает в P значение C2 / D
130 Объявляет — CT const cos_sigma1 = math::equals(sin_theta0, c0) ? c1 : normalized1_1(sin_theta1 / sin_theta0);
133 Объявляет — CT const sigma1 = acos(cos_sigma1);
134 Объявляет — CT const d = distance / (a * D);
135 Объявляет — CT const u = 2 * (sigma1 - d);
136 Объявляет — CT const cos_d = cos(d);
137 Объявляет — CT const sin_d = sin(d);
138 Объявляет — CT const cos_u = cos(u);
139 Объявляет — CT const sin_u = sin(u);
141 Объявляет — CT const W = c1 - c2 * P * cos_u;
142 Объявляет — CT const V = cos_u * cos_d - sin_u * sin_d;
143 Объявляет — CT const Y = c2 * P * V * W * sin_d;
144 Объявляет — CT X = 0;
145 Объявляет — CT d_sigma = d - Y;
146 Фрагмент с неоднозначным синтаксисом — if
146 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (SecondOrder)
151 Объявляет — CT const sin_d_sigma = sin(d_sigma);
152 Объявляет — CT const cos_d_sigma = cos(d_sigma);
154 Фрагмент с неоднозначным синтаксисом — if
154 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcRevAzimuth)
164 Фрагмент с неоднозначным синтаксисом — if
164 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
200 Фрагмент с неоднозначным синтаксисом — if
200 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
209 Фрагмент с неоднозначным синтаксисом — if
209 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
218 Возвращает result
```

<a id="sym-1652936"></a>

## boost::geometry::formula::thomas_direct::vflip_if_south

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/thomas_direct.hpp, строка 222 · function

```
bool boost::geometry::formula::thomas_direct::vflip_if_south(CT const & lat1,CT const & azi12,CT & lat1_alt,CT & azi12_alt)
```

AST · строки 222–242

```
224 Объявляет — CT const c2 = 2;
225 Объявляет — CT const pi = math::pi<CT>();
226 Объявляет — CT const pi_half = pi / c2;
228 Если (azi12 > pi_half)
230   Записывает в azi12_alt значение pi - azi12
231   Записывает в lat1_alt значение -lat1
232   Возвращает true
234 Иначе
234   Если (azi12 < -pi_half)
236     Записывает в azi12_alt значение -pi - azi12
237     Записывает в lat1_alt значение -lat1
238     Возвращает true
241 Возвращает false
```

<a id="sym-1652937"></a>

## boost::geometry::formula::thomas_direct::vflip_rev_azi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/thomas_direct.hpp, строка 244 · function

```
void boost::geometry::formula::thomas_direct::vflip_rev_azi(CT & rev_azi,CT const & azimuth12)
```

AST · строки 244–261

```
246 Объявляет — CT const c0 = 0;
247 Объявляет — CT const pi = math::pi<CT>();
249 Если (rev_azi == c0)
251   Записывает в rev_azi значение azimuth12 >= 0 ? pi : -pi
253 Иначе
253   Если (rev_azi > c0)
255     Записывает в rev_azi значение pi - rev_azi
257   Иначе
259     Записывает в rev_azi значение -pi - rev_azi
```

<a id="sym-1652938"></a>

## boost::geometry::formula::thomas_direct::normalized1_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/thomas_direct.hpp, строка 263 · function

```
CT boost::geometry::formula::thomas_direct::normalized1_1(CT const & value)
```

AST · строки 263–269

```
265 Объявляет — CT const c1 = 1;
266 Возвращает value > c1 ? c1 : value < -c1 ? -c1 : value
```

<a id="sym-1652939"></a>

## boost::geometry::formula::thomas_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/thomas_inverse.hpp, строка 60 · function

```
result_type boost::geometry::formula::thomas_inverse::apply(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2,Spheroid const & spheroid)
```

AST с фрагментами · строки 60–215

```
66 Объявляет — result_type result;
70 Если ( math::equals(lon1, lon2) && math::equals(lat1, lat2) )
72   Возвращает result
75 Объявляет — CT const c0 = 0;
76 Объявляет — CT const c1 = 1;
77 Объявляет — CT const c2 = 2;
78 Объявляет — CT const c4 = 4;
80 Объявляет — CT const pi_half = math::pi<CT>() / c2;
81 Объявляет — CT const f = formula::flattening<CT>(spheroid);
82 Объявляет — CT const one_minus_f = c1 - f;
89 Объявляет — CT const theta1 = math::equals(lat1, pi_half) ? lat1 : math::equals(lat1, -pi_half) ? lat1 : atan(one_minus_f * tan(lat1));
92 Объявляет — CT const theta2 = math::equals(lat2, pi_half) ? lat2 : math::equals(lat2, -pi_half) ? lat2 : atan(one_minus_f * tan(lat2));
96 Объявляет — CT const theta_m = (theta1 + theta2) / c2;
97 Объявляет — CT const d_theta_m = (theta2 - theta1) / c2;
98 Объявляет — CT const d_lambda = lon2 - lon1;
99 Объявляет — CT const d_lambda_m = d_lambda / c2;
101 Объявляет — CT const sin_theta_m = sin(theta_m);
102 Объявляет — CT const cos_theta_m = cos(theta_m);
103 Объявляет — CT const sin_d_theta_m = sin(d_theta_m);
104 Объявляет — CT const cos_d_theta_m = cos(d_theta_m);
105 Объявляет — CT const sin2_theta_m = math::sqr(sin_theta_m);
106 Объявляет — CT const cos2_theta_m = math::sqr(cos_theta_m);
107 Объявляет — CT const sin2_d_theta_m = math::sqr(sin_d_theta_m);
108 Объявляет — CT const cos2_d_theta_m = math::sqr(cos_d_theta_m);
109 Объявляет — CT const sin_d_lambda_m = sin(d_lambda_m);
110 Объявляет — CT const sin2_d_lambda_m = math::sqr(sin_d_lambda_m);
112 Объявляет — CT const H = cos2_theta_m - sin2_d_theta_m;
113 Объявляет — CT const L = sin2_d_theta_m + H * sin2_d_lambda_m;
114 Объявляет — CT const cos_d = c1 - c2 * L;
115 Объявляет — CT const d = acos(cos_d);
116 Объявляет — CT const sin_d = sin(d);
118 Объявляет — CT const one_minus_L = c1 - L;
120 Если ( math::equals(sin_d, c0) || math::equals(L, c0) || math::equals(one_minus_L, c0) )
124   Возвращает result
127 Объявляет — CT const U = c2 * sin2_theta_m * cos2_d_theta_m / one_minus_L;
128 Объявляет — CT const V = c2 * sin2_d_theta_m * cos2_theta_m / L;
129 Объявляет — CT const X = U + V;
130 Объявляет — CT const Y = U - V;
131 Объявляет — CT const T = d / sin_d;
132 Объявляет — CT const D = c4 * math::sqr(T);
133 Объявляет — CT const E = c2 * cos_d;
134 Объявляет — CT const A = D * E;
135 Объявляет — CT const B = c2 * D;
136 Объявляет — CT const C = T - (A - E) / c2;
138 Объявляет — CT const f_sqr = math::sqr(f);
139 Объявляет — CT const f_sqr_per_64 = f_sqr / CT(64);
141 Фрагмент с неоднозначным синтаксисом — if
141 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableDistance)
156 Фрагмент с неоднозначным синтаксисом — if
156 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcAzimuths)
205 Фрагмент с неоднозначным синтаксисом — if
205 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
214 Возвращает result
```

<a id="sym-1652940"></a>

## boost::geometry::formula::unit_spheroid_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/unit_spheroid.hpp, строка 24 · function

```
ResultType boost::geometry::formula::unit_spheroid_b(Spheroid const & spheroid)
```

AST · строки 24–28

```
26 Возвращает ResultType(get_radius<2>(spheroid)) / ResultType(get_radius<0>(spheroid))
```

<a id="sym-1652941"></a>

## boost::geometry::formula::unit_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/unit_spheroid.hpp, строка 31 · function

```
ResultSpheroid boost::geometry::formula::unit_spheroid(Spheroid const & spheroid)
```

AST · строки 31–36

```
33 Операция — typedef typename radius_type<ResultSpheroid>::type radius_t;
34 Возвращает ResultSpheroid(radius_t(1), unit_spheroid_b<radius_t>(spheroid))
```

<a id="sym-1652942"></a>

## boost::geometry::formula::vertex_latitude_on_sphere::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_latitude.hpp, строка 38 · function

```
CT boost::geometry::formula::vertex_latitude_on_sphere::apply(T1 const & lat1,T2 const & alp1)
```

AST · строки 38–42

```
41 Возвращает std::acos( math::abs(cos(lat1) * sin(alp1)) )
```

<a id="sym-1652943"></a>

## boost::geometry::formula::vertex_latitude_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_latitude.hpp, строка 76 · function

```
CT boost::geometry::formula::vertex_latitude_on_spheroid::apply(T1 const & lat1,T2 const & alp1,Spheroid const & spheroid)
```

AST · строки 76–92

```
80 Объявляет — CT const f = formula::flattening<CT>(spheroid);
82 Объявляет — CT const one_minus_f = (CT(1) - f);
85 Объявляет — CT const bet1 = atan( one_minus_f * tan(lat1) );
88 Объявляет — CT const betv = vertex_latitude_on_sphere<CT>::apply(bet1, alp1);
91 Возвращает atan( tan(betv) / one_minus_f )
```

<a id="sym-1652944"></a>

## boost::geometry::formula::vertex_longitude_on_sphere::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 40 · function

```
CT boost::geometry::formula::vertex_longitude_on_sphere::apply(T const & lat1,T const & lat2,T const & lat3,T const & sin_l12,T const & cos_l12)
```

AST · строки 40–52

```
47 Объявляет — CT const A = sin(lat1) * cos(lat2) * cos(lat3) * sin_l12;
48 Объявляет — CT const B = sin(lat1) * cos(lat2) * cos(lat3) * cos_l12 - cos(lat1) * sin(lat2) * cos(lat3);
50 Объявляет — CT lon = atan2(B, A);
51 Возвращает lon + math::pi<CT>()
```

<a id="sym-1652945"></a>

## boost::geometry::formula::vertex_longitude_on_spheroid::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 59 · function

```
void boost::geometry::formula::vertex_longitude_on_spheroid::normalize(T & x,T & y)
```

AST · строки 59–64

```
61 Объявляет — T h = boost::math::hypot(x, y);
62 Обновляет x операцией /= с h
63 Обновляет y операцией /= с h
```

<a id="sym-1652946"></a>

## boost::geometry::formula::vertex_longitude_on_spheroid::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 69 · function

```
CT boost::geometry::formula::vertex_longitude_on_spheroid::apply(T const & lat1,T const & lat2,T const & lat3,T & alp1,Spheroid const & spheroid)
```

AST · строки 69–219

```
79 Объявляет — CT const c0 = 0;
80 Объявляет — CT const c2 = 2;
81 Объявляет — CT const half_pi = math::pi<CT>() / c2;
82 Если (math::equals(lat1, half_pi) || math::equals(lat2, half_pi) || math::equals(lat1, -half_pi) || math::equals(lat2, -half_pi))
88   Возвращает c0
92 Объявляет — CT const f = flattening<CT>(spheroid);
93 Объявляет — CT const pi = math::pi<CT>();
94 Объявляет — CT const c1 = 1;
95 Объявляет — CT const cminus1 = -1;
99 Объявляет — CT const one_minus_f = c1 - f;
100 Объявляет — CT const bet1 = atan(one_minus_f * tan(lat1));
101 Объявляет — CT const bet2 = atan(one_minus_f * tan(lat2));
102 Объявляет — CT const bet3 = atan(one_minus_f * tan(lat3));
104 Объявляет — CT cos_bet1 = cos(bet1);
105 Объявляет — CT cos_bet2 = cos(bet2);
106 Объявляет — CT const sin_bet1 = sin(bet1);
107 Объявляет — CT const sin_bet2 = sin(bet2);
108 Объявляет — CT const sin_bet3 = sin(bet3);
110 Объявляет — CT omg12 = 0;
112 Если (bet1 < c0)
114   Обновляет cos_bet1 операцией *= с cminus1
115   Обновляет omg12 операцией += с pi
117 Если (bet2 < c0)
119   Обновляет cos_bet2 операцией *= с cminus1
120   Обновляет omg12 операцией += с pi
123 Объявляет — CT const sin_alp1 = sin(alp1);
124 Объявляет — CT const cos_alp1 = math::sqrt(c1 - math::sqr(sin_alp1));
126 Объявляет — CT const norm = math::sqrt(math::sqr(cos_alp1) + math::sqr(sin_alp1 * sin_bet1));
127 Объявляет — CT const sin_alp0 = sin(atan2(sin_alp1 * cos_bet1, norm));
129 Вызывает BOOST_ASSERT(cos_bet2 != c0)
130 Объявляет — CT const sin_alp2 = sin_alp1 * cos_bet1 / cos_bet2;
132 Объявляет — CT const cos_alp0 = math::sqrt(c1 - math::sqr(sin_alp0));
133 Объявляет — CT const cos_alp2 = math::sqrt(c1 - math::sqr(sin_alp2));
135 Объявляет — CT const sig1 = atan2(sin_bet1, cos_alp1 * cos_bet1);
136 Объявляет — CT const sig2 = atan2(sin_bet2, -cos_alp2 * cos_bet2);
138 Объявляет — CT const cos_sig1 = cos(sig1);
139 Объявляет — CT const sin_sig1 = math::sqrt(c1 - math::sqr(cos_sig1));
141 Объявляет — CT const cos_sig2 = cos(sig2);
142 Объявляет — CT const sin_sig2 = math::sqrt(c1 - math::sqr(cos_sig2));
144 Объявляет — CT const omg1 = atan2(sin_alp0 * sin_sig1, cos_sig1);
145 Объявляет — CT const omg2 = atan2(sin_alp0 * sin_sig2, cos_sig2);
147 Обновляет omg12 операцией += с omg1 - omg2
149 Объявляет — CT const sin_omg12 = sin(omg12);
150 Объявляет — CT const cos_omg12 = cos(omg12);
152 Объявляет — CT omg13 = geometry::formula::vertex_longitude_on_sphere<CT> ::apply(bet1, bet2, bet3, sin_omg12, cos_omg12);
155 Если (lat1 * lat2 < c0)
157   Если ((lat2 - lat1) * lat3 > c0)
159     Записывает в omg13 значение pi - omg13
165 Объявляет — CT const e2 = f * (c2 - f);
166 Объявляет — CT const ep = math::sqrt(e2 / (c1 - e2));
167 Объявляет — CT const k2 = math::sqr(ep * cos_alp0);
168 Объявляет — CT const sqrt_k2_plus_one = math::sqrt(c1 + k2);
169 Объявляет — CT const eps = (sqrt_k2_plus_one - c1) / (sqrt_k2_plus_one + c1);
170 Объявляет — CT const eps2 = eps * eps;
171 Объявляет — CT const n = f / (c2 - f);
174 Объявляет — CT sig3;
175 Если (sin_bet3 > c0)
177   Записывает в sig3 значение half_pi
178 Иначе
179   Записывает в sig3 значение -half_pi
181 Объявляет — CT const cos_sig3 = 0;
182 Объявляет — CT const sin_sig3 = 1;
184 Объявляет — CT sig13 = sig3 - sig1;
185 Если (sig13 > pi)
187   Обновляет sig13 операцией -= с 2 * pi
191 Объявляет — CT const c1over2 = 0.5;
192 Объявляет — CT const c1over4 = 0.25;
193 Объявляет — CT const c1over8 = 0.125;
194 Объявляет — CT const c1over16 = 0.0625;
195 Объявляет — CT const c4 = 4;
196 Объявляет — CT const c8 = 8;
198 Объявляет — CT const A3 = 1 - (c1over2 - c1over2 * n) * eps - c1over4 * eps2;
199 Объявляет — CT const C31 = (c1over4 - c1over4 * n) * eps + c1over8 * eps2;
200 Объявляет — CT const C32 = c1over16 * eps2;
202 Объявляет — CT const sin2_sig3 = c2 * cos_sig3 * sin_sig3;
203 Объявляет — CT const sin4_sig3 = sin_sig3 * (-c4 * cos_sig3 + c8 * cos_sig3 * cos_sig3 * cos_sig3);
205 Объявляет — CT const sin2_sig1 = c2 * cos_sig1 * sin_sig1;
206 Объявляет — CT const sin4_sig1 = sin_sig1 * (-c4 * cos_sig1 + c8 * cos_sig1 * cos_sig1 * cos_sig1);
208 Объявляет — CT const I3 = A3 * (sig13 + C31 * (sin2_sig3 - sin2_sig1) + C32 * (sin4_sig3 - sin4_sig1));
212 Объявляет — CT const sign = bet3 >= c0 ? c1 : cminus1;
216 Объявляет — CT const dlon_max = omg13 - sign * f * sin_alp0 * I3;
218 Возвращает dlon_max
```

<a id="sym-1652947"></a>

## boost::geometry::formula::compute_vertex_lon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 236 · function

```
CT boost::geometry::formula::compute_vertex_lon::apply(CT const & lat1,CT const & lat2,CT const & vertex_lat,CT const & sin_l12,CT const & cos_l12,CT,Strategy)
```

AST · строки 236–250

```
244 Возвращает vertex_longitude_on_sphere<CT> ::apply(lat1, lat2, vertex_lat, sin_l12, cos_l12)
```

<a id="sym-1652948"></a>

## boost::geometry::formula::compute_vertex_lon::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 257 · function

```
CT boost::geometry::formula::compute_vertex_lon::apply(CT const & lat1,CT const & lat2,CT const & vertex_lat,CT,CT,CT & alp1,Strategy const & azimuth_strategy)
```

AST · строки 257–271

```
265 Возвращает vertex_longitude_on_spheroid<CT> ::apply(lat1, lat2, vertex_lat, alp1, azimuth_strategy.model())
```

<a id="sym-1652949"></a>

## boost::geometry::formula::vertex_longitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 282 · function

```
CT boost::geometry::formula::vertex_longitude::apply(CT & lon1,CT & lat1,CT & lon2,CT & lat2,CT const & vertex_lat,CT & alp1,Strategy const & azimuth_strategy)
```

AST · строки 282–330

```
290 Объявляет — CT const c0 = 0;
291 Объявляет — CT pi = math::pi<CT>();
294 Если (math::equals(vertex_lat, lat1))
296   Возвращает lon1
298 Если (math::equals(vertex_lat, lat2))
300   Возвращает lon2
304 Если (math::equals(lon1, lon2))
306   Возвращает (std::max)(lat1, lat2)
308 Вызывает BOOST_ASSERT(lon1 < lon2)
310 Объявляет — CT dlon = compute_vertex_lon<CT, CS_Tag>::apply(lat1, lat2, vertex_lat, sin(lon1 - lon2), cos(lon1 - lon2), alp1, azimuth_strategy);
317 Объявляет — CT vertex_lon = std::fmod(lon1 + dlon, 2 * pi);
319 Если (vertex_lat < c0)
321   Обновляет vertex_lon операцией -= с pi
324 Если (std::abs(lon1 - lon2) > pi)
326   Обновляет vertex_lon операцией -= с pi
329 Возвращает vertex_lon
```

<a id="sym-1652950"></a>

## boost::geometry::formula::vertex_longitude::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vertex_longitude.hpp, строка 338 · function

```
CT boost::geometry::formula::vertex_longitude::apply(CT &,CT &,CT & lon2,CT &,CT const &,CT &,Strategy const &)
```

AST · строки 338–347

```
346 Возвращает lon2
```

<a id="sym-1652951"></a>

## boost::geometry::formula::vincenty_direct::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vincenty_direct.hpp, строка 67 · function

```
result_type boost::geometry::formula::vincenty_direct::apply(T const & lo1,T const & la1,Dist const & distance,Azi const & azimuth12,Spheroid const & spheroid)
```

AST с фрагментами · строки 67–179

```
73 Объявляет — result_type result;
75 Объявляет — CT const lon1 = lo1;
76 Объявляет — CT const lat1 = la1;
78 Объявляет — CT const radius_a = CT(get_radius<0>(spheroid));
79 Объявляет — CT const radius_b = CT(get_radius<2>(spheroid));
80 Объявляет — CT const flattening = formula::flattening<CT>(spheroid);
82 Объявляет — CT const sin_azimuth12 = sin(azimuth12);
83 Объявляет — CT const cos_azimuth12 = cos(azimuth12);
86 Объявляет — CT const one_min_f = CT(1) - flattening;
87 Объявляет — CT const tan_U1 = one_min_f * tan(lat1);
88 Объявляет — CT const sigma1 = atan2(tan_U1, cos_azimuth12);
91 Объявляет — CT const U1 = atan(tan_U1);
92 Объявляет — CT const sin_U1 = sin(U1);
93 Объявляет — CT const cos_U1 = cos(U1);
95 Объявляет — CT const sin_alpha = cos_U1 * sin_azimuth12;
96 Объявляет — CT const sin_alpha_sqr = math::sqr(sin_alpha);
97 Объявляет — CT const cos_alpha_sqr = CT(1) - sin_alpha_sqr;
99 Объявляет — CT const b_sqr = radius_b * radius_b;
100 Объявляет — CT const u_sqr = cos_alpha_sqr * (radius_a * radius_a - b_sqr) / b_sqr;
101 Объявляет — CT const A = CT(1) + (u_sqr/CT(16384)) * (CT(4096) + u_sqr*(CT(-768) + u_sqr*(CT(320) - u_sqr*CT(175))));
102 Объявляет — CT const B = (u_sqr/CT(1024))*(CT(256) + u_sqr*(CT(-128) + u_sqr*(CT(74) - u_sqr*CT(47))));
104 Объявляет — CT s_div_bA = distance / (radius_b * A);
105 Объявляет — CT sigma = s_div_bA;
107 Объявляет — CT previous_sigma;
108 Объявляет — CT sin_sigma;
109 Объявляет — CT cos_sigma;
110 Объявляет — CT cos_2sigma_m;
111 Объявляет — CT cos_2sigma_m_sqr;
113 Объявляет — int counter = 0;
115 Тело цикла — do
117   Записывает в previous_sigma значение sigma
119   Объявляет — CT const two_sigma_m = CT(2) * sigma1 + sigma;
121   Записывает в sin_sigma значение sin(sigma)
122   Записывает в cos_sigma значение cos(sigma)
123   Объявляет — CT const sin_sigma_sqr = math::sqr(sin_sigma);
124   Записывает в cos_2sigma_m значение cos(two_sigma_m)
125   Записывает в cos_2sigma_m_sqr значение math::sqr(cos_2sigma_m)
127   Объявляет — CT const delta_sigma = B * sin_sigma * (cos_2sigma_m + (B/CT(4)) * ( cos_sigma * (CT(-1) + CT(2)*cos_2sigma_m_sqr) - (B/CT(6) * cos_2sigma_m * (CT(-3)+CT(4)*sin_sigma_sqr) * (CT(-3)+CT(4)*cos_2sigma_m_sqr)) ));
131   Записывает в sigma значение s_div_bA + delta_sigma
133   Операция — ++counter
115 Условие продолжения — ( geometry::math::abs(previous_sigma - sigma) > CT(1e-12) //&& geometry::math::abs(sigma) < pi && counter < BOOST_GEOMETRY_DETAIL_VINCENTY_MAX_STEPS )
139 Фрагмент с неоднозначным синтаксисом — if
139 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
154 Фрагмент с неоднозначным синтаксисом — if
154 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcRevAzimuth)
160 Фрагмент с неоднозначным синтаксисом — if
160 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
169 Фрагмент с неоднозначным синтаксисом — if
169 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcCoordinates)
178 Возвращает result
```

<a id="sym-1652952"></a>

## boost::geometry::formula::vincenty_inverse::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/formulas/vincenty_inverse.hpp, строка 68 · function

```
result_type boost::geometry::formula::vincenty_inverse::apply(T1 const & lon1,T1 const & lat1,T2 const & lon2,T2 const & lat2,Spheroid const & spheroid)
```

AST с фрагментами · строки 68–213

```
74 Объявляет — result_type result;
76 Если (math::equals(lat1, lat2) && math::equals(lon1, lon2))
78   Возвращает result
81 Объявляет — CT const c0 = 0;
82 Объявляет — CT const c1 = 1;
83 Объявляет — CT const c2 = 2;
84 Объявляет — CT const c3 = 3;
85 Объявляет — CT const c4 = 4;
86 Объявляет — CT const c16 = 16;
87 Объявляет — CT const c_e_12 = CT(1e-12);
89 Объявляет — CT const pi = geometry::math::pi<CT>();
90 Объявляет — CT const two_pi = c2 * pi;
93 Объявляет — CT L = lon2 - lon1;
94 Объявляет — CT lambda = L;
96 Если (L < -pi)
96   Обновляет L операцией += с two_pi
97 Если (L > pi)
97   Обновляет L операцией -= с two_pi
99 Объявляет — CT const radius_a = CT(get_radius<0>(spheroid));
100 Объявляет — CT const radius_b = CT(get_radius<2>(spheroid));
101 Объявляет — CT const f = flattening<CT>(spheroid);
104 Объявляет — CT const one_min_f = c1 - f;
105 Объявляет — CT const tan_U1 = one_min_f * tan(lat1);
106 Объявляет — CT const tan_U2 = one_min_f * tan(lat2);
109 Объявляет — CT const temp_den_U1 = math::sqrt(c1 + math::sqr(tan_U1));
110 Объявляет — CT const temp_den_U2 = math::sqrt(c1 + math::sqr(tan_U2));
112 Объявляет — CT const cos_U1 = c1 / temp_den_U1;
113 Объявляет — CT const cos_U2 = c1 / temp_den_U2;
116 Объявляет — CT const sin_U1 = tan_U1 * cos_U1;
117 Объявляет — CT const sin_U2 = tan_U2 * cos_U2;
127 Объявляет — CT previous_lambda;
128 Объявляет — CT sin_lambda;
129 Объявляет — CT cos_lambda;
130 Объявляет — CT sin_sigma;
131 Объявляет — CT sin_alpha;
132 Объявляет — CT cos2_alpha;
133 Объявляет — CT cos_2sigma_m;
134 Объявляет — CT cos2_2sigma_m;
135 Объявляет — CT sigma;
137 Объявляет — int counter = 0;
139 Тело цикла — do
141   Записывает в previous_lambda значение lambda
142   Записывает в sin_lambda значение sin(lambda)
143   Записывает в cos_lambda значение cos(lambda)
144   Записывает в sin_sigma значение math::sqrt(math::sqr(cos_U2 * sin_lambda) + math::sqr(cos_U1 * sin_U2 - sin_U1 * cos_U2 * cos_lambda))
145   Объявляет — CT cos_sigma = sin_U1 * sin_U2 + cos_U1 * cos_U2 * cos_lambda;
146   Записывает в sin_alpha значение cos_U1 * cos_U2 * sin_lambda / sin_sigma
147   Записывает в cos2_alpha значение c1 - math::sqr(sin_alpha)
148   Записывает в cos_2sigma_m значение math::equals(cos2_alpha, c0) ? c0 : cos_sigma - c2 * sin_U1 * sin_U2 / cos2_alpha
149   Записывает в cos2_2sigma_m значение math::sqr(cos_2sigma_m)
151   Объявляет — CT C = f/c16 * cos2_alpha * (c4 + f * (c4 - c3 * cos2_alpha));
152   Записывает в sigma значение atan2(sin_sigma, cos_sigma)
153   Записывает в lambda значение L + (c1 - C) * f * sin_alpha * (sigma + C * sin_sigma * (cos_2sigma_m + C * cos_sigma * (-c1 + c2 * cos2_2sigma_m)))
156   Операция — ++counter
139 Условие продолжения — ( geometry::math::abs(previous_lambda - lambda) > c_e_12 && geometry::math::abs(lambda) < pi && counter < BOOST_GEOMETRY_DETAIL_VINCENTY_MAX_STEPS )
162 Фрагмент с неоднозначным синтаксисом — if
162 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (EnableDistance)
190 Фрагмент с неоднозначным синтаксисом — if
190 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcAzimuths)
203 Фрагмент с неоднозначным синтаксисом — if
203 Вложенное определение — BOOST_GEOMETRY_CONSTEXPR (CalcQuantities)
212 Возвращает result
```

<a id="sym-1652953"></a>

## boost::geometry::detail::boost_any_cast_policy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_any.hpp, строка 36 · function

```
T * boost::geometry::detail::boost_any_cast_policy::apply(Any * any_ptr)
```

AST · строки 36–39

```
38 Возвращает boost::any_cast<T>(any_ptr)
```

<a id="sym-1652954"></a>

## boost::geometry::traits::visit::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_any.hpp, строка 58 · function

```
void boost::geometry::traits::visit::apply(Function && function,Any && any)
```

AST · строки 58–65

```
60 Операция — using types_t = typename geometry_types<util::remove_cref_t<Any>>::type;
61 Вызывает geometry::detail::visit_any < geometry::detail::boost_any_cast_policy, types_t >::template apply<0>(std::forward<Function>(function), std::forward<Any>(any))
```

<a id="sym-1652955"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_array.hpp, строка 94 · function

```
CoordinateType boost::geometry::traits::access::get(boost::array<CoordinateType,DimensionCount> const & a)
```

Возвращает результат индексирования a значением Dimension. Проверка допустимости индекса внутри оператора [] зависит от типа a.

AST · строки 94–97

```
96 Возвращает a[Dimension]
```

<a id="sym-1652956"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_array.hpp, строка 99 · function

```
void boost::geometry::traits::access::set(boost::array<CoordinateType,DimensionCount> & a,CoordinateType const & value)
```

AST · строки 99–103

```
102 Записывает в a[Dimension] значение value
```

<a id="sym-1652957"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_fusion.hpp, строка 145 · function

```
ctype boost::geometry::traits::access::get(Sequence const & point)
```

AST · строки 145–148

```
147 Возвращает boost::fusion::at_c<Dimension>(point)
```

<a id="sym-1652958"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_fusion.hpp, строка 151 · function

```
void boost::geometry::traits::access::set(Sequence & point,CoordinateType const & value)
```

AST · строки 151–154

```
153 Записывает в boost::fusion::at_c<Dimension>(point) значение value
```

<a id="sym-1652959"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 59 · function

```
CoordinateType boost::geometry::traits::indexed_access::get(box_type const & b)
```

Возвращает результат boost::polygon::xl с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает boost::polygon::xl(b)
```

<a id="sym-1652960"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 64 · function

```
void boost::geometry::traits::indexed_access::set(box_type & b,CoordinateType const & value)
```

Передаёт управление boost::polygon::xl с аргументами b, value. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает boost::polygon::xl(b, value)
```

<a id="sym-1652961"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 80 · function

```
CoordinateType boost::geometry::traits::indexed_access::get(box_type const & b)
```

Возвращает результат boost::polygon::yl с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает boost::polygon::yl(b)
```

<a id="sym-1652962"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 85 · function

```
void boost::geometry::traits::indexed_access::set(box_type & b,CoordinateType const & value)
```

Передаёт управление boost::polygon::yl с аргументами b, value. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает boost::polygon::yl(b, value)
```

<a id="sym-1652963"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 101 · function

```
CoordinateType boost::geometry::traits::indexed_access::get(box_type const & b)
```

Возвращает результат boost::polygon::xh с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает boost::polygon::xh(b)
```

<a id="sym-1652964"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 106 · function

```
void boost::geometry::traits::indexed_access::set(box_type & b,CoordinateType const & value)
```

Передаёт управление boost::polygon::xh с аргументами b, value. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает boost::polygon::xh(b, value)
```

<a id="sym-1652965"></a>

## boost::geometry::traits::indexed_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 122 · function

```
CoordinateType boost::geometry::traits::indexed_access::get(box_type const & b)
```

Возвращает результат boost::polygon::yh с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает boost::polygon::yh(b)
```

<a id="sym-1652966"></a>

## boost::geometry::traits::indexed_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/box.hpp, строка 127 · function

```
void boost::geometry::traits::indexed_access::set(box_type & b,CoordinateType const & value)
```

Передаёт управление boost::polygon::yh с аргументами b, value. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает boost::polygon::yh(b, value)
```

<a id="sym-1652967"></a>

## boost::geometry::adapt::bp::hole_iterator::hole_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 44 · function

```
boost::geometry::adapt::bp::hole_iterator::hole_iterator(Polygon & polygon,ith_type const it)
```

AST · строки 44–48

```
45 Инициализирует — : m_polygon(polygon) , m_base(it)
47 Пустое тело функции.
```

<a id="sym-1652968"></a>

## boost::geometry::adapt::bp::hole_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 55 · function

```
RingProxy boost::geometry::adapt::bp::hole_iterator::dereference() const
```

Возвращает результат RingProxy с аргументами m_polygon, this->m_base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает RingProxy(m_polygon, this->m_base)
```

<a id="sym-1652969"></a>

## boost::geometry::adapt::bp::hole_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 60 · function

```
void boost::geometry::adapt::bp::hole_iterator::increment()
```

AST · строки 60–60

```
60 Операция — ++m_base
```

<a id="sym-1652970"></a>

## boost::geometry::adapt::bp::hole_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 61 · function

```
void boost::geometry::adapt::bp::hole_iterator::decrement()
```

AST · строки 61–61

```
61 Операция — --m_base
```

<a id="sym-1652971"></a>

## boost::geometry::adapt::bp::hole_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 62 · function

```
void boost::geometry::adapt::bp::hole_iterator::advance(difference_type n)
```

AST · строки 62–68

```
64 Цикл — for (int i = 0; i < n; i++)
66   Операция — ++m_base
```

<a id="sym-1652972"></a>

## boost::geometry::adapt::bp::hole_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/hole_iterator.hpp, строка 70 · function

```
bool boost::geometry::adapt::bp::hole_iterator::equal(hole_iterator<Polygon,RingProxy> const & other) const
```

Результат определяет оператор == для левого операнда this->m_base и правого операнда other.m_base.

AST · строки 70–73

```
72 Возвращает this->m_base == other.m_base
```

<a id="sym-1652973"></a>

## boost::geometry::adapt::bp::holes_proxy::holes_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 56 · function

```
boost::geometry::adapt::bp::holes_proxy::holes_proxy(Polygon & p)
```

AST · строки 56–58

```
57 Инициализирует — : polygon(p)
58 Пустое тело функции.
```

<a id="sym-1652974"></a>

## boost::geometry::adapt::bp::holes_proxy::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 60 · function

```
void boost::geometry::adapt::bp::holes_proxy::clear()
```

AST · строки 60–69

```
62 Объявляет — Polygon empty;
64 Вызывает polygon.set_holes ( boost::polygon::begin_holes(empty), boost::polygon::end_holes(empty) )
```

<a id="sym-1652975"></a>

## boost::geometry::adapt::bp::holes_proxy::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 71 · function

```
void boost::geometry::adapt::bp::holes_proxy::resize(std::size_t new_size)
```

AST · строки 71–80

```
73 Объявляет — std::vector<boost::polygon::polygon_data<coordinate_type> > temporary_copy ( boost::polygon::begin_holes(polygon), boost::polygon::end_holes(polygon) );
78 Вызывает temporary_copy.resize(new_size)
79 Вызывает polygon.set_holes(temporary_copy.begin(), temporary_copy.end())
```

<a id="sym-1652976"></a>

## boost::geometry::adapt::bp::holes_proxy::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 83 · function

```
void boost::geometry::adapt::bp::holes_proxy::push_back(Ring const & ring)
```

AST · строки 83–94

```
85 Объявляет — std::vector<boost::polygon::polygon_data<coordinate_type> > temporary_copy ( boost::polygon::begin_holes(polygon), boost::polygon::end_holes(polygon) );
90 Объявляет — boost::polygon::polygon_data<coordinate_type> added;
91 Вызывает boost::polygon::set_points(added, ring.begin(), ring.end())
92 Вызывает temporary_copy.push_back(added)
93 Вызывает polygon.set_holes(temporary_copy.begin(), temporary_copy.end())
```

<a id="sym-1652977"></a>

## boost::geometry::adapt::bp::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 106 · function

```
boost::geometry::adapt::bp::holes_proxy<Polygon const>::iterator_type boost::geometry::adapt::bp::range_begin(boost::geometry::adapt::bp::holes_proxy<Polygon const> const & proxy)
```

AST · строки 106–111

```
108 Объявляет — typename boost::geometry::adapt::bp::holes_proxy<Polygon const>::iterator_type begin(proxy.polygon, boost::polygon::begin_holes(proxy.polygon));
110 Возвращает begin
```

<a id="sym-1652978"></a>

## boost::geometry::adapt::bp::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 115 · function

```
boost::geometry::adapt::bp::holes_proxy<Polygon const>::iterator_type boost::geometry::adapt::bp::range_end(boost::geometry::adapt::bp::holes_proxy<Polygon const> const & proxy)
```

AST · строки 115–120

```
117 Объявляет — typename boost::geometry::adapt::bp::holes_proxy<Polygon const>::iterator_type end(proxy.polygon, boost::polygon::end_holes(proxy.polygon));
119 Возвращает end
```

<a id="sym-1652979"></a>

## boost::geometry::adapt::bp::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 125 · function

```
boost::geometry::adapt::bp::holes_proxy<Polygon>::iterator_type boost::geometry::adapt::bp::range_begin(boost::geometry::adapt::bp::holes_proxy<Polygon> & proxy)
```

AST · строки 125–130

```
127 Объявляет — typename boost::geometry::adapt::bp::holes_proxy<Polygon>::iterator_type begin(proxy.polygon, boost::polygon::begin_holes(proxy.polygon));
129 Возвращает begin
```

<a id="sym-1652980"></a>

## boost::geometry::adapt::bp::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 134 · function

```
boost::geometry::adapt::bp::holes_proxy<Polygon>::iterator_type boost::geometry::adapt::bp::range_end(boost::geometry::adapt::bp::holes_proxy<Polygon> & proxy)
```

AST · строки 134–139

```
136 Объявляет — typename boost::geometry::adapt::bp::holes_proxy<Polygon>::iterator_type end(proxy.polygon, boost::polygon::end_holes(proxy.polygon));
138 Возвращает end
```

<a id="sym-1652981"></a>

## boost::geometry::traits::clear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 157 · function

```
void boost::geometry::traits::clear::apply(adapt::bp::holes_proxy<Polygon> proxy)
```

Передаёт управление proxy.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает proxy.clear()
```

<a id="sym-1652982"></a>

## boost::geometry::traits::resize::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 166 · function

```
void boost::geometry::traits::resize::apply(adapt::bp::holes_proxy<Polygon> proxy,std::size_t new_size)
```

Передаёт управление proxy.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает proxy.resize(new_size)
```

<a id="sym-1652983"></a>

## boost::geometry::traits::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/holes_proxy.hpp, строка 176 · function

```
void boost::geometry::traits::push_back::apply(adapt::bp::holes_proxy<Polygon> proxy,Ring const & ring)
```

Передаёт управление proxy.push_back с аргументами ring. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает proxy.push_back(ring)
```

<a id="sym-1652984"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/point.hpp, строка 72 · function

```
CoordinateType boost::geometry::traits::access::get(point_type const & p)
```

Возвращает результат p.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает p.x()
```

<a id="sym-1652985"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/point.hpp, строка 77 · function

```
void boost::geometry::traits::access::set(point_type & p,CoordinateType const & value)
```

Передаёт управление p.x с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает p.x(value)
```

<a id="sym-1652986"></a>

## boost::geometry::traits::access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/point.hpp, строка 89 · function

```
CoordinateType boost::geometry::traits::access::get(point_type const & p)
```

Возвращает результат p.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает p.y()
```

<a id="sym-1652987"></a>

## boost::geometry::traits::access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/point.hpp, строка 94 · function

```
void boost::geometry::traits::access::set(point_type & p,CoordinateType const & value)
```

Передаёт управление p.y с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает p.y(value)
```

<a id="sym-1652988"></a>

## boost::geometry::traits::exterior_ring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/polygon.hpp, строка 73 · function

```
proxy boost::geometry::traits::exterior_ring::get(polygon_type & p)
```

Возвращает результат proxy с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает proxy(p)
```

<a id="sym-1652989"></a>

## boost::geometry::traits::exterior_ring::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/polygon.hpp, строка 78 · function

```
const_proxy boost::geometry::traits::exterior_ring::get(polygon_type const & p)
```

Возвращает результат const_proxy с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает const_proxy(p)
```

<a id="sym-1652990"></a>

## boost::geometry::traits::interior_rings::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/polygon.hpp, строка 91 · function

```
proxy boost::geometry::traits::interior_rings::get(polygon_type & p)
```

Возвращает результат proxy с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает proxy(p)
```

<a id="sym-1652991"></a>

## boost::geometry::traits::interior_rings::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/polygon.hpp, строка 96 · function

```
const_proxy boost::geometry::traits::interior_rings::get(polygon_type const & p)
```

Возвращает результат const_proxy с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает const_proxy(p)
```

<a id="sym-1652992"></a>

## boost::geometry::traits::clear::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 43 · function

```
void boost::geometry::traits::clear::apply(boost::polygon::polygon_data<CoordinateType> & data)
```

AST · строки 43–48

```
47 Вызывает boost::polygon::assign(data, boost::polygon::polygon_data<CoordinateType>())
```

<a id="sym-1652993"></a>

## boost::geometry::traits::push_back::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 56 · function

```
void boost::geometry::traits::push_back::apply(boost::polygon::polygon_data<CoordinateType> & data,point_type const & point)
```

AST · строки 56–69

```
62 Объявляет — std::vector<point_type> temporary_vector ( boost::polygon::begin_points(data), boost::polygon::end_points(data) );
67 Вызывает temporary_vector.push_back(point)
68 Вызывает data.set(temporary_vector.begin(), temporary_vector.end())
```

<a id="sym-1652994"></a>

## boost::geometry::traits::resize::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 77 · function

```
void boost::geometry::traits::resize::apply(boost::polygon::polygon_data<CoordinateType> & data,std::size_t new_size)
```

AST · строки 77–90

```
83 Объявляет — std::vector<point_type> temporary_vector ( boost::polygon::begin_points(data), boost::polygon::end_points(data) );
88 Вызывает temporary_vector.resize(new_size)
89 Вызывает data.set(temporary_vector.begin(), temporary_vector.end())
```

<a id="sym-1652995"></a>

## boost::polygon::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 139 · function

```
polygon_traits<polygon_data<CoordinateType>>::iterator_type boost::polygon::range_begin(polygon_data<CoordinateType> & polygon)
```

Возвращает результат polygon.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает polygon.begin()
```

<a id="sym-1652996"></a>

## boost::polygon::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 148 · function

```
polygon_traits<polygon_data<CoordinateType>>::iterator_type boost::polygon::range_begin(polygon_data<CoordinateType> const & polygon)
```

Возвращает результат polygon.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает polygon.begin()
```

<a id="sym-1652997"></a>

## boost::polygon::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 157 · function

```
polygon_traits<polygon_data<CoordinateType>>::iterator_type boost::polygon::range_end(polygon_data<CoordinateType> & polygon)
```

Возвращает результат polygon.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает polygon.end()
```

<a id="sym-1652998"></a>

## boost::polygon::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 166 · function

```
polygon_traits<polygon_data<CoordinateType>>::iterator_type boost::polygon::range_end(polygon_data<CoordinateType> const & polygon)
```

Возвращает результат polygon.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает polygon.end()
```

<a id="sym-1652999"></a>

## boost::polygon::range_calculate_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring.hpp, строка 172 · function

```
std::size_t boost::polygon::range_calculate_size(polygon_data<CoordinateType> const & polygon)
```

Возвращает результат polygon.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает polygon.size()
```

<a id="sym-1653000"></a>

## boost::geometry::adapt::bp::detail::modify::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/geometries/adapted/boost_polygon/ring_proxy.hpp, строка 45 · function

```
void boost::geometry::adapt::bp::detail::modify::push_back(Ring & ring,Point const & point)
```

AST · строки 45–57

```
50 Объявляет — std::vector<Point> temporary_vector ( boost::polygon::begin_points(ring), boost::polygon::end_points(ring) );
55 Вызывает temporary_vector.push_back(point)
56 Вызывает boost::polygon::set_points(ring, temporary_vector.begin(), temporary_vector.end())
```

