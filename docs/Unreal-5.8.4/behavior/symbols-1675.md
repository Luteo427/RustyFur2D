# Записи 1674001–1675000

[По модулям](README.md) · [Предыдущий том](symbols-1674.md) · [Следующий том](symbols-1676.md)

<a id="sym-1674001"></a>

## boost::intrusive::bstree_algorithms::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 674 · function

```
std::size_t boost::intrusive::bstree_algorithms::size(const_node_ptr header)
```

AST · строки 674–681

```
676 Объявляет — node_ptr beg(begin_node(header));
677 Объявляет — node_ptr end(end_node(header));
678 Объявляет — std::size_t i = 0;
679 Цикл — for(;beg != end; beg = base_type::next_node(beg))
679   Операция — ++i
680 Возвращает i
```

<a id="sym-1674002"></a>

## boost::intrusive::bstree_algorithms::swap_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 692 · function

```
void boost::intrusive::bstree_algorithms::swap_tree(node_ptr header1,node_ptr header2)
```

AST · строки 692–730

```
694 Если (header1 == header2)
695   Завершает вызов без значения
697 Объявляет — node_ptr tmp;
700 Записывает в tmp значение NodeTraits::get_parent(header1)
701 Вызывает NodeTraits::set_parent(header1, NodeTraits::get_parent(header2))
702 Вызывает NodeTraits::set_parent(header2, tmp)
704 Записывает в tmp значение NodeTraits::get_left(header1)
705 Вызывает NodeTraits::set_left(header1, NodeTraits::get_left(header2))
706 Вызывает NodeTraits::set_left(header2, tmp)
708 Записывает в tmp значение NodeTraits::get_right(header1)
709 Вызывает NodeTraits::set_right(header1, NodeTraits::get_right(header2))
710 Вызывает NodeTraits::set_right(header2, tmp)
713 Объявляет — node_ptr h1_parent(NodeTraits::get_parent(header1));
714 Если (h1_parent)
715   Вызывает NodeTraits::set_parent(h1_parent, header1)
717 Иначе
718   Вызывает NodeTraits::set_left(header1, header1)
719   Вызывает NodeTraits::set_right(header1, header1)
722 Объявляет — node_ptr h2_parent(NodeTraits::get_parent(header2));
723 Если (h2_parent)
724   Вызывает NodeTraits::set_parent(h2_parent, header2)
726 Иначе
727   Вызывает NodeTraits::set_left(header2, header2)
728   Вызывает NodeTraits::set_right(header2, header2)
```

<a id="sym-1674003"></a>

## boost::intrusive::bstree_algorithms::is_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 740 · prototype

```
bool boost::intrusive::bstree_algorithms::is_header(const_node_ptr p)
```

Комментарий исходника

```
! <b>Requires</b>: p is a node of a tree.
!
! <b>Effects</b>: Returns true if p is the header of the tree.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674004"></a>

## boost::intrusive::bstree_algorithms::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 755 · function

```
node_ptr boost::intrusive::bstree_algorithms::find(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 755–761

```
758 Объявляет — node_ptr end = detail::uncast(header);
759 Объявляет — node_ptr y = lower_bound(header, key, comp);
760 Возвращает (y == end || comp(key, y)) ? end : y
```

<a id="sym-1674005"></a>

## boost::intrusive::bstree_algorithms::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 785 · function

```
std::pair<node_ptr,node_ptr> boost::intrusive::bstree_algorithms::bounded_range(const_node_ptr header,const KeyType & lower_key,const KeyType & upper_key,KeyNodePtrCompare comp,bool left_closed,bool right_closed)
```

AST · строки 785–838

```
793 Объявляет — node_ptr y = detail::uncast(header);
794 Объявляет — node_ptr x = NodeTraits::get_parent(header);
796 Цикл с условием — while(x)
799   Если (comp(x, lower_key))
801     Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(comp(x, upper_key))
802     Записывает в x значение NodeTraits::get_right(x)
806   Иначе
806     Если (comp(upper_key, x))
807       Записывает в y значение x
808       Записывает в x значение NodeTraits::get_left(x)
810     Иначе
815       Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(left_closed || right_closed || comp(lower_key, x) || comp(x, upper_key))
816       Возвращает std::pair<node_ptr,node_ptr>( left_closed //If left_closed, then comp(x, lower_key) is already the lower_bound //condition so we save one comparison and go to the next level //following traditional lower_bound algo ? lower_bound_loop(NodeTraits::get_left(x), x, lower_key, comp) //If left-open, comp(x, lower_key) is not the upper_bound algo //condition so we must recheck current 'x' node with upper_bound algo : upper_bound_loop(x, y, lower_key, comp) , right_closed //If right_closed, then comp(upper_key, x) is already the upper_bound //condition so we can save one comparison and go to the next level //following lower_bound algo ? upper_bound_loop(NodeTraits::get_right(x), y, upper_key, comp) //If right-open, comp(upper_key, x) is not the lower_bound algo //condition so we must recheck current 'x' node with lower_bound algo : lower_bound_loop(x, y, upper_key, comp) )
837 Возвращает std::pair<node_ptr,node_ptr> (y, y)
```

<a id="sym-1674006"></a>

## boost::intrusive::bstree_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 852 · function

```
std::size_t boost::intrusive::bstree_algorithms::count(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 852–862

```
855 Объявляет — std::pair<node_ptr, node_ptr> ret = equal_range(header, key, comp);
856 Объявляет — std::size_t n = 0;
857 Цикл с условием — while(ret.first != ret.second)
858   Операция — ++n
859   Записывает в ret.first значение base_type::next_node(ret.first)
861 Возвращает n
```

<a id="sym-1674007"></a>

## boost::intrusive::bstree_algorithms::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 878 · function

```
std::pair<node_ptr,node_ptr> boost::intrusive::bstree_algorithms::equal_range(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Возвращает результат bounded_range с аргументами header, key, key, comp, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–882

```
881 Возвращает bounded_range(header, key, key, comp, true, true)
```

<a id="sym-1674008"></a>

## boost::intrusive::bstree_algorithms::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 898 · function

```
std::pair<node_ptr,node_ptr> boost::intrusive::bstree_algorithms::lower_bound_range(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 898–907

```
901 Объявляет — node_ptr const lb(lower_bound(header, key, comp));
902 Объявляет — std::pair<node_ptr, node_ptr> ret_ii(lb, lb);
903 Если (lb != header && !comp(key, lb))
904   Записывает в ret_ii.second значение base_type::next_node(ret_ii.second)
906 Возвращает ret_ii
```

<a id="sym-1674009"></a>

## boost::intrusive::bstree_algorithms::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 922 · function

```
node_ptr boost::intrusive::bstree_algorithms::lower_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 922–926

```
925 Возвращает lower_bound_loop(NodeTraits::get_parent(header), detail::uncast(header), key, comp)
```

<a id="sym-1674010"></a>

## boost::intrusive::bstree_algorithms::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 940 · function

```
node_ptr boost::intrusive::bstree_algorithms::upper_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 940–944

```
943 Возвращает upper_bound_loop(NodeTraits::get_parent(header), detail::uncast(header), key, comp)
```

<a id="sym-1674011"></a>

## boost::intrusive::bstree_algorithms::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 963 · function

```
void boost::intrusive::bstree_algorithms::insert_unique_commit(node_ptr header,node_ptr new_value,const insert_commit_data & commit_data)
```

Возвращает результат insert_commit с аргументами header, new_value, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–965

```
965 Возвращает insert_commit(header, new_value, commit_data)
```

<a id="sym-1674012"></a>

## boost::intrusive::bstree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1002 · function

```
std::pair<node_ptr,bool> boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST с фрагментами · строки 1002–1038

```
1010 Объявляет — std::size_t depth = 0;
1011 Объявляет — node_ptr h(detail::uncast(header));
1012 Объявляет — node_ptr y(h);
1013 Объявляет — node_ptr x(NodeTraits::get_parent(y));
1014 Объявляет — node_ptr prev = node_ptr();
1018 Объявляет — bool left_child = true;
1019 Цикл с условием — while(x)
1020   Операция — ++depth
1021   Записывает в y значение x
1022   Записывает в left_child значение comp(key, x)
1023   Записывает в x значение left_child ? NodeTraits::get_left(x) : (prev = y, NodeTraits::get_right(x))
1027 Если (pdepth)
1027   Записывает в *pdepth значение depth
1032 Объявляет — const bool not_present = !prev || comp(prev, key);
1033 Если (not_present)
1034   Записывает в commit_data.link_left значение left_child
1035   Записывает в commit_data.node значение y
1037 Возвращает std::pair<node_ptr, bool>(prev, not_present)
```

<a id="sym-1674013"></a>

## boost::intrusive::bstree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1080 · function

```
std::pair<node_ptr,bool> boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr header,node_ptr hint,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1080–1103

```
1089 Если (hint == header || comp(key, hint))
1090   Объявляет — node_ptr prev(hint);
1092   Если (hint == begin_node(header) || comp((prev = base_type::prev_node(hint)), key))
1093     Записывает в commit_data.link_left значение unique(header) || !NodeTraits::get_left(hint)
1094     Записывает в commit_data.node значение commit_data.link_left ? hint : prev
1095     Если (pdepth)
1096       Записывает в *pdepth значение commit_data.node == header ? 0 : depth(commit_data.node) + 1
1098     Возвращает std::pair<node_ptr, bool>(node_ptr(), true)
1102 Возвращает insert_unique_check(header, key, comp, commit_data, pdepth)
```

<a id="sym-1674014"></a>

## boost::intrusive::bstree_algorithms::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1120 · function

```
node_ptr boost::intrusive::bstree_algorithms::insert_equal(node_ptr h,node_ptr hint,node_ptr new_node,NodePtrCompare comp,std::size_t * pdepth=0)
```

AST · строки 1120–1131

```
1127 Объявляет — insert_commit_data commit_data;
1128 Вызывает insert_equal_check(h, hint, new_node, comp, commit_data, pdepth)
1129 Вызывает insert_commit(h, new_node, commit_data)
1130 Возвращает new_node
```

<a id="sym-1674015"></a>

## boost::intrusive::bstree_algorithms::insert_equal_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1146 · function

```
node_ptr boost::intrusive::bstree_algorithms::insert_equal_upper_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp,std::size_t * pdepth=0)
```

AST · строки 1146–1157

```
1153 Объявляет — insert_commit_data commit_data;
1154 Вызывает insert_equal_upper_bound_check(h, new_node, comp, commit_data, pdepth)
1155 Вызывает insert_commit(h, new_node, commit_data)
1156 Возвращает new_node
```

<a id="sym-1674016"></a>

## boost::intrusive::bstree_algorithms::insert_equal_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1172 · function

```
node_ptr boost::intrusive::bstree_algorithms::insert_equal_lower_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp,std::size_t * pdepth=0)
```

AST · строки 1172–1183

```
1179 Объявляет — insert_commit_data commit_data;
1180 Вызывает insert_equal_lower_bound_check(h, new_node, comp, commit_data, pdepth)
1181 Вызывает insert_commit(h, new_node, commit_data)
1182 Возвращает new_node
```

<a id="sym-1674017"></a>

## boost::intrusive::bstree_algorithms::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1199 · function

```
node_ptr boost::intrusive::bstree_algorithms::insert_before(node_ptr header,node_ptr pos,node_ptr new_node,std::size_t * pdepth=0)
```

AST · строки 1199–1210

```
1206 Объявляет — insert_commit_data commit_data;
1207 Вызывает insert_before_check(header, pos, commit_data, pdepth)
1208 Вызывает insert_commit(header, new_node, commit_data)
1209 Возвращает new_node
```

<a id="sym-1674018"></a>

## boost::intrusive::bstree_algorithms::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1225 · function

```
void boost::intrusive::bstree_algorithms::push_back(node_ptr header,node_ptr new_node,std::size_t * pdepth=0)
```

AST · строки 1225–1235

```
1232 Объявляет — insert_commit_data commit_data;
1233 Вызывает push_back_check(header, commit_data, pdepth)
1234 Вызывает insert_commit(header, new_node, commit_data)
```

<a id="sym-1674019"></a>

## boost::intrusive::bstree_algorithms::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1250 · function

```
void boost::intrusive::bstree_algorithms::push_front(node_ptr header,node_ptr new_node,std::size_t * pdepth=0)
```

AST · строки 1250–1260

```
1257 Объявляет — insert_commit_data commit_data;
1258 Вызывает push_front_check(header, commit_data, pdepth)
1259 Вызывает insert_commit(header, new_node, commit_data)
```

<a id="sym-1674020"></a>

## boost::intrusive::bstree_algorithms::depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1271 · function

```
std::size_t boost::intrusive::bstree_algorithms::depth(const_node_ptr n)
```

AST · строки 1271–1280

```
1273 Объявляет — std::size_t depth = 0;
1274 Объявляет — node_ptr p_parent;
1275 Цикл с условием — while(n != NodeTraits::get_parent(p_parent = NodeTraits::get_parent(n)))
1276   Операция — ++depth
1277   Записывает в n значение p_parent
1279 Возвращает depth
```

<a id="sym-1674021"></a>

## boost::intrusive::bstree_algorithms::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1300 · function

```
void boost::intrusive::bstree_algorithms::clone(const_node_ptr source_header,node_ptr target_header,Cloner cloner,Disposer disposer)
```

AST · строки 1300–1315

```
1303 Если (!unique(target_header))
1304   Вызывает clear_and_dispose(target_header, disposer)
1307 Объявляет — node_ptr leftmost, rightmost;
1308 Объявляет — node_ptr new_root = clone_subtree (source_header, target_header, cloner, disposer, leftmost, rightmost);
1312 Вызывает NodeTraits::set_parent(target_header, new_root)
1313 Вызывает NodeTraits::set_left (target_header, leftmost)
1314 Вызывает NodeTraits::set_right (target_header, rightmost)
```

<a id="sym-1674022"></a>

## boost::intrusive::bstree_algorithms::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1325 · function

```
void boost::intrusive::bstree_algorithms::erase(node_ptr header,node_ptr z)
```

AST · строки 1325–1329

```
1327 Объявляет — data_for_rebalance ignored;
1328 Вызывает erase(header, z, ignored)
```

<a id="sym-1674023"></a>

## boost::intrusive::bstree_algorithms::transfer_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1344 · function

```
bool boost::intrusive::bstree_algorithms::transfer_unique(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 1344–1349

```
1347 Объявляет — data_for_rebalance ignored;
1348 Возвращает transfer_unique(header1, comp, header2, z, ignored)
```

<a id="sym-1674024"></a>

## boost::intrusive::bstree_algorithms::transfer_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1361 · function

```
void boost::intrusive::bstree_algorithms::transfer_equal(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 1361–1366

```
1364 Объявляет — data_for_rebalance ignored;
1365 Вызывает transfer_equal(header1, comp, header2, z, ignored)
```

<a id="sym-1674025"></a>

## boost::intrusive::bstree_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1375 · function

```
void boost::intrusive::bstree_algorithms::unlink(node_ptr n)
```

AST · строки 1375–1383

```
1377 Объявляет — node_ptr x = NodeTraits::get_parent(n);
1378 Если (x)
1379   Цикл с условием — while(!base_type::is_header(x))
1380     Записывает в x значение NodeTraits::get_parent(x)
1381   Вызывает erase(x, n)
```

<a id="sym-1674026"></a>

## boost::intrusive::bstree_algorithms::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1392 · function

```
void boost::intrusive::bstree_algorithms::rebalance(node_ptr header)
```

AST · строки 1392–1398

```
1394 Объявляет — node_ptr root = NodeTraits::get_parent(header);
1395 Если (root)
1396   Вызывает rebalance_subtree(root)
```

<a id="sym-1674027"></a>

## boost::intrusive::bstree_algorithms::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1409 · function

```
node_ptr boost::intrusive::bstree_algorithms::rebalance_subtree(node_ptr old_root)
```

AST · строки 1409–1447

```
1420 Объявляет — node_ptr super_root = NodeTraits::get_parent(old_root);
1421 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(super_root)
1424 Объявляет — node_ptr super_root_right_backup = NodeTraits::get_right(super_root);
1425 Объявляет — bool super_root_is_header = NodeTraits::get_parent(super_root) == old_root;
1426 Объявляет — bool old_root_is_right = is_right_child(old_root);
1427 Вызывает NodeTraits::set_right(super_root, old_root)
1429 Объявляет — std::size_t size;
1430 Вызывает subtree_to_vine(super_root, size)
1431 Вызывает vine_to_subtree(super_root, size)
1432 Объявляет — node_ptr new_root = NodeTraits::get_right(super_root);
1435 Если (super_root_is_header)
1436   Вызывает NodeTraits::set_right(super_root, super_root_right_backup)
1437   Вызывает NodeTraits::set_parent(super_root, new_root)
1439 Иначе
1439   Если (old_root_is_right)
1440     Вызывает NodeTraits::set_right(super_root, new_root)
1442   Иначе
1443     Вызывает NodeTraits::set_right(super_root, super_root_right_backup)
1444     Вызывает NodeTraits::set_left(super_root, new_root)
1446 Возвращает new_root
```

<a id="sym-1674028"></a>

## boost::intrusive::bstree_algorithms::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1458 · function

```
void boost::intrusive::bstree_algorithms::check(const_node_ptr header,Checker checker,typename Checker::return_type & checker_return)
```

AST · строки 1458–1479

```
1460 Объявляет — const_node_ptr root_node_ptr = NodeTraits::get_parent(header);
1461 Если (!root_node_ptr)
1463   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_left(header) == header)
1464   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_right(header) == header)
1466 Иначе
1468   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_parent(root_node_ptr) == header)
1470   Вызывает check_subtree(root_node_ptr, checker, checker_return)
1472   Объявляет — const_node_ptr p = root_node_ptr;
1473   Цикл с условием — while (NodeTraits::get_left(p))
1473     Записывает в p значение NodeTraits::get_left(p)
1474   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_left(header) == p)
1475   Записывает в p значение root_node_ptr
1476   Цикл с условием — while (NodeTraits::get_right(p))
1476     Записывает в p значение NodeTraits::get_right(p)
1477   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_right(header) == p)
```

<a id="sym-1674029"></a>

## boost::intrusive::bstree_algorithms::transfer_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1484 · function

```
bool boost::intrusive::bstree_algorithms::transfer_unique(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z,data_for_rebalance & info)
```

AST · строки 1484–1494

```
1487 Объявляет — insert_commit_data commit_data;
1488 Объявляет — bool const transferable = insert_unique_check(header1, z, comp, commit_data).second;
1489 Если (transferable)
1490   Вызывает erase(header2, z, info)
1491   Вызывает insert_commit(header1, z, commit_data)
1493 Возвращает transferable
```

<a id="sym-1674030"></a>

## boost::intrusive::bstree_algorithms::transfer_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1497 · function

```
void boost::intrusive::bstree_algorithms::transfer_equal(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z,data_for_rebalance & info)
```

AST · строки 1497–1504

```
1500 Объявляет — insert_commit_data commit_data;
1501 Вызывает insert_equal_upper_bound_check(header1, z, comp, commit_data)
1502 Вызывает erase(header2, z, info)
1503 Вызывает insert_commit(header1, z, commit_data)
```

<a id="sym-1674031"></a>

## boost::intrusive::bstree_algorithms::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1506 · function

```
void boost::intrusive::bstree_algorithms::erase(node_ptr header,node_ptr z,data_for_rebalance & info)
```

AST · строки 1506–1586

```
1508 Объявляет — node_ptr y(z);
1509 Объявляет — node_ptr x;
1510 Объявляет — const node_ptr z_left(NodeTraits::get_left(z));
1511 Объявляет — const node_ptr z_right(NodeTraits::get_right(z));
1513 Если (!z_left)
1514   Записывает в x значение z_right
1516 Иначе
1516   Если (!z_right)
1517     Записывает в x значение z_left
1518     Вызывает BOOST_ASSERT(x)
1520   Иначе
1522     Записывает в y значение base_type::minimum(z_right)
1523     Записывает в x значение NodeTraits::get_right(y)
1526 Объявляет — node_ptr x_parent;
1527 Объявляет — const node_ptr z_parent(NodeTraits::get_parent(z));
1528 Объявляет — const bool z_is_leftchild(NodeTraits::get_left(z_parent) == z);
1530 Если (y != z)
1534   Вызывает NodeTraits::set_parent(z_left, y)
1535   Вызывает NodeTraits::set_left(y, z_left)
1536   Если (y != z_right)
1538     Вызывает NodeTraits::set_right(y, z_right)
1539     Вызывает NodeTraits::set_parent(z_right, y)
1541     Записывает в x_parent значение NodeTraits::get_parent(y)
1542     Вызывает BOOST_ASSERT(NodeTraits::get_left(x_parent) == y)
1543     Если (x)
1544       Вызывает NodeTraits::set_parent(x, x_parent)
1546     Вызывает NodeTraits::set_left(x_parent, x)
1548   Иначе
1549     Записывает в x_parent значение y
1551   Вызывает NodeTraits::set_parent(y, z_parent)
1552   Вызывает this_type::set_child(header, y, z_parent, z_is_leftchild)
1554 Иначе
1556   Записывает в x_parent значение z_parent
1557   Если (x)
1558     Вызывает NodeTraits::set_parent(x, z_parent)
1559   Вызывает this_type::set_child(header, x, z_parent, z_is_leftchild)
1562   Если (NodeTraits::get_left(header) == z)
1564     Вызывает BOOST_ASSERT(!z_left)
1565     Вызывает NodeTraits::set_left(header, !z_right ? z_parent : // makes leftmost == header if z == root base_type::minimum(z_right))
1569   Если (NodeTraits::get_right(header) == z)
1571     Вызывает BOOST_ASSERT(!z_right)
1572     Вызывает NodeTraits::set_right(header, !z_left ? z_parent : // makes rightmost == header if z == root base_type::maximum(z_left))
1580 Записывает в info.x значение x
1581 Записывает в info.y значение y
1584 Вызывает BOOST_ASSERT(!x || NodeTraits::get_parent(x) == x_parent)
1585 Записывает в info.x_parent значение x_parent
```

<a id="sym-1674032"></a>

## boost::intrusive::bstree_algorithms::subtree_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1595 · function

```
std::size_t boost::intrusive::bstree_algorithms::subtree_size(const_node_ptr subtree)
```

AST · строки 1595–1629

```
1597 Объявляет — std::size_t count = 0;
1598 Если (subtree)
1599   Объявляет — node_ptr n = detail::uncast(subtree);
1600   Объявляет — node_ptr m = NodeTraits::get_left(n);
1601   Цикл с условием — while(m)
1602     Записывает в n значение m
1603     Записывает в m значение NodeTraits::get_left(n)
1606   Цикл с условием — while(1)
1607     Операция — ++count
1608     Объявляет — node_ptr n_right(NodeTraits::get_right(n));
1609     Если (n_right)
1610       Записывает в n значение n_right
1611       Записывает в m значение NodeTraits::get_left(n)
1612       Цикл с условием — while(m)
1613         Записывает в n значение m
1614         Записывает в m значение NodeTraits::get_left(n)
1617     Иначе
1618       Тело цикла — do
1619         Если (n == subtree)
1620           Возвращает count
1622         Записывает в m значение n
1623         Записывает в n значение NodeTraits::get_parent(n)
1618       Условие продолжения — (NodeTraits::get_left(n) != m)
1628 Возвращает count
```

<a id="sym-1674033"></a>

## boost::intrusive::bstree_algorithms::is_left_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1638 · function

```
bool boost::intrusive::bstree_algorithms::is_left_child(node_ptr p)
```

AST · строки 1638–1639

```
1639 Возвращает NodeTraits::get_left(NodeTraits::get_parent(p)) == p
```

<a id="sym-1674034"></a>

## boost::intrusive::bstree_algorithms::is_right_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1648 · function

```
bool boost::intrusive::bstree_algorithms::is_right_child(node_ptr p)
```

AST · строки 1648–1649

```
1649 Возвращает NodeTraits::get_right(NodeTraits::get_parent(p)) == p
```

<a id="sym-1674035"></a>

## boost::intrusive::bstree_algorithms::insert_before_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1651 · function

```
void boost::intrusive::bstree_algorithms::insert_before_check(node_ptr header,node_ptr pos,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1651–1668

```
1659 Объявляет — node_ptr prev(pos);
1660 Если (pos != NodeTraits::get_left(header))
1661   Записывает в prev значение base_type::prev_node(pos)
1662 Объявляет — bool link_left = unique(header) || !NodeTraits::get_left(pos);
1663 Записывает в commit_data.link_left значение link_left
1664 Записывает в commit_data.node значение link_left ? pos : prev
1665 Если (pdepth)
1666   Записывает в *pdepth значение commit_data.node == header ? 0 : depth(commit_data.node) + 1
```

<a id="sym-1674036"></a>

## boost::intrusive::bstree_algorithms::push_back_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1670 · function

```
void boost::intrusive::bstree_algorithms::push_back_check(node_ptr header,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1670–1683

```
1677 Объявляет — node_ptr prev(NodeTraits::get_right(header));
1678 Если (pdepth)
1679   Записывает в *pdepth значение prev == header ? 0 : depth(prev) + 1
1681 Записывает в commit_data.link_left значение false
1682 Записывает в commit_data.node значение prev
```

<a id="sym-1674037"></a>

## boost::intrusive::bstree_algorithms::push_front_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1685 · function

```
void boost::intrusive::bstree_algorithms::push_front_check(node_ptr header,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1685–1698

```
1692 Объявляет — node_ptr pos(NodeTraits::get_left(header));
1693 Если (pdepth)
1694   Записывает в *pdepth значение pos == header ? 0 : depth(pos) + 1
1696 Записывает в commit_data.link_left значение true
1697 Записывает в commit_data.node значение pos
```

<a id="sym-1674038"></a>

## boost::intrusive::bstree_algorithms::insert_equal_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1701 · function

```
void boost::intrusive::bstree_algorithms::insert_equal_check(node_ptr header,node_ptr hint,node_ptr new_node,NodePtrCompare comp,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1701–1727

```
1709 Если (hint == header || !comp(hint, new_node))
1710   Объявляет — node_ptr prev(hint);
1711   Если (hint == NodeTraits::get_left(header) || !comp(new_node, (prev = base_type::prev_node(hint))))
1713     Объявляет — bool link_left = unique(header) || !NodeTraits::get_left(hint);
1714     Записывает в commit_data.link_left значение link_left
1715     Записывает в commit_data.node значение link_left ? hint : prev
1716     Если (pdepth)
1717       Записывает в *pdepth значение commit_data.node == header ? 0 : depth(commit_data.node) + 1
1720   Иначе
1721     Вызывает insert_equal_upper_bound_check(header, new_node, comp, commit_data, pdepth)
1724 Иначе
1725   Вызывает insert_equal_lower_bound_check(header, new_node, comp, commit_data, pdepth)
```

<a id="sym-1674039"></a>

## boost::intrusive::bstree_algorithms::insert_equal_upper_bound_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1730 · function

```
void boost::intrusive::bstree_algorithms::insert_equal_upper_bound_check(node_ptr h,node_ptr new_node,NodePtrCompare comp,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1730–1746

```
1733 Объявляет — std::size_t depth = 0;
1734 Объявляет — node_ptr y(h);
1735 Объявляет — node_ptr x(NodeTraits::get_parent(y));
1737 Цикл с условием — while(x)
1738   Операция — ++depth
1739   Записывает в y значение x
1740   Записывает в x значение comp(new_node, x) ? NodeTraits::get_left(x) : NodeTraits::get_right(x)
1743 Если (pdepth)
1743   Записывает в *pdepth значение depth
1744 Записывает в commit_data.link_left значение (y == h) || comp(new_node, y)
1745 Записывает в commit_data.node значение y
```

<a id="sym-1674040"></a>

## boost::intrusive::bstree_algorithms::insert_equal_lower_bound_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1749 · function

```
void boost::intrusive::bstree_algorithms::insert_equal_lower_bound_check(node_ptr h,node_ptr new_node,NodePtrCompare comp,insert_commit_data & commit_data,std::size_t * pdepth=0)
```

AST · строки 1749–1765

```
1752 Объявляет — std::size_t depth = 0;
1753 Объявляет — node_ptr y(h);
1754 Объявляет — node_ptr x(NodeTraits::get_parent(y));
1756 Цикл с условием — while(x)
1757   Операция — ++depth
1758   Записывает в y значение x
1759   Записывает в x значение !comp(x, new_node) ? NodeTraits::get_left(x) : NodeTraits::get_right(x)
1762 Если (pdepth)
1762   Записывает в *pdepth значение depth
1763 Записывает в commit_data.link_left значение (y == h) || !comp(y, new_node)
1764 Записывает в commit_data.node значение y
```

<a id="sym-1674041"></a>

## boost::intrusive::bstree_algorithms::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1767 · function

```
void boost::intrusive::bstree_algorithms::insert_commit(node_ptr header,node_ptr new_node,const insert_commit_data & commit_data)
```

AST · строки 1767–1791

```
1771 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(commit_data.node != node_ptr())
1772 Объявляет — node_ptr parent_node(commit_data.node);
1773 Если (parent_node == header)
1774   Вызывает NodeTraits::set_parent(header, new_node)
1775   Вызывает NodeTraits::set_right(header, new_node)
1776   Вызывает NodeTraits::set_left(header, new_node)
1778 Иначе
1778   Если (commit_data.link_left)
1779     Вызывает NodeTraits::set_left(parent_node, new_node)
1780     Если (parent_node == NodeTraits::get_left(header))
1781       Вызывает NodeTraits::set_left(header, new_node)
1783   Иначе
1784     Вызывает NodeTraits::set_right(parent_node, new_node)
1785     Если (parent_node == NodeTraits::get_right(header))
1786       Вызывает NodeTraits::set_right(header, new_node)
1788 Вызывает NodeTraits::set_parent(new_node, parent_node)
1789 Вызывает NodeTraits::set_right(new_node, node_ptr())
1790 Вызывает NodeTraits::set_left(new_node, node_ptr())
```

<a id="sym-1674042"></a>

## boost::intrusive::bstree_algorithms::set_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1794 · function

```
void boost::intrusive::bstree_algorithms::set_child(node_ptr header,node_ptr new_child,node_ptr new_parent,const bool link_left)
```

AST · строки 1794–1802

```
1796 Если (new_parent == header)
1797   Вызывает NodeTraits::set_parent(header, new_child)
1798 Иначе
1798   Если (link_left)
1799     Вызывает NodeTraits::set_left(new_parent, new_child)
1800   Иначе
1801     Вызывает NodeTraits::set_right(new_parent, new_child)
```

<a id="sym-1674043"></a>

## boost::intrusive::bstree_algorithms::rotate_left_no_parent_fix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1805 · function

```
void boost::intrusive::bstree_algorithms::rotate_left_no_parent_fix(node_ptr p,node_ptr p_right)
```

AST · строки 1805–1814

```
1807 Объявляет — node_ptr p_right_left(NodeTraits::get_left(p_right));
1808 Вызывает NodeTraits::set_right(p, p_right_left)
1809 Если (p_right_left)
1810   Вызывает NodeTraits::set_parent(p_right_left, p)
1812 Вызывает NodeTraits::set_left(p_right, p)
1813 Вызывает NodeTraits::set_parent(p, p_right)
```

<a id="sym-1674044"></a>

## boost::intrusive::bstree_algorithms::rotate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1817 · function

```
void boost::intrusive::bstree_algorithms::rotate_left(node_ptr p,node_ptr p_right,node_ptr p_parent,node_ptr header)
```

AST · строки 1817–1823

```
1819 Объявляет — const bool p_was_left(NodeTraits::get_left(p_parent) == p);
1820 Вызывает rotate_left_no_parent_fix(p, p_right)
1821 Вызывает NodeTraits::set_parent(p_right, p_parent)
1822 Вызывает set_child(header, p_right, p_parent, p_was_left)
```

<a id="sym-1674045"></a>

## boost::intrusive::bstree_algorithms::rotate_right_no_parent_fix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1826 · function

```
void boost::intrusive::bstree_algorithms::rotate_right_no_parent_fix(node_ptr p,node_ptr p_left)
```

AST · строки 1826–1835

```
1828 Объявляет — node_ptr p_left_right(NodeTraits::get_right(p_left));
1829 Вызывает NodeTraits::set_left(p, p_left_right)
1830 Если (p_left_right)
1831   Вызывает NodeTraits::set_parent(p_left_right, p)
1833 Вызывает NodeTraits::set_right(p_left, p)
1834 Вызывает NodeTraits::set_parent(p, p_left)
```

<a id="sym-1674046"></a>

## boost::intrusive::bstree_algorithms::rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1838 · function

```
void boost::intrusive::bstree_algorithms::rotate_right(node_ptr p,node_ptr p_left,node_ptr p_parent,node_ptr header)
```

AST · строки 1838–1844

```
1840 Объявляет — const bool p_was_left(NodeTraits::get_left(p_parent) == p);
1841 Вызывает rotate_right_no_parent_fix(p, p_left)
1842 Вызывает NodeTraits::set_parent(p_left, p_parent)
1843 Вызывает set_child(header, p_left, p_parent, p_was_left)
```

<a id="sym-1674047"></a>

## boost::intrusive::bstree_algorithms::subtree_to_vine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1848 · function

```
void boost::intrusive::bstree_algorithms::subtree_to_vine(node_ptr vine_tail,std::size_t & size)
```

AST · строки 1848–1873

```
1856 Объявляет — std::size_t len = 0;
1857 Объявляет — node_ptr remainder = NodeTraits::get_right(vine_tail);
1858 Цикл с условием — while(remainder)
1859   Объявляет — node_ptr tempptr = NodeTraits::get_left(remainder);
1860   Если (!tempptr)
1861     Записывает в vine_tail значение remainder
1862     Записывает в remainder значение NodeTraits::get_right(remainder)
1863     Операция — ++len
1865   Иначе
1866     Вызывает NodeTraits::set_left(remainder, NodeTraits::get_right(tempptr))
1867     Вызывает NodeTraits::set_right(tempptr, remainder)
1868     Записывает в remainder значение tempptr
1869     Вызывает NodeTraits::set_right(vine_tail, tempptr)
1872 Записывает в size значение len
```

<a id="sym-1674048"></a>

## boost::intrusive::bstree_algorithms::compress_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1875 · function

```
void boost::intrusive::bstree_algorithms::compress_subtree(node_ptr scanner,std::size_t count)
```

AST · строки 1875–1890

```
1877 Цикл с условием — while(count--)
1878   Объявляет — node_ptr child = NodeTraits::get_right(scanner);
1879   Объявляет — node_ptr child_right = NodeTraits::get_right(child);
1880   Вызывает NodeTraits::set_right(scanner, child_right)
1882   Записывает в scanner значение child_right
1883   Объявляет — node_ptr scanner_left = NodeTraits::get_left(scanner);
1884   Вызывает NodeTraits::set_right(child, scanner_left)
1885   Если (scanner_left)
1886     Вызывает NodeTraits::set_parent(scanner_left, child)
1887   Вызывает NodeTraits::set_left(scanner, child)
1888   Вызывает NodeTraits::set_parent(child, scanner)
```

<a id="sym-1674049"></a>

## boost::intrusive::bstree_algorithms::vine_to_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1892 · function

```
void boost::intrusive::bstree_algorithms::vine_to_subtree(node_ptr super_root,std::size_t count)
```

AST · строки 1892–1910

```
1894 Объявляет — const std::size_t one_szt = 1u;
1895 Объявляет — std::size_t leaf_nodes = count + one_szt - std::size_t(one_szt << detail::floor_log2(count + one_szt));
1896 Вызывает compress_subtree(super_root, leaf_nodes)
1897 Объявляет — std::size_t vine_nodes = count - leaf_nodes;
1898 Цикл с условием — while(vine_nodes > 1)
1899   Обновляет vine_nodes операцией /= с 2
1900   Вызывает compress_subtree(super_root, vine_nodes)
1905 Цикл — for ( node_ptr q = super_root, p = NodeTraits::get_right(super_root) ; p ; q = p, p = NodeTraits::get_right(p))
1908   Вызывает NodeTraits::set_parent(p, q)
```

<a id="sym-1674050"></a>

## boost::intrusive::bstree_algorithms::get_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1919 · function

```
node_ptr boost::intrusive::bstree_algorithms::get_root(node_ptr n)
```

AST · строки 1919–1932

```
1921 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT((!inited(n)))
1922 Объявляет — node_ptr x = NodeTraits::get_parent(n);
1923 Если (x)
1924   Цикл с условием — while(!base_type::is_header(x))
1925     Записывает в x значение NodeTraits::get_parent(x)
1927   Возвращает x
1929 Иначе
1930   Возвращает n
```

<a id="sym-1674051"></a>

## boost::intrusive::bstree_algorithms::clone_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 1935 · function

```
node_ptr boost::intrusive::bstree_algorithms::clone_subtree(const_node_ptr source_parent,node_ptr target_parent,Cloner cloner,Disposer disposer,node_ptr & leftmost_out,node_ptr & rightmost_out)
```

AST · строки 1935–2008

```
1941 Объявляет — node_ptr target_sub_root = target_parent;
1942 Объявляет — node_ptr source_root = NodeTraits::get_parent(source_parent);
1943 Если (!source_root)
1944   Записывает в leftmost_out значение rightmost_out = source_root
1946 Иначе
1948   Объявляет — node_ptr current = source_root;
1949   Объявляет — node_ptr insertion_point = target_sub_root = cloner(current);
1952   Объявляет — node_ptr leftmost = target_sub_root;
1953   Объявляет — node_ptr rightmost = target_sub_root;
1956   Вызывает NodeTraits::set_left(target_sub_root, node_ptr())
1957   Вызывает NodeTraits::set_right(target_sub_root, node_ptr())
1958   Вызывает NodeTraits::set_parent(target_sub_root, target_parent)
1960   Объявляет — dispose_subtree_disposer<Disposer> rollback(disposer, target_sub_root);
1961   Цикл с условием — while(true)
1963     Если ( NodeTraits::get_left(current) && !NodeTraits::get_left(insertion_point))
1965       Записывает в current значение NodeTraits::get_left(current)
1966       Объявляет — node_ptr temp = insertion_point;
1968       Записывает в insertion_point значение cloner(current)
1969       Вызывает NodeTraits::set_left (insertion_point, node_ptr())
1970       Вызывает NodeTraits::set_right (insertion_point, node_ptr())
1972       Вызывает NodeTraits::set_parent(insertion_point, temp)
1973       Вызывает NodeTraits::set_left (temp, insertion_point)
1975       Если (rightmost == target_sub_root)
1976         Записывает в leftmost значение insertion_point
1979     Иначе
1979       Если ( NodeTraits::get_right(current) && !NodeTraits::get_right(insertion_point))
1981         Записывает в current значение NodeTraits::get_right(current)
1982         Объявляет — node_ptr temp = insertion_point;
1984         Записывает в insertion_point значение cloner(current)
1985         Вызывает NodeTraits::set_left (insertion_point, node_ptr())
1986         Вызывает NodeTraits::set_right (insertion_point, node_ptr())
1988         Вызывает NodeTraits::set_parent(insertion_point, temp)
1989         Вызывает NodeTraits::set_right (temp, insertion_point)
1991         Записывает в rightmost значение insertion_point
1994       Иначе
1994         Если (current == source_root)
1995           Выходит из ближайшего цикла или switch — break;
1997         Иначе
1999           Записывает в current значение NodeTraits::get_parent(current)
2000           Записывает в insertion_point значение NodeTraits::get_parent(insertion_point)
2003   Вызывает rollback.release()
2004   Записывает в leftmost_out значение leftmost
2005   Записывает в rightmost_out значение rightmost
2007 Возвращает target_sub_root
```

<a id="sym-1674052"></a>

## boost::intrusive::bstree_algorithms::dispose_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 2011 · function

```
void boost::intrusive::bstree_algorithms::dispose_subtree(node_ptr x,Disposer disposer)
```

AST · строки 2011–2027

```
2013 Цикл с условием — while (x)
2014   Объявляет — node_ptr save(NodeTraits::get_left(x));
2015   Если (save)
2017     Вызывает NodeTraits::set_left(x, NodeTraits::get_right(save))
2018     Вызывает NodeTraits::set_right(save, x)
2020   Иначе
2021     Записывает в save значение NodeTraits::get_right(x)
2022     Вызывает init(x)
2023     Вызывает disposer(x)
2025   Записывает в x значение save
```

<a id="sym-1674053"></a>

## boost::intrusive::bstree_algorithms::lower_bound_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 2030 · function

```
node_ptr boost::intrusive::bstree_algorithms::lower_bound_loop(node_ptr x,node_ptr y,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 2030–2043

```
2033 Цикл с условием — while(x)
2034   Если (comp(x, key))
2035     Записывает в x значение NodeTraits::get_right(x)
2037   Иначе
2038     Записывает в y значение x
2039     Записывает в x значение NodeTraits::get_left(x)
2042 Возвращает y
```

<a id="sym-1674054"></a>

## boost::intrusive::bstree_algorithms::upper_bound_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 2046 · function

```
node_ptr boost::intrusive::bstree_algorithms::upper_bound_loop(node_ptr x,node_ptr y,const KeyType & key,KeyNodePtrCompare comp)
```

AST · строки 2046–2059

```
2049 Цикл с условием — while(x)
2050   Если (comp(key, x))
2051     Записывает в y значение x
2052     Записывает в x значение NodeTraits::get_left(x)
2054   Иначе
2055     Записывает в x значение NodeTraits::get_right(x)
2058 Возвращает y
```

<a id="sym-1674055"></a>

## boost::intrusive::bstree_algorithms::check_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 2062 · function

```
void boost::intrusive::bstree_algorithms::check_subtree(const_node_ptr n,Checker checker,typename Checker::return_type & check_return)
```

AST · строки 2062–2079

```
2064 Объявляет — const_node_ptr left = NodeTraits::get_left(n);
2065 Объявляет — const_node_ptr right = NodeTraits::get_right(n);
2066 Объявляет — typename Checker::return_type check_return_left;
2067 Объявляет — typename Checker::return_type check_return_right;
2068 Если (left)
2070   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_parent(left) == n)
2071   Вызывает check_subtree(left, checker, check_return_left)
2073 Если (right)
2075   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_parent(right) == n)
2076   Вызывает check_subtree(right, checker, check_return_right)
2078 Вызывает checker(n, check_return_left, check_return_right, check_return)
```

<a id="sym-1674056"></a>

## boost::intrusive::circular_list_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 70 · function

```
void boost::intrusive::circular_list_algorithms::init(node_ptr this_node)
```

AST · строки 70–75

```
72 Объявляет — const node_ptr null_node = node_ptr();
73 Вызывает NodeTraits::set_next(this_node, null_node)
74 Вызывает NodeTraits::set_previous(this_node, null_node)
```

<a id="sym-1674057"></a>

## boost::intrusive::circular_list_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 83 · function

```
bool boost::intrusive::circular_list_algorithms::inited(const_node_ptr this_node)
```

AST · строки 83–84

```
84 Возвращает !NodeTraits::get_next(this_node)
```

<a id="sym-1674058"></a>

## boost::intrusive::circular_list_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 94 · function

```
void boost::intrusive::circular_list_algorithms::init_header(node_ptr this_node)
```

AST · строки 94–98

```
96 Вызывает NodeTraits::set_next(this_node, this_node)
97 Вызывает NodeTraits::set_previous(this_node, this_node)
```

<a id="sym-1674059"></a>

## boost::intrusive::circular_list_algorithms::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 105 · function

```
bool boost::intrusive::circular_list_algorithms::is_empty(const_node_ptr this_node)
```

AST · строки 105–108

```
107 Возвращает NodeTraits::get_next(this_node) == this_node
```

<a id="sym-1674060"></a>

## boost::intrusive::circular_list_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 118 · function

```
bool boost::intrusive::circular_list_algorithms::unique(const_node_ptr this_node)
```

AST · строки 118–122

```
120 Объявляет — node_ptr next = NodeTraits::get_next(this_node);
121 Возвращает !next || next == this_node
```

<a id="sym-1674061"></a>

## boost::intrusive::circular_list_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 132 · function

```
std::size_t boost::intrusive::circular_list_algorithms::count(const_node_ptr this_node)
```

AST · строки 132–141

```
134 Объявляет — std::size_t result = 0;
135 Объявляет — const_node_ptr p = this_node;
136 Тело цикла — do
137   Записывает в p значение NodeTraits::get_next(p)
138   Операция — ++result
136 Условие продолжения — (p != this_node)
140 Возвращает result
```

<a id="sym-1674062"></a>

## boost::intrusive::circular_list_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 150 · function

```
node_ptr boost::intrusive::circular_list_algorithms::unlink(node_ptr this_node)
```

AST · строки 150–157

```
152 Объявляет — node_ptr next(NodeTraits::get_next(this_node));
153 Объявляет — node_ptr prev(NodeTraits::get_previous(this_node));
154 Вызывает NodeTraits::set_next(prev, next)
155 Вызывает NodeTraits::set_previous(next, prev)
156 Возвращает next
```

<a id="sym-1674063"></a>

## boost::intrusive::circular_list_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 166 · function

```
void boost::intrusive::circular_list_algorithms::unlink(node_ptr b,node_ptr e)
```

AST · строки 166–173

```
168 Если (b != e)
169   Объявляет — node_ptr prevb(NodeTraits::get_previous(b));
170   Вызывает NodeTraits::set_previous(e, prevb)
171   Вызывает NodeTraits::set_next(prevb, e)
```

<a id="sym-1674064"></a>

## boost::intrusive::circular_list_algorithms::link_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 182 · function

```
void boost::intrusive::circular_list_algorithms::link_before(node_ptr nxt_node,node_ptr this_node)
```

AST · строки 182–192

```
184 Объявляет — node_ptr prev(NodeTraits::get_previous(nxt_node));
185 Вызывает NodeTraits::set_previous(this_node, prev)
186 Вызывает NodeTraits::set_next(this_node, nxt_node)
190 Вызывает NodeTraits::set_previous(nxt_node, this_node)
191 Вызывает NodeTraits::set_next(prev, this_node)
```

<a id="sym-1674065"></a>

## boost::intrusive::circular_list_algorithms::link_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 201 · function

```
void boost::intrusive::circular_list_algorithms::link_after(node_ptr prev_node,node_ptr this_node)
```

AST · строки 201–211

```
203 Объявляет — node_ptr next(NodeTraits::get_next(prev_node));
204 Вызывает NodeTraits::set_previous(this_node, prev_node)
205 Вызывает NodeTraits::set_next(this_node, next)
209 Вызывает NodeTraits::set_next(prev_node, this_node)
210 Вызывает NodeTraits::set_previous(next, this_node)
```

<a id="sym-1674066"></a>

## boost::intrusive::circular_list_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 223 · function

```
void boost::intrusive::circular_list_algorithms::swap_nodes(node_ptr this_node,node_ptr other_node)
```

AST · строки 223–252

```
225 Если (other_node == this_node)
226   Завершает вызов без значения
227 Объявляет — bool this_inited = inited(this_node);
228 Объявляет — bool other_inited = inited(other_node);
229 Если (this_inited)
230   Вызывает init_header(this_node)
232 Если (other_inited)
233   Вызывает init_header(other_node)
236 Объявляет — node_ptr next_this(NodeTraits::get_next(this_node));
237 Объявляет — node_ptr prev_this(NodeTraits::get_previous(this_node));
238 Объявляет — node_ptr next_other(NodeTraits::get_next(other_node));
239 Объявляет — node_ptr prev_other(NodeTraits::get_previous(other_node));
241 Вызывает swap_prev(next_this, next_other)
242 Вызывает swap_next(prev_this, prev_other)
243 Вызывает swap_next(this_node, other_node)
244 Вызывает swap_prev(this_node, other_node)
246 Если (this_inited)
247   Вызывает init(other_node)
249 Если (other_inited)
250   Вызывает init(this_node)
```

<a id="sym-1674067"></a>

## boost::intrusive::circular_list_algorithms::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 264 · function

```
void boost::intrusive::circular_list_algorithms::transfer(node_ptr p,node_ptr b,node_ptr e)
```

AST · строки 264–277

```
266 Если (b != e && p != b && p != e)
267   Объявляет — node_ptr prev_p(NodeTraits::get_previous(p));
268   Объявляет — node_ptr prev_b(NodeTraits::get_previous(b));
269   Объявляет — node_ptr prev_e(NodeTraits::get_previous(e));
270   Вызывает NodeTraits::set_next(prev_e, p)
271   Вызывает NodeTraits::set_previous(p, prev_e)
272   Вызывает NodeTraits::set_next(prev_b, e)
273   Вызывает NodeTraits::set_previous(e, prev_b)
274   Вызывает NodeTraits::set_next(prev_p, b)
275   Вызывает NodeTraits::set_previous(b, prev_p)
```

<a id="sym-1674068"></a>

## boost::intrusive::circular_list_algorithms::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 289 · function

```
void boost::intrusive::circular_list_algorithms::transfer(node_ptr p,node_ptr i)
```

AST · строки 289–303

```
291 Объявляет — node_ptr n(NodeTraits::get_next(i));
292 Если (n != p && i != p)
293   Объявляет — node_ptr prev_p(NodeTraits::get_previous(p));
294   Объявляет — node_ptr prev_i(NodeTraits::get_previous(i));
295   Вызывает NodeTraits::set_next(prev_p, i)
296   Вызывает NodeTraits::set_previous(i, prev_p)
297   Вызывает NodeTraits::set_next(i, p)
298   Вызывает NodeTraits::set_previous(p, i)
299   Вызывает NodeTraits::set_previous(n, prev_i)
300   Вызывает NodeTraits::set_next(prev_i, n)
```

<a id="sym-1674069"></a>

## boost::intrusive::circular_list_algorithms::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 310 · function

```
void boost::intrusive::circular_list_algorithms::reverse(node_ptr p)
```

AST · строки 310–321

```
312 Объявляет — node_ptr f(NodeTraits::get_next(p));
313 Объявляет — node_ptr i(NodeTraits::get_next(f)), e(p);
315 Цикл с условием — while(i != e)
316   Объявляет — node_ptr n = i;
317   Записывает в i значение NodeTraits::get_next(i)
318   Вызывает transfer(f, n, i)
319   Записывает в f значение n
```

<a id="sym-1674070"></a>

## boost::intrusive::circular_list_algorithms::move_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 328 · function

```
void boost::intrusive::circular_list_algorithms::move_backwards(node_ptr p,std::size_t n)
```

AST · строки 328–341

```
331 Если (!n)
331   Завершает вызов без значения
332 Объявляет — node_ptr first = NodeTraits::get_next(p);
334 Если (first == NodeTraits::get_previous(p))
334   Завершает вызов без значения
335 Вызывает unlink(p)
337 Цикл с условием — while(n--)
338   Записывает в first значение NodeTraits::get_next(first)
340 Вызывает link_before(first, p)
```

<a id="sym-1674071"></a>

## boost::intrusive::circular_list_algorithms::move_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 348 · function

```
void boost::intrusive::circular_list_algorithms::move_forward(node_ptr p,std::size_t n)
```

AST · строки 348–362

```
351 Если (!n)
351   Завершает вызов без значения
352 Объявляет — node_ptr last = NodeTraits::get_previous(p);
354 Если (last == NodeTraits::get_next(p))
354   Завершает вызов без значения
356 Вызывает unlink(p)
358 Цикл с условием — while(n--)
359   Записывает в last значение NodeTraits::get_previous(last)
361 Вызывает link_after(last, p)
```

<a id="sym-1674072"></a>

## boost::intrusive::circular_list_algorithms::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 371 · function

```
std::size_t boost::intrusive::circular_list_algorithms::distance(const_node_ptr f,const_node_ptr l)
```

AST · строки 371–379

```
373 Объявляет — std::size_t result = 0;
374 Цикл с условием — while(f != l)
375   Записывает в f значение NodeTraits::get_next(f)
376   Операция — ++result
378 Возвращает result
```

<a id="sym-1674073"></a>

## boost::intrusive::circular_list_algorithms::stable_partition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 389 · function

```
void boost::intrusive::circular_list_algorithms::stable_partition(node_ptr beg,node_ptr end,Pred pred,stable_partition_info & info)
```

AST с фрагментами · строки 389–443

```
391 Объявляет — node_ptr bcur = node_traits::get_previous(beg);
392 Объявляет — node_ptr cur = beg;
393 Объявляет — node_ptr new_f = end;
395 Объявляет — std::size_t num1 = 0, num2 = 0;
396 Цикл с условием — while(cur != end)
397   Если (pred(cur))
398     Операция — ++num1
399     Записывает в bcur значение cur
400     Записывает в cur значение node_traits::get_next(cur)
402   Иначе
403     Операция — ++num2
404     Объявляет — node_ptr last_to_remove = bcur;
405     Записывает в new_f значение cur
406     Записывает в bcur значение cur
407     Записывает в cur значение node_traits::get_next(cur)
408     Операция — BOOST_INTRUSIVE_TRY{ //Main loop while(cur != end){ if(pred(cur)){ //Might throw ++num1; //Process current node node_traits::set_next (last_to_remove, cur); node_traits::set_previous(cur, last_to_remove); last_to_remove = cur; node_ptr nxt = node_traits::get_next(cur); node_traits::set_next (bcur, nxt); node_traits::set_previous(nxt, bcur); cur = nxt; } else{ ++num2; bcur = cur; cur = node_traits::get_next(cur); } } }
429     Вложенное определение — BOOST_INTRUSIVE_CATCH(...){
434     Объявляет — BOOST_INTRUSIVE_CATCH_END node_traits::set_next(last_to_remove, new_f);
436     Вызывает node_traits::set_previous(new_f, last_to_remove)
437     Выходит из ближайшего цикла или switch — break;
440 Записывает в info.num_1st_partition значение num1
441 Записывает в info.num_2nd_partition значение num2
442 Записывает в info.beg_2st_partition значение new_f
```

<a id="sym-1674074"></a>

## boost::intrusive::circular_list_algorithms::swap_prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 446 · function

```
void boost::intrusive::circular_list_algorithms::swap_prev(node_ptr this_node,node_ptr other_node)
```

AST · строки 446–451

```
448 Объявляет — node_ptr temp(NodeTraits::get_previous(this_node));
449 Вызывает NodeTraits::set_previous(this_node, NodeTraits::get_previous(other_node))
450 Вызывает NodeTraits::set_previous(other_node, temp)
```

<a id="sym-1674075"></a>

## boost::intrusive::circular_list_algorithms::swap_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_list_algorithms.hpp, строка 453 · function

```
void boost::intrusive::circular_list_algorithms::swap_next(node_ptr this_node,node_ptr other_node)
```

AST · строки 453–458

```
455 Объявляет — node_ptr temp(NodeTraits::get_next(this_node));
456 Вызывает NodeTraits::set_next(this_node, NodeTraits::get_next(other_node))
457 Вызывает NodeTraits::set_next(other_node, temp)
```

<a id="sym-1674076"></a>

## boost::intrusive::circular_slist_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 76 · prototype

```
void boost::intrusive::circular_slist_algorithms::init(node_ptr this_node)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs an non-used list element, putting the next
!   pointer to null:
!  <tt>NodeTraits::get_next(this_node) == node_ptr()</tt>
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674077"></a>

## boost::intrusive::circular_slist_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 87 · prototype

```
bool boost::intrusive::circular_slist_algorithms::unique(const_node_ptr this_node)
```

Комментарий исходника

```
! <b>Requires</b>: this_node must be in a circular list or be an empty circular list.
!
! <b>Effects</b>: Returns true is "this_node" is the only node of a circular list:
!  or it's a not inserted node:
!  <tt>return node_ptr() == NodeTraits::get_next(this_node) || NodeTraits::get_next(this_node) == this_node</tt>
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674078"></a>

## boost::intrusive::circular_slist_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 95 · prototype

```
bool boost::intrusive::circular_slist_algorithms::inited(const_node_ptr this_node)
```

Комментарий исходника

```
! <b>Effects</b>: Returns true is "this_node" has the same state as
!  if it was inited using "init(node_ptr)"
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674079"></a>

## boost::intrusive::circular_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 104 · prototype

```
void boost::intrusive::circular_slist_algorithms::unlink_after(node_ptr prev_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node must be in a circular list or be an empty circular list.
!
! <b>Effects</b>: Unlinks the next node of prev_node from the circular list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674080"></a>

## boost::intrusive::circular_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 114 · prototype

```
void boost::intrusive::circular_slist_algorithms::unlink_after(node_ptr prev_node,node_ptr last_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node and last_node must be in a circular list
!  or be an empty circular list.
!
! <b>Effects</b>: Unlinks the range (prev_node, last_node) from the circular list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674081"></a>

## boost::intrusive::circular_slist_algorithms::link_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 123 · prototype

```
void boost::intrusive::circular_slist_algorithms::link_after(node_ptr prev_node,node_ptr this_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node must be a node of a circular list.
!
! <b>Effects</b>: Links this_node after prev_node in the circular list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674082"></a>

## boost::intrusive::circular_slist_algorithms::transfer_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 134 · prototype

```
void boost::intrusive::circular_slist_algorithms::transfer_after(node_ptr p,node_ptr b,node_ptr e)
```

Комментарий исходника

```
! <b>Requires</b>: b and e must be nodes of the same circular list or an empty range.
!   and p must be a node of a different circular list.
!
! <b>Effects</b>: Removes the nodes from (b, e] range from their circular list and inserts
!   them after p in p's circular list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674083"></a>

## boost::intrusive::circular_slist_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 149 · function

```
void boost::intrusive::circular_slist_algorithms::init_header(node_ptr this_node)
```

Передаёт управление NodeTraits::set_next с аргументами this_node, this_node. Сам вызов записан как отдельная инструкция.

AST · строки 149–150

```
150 Вызывает NodeTraits::set_next(this_node, this_node)
```

<a id="sym-1674084"></a>

## boost::intrusive::circular_slist_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 159 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::end_node(const_node_ptr p)
```

Возвращает результат detail::uncast с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–160

```
160 Возвращает detail::uncast(p)
```

<a id="sym-1674085"></a>

## boost::intrusive::circular_slist_algorithms::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 167 · function

```
bool boost::intrusive::circular_slist_algorithms::is_empty(const_node_ptr this_node)
```

AST · строки 167–168

```
168 Возвращает NodeTraits::get_next(this_node) == this_node
```

<a id="sym-1674086"></a>

## boost::intrusive::circular_slist_algorithms::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 175 · function

```
bool boost::intrusive::circular_slist_algorithms::is_sentinel(const_node_ptr this_node)
```

AST · строки 175–176

```
176 Возвращает NodeTraits::get_next(this_node) == node_ptr()
```

<a id="sym-1674087"></a>

## boost::intrusive::circular_slist_algorithms::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 184 · function

```
void boost::intrusive::circular_slist_algorithms::set_sentinel(node_ptr this_node)
```

AST · строки 184–185

```
185 Вызывает NodeTraits::set_next(this_node, node_ptr())
```

<a id="sym-1674088"></a>

## boost::intrusive::circular_slist_algorithms::get_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 196 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::get_previous_node(node_ptr prev_init_node,node_ptr this_node)
```

Возвращает результат base_t::get_previous_node с аргументами prev_init_node, this_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–197

```
197 Возвращает base_t::get_previous_node(prev_init_node, this_node)
```

<a id="sym-1674089"></a>

## boost::intrusive::circular_slist_algorithms::get_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 206 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::get_previous_node(node_ptr this_node)
```

Возвращает результат base_t::get_previous_node с аргументами this_node, this_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–207

```
207 Возвращает base_t::get_previous_node(this_node, this_node)
```

<a id="sym-1674090"></a>

## boost::intrusive::circular_slist_algorithms::get_previous_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 216 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::get_previous_previous_node(node_ptr this_node)
```

Возвращает результат get_previous_previous_node с аргументами this_node, this_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–217

```
217 Возвращает get_previous_previous_node(this_node, this_node)
```

<a id="sym-1674091"></a>

## boost::intrusive::circular_slist_algorithms::get_previous_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 228 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::get_previous_previous_node(node_ptr p,node_ptr this_node)
```

AST · строки 228–238

```
230 Объявляет — node_ptr p_next = NodeTraits::get_next(p);
231 Объявляет — node_ptr p_next_next = NodeTraits::get_next(p_next);
232 Цикл с условием — while (this_node != p_next_next)
233   Записывает в p значение p_next
234   Записывает в p_next значение p_next_next
235   Записывает в p_next_next значение NodeTraits::get_next(p_next)
237 Возвращает p
```

<a id="sym-1674092"></a>

## boost::intrusive::circular_slist_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 248 · function

```
std::size_t boost::intrusive::circular_slist_algorithms::count(const_node_ptr this_node)
```

AST · строки 248–257

```
250 Объявляет — std::size_t result = 0;
251 Объявляет — const_node_ptr p = this_node;
252 Тело цикла — do
253   Записывает в p значение NodeTraits::get_next(p)
254   Операция — ++result
252 Условие продолжения — (p != this_node)
256 Возвращает result
```

<a id="sym-1674093"></a>

## boost::intrusive::circular_slist_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 266 · function

```
void boost::intrusive::circular_slist_algorithms::unlink(node_ptr this_node)
```

AST · строки 266–270

```
268 Если (NodeTraits::get_next(this_node))
269   Вызывает base_t::unlink_after(get_previous_node(this_node))
```

<a id="sym-1674094"></a>

## boost::intrusive::circular_slist_algorithms::link_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 279 · function

```
void boost::intrusive::circular_slist_algorithms::link_before(node_ptr nxt_node,node_ptr this_node)
```

AST · строки 279–280

```
280 Вызывает base_t::link_after(get_previous_node(nxt_node), this_node)
```

<a id="sym-1674095"></a>

## boost::intrusive::circular_slist_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 292 · function

```
void boost::intrusive::circular_slist_algorithms::swap_nodes(node_ptr this_node,node_ptr other_node)
```

AST · строки 292–311

```
294 Если (other_node == this_node)
295   Завершает вызов без значения
296 Объявляет — const node_ptr this_next = NodeTraits::get_next(this_node);
297 Объявляет — const node_ptr other_next = NodeTraits::get_next(other_node);
298 Объявляет — const bool this_null = !this_next;
299 Объявляет — const bool other_null = !other_next;
300 Объявляет — const bool this_empty = this_next == this_node;
301 Объявляет — const bool other_empty = other_next == other_node;
303 Если (!(other_null || other_empty))
304   Вызывает NodeTraits::set_next(this_next == other_node ? other_node : get_previous_node(other_node), this_node )
306 Если (!(this_null | this_empty))
307   Вызывает NodeTraits::set_next(other_next == this_node ? this_node : get_previous_node(this_node), other_node )
309 Вызывает NodeTraits::set_next(this_node, other_empty ? this_node : (other_next == this_node ? other_node : other_next) )
310 Вызывает NodeTraits::set_next(other_node, this_empty ? other_node : (this_next == other_node ? this_node : this_next ) )
```

<a id="sym-1674096"></a>

## boost::intrusive::circular_slist_algorithms::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 318 · function

```
void boost::intrusive::circular_slist_algorithms::reverse(node_ptr p)
```

AST · строки 318–327

```
320 Объявляет — node_ptr i = NodeTraits::get_next(p), e(p);
321 Цикл — for (;;)
322   Объявляет — node_ptr nxt(NodeTraits::get_next(i));
323   Если (nxt == e)
324     Выходит из ближайшего цикла или switch — break;
325   Вызывает base_t::transfer_after(e, i, nxt)
```

<a id="sym-1674097"></a>

## boost::intrusive::circular_slist_algorithms::move_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 337 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::move_backwards(node_ptr p,std::size_t n)
```

AST · строки 337–379

```
340 Если (!n)
340   Возвращает node_ptr()
341 Объявляет — node_ptr first = NodeTraits::get_next(p);
344 Если (NodeTraits::get_next(first) == p)
345   Возвращает node_ptr()
347 Объявляет — bool end_found = false;
348 Объявляет — node_ptr new_last = node_ptr();
354 Цикл — for(std::size_t i = 1; i <= n; ++i)
355   Записывает в new_last значение first
356   Записывает в first значение NodeTraits::get_next(first)
357   Если (first == p)
359     Обновляет n операцией %= с i
360     Если (!n)
361       Возвращает node_ptr()
362     Записывает в i значение 0
364     Записывает в first значение NodeTraits::get_next(p)
365     Вызывает base_t::unlink_after(new_last)
366     Записывает в end_found значение true
372 Если (!end_found)
373   Вызывает base_t::unlink_after(base_t::get_previous_node(first, p))
377 Вызывает base_t::link_after(new_last, p)
378 Возвращает new_last
```

<a id="sym-1674098"></a>

## boost::intrusive::circular_slist_algorithms::move_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 389 · function

```
node_ptr boost::intrusive::circular_slist_algorithms::move_forward(node_ptr p,std::size_t n)
```

AST · строки 389–428

```
392 Если (!n)
392   Возвращает node_ptr()
393 Объявляет — node_ptr first = node_traits::get_next(p);
396 Если (node_traits::get_next(first) == p)
396   Возвращает node_ptr()
401 Объявляет — node_ptr old_last(first), next_to_it, new_last(p);
402 Объявляет — std::size_t distance = 1;
403 Цикл с условием — while(p != (next_to_it = node_traits::get_next(old_last)))
404   Если (++distance > n)
405     Записывает в new_last значение node_traits::get_next(new_last)
406   Записывает в old_last значение next_to_it
410 Если (distance <= n)
413   Объявляет — std::size_t new_before_last_pos = (distance - (n % distance))% distance;
415   Если (!new_before_last_pos)
415     Возвращает node_ptr()
417   Цикл — for( new_last = p ; new_before_last_pos-- ; new_last = node_traits::get_next(new_last))
425 Вызывает base_t::unlink_after(old_last)
426 Вызывает base_t::link_after(new_last, p)
427 Возвращает new_last
```

<a id="sym-1674099"></a>

## boost::intrusive::circular_slist_algorithms::transfer_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 437 · function

```
void boost::intrusive::circular_slist_algorithms::transfer_after(node_ptr p,node_ptr other)
```

AST · строки 437–441

```
439 Объявляет — node_ptr other_last((get_previous_node)(other));
440 Вызывает base_t::transfer_after(p, other, other_last)
```

<a id="sym-1674100"></a>

## boost::intrusive::circular_slist_algorithms::detach_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/circular_slist_algorithms.hpp, строка 456 · function

```
std::size_t boost::intrusive::circular_slist_algorithms::detach_and_dispose(node_ptr p,Disposer disposer)
```

Возвращает результат base_t::unlink_after_and_dispose с аргументами p, p, disposer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–457

```
457 Возвращает base_t::unlink_after_and_dispose(p, p, disposer)
```

<a id="sym-1674101"></a>

## boost::intrusive::derivation_value_traits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/derivation_value_traits.hpp, строка 55 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::derivation_value_traits::to_node_ptr(reference value)
```

Возвращает результат node_ptr с аргументами &value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–56

```
56 Возвращает node_ptr(&value)
```

<a id="sym-1674102"></a>

## boost::intrusive::derivation_value_traits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/derivation_value_traits.hpp, строка 58 · function

```
BOOST_INTRUSIVE_FORCEINLINE const_node_ptr boost::intrusive::derivation_value_traits::to_node_ptr(const_reference value)
```

Возвращает результат node_ptr с аргументами &value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–59

```
59 Возвращает node_ptr(&value)
```

<a id="sym-1674103"></a>

## boost::intrusive::derivation_value_traits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/derivation_value_traits.hpp, строка 61 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::derivation_value_traits::to_value_ptr(node_ptr n)
```

Границы Ctags · строки 61–64

```
63 Возвращает pointer_traits<pointer>::pointer_to(static_cast<reference>(*n))
```

<a id="sym-1674104"></a>

## boost::intrusive::derivation_value_traits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/derivation_value_traits.hpp, строка 66 · function

```
BOOST_INTRUSIVE_FORCEINLINE const_pointer boost::intrusive::derivation_value_traits::to_value_ptr(const_node_ptr n)
```

AST · строки 66–69

```
68 Возвращает pointer_traits<const_pointer>::pointer_to(static_cast<const_reference>(*n))
```

<a id="sym-1674105"></a>

## boost::intrusive::algo_pred_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 30 · function

```
bool boost::intrusive::algo_pred_equal::operator ()(const T & x,const T2 & y) const
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 30–31

```
31 Возвращает x == y
```

<a id="sym-1674106"></a>

## boost::intrusive::algo_pred_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 37 · function

```
bool boost::intrusive::algo_pred_less::operator ()(const T & x,const T2 & y) const
```

Результат определяет оператор < для левого операнда x и правого операнда y.

AST · строки 37–38

```
38 Возвращает x < y
```

<a id="sym-1674107"></a>

## boost::intrusive::algo_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 42 · function

```
bool boost::intrusive::algo_equal(InputIt1 first1,InputIt1 last1,InputIt2 first2,BinaryPredicate p)
```

AST · строки 42–50

```
44 Цикл — for (; first1 != last1; ++first1, ++first2)
45   Если (!p(*first1, *first2))
46     Возвращает false
49 Возвращает true
```

<a id="sym-1674108"></a>

## boost::intrusive::algo_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 53 · function

```
bool boost::intrusive::algo_equal(InputIt1 first1,InputIt1 last1,InputIt2 first2,InputIt2 last2,BinaryPredicate pred)
```

AST · строки 53–59

```
55 Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
56   Если (!pred(*first1, *first2))
57     Возвращает false
58 Возвращает first1 == last1 && first2 == last2
```

<a id="sym-1674109"></a>

## boost::intrusive::algo_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 62 · function

```
bool boost::intrusive::algo_equal(InputIt1 first1,InputIt1 last1,InputIt2 first2)
```

AST · строки 62–63

```
63 Возвращает (algo_equal)(first1, last1, first2, algo_pred_equal())
```

<a id="sym-1674110"></a>

## boost::intrusive::algo_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 66 · function

```
bool boost::intrusive::algo_equal(InputIt1 first1,InputIt1 last1,InputIt2 first2,InputIt2 last2)
```

AST · строки 66–67

```
67 Возвращает (algo_equal)(first1, last1, first2, last2, algo_pred_equal())
```

<a id="sym-1674111"></a>

## boost::intrusive::algo_lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 70 · function

```
bool boost::intrusive::algo_lexicographical_compare(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,BinaryPredicate pred)
```

AST · строки 70–80

```
74 Цикл с условием — while (first1 != last1)
75   Если (first2 == last2 || *first2 < *first1)
75     Возвращает false
76   Иначе
76     Если (pred(*first1, *first2))
76       Возвращает true
77   Операция — ++first1
77   Операция — ++first2
79 Возвращает (first2 != last2)
```

<a id="sym-1674112"></a>

## boost::intrusive::algo_lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/algorithm.hpp, строка 83 · function

```
bool boost::intrusive::algo_lexicographical_compare(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2)
```

AST · строки 83–85

```
85 Возвращает (algo_lexicographical_compare)(first1, last1, first2, last2, algo_pred_less())
```

<a id="sym-1674113"></a>

## boost::intrusive::any_list_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 52 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_list_node_traits::get_next(const_node_ptr n)
```

AST · строки 52–53

```
53 Возвращает n->node_ptr_1
```

<a id="sym-1674114"></a>

## boost::intrusive::any_list_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 55 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_list_node_traits::set_next(node_ptr n,node_ptr next)
```

Выполняет присваивание n->node_ptr_1 из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–56

```
56 Записывает в n->node_ptr_1 значение next
```

<a id="sym-1674115"></a>

## boost::intrusive::any_list_node_traits::get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 58 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_list_node_traits::get_previous(const_node_ptr n)
```

AST · строки 58–59

```
59 Возвращает n->node_ptr_2
```

<a id="sym-1674116"></a>

## boost::intrusive::any_list_node_traits::set_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 61 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_list_node_traits::set_previous(node_ptr n,node_ptr prev)
```

Выполняет присваивание n->node_ptr_2 из prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–62

```
62 Записывает в n->node_ptr_2 значение prev
```

<a id="sym-1674117"></a>

## boost::intrusive::any_slist_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 73 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_slist_node_traits::get_next(const_node_ptr n)
```

AST · строки 73–74

```
74 Возвращает n->node_ptr_1
```

<a id="sym-1674118"></a>

## boost::intrusive::any_slist_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 76 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_slist_node_traits::set_next(node_ptr n,node_ptr next)
```

Выполняет присваивание n->node_ptr_1 из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–77

```
77 Записывает в n->node_ptr_1 значение next
```

<a id="sym-1674119"></a>

## boost::intrusive::any_unordered_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 93 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_unordered_node_traits::get_next(const_node_ptr n)
```

AST · строки 93–94

```
94 Возвращает n->node_ptr_1
```

<a id="sym-1674120"></a>

## boost::intrusive::any_unordered_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 96 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_unordered_node_traits::set_next(node_ptr n,node_ptr next)
```

Выполняет присваивание n->node_ptr_1 из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–97

```
97 Записывает в n->node_ptr_1 значение next
```

<a id="sym-1674121"></a>

## boost::intrusive::any_unordered_node_traits::get_prev_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 99 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_unordered_node_traits::get_prev_in_group(const_node_ptr n)
```

AST · строки 99–100

```
100 Возвращает n->node_ptr_2
```

<a id="sym-1674122"></a>

## boost::intrusive::any_unordered_node_traits::set_prev_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 102 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_unordered_node_traits::set_prev_in_group(node_ptr n,node_ptr prev)
```

Выполняет присваивание n->node_ptr_2 из prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–103

```
103 Записывает в n->node_ptr_2 значение prev
```

<a id="sym-1674123"></a>

## boost::intrusive::any_unordered_node_traits::get_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 105 · function

```
BOOST_INTRUSIVE_FORCEINLINE std::size_t boost::intrusive::any_unordered_node_traits::get_hash(const_node_ptr n)
```

Границы Ctags · строки 105–106

```
106 Возвращает n->size_t_1
```

<a id="sym-1674124"></a>

## boost::intrusive::any_unordered_node_traits::set_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 108 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_unordered_node_traits::set_hash(node_ptr n,std::size_t h)
```

Выполняет присваивание n->size_t_1 из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–109

```
109 Записывает в n->size_t_1 значение h
```

<a id="sym-1674125"></a>

## boost::intrusive::any_rbtree_node_traits::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 122 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_rbtree_node_traits::get_parent(const_node_ptr n)
```

AST · строки 122–123

```
123 Возвращает n->node_ptr_1
```

<a id="sym-1674126"></a>

## boost::intrusive::any_rbtree_node_traits::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 125 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_rbtree_node_traits::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->node_ptr_1 из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–126

```
126 Записывает в n->node_ptr_1 значение p
```

<a id="sym-1674127"></a>

## boost::intrusive::any_rbtree_node_traits::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 128 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_rbtree_node_traits::get_left(const_node_ptr n)
```

AST · строки 128–129

```
129 Возвращает n->node_ptr_2
```

<a id="sym-1674128"></a>

## boost::intrusive::any_rbtree_node_traits::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 131 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_rbtree_node_traits::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->node_ptr_2 из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–132

```
132 Записывает в n->node_ptr_2 значение l
```

<a id="sym-1674129"></a>

## boost::intrusive::any_rbtree_node_traits::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 134 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_rbtree_node_traits::get_right(const_node_ptr n)
```

AST · строки 134–135

```
135 Возвращает n->node_ptr_3
```

<a id="sym-1674130"></a>

## boost::intrusive::any_rbtree_node_traits::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 137 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_rbtree_node_traits::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->node_ptr_3 из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–138

```
138 Записывает в n->node_ptr_3 значение r
```

<a id="sym-1674131"></a>

## boost::intrusive::any_rbtree_node_traits::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 140 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::any_rbtree_node_traits::get_color(const_node_ptr n)
```

AST · строки 140–141

```
141 Возвращает n->size_t_1
```

<a id="sym-1674132"></a>

## boost::intrusive::any_rbtree_node_traits::set_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 143 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_rbtree_node_traits::set_color(node_ptr n,color c)
```

Выполняет присваивание n->size_t_1 из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–144

```
144 Записывает в n->size_t_1 значение c
```

<a id="sym-1674133"></a>

## boost::intrusive::any_rbtree_node_traits::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 146 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::any_rbtree_node_traits::black()
```

AST · строки 146–147

```
147 Возвращает 0u
```

<a id="sym-1674134"></a>

## boost::intrusive::any_rbtree_node_traits::red

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 149 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::any_rbtree_node_traits::red()
```

AST · строки 149–150

```
150 Возвращает 1u
```

<a id="sym-1674135"></a>

## boost::intrusive::any_avltree_node_traits::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 163 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_avltree_node_traits::get_parent(const_node_ptr n)
```

AST · строки 163–164

```
164 Возвращает n->node_ptr_1
```

<a id="sym-1674136"></a>

## boost::intrusive::any_avltree_node_traits::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 166 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_avltree_node_traits::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->node_ptr_1 из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–167

```
167 Записывает в n->node_ptr_1 значение p
```

<a id="sym-1674137"></a>

## boost::intrusive::any_avltree_node_traits::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 169 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_avltree_node_traits::get_left(const_node_ptr n)
```

AST · строки 169–170

```
170 Возвращает n->node_ptr_2
```

<a id="sym-1674138"></a>

## boost::intrusive::any_avltree_node_traits::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 172 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_avltree_node_traits::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->node_ptr_2 из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–173

```
173 Записывает в n->node_ptr_2 значение l
```

<a id="sym-1674139"></a>

## boost::intrusive::any_avltree_node_traits::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 175 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_avltree_node_traits::get_right(const_node_ptr n)
```

AST · строки 175–176

```
176 Возвращает n->node_ptr_3
```

<a id="sym-1674140"></a>

## boost::intrusive::any_avltree_node_traits::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 178 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_avltree_node_traits::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->node_ptr_3 из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–179

```
179 Записывает в n->node_ptr_3 значение r
```

<a id="sym-1674141"></a>

## boost::intrusive::any_avltree_node_traits::get_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 181 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::any_avltree_node_traits::get_balance(const_node_ptr n)
```

AST · строки 181–182

```
182 Возвращает n->size_t_1
```

<a id="sym-1674142"></a>

## boost::intrusive::any_avltree_node_traits::set_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 184 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_avltree_node_traits::set_balance(node_ptr n,balance b)
```

Выполняет присваивание n->size_t_1 из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–185

```
185 Записывает в n->size_t_1 значение b
```

<a id="sym-1674143"></a>

## boost::intrusive::any_avltree_node_traits::negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 187 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::any_avltree_node_traits::negative()
```

AST · строки 187–188

```
188 Возвращает 0u
```

<a id="sym-1674144"></a>

## boost::intrusive::any_avltree_node_traits::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 190 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::any_avltree_node_traits::zero()
```

AST · строки 190–191

```
191 Возвращает 1u
```

<a id="sym-1674145"></a>

## boost::intrusive::any_avltree_node_traits::positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 193 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::any_avltree_node_traits::positive()
```

AST · строки 193–194

```
194 Возвращает 2u
```

<a id="sym-1674146"></a>

## boost::intrusive::any_tree_node_traits::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 205 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_tree_node_traits::get_parent(const_node_ptr n)
```

AST · строки 205–206

```
206 Возвращает n->node_ptr_1
```

<a id="sym-1674147"></a>

## boost::intrusive::any_tree_node_traits::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 208 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_tree_node_traits::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->node_ptr_1 из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–209

```
209 Записывает в n->node_ptr_1 значение p
```

<a id="sym-1674148"></a>

## boost::intrusive::any_tree_node_traits::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 211 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_tree_node_traits::get_left(const_node_ptr n)
```

AST · строки 211–212

```
212 Возвращает n->node_ptr_2
```

<a id="sym-1674149"></a>

## boost::intrusive::any_tree_node_traits::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 214 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_tree_node_traits::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->node_ptr_2 из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–215

```
215 Записывает в n->node_ptr_2 значение l
```

<a id="sym-1674150"></a>

## boost::intrusive::any_tree_node_traits::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 217 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::any_tree_node_traits::get_right(const_node_ptr n)
```

AST · строки 217–218

```
218 Возвращает n->node_ptr_3
```

<a id="sym-1674151"></a>

## boost::intrusive::any_tree_node_traits::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 220 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::any_tree_node_traits::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->node_ptr_3 из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–221

```
221 Записывает в n->node_ptr_3 значение r
```

<a id="sym-1674152"></a>

## boost::intrusive::any_algorithms::function_not_available_for_any_hooks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 237 · function

```
void boost::intrusive::any_algorithms::function_not_available_for_any_hooks(typename detail::enable_if<detail::is_same<T,bool>>::type)
```

AST · строки 237–238

```
238 Пустое тело функции.
```

<a id="sym-1674153"></a>

## boost::intrusive::any_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 255 · function

```
void boost::intrusive::any_algorithms::init(node_ptr n)
```

AST · строки 255–256

```
256 Записывает в n->node_ptr_1 значение node_ptr()
```

<a id="sym-1674154"></a>

## boost::intrusive::any_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 263 · function

```
bool boost::intrusive::any_algorithms::inited(const_node_ptr n)
```

Возвращает результат применения оператора ! к n->node_ptr_1.

AST · строки 263–264

```
264 Возвращает !n->node_ptr_1
```

<a id="sym-1674155"></a>

## boost::intrusive::any_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 266 · function

```
bool boost::intrusive::any_algorithms::unique(const_node_ptr n)
```

Возвращает результат применения оператора ! к n->node_ptr_1.

AST · строки 266–267

```
267 Возвращает !n->node_ptr_1
```

<a id="sym-1674156"></a>

## boost::intrusive::any_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 269 · function

```
void boost::intrusive::any_algorithms::unlink(node_ptr)
```

AST · строки 269–273

```
272 Вызывает any_algorithms<VoidPointer>::template function_not_available_for_any_hooks<node_ptr>()
```

<a id="sym-1674157"></a>

## boost::intrusive::any_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/any_node_and_algorithms.hpp, строка 275 · function

```
void boost::intrusive::any_algorithms::swap_nodes(node_ptr,node_ptr)
```

AST · строки 275–280

```
279 Вызывает any_algorithms<VoidPointer>::template function_not_available_for_any_hooks<node_ptr>()
```

<a id="sym-1674158"></a>

## boost::intrusive::detail::array_initializer::array_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/array_initializer.hpp, строка 54 · function

```
boost::intrusive::detail::array_initializer::array_initializer(const CommonInitializer & init)
```

AST с фрагментами · строки 54–72

```
56 Объявляет — char *init_buf = (char*)rawbuf;
57 Объявляет — std::size_t i = 0;
58 Операция — BOOST_INTRUSIVE_TRY{ for(; i != N; ++i){ ::new(init_buf, boost_move_new_t()) T(init); init_buf += sizeof(T); } }
64 Вложенное определение — BOOST_INTRUSIVE_CATCH(...){
71 Операция — BOOST_INTRUSIVE_CATCH_END
```

<a id="sym-1674159"></a>

## boost::intrusive::detail::array_initializer::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/array_initializer.hpp, строка 74 · function

```
boost::intrusive::detail::array_initializer::operator T*()
```

Границы Ctags · строки 74–75

```
75 Возвращает (T*)(rawbuf)
```

<a id="sym-1674160"></a>

## boost::intrusive::detail::array_initializer::operator const T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/array_initializer.hpp, строка 77 · function

```
boost::intrusive::detail::array_initializer::operator const T*() const
```

Границы Ctags · строки 77–78

```
78 Возвращает (const T*)(rawbuf)
```

<a id="sym-1674161"></a>

## boost::intrusive::detail::array_initializer::~array_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/array_initializer.hpp, строка 80 · function

```
boost::intrusive::detail::array_initializer::~array_initializer()
```

AST · строки 80–87

```
82 Объявляет — char *init_buf = (char*)rawbuf + N*sizeof(T);
83 Цикл — for(std::size_t i = 0; i != N; ++i)
84   Обновляет init_buf операцией -= с sizeof(T)
85   Вызывает move_detail::force_ptr<T*>(init_buf)->~T()
```

<a id="sym-1674162"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 72 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_parent(const_node_ptr n)
```

AST · строки 72–73

```
73 Возвращает n->parent_
```

<a id="sym-1674163"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 75 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_parent(node_ptr n)
```

AST · строки 75–76

```
76 Возвращает n->parent_
```

<a id="sym-1674164"></a>

## boost::intrusive::default_avltree_node_traits_impl::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 78 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_avltree_node_traits_impl::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->parent_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–79

```
79 Записывает в n->parent_ значение p
```

<a id="sym-1674165"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 81 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_left(const_node_ptr n)
```

AST · строки 81–82

```
82 Возвращает n->left_
```

<a id="sym-1674166"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 84 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_left(node_ptr n)
```

AST · строки 84–85

```
85 Возвращает n->left_
```

<a id="sym-1674167"></a>

## boost::intrusive::default_avltree_node_traits_impl::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 87 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_avltree_node_traits_impl::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->left_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–88

```
88 Записывает в n->left_ значение l
```

<a id="sym-1674168"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 90 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_right(const_node_ptr n)
```

AST · строки 90–91

```
91 Возвращает n->right_
```

<a id="sym-1674169"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 93 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_avltree_node_traits_impl::get_right(node_ptr n)
```

AST · строки 93–94

```
94 Возвращает n->right_
```

<a id="sym-1674170"></a>

## boost::intrusive::default_avltree_node_traits_impl::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 96 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_avltree_node_traits_impl::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->right_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–97

```
97 Записывает в n->right_ значение r
```

<a id="sym-1674171"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 99 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::default_avltree_node_traits_impl::get_balance(const_node_ptr n)
```

AST · строки 99–100

```
100 Возвращает n->balance_
```

<a id="sym-1674172"></a>

## boost::intrusive::default_avltree_node_traits_impl::get_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 102 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::default_avltree_node_traits_impl::get_balance(node_ptr n)
```

AST · строки 102–103

```
103 Возвращает n->balance_
```

<a id="sym-1674173"></a>

## boost::intrusive::default_avltree_node_traits_impl::set_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 105 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_avltree_node_traits_impl::set_balance(node_ptr n,balance b)
```

Выполняет присваивание n->balance_ из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–106

```
106 Записывает в n->balance_ значение b
```

<a id="sym-1674174"></a>

## boost::intrusive::default_avltree_node_traits_impl::negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 108 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::default_avltree_node_traits_impl::negative()
```

AST · строки 108–109

```
109 Возвращает node::negative_t
```

<a id="sym-1674175"></a>

## boost::intrusive::default_avltree_node_traits_impl::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 111 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::default_avltree_node_traits_impl::zero()
```

AST · строки 111–112

```
112 Возвращает node::zero_t
```

<a id="sym-1674176"></a>

## boost::intrusive::default_avltree_node_traits_impl::positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 114 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::default_avltree_node_traits_impl::positive()
```

AST · строки 114–115

```
115 Возвращает node::positive_t
```

<a id="sym-1674177"></a>

## boost::intrusive::compact_avltree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 130 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_avltree_node_traits_impl::get_parent(const_node_ptr n)
```

Возвращает результат ptr_bit::get_pointer с аргументами n->parent_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–131

```
131 Возвращает ptr_bit::get_pointer(n->parent_)
```

<a id="sym-1674178"></a>

## boost::intrusive::compact_avltree_node_traits_impl::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 133 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_avltree_node_traits_impl::set_parent(node_ptr n,node_ptr p)
```

Передаёт управление ptr_bit::set_pointer с аргументами n->parent_, p. Сам вызов записан как отдельная инструкция.

AST · строки 133–134

```
134 Вызывает ptr_bit::set_pointer(n->parent_, p)
```

<a id="sym-1674179"></a>

## boost::intrusive::compact_avltree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 136 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_avltree_node_traits_impl::get_left(const_node_ptr n)
```

AST · строки 136–137

```
137 Возвращает n->left_
```

<a id="sym-1674180"></a>

## boost::intrusive::compact_avltree_node_traits_impl::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 139 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_avltree_node_traits_impl::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->left_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–140

```
140 Записывает в n->left_ значение l
```

<a id="sym-1674181"></a>

## boost::intrusive::compact_avltree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 142 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_avltree_node_traits_impl::get_right(const_node_ptr n)
```

AST · строки 142–143

```
143 Возвращает n->right_
```

<a id="sym-1674182"></a>

## boost::intrusive::compact_avltree_node_traits_impl::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 145 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_avltree_node_traits_impl::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->right_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–146

```
146 Записывает в n->right_ значение r
```

<a id="sym-1674183"></a>

## boost::intrusive::compact_avltree_node_traits_impl::get_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 148 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::compact_avltree_node_traits_impl::get_balance(const_node_ptr n)
```

AST · строки 148–149

```
149 Возвращает (balance)ptr_bit::get_bits(n->parent_)
```

<a id="sym-1674184"></a>

## boost::intrusive::compact_avltree_node_traits_impl::set_balance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 151 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_avltree_node_traits_impl::set_balance(node_ptr n,balance b)
```

AST · строки 151–152

```
152 Вызывает ptr_bit::set_bits(n->parent_, (std::size_t)b)
```

<a id="sym-1674185"></a>

## boost::intrusive::compact_avltree_node_traits_impl::negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 154 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::compact_avltree_node_traits_impl::negative()
```

AST · строки 154–155

```
155 Возвращает node::negative_t
```

<a id="sym-1674186"></a>

## boost::intrusive::compact_avltree_node_traits_impl::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 157 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::compact_avltree_node_traits_impl::zero()
```

AST · строки 157–158

```
158 Возвращает node::zero_t
```

<a id="sym-1674187"></a>

## boost::intrusive::compact_avltree_node_traits_impl::positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/avltree_node.hpp, строка 160 · function

```
BOOST_INTRUSIVE_FORCEINLINE balance boost::intrusive::compact_avltree_node_traits_impl::positive()
```

AST · строки 160–161

```
161 Возвращает node::positive_t
```

<a id="sym-1674188"></a>

## boost::intrusive::bstree_algorithms_base::next_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 45 · function

```
node_ptr boost::intrusive::bstree_algorithms_base::next_node(node_ptr n)
```

AST · строки 45–59

```
47 Объявляет — node_ptr const n_right(NodeTraits::get_right(n));
48 Если (n_right)
49   Возвращает minimum(n_right)
51 Иначе
52   Объявляет — node_ptr p(NodeTraits::get_parent(n));
53   Цикл с условием — while(n == NodeTraits::get_right(p))
54     Записывает в n значение p
55     Записывает в p значение NodeTraits::get_parent(p)
57   Возвращает NodeTraits::get_right(n) != p ? p : n
```

<a id="sym-1674189"></a>

## boost::intrusive::bstree_algorithms_base::prev_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 68 · function

```
node_ptr boost::intrusive::bstree_algorithms_base::prev_node(node_ptr n)
```

AST · строки 68–85

```
70 Если (is_header(n))
71   Возвращает NodeTraits::get_right(n)
73 Иначе
73   Если (NodeTraits::get_left(n))
74     Возвращает maximum(NodeTraits::get_left(n))
76   Иначе
77     Объявляет — node_ptr p(n);
78     Объявляет — node_ptr x = NodeTraits::get_parent(p);
79     Цикл с условием — while(p == NodeTraits::get_left(x))
80       Записывает в p значение x
81       Записывает в x значение NodeTraits::get_parent(x)
83     Возвращает x
```

<a id="sym-1674190"></a>

## boost::intrusive::bstree_algorithms_base::minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 94 · function

```
node_ptr boost::intrusive::bstree_algorithms_base::minimum(node_ptr n)
```

AST · строки 94–102

```
96 Цикл — for(node_ptr p_left = NodeTraits::get_left(n) ;p_left ;p_left = NodeTraits::get_left(n))
99   Записывает в n значение p_left
101 Возвращает n
```

<a id="sym-1674191"></a>

## boost::intrusive::bstree_algorithms_base::maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 111 · function

```
node_ptr boost::intrusive::bstree_algorithms_base::maximum(node_ptr n)
```

AST · строки 111–119

```
113 Цикл — for(node_ptr p_right = NodeTraits::get_right(n) ;p_right ;p_right = NodeTraits::get_right(n))
116   Записывает в n значение p_right
118 Возвращает n
```

<a id="sym-1674192"></a>

## boost::intrusive::bstree_algorithms_base::is_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 128 · function

```
bool boost::intrusive::bstree_algorithms_base::is_header(const_node_ptr p)
```

AST · строки 128–143

```
130 Объявляет — node_ptr p_left (NodeTraits::get_left(p));
131 Объявляет — node_ptr p_right(NodeTraits::get_right(p));
132 Если (!NodeTraits::get_parent(p) || //Header condition when empty tree (p_left && p_right && //Header always has leftmost and rightmost (p_left == p_right || //Header condition when only node (NodeTraits::get_parent(p_left) != p || NodeTraits::get_parent(p_right) != p )) //When tree size > 1 headers can't be leftmost's //and rightmost's parent ))
140   Возвращает true
142 Возвращает false
```

<a id="sym-1674193"></a>

## boost::intrusive::bstree_algorithms_base::get_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/bstree_algorithms_base.hpp, строка 152 · function

```
node_ptr boost::intrusive::bstree_algorithms_base::get_header(const_node_ptr n)
```

AST · строки 152–176

```
154 Объявляет — node_ptr nn(detail::uncast(n));
155 Объявляет — node_ptr p(NodeTraits::get_parent(n));
157 Если (p)
159   Объявляет — node_ptr pp(NodeTraits::get_parent(p));
162   Если (nn != pp)
163     Тело цикла — do
164       Записывает в nn значение p
165       Записывает в p значение pp
166       Записывает в pp значение NodeTraits::get_parent(pp)
163     Условие продолжения — (nn != pp)
168     Записывает в nn значение p
171   Иначе
171     Если (!bstree_algorithms_base::is_header(nn))
172       Записывает в nn значение p
175 Возвращает nn
```

<a id="sym-1674194"></a>

## boost::intrusive::detail::common_slist_algorithms::get_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 43 · function

```
node_ptr boost::intrusive::detail::common_slist_algorithms::get_previous_node(node_ptr p,node_ptr this_node)
```

AST · строки 43–53

```
45 Цикл — for( node_ptr p_next ; this_node != (p_next = NodeTraits::get_next(p)) ; p = p_next)
50   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(p)
52 Возвращает p
```

<a id="sym-1674195"></a>

## boost::intrusive::detail::common_slist_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 55 · function

```
void boost::intrusive::detail::common_slist_algorithms::init(node_ptr this_node)
```

AST · строки 55–56

```
56 Вызывает NodeTraits::set_next(this_node, node_ptr())
```

<a id="sym-1674196"></a>

## boost::intrusive::detail::common_slist_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 58 · function

```
bool boost::intrusive::detail::common_slist_algorithms::unique(const_node_ptr this_node)
```

AST · строки 58–62

```
60 Объявляет — node_ptr next = NodeTraits::get_next(this_node);
61 Возвращает !next || next == this_node
```

<a id="sym-1674197"></a>

## boost::intrusive::detail::common_slist_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 64 · function

```
bool boost::intrusive::detail::common_slist_algorithms::inited(const_node_ptr this_node)
```

AST · строки 64–65

```
65 Возвращает !NodeTraits::get_next(this_node)
```

<a id="sym-1674198"></a>

## boost::intrusive::detail::common_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 67 · function

```
void boost::intrusive::detail::common_slist_algorithms::unlink_after(node_ptr prev_node)
```

AST · строки 67–71

```
69 Объявляет — const_node_ptr this_node(NodeTraits::get_next(prev_node));
70 Вызывает NodeTraits::set_next(prev_node, NodeTraits::get_next(this_node))
```

<a id="sym-1674199"></a>

## boost::intrusive::detail::common_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 73 · function

```
void boost::intrusive::detail::common_slist_algorithms::unlink_after(node_ptr prev_node,node_ptr last_node)
```

Передаёт управление NodeTraits::set_next с аргументами prev_node, last_node. Сам вызов записан как отдельная инструкция.

AST · строки 73–74

```
74 Вызывает NodeTraits::set_next(prev_node, last_node)
```

<a id="sym-1674200"></a>

## boost::intrusive::detail::common_slist_algorithms::link_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 76 · function

```
void boost::intrusive::detail::common_slist_algorithms::link_after(node_ptr prev_node,node_ptr this_node)
```

AST · строки 76–80

```
78 Вызывает NodeTraits::set_next(this_node, NodeTraits::get_next(prev_node))
79 Вызывает NodeTraits::set_next(prev_node, this_node)
```

<a id="sym-1674201"></a>

## boost::intrusive::detail::common_slist_algorithms::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 82 · function

```
void boost::intrusive::detail::common_slist_algorithms::incorporate_after(node_ptr bp,node_ptr b,node_ptr be)
```

AST · строки 82–87

```
84 Объявляет — node_ptr p(NodeTraits::get_next(bp));
85 Вызывает NodeTraits::set_next(bp, b)
86 Вызывает NodeTraits::set_next(be, p)
```

<a id="sym-1674202"></a>

## boost::intrusive::detail::common_slist_algorithms::transfer_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 89 · function

```
void boost::intrusive::detail::common_slist_algorithms::transfer_after(node_ptr bp,node_ptr bb,node_ptr be)
```

AST · строки 89–99

```
91 Если (bp != bb && bp != be && bb != be)
92   Объявляет — node_ptr next_b = NodeTraits::get_next(bb);
93   Объявляет — node_ptr next_e = NodeTraits::get_next(be);
94   Объявляет — node_ptr next_p = NodeTraits::get_next(bp);
95   Вызывает NodeTraits::set_next(bb, next_e)
96   Вызывает NodeTraits::set_next(be, next_p)
97   Вызывает NodeTraits::set_next(bp, next_b)
```

<a id="sym-1674203"></a>

## boost::intrusive::detail::common_slist_algorithms::stable_partition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 110 · function

```
void boost::intrusive::detail::common_slist_algorithms::stable_partition(node_ptr before_beg,node_ptr end,Pred pred,stable_partition_info & info)
```

AST с фрагментами · строки 110–161

```
112 Объявляет — node_ptr bcur = before_beg;
113 Объявляет — node_ptr cur = node_traits::get_next(bcur);
114 Объявляет — node_ptr new_f = end;
116 Объявляет — std::size_t num1 = 0, num2 = 0;
117 Цикл с условием — while(cur != end)
118   Если (pred(cur))
119     Операция — ++num1
120     Записывает в bcur значение cur
121     Записывает в cur значение node_traits::get_next(cur)
123   Иначе
124     Операция — ++num2
125     Объявляет — node_ptr last_to_remove = bcur;
126     Записывает в new_f значение cur
127     Записывает в bcur значение cur
128     Записывает в cur значение node_traits::get_next(cur)
129     Операция — BOOST_INTRUSIVE_TRY{ //Main loop while(cur != end){ if(pred(cur)){ //Might throw ++num1; //Process current node node_traits::set_next(last_to_remove, cur); last_to_remove = cur; node_ptr nxt = node_traits::get_next(cur); node_traits::set_next(bcur, nxt); cur = nxt; } else{ ++num2; bcur = cur; cur = node_traits::get_next(cur); } } }
148     Вложенное определение — BOOST_INTRUSIVE_CATCH(...){
152     Объявляет — BOOST_INTRUSIVE_CATCH_END node_traits::set_next(last_to_remove, new_f);
154     Выходит из ближайшего цикла или switch — break;
157 Записывает в info.num_1st_partition значение num1
158 Записывает в info.num_2nd_partition значение num2
159 Записывает в info.beg_2st_partition значение new_f
160 Записывает в info.new_last_node значение bcur
```

<a id="sym-1674204"></a>

## boost::intrusive::detail::common_slist_algorithms::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 170 · function

```
std::size_t boost::intrusive::detail::common_slist_algorithms::distance(const_node_ptr f,const_node_ptr l)
```

AST · строки 170–179

```
172 Объявляет — const_node_ptr i(f);
173 Объявляет — std::size_t result = 0;
174 Цикл с условием — while(i != l)
175   Записывает в i значение NodeTraits::get_next(i)
176   Операция — ++result
178 Возвращает result
```

<a id="sym-1674205"></a>

## boost::intrusive::detail::common_slist_algorithms::unlink_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 194 · function

```
std::size_t boost::intrusive::detail::common_slist_algorithms::unlink_after_and_dispose(node_ptr bb,node_ptr e,Disposer disposer)
```

AST · строки 194–206

```
196 Объявляет — std::size_t n = 0u;
197 Объявляет — node_ptr i = node_traits::get_next(bb);
198 Цикл с условием — while (i != e)
199   Объявляет — node_ptr to_erase(i);
200   Записывает в i значение node_traits::get_next(i)
201   Вызывает disposer(to_erase)
202   Операция — ++n
204 Вызывает node_traits::set_next(bb, e)
205 Возвращает n
```

<a id="sym-1674206"></a>

## boost::intrusive::detail::common_slist_algorithms::unlink_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 219 · function

```
void boost::intrusive::detail::common_slist_algorithms::unlink_after_and_dispose(node_ptr bb,Disposer disposer)
```

AST · строки 219–224

```
221 Объявляет — node_ptr i = node_traits::get_next(bb);
222 Вызывает node_traits::set_next(bb, node_traits::get_next(i))
223 Вызывает disposer(i)
```

<a id="sym-1674207"></a>

## boost::intrusive::detail::common_slist_algorithms::detach_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/common_slist_algorithms.hpp, строка 237 · function

```
std::size_t boost::intrusive::detail::common_slist_algorithms::detach_and_dispose(node_ptr p,Disposer disposer)
```

AST · строки 237–248

```
239 Объявляет — std::size_t n = 0;
240 Объявляет — node_ptr i = node_traits::get_next(p);
241 Цикл с условием — while ( i != p || i != node_ptr() )
242   Объявляет — node_ptr to_erase(i);
243   Записывает в i значение node_traits::get_next(i)
244   Вызывает disposer(to_erase)
246 Вызывает node_traits::set_next(p, i)
247 Возвращает n
```

<a id="sym-1674208"></a>

## boost::intrusive::detail::default_header_holder::default_header_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/default_header_holder.hpp, строка 41 · function

```
boost::intrusive::detail::default_header_holder::default_header_holder()
```

AST · строки 41–41

```
41 Инициализирует — : node()
41 Пустое тело функции.
```

<a id="sym-1674209"></a>

## boost::intrusive::detail::default_header_holder::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/default_header_holder.hpp, строка 43 · function

```
const_node_ptr boost::intrusive::detail::default_header_holder::get_node() const
```

AST · строки 43–44

```
44 Возвращает pointer_traits< const_node_ptr >::pointer_to(*static_cast< const node* >(this))
```

<a id="sym-1674210"></a>

## boost::intrusive::detail::default_header_holder::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/default_header_holder.hpp, строка 46 · function

```
node_ptr boost::intrusive::detail::default_header_holder::get_node()
```

AST · строки 46–47

```
47 Возвращает pointer_traits< node_ptr >::pointer_to(*static_cast< node* >(this))
```

<a id="sym-1674211"></a>

## boost::intrusive::detail::default_header_holder::get_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/default_header_holder.hpp, строка 50 · function

```
default_header_holder * boost::intrusive::detail::default_header_holder::get_holder(node_ptr p)
```

AST · строки 50–51

```
51 Возвращает static_cast< default_header_holder* >(boost::movelib::to_raw_pointer(p))
```

<a id="sym-1674212"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 169 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder()
```

AST · строки 169–171

```
170 Инициализирует — : t_()
171 Пустое тело функции.
```

<a id="sym-1674213"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 173 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(const T & t)
```

AST · строки 173–175

```
174 Инициализирует — : t_(t)
175 Пустое тело функции.
```

<a id="sym-1674214"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 177 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_RV_REF (T)t)
```

AST · строки 177–179

```
178 Инициализирует — : t_(::boost::move(t))
179 Пустое тело функции.
```

<a id="sym-1674215"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 182 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_FWD_REF (Arg1)arg1,BOOST_FWD_REF (Arg2)arg2)
```

AST · строки 182–184

```
183 Инициализирует — : t_(::boost::forward<Arg1>(arg1), ::boost::forward<Arg2>(arg2))
184 Пустое тело функции.
```

<a id="sym-1674216"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 186 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(const ebo_functor_holder & x)
```

AST · строки 186–188

```
187 Инициализирует — : t_(x.t_)
188 Пустое тело функции.
```

<a id="sym-1674217"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 190 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_RV_REF (ebo_functor_holder)x)
```

AST · строки 190–192

```
191 Инициализирует — : t_(x.t_)
192 Пустое тело функции.
```

<a id="sym-1674218"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 194 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_COPY_ASSIGN_REF (ebo_functor_holder)x)
```

Границы Ctags · строки 194–198

```
196 Записывает в this->get() значение x.get()
197 Возвращает *this
```

<a id="sym-1674219"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 200 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_RV_REF (ebo_functor_holder)x)
```

Границы Ctags · строки 200–204

```
202 Записывает в this->get() значение ::boost::move(x.get())
203 Возвращает *this
```

<a id="sym-1674220"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 206 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(const T & x)
```

Границы Ctags · строки 206–210

```
208 Записывает в this->get() значение x
209 Возвращает *this
```

<a id="sym-1674221"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 212 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_RV_REF (T)x)
```

Границы Ctags · строки 212–216

```
214 Записывает в this->get() значение ::boost::move(x)
215 Возвращает *this
```

<a id="sym-1674222"></a>

## boost::intrusive::detail::ebo_functor_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 218 · function

```
T & boost::intrusive::detail::ebo_functor_holder::get()
```

Границы Ctags · строки 218–218

```
218 Возвращает t_
```

<a id="sym-1674223"></a>

## boost::intrusive::detail::ebo_functor_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 219 · function

```
const T & boost::intrusive::detail::ebo_functor_holder::get() const
```

Границы Ctags · строки 219–219

```
219 Возвращает t_
```

<a id="sym-1674224"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 234 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder()
```

AST · строки 234–236

```
235 Инициализирует — : T()
236 Пустое тело функции.
```

<a id="sym-1674225"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 238 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(const T & t)
```

AST · строки 238–240

```
239 Инициализирует — : T(t)
240 Пустое тело функции.
```

<a id="sym-1674226"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 242 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_RV_REF (T)t)
```

AST · строки 242–244

```
243 Инициализирует — : T(::boost::move(t))
244 Пустое тело функции.
```

<a id="sym-1674227"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 247 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_FWD_REF (Arg1)arg1,BOOST_FWD_REF (Arg2)arg2)
```

AST · строки 247–249

```
248 Инициализирует — : T(::boost::forward<Arg1>(arg1), ::boost::forward<Arg2>(arg2))
249 Пустое тело функции.
```

<a id="sym-1674228"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 251 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(const ebo_functor_holder & x)
```

AST · строки 251–253

```
252 Инициализирует — : T(static_cast<const T&>(x))
253 Пустое тело функции.
```

<a id="sym-1674229"></a>

## boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 255 · function

```
boost::intrusive::detail::ebo_functor_holder::ebo_functor_holder(BOOST_RV_REF (ebo_functor_holder)x)
```

AST · строки 255–257

```
256 Инициализирует — : T(BOOST_MOVE_BASE(T, x))
257 Пустое тело функции.
```

<a id="sym-1674230"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 259 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_COPY_ASSIGN_REF (ebo_functor_holder)x)
```

Границы Ctags · строки 259–264

```
261 Объявляет — const ebo_functor_holder&r = x;
262 Записывает в this->get() значение r
263 Возвращает *this
```

<a id="sym-1674231"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 266 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_RV_REF (ebo_functor_holder)x)
```

Границы Ctags · строки 266–270

```
268 Записывает в this->get() значение ::boost::move(x.get())
269 Возвращает *this
```

<a id="sym-1674232"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 272 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(const T & x)
```

Границы Ctags · строки 272–276

```
274 Записывает в this->get() значение x
275 Возвращает *this
```

<a id="sym-1674233"></a>

## boost::intrusive::detail::ebo_functor_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 278 · function

```
ebo_functor_holder & boost::intrusive::detail::ebo_functor_holder::operator =(BOOST_RV_REF (T)x)
```

Границы Ctags · строки 278–282

```
280 Записывает в this->get() значение ::boost::move(x)
281 Возвращает *this
```

<a id="sym-1674234"></a>

## boost::intrusive::detail::ebo_functor_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 284 · function

```
T & boost::intrusive::detail::ebo_functor_holder::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 284–284

```
284 Возвращает *this
```

<a id="sym-1674235"></a>

## boost::intrusive::detail::ebo_functor_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/ebo_functor_holder.hpp, строка 285 · function

```
const T & boost::intrusive::detail::ebo_functor_holder::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 285–285

```
285 Возвращает *this
```

<a id="sym-1674236"></a>

## boost::intrusive::detail::empty_node_checker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/empty_node_checker.hpp, строка 37 · function

```
void boost::intrusive::detail::empty_node_checker::operator () (const_node_ptr,const return_type &,const return_type &,return_type &)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1674237"></a>

## boost::intrusive::detail::equal_to_value::equal_to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/equal_to_value.hpp, строка 38 · function

```
boost::intrusive::detail::equal_to_value::equal_to_value(ConstReference t)
```

AST · строки 38–40

```
39 Инициализирует — : t_(t)
40 Пустое тело функции.
```

<a id="sym-1674238"></a>

## boost::intrusive::detail::equal_to_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/equal_to_value.hpp, строка 42 · function

```
bool boost::intrusive::detail::equal_to_value::operator ()(ConstReference t) const
```

Результат определяет оператор == для левого операнда t_ и правого операнда t.

AST · строки 42–43

```
43 Возвращает t_ == t
```

<a id="sym-1674239"></a>

## boost::intrusive::detail::exception_disposer::exception_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/exception_disposer.hpp, строка 36 · prototype

```
boost::intrusive::detail::exception_disposer::exception_disposer(const exception_disposer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674240"></a>

## boost::intrusive::detail::exception_disposer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/exception_disposer.hpp, строка 37 · prototype

```
exception_disposer & boost::intrusive::detail::exception_disposer::operator =(const exception_disposer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674241"></a>

## boost::intrusive::detail::exception_disposer::exception_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/exception_disposer.hpp, строка 40 · function

```
boost::intrusive::detail::exception_disposer::exception_disposer(Container & cont,Disposer & disp)
```

AST · строки 40–42

```
41 Инициализирует — : cont_(&cont), disp_(disp)
42 Пустое тело функции.
```

<a id="sym-1674242"></a>

## boost::intrusive::detail::exception_disposer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/exception_disposer.hpp, строка 44 · function

```
void boost::intrusive::detail::exception_disposer::release()
```

Выполняет присваивание cont_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–45

```
45 Записывает в cont_ значение 0
```

<a id="sym-1674243"></a>

## boost::intrusive::detail::exception_disposer::~exception_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/exception_disposer.hpp, строка 47 · function

```
boost::intrusive::detail::exception_disposer::~exception_disposer()
```

AST · строки 47–52

```
49 Если (cont_)
50   Вызывает cont_->clear_and_dispose(disp_)
```

<a id="sym-1674244"></a>

## boost::intrusive::detail::destructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 43 · function

```
void boost::intrusive::detail::destructor_impl(Hook & hook,detail::link_dispatch<safe_link>)
```

AST · строки 43–48

```
47 Операция — (void)hook
47 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DESTRUCTOR_ASSERT(!hook.is_linked())
```

<a id="sym-1674245"></a>

## boost::intrusive::detail::destructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 51 · function

```
void boost::intrusive::detail::destructor_impl(Hook & hook,detail::link_dispatch<auto_unlink>)
```

Передаёт управление hook.unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–52

```
52 Вызывает hook.unlink()
```

<a id="sym-1674246"></a>

## boost::intrusive::detail::destructor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 55 · function

```
void boost::intrusive::detail::destructor_impl(Hook &,detail::link_dispatch<normal_link>)
```

AST · строки 55–56

```
56 Пустое тело функции.
```

<a id="sym-1674247"></a>

## boost::intrusive::generic_hook::this_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 163 · function

```
node_ptr boost::intrusive::generic_hook::this_ptr()
```

Границы Ctags · строки 163–164

```
164 Возвращает pointer_traits<node_ptr>::pointer_to(static_cast<node&>(*this))
```

<a id="sym-1674248"></a>

## boost::intrusive::generic_hook::this_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 166 · function

```
const_node_ptr boost::intrusive::generic_hook::this_ptr() const
```

AST · строки 166–167

```
167 Возвращает pointer_traits<const_node_ptr>::pointer_to(static_cast<const node&>(*this))
```

<a id="sym-1674249"></a>

## boost::intrusive::generic_hook::generic_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 172 · function

```
boost::intrusive::generic_hook::generic_hook()
```

AST · строки 172–177

```
174 Если (hooktags::safemode_or_autounlink)
175   Вызывает node_algorithms::init(this->this_ptr())
```

<a id="sym-1674250"></a>

## boost::intrusive::generic_hook::generic_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 179 · function

```
boost::intrusive::generic_hook::generic_hook(const generic_hook &)
```

AST · строки 179–184

```
181 Если (hooktags::safemode_or_autounlink)
182   Вызывает node_algorithms::init(this->this_ptr())
```

<a id="sym-1674251"></a>

## boost::intrusive::generic_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 186 · function

```
generic_hook & boost::intrusive::generic_hook::operator =(const generic_hook &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 186–187

```
187 Возвращает *this
```

<a id="sym-1674252"></a>

## boost::intrusive::generic_hook::~generic_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 189 · function

```
boost::intrusive::generic_hook::~generic_hook()
```

AST · строки 189–193

```
191 Вызывает destructor_impl (*this, detail::link_dispatch<hooktags::link_mode>())
```

<a id="sym-1674253"></a>

## boost::intrusive::generic_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 195 · function

```
void boost::intrusive::generic_hook::swap_nodes(generic_hook & other)
```

AST · строки 195–199

```
197 Вызывает node_algorithms::swap_nodes (this->this_ptr(), other.this_ptr())
```

<a id="sym-1674254"></a>

## boost::intrusive::generic_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 201 · function

```
bool boost::intrusive::generic_hook::is_linked() const
```

AST · строки 201–206

```
204 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(( hooktags::safemode_or_autounlink ))
205 Возвращает !node_algorithms::unique(this->this_ptr())
```

<a id="sym-1674255"></a>

## boost::intrusive::generic_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/generic_hook.hpp, строка 208 · function

```
void boost::intrusive::generic_hook::unlink()
```

Границы Ctags · строки 208–216

```
210 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(( (int)hooktags::link_mode == (int)auto_unlink ))
211 Объявляет — node_ptr n(this->this_ptr());
212 Если (!node_algorithms::inited(n))
213   Вызывает node_algorithms::unlink(n)
214   Вызывает node_algorithms::init(n)
```

<a id="sym-1674256"></a>

## boost::intrusive::detail::internal_member_value_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/get_value_traits.hpp, строка 110 · prototype

```
yes_type boost::intrusive::detail::internal_member_value_traits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674257"></a>

## boost::intrusive::detail::internal_member_value_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/get_value_traits.hpp, строка 111 · prototype

```
no_type boost::intrusive::detail::internal_member_value_traits::test(typename U::member_value_traits * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674258"></a>

## boost_intrusive_hmfcw::dont_care::dont_care

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/has_member_function_callable_with.hpp, строка 41 · prototype

```
boost_intrusive_hmfcw::dont_care::dont_care(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674259"></a>

## boost_intrusive_hmfcw::private_type::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/has_member_function_callable_with.hpp, строка 59 · prototype

```
private_type const & boost_intrusive_hmfcw::private_type::operator ,(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1674260"></a>

## boost_intrusive_hmfcw::is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/has_member_function_callable_with.hpp, строка 63 · prototype

```
no_type boost_intrusive_hmfcw::is_private_type(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674261"></a>

## boost_intrusive_hmfcw::is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/has_member_function_callable_with.hpp, строка 64 · prototype

```
yes_type boost_intrusive_hmfcw::is_private_type(private_type const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674262"></a>

## BOOST_MOVE_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/has_member_function_callable_with.hpp, строка 116 · function

```
BOOST_INTRUSIVE_HAS_MEMBER_FUNCTION_CALLABLE_WITH_NS_BEG struct BOOST_MOVE_CAT(has_member_function_callable_with_,BOOST_INTRUSIVE_HAS_MEMBER_FUNCTION_CALLABLE_WITH_FUNCNAME)
```

Границы Ctags с фрагментами · строки 116–125

```
118 Операция — template<class U> static decltype(boost::move_detail::declval<U>(). BOOST_INTRUSIVE_HAS_MEMBER_FUNCTION_CALLABLE_WITH_FUNCNAME(::boost::move_detail::declval<Args>()...) , boost_intrusive_hmfcw::yes_type()) Test(U* f);
122 Операция — template<class U> static boost_intrusive_hmfcw::no_type Test(...);
124 Объявляет — static const bool value = sizeof(Test<Fun>((Fun*)0)) == sizeof(boost_intrusive_hmfcw::yes_type);
```

<a id="sym-1674263"></a>

## boost_intrusive_adl::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 60 · function

```
std::size_t boost_intrusive_adl::hash_value(const T & v)
```

AST · строки 60–63

```
62 Возвращает boost::hash<T>()(v)
```

<a id="sym-1674264"></a>

## boost::intrusive::detail::hash_value_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 73 · function

```
detail::disable_if_c<detail::is_scalar<T>::value,std::size_t>::type boost::intrusive::detail::hash_value_dispatch(const T & v)
```

AST · строки 73–78

```
76 Объявляет — using boost_intrusive_adl::hash_value;
77 Возвращает hash_value(v)
```

<a id="sym-1674265"></a>

## boost::intrusive::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 82 · function

```
enable_if_c<is_enum<T>::value,std::size_t>::type boost::intrusive::detail::hash_value(T v)
```

AST · строки 82–85

```
84 Возвращает static_cast<std::size_t>( v )
```

<a id="sym-1674266"></a>

## boost::intrusive::detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 99 · function

```
std::size_t boost::intrusive::detail::hash_float_impl::fn(T v)
```

AST · строки 99–105

```
101 Объявляет — boost::uint32_t w;
102 Вызывает std::memcpy( &w, &v, sizeof( v ) )
104 Возвращает w
```

<a id="sym-1674267"></a>

## boost::intrusive::detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 111 · function

```
std::size_t boost::intrusive::detail::hash_float_impl::fn(T v)
```

AST · строки 111–117

```
113 Объявляет — boost::uint64_t w;
114 Вызывает std::memcpy( &w, &v, sizeof( v ) )
116 Возвращает hash_value( w )
```

<a id="sym-1674268"></a>

## boost::intrusive::detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 123 · function

```
std::size_t boost::intrusive::detail::hash_float_impl::fn(T v)
```

AST · строки 123–134

```
125 Объявляет — boost::uint64_t w[ 2 ] = {};
126 Вызывает std::memcpy( &w, &v, 80 / CHAR_BIT )
128 Объявляет — std::size_t seed = 0;
130 Записывает в seed значение hash_value( w[0] ) + (hash_mix)( seed )
131 Записывает в seed значение hash_value( w[1] ) + (hash_mix)( seed )
133 Возвращает seed
```

<a id="sym-1674269"></a>

## boost::intrusive::detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 142 · function

```
std::size_t boost::intrusive::detail::hash_float_impl::fn(T v)
```

AST · строки 142–153

```
144 Объявляет — boost::uint64_t w[ 2 ] = {};
145 Вызывает std::memcpy( &w, &v, 80 / CHAR_BIT )
147 Объявляет — std::size_t seed = 0;
149 Записывает в seed значение hash_value( w[0] ) + (hash_mix)( seed )
150 Записывает в seed значение hash_value( w[1] ) + (hash_mix)( seed )
152 Возвращает seed
```

<a id="sym-1674270"></a>

## boost::intrusive::detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 160 · function

```
std::size_t boost::intrusive::detail::hash_float_impl::fn(T v)
```

AST · строки 160–179

```
162 Объявляет — boost::uint64_t w[ 2 ];
163 Вызывает std::memcpy( &w, &v, sizeof( v ) )
165 Объявляет — std::size_t seed = 0;
167 Ветка препроцессора — #if defined(__FLOAT_WORD_ORDER__) && defined(__ORDER_BIG_ENDIAN__) && __FLOAT_WORD_ORDER__ == __ORDER_BIG_ENDIAN__
169   Записывает в seed значение hash_value( w[1] ) + (hash_mix)( seed )
170   Записывает в seed значение hash_value( w[0] ) + (hash_mix)( seed )
172   Ветка препроцессора — #else
174     Записывает в seed значение hash_value( w[0] ) + (hash_mix)( seed )
175     Записывает в seed значение hash_value( w[1] ) + (hash_mix)( seed )
178 Возвращает seed
```

<a id="sym-1674271"></a>

## boost::intrusive::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 185 · function

```
enable_if_c<is_floating_point<T>::value,std::size_t>::type boost::intrusive::detail::hash_value(T v)
```

AST · строки 185–188

```
187 Возвращает boost::intrusive::detail::hash_float_impl<T>::fn( v + 0 )
```

<a id="sym-1674272"></a>

## boost::intrusive::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 196 · function

```
std::size_t boost::intrusive::detail::hash_value(T * const & v)
```

AST · строки 196–200

```
198 Объявляет — std::size_t x = reinterpret_cast<std::size_t>( v );
199 Возвращает hash_value( x + (x >> 3) )
```

<a id="sym-1674273"></a>

## boost::intrusive::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 210 · function

```
enable_if_c<is_same<T,std::nullptr_t>::value,std::size_t>::type boost::intrusive::detail::hash_value(T const &)
```

AST · строки 210–213

```
212 Возвращает (hash_value)( static_cast<void*>( nullptr ) )
```

<a id="sym-1674274"></a>

## boost::intrusive::detail::hash_value_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 227 · function

```
std::size_t boost::intrusive::detail::hash_value_dispatch(T const (& x)[N])
```

AST · строки 227–234

```
229 Объявляет — std::size_t seed = 0;
230 Цикл — for(std::size_t i = 0; i != N; ++i)
231   Вызывает hash_combine_size_t(seed, internal_hash_functor<T>()(x[i]))
233 Возвращает seed
```

<a id="sym-1674275"></a>

## boost::intrusive::detail::hash_value_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 237 · function

```
std::size_t boost::intrusive::detail::hash_value_dispatch(T (& x)[N])
```

AST · строки 237–244

```
239 Объявляет — std::size_t seed = 0;
240 Цикл — for (std::size_t i = 0; i != N; ++i)
241   Вызывает hash_combine_size_t(seed, internal_hash_functor<T>()(x[i]))
243 Возвращает seed
```

<a id="sym-1674276"></a>

## boost::intrusive::detail::hash_value_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 253 · function

```
detail::enable_if_c<detail::is_scalar<T>::value,std::size_t>::type boost::intrusive::detail::hash_value_dispatch(const T & v)
```

Возвращает результат boost::intrusive::detail::hash_value с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает boost::intrusive::detail::hash_value(v)
```

<a id="sym-1674277"></a>

## boost::intrusive::detail::internal_hash_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash.hpp, строка 264 · function

```
std::size_t boost::intrusive::detail::internal_hash_functor::operator ()(T const & val) const
```

AST · строки 264–267

```
266 Возвращает ::boost::intrusive::detail::hash_value_dispatch(val)
```

<a id="sym-1674278"></a>

## boost::intrusive::detail::hash_combine_size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_combine.hpp, строка 45 · function

```
void boost::intrusive::detail::hash_combine_size_t(std::size_t & seed,std::size_t value)
```

AST · строки 45–48

```
47 Записывает в seed значение boost::intrusive::detail::hash_mix(seed + 0x9e3779b9 + value)
```

<a id="sym-1674279"></a>

## boost::intrusive::detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 40 · function

```
std::size_t boost::intrusive::detail::hash_integral_impl::fn(T v)
```

AST · строки 40–43

```
42 Возвращает static_cast<std::size_t>( v )
```

<a id="sym-1674280"></a>

## boost::intrusive::detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 49 · function

```
std::size_t boost::intrusive::detail::hash_integral_impl::fn(T v)
```

AST · строки 49–61

```
51 Операция — typedef typename make_unsigned<T>::type U;
53 Если ( v >= 0 )
55   Возвращает hash_integral_impl<U>::fn( static_cast<U>( v ) )
57 Иначе
59   Возвращает ~hash_integral_impl<U>::fn( static_cast<U>( ~static_cast<U>( v ) ) )
```

<a id="sym-1674281"></a>

## boost::intrusive::detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 67 · function

```
std::size_t boost::intrusive::detail::hash_integral_impl::fn(T v)
```

AST · строки 67–75

```
69 Объявляет — std::size_t seed = 0;
71 Записывает в seed значение static_cast<std::size_t>( v >> 32 ) + (hash_mix)( seed )
72 Записывает в seed значение static_cast<std::size_t>( v & 0xFFFFFFFF ) + (hash_mix)( seed )
74 Возвращает seed
```

<a id="sym-1674282"></a>

## boost::intrusive::detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 81 · function

```
std::size_t boost::intrusive::detail::hash_integral_impl::fn(T v)
```

AST · строки 81–91

```
83 Объявляет — std::size_t seed = 0;
85 Записывает в seed значение static_cast<std::size_t>( v >> 96 ) + (hash_mix)( seed )
86 Записывает в seed значение static_cast<std::size_t>( v >> 64 ) + (hash_mix)( seed )
87 Записывает в seed значение static_cast<std::size_t>( v >> 32 ) + (hash_mix)( seed )
88 Записывает в seed значение static_cast<std::size_t>( v ) + (hash_mix)( seed )
90 Возвращает seed
```

<a id="sym-1674283"></a>

## boost::intrusive::detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 97 · function

```
std::size_t boost::intrusive::detail::hash_integral_impl::fn(T v)
```

AST · строки 97–105

```
99 Объявляет — std::size_t seed = 0;
101 Записывает в seed значение static_cast<std::size_t>( v >> 64 ) + (hash_mix)( seed )
102 Записывает в seed значение static_cast<std::size_t>( v ) + (hash_mix)( seed )
104 Возвращает seed
```

<a id="sym-1674284"></a>

## boost::intrusive::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_integral.hpp, строка 110 · function

```
enable_if_c<is_integral<T>::value,std::size_t>::type boost::intrusive::detail::hash_value(T v)
```

AST · строки 110–113

```
112 Возвращает hash_integral_impl<T>::fn( v )
```

<a id="sym-1674285"></a>

## boost::intrusive::detail::hash_mix_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_mix.hpp, строка 84 · function

```
boost::uint64_t boost::intrusive::detail::hash_mix_impl::fn(boost::uint64_t x)
```

AST · строки 84–95

```
86 Объявляет — boost::uint64_t const m = 0xe9846af9b1a615d;
88 Обновляет x операцией ^= с x >> 32
89 Обновляет x операцией *= с m
90 Обновляет x операцией ^= с x >> 32
91 Обновляет x операцией *= с m
92 Обновляет x операцией ^= с x >> 28
94 Возвращает x
```

<a id="sym-1674286"></a>

## boost::intrusive::detail::hash_mix_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_mix.hpp, строка 105 · function

```
boost::uint32_t boost::intrusive::detail::hash_mix_impl::fn(boost::uint32_t x)
```

AST · строки 105–117

```
107 Объявляет — boost::uint32_t const m1 = 0x21f0aaad;
108 Объявляет — boost::uint32_t const m2 = 0x735a2d97;
110 Обновляет x операцией ^= с x >> 16
111 Обновляет x операцией *= с m1
112 Обновляет x операцией ^= с x >> 15
113 Обновляет x операцией *= с m2
114 Обновляет x операцией ^= с x >> 15
116 Возвращает x
```

<a id="sym-1674287"></a>

## boost::intrusive::detail::hash_mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hash_mix.hpp, строка 120 · function

```
std::size_t boost::intrusive::detail::hash_mix(std::size_t v)
```

AST · строки 120–123

```
122 Возвращает hash_mix_impl<sizeof(std::size_t) * CHAR_BIT>::fn( v )
```

<a id="sym-1674288"></a>

## boost::intrusive::bucket_impl::bucket_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 55 · function

```
boost::intrusive::bucket_impl::bucket_impl()
```

AST · строки 55–56

```
56 Пустое тело функции.
```

<a id="sym-1674289"></a>

## boost::intrusive::bucket_impl::bucket_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 58 · function

```
boost::intrusive::bucket_impl::bucket_impl(const bucket_impl &)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-1674290"></a>

## boost::intrusive::bucket_impl::~bucket_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 61 · function

```
boost::intrusive::bucket_impl::~bucket_impl()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1674291"></a>

## boost::intrusive::bucket_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 64 · function

```
bucket_impl & boost::intrusive::bucket_impl::operator =(const bucket_impl &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 64–65

```
65 Возвращает *this
```

<a id="sym-1674292"></a>

## boost::intrusive::bucket_impl::get_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 67 · function

```
node_ptr boost::intrusive::bucket_impl::get_node_ptr()
```

AST · строки 67–68

```
68 Возвращает pointer_traits<node_ptr>::pointer_to(*this)
```

<a id="sym-1674293"></a>

## boost::intrusive::bucket_impl::get_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 70 · function

```
const_node_ptr boost::intrusive::bucket_impl::get_node_ptr() const
```

AST · строки 70–71

```
71 Возвращает pointer_traits<const_node_ptr>::pointer_to(*this)
```

<a id="sym-1674294"></a>

## boost::intrusive::bucket_impl::begin_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 73 · function

```
node_ptr boost::intrusive::bucket_impl::begin_ptr()
```

AST · строки 73–74

```
74 Возвращает node_traits::get_next(get_node_ptr())
```

<a id="sym-1674295"></a>

## boost::intrusive::hash_reduced_slist_node_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 82 · prototype

```
detail::no_type boost::intrusive::hash_reduced_slist_node_traits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674296"></a>

## boost::intrusive::hash_reduced_slist_node_traits::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 83 · prototype

```
detail::yes_type boost::intrusive::hash_reduced_slist_node_traits::test(typename U::reduced_slist_node_traits *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674297"></a>

## boost::intrusive::hashtable_iterator::downcast_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 139 · function

```
node_ptr boost::intrusive::hashtable_iterator::downcast_bucket(typename bucket_type::node_traits::node_ptr p)
```

AST · строки 139–143

```
141 Возвращает pointer_traits<node_ptr>:: pointer_to(static_cast<typename node_traits::node&>(*p))
```

<a id="sym-1674298"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 147 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator()
```

AST · строки 147–149

```
148 Инициализирует — : slist_it_()
149 Пустое тело функции.
```

<a id="sym-1674299"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 151 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(siterator ptr,const BucketValueTraits * cont)
```

AST · строки 151–154

```
152 Инициализирует — : slist_it_ (ptr) , traitsptr_ (cont ? pointer_traits<const_bucketvaltraits_ptr>::pointer_to(*cont) : const_bucketvaltraits_ptr() )
154 Пустое тело функции.
```

<a id="sym-1674300"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 156 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(const hashtable_iterator & other)
```

AST · строки 156–158

```
157 Инициализирует — : slist_it_(other.slist_it()), traitsptr_(other.get_bucket_value_traits())
158 Пустое тело функции.
```

<a id="sym-1674301"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 160 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(const nonconst_iterator & other)
```

AST · строки 160–162

```
161 Инициализирует — : slist_it_(other.slist_it()), traitsptr_(other.get_bucket_value_traits())
162 Пустое тело функции.
```

<a id="sym-1674302"></a>

## boost::intrusive::hashtable_iterator::slist_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 164 · function

```
const siterator & boost::intrusive::hashtable_iterator::slist_it() const
```

Границы Ctags · строки 164–165

```
165 Возвращает slist_it_
```

<a id="sym-1674303"></a>

## boost::intrusive::hashtable_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 167 · function

```
hashtable_iterator<BucketValueTraits,LinearBuckets,false> boost::intrusive::hashtable_iterator::unconst() const
```

AST · строки 167–168

```
168 Возвращает hashtable_iterator<BucketValueTraits, LinearBuckets, false>(this->slist_it(), this->get_bucket_value_traits())
```

<a id="sym-1674304"></a>

## boost::intrusive::hashtable_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 170 · function

```
hashtable_iterator & boost::intrusive::hashtable_iterator::operator ++()
```

Границы Ctags · строки 170–171

```
171 Вызывает this->increment()
171 Возвращает *this
```

<a id="sym-1674305"></a>

## boost::intrusive::hashtable_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 173 · function

```
hashtable_iterator & boost::intrusive::hashtable_iterator::operator =(const hashtable_iterator & other)
```

Границы Ctags · строки 173–174

```
174 Записывает в slist_it_ значение other.slist_it()
174 Записывает в traitsptr_ значение other.get_bucket_value_traits()
174 Возвращает *this
```

<a id="sym-1674306"></a>

## boost::intrusive::hashtable_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 176 · function

```
hashtable_iterator boost::intrusive::hashtable_iterator::operator ++(int)
```

AST · строки 176–181

```
178 Объявляет — hashtable_iterator result (*this);
179 Вызывает this->increment()
180 Возвращает result
```

<a id="sym-1674307"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 183 · function

```
bool boost::intrusive::operator ==(const hashtable_iterator & i,const hashtable_iterator & i2)
```

Результат определяет оператор == для левого операнда i.slist_it_ и правого операнда i2.slist_it_.

AST · строки 183–184

```
184 Возвращает i.slist_it_ == i2.slist_it_
```

<a id="sym-1674308"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 186 · function

```
bool boost::intrusive::operator !=(const hashtable_iterator & i,const hashtable_iterator & i2)
```

AST · строки 186–187

```
187 Возвращает !(i == i2)
```

<a id="sym-1674309"></a>

## boost::intrusive::hashtable_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 189 · function

```
reference boost::intrusive::hashtable_iterator::operator *() const
```

AST с фрагментами · строки 189–190

```
190 Возвращает *this->operator ->()
```

<a id="sym-1674310"></a>

## boost::intrusive::hashtable_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 192 · function

```
pointer boost::intrusive::hashtable_iterator::operator ->() const
```

AST · строки 192–196

```
194 Возвращает this->priv_value_traits().to_value_ptr (downcast_bucket(slist_it_.pointed_node()))
```

<a id="sym-1674311"></a>

## boost::intrusive::hashtable_iterator::get_bucket_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 198 · function

```
const_bucketvaltraits_ptr boost::intrusive::hashtable_iterator::get_bucket_value_traits() const
```

AST · строки 198–199

```
199 Возвращает traitsptr_
```

<a id="sym-1674312"></a>

## boost::intrusive::hashtable_iterator::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 201 · function

```
const value_traits & boost::intrusive::hashtable_iterator::priv_value_traits() const
```

Возвращает результат traitsptr_->priv_value_traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201–202

```
202 Возвращает traitsptr_->priv_value_traits()
```

<a id="sym-1674313"></a>

## boost::intrusive::hashtable_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 206 · function

```
void boost::intrusive::hashtable_iterator::increment()
```

AST · строки 206–238

```
208 Объявляет — bucket_type* const buckets = boost::movelib::to_raw_pointer(traitsptr_->priv_bucket_traits().bucket_begin());
209 Объявляет — const std::size_t buckets_len = traitsptr_->priv_bucket_traits().bucket_count();
211 Операция — ++slist_it_
212 Объявляет — const slist_node_ptr n = slist_it_.pointed_node();
213 Объявляет — const siterator first_bucket_bbegin(buckets->get_node_ptr());
214 Если (first_bucket_bbegin.pointed_node() <= n && n <= buckets[buckets_len-1].get_node_ptr())
217   Объявляет — const bucket_type &b = static_cast<const bucket_type&>(*n);
220   Объявляет — std::size_t n_bucket = static_cast<std::size_t>(&b - buckets);
223   Объявляет — slist_node_ptr bucket_nodeptr = buckets->get_node_ptr();
224   Тело цикла — do
225     Если (++n_bucket >= buckets_len)
226       Записывает в slist_it_ значение first_bucket_bbegin
227       Завершает вызов без значения
229     Записывает в bucket_nodeptr значение buckets[n_bucket].get_node_ptr()
224   Условие продолжения — (slist_node_algorithms::is_empty(bucket_nodeptr))
232   Записывает в slist_it_ значение siterator(bucket_nodeptr)
233   Операция — ++slist_it_
235 Иначе
```

<a id="sym-1674314"></a>

## boost::intrusive::hashtable_iterator::downcast_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 284 · function

```
node_ptr boost::intrusive::hashtable_iterator::downcast_bucket(slist_node_ptr p)
```

AST · строки 284–288

```
286 Возвращает pointer_traits<node_ptr>:: pointer_to(static_cast<typename node_traits::node&>(*p))
```

<a id="sym-1674315"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 292 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator()
```

AST · строки 292–295

```
293 Инициализирует — : slist_it_() //Value initialization to achieve "null iterators" (N3644) , members_()
295 Пустое тело функции.
```

<a id="sym-1674316"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 297 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(siterator ptr,bucket_ptr bp,const_value_traits_ptr traits_ptr)
```

AST · строки 297–300

```
298 Инициализирует — : slist_it_ (ptr) , members_ (bp, traits_ptr)
300 Пустое тело функции.
```

<a id="sym-1674317"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 302 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(const hashtable_iterator & other)
```

AST · строки 302–304

```
303 Инициализирует — : slist_it_(other.slist_it()), members_(other.get_bucket_ptr(), other.get_value_traits())
304 Пустое тело функции.
```

<a id="sym-1674318"></a>

## boost::intrusive::hashtable_iterator::hashtable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 306 · function

```
boost::intrusive::hashtable_iterator::hashtable_iterator(const nonconst_iterator & other)
```

AST · строки 306–308

```
307 Инициализирует — : slist_it_(other.slist_it()), members_(other.get_bucket_ptr(), other.get_value_traits())
308 Пустое тело функции.
```

<a id="sym-1674319"></a>

## boost::intrusive::hashtable_iterator::slist_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 310 · function

```
const siterator & boost::intrusive::hashtable_iterator::slist_it() const
```

Границы Ctags · строки 310–311

```
311 Возвращает slist_it_
```

<a id="sym-1674320"></a>

## boost::intrusive::hashtable_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 313 · function

```
hashtable_iterator<BucketValueTraits,true,false> boost::intrusive::hashtable_iterator::unconst() const
```

AST · строки 313–314

```
314 Возвращает hashtable_iterator<BucketValueTraits, true, false>(this->slist_it(), members_.nodeptr_, members_.get_ptr())
```

<a id="sym-1674321"></a>

## boost::intrusive::hashtable_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 316 · function

```
hashtable_iterator & boost::intrusive::hashtable_iterator::operator ++()
```

Границы Ctags · строки 316–317

```
317 Вызывает this->increment()
317 Возвращает *this
```

<a id="sym-1674322"></a>

## boost::intrusive::hashtable_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 319 · function

```
hashtable_iterator & boost::intrusive::hashtable_iterator::operator =(const hashtable_iterator & other)
```

Границы Ctags · строки 319–320

```
320 Записывает в slist_it_ значение other.slist_it()
320 Записывает в members_ значение other.members_
320 Возвращает *this
```

<a id="sym-1674323"></a>

## boost::intrusive::hashtable_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 322 · function

```
hashtable_iterator boost::intrusive::hashtable_iterator::operator ++(int)
```

AST · строки 322–327

```
324 Объявляет — hashtable_iterator result (*this);
325 Вызывает this->increment()
326 Возвращает result
```

<a id="sym-1674324"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 329 · function

```
bool boost::intrusive::operator ==(const hashtable_iterator & i,const hashtable_iterator & i2)
```

Результат определяет оператор == для левого операнда i.slist_it_ и правого операнда i2.slist_it_.

AST · строки 329–330

```
330 Возвращает i.slist_it_ == i2.slist_it_
```

<a id="sym-1674325"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 332 · function

```
bool boost::intrusive::operator !=(const hashtable_iterator & i,const hashtable_iterator & i2)
```

Результат определяет оператор != для левого операнда i.slist_it_ и правого операнда i2.slist_it_.

AST · строки 332–333

```
333 Возвращает i.slist_it_ != i2.slist_it_
```

<a id="sym-1674326"></a>

## boost::intrusive::hashtable_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 335 · function

```
reference boost::intrusive::hashtable_iterator::operator *() const
```

AST с фрагментами · строки 335–336

```
336 Возвращает *this->operator ->()
```

<a id="sym-1674327"></a>

## boost::intrusive::hashtable_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 338 · function

```
pointer boost::intrusive::hashtable_iterator::operator ->() const
```

AST · строки 338–339

```
339 Возвращает this->operator_arrow(detail::bool_<stateful_value_traits>())
```

<a id="sym-1674328"></a>

## boost::intrusive::hashtable_iterator::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 341 · function

```
const_value_traits_ptr boost::intrusive::hashtable_iterator::get_value_traits() const
```

Возвращает результат members_.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–342

```
342 Возвращает members_.get_ptr()
```

<a id="sym-1674329"></a>

## boost::intrusive::hashtable_iterator::get_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 344 · function

```
bucket_ptr boost::intrusive::hashtable_iterator::get_bucket_ptr() const
```

AST · строки 344–345

```
345 Возвращает members_.nodeptr_
```

<a id="sym-1674330"></a>

## boost::intrusive::hashtable_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 349 · function

```
pointer boost::intrusive::hashtable_iterator::operator_arrow(detail::false_) const
```

AST · строки 349–350

```
350 Возвращает value_traits::to_value_ptr(downcast_bucket(slist_it_.pointed_node()))
```

<a id="sym-1674331"></a>

## boost::intrusive::hashtable_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 352 · function

```
pointer boost::intrusive::hashtable_iterator::operator_arrow(detail::true_) const
```

AST · строки 352–353

```
353 Возвращает this->get_value_traits()->to_value_ptr(downcast_bucket(slist_it_.pointed_node()))
```

<a id="sym-1674332"></a>

## boost::intrusive::hashtable_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hashtable_node.hpp, строка 355 · function

```
void boost::intrusive::hashtable_iterator::increment()
```

AST · строки 355–366

```
357 Операция — ++slist_it_
358 Если (slist_it_ == siterator())
359   Объявляет — slist_node_ptr bucket_nodeptr;
360   Тело цикла — do
361     Операция — ++members_.nodeptr_
362     Записывает в bucket_nodeptr значение members_.nodeptr_->get_node_ptr()
360   Условие продолжения — (slist_node_algorithms::is_empty(bucket_nodeptr))
364   Записывает в slist_it_ значение siterator(slist_node_traits::get_next(bucket_nodeptr))
```

<a id="sym-1674333"></a>

## boost::intrusive::bhtraits_base::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 60 · function

```
pointer boost::intrusive::bhtraits_base::to_value_ptr(node_ptr n)
```

AST · строки 60–64

```
62 Возвращает pointer_traits<pointer>:: static_cast_from(pointer_traits<node_holder_ptr>::static_cast_from(n))
```

<a id="sym-1674334"></a>

## boost::intrusive::bhtraits_base::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 66 · function

```
const_pointer boost::intrusive::bhtraits_base::to_value_ptr(const_node_ptr n)
```

AST · строки 66–70

```
68 Возвращает pointer_traits<const_pointer>:: static_cast_from(pointer_traits<const_node_holder_ptr>::static_cast_from(n))
```

<a id="sym-1674335"></a>

## boost::intrusive::bhtraits_base::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 72 · function

```
node_ptr boost::intrusive::bhtraits_base::to_node_ptr(reference value)
```

AST · строки 72–77

```
74 Объявляет — node_ptr p = pointer_traits<node_ptr>::pointer_to (static_cast<node_reference>(static_cast<node_holder_reference>(value)));
76 Возвращает p
```

<a id="sym-1674336"></a>

## boost::intrusive::bhtraits_base::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 79 · function

```
const_node_ptr boost::intrusive::bhtraits_base::to_node_ptr(const_reference value)
```

AST · строки 79–84

```
81 Объявляет — const_node_ptr p = pointer_traits<const_node_ptr>::pointer_to (static_cast<const_node_reference>(static_cast<const_node_holder_reference>(value)));
83 Возвращает p
```

<a id="sym-1674337"></a>

## boost::intrusive::mhtraits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 119 · function

```
node_ptr boost::intrusive::mhtraits::to_node_ptr(reference value)
```

AST · строки 119–123

```
121 Возвращает pointer_traits<node_ptr>::pointer_to (static_cast<node_reference>(static_cast<hook_reference>(value.*P)))
```

<a id="sym-1674338"></a>

## boost::intrusive::mhtraits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 125 · function

```
const_node_ptr boost::intrusive::mhtraits::to_node_ptr(const_reference value)
```

AST · строки 125–129

```
127 Возвращает pointer_traits<const_node_ptr>::pointer_to (static_cast<const_node_reference>(static_cast<const_hook_reference>(value.*P)))
```

<a id="sym-1674339"></a>

## boost::intrusive::mhtraits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 131 · function

```
pointer boost::intrusive::mhtraits::to_value_ptr(node_ptr n)
```

AST · строки 131–136

```
133 Возвращает pointer_traits<pointer>::pointer_to (*detail::parent_from_member<T, Hook> (static_cast<Hook*>(boost::movelib::to_raw_pointer(n)), P))
```

<a id="sym-1674340"></a>

## boost::intrusive::mhtraits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 138 · function

```
const_pointer boost::intrusive::mhtraits::to_value_ptr(const_node_ptr n)
```

AST · строки 138–143

```
140 Возвращает pointer_traits<const_pointer>::pointer_to (*detail::parent_from_member<T, Hook> (static_cast<const Hook*>(boost::movelib::to_raw_pointer(n)), P))
```

<a id="sym-1674341"></a>

## boost::intrusive::fhtraits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 167 · function

```
node_ptr boost::intrusive::fhtraits::to_node_ptr(reference value)
```

AST · строки 167–168

```
168 Возвращает static_cast<node*>(boost::movelib::to_raw_pointer(Functor::to_hook_ptr(value)))
```

<a id="sym-1674342"></a>

## boost::intrusive::fhtraits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 170 · function

```
const_node_ptr boost::intrusive::fhtraits::to_node_ptr(const_reference value)
```

AST · строки 170–171

```
171 Возвращает static_cast<const node*>(boost::movelib::to_raw_pointer(Functor::to_hook_ptr(value)))
```

<a id="sym-1674343"></a>

## boost::intrusive::fhtraits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 173 · function

```
pointer boost::intrusive::fhtraits::to_value_ptr(node_ptr n)
```

AST · строки 173–174

```
174 Возвращает Functor::to_value_ptr(to_hook_ptr(n))
```

<a id="sym-1674344"></a>

## boost::intrusive::fhtraits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 176 · function

```
const_pointer boost::intrusive::fhtraits::to_value_ptr(const_node_ptr n)
```

AST · строки 176–177

```
177 Возвращает Functor::to_value_ptr(to_hook_ptr(n))
```

<a id="sym-1674345"></a>

## boost::intrusive::fhtraits::to_hook_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 180 · function

```
hook_ptr boost::intrusive::fhtraits::to_hook_ptr(node_ptr n)
```

AST · строки 180–181

```
181 Возвращает hook_ptr(&*static_cast<hook_type*>(&*n))
```

<a id="sym-1674346"></a>

## boost::intrusive::fhtraits::to_hook_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/hook_traits.hpp, строка 183 · function

```
const_hook_ptr boost::intrusive::fhtraits::to_hook_ptr(const_node_ptr n)
```

AST · строки 183–184

```
184 Возвращает const_hook_ptr(&*static_cast<const hook_type*>(&*n))
```

<a id="sym-1674347"></a>

## boost::intrusive::iiterator_members::iiterator_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 87 · function

```
boost::intrusive::iiterator_members::iiterator_members()
```

AST · строки 87–89

```
88 Инициализирует — : nodeptr_()
89 Пустое тело функции.
```

<a id="sym-1674348"></a>

## boost::intrusive::iiterator_members::iiterator_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 91 · function

```
boost::intrusive::iiterator_members::iiterator_members(const NodePtr & n_ptr,const StoredPointer & data)
```

AST · строки 91–93

```
92 Инициализирует — : nodeptr_(n_ptr), ptr_(data)
93 Пустое тело функции.
```

<a id="sym-1674349"></a>

## boost::intrusive::iiterator_members::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 95 · function

```
StoredPointer boost::intrusive::iiterator_members::get_ptr() const
```

AST · строки 95–96

```
96 Возвращает ptr_
```

<a id="sym-1674350"></a>

## boost::intrusive::iiterator_members::iiterator_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 105 · function

```
boost::intrusive::iiterator_members::iiterator_members()
```

AST · строки 105–107

```
106 Инициализирует — : nodeptr_()
107 Пустое тело функции.
```

<a id="sym-1674351"></a>

## boost::intrusive::iiterator_members::iiterator_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 109 · function

```
boost::intrusive::iiterator_members::iiterator_members(const NodePtr & n_ptr,const StoredPointer &)
```

AST · строки 109–111

```
110 Инициализирует — : nodeptr_(n_ptr)
111 Пустое тело функции.
```

<a id="sym-1674352"></a>

## boost::intrusive::iiterator_members::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iiterator.hpp, строка 113 · function

```
StoredPointer boost::intrusive::iiterator_members::get_ptr() const
```

Возвращает результат StoredPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–114

```
114 Возвращает StoredPointer()
```

<a id="sym-1674353"></a>

## boost::intrusive::iterator_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 185 · function

```
iterator_enable_if_tag<InputIt,std::input_iterator_tag>::type boost::intrusive::iterator_advance(InputIt & it,typename iter_difference<InputIt>::type n)
```

AST · строки 185–189

```
187 Цикл с условием — while(n--)
188   Операция — ++it
```

<a id="sym-1674354"></a>

## boost::intrusive::iterator_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 193 · function

```
iterator_enable_if_tag<InputIt,std::forward_iterator_tag>::type boost::intrusive::iterator_advance(InputIt & it,typename iter_difference<InputIt>::type n)
```

AST · строки 193–197

```
195 Цикл с условием — while(n--)
196   Операция — ++it
```

<a id="sym-1674355"></a>

## boost::intrusive::iterator_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 201 · function

```
iterator_enable_if_tag<InputIt,std::bidirectional_iterator_tag>::type boost::intrusive::iterator_advance(InputIt & it,typename iter_difference<InputIt>::type n)
```

AST · строки 201–207

```
203 Цикл — for (; 0 < n; --n)
204   Операция — ++it
205 Цикл — for (; n < 0; ++n)
206   Операция — --it
```

<a id="sym-1674356"></a>

## boost::intrusive::iterator_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 211 · function

```
iterator_enable_if_tag<InputIt,std::random_access_iterator_tag>::type boost::intrusive::iterator_advance(InputIt & it,Distance n)
```

AST · строки 211–214

```
213 Обновляет it операцией += с n
```

<a id="sym-1674357"></a>

## boost::intrusive::make_iterator_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 218 · function

```
iterator_enable_if_tag<InputIt,std::random_access_iterator_tag,InputIt>::type boost::intrusive::make_iterator_advance(InputIt it,Distance n)
```

AST · строки 218–222

```
220 Вызывает (iterator_advance)(it, n)
221 Возвращает it
```

<a id="sym-1674358"></a>

## boost::intrusive::iterator_uadvance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 226 · function

```
void boost::intrusive::iterator_uadvance(It & it,typename iter_size<It>::type n)
```

AST · строки 226–229

```
228 Вызывает (iterator_advance)(it, (typename iterator_traits<It>::difference_type)n)
```

<a id="sym-1674359"></a>

## boost::intrusive::make_iterator_uadvance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 233 · function

```
It boost::intrusive::make_iterator_uadvance(It it,typename iter_size<It>::type n)
```

AST · строки 233–237

```
235 Вызывает (iterator_uadvance)(it, n)
236 Возвращает it
```

<a id="sym-1674360"></a>

## boost::intrusive::iterator_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 245 · function

```
iterator_disable_if_tag_difference_type<InputIt,std::random_access_iterator_tag>::type boost::intrusive::iterator_distance(InputIt first,InputIt last)
```

AST · строки 245–253

```
247 Объявляет — typename iter_difference<InputIt>::type off = 0;
248 Цикл с условием — while(first != last)
249   Операция — ++off
250   Операция — ++first
252 Возвращает off
```

<a id="sym-1674361"></a>

## boost::intrusive::iterator_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 258 · function

```
iterator_enable_if_tag_difference_type<InputIt,std::random_access_iterator_tag>::type boost::intrusive::iterator_distance(InputIt first,InputIt last)
```

AST · строки 258–262

```
260 Объявляет — typename iter_difference<InputIt>::type off = last - first;
261 Возвращает off
```

<a id="sym-1674362"></a>

## boost::intrusive::iterator_udistance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 270 · function

```
iter_size<It>::type boost::intrusive::iterator_udistance(It first,It last)
```

AST · строки 270–273

```
272 Возвращает (typename iter_size<It>::type)(iterator_distance)(first, last)
```

<a id="sym-1674363"></a>

## boost::intrusive::iterator_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 280 · function

```
InputIt boost::intrusive::iterator_next(InputIt it,typename iter_difference<InputIt>::type n)
```

AST · строки 280–284

```
282 Вызывает (iterator_advance)(it, n)
283 Возвращает it
```

<a id="sym-1674364"></a>

## boost::intrusive::iterator_unext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 287 · function

```
InputIt boost::intrusive::iterator_unext(InputIt it,typename iterator_traits<InputIt>::size_type n)
```

AST · строки 287–291

```
289 Вызывает (iterator_uadvance)(it, n)
290 Возвращает it
```

<a id="sym-1674365"></a>

## boost::intrusive::iterator_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 298 · function

```
iterator_traits<I>::pointer boost::intrusive::iterator_arrow_result(const I & i)
```

AST с фрагментами · строки 298–299

```
299 Возвращает i.operator->()
```

<a id="sym-1674366"></a>

## boost::intrusive::iterator_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/iterator.hpp, строка 302 · function

```
T * boost::intrusive::iterator_arrow_result(T * p)
```

AST · строки 302–303

```
303 Возвращает p
```

<a id="sym-1674367"></a>

## boost::intrusive::detail::key_nodeptr_comp::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 81 · function

```
base_t boost::intrusive::detail::key_nodeptr_comp::base() const
```

AST · строки 81–82

```
82 Возвращает static_cast<const base_t&>(*this)
```

<a id="sym-1674368"></a>

## boost::intrusive::detail::key_nodeptr_comp::key_nodeptr_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 84 · function

```
boost::intrusive::detail::key_nodeptr_comp::key_nodeptr_comp(KeyTypeKeyCompare kcomp,const ValueTraits * traits)
```

AST · строки 84–86

```
85 Инициализирует — : base_t(kcomp), traits_(traits)
86 Пустое тело функции.
```

<a id="sym-1674369"></a>

## boost::intrusive::detail::key_nodeptr_comp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 90 · function

```
bool boost::intrusive::detail::key_nodeptr_comp::operator ()(const T1 & t1,typename enable_if_c<is_same_or_nodeptr_convertible<T1>::value,sfinae_type * >::type=0) const
```

AST · строки 90–91

```
91 Возвращает base().get()(key_of_value()(*traits_->to_value_ptr(t1)))
```

<a id="sym-1674370"></a>

## boost::intrusive::detail::key_nodeptr_comp::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 96 · function

```
bool boost::intrusive::detail::key_nodeptr_comp::operator () (const T1 & t1,const T2 & t2,typename enable_if_c<is_same_or_nodeptr_convertible<T1>::value && is_same_or_nodeptr_convertible<T2>::value,sfinae_type * >::type=0) const
```

AST · строки 96–98

```
98 Возвращает base()(*traits_->to_value_ptr(t1), *traits_->to_value_ptr(t2))
```

<a id="sym-1674371"></a>

## boost::intrusive::detail::key_nodeptr_comp::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 102 · function

```
bool boost::intrusive::detail::key_nodeptr_comp::operator () (const T1 & t1,const T2 & t2,typename enable_if_c<is_same_or_nodeptr_convertible<T1>::value &&!is_same_or_nodeptr_convertible<T2>::value,sfinae_type * >::type=0) const
```

AST · строки 102–104

```
104 Возвращает base()(*traits_->to_value_ptr(t1), t2)
```

<a id="sym-1674372"></a>

## boost::intrusive::detail::key_nodeptr_comp::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 108 · function

```
bool boost::intrusive::detail::key_nodeptr_comp::operator () (const T1 & t1,const T2 & t2,typename enable_if_c<!is_same_or_nodeptr_convertible<T1>::value && is_same_or_nodeptr_convertible<T2>::value,sfinae_type * >::type=0) const
```

AST · строки 108–110

```
110 Возвращает base()(t1, *traits_->to_value_ptr(t2))
```

<a id="sym-1674373"></a>

## boost::intrusive::detail::key_nodeptr_comp::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/key_nodeptr_comp.hpp, строка 114 · function

```
bool boost::intrusive::detail::key_nodeptr_comp::operator () (const T1 & t1,const T2 & t2,typename enable_if_c<!is_same_or_nodeptr_convertible<T1>::value &&!is_same_or_nodeptr_convertible<T2>::value,sfinae_type * >::type=0) const
```

AST · строки 114–116

```
116 Возвращает base()(t1, t2)
```

<a id="sym-1674374"></a>

## boost::intrusive::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 63 · function

```
boost::intrusive::list_iterator::list_iterator()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1674375"></a>

## boost::intrusive::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 66 · function

```
boost::intrusive::list_iterator::list_iterator(node_ptr nodeptr,const_value_traits_ptr traits_ptr)
```

AST · строки 66–68

```
67 Инициализирует — : members_(nodeptr, traits_ptr)
68 Пустое тело функции.
```

<a id="sym-1674376"></a>

## boost::intrusive::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 70 · function

```
boost::intrusive::list_iterator::list_iterator(const list_iterator & other)
```

AST · строки 70–72

```
71 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
72 Пустое тело функции.
```

<a id="sym-1674377"></a>

## boost::intrusive::list_iterator::list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 74 · function

```
boost::intrusive::list_iterator::list_iterator(const nonconst_iterator & other)
```

AST · строки 74–76

```
75 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
76 Пустое тело функции.
```

<a id="sym-1674378"></a>

## boost::intrusive::list_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 78 · function

```
list_iterator & boost::intrusive::list_iterator::operator =(const list_iterator & other)
```

Границы Ctags · строки 78–79

```
79 Записывает в members_.nodeptr_ значение other.members_.nodeptr_
79 Возвращает *this
```

<a id="sym-1674379"></a>

## boost::intrusive::list_iterator::pointed_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 81 · function

```
node_ptr boost::intrusive::list_iterator::pointed_node() const
```

AST · строки 81–82

```
82 Возвращает members_.nodeptr_
```

<a id="sym-1674380"></a>

## boost::intrusive::list_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 84 · function

```
list_iterator & boost::intrusive::list_iterator::operator =(node_ptr nodeptr)
```

Границы Ctags · строки 84–85

```
85 Записывает в members_.nodeptr_ значение nodeptr
85 Возвращает *this
```

<a id="sym-1674381"></a>

## boost::intrusive::list_iterator::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 87 · function

```
const_value_traits_ptr boost::intrusive::list_iterator::get_value_traits() const
```

Возвращает результат members_.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–88

```
88 Возвращает members_.get_ptr()
```

<a id="sym-1674382"></a>

## boost::intrusive::list_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 91 · function

```
list_iterator & boost::intrusive::list_iterator::operator ++()
```

Границы Ctags · строки 91–96

```
93 Объявляет — node_ptr p = node_traits::get_next(members_.nodeptr_);
94 Записывает в members_.nodeptr_ значение p
95 Возвращает static_cast<list_iterator&> (*this)
```

<a id="sym-1674383"></a>

## boost::intrusive::list_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 98 · function

```
list_iterator boost::intrusive::list_iterator::operator ++(int)
```

AST · строки 98–103

```
100 Объявляет — list_iterator result (*this);
101 Записывает в members_.nodeptr_ значение node_traits::get_next(members_.nodeptr_)
102 Возвращает result
```

<a id="sym-1674384"></a>

## boost::intrusive::list_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 105 · function

```
list_iterator & boost::intrusive::list_iterator::operator --()
```

Границы Ctags · строки 105–109

```
107 Записывает в members_.nodeptr_ значение node_traits::get_previous(members_.nodeptr_)
108 Возвращает static_cast<list_iterator&> (*this)
```

<a id="sym-1674385"></a>

## boost::intrusive::list_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 111 · function

```
list_iterator boost::intrusive::list_iterator::operator --(int)
```

AST · строки 111–116

```
113 Объявляет — list_iterator result (*this);
114 Записывает в members_.nodeptr_ значение node_traits::get_previous(members_.nodeptr_)
115 Возвращает result
```

<a id="sym-1674386"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 118 · function

```
bool boost::intrusive::operator ==(const list_iterator & l,const list_iterator & r)
```

AST · строки 118–119

```
119 Возвращает l.pointed_node() == r.pointed_node()
```

<a id="sym-1674387"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 121 · function

```
bool boost::intrusive::operator !=(const list_iterator & l,const list_iterator & r)
```

AST · строки 121–122

```
122 Возвращает !(l == r)
```

<a id="sym-1674388"></a>

## boost::intrusive::list_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 124 · function

```
reference boost::intrusive::list_iterator::operator *() const
```

AST с фрагментами · строки 124–125

```
125 Возвращает *operator->()
```

<a id="sym-1674389"></a>

## boost::intrusive::list_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 127 · function

```
pointer boost::intrusive::list_iterator::operator ->() const
```

AST · строки 127–128

```
128 Возвращает this->operator_arrow(detail::bool_<stateful_value_traits>())
```

<a id="sym-1674390"></a>

## boost::intrusive::list_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 130 · function

```
list_iterator<ValueTraits,false> boost::intrusive::list_iterator::unconst() const
```

AST · строки 130–131

```
131 Возвращает list_iterator<ValueTraits, false>(this->pointed_node(), this->get_value_traits())
```

<a id="sym-1674391"></a>

## boost::intrusive::list_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 134 · function

```
pointer boost::intrusive::list_iterator::operator_arrow(detail::false_) const
```

Возвращает результат ValueTraits::to_value_ptr с аргументами members_.nodeptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–135

```
135 Возвращает ValueTraits::to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674392"></a>

## boost::intrusive::list_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_iterator.hpp, строка 137 · function

```
pointer boost::intrusive::list_iterator::operator_arrow(detail::true_) const
```

AST · строки 137–138

```
138 Возвращает this->get_value_traits()->to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674393"></a>

## boost::intrusive::list_node_traits::get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 50 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::list_node_traits::get_previous(const_node_ptr n)
```

AST · строки 50–51

```
51 Возвращает n->prev_
```

<a id="sym-1674394"></a>

## boost::intrusive::list_node_traits::get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 53 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::list_node_traits::get_previous(node_ptr n)
```

AST · строки 53–54

```
54 Возвращает n->prev_
```

<a id="sym-1674395"></a>

## boost::intrusive::list_node_traits::set_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 56 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::list_node_traits::set_previous(node_ptr n,node_ptr prev)
```

Выполняет присваивание n->prev_ из prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–57

```
57 Записывает в n->prev_ значение prev
```

<a id="sym-1674396"></a>

## boost::intrusive::list_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 59 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::list_node_traits::get_next(const_node_ptr n)
```

AST · строки 59–60

```
60 Возвращает n->next_
```

<a id="sym-1674397"></a>

## boost::intrusive::list_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 62 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::list_node_traits::get_next(node_ptr n)
```

AST · строки 62–63

```
63 Возвращает n->next_
```

<a id="sym-1674398"></a>

## boost::intrusive::list_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/list_node.hpp, строка 65 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::list_node_traits::set_next(node_ptr n,node_ptr next)
```

Выполняет присваивание n->next_ из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–66

```
66 Записывает в n->next_ значение next
```

<a id="sym-1674399"></a>

## _BitScanReverse64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 53 · prototype

```
unsigned char _BitScanReverse64(unsigned long * index,unsigned __int64 mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674400"></a>

## boost::intrusive::detail::floor_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 76 · function

```
std::size_t boost::intrusive::detail::floor_log2(std::size_t x)
```

AST · строки 76–81

```
78 Объявляет — unsigned long log2;
79 Вызывает BOOST_INTRUSIVE_BSR_INTRINSIC( &log2, x )
80 Возвращает static_cast<std::size_t>(log2)
```

<a id="sym-1674401"></a>

## boost::intrusive::detail::fast_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 163 · function

```
float boost::intrusive::detail::fast_log2(float val)
```

AST с фрагментами · строки 163–176

```
165 Объявляет — unsigned x;
166 Вызывает std::memcpy(&x, &val, sizeof(float))
167 Объявляет — const int log_2 = int((x >> 23) & 255) - 128;
168 Обновляет x операцией &= с ~(unsigned(255u) << 23u
169 Обновляет x операцией += с unsigned(127) << 23u
170 Вызывает std::memcpy(&val, &x, sizeof(float))
174 Записывает в val значение ((-1.f/3.f) * val + 2.f) * val - (2.f/3.f)
175 Возвращает val + static_cast<float>(log_2)
```

<a id="sym-1674402"></a>

## boost::intrusive::detail::is_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 178 · function

```
bool boost::intrusive::detail::is_pow2(std::size_t x)
```

AST · строки 178–179

```
179 Возвращает (x & (x-1)) == 0
```

<a id="sym-1674403"></a>

## boost::intrusive::detail::ceil_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 187 · function

```
std::size_t boost::intrusive::detail::ceil_log2(std::size_t x)
```

AST · строки 187–190

```
189 Возвращает static_cast<std::size_t>(!(is_pow2)(x)) + floor_log2(x)
```

<a id="sym-1674404"></a>

## boost::intrusive::detail::ceil_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 192 · function

```
std::size_t boost::intrusive::detail::ceil_pow2(std::size_t x)
```

AST · строки 192–195

```
194 Возвращает std::size_t(1u) << (ceil_log2)(x)
```

<a id="sym-1674405"></a>

## boost::intrusive::detail::previous_or_equal_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 197 · function

```
std::size_t boost::intrusive::detail::previous_or_equal_pow2(std::size_t x)
```

AST · строки 197–200

```
199 Возвращает std::size_t(1u) << floor_log2(x)
```

<a id="sym-1674406"></a>

## boost::intrusive::detail::sqrt2_pow_2xplus1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/math.hpp, строка 231 · function

```
std::size_t boost::intrusive::detail::sqrt2_pow_2xplus1(std::size_t x)
```

AST · строки 231–236

```
233 Объявляет — const std::size_t value = (std::size_t)sqrt2_pow_max<std::size_t>::value;
234 Объявляет — const std::size_t pow = (std::size_t)sqrt2_pow_max<std::size_t>::pow;
235 Возвращает (value >> (pow - x)) + 1
```

<a id="sym-1674407"></a>

## boost::intrusive::detail::node_cloner::node_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_cloner_disposer.hpp, строка 57 · function

```
boost::intrusive::detail::node_cloner::node_cloner(F f,const ValueTraits * traits)
```

AST · строки 57–59

```
58 Инициализирует — : base_t(f), traits_(traits)
59 Пустое тело функции.
```

<a id="sym-1674408"></a>

## boost::intrusive::detail::node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_cloner_disposer.hpp, строка 62 · function

```
node_ptr boost::intrusive::detail::node_cloner::operator ()(node_ptr p)
```

AST · строки 62–69

```
64 Объявляет — reference_type v = *traits_->to_value_ptr(p);
65 Объявляет — node_ptr n = traits_->to_node_ptr(*base_t::get()(v));
67 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(n))
68 Возвращает n
```

<a id="sym-1674409"></a>

## boost::intrusive::detail::node_disposer::node_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_cloner_disposer.hpp, строка 88 · function

```
boost::intrusive::detail::node_disposer::node_disposer(F f,const ValueTraits * cont)
```

AST · строки 88–90

```
89 Инициализирует — : base_t(f), traits_(cont)
90 Пустое тело функции.
```

<a id="sym-1674410"></a>

## boost::intrusive::detail::node_disposer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_cloner_disposer.hpp, строка 92 · function

```
void boost::intrusive::detail::node_disposer::operator ()(node_ptr p)
```

AST с фрагментами · строки 92–97

```
94 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
95 Вызывает node_algorithms::init(p)
96 Вызывает base_t::get()(traits_->to_value_ptr(p))
```

<a id="sym-1674411"></a>

## boost::intrusive::detail::dummy_constptr::dummy_constptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 38 · function

```
boost::intrusive::detail::dummy_constptr::dummy_constptr(ConstVoidPtr)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1674412"></a>

## boost::intrusive::detail::dummy_constptr::dummy_constptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 41 · function

```
boost::intrusive::detail::dummy_constptr::dummy_constptr()
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-1674413"></a>

## boost::intrusive::detail::dummy_constptr::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 44 · function

```
ConstVoidPtr boost::intrusive::detail::dummy_constptr::get_ptr() const
```

Возвращает результат ConstVoidPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает ConstVoidPtr()
```

<a id="sym-1674414"></a>

## boost::intrusive::detail::constptr::constptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 54 · function

```
boost::intrusive::detail::constptr::constptr()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1674415"></a>

## boost::intrusive::detail::constptr::constptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 57 · function

```
boost::intrusive::detail::constptr::constptr(const ConstVoidPtr & ptr)
```

AST · строки 57–59

```
58 Инициализирует — : const_void_ptr_(ptr)
59 Пустое тело функции.
```

<a id="sym-1674416"></a>

## boost::intrusive::detail::constptr::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 61 · function

```
const void * boost::intrusive::detail::constptr::get_ptr() const
```

Возвращает результат boost::movelib::to_raw_pointer с аргументами const_void_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–62

```
62 Возвращает boost::movelib::to_raw_pointer(const_void_ptr_)
```

<a id="sym-1674417"></a>

## boost::intrusive::detail::node_to_value::node_to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 106 · function

```
boost::intrusive::detail::node_to_value::node_to_value(const_value_traits_ptr ptr)
```

AST · строки 106–108

```
107 Инициализирует — : Base(ptr)
108 Пустое тело функции.
```

<a id="sym-1674418"></a>

## boost::intrusive::detail::node_to_value::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 113 · function

```
const_value_traits_ptr boost::intrusive::detail::node_to_value::get_value_traits() const
```

AST · строки 113–114

```
114 Возвращает pointer_traits<const_value_traits_ptr>::static_cast_from(Base::get_ptr())
```

<a id="sym-1674419"></a>

## boost::intrusive::detail::node_to_value::to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 116 · function

```
result_type boost::intrusive::detail::node_to_value::to_value(first_argument_type arg,false_) const
```

AST · строки 116–117

```
117 Возвращает *(value_traits::to_value_ptr(pointer_traits<npointer>::pointer_to(arg)))
```

<a id="sym-1674420"></a>

## boost::intrusive::detail::node_to_value::to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 119 · function

```
result_type boost::intrusive::detail::node_to_value::to_value(first_argument_type arg,true_) const
```

AST · строки 119–120

```
120 Возвращает *(this->get_value_traits()->to_value_ptr(pointer_traits<npointer>::pointer_to(arg)))
```

<a id="sym-1674421"></a>

## boost::intrusive::detail::node_to_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/node_to_value.hpp, строка 122 · function

```
result_type boost::intrusive::detail::node_to_value::operator ()(first_argument_type arg) const
```

AST · строки 122–123

```
123 Возвращает this->to_value(arg, bool_<stateful_value_traits>())
```

<a id="sym-1674422"></a>

## boost::intrusive::detail::offset_from_pointer_to_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/parent_from_member.hpp, строка 37 · function

```
BOOST_INTRUSIVE_FORCEINLINE std::ptrdiff_t boost::intrusive::detail::offset_from_pointer_to_member(const Member Parent::* ptr_to_member)
```

Границы Ctags с фрагментами · строки 37–89

```
40 Ветка препроцессора — #if defined(BOOST_INTRUSIVE_MSVC_ABI_PTR_TO_MEMBER)
43   Объявляет — union caster_union { const Member Parent::* ptr_to_member; int offset; } caster;
52   Вызывает BOOST_INTRUSIVE_STATIC_ASSERT( sizeof(caster) == sizeof(int) )
54   Записывает в caster.ptr_to_member значение ptr_to_member
55   Возвращает std::ptrdiff_t(caster.offset)
74   Ветка препроцессора — #elif defined(__GNUC__) || defined(__HP_aCC) || defined(BOOST_INTEL) || \
76     Объявляет — const Parent * const parent = 0;
77     Объявляет — const char *const member = static_cast<const char*>(static_cast<const void*>(&(parent->*ptr_to_member)));
78     Возвращает std::ptrdiff_t(member - static_cast<const char*>(static_cast<const void*>(parent)))
79     Ветка препроцессора — #else
81       Объявляет — union caster_union { const Member Parent::* ptr_to_member; std::ptrdiff_t offset; } caster;
86       Записывает в caster.ptr_to_member значение ptr_to_member
87       Возвращает caster.offset - 1
```

<a id="sym-1674423"></a>

## boost::intrusive::detail::parent_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/parent_from_member.hpp, строка 92 · function

```
BOOST_INTRUSIVE_FORCEINLINE Parent * boost::intrusive::detail::parent_from_member(Member * member,const Member Parent::* ptr_to_member)
```

AST · строки 92–96

```
94 Возвращает boost::move_detail::launder(reinterpret_cast<Parent*> (reinterpret_cast<std::size_t>(member) - static_cast<std::size_t>(offset_from_pointer_to_member(ptr_to_member))))
```

<a id="sym-1674424"></a>

## boost::intrusive::detail::parent_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/parent_from_member.hpp, строка 99 · function

```
BOOST_INTRUSIVE_FORCEINLINE const Parent * boost::intrusive::detail::parent_from_member(const Member * member,const Member Parent::* ptr_to_member)
```

AST · строки 99–103

```
101 Возвращает boost::move_detail::launder(reinterpret_cast<const Parent*> ( reinterpret_cast<std::size_t>(member) - static_cast<std::size_t>(offset_from_pointer_to_member(ptr_to_member)) ))
```

<a id="sym-1674425"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 77 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_parent(const_node_ptr n)
```

AST · строки 77–78

```
78 Возвращает n->parent_
```

<a id="sym-1674426"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 80 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_parent(node_ptr n)
```

AST · строки 80–81

```
81 Возвращает n->parent_
```

<a id="sym-1674427"></a>

## boost::intrusive::default_rbtree_node_traits_impl::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 83 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_rbtree_node_traits_impl::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->parent_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–84

```
84 Записывает в n->parent_ значение p
```

<a id="sym-1674428"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 86 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_left(const_node_ptr n)
```

AST · строки 86–87

```
87 Возвращает n->left_
```

<a id="sym-1674429"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 89 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_left(node_ptr n)
```

AST · строки 89–90

```
90 Возвращает n->left_
```

<a id="sym-1674430"></a>

## boost::intrusive::default_rbtree_node_traits_impl::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 92 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_rbtree_node_traits_impl::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->left_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–93

```
93 Записывает в n->left_ значение l
```

<a id="sym-1674431"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 95 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_right(const_node_ptr n)
```

AST · строки 95–96

```
96 Возвращает n->right_
```

<a id="sym-1674432"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 98 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::default_rbtree_node_traits_impl::get_right(node_ptr n)
```

AST · строки 98–99

```
99 Возвращает n->right_
```

<a id="sym-1674433"></a>

## boost::intrusive::default_rbtree_node_traits_impl::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 101 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_rbtree_node_traits_impl::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->right_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–102

```
102 Записывает в n->right_ значение r
```

<a id="sym-1674434"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 104 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::default_rbtree_node_traits_impl::get_color(const_node_ptr n)
```

AST · строки 104–105

```
105 Возвращает n->color_
```

<a id="sym-1674435"></a>

## boost::intrusive::default_rbtree_node_traits_impl::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 107 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::default_rbtree_node_traits_impl::get_color(node_ptr n)
```

AST · строки 107–108

```
108 Возвращает n->color_
```

<a id="sym-1674436"></a>

## boost::intrusive::default_rbtree_node_traits_impl::set_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 110 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::default_rbtree_node_traits_impl::set_color(node_ptr n,color c)
```

Выполняет присваивание n->color_ из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–111

```
111 Записывает в n->color_ значение c
```

<a id="sym-1674437"></a>

## boost::intrusive::default_rbtree_node_traits_impl::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 113 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::default_rbtree_node_traits_impl::black()
```

AST · строки 113–114

```
114 Возвращает node::black_t
```

<a id="sym-1674438"></a>

## boost::intrusive::default_rbtree_node_traits_impl::red

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 116 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::default_rbtree_node_traits_impl::red()
```

AST · строки 116–117

```
117 Возвращает node::red_t
```

<a id="sym-1674439"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 133 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_parent(const_node_ptr n)
```

Возвращает результат ptr_bit::get_pointer с аргументами n->parent_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–134

```
134 Возвращает ptr_bit::get_pointer(n->parent_)
```

<a id="sym-1674440"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 136 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_parent(node_ptr n)
```

Возвращает результат ptr_bit::get_pointer с аргументами n->parent_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–137

```
137 Возвращает ptr_bit::get_pointer(n->parent_)
```

<a id="sym-1674441"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 139 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_rbtree_node_traits_impl::set_parent(node_ptr n,node_ptr p)
```

Передаёт управление ptr_bit::set_pointer с аргументами n->parent_, p. Сам вызов записан как отдельная инструкция.

AST · строки 139–140

```
140 Вызывает ptr_bit::set_pointer(n->parent_, p)
```

<a id="sym-1674442"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 142 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_left(const_node_ptr n)
```

AST · строки 142–143

```
143 Возвращает n->left_
```

<a id="sym-1674443"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 145 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_left(node_ptr n)
```

AST · строки 145–146

```
146 Возвращает n->left_
```

<a id="sym-1674444"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 148 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_rbtree_node_traits_impl::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->left_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–149

```
149 Записывает в n->left_ значение l
```

<a id="sym-1674445"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 151 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_right(const_node_ptr n)
```

AST · строки 151–152

```
152 Возвращает n->right_
```

<a id="sym-1674446"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 154 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::compact_rbtree_node_traits_impl::get_right(node_ptr n)
```

AST · строки 154–155

```
155 Возвращает n->right_
```

<a id="sym-1674447"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 157 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_rbtree_node_traits_impl::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->right_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–158

```
158 Записывает в n->right_ значение r
```

<a id="sym-1674448"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 160 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::compact_rbtree_node_traits_impl::get_color(const_node_ptr n)
```

AST · строки 160–161

```
161 Возвращает (color)ptr_bit::get_bits(n->parent_)
```

<a id="sym-1674449"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::get_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 163 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::compact_rbtree_node_traits_impl::get_color(node_ptr n)
```

AST · строки 163–164

```
164 Возвращает (color)ptr_bit::get_bits(n->parent_)
```

<a id="sym-1674450"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::set_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 166 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::compact_rbtree_node_traits_impl::set_color(node_ptr n,color c)
```

Передаёт управление ptr_bit::set_bits с аргументами n->parent_, c != 0. Сам вызов записан как отдельная инструкция.

AST · строки 166–167

```
167 Вызывает ptr_bit::set_bits(n->parent_, c != 0)
```

<a id="sym-1674451"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 169 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::compact_rbtree_node_traits_impl::black()
```

AST · строки 169–170

```
170 Возвращает node::black_t
```

<a id="sym-1674452"></a>

## boost::intrusive::compact_rbtree_node_traits_impl::red

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/rbtree_node.hpp, строка 172 · function

```
BOOST_INTRUSIVE_FORCEINLINE color boost::intrusive::compact_rbtree_node_traits_impl::red()
```

AST · строки 172–173

```
173 Возвращает node::red_t
```

<a id="sym-1674453"></a>

## boost::intrusive::detail::null_disposer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/simple_disposers.hpp, строка 34 · function

```
void boost::intrusive::detail::null_disposer::operator ()(Pointer)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-1674454"></a>

## boost::intrusive::detail::init_disposer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/simple_disposers.hpp, строка 44 · function

```
void boost::intrusive::detail::init_disposer::operator ()(node_ptr p)
```

Передаёт управление NodeAlgorithms::init с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 44–45

```
45 Вызывает NodeAlgorithms::init(p)
```

<a id="sym-1674455"></a>

## boost::intrusive::detail::size_holder::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 36 · function

```
SizeType boost::intrusive::detail::size_holder::get_size() const
```

AST · строки 36–37

```
37 Возвращает size_
```

<a id="sym-1674456"></a>

## boost::intrusive::detail::size_holder::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 39 · function

```
void boost::intrusive::detail::size_holder::set_size(SizeType size)
```

Выполняет присваивание size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–40

```
40 Записывает в size_ значение size
```

<a id="sym-1674457"></a>

## boost::intrusive::detail::size_holder::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 42 · function

```
void boost::intrusive::detail::size_holder::decrement()
```

AST · строки 42–43

```
43 Операция — --size_
```

<a id="sym-1674458"></a>

## boost::intrusive::detail::size_holder::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 45 · function

```
void boost::intrusive::detail::size_holder::increment()
```

AST · строки 45–46

```
46 Операция — ++size_
```

<a id="sym-1674459"></a>

## boost::intrusive::detail::size_holder::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 48 · function

```
void boost::intrusive::detail::size_holder::increase(SizeType n)
```

AST · строки 48–49

```
49 Обновляет size_ операцией += с n
```

<a id="sym-1674460"></a>

## boost::intrusive::detail::size_holder::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 51 · function

```
void boost::intrusive::detail::size_holder::decrease(SizeType n)
```

AST · строки 51–52

```
52 Обновляет size_ операцией -= с n
```

<a id="sym-1674461"></a>

## boost::intrusive::detail::size_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 54 · function

```
void boost::intrusive::detail::size_holder::swap(size_holder & other)
```

AST · строки 54–55

```
55 Объявляет — SizeType tmp(size_);
55 Записывает в size_ значение other.size_
55 Записывает в other.size_ значение tmp
```

<a id="sym-1674462"></a>

## boost::intrusive::detail::size_holder::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 66 · function

```
size_type boost::intrusive::detail::size_holder::get_size() const
```

AST · строки 66–67

```
67 Возвращает 0
```

<a id="sym-1674463"></a>

## boost::intrusive::detail::size_holder::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 69 · function

```
void boost::intrusive::detail::size_holder::set_size(size_type)
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-1674464"></a>

## boost::intrusive::detail::size_holder::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 72 · function

```
void boost::intrusive::detail::size_holder::decrement()
```

AST · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-1674465"></a>

## boost::intrusive::detail::size_holder::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 75 · function

```
void boost::intrusive::detail::size_holder::increment()
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1674466"></a>

## boost::intrusive::detail::size_holder::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 78 · function

```
void boost::intrusive::detail::size_holder::increase(SizeType)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1674467"></a>

## boost::intrusive::detail::size_holder::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 81 · function

```
void boost::intrusive::detail::size_holder::decrease(SizeType)
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1674468"></a>

## boost::intrusive::detail::size_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/size_holder.hpp, строка 84 · function

```
void boost::intrusive::detail::size_holder::swap(size_holder)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1674469"></a>

## boost::intrusive::slist_iterator::slist_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 65 · function

```
boost::intrusive::slist_iterator::slist_iterator()
```

AST · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-1674470"></a>

## boost::intrusive::slist_iterator::slist_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 68 · function

```
boost::intrusive::slist_iterator::slist_iterator(node_ptr nodeptr,const_value_traits_ptr traits_ptr)
```

AST · строки 68–70

```
69 Инициализирует — : members_(nodeptr, traits_ptr)
70 Пустое тело функции.
```

<a id="sym-1674471"></a>

## boost::intrusive::slist_iterator::slist_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 72 · function

```
boost::intrusive::slist_iterator::slist_iterator(node_ptr nodeptr)
```

AST · строки 72–74

```
73 Инициализирует — : members_(nodeptr, const_value_traits_ptr())
74 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((stateful_value_traits == false))
```

<a id="sym-1674472"></a>

## boost::intrusive::slist_iterator::slist_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 76 · function

```
boost::intrusive::slist_iterator::slist_iterator(const slist_iterator & other)
```

AST · строки 76–78

```
77 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
78 Пустое тело функции.
```

<a id="sym-1674473"></a>

## boost::intrusive::slist_iterator::slist_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 80 · function

```
boost::intrusive::slist_iterator::slist_iterator(const nonconst_iterator & other)
```

AST · строки 80–82

```
81 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
82 Пустое тело функции.
```

<a id="sym-1674474"></a>

## boost::intrusive::slist_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 84 · function

```
slist_iterator & boost::intrusive::slist_iterator::operator =(const slist_iterator & other)
```

Границы Ctags · строки 84–85

```
85 Записывает в members_.nodeptr_ значение other.members_.nodeptr_
85 Возвращает *this
```

<a id="sym-1674475"></a>

## boost::intrusive::slist_iterator::pointed_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 87 · function

```
node_ptr boost::intrusive::slist_iterator::pointed_node() const
```

AST · строки 87–88

```
88 Возвращает members_.nodeptr_
```

<a id="sym-1674476"></a>

## boost::intrusive::slist_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 90 · function

```
slist_iterator & boost::intrusive::slist_iterator::operator =(node_ptr n)
```

Границы Ctags · строки 90–91

```
91 Записывает в members_.nodeptr_ значение n
91 Возвращает static_cast<slist_iterator&>(*this)
```

<a id="sym-1674477"></a>

## boost::intrusive::slist_iterator::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 93 · function

```
const_value_traits_ptr boost::intrusive::slist_iterator::get_value_traits() const
```

Возвращает результат members_.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает members_.get_ptr()
```

<a id="sym-1674478"></a>

## boost::intrusive::slist_iterator::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 96 · function

```
bool boost::intrusive::slist_iterator::operator !() const
```

Возвращает результат применения оператора ! к members_.nodeptr_.

AST · строки 96–97

```
97 Возвращает !members_.nodeptr_
```

<a id="sym-1674479"></a>

## boost::intrusive::slist_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 100 · function

```
slist_iterator & boost::intrusive::slist_iterator::operator ++()
```

Границы Ctags · строки 100–104

```
102 Записывает в members_.nodeptr_ значение node_traits::get_next(members_.nodeptr_)
103 Возвращает static_cast<slist_iterator&> (*this)
```

<a id="sym-1674480"></a>

## boost::intrusive::slist_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 106 · function

```
slist_iterator boost::intrusive::slist_iterator::operator ++(int)
```

AST · строки 106–111

```
108 Объявляет — slist_iterator result (*this);
109 Записывает в members_.nodeptr_ значение node_traits::get_next(members_.nodeptr_)
110 Возвращает result
```

<a id="sym-1674481"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 113 · function

```
bool boost::intrusive::operator ==(const slist_iterator & l,const slist_iterator & r)
```

AST · строки 113–114

```
114 Возвращает l.pointed_node() == r.pointed_node()
```

<a id="sym-1674482"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 116 · function

```
bool boost::intrusive::operator !=(const slist_iterator & l,const slist_iterator & r)
```

AST · строки 116–117

```
117 Возвращает l.pointed_node() != r.pointed_node()
```

<a id="sym-1674483"></a>

## boost::intrusive::slist_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 119 · function

```
reference boost::intrusive::slist_iterator::operator *() const
```

AST с фрагментами · строки 119–120

```
120 Возвращает *operator->()
```

<a id="sym-1674484"></a>

## boost::intrusive::slist_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 122 · function

```
pointer boost::intrusive::slist_iterator::operator ->() const
```

AST · строки 122–123

```
123 Возвращает this->operator_arrow(detail::bool_<stateful_value_traits>())
```

<a id="sym-1674485"></a>

## boost::intrusive::slist_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 125 · function

```
slist_iterator<ValueTraits,false> boost::intrusive::slist_iterator::unconst() const
```

AST · строки 125–126

```
126 Возвращает slist_iterator<ValueTraits, false>(this->pointed_node(), this->get_value_traits())
```

<a id="sym-1674486"></a>

## boost::intrusive::slist_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 130 · function

```
pointer boost::intrusive::slist_iterator::operator_arrow(detail::false_) const
```

Возвращает результат ValueTraits::to_value_ptr с аргументами members_.nodeptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–131

```
131 Возвращает ValueTraits::to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674487"></a>

## boost::intrusive::slist_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_iterator.hpp, строка 133 · function

```
pointer boost::intrusive::slist_iterator::operator_arrow(detail::true_) const
```

AST · строки 133–134

```
134 Возвращает this->get_value_traits()->to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674488"></a>

## boost::intrusive::slist_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_node.hpp, строка 49 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::slist_node_traits::get_next(const_node_ptr n)
```

AST · строки 49–50

```
50 Возвращает n->next_
```

<a id="sym-1674489"></a>

## boost::intrusive::slist_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_node.hpp, строка 52 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::slist_node_traits::get_next(node_ptr n)
```

AST · строки 52–53

```
53 Возвращает n->next_
```

<a id="sym-1674490"></a>

## boost::intrusive::slist_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/slist_node.hpp, строка 55 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::slist_node_traits::set_next(node_ptr n,node_ptr next)
```

Выполняет присваивание n->next_ из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–56

```
56 Записывает в n->next_ значение next
```

<a id="sym-1674491"></a>

## boost::intrusive::detail::operator_arrow_proxy::operator_arrow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 36 · function

```
boost::intrusive::detail::operator_arrow_proxy::operator_arrow_proxy(const PseudoReference & px)
```

AST · строки 36–38

```
37 Инициализирует — : m_value(px)
38 Пустое тело функции.
```

<a id="sym-1674492"></a>

## boost::intrusive::detail::operator_arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 40 · function

```
PseudoReference * boost::intrusive::detail::operator_arrow_proxy::operator ->() const
```

Применяет унарный оператор & к m_value и возвращает результат.

AST · строки 40–40

```
40 Возвращает &m_value
```

<a id="sym-1674493"></a>

## boost::intrusive::detail::operator_arrow_proxy::operator_arrow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 50 · function

```
boost::intrusive::detail::operator_arrow_proxy::operator_arrow_proxy(T & px)
```

AST · строки 50–52

```
51 Инициализирует — : m_value(px)
52 Пустое тело функции.
```

<a id="sym-1674494"></a>

## boost::intrusive::detail::operator_arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 54 · function

```
T * boost::intrusive::detail::operator_arrow_proxy::operator ->() const
```

Применяет унарный оператор & к m_value и возвращает результат.

AST · строки 54–54

```
54 Возвращает &m_value
```

<a id="sym-1674495"></a>

## boost::intrusive::detail::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 71 · function

```
boost::intrusive::detail::transform_iterator::transform_iterator(const Iterator & it,const UnaryFunction & f=UnaryFunction ())
```

AST · строки 71–73

```
72 Инициализирует — : members_(it, f)
73 Пустое тело функции.
```

<a id="sym-1674496"></a>

## boost::intrusive::detail::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 75 · function

```
boost::intrusive::detail::transform_iterator::transform_iterator()
```

AST · строки 75–77

```
76 Инициализирует — : members_()
77 Пустое тело функции.
```

<a id="sym-1674497"></a>

## boost::intrusive::detail::transform_iterator::get_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 79 · function

```
Iterator boost::intrusive::detail::transform_iterator::get_it() const
```

AST · строки 79–80

```
80 Возвращает members_.m_it
```

<a id="sym-1674498"></a>

## boost::intrusive::detail::transform_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 83 · function

```
transform_iterator & boost::intrusive::detail::transform_iterator::operator ++()
```

Границы Ctags · строки 83–84

```
84 Вызывает increment()
84 Возвращает *this
```

<a id="sym-1674499"></a>

## boost::intrusive::detail::transform_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 86 · function

```
transform_iterator boost::intrusive::detail::transform_iterator::operator ++(int)
```

AST · строки 86–91

```
88 Объявляет — transform_iterator result (*this);
89 Вызывает increment()
90 Возвращает result
```

<a id="sym-1674500"></a>

## boost::intrusive::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 93 · function

```
bool boost::intrusive::detail::operator ==(const transform_iterator & i,const transform_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает i.equal(i2)
```

<a id="sym-1674501"></a>

## boost::intrusive::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 96 · function

```
bool boost::intrusive::detail::operator !=(const transform_iterator & i,const transform_iterator & i2)
```

AST · строки 96–97

```
97 Возвращает !(i == i2)
```

<a id="sym-1674502"></a>

## boost::intrusive::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 99 · function

```
Iterator::difference_type boost::intrusive::detail::operator -(const transform_iterator & i,const transform_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–100

```
100 Возвращает i2.distance_to(i)
```

<a id="sym-1674503"></a>

## boost::intrusive::detail::transform_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 103 · function

```
transform_iterator & boost::intrusive::detail::transform_iterator::operator +=(typename Iterator::difference_type off)
```

Границы Ctags · строки 103–104

```
104 Вызывает this->advance(off)
104 Возвращает *this
```

<a id="sym-1674504"></a>

## boost::intrusive::detail::transform_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 106 · function

```
transform_iterator boost::intrusive::detail::transform_iterator::operator +(typename Iterator::difference_type off) const
```

AST · строки 106–111

```
108 Объявляет — transform_iterator other(*this);
109 Вызывает other.advance(off)
110 Возвращает other
```

<a id="sym-1674505"></a>

## boost::intrusive::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 113 · function

```
transform_iterator boost::intrusive::detail::operator +(typename Iterator::difference_type off,const transform_iterator & right)
```

AST · строки 113–114

```
114 Возвращает right + off
```

<a id="sym-1674506"></a>

## boost::intrusive::detail::transform_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 116 · function

```
transform_iterator & boost::intrusive::detail::transform_iterator::operator -=(typename Iterator::difference_type off)
```

Границы Ctags · строки 116–117

```
117 Вызывает this->advance(-off)
117 Возвращает *this
```

<a id="sym-1674507"></a>

## boost::intrusive::detail::transform_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 119 · function

```
transform_iterator boost::intrusive::detail::transform_iterator::operator -(typename Iterator::difference_type off) const
```

AST · строки 119–120

```
120 Возвращает *this + (-off)
```

<a id="sym-1674508"></a>

## boost::intrusive::detail::transform_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 122 · function

```
UnaryFunction::result_type boost::intrusive::detail::transform_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–123

```
123 Возвращает dereference()
```

<a id="sym-1674509"></a>

## boost::intrusive::detail::transform_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 126 · function

```
operator_arrow_proxy<typename UnaryFunction::result_type> boost::intrusive::detail::transform_iterator::operator ->() const
```

AST · строки 126–127

```
127 Возвращает operator_arrow_proxy<typename UnaryFunction::result_type>(dereference())
```

<a id="sym-1674510"></a>

## boost::intrusive::detail::transform_iterator::members::members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 133 · function

```
boost::intrusive::detail::transform_iterator::members::members(const Iterator & it,const UnaryFunction & f)
```

AST · строки 133–135

```
134 Инициализирует — : UnaryFunction(f), m_it(it)
135 Пустое тело функции.
```

<a id="sym-1674511"></a>

## boost::intrusive::detail::transform_iterator::members::members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 137 · function

```
boost::intrusive::detail::transform_iterator::members::members()
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-1674512"></a>

## boost::intrusive::detail::transform_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 144 · function

```
void boost::intrusive::detail::transform_iterator::increment()
```

AST · строки 144–145

```
145 Операция — ++members_.m_it
```

<a id="sym-1674513"></a>

## boost::intrusive::detail::transform_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 147 · function

```
void boost::intrusive::detail::transform_iterator::decrement()
```

AST · строки 147–148

```
148 Операция — --members_.m_it
```

<a id="sym-1674514"></a>

## boost::intrusive::detail::transform_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 150 · function

```
bool boost::intrusive::detail::transform_iterator::equal(const transform_iterator & other) const
```

Результат определяет оператор == для левого операнда members_.m_it и правого операнда other.members_.m_it.

AST · строки 150–151

```
151 Возвращает members_.m_it == other.members_.m_it
```

<a id="sym-1674515"></a>

## boost::intrusive::detail::transform_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 153 · function

```
bool boost::intrusive::detail::transform_iterator::less(const transform_iterator & other) const
```

Результат определяет оператор < для левого операнда other.members_.m_it и правого операнда members_.m_it.

AST · строки 153–154

```
154 Возвращает other.members_.m_it < members_.m_it
```

<a id="sym-1674516"></a>

## boost::intrusive::detail::transform_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 156 · function

```
UnaryFunction::result_type boost::intrusive::detail::transform_iterator::dereference() const
```

Возвращает результат members_ с аргументами *members_.m_it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–157

```
157 Возвращает members_(*members_.m_it)
```

<a id="sym-1674517"></a>

## boost::intrusive::detail::transform_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 159 · function

```
void boost::intrusive::detail::transform_iterator::advance(typename Iterator::difference_type n)
```

Передаёт управление boost::intrusive::iterator_advance с аргументами members_.m_it, n. Сам вызов записан как отдельная инструкция.

AST · строки 159–160

```
160 Вызывает boost::intrusive::iterator_advance(members_.m_it, n)
```

<a id="sym-1674518"></a>

## boost::intrusive::detail::transform_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/transform_iterator.hpp, строка 162 · function

```
Iterator::difference_type boost::intrusive::detail::transform_iterator::distance_to(const transform_iterator & other) const
```

Возвращает результат boost::intrusive::iterator_distance с аргументами other.members_.m_it, members_.m_it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–163

```
163 Возвращает boost::intrusive::iterator_distance(other.members_.m_it, members_.m_it)
```

<a id="sym-1674519"></a>

## boost::intrusive::tree_iterator::unspecified_bool_type_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 56 · function

```
void boost::intrusive::tree_iterator::unspecified_bool_type_func() const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1674520"></a>

## boost::intrusive::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 71 · function

```
boost::intrusive::tree_iterator::tree_iterator()
```

AST · строки 71–72

```
72 Пустое тело функции.
```

<a id="sym-1674521"></a>

## boost::intrusive::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 74 · function

```
boost::intrusive::tree_iterator::tree_iterator(node_ptr nodeptr,const_value_traits_ptr traits_ptr)
```

AST · строки 74–76

```
75 Инициализирует — : members_(nodeptr, traits_ptr)
76 Пустое тело функции.
```

<a id="sym-1674522"></a>

## boost::intrusive::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 78 · function

```
boost::intrusive::tree_iterator::tree_iterator(const tree_iterator & other)
```

AST · строки 78–80

```
79 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
80 Пустое тело функции.
```

<a id="sym-1674523"></a>

## boost::intrusive::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 82 · function

```
boost::intrusive::tree_iterator::tree_iterator(const nonconst_iterator & other)
```

AST · строки 82–84

```
83 Инициализирует — : members_(other.pointed_node(), other.get_value_traits())
84 Пустое тело функции.
```

<a id="sym-1674524"></a>

## boost::intrusive::tree_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 86 · function

```
tree_iterator & boost::intrusive::tree_iterator::operator =(const tree_iterator & other)
```

Границы Ctags · строки 86–87

```
87 Записывает в members_.nodeptr_ значение other.members_.nodeptr_
87 Возвращает *this
```

<a id="sym-1674525"></a>

## boost::intrusive::tree_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 89 · function

```
tree_iterator & boost::intrusive::tree_iterator::operator =(node_ptr nodeptr)
```

Границы Ctags · строки 89–90

```
90 Записывает в members_.nodeptr_ значение nodeptr
90 Возвращает *this
```

<a id="sym-1674526"></a>

## boost::intrusive::tree_iterator::pointed_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 92 · function

```
node_ptr boost::intrusive::tree_iterator::pointed_node() const
```

AST · строки 92–93

```
93 Возвращает members_.nodeptr_
```

<a id="sym-1674527"></a>

## boost::intrusive::tree_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 96 · function

```
tree_iterator & boost::intrusive::tree_iterator::operator ++()
```

Границы Ctags · строки 96–100

```
98 Записывает в members_.nodeptr_ значение node_algorithms::next_node(members_.nodeptr_)
99 Возвращает *this
```

<a id="sym-1674528"></a>

## boost::intrusive::tree_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 102 · function

```
tree_iterator boost::intrusive::tree_iterator::operator ++(int)
```

AST · строки 102–107

```
104 Объявляет — tree_iterator result (*this);
105 Записывает в members_.nodeptr_ значение node_algorithms::next_node(members_.nodeptr_)
106 Возвращает result
```

<a id="sym-1674529"></a>

## boost::intrusive::tree_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 109 · function

```
tree_iterator & boost::intrusive::tree_iterator::operator --()
```

Границы Ctags · строки 109–113

```
111 Записывает в members_.nodeptr_ значение node_algorithms::prev_node(members_.nodeptr_)
112 Возвращает *this
```

<a id="sym-1674530"></a>

## boost::intrusive::tree_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 115 · function

```
tree_iterator boost::intrusive::tree_iterator::operator --(int)
```

AST · строки 115–120

```
117 Объявляет — tree_iterator result (*this);
118 Записывает в members_.nodeptr_ значение node_algorithms::prev_node(members_.nodeptr_)
119 Возвращает result
```

<a id="sym-1674531"></a>

## boost::intrusive::tree_iterator::go_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 122 · function

```
tree_iterator & boost::intrusive::tree_iterator::go_left()
```

Границы Ctags · строки 122–126

```
124 Записывает в members_.nodeptr_ значение node_traits::get_left(members_.nodeptr_)
125 Возвращает *this
```

<a id="sym-1674532"></a>

## boost::intrusive::tree_iterator::go_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 128 · function

```
tree_iterator & boost::intrusive::tree_iterator::go_right()
```

Границы Ctags · строки 128–132

```
130 Записывает в members_.nodeptr_ значение node_traits::get_right(members_.nodeptr_)
131 Возвращает *this
```

<a id="sym-1674533"></a>

## boost::intrusive::tree_iterator::go_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 134 · function

```
tree_iterator & boost::intrusive::tree_iterator::go_parent()
```

Границы Ctags · строки 134–138

```
136 Записывает в members_.nodeptr_ значение node_traits::get_parent(members_.nodeptr_)
137 Возвращает *this
```

<a id="sym-1674534"></a>

## boost::intrusive::tree_iterator::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 140 · function

```
boost::intrusive::tree_iterator::operator unspecified_bool_type() const
```

Границы Ctags · строки 140–141

```
141 Возвращает members_.nodeptr_ ? &tree_iterator::unspecified_bool_type_func : 0
```

<a id="sym-1674535"></a>

## boost::intrusive::tree_iterator::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 143 · function

```
bool boost::intrusive::tree_iterator::operator !() const
```

Возвращает результат применения оператора ! к members_.nodeptr_.

AST · строки 143–144

```
144 Возвращает !members_.nodeptr_
```

<a id="sym-1674536"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 146 · function

```
bool boost::intrusive::operator ==(const tree_iterator & l,const tree_iterator & r)
```

AST · строки 146–147

```
147 Возвращает l.pointed_node() == r.pointed_node()
```

<a id="sym-1674537"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 149 · function

```
bool boost::intrusive::operator !=(const tree_iterator & l,const tree_iterator & r)
```

AST · строки 149–150

```
150 Возвращает !(l == r)
```

<a id="sym-1674538"></a>

## boost::intrusive::tree_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 152 · function

```
reference boost::intrusive::tree_iterator::operator *() const
```

AST с фрагментами · строки 152–153

```
153 Возвращает *operator->()
```

<a id="sym-1674539"></a>

## boost::intrusive::tree_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 155 · function

```
pointer boost::intrusive::tree_iterator::operator ->() const
```

AST · строки 155–156

```
156 Возвращает this->operator_arrow(detail::bool_<stateful_value_traits>())
```

<a id="sym-1674540"></a>

## boost::intrusive::tree_iterator::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 158 · function

```
const_value_traits_ptr boost::intrusive::tree_iterator::get_value_traits() const
```

Возвращает результат members_.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–159

```
159 Возвращает members_.get_ptr()
```

<a id="sym-1674541"></a>

## boost::intrusive::tree_iterator::end_iterator_from_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 161 · function

```
tree_iterator boost::intrusive::tree_iterator::end_iterator_from_it() const
```

AST · строки 161–164

```
163 Возвращает tree_iterator(node_algorithms::get_header(this->pointed_node()), this->get_value_traits())
```

<a id="sym-1674542"></a>

## boost::intrusive::tree_iterator::unconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 166 · function

```
tree_iterator<value_traits,false> boost::intrusive::tree_iterator::unconst() const
```

AST · строки 166–167

```
167 Возвращает tree_iterator<value_traits, false>(this->pointed_node(), this->get_value_traits())
```

<a id="sym-1674543"></a>

## boost::intrusive::tree_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 170 · function

```
pointer boost::intrusive::tree_iterator::operator_arrow(detail::false_) const
```

Возвращает результат ValueTraits::to_value_ptr с аргументами members_.nodeptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–171

```
171 Возвращает ValueTraits::to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674544"></a>

## boost::intrusive::tree_iterator::operator_arrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_iterator.hpp, строка 173 · function

```
pointer boost::intrusive::tree_iterator::operator_arrow(detail::true_) const
```

AST · строки 173–174

```
174 Возвращает this->get_value_traits()->to_value_ptr(members_.nodeptr_)
```

<a id="sym-1674545"></a>

## boost::intrusive::tree_node_traits::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 47 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_parent(const_node_ptr n)
```

AST · строки 47–48

```
48 Возвращает n->parent_
```

<a id="sym-1674546"></a>

## boost::intrusive::tree_node_traits::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 50 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_parent(node_ptr n)
```

AST · строки 50–51

```
51 Возвращает n->parent_
```

<a id="sym-1674547"></a>

## boost::intrusive::tree_node_traits::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 53 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::tree_node_traits::set_parent(node_ptr n,node_ptr p)
```

Выполняет присваивание n->parent_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–54

```
54 Записывает в n->parent_ значение p
```

<a id="sym-1674548"></a>

## boost::intrusive::tree_node_traits::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 56 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_left(const_node_ptr n)
```

AST · строки 56–57

```
57 Возвращает n->left_
```

<a id="sym-1674549"></a>

## boost::intrusive::tree_node_traits::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 59 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_left(node_ptr n)
```

AST · строки 59–60

```
60 Возвращает n->left_
```

<a id="sym-1674550"></a>

## boost::intrusive::tree_node_traits::set_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 62 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::tree_node_traits::set_left(node_ptr n,node_ptr l)
```

Выполняет присваивание n->left_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–63

```
63 Записывает в n->left_ значение l
```

<a id="sym-1674551"></a>

## boost::intrusive::tree_node_traits::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 65 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_right(const_node_ptr n)
```

AST · строки 65–66

```
66 Возвращает n->right_
```

<a id="sym-1674552"></a>

## boost::intrusive::tree_node_traits::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 68 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::tree_node_traits::get_right(node_ptr n)
```

AST · строки 68–69

```
69 Возвращает n->right_
```

<a id="sym-1674553"></a>

## boost::intrusive::tree_node_traits::set_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_node.hpp, строка 71 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::tree_node_traits::set_right(node_ptr n,node_ptr r)
```

Выполняет присваивание n->right_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–72

```
72 Записывает в n->right_ значение r
```

<a id="sym-1674554"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 62 · function

```
boost::intrusive::tree_value_compare::tree_value_compare()
```

AST · строки 62–64

```
63 Инициализирует — : base_t()
64 Пустое тело функции.
```

<a id="sym-1674555"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 66 · function

```
boost::intrusive::tree_value_compare::tree_value_compare(const key_compare & kcomp)
```

AST · строки 66–68

```
67 Инициализирует — : base_t(kcomp)
68 Пустое тело функции.
```

<a id="sym-1674556"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 70 · function

```
boost::intrusive::tree_value_compare::tree_value_compare(const tree_value_compare & x)
```

AST · строки 70–72

```
71 Инициализирует — : base_t(x.base_t::get())
72 Пустое тело функции.
```

<a id="sym-1674557"></a>

## boost::intrusive::tree_value_compare::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 74 · function

```
tree_value_compare & boost::intrusive::tree_value_compare::operator =(const tree_value_compare & x)
```

Границы Ctags · строки 74–75

```
75 Записывает в this->base_t::get() значение x.base_t::get()
75 Возвращает *this
```

<a id="sym-1674558"></a>

## boost::intrusive::tree_value_compare::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 77 · function

```
tree_value_compare & boost::intrusive::tree_value_compare::operator =(const key_compare & x)
```

Границы Ctags · строки 77–78

```
78 Записывает в this->base_t::get() значение x
78 Возвращает *this
```

<a id="sym-1674559"></a>

## boost::intrusive::tree_value_compare::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 80 · function

```
const key_compare & boost::intrusive::tree_value_compare::key_comp() const
```

Границы Ctags · строки 80–81

```
81 Возвращает static_cast<const key_compare &>(*this)
```

<a id="sym-1674560"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 83 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key) const
```

AST · строки 83–84

```
84 Возвращает this->key_comp()(key)
```

<a id="sym-1674561"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 86 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const value_type & value) const
```

AST · строки 86–87

```
87 Возвращает this->key_comp()(KeyOfValue()(value))
```

<a id="sym-1674562"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 90 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const U & nonkey,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 90–92

```
92 Возвращает this->key_comp()(nonkey)
```

<a id="sym-1674563"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 94 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key1,const key_type & key2) const
```

AST · строки 94–95

```
95 Возвращает this->key_comp()(key1, key2)
```

<a id="sym-1674564"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 97 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const value_type & value1,const value_type & value2) const
```

AST · строки 97–98

```
98 Возвращает this->key_comp()(KeyOfValue()(value1), KeyOfValue()(value2))
```

<a id="sym-1674565"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 100 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key1,const value_type & value2) const
```

AST · строки 100–101

```
101 Возвращает this->key_comp()(key1, KeyOfValue()(value2))
```

<a id="sym-1674566"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 103 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const value_type & value1,const key_type & key2) const
```

AST · строки 103–104

```
104 Возвращает this->key_comp()(KeyOfValue()(value1), key2)
```

<a id="sym-1674567"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 107 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key1,const U & nonkey2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 107–109

```
109 Возвращает this->key_comp()(key1, nonkey2)
```

<a id="sym-1674568"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 112 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const U & nonkey1,const key_type & key2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 112–114

```
114 Возвращает this->key_comp()(nonkey1, key2)
```

<a id="sym-1674569"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 117 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const value_type & value1,const U & nonvalue2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 117–119

```
119 Возвращает this->key_comp()(KeyOfValue()(value1), nonvalue2)
```

<a id="sym-1674570"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 122 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const U & nonvalue1,const value_type & value2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 122–124

```
124 Возвращает this->key_comp()(nonvalue1, KeyOfValue()(value2))
```

<a id="sym-1674571"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 140 · function

```
boost::intrusive::tree_value_compare::tree_value_compare()
```

AST · строки 140–142

```
141 Инициализирует — : base_t()
142 Пустое тело функции.
```

<a id="sym-1674572"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 144 · function

```
boost::intrusive::tree_value_compare::tree_value_compare(const key_compare & kcomp)
```

AST · строки 144–146

```
145 Инициализирует — : base_t(kcomp)
146 Пустое тело функции.
```

<a id="sym-1674573"></a>

## boost::intrusive::tree_value_compare::tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 148 · function

```
boost::intrusive::tree_value_compare::tree_value_compare(const tree_value_compare & x)
```

AST · строки 148–150

```
149 Инициализирует — : base_t(x.base_t::get())
150 Пустое тело функции.
```

<a id="sym-1674574"></a>

## boost::intrusive::tree_value_compare::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 152 · function

```
tree_value_compare & boost::intrusive::tree_value_compare::operator =(const tree_value_compare & x)
```

Границы Ctags · строки 152–153

```
153 Записывает в this->base_t::get() значение x.base_t::get()
153 Возвращает *this
```

<a id="sym-1674575"></a>

## boost::intrusive::tree_value_compare::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 155 · function

```
tree_value_compare & boost::intrusive::tree_value_compare::operator =(const key_compare & x)
```

Границы Ctags · строки 155–156

```
156 Записывает в this->base_t::get() значение x
156 Возвращает *this
```

<a id="sym-1674576"></a>

## boost::intrusive::tree_value_compare::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 158 · function

```
const key_compare & boost::intrusive::tree_value_compare::key_comp() const
```

Границы Ctags · строки 158–159

```
159 Возвращает static_cast<const key_compare &>(*this)
```

<a id="sym-1674577"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 161 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key) const
```

AST · строки 161–162

```
162 Возвращает this->key_comp()(key)
```

<a id="sym-1674578"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 165 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const U & nonkey,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 165–167

```
167 Возвращает this->key_comp()(nonkey)
```

<a id="sym-1674579"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 169 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key1,const key_type & key2) const
```

AST · строки 169–170

```
170 Возвращает this->key_comp()(key1, key2)
```

<a id="sym-1674580"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 173 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const key_type & key1,const U & nonkey2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 173–175

```
175 Возвращает this->key_comp()(key1, nonkey2)
```

<a id="sym-1674581"></a>

## boost::intrusive::tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/tree_value_compare.hpp, строка 178 · function

```
Ret boost::intrusive::tree_value_compare::operator ()(const U & nonkey1,const key_type & key2,typename disable_if_smartref_to<U,ValuePtr>::type * =0) const
```

AST · строки 178–180

```
180 Возвращает this->key_comp()(nonkey1, key2)
```

<a id="sym-1674582"></a>

## boost::intrusive::twin::twin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/twin.hpp, строка 34 · function

```
boost::intrusive::twin::twin()
```

AST · строки 34–36

```
35 Инициализирует — : first(), second()
36 Пустое тело функции.
```

<a id="sym-1674583"></a>

## boost::intrusive::twin::twin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/twin.hpp, строка 38 · function

```
boost::intrusive::twin::twin(const type & f,const type & s)
```

AST · строки 38–40

```
39 Инициализирует — : first(f), second(s)
40 Пустое тело функции.
```

<a id="sym-1674584"></a>

## boost::intrusive::detail::uncast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/uncast.hpp, строка 44 · function

```
uncast_types<ConstNodePtr>::non_const_pointer boost::intrusive::detail::uncast(const ConstNodePtr & ptr)
```

AST · строки 44–47

```
46 Возвращает uncast_types<ConstNodePtr>::non_const_traits::const_cast_from(ptr)
```

<a id="sym-1674585"></a>

## boost::intrusive::value_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/value_functors.hpp, строка 30 · function

```
bool boost::intrusive::value_less::operator ()(const ValueType & a,const ValueType & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 30–31

```
31 Возвращает a < b
```

<a id="sym-1674586"></a>

## boost::intrusive::value_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/value_functors.hpp, строка 38 · function

```
bool boost::intrusive::value_less::operator ()(const T * a,const T * b) const
```

AST · строки 38–39

```
39 Возвращает std::size_t(a) < std::size_t(b)
```

<a id="sym-1674587"></a>

## boost::intrusive::value_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/detail/value_functors.hpp, строка 45 · function

```
bool boost::intrusive::value_equal::operator ()(const ValueType & a,const ValueType & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 45–46

```
46 Возвращает a == b
```

<a id="sym-1674588"></a>

## boost::intrusive::prime_list_holder::truncate_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 108 · function

```
SizeType boost::intrusive::prime_list_holder::truncate_size_type(std::size_t n,detail::true_)
```

AST · строки 108–109

```
109 Возвращает n < std::size_t(SizeType(-1)) ? static_cast<SizeType>(n) : SizeType(-1)
```

<a id="sym-1674589"></a>

## boost::intrusive::prime_list_holder::truncate_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 112 · function

```
SizeType boost::intrusive::prime_list_holder::truncate_size_type(std::size_t n,detail::false_)
```

AST · строки 112–113

```
113 Возвращает static_cast<SizeType>(n)
```

<a id="sym-1674590"></a>

## boost::intrusive::prime_list_holder::suggested_lower_bucket_count_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 118 · function

```
const std::size_t * boost::intrusive::prime_list_holder::suggested_lower_bucket_count_ptr(std::size_t n)
```

AST · строки 118–126

```
120 Объявляет — const std::size_t *primes = &prime_list[0];
121 Объявляет — const std::size_t *primes_end = primes + prime_list_size;
122 Объявляет — std::size_t const* bound = boost::movelib::lower_bound(primes, primes_end, n, value_less<std::size_t>());
124 Обновляет bound операцией -= с std::size_t(bound == primes_end)
125 Возвращает bound
```

<a id="sym-1674591"></a>

## boost::intrusive::prime_list_holder::suggested_upper_bucket_count_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 128 · function

```
const std::size_t * boost::intrusive::prime_list_holder::suggested_upper_bucket_count_ptr(std::size_t n)
```

AST · строки 128–136

```
130 Объявляет — const std::size_t *primes = &prime_list[0];
131 Объявляет — const std::size_t *primes_end = primes + prime_list_size;
132 Объявляет — std::size_t const* bound = boost::movelib::upper_bound(primes, primes_end, n, value_less<std::size_t>());
134 Обновляет bound операцией -= с std::size_t(bound == primes_end)
135 Возвращает bound
```

<a id="sym-1674592"></a>

## boost::intrusive::prime_list_holder::suggested_lower_bucket_count_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 138 · function

```
std::size_t boost::intrusive::prime_list_holder::suggested_lower_bucket_count_impl(std::size_t n)
```

AST · строки 138–139

```
139 Возвращает *suggested_lower_bucket_count_ptr(n)
```

<a id="sym-1674593"></a>

## boost::intrusive::prime_list_holder::suggested_upper_bucket_count_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 141 · function

```
std::size_t boost::intrusive::prime_list_holder::suggested_upper_bucket_count_impl(std::size_t n)
```

AST · строки 141–142

```
142 Возвращает *suggested_upper_bucket_count_ptr(n)
```

<a id="sym-1674594"></a>

## boost::intrusive::prime_list_holder::suggested_upper_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 147 · function

```
SizeType boost::intrusive::prime_list_holder::suggested_upper_bucket_count(SizeType n)
```

AST · строки 147–151

```
149 Объявляет — std::size_t const c = suggested_upper_bucket_count_impl(static_cast<std::size_t>(n));
150 Возвращает truncate_size_type<SizeType>(c, detail::bool_<(sizeof(SizeType) < sizeof(std::size_t))>())
```

<a id="sym-1674595"></a>

## boost::intrusive::prime_list_holder::suggested_lower_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 154 · function

```
SizeType boost::intrusive::prime_list_holder::suggested_lower_bucket_count(SizeType n)
```

AST · строки 154–158

```
156 Объявляет — std::size_t const c = suggested_lower_bucket_count_impl(static_cast<std::size_t>(n));
157 Возвращает truncate_size_type<SizeType>(c, detail::bool_<(sizeof(SizeType) < sizeof(std::size_t))>())
```

<a id="sym-1674596"></a>

## boost::intrusive::prime_list_holder::suggested_lower_bucket_count_idx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 160 · function

```
std::size_t boost::intrusive::prime_list_holder::suggested_lower_bucket_count_idx(std::size_t n)
```

AST · строки 160–161

```
161 Возвращает static_cast<std::size_t>(suggested_lower_bucket_count_ptr(n) - &prime_list[0])
```

<a id="sym-1674597"></a>

## boost::intrusive::prime_list_holder::suggested_upper_bucket_count_idx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 163 · function

```
std::size_t boost::intrusive::prime_list_holder::suggested_upper_bucket_count_idx(std::size_t n)
```

AST · строки 163–164

```
164 Возвращает static_cast<std::size_t>(suggested_upper_bucket_count_ptr(n) - &prime_list[0])
```

<a id="sym-1674598"></a>

## boost::intrusive::prime_list_holder::size_from_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 166 · function

```
std::size_t boost::intrusive::prime_list_holder::size_from_index(std::size_t n)
```

AST · строки 166–167

```
167 Возвращает prime_list[std::ptrdiff_t(n)]
```

<a id="sym-1674599"></a>

## boost::intrusive::prime_list_holder::modfunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 170 · function

```
std::size_t boost::intrusive::prime_list_holder::modfunc(std::size_t hash)
```

AST · строки 170–170

```
170 Возвращает hash % SizeIndex
```

<a id="sym-1674600"></a>

## boost::intrusive::prime_list_holder::lower_size_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 179 · function

```
std::size_t boost::intrusive::prime_list_holder::lower_size_index(std::size_t n)
```

AST · строки 179–180

```
180 Возвращает prime_list_holder<>::suggested_lower_bucket_count_idx(n)
```

<a id="sym-1674601"></a>

## boost::intrusive::prime_list_holder::upper_size_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 182 · function

```
std::size_t boost::intrusive::prime_list_holder::upper_size_index(std::size_t n)
```

AST · строки 182–183

```
183 Возвращает prime_list_holder<>::suggested_upper_bucket_count_idx(n)
```

<a id="sym-1674602"></a>

## boost::intrusive::prime_list_holder::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 185 · function

```
std::size_t boost::intrusive::prime_list_holder::size(std::size_t size_index)
```

AST · строки 185–186

```
186 Возвращает prime_list_holder<>::size_from_index(size_index)
```

<a id="sym-1674603"></a>

## boost::intrusive::prime_list_holder::mul128_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 191 · function

```
uint64_t boost::intrusive::prime_list_holder::mul128_u32(uint64_t lowbits,uint32_t d)
```

AST · строки 191–203

```
193 Ветка препроцессора — #if defined(_MSC_VER)
194   Возвращает __umulh(lowbits, d)
195   Ветка препроцессора — #elif defined(BOOST_HAS_INT128)
196     Возвращает static_cast<uint64_t>((uint128_type(lowbits) * d) >> 64)
197     Ветка препроцессора — #else
198       Объявляет — uint64_t r1 = (lowbits & UINT32_MAX) * d;
199       Объявляет — uint64_t r2 = (lowbits >> 32) * d;
200       Обновляет r2 операцией += с r1 >> 32
201       Возвращает r2 >> 32
```

<a id="sym-1674604"></a>

## boost::intrusive::prime_list_holder::fastmod_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 205 · function

```
uint32_t boost::intrusive::prime_list_holder::fastmod_u32(uint32_t a,uint64_t M,uint32_t d)
```

AST · строки 205–209

```
207 Объявляет — uint64_t lowbits = M * a;
208 Возвращает (uint32_t)(mul128_u32(lowbits, d))
```

<a id="sym-1674605"></a>

## boost::intrusive::prime_list_holder::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 212 · function

```
std::size_t boost::intrusive::prime_list_holder::position(std::size_t hash,std::size_t size_index)
```

AST с фрагментами · строки 212–227

```
214 Ветка препроцессора — #if BOOST_INTRUSIVE_64_BIT_SIZE_T
215   Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t sizes_under_32bit = sizeof(inv_sizes32)/sizeof(inv_sizes32[0]);
216   Если (BOOST_LIKELY(size_index < sizes_under_32bit))
217     Возвращает fastmod_u32( uint32_t(hash)+uint32_t(hash>>32) , inv_sizes32[size_index] , uint32_t(prime_list[size_index]) )
221   Иначе
222     Возвращает positions[size_index](hash)
224   Ветка препроцессора — #else
225     Возвращает positions[size_index](hash)
```

<a id="sym-1674606"></a>

## boost::intrusive::priv_algo_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 377 · function

```
InputIt boost::intrusive::priv_algo_find(InputIt first,InputIt last,const T & value)
```

AST · строки 377–385

```
379 Цикл — for (; first != last; ++first)
380   Если (*first == value)
381     Возвращает first
384 Возвращает last
```

<a id="sym-1674607"></a>

## boost::intrusive::priv_algo_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 389 · function

```
boost::intrusive::iterator_traits<InputIt>::difference_type boost::intrusive::priv_algo_count(InputIt first,InputIt last,const T & value)
```

AST · строки 389–398

```
391 Объявляет — typename boost::intrusive::iterator_traits<InputIt>::difference_type ret = 0;
392 Цикл — for (; first != last; ++first)
393   Если (*first == value)
394     Операция — ret++
397 Возвращает ret
```

<a id="sym-1674608"></a>

## boost::intrusive::priv_algo_is_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 401 · function

```
bool boost::intrusive::priv_algo_is_permutation(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2)
```

AST · строки 401–430

```
403 Операция — typedef typename boost::intrusive::iterator_traits<ForwardIterator2>::difference_type distance_type;
408 Цикл — for ( ; first1 != last1; ++first1, ++first2)
409   Если (! (*first1 == *first2))
410     Выходит из ближайшего цикла или switch — break;
412 Если (first1 == last1)
413   Возвращает true
418 Объявляет — ForwardIterator2 last2 = first2;
419 Вызывает boost::intrusive::iterator_advance(last2, boost::intrusive::iterator_distance(first1, last1))
420 Цикл — for(ForwardIterator1 scan = first1; scan != last1; ++scan)
421   Если (scan != (priv_algo_find)(first1, scan, *scan))
422     Переходит к следующей итерации — continue;
424   Объявляет — distance_type matches = (priv_algo_count)(first2, last2, *scan);
425   Если (0 == matches || (priv_algo_count)(scan, last1, *scan) != matches)
426     Возвращает false
429 Возвращает true
```

<a id="sym-1674609"></a>

## boost::intrusive::exception_bucket_disposer::exception_bucket_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 451 · prototype

```
boost::intrusive::exception_bucket_disposer::exception_bucket_disposer(const exception_bucket_disposer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674610"></a>

## boost::intrusive::exception_bucket_disposer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 452 · prototype

```
exception_bucket_disposer & boost::intrusive::exception_bucket_disposer::operator =(const exception_bucket_disposer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674611"></a>

## boost::intrusive::exception_bucket_disposer::exception_bucket_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 456 · function

```
boost::intrusive::exception_bucket_disposer::exception_bucket_disposer(Bucket & cont,Disposer & disp,const SizeType & constructed)
```

AST · строки 456–459

```
458 Инициализирует — : cont_(&cont), disp_(disp), constructed_(constructed)
459 Пустое тело функции.
```

<a id="sym-1674612"></a>

## boost::intrusive::exception_bucket_disposer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 461 · function

```
void boost::intrusive::exception_bucket_disposer::release()
```

Выполняет присваивание cont_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 461–462

```
462 Записывает в cont_ значение 0
```

<a id="sym-1674613"></a>

## boost::intrusive::exception_bucket_disposer::~exception_bucket_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 464 · function

```
boost::intrusive::exception_bucket_disposer::~exception_bucket_disposer()
```

AST · строки 464–472

```
466 Объявляет — SizeType n = constructed_;
467 Если (cont_)
468   Цикл с условием — while(n--)
469     Вызывает Algo::detach_and_dispose(cont_[n].get_node_ptr(), disp_)
```

<a id="sym-1674614"></a>

## boost::intrusive::bucket_traits_impl::bucket_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 510 · function

```
boost::intrusive::bucket_traits_impl::bucket_traits_impl(bucket_ptr buckets,size_type len)
```

AST · строки 510–512

```
511 Инициализирует — : buckets_(buckets), buckets_len_(len)
512 Пустое тело функции.
```

<a id="sym-1674615"></a>

## boost::intrusive::bucket_traits_impl::bucket_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 514 · function

```
boost::intrusive::bucket_traits_impl::bucket_traits_impl(const bucket_traits_impl & x)
```

AST · строки 514–516

```
515 Инициализирует — : buckets_(x.buckets_), buckets_len_(x.buckets_len_)
516 Пустое тело функции.
```

<a id="sym-1674616"></a>

## boost::intrusive::bucket_traits_impl::bucket_traits_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 518 · function

```
boost::intrusive::bucket_traits_impl::bucket_traits_impl(BOOST_RV_REF (bucket_traits_impl)x)
```

AST · строки 518–522

```
519 Инициализирует — : buckets_(x.buckets_), buckets_len_(x.buckets_len_)
521 Записывает в x.buckets_ значение bucket_ptr()
521 Записывает в x.buckets_len_ значение 0u
```

<a id="sym-1674617"></a>

## boost::intrusive::bucket_traits_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 524 · function

```
bucket_traits_impl & boost::intrusive::bucket_traits_impl::operator =(BOOST_RV_REF (bucket_traits_impl)x)
```

Границы Ctags · строки 524–528

```
526 Записывает в buckets_ значение x.buckets_
526 Записывает в buckets_len_ значение x.buckets_len_
527 Записывает в x.buckets_ значение bucket_ptr()
527 Записывает в x.buckets_len_ значение 0u
527 Возвращает *this
```

<a id="sym-1674618"></a>

## boost::intrusive::bucket_traits_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 530 · function

```
bucket_traits_impl & boost::intrusive::bucket_traits_impl::operator =(BOOST_COPY_ASSIGN_REF (bucket_traits_impl)x)
```

Границы Ctags · строки 530–533

```
532 Записывает в buckets_ значение x.buckets_
532 Записывает в buckets_len_ значение x.buckets_len_
532 Возвращает *this
```

<a id="sym-1674619"></a>

## boost::intrusive::bucket_traits_impl::bucket_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 535 · function

```
bucket_ptr boost::intrusive::bucket_traits_impl::bucket_begin() const
```

AST · строки 535–538

```
537 Возвращает buckets_
```

<a id="sym-1674620"></a>

## boost::intrusive::bucket_traits_impl::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 540 · function

```
size_type boost::intrusive::bucket_traits_impl::bucket_count() const
```

AST · строки 540–543

```
542 Возвращает buckets_len_
```

<a id="sym-1674621"></a>

## boost::intrusive::store_hash_is_true::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 556 · prototype

```
detail::yes_type boost::intrusive::store_hash_is_true::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674622"></a>

## boost::intrusive::store_hash_is_true::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 557 · prototype

```
two_or_three<U::store_hash> boost::intrusive::store_hash_is_true::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674623"></a>

## boost::intrusive::optimize_multikey_is_true::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 566 · prototype

```
detail::yes_type boost::intrusive::optimize_multikey_is_true::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674624"></a>

## boost::intrusive::optimize_multikey_is_true::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 567 · prototype

```
two_or_three<U::optimize_multikey> boost::intrusive::optimize_multikey_is_true::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674625"></a>

## boost::intrusive::insert_commit_data_impl::get_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 575 · function

```
std::size_t boost::intrusive::insert_commit_data_impl::get_hash() const
```

AST · строки 575–576

```
576 Возвращает hash
```

<a id="sym-1674626"></a>

## boost::intrusive::insert_commit_data_impl::set_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 578 · function

```
void boost::intrusive::insert_commit_data_impl::set_hash(std::size_t h)
```

Выполняет присваивание hash из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–579

```
579 Записывает в hash значение h
```

<a id="sym-1674627"></a>

## boost::intrusive::dcast_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 584 · function

```
pointer_traits<SlistNodePtr>::rebind_pointer::type boost::intrusive::dcast_bucket_ptr(const SlistNodePtr & p)
```

AST · строки 584–588

```
586 Операция — typedef typename pointer_traits<SlistNodePtr>::template rebind_pointer<Node>::type node_ptr;
587 Возвращает pointer_traits<node_ptr>::static_cast_from(p)
```

<a id="sym-1674628"></a>

## boost::intrusive::group_functions::get_bucket_before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 621 · function

```
slist_node_ptr boost::intrusive::group_functions::get_bucket_before_begin(slist_node_ptr bucket_beg,slist_node_ptr bucket_last,slist_node_ptr sp,detail::true_)
```

AST · строки 621–652

```
627 Объявляет — node_ptr p = dcast_bucket_ptr<node>(sp);
628 Объявляет — node_ptr prev_node = p;
629 Объявляет — node_ptr nxt(node_traits::get_next(p));
630 Цикл с условием — while(!(bucket_beg <= nxt && nxt <= bucket_last) && (group_traits::get_next(nxt) == prev_node))
632   Записывает в prev_node значение nxt
633   Записывает в nxt значение node_traits::get_next(nxt)
637 Если (bucket_beg <= nxt && nxt <= bucket_last)
638   Возвращает nxt
642 Объявляет — node_ptr first_node_of_group = nxt;
643 Объявляет — node_ptr last_node_group = group_traits::get_next(first_node_of_group);
644 Объявляет — slist_node_ptr possible_end = node_traits::get_next(last_node_group);
646 Цикл с условием — while(!(bucket_beg <= possible_end && possible_end <= bucket_last))
647   Записывает в first_node_of_group значение dcast_bucket_ptr<node>(possible_end)
648   Записывает в last_node_group значение group_traits::get_next(first_node_of_group)
649   Записывает в possible_end значение node_traits::get_next(last_node_group)
651 Возвращает possible_end
```

<a id="sym-1674629"></a>

## boost::intrusive::group_functions::get_bucket_before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 654 · function

```
slist_node_ptr boost::intrusive::group_functions::get_bucket_before_begin(slist_node_ptr bucket_beg,slist_node_ptr bucket_last,slist_node_ptr sp,detail::false_)
```

AST · строки 654–663

```
659 Цикл с условием — while (!(bucket_beg <= sp && sp <= bucket_last))
660   Записывает в sp значение reduced_node_traits::get_next(sp)
662 Возвращает sp
```

<a id="sym-1674630"></a>

## boost::intrusive::group_functions::get_prev_to_first_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 665 · function

```
node_ptr boost::intrusive::group_functions::get_prev_to_first_in_group(slist_node_ptr bucket_node,node_ptr first_in_group)
```

AST · строки 665–673

```
667 Объявляет — node_ptr nb = dcast_bucket_ptr<node>(bucket_node);
668 Объявляет — node_ptr n;
669 Цикл с условием — while((n = node_traits::get_next(nb)) != first_in_group)
670   Записывает в nb значение group_traits::get_next(n)
672 Возвращает nb
```

<a id="sym-1674631"></a>

## boost::intrusive::group_functions::erase_from_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 675 · function

```
void boost::intrusive::group_functions::erase_from_group(slist_node_ptr end_ptr,node_ptr to_erase_ptr,detail::true_)
```

AST · строки 675–683

```
677 Объявляет — node_ptr const nxt_ptr(node_traits::get_next(to_erase_ptr));
680 Если (nxt_ptr != end_ptr && to_erase_ptr == group_traits::get_next(nxt_ptr))
681   Вызывает group_algorithms::unlink_after(nxt_ptr)
```

<a id="sym-1674632"></a>

## boost::intrusive::group_functions::erase_from_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 685 · function

```
void boost::intrusive::group_functions::erase_from_group(slist_node_ptr,node_ptr,detail::false_)
```

AST · строки 685–686

```
686 Пустое тело функции.
```

<a id="sym-1674633"></a>

## boost::intrusive::group_functions::get_last_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 688 · function

```
node_ptr boost::intrusive::group_functions::get_last_in_group(node_ptr first_in_group,detail::true_)
```

Возвращает результат group_traits::get_next с аргументами first_in_group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–689

```
689 Возвращает group_traits::get_next(first_in_group)
```

<a id="sym-1674634"></a>

## boost::intrusive::group_functions::get_last_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 691 · function

```
node_ptr boost::intrusive::group_functions::get_last_in_group(node_ptr n,detail::false_)
```

AST · строки 691–692

```
692 Возвращает n
```

<a id="sym-1674635"></a>

## boost::intrusive::group_functions::get_first_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 694 · function

```
node_ptr boost::intrusive::group_functions::get_first_in_group(node_ptr n,detail::true_)
```

AST · строки 694–701

```
696 Объявляет — node_ptr ng;
697 Цикл с условием — while(n == node_traits::get_next((ng = group_traits::get_next(n))))
698   Записывает в n значение ng
700 Возвращает n
```

<a id="sym-1674636"></a>

## boost::intrusive::group_functions::get_first_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 703 · function

```
node_ptr boost::intrusive::group_functions::get_first_in_group(node_ptr n,detail::false_)
```

AST · строки 703–704

```
704 Возвращает n
```

<a id="sym-1674637"></a>

## boost::intrusive::group_functions::is_first_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 706 · function

```
bool boost::intrusive::group_functions::is_first_in_group(node_ptr ptr)
```

AST · строки 706–707

```
707 Возвращает node_traits::get_next(group_traits::get_next(ptr)) != ptr
```

<a id="sym-1674638"></a>

## boost::intrusive::group_functions::insert_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 710 · function

```
void boost::intrusive::group_functions::insert_in_group(node_ptr first_in_group,node_ptr n,detail::true_)
```

Передаёт управление group_algorithms::link_after с аргументами first_in_group, n. Сам вызов записан как отдельная инструкция.

AST · строки 710–711

```
711 Вызывает group_algorithms::link_after(first_in_group, n)
```

<a id="sym-1674639"></a>

## boost::intrusive::group_functions::insert_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 713 · function

```
void boost::intrusive::group_functions::insert_in_group(node_ptr,node_ptr,detail::false_)
```

AST · строки 713–714

```
714 Пустое тело функции.
```

<a id="sym-1674640"></a>

## boost::intrusive::group_functions::split_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 718 · function

```
node_ptr boost::intrusive::group_functions::split_group(node_ptr const new_first)
```

AST · строки 718–728

```
720 Объявляет — node_ptr const old_first((get_first_in_group)(new_first, detail::true_()));
722 Если (old_first != new_first)
723   Объявляет — node_ptr const last = group_traits::get_next(old_first);
724   Вызывает group_traits::set_next(old_first, group_traits::get_next(new_first))
725   Вызывает group_traits::set_next(new_first, last)
727 Возвращает old_first
```

<a id="sym-1674641"></a>

## boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 738 · prototype

```
boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1674642"></a>

## boost::intrusive::incremental_rehash_rollback::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 739 · prototype

```
incremental_rehash_rollback & boost::intrusive::incremental_rehash_rollback::operator =(const incremental_rehash_rollback &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674643"></a>

## boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 740 · prototype

```
boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback(const incremental_rehash_rollback &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1674644"></a>

## boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 743 · function

```
boost::intrusive::incremental_rehash_rollback::incremental_rehash_rollback(bucket_type & source_bucket,bucket_type & destiny_bucket,split_traits & split_tr)
```

AST · строки 743–747

```
745 Инициализирует — : source_bucket_(source_bucket), destiny_bucket_(destiny_bucket) , split_traits_(split_tr), released_(false)
747 Пустое тело функции.
```

<a id="sym-1674645"></a>

## boost::intrusive::incremental_rehash_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 749 · function

```
void boost::intrusive::incremental_rehash_rollback::release()
```

Выполняет присваивание released_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 749–750

```
750 Записывает в released_ значение true
```

<a id="sym-1674646"></a>

## boost::intrusive::incremental_rehash_rollback::~incremental_rehash_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 752 · function

```
boost::intrusive::incremental_rehash_rollback::~incremental_rehash_rollback()
```

AST · строки 752–760

```
754 Если (!released_)
757   Вызывает SlistNodeAlgorithms::transfer_after(destiny_bucket_.get_node_ptr(), source_bucket_.get_node_ptr())
758   Вызывает split_traits_.decrement()
```

<a id="sym-1674647"></a>

## boost::intrusive::node_functions::store_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 772 · function

```
void boost::intrusive::node_functions::store_hash(typename NodeTraits::node_ptr p,std::size_t h,detail::true_)
```

Возвращает результат NodeTraits::set_hash с аргументами p, h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–773

```
773 Возвращает NodeTraits::set_hash(p, h)
```

<a id="sym-1674648"></a>

## boost::intrusive::node_functions::store_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 775 · function

```
void boost::intrusive::node_functions::store_hash(typename NodeTraits::node_ptr,std::size_t,detail::false_)
```

AST · строки 775–776

```
776 Пустое тело функции.
```

<a id="sym-1674649"></a>

## boost::intrusive::hash_to_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 779 · function

```
std::size_t boost::intrusive::hash_to_bucket(std::size_t hash_value,std::size_t bucket_cnt,detail::false_)
```

AST · строки 779–780

```
780 Возвращает hash_value % bucket_cnt
```

<a id="sym-1674650"></a>

## boost::intrusive::hash_to_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 782 · function

```
std::size_t boost::intrusive::hash_to_bucket(std::size_t hash_value,std::size_t bucket_cnt,detail::true_)
```

AST · строки 782–783

```
783 Возвращает hash_value & (bucket_cnt - 1)
```

<a id="sym-1674651"></a>

## boost::intrusive::hash_to_bucket_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 786 · function

```
std::size_t boost::intrusive::hash_to_bucket_split(std::size_t hash_value,std::size_t bucket_cnt,std::size_t split,detail::false_)
```

AST с фрагментами · строки 786–792

```
788 Объявляет — std::size_t bucket_number = hash_to_bucket(hash_value, bucket_cnt, detail::bool_<Power2Buckets>());
789 Вызывает BOOST_IF_CONSTEXPR(Incremental)
790 Обновляет bucket_number операцией -= с static_cast<std::size_t>(bucket_number >= split)*(bucket_cnt/2)
791 Возвращает bucket_number
```

<a id="sym-1674652"></a>

## boost::intrusive::hash_to_bucket_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 795 · function

```
std::size_t boost::intrusive::hash_to_bucket_split(std::size_t hash_value,std::size_t,std::size_t split,detail::true_)
```

Возвращает результат prime_fmod_size::position с аргументами hash_value, split. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает prime_fmod_size::position(hash_value, split)
```

<a id="sym-1674653"></a>

## boost::intrusive::downcast_node_to_value_t::downcast_node_to_value_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 882 · function

```
boost::intrusive::downcast_node_to_value_t::downcast_node_to_value_t(const_value_traits_ptr ptr)
```

AST · строки 882–884

```
883 Инициализирует — : base_t(ptr)
884 Пустое тело функции.
```

<a id="sym-1674654"></a>

## boost::intrusive::downcast_node_to_value_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 886 · function

```
result_type boost::intrusive::downcast_node_to_value_t::operator ()(first_argument_type arg) const
```

AST с фрагментами · строки 886–887

```
887 Возвращает this->base_t::operator()(static_cast<intermediate_argument_type>(arg))
```

<a id="sym-1674655"></a>

## boost::intrusive::node_cast_adaptor::node_cast_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 901 · function

```
boost::intrusive::node_cast_adaptor::node_cast_adaptor(const ConvertibleToF & c2f,const RealValuTraits * traits)
```

AST · строки 901–903

```
902 Инициализирует — : base_t(base_t(c2f, traits))
903 Пустое тело функции.
```

<a id="sym-1674656"></a>

## boost::intrusive::node_cast_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 905 · function

```
base_t::node_ptr boost::intrusive::node_cast_adaptor::operator ()(const slist_node & to_clone)
```

AST · строки 905–906

```
906 Возвращает base_t::operator()(static_cast<const node &>(to_clone))
```

<a id="sym-1674657"></a>

## boost::intrusive::node_cast_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 908 · function

```
void boost::intrusive::node_cast_adaptor::operator ()(SlistNodePtr to_clone)
```

AST · строки 908–911

```
910 Вызывает base_t::operator()(pointer_traits<NodePtr>::pointer_to(static_cast<node &>(*to_clone)))
```

<a id="sym-1674658"></a>

## boost::intrusive::bucket_plus_vtraits::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 931 · function

```
boost::intrusive::bucket_plus_vtraits::data_type::data_type(const ValueTraits & val_traits,const BucketTraits & b_traits)
```

AST · строки 931–933

```
932 Инициализирует — : ValueTraits(val_traits), BucketTraits(b_traits)
933 Пустое тело функции.
```

<a id="sym-1674659"></a>

## boost::intrusive::bucket_plus_vtraits::data_type::data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 935 · function

```
boost::intrusive::bucket_plus_vtraits::data_type::data_type(BOOST_RV_REF (data_type)other)
```

AST · строки 935–938

```
936 Инициализирует — : ValueTraits (BOOST_MOVE_BASE(ValueTraits, other)) , BucketTraits(BOOST_MOVE_BASE(BucketTraits, other))
938 Пустое тело функции.
```

<a id="sym-1674660"></a>

## boost::intrusive::bucket_plus_vtraits::bucket_plus_vtraits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 990 · function

```
boost::intrusive::bucket_plus_vtraits::bucket_plus_vtraits(const ValueTraits & val_traits,const bucket_traits & b_traits)
```

AST · строки 990–992

```
991 Инициализирует — : m_data(val_traits, b_traits)
992 Пустое тело функции.
```

<a id="sym-1674661"></a>

## boost::intrusive::bucket_plus_vtraits::bucket_plus_vtraits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 994 · function

```
boost::intrusive::bucket_plus_vtraits::bucket_plus_vtraits(BOOST_RV_REF (bucket_plus_vtraits)other)
```

AST · строки 994–996

```
995 Инициализирует — : m_data(boost::move(((bucket_plus_vtraits&)other).m_data))
996 Пустое тело функции.
```

<a id="sym-1674662"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_traits_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 998 · function

```
const_value_traits_ptr boost::intrusive::bucket_plus_vtraits::priv_value_traits_ptr() const
```

AST · строки 998–999

```
999 Возвращает pointer_traits<const_value_traits_ptr>::pointer_to(this->priv_value_traits())
```

<a id="sym-1674663"></a>

## boost::intrusive::bucket_plus_vtraits::get_bucket_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1003 · function

```
const bucket_plus_vtraits & boost::intrusive::bucket_plus_vtraits::get_bucket_value_traits() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1003–1004

```
1004 Возвращает *this
```

<a id="sym-1674664"></a>

## boost::intrusive::bucket_plus_vtraits::get_bucket_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1006 · function

```
bucket_plus_vtraits & boost::intrusive::bucket_plus_vtraits::get_bucket_value_traits()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1006–1007

```
1007 Возвращает *this
```

<a id="sym-1674665"></a>

## boost::intrusive::bucket_plus_vtraits::bucket_value_traits_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1009 · function

```
const_bucket_value_traits_ptr boost::intrusive::bucket_plus_vtraits::bucket_value_traits_ptr() const
```

AST · строки 1009–1010

```
1010 Возвращает pointer_traits<const_bucket_value_traits_ptr>::pointer_to(this->get_bucket_value_traits())
```

<a id="sym-1674666"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1014 · function

```
const value_traits & boost::intrusive::bucket_plus_vtraits::priv_value_traits() const
```

Границы Ctags · строки 1014–1015

```
1015 Возвращает static_cast<const value_traits &>(this->m_data)
```

<a id="sym-1674667"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1017 · function

```
value_traits & boost::intrusive::bucket_plus_vtraits::priv_value_traits()
```

Границы Ctags · строки 1017–1018

```
1018 Возвращает static_cast<value_traits &>(this->m_data)
```

<a id="sym-1674668"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1022 · function

```
const bucket_traits & boost::intrusive::bucket_plus_vtraits::priv_bucket_traits() const
```

Границы Ctags · строки 1022–1023

```
1023 Возвращает static_cast<const bucket_traits &>(this->m_data)
```

<a id="sym-1674669"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1025 · function

```
bucket_traits & boost::intrusive::bucket_plus_vtraits::priv_bucket_traits()
```

Границы Ctags · строки 1025–1026

```
1026 Возвращает static_cast<bucket_traits&>(this->m_data)
```

<a id="sym-1674670"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1029 · function

```
bucket_ptr boost::intrusive::bucket_plus_vtraits::priv_bucket_pointer() const
```

AST · строки 1029–1030

```
1030 Возвращает this->priv_bucket_traits().bucket_begin()
```

<a id="sym-1674671"></a>

## boost::intrusive::bucket_plus_vtraits::priv_usable_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1032 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_usable_bucket_count() const
```

AST с фрагментами · строки 1032–1041

```
1034 Вложенное определение — BOOST_IF_CONSTEXPR(bucket_overhead){
1038 Операция — else{ return this->priv_bucket_traits().bucket_count(); }
```

<a id="sym-1674672"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1043 · function

```
bucket_type & boost::intrusive::bucket_plus_vtraits::priv_bucket(std::size_t n) const
```

Границы Ctags · строки 1043–1047

```
1045 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(n < this->priv_usable_bucket_count())
1046 Возвращает this->priv_bucket_pointer()[std::ptrdiff_t(n)]
```

<a id="sym-1674673"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1049 · function

```
bucket_ptr boost::intrusive::bucket_plus_vtraits::priv_bucket_ptr(std::size_t n) const
```

AST · строки 1049–1050

```
1050 Возвращает pointer_traits<bucket_ptr>::pointer_to(this->priv_bucket(n))
```

<a id="sym-1674674"></a>

## boost::intrusive::bucket_plus_vtraits::priv_past_usable_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1052 · function

```
bucket_ptr boost::intrusive::bucket_plus_vtraits::priv_past_usable_bucket_ptr() const
```

AST · строки 1052–1053

```
1053 Возвращает this->priv_bucket_pointer() + std::ptrdiff_t(priv_usable_bucket_count())
```

<a id="sym-1674675"></a>

## boost::intrusive::bucket_plus_vtraits::priv_invalid_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1055 · function

```
bucket_ptr boost::intrusive::bucket_plus_vtraits::priv_invalid_bucket_ptr() const
```

AST с фрагментами · строки 1055–1063

```
1057 Вложенное определение — BOOST_IF_CONSTEXPR(LinearBuckets) {
1060 Операция — else{ return this->priv_past_usable_bucket_ptr(); }
```

<a id="sym-1674676"></a>

## boost::intrusive::bucket_plus_vtraits::priv_set_sentinel_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1065 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_set_sentinel_bucket() const
```

AST · строки 1065–1072

```
1067 Вложенное определение — BOOST_IF_CONSTEXPR(LinearBuckets) {
```

<a id="sym-1674677"></a>

## boost::intrusive::bucket_plus_vtraits::priv_unset_sentinel_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1074 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_unset_sentinel_bucket() const
```

AST · строки 1074–1081

```
1076 Вложенное определение — BOOST_IF_CONSTEXPR(LinearBuckets) {
```

<a id="sym-1674678"></a>

## boost::intrusive::bucket_plus_vtraits::priv_end_sit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1083 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_end_sit() const
```

AST · строки 1083–1084

```
1084 Возвращает priv_end_sit(linear_buckets_t())
```

<a id="sym-1674679"></a>

## boost::intrusive::bucket_plus_vtraits::priv_end_sit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1086 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_end_sit(detail::true_) const
```

AST · строки 1086–1087

```
1087 Возвращает siterator(this->priv_bucket_pointer() + std::ptrdiff_t(this->priv_bucket_traits().bucket_count() - bucket_overhead))
```

<a id="sym-1674680"></a>

## boost::intrusive::bucket_plus_vtraits::priv_end_sit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1089 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_end_sit(detail::false_) const
```

AST · строки 1089–1090

```
1090 Возвращает siterator(this->priv_bucket_pointer()->get_node_ptr())
```

<a id="sym-1674681"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1092 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lbegin(std::size_t n) const
```

AST · строки 1092–1093

```
1093 Объявляет — siterator s(this->priv_bucket_lbbegin(n));
1093 Возвращает ++s
```

<a id="sym-1674682"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lbbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1095 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lbbegin(std::size_t n) const
```

AST · строки 1095–1096

```
1096 Возвращает this->sit_bbegin(this->priv_bucket(n))
```

<a id="sym-1674683"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1098 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lend(std::size_t n) const
```

AST · строки 1098–1099

```
1099 Возвращает this->sit_end(this->priv_bucket(n))
```

<a id="sym-1674684"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1101 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_bucket_size(std::size_t n) const
```

AST · строки 1101–1102

```
1102 Возвращает slist_node_algorithms::count(this->priv_bucket(n).get_node_ptr())-1u
```

<a id="sym-1674685"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1104 · function

```
bool boost::intrusive::bucket_plus_vtraits::priv_bucket_empty(std::size_t n) const
```

AST · строки 1104–1105

```
1105 Возвращает slist_node_algorithms::is_empty(this->priv_bucket(n).get_node_ptr())
```

<a id="sym-1674686"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1107 · function

```
bool boost::intrusive::bucket_plus_vtraits::priv_bucket_empty(bucket_ptr p) const
```

AST · строки 1107–1108

```
1108 Возвращает slist_node_algorithms::is_empty(p->get_node_ptr())
```

<a id="sym-1674687"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1110 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lbegin(bucket_type & b)
```

AST · строки 1110–1111

```
1111 Возвращает siterator(slist_node_traits::get_next(b.get_node_ptr()))
```

<a id="sym-1674688"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lbbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1113 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lbbegin(bucket_type & b)
```

AST · строки 1113–1114

```
1114 Возвращает siterator(b.get_node_ptr())
```

<a id="sym-1674689"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_lend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1116 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_bucket_lend(bucket_type & b)
```

AST · строки 1116–1117

```
1117 Возвращает siterator(slist_node_algorithms::end_node(b.get_node_ptr()))
```

<a id="sym-1674690"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1119 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_bucket_size(const bucket_type & b)
```

AST · строки 1119–1120

```
1120 Возвращает slist_node_algorithms::count(b.get_node_ptr())-1u
```

<a id="sym-1674691"></a>

## boost::intrusive::bucket_plus_vtraits::priv_bucket_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1122 · function

```
bool boost::intrusive::bucket_plus_vtraits::priv_bucket_empty(const bucket_type & b)
```

AST · строки 1122–1123

```
1123 Возвращает slist_node_algorithms::is_empty(b.get_node_ptr())
```

<a id="sym-1674692"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_from_single_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1126 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_erase_from_single_bucket(bucket_type & b,siterator sbefore_first,siterator slast,NodeDisposer node_disposer,detail::true_)
```

AST · строки 1126–1159

```
1129 Объявляет — std::size_t n = 0;
1130 Объявляет — siterator const sfirst(++siterator(sbefore_first));
1131 Если (sfirst != slast)
1132   Объявляет — node_ptr const nf = dcast_bucket_ptr<node>(sfirst.pointed_node());
1133   Объявляет — node_ptr const nl = dcast_bucket_ptr<node>(slast.pointed_node());
1134   Объявляет — slist_node_ptr const ne = (priv_bucket_lend(b)).pointed_node();
1136   Если (group_functions_t::is_first_in_group(nf))
1138     Если (nl != ne)
1139       Вызывает group_functions_t::split_group(nl)
1142   Иначе
1143     Объявляет — node_ptr const group1 = group_functions_t::split_group(nf);
1144     Если (nl != ne)
1145       Объявляет — node_ptr const group2 = group_functions_t::split_group(nl);
1146       Если (nf == group2)
1148         Объявляет — node_ptr const end1 = group_traits::get_next(group1);
1149         Объявляет — node_ptr const end2 = group_traits::get_next(group2);
1150         Вызывает group_traits::set_next(group1, end2)
1151         Вызывает group_traits::set_next(nl, end1)
1156   Записывает в n значение slist_node_algorithms::unlink_after_and_dispose(sbefore_first.pointed_node(), slast.pointed_node(), node_disposer)
1158 Возвращает n
```

<a id="sym-1674693"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_from_single_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1162 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_erase_from_single_bucket(bucket_type &,siterator sbefore_first,siterator slast,NodeDisposer node_disposer,detail::false_)
```

AST · строки 1162–1166

```
1165 Возвращает slist_node_algorithms::unlink_after_and_dispose(sbefore_first.pointed_node(), slast.pointed_node(), node_disposer)
```

<a id="sym-1674694"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1169 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_erase_node(bucket_type & b,siterator i,NodeDisposer node_disposer,detail::true_)
```

AST · строки 1169–1199

```
1171 Объявляет — slist_node_ptr const ne(priv_bucket_lend(b).pointed_node());
1172 Объявляет — slist_node_ptr const nbb(priv_bucket_lbbegin(b).pointed_node());
1173 Объявляет — node_ptr n(dcast_bucket_ptr<node>(i.pointed_node()));
1174 Объявляет — node_ptr pos = node_traits::get_next(group_traits::get_next(n));
1175 Объявляет — node_ptr bn;
1176 Объявляет — node_ptr nn(node_traits::get_next(n));
1178 Если (pos != n)
1180   Записывает в bn значение group_functions_t::get_prev_to_first_in_group(nbb, n)
1183   Если (nn != ne && group_traits::get_next(nn) == n)
1184     Вызывает group_algorithms::unlink_after(nn)
1187 Иначе
1187   Если (nn != ne && group_traits::get_next(nn) == n)
1189     Записывает в bn значение group_traits::get_next(n)
1190     Вызывает group_algorithms::unlink_after(nn)
1192   Иначе
1194     Записывает в bn значение group_traits::get_next(n)
1195     Объявляет — node_ptr const x(group_algorithms::get_previous_node(n));
1196     Вызывает group_algorithms::unlink_after(x)
1198 Вызывает slist_node_algorithms::unlink_after_and_dispose(bn, node_disposer)
```

<a id="sym-1674695"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1202 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_erase_node(bucket_type & b,siterator i,NodeDisposer node_disposer,detail::false_)
```

AST · строки 1202–1206

```
1204 Объявляет — slist_node_ptr bi = slist_node_algorithms::get_previous_node(b.get_node_ptr(), i.pointed_node());
1205 Вызывает slist_node_algorithms::unlink_after_and_dispose(bi, node_disposer)
```

<a id="sym-1674696"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_node_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1209 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_erase_node_range(siterator const & before_first_it,std::size_t const first_bucket,siterator const & last_it,std::size_t const last_bucket,NodeDisposer node_disposer,detail::bool_<OptimizeMultikey> optimize_multikey_tag)
```

AST · строки 1209–1230

```
1213 Объявляет — std::size_t num_erased(0);
1214 Объявляет — siterator last_step_before_it;
1215 Если (first_bucket != last_bucket)
1216   Объявляет — bucket_type *b = &this->priv_bucket(0);
1217   Обновляет num_erased операцией += с this->priv_erase_from_single_bucket (b[first_bucket], before_first_it, this->priv_bucket_lend(first_bucket), node_disposer, optimize_multikey_tag)
1219   Цикл — for(std::size_t i = 0, n = (last_bucket - first_bucket - 1); i != n; ++i)
1220     Обновляет num_erased операцией += с this->priv_erase_whole_bucket(b[first_bucket+i+1], node_disposer)
1222   Записывает в last_step_before_it значение this->priv_bucket_lbbegin(last_bucket)
1224 Иначе
1225   Записывает в last_step_before_it значение before_first_it
1227 Обновляет num_erased операцией += с this->priv_erase_from_single_bucket (this->priv_bucket(last_bucket), last_step_before_it, last_it, node_disposer, optimize_multikey_tag)
1229 Возвращает num_erased
```

<a id="sym-1674697"></a>

## boost::intrusive::bucket_plus_vtraits::priv_get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1232 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_get_last(bucket_type & b,detail::true_)
```

AST · строки 1232–1246

```
1237 Объявляет — slist_node_ptr end_ptr(sit_end(b).pointed_node());
1238 Объявляет — slist_node_ptr last_node_group(b.get_node_ptr());
1239 Объявляет — slist_node_ptr possible_end(slist_node_traits::get_next(last_node_group));
1241 Цикл с условием — while(end_ptr != possible_end)
1242   Записывает в last_node_group значение group_traits::get_next(dcast_bucket_ptr<node>(possible_end))
1243   Записывает в possible_end значение slist_node_traits::get_next(last_node_group)
1245 Возвращает siterator(last_node_group)
```

<a id="sym-1674698"></a>

## boost::intrusive::bucket_plus_vtraits::priv_get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1248 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_get_last(bucket_type & b,detail::false_)
```

AST · строки 1248–1252

```
1250 Объявляет — slist_node_ptr p = b.get_node_ptr();
1251 Возвращает siterator(slist_node_algorithms::get_previous_node(p, slist_node_algorithms::end_node(p)))
```

<a id="sym-1674699"></a>

## boost::intrusive::bucket_plus_vtraits::priv_erase_whole_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1255 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_erase_whole_bucket(bucket_type & b,NodeDisposer node_disposer)
```

AST · строки 1255–1256

```
1256 Возвращает slist_node_algorithms::detach_and_dispose(b.get_node_ptr(), node_disposer)
```

<a id="sym-1674700"></a>

## boost::intrusive::bucket_plus_vtraits::priv_get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1258 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_get_previous(bucket_type & b,siterator i,detail::true_)
```

AST · строки 1258–1268

```
1260 Объявляет — node_ptr const elem(dcast_bucket_ptr<node>(i.pointed_node()));
1261 Объявляет — node_ptr const prev_in_group(group_traits::get_next(elem));
1262 Объявляет — bool const first_in_group = node_traits::get_next(prev_in_group) != elem;
1263 Объявляет — slist_node_ptr n = first_in_group ? group_functions_t::get_prev_to_first_in_group(b.get_node_ptr(), elem) : group_traits::get_next(elem) ;
1267 Возвращает siterator(n)
```

<a id="sym-1674701"></a>

## boost::intrusive::bucket_plus_vtraits::priv_get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1270 · function

```
siterator boost::intrusive::bucket_plus_vtraits::priv_get_previous(bucket_type & b,siterator i,detail::false_)
```

AST · строки 1270–1271

```
1271 Возвращает siterator(slist_node_algorithms::get_previous_node(b.get_node_ptr(), i.pointed_node()))
```

<a id="sym-1674702"></a>

## boost::intrusive::bucket_plus_vtraits::make_node_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1283 · function

```
typeof_node_disposer<Disposer>::type boost::intrusive::bucket_plus_vtraits::make_node_disposer(const Disposer & disposer) const
```

AST · строки 1283–1287

```
1285 Операция — typedef typename typeof_node_disposer<Disposer>::type return_t;
1286 Возвращает return_t(disposer, &this->priv_value_traits())
```

<a id="sym-1674703"></a>

## boost::intrusive::bucket_plus_vtraits::to_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1289 · function

```
bucket_ptr boost::intrusive::bucket_plus_vtraits::to_ptr(bucket_type & b)
```

AST · строки 1289–1290

```
1290 Возвращает pointer_traits<bucket_ptr>::pointer_to(b)
```

<a id="sym-1674704"></a>

## boost::intrusive::bucket_plus_vtraits::sit_bbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1292 · function

```
siterator boost::intrusive::bucket_plus_vtraits::sit_bbegin(bucket_type & b)
```

AST · строки 1292–1293

```
1293 Возвращает siterator(b.get_node_ptr())
```

<a id="sym-1674705"></a>

## boost::intrusive::bucket_plus_vtraits::sit_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1295 · function

```
siterator boost::intrusive::bucket_plus_vtraits::sit_begin(bucket_type & b)
```

AST · строки 1295–1296

```
1296 Возвращает siterator(b.begin_ptr())
```

<a id="sym-1674706"></a>

## boost::intrusive::bucket_plus_vtraits::sit_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1298 · function

```
siterator boost::intrusive::bucket_plus_vtraits::sit_end(bucket_type & b)
```

AST · строки 1298–1299

```
1299 Возвращает siterator(slist_node_algorithms::end_node(b.get_node_ptr()))
```

<a id="sym-1674707"></a>

## boost::intrusive::bucket_plus_vtraits::priv_stored_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1301 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_stored_hash(siterator s,detail::true_)
```

AST · строки 1301–1302

```
1302 Возвращает node_traits::get_hash(dcast_bucket_ptr<node>(s.pointed_node()))
```

<a id="sym-1674708"></a>

## boost::intrusive::bucket_plus_vtraits::priv_stored_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1304 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_stored_hash(siterator,detail::false_)
```

Возвращает результат std::size_t с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1305

```
1305 Возвращает std::size_t(-1)
```

<a id="sym-1674709"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_to_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1307 · function

```
node & boost::intrusive::bucket_plus_vtraits::priv_value_to_node(reference v)
```

Границы Ctags · строки 1307–1308

```
1308 Возвращает *this->priv_value_traits().to_node_ptr(v)
```

<a id="sym-1674710"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_to_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1310 · function

```
const node & boost::intrusive::bucket_plus_vtraits::priv_value_to_node(const_reference v) const
```

Границы Ctags · строки 1310–1311

```
1311 Возвращает *this->priv_value_traits().to_node_ptr(v)
```

<a id="sym-1674711"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1313 · function

```
node_ptr boost::intrusive::bucket_plus_vtraits::priv_value_to_node_ptr(reference v)
```

AST · строки 1313–1314

```
1314 Возвращает this->priv_value_traits().to_node_ptr(v)
```

<a id="sym-1674712"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1316 · function

```
const_node_ptr boost::intrusive::bucket_plus_vtraits::priv_value_to_node_ptr(const_reference v) const
```

AST · строки 1316–1317

```
1317 Возвращает this->priv_value_traits().to_node_ptr(v)
```

<a id="sym-1674713"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_from_siterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1319 · function

```
reference boost::intrusive::bucket_plus_vtraits::priv_value_from_siterator(siterator s)
```

AST · строки 1319–1320

```
1320 Возвращает *this->priv_value_traits().to_value_ptr(dcast_bucket_ptr<node>(s.pointed_node()))
```

<a id="sym-1674714"></a>

## boost::intrusive::bucket_plus_vtraits::priv_value_from_siterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1322 · function

```
const_reference boost::intrusive::bucket_plus_vtraits::priv_value_from_siterator(siterator s) const
```

AST · строки 1322–1323

```
1323 Возвращает *this->priv_value_traits().to_value_ptr(dcast_bucket_ptr<node>(s.pointed_node()))
```

<a id="sym-1674715"></a>

## boost::intrusive::bucket_plus_vtraits::priv_init_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1325 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_init_buckets(const bucket_ptr buckets_ptr,const std::size_t bucket_cnt)
```

AST · строки 1325–1331

```
1327 Объявляет — bucket_ptr buckets_it = buckets_ptr;
1328 Цикл — for (std::size_t bucket_i = 0; bucket_i != bucket_cnt; ++buckets_it, ++bucket_i)
1329   Вызывает slist_node_algorithms::init_header(buckets_it->get_node_ptr())
```

<a id="sym-1674716"></a>

## boost::intrusive::bucket_plus_vtraits::priv_clear_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1333 · function

```
void boost::intrusive::bucket_plus_vtraits::priv_clear_buckets(const bucket_ptr buckets_ptr,const std::size_t bucket_cnt)
```

AST с фрагментами · строки 1333–1345

```
1335 Объявляет — bucket_ptr buckets_it = buckets_ptr;
1336 Цикл — for(std::size_t bucket_i = 0; bucket_i != bucket_cnt; ++buckets_it, ++bucket_i)
1337   Объявляет — bucket_type &b = *buckets_it;
1338   Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
1341   Операция — else{ slist_node_algorithms::init_header(b.get_node_ptr())
```

<a id="sym-1674717"></a>

## boost::intrusive::bucket_plus_vtraits::priv_stored_or_compute_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1347 · function

```
std::size_t boost::intrusive::bucket_plus_vtraits::priv_stored_or_compute_hash(const value_type & v,detail::true_) const
```

AST · строки 1347–1348

```
1348 Возвращает node_traits::get_hash(this->priv_value_traits().to_node_ptr(v))
```

<a id="sym-1674718"></a>

## boost::intrusive::bucket_plus_vtraits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1353 · function

```
iterator boost::intrusive::bucket_plus_vtraits::end()
```

Границы Ctags · строки 1353–1354

```
1354 Возвращает this->build_iterator(this->priv_end_sit(), bucket_ptr())
```

<a id="sym-1674719"></a>

## boost::intrusive::bucket_plus_vtraits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1356 · function

```
const_iterator boost::intrusive::bucket_plus_vtraits::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1356–1357

```
1357 Возвращает this->cend()
```

<a id="sym-1674720"></a>

## boost::intrusive::bucket_plus_vtraits::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1359 · function

```
const_iterator boost::intrusive::bucket_plus_vtraits::cend() const
```

Границы Ctags · строки 1359–1360

```
1360 Возвращает this->build_const_iterator(this->priv_end_sit(), bucket_ptr())
```

<a id="sym-1674721"></a>

## boost::intrusive::bucket_plus_vtraits::build_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1362 · function

```
iterator boost::intrusive::bucket_plus_vtraits::build_iterator(siterator s,bucket_ptr p)
```

AST · строки 1362–1363

```
1363 Возвращает this->build_iterator(s, p, linear_buckets_t())
```

<a id="sym-1674722"></a>

## boost::intrusive::bucket_plus_vtraits::build_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1365 · function

```
iterator boost::intrusive::bucket_plus_vtraits::build_iterator(siterator s,bucket_ptr p,detail::true_)
```

AST · строки 1365–1366

```
1366 Возвращает iterator(s, p, this->priv_value_traits_ptr())
```

<a id="sym-1674723"></a>

## boost::intrusive::bucket_plus_vtraits::build_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1368 · function

```
iterator boost::intrusive::bucket_plus_vtraits::build_iterator(siterator s,bucket_ptr,detail::false_)
```

AST · строки 1368–1369

```
1369 Возвращает iterator(s, &this->get_bucket_value_traits())
```

<a id="sym-1674724"></a>

## boost::intrusive::bucket_plus_vtraits::build_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1371 · function

```
const_iterator boost::intrusive::bucket_plus_vtraits::build_const_iterator(siterator s,bucket_ptr p) const
```

AST · строки 1371–1372

```
1372 Возвращает this->build_const_iterator(s, p, linear_buckets_t())
```

<a id="sym-1674725"></a>

## boost::intrusive::bucket_plus_vtraits::build_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1374 · function

```
const_iterator boost::intrusive::bucket_plus_vtraits::build_const_iterator(siterator s,bucket_ptr p,detail::true_) const
```

AST · строки 1374–1375

```
1375 Возвращает const_iterator(s, p, this->priv_value_traits_ptr())
```

<a id="sym-1674726"></a>

## boost::intrusive::bucket_plus_vtraits::build_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1377 · function

```
const_iterator boost::intrusive::bucket_plus_vtraits::build_const_iterator(siterator s,bucket_ptr,detail::false_) const
```

AST · строки 1377–1378

```
1378 Возвращает const_iterator(s, &this->get_bucket_value_traits())
```

<a id="sym-1674727"></a>

## boost::intrusive::bucket_hash_t::bucket_hash_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1473 · function

```
boost::intrusive::bucket_hash_t::bucket_hash_t(const ValueTraits & val_traits,const bucket_traits & b_traits,const hasher & h)
```

AST · строки 1473–1476

```
1474 Инициализирует — : base_t(h) , bucket_plus_vtraits_t(val_traits, b_traits)
1476 Пустое тело функции.
```

<a id="sym-1674728"></a>

## boost::intrusive::bucket_hash_t::bucket_hash_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1478 · function

```
boost::intrusive::bucket_hash_t::bucket_hash_t(BOOST_RV_REF (bucket_hash_t)other)
```

AST · строки 1478–1481

```
1479 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, other)) , bucket_plus_vtraits_t(BOOST_MOVE_BASE(bucket_plus_vtraits_t, other))
1481 Пустое тело функции.
```

<a id="sym-1674729"></a>

## boost::intrusive::bucket_hash_t::priv_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1484 · function

```
std::size_t boost::intrusive::bucket_hash_t::priv_hash(const K & k) const
```

AST с фрагментами · строки 1484–1485

```
1485 Возвращает this->base_t::operator()(k)
```

<a id="sym-1674730"></a>

## boost::intrusive::bucket_hash_t::priv_hasher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1487 · function

```
const hasher & boost::intrusive::bucket_hash_t::priv_hasher() const
```

Возвращает результат this->base_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1487–1488

```
1488 Возвращает this->base_t::get()
```

<a id="sym-1674731"></a>

## boost::intrusive::bucket_hash_t::priv_hasher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1490 · function

```
hasher & boost::intrusive::bucket_hash_t::priv_hasher()
```

Возвращает результат this->base_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1490–1491

```
1491 Возвращает this->base_t::get()
```

<a id="sym-1674732"></a>

## boost::intrusive::bucket_hash_t::priv_stored_or_compute_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1495 · function

```
std::size_t boost::intrusive::bucket_hash_t::priv_stored_or_compute_hash(const value_type & v,detail::false_) const
```

AST · строки 1495–1496

```
1496 Возвращает this->priv_hasher()(key_of_value()(v))
```

<a id="sym-1674733"></a>

## boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1544 · function

```
boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t(const ValueTraits & val_traits,const bucket_traits & b_traits,const hasher & h,const key_equal & e)
```

AST · строки 1544–1547

```
1545 Инициализирует — : bucket_hash_type(val_traits, b_traits, h) , equal_holder_t(e)
1547 Пустое тело функции.
```

<a id="sym-1674734"></a>

## boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1549 · function

```
boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t(BOOST_RV_REF (bucket_hash_equal_t)other)
```

AST · строки 1549–1552

```
1550 Инициализирует — : bucket_hash_type(BOOST_MOVE_BASE(bucket_hash_type, other)) , equal_holder_t(BOOST_MOVE_BASE(equal_holder_t, other))
1552 Пустое тело функции.
```

<a id="sym-1674735"></a>

## boost::intrusive::bucket_hash_equal_t::priv_get_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1554 · function

```
bucket_ptr boost::intrusive::bucket_hash_equal_t::priv_get_cache()
```

Возвращает результат this->priv_bucket_pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1554–1555

```
1555 Возвращает this->priv_bucket_pointer()
```

<a id="sym-1674736"></a>

## boost::intrusive::bucket_hash_equal_t::priv_set_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1557 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_set_cache(bucket_ptr)
```

AST · строки 1557–1558

```
1558 Пустое тело функции.
```

<a id="sym-1674737"></a>

## boost::intrusive::bucket_hash_equal_t::priv_set_cache_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1560 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_set_cache_bucket_num(std::size_t)
```

AST · строки 1560–1561

```
1561 Пустое тело функции.
```

<a id="sym-1674738"></a>

## boost::intrusive::bucket_hash_equal_t::priv_get_cache_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1563 · function

```
std::size_t boost::intrusive::bucket_hash_equal_t::priv_get_cache_bucket_num()
```

AST · строки 1563–1564

```
1564 Возвращает 0u
```

<a id="sym-1674739"></a>

## boost::intrusive::bucket_hash_equal_t::priv_init_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1566 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_init_cache()
```

AST · строки 1566–1567

```
1567 Пустое тело функции.
```

<a id="sym-1674740"></a>

## boost::intrusive::bucket_hash_equal_t::priv_swap_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1569 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_swap_cache(bucket_hash_equal_t &)
```

AST · строки 1569–1570

```
1570 Пустое тело функции.
```

<a id="sym-1674741"></a>

## boost::intrusive::bucket_hash_equal_t::priv_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1572 · function

```
siterator boost::intrusive::bucket_hash_equal_t::priv_begin(bucket_ptr & pbucketptr) const
```

AST · строки 1572–1585

```
1574 Объявляет — std::size_t n = 0;
1575 Объявляет — std::size_t bucket_cnt = this->priv_usable_bucket_count();
1576 Цикл — for (n = 0; n < bucket_cnt; ++n)
1577   Объявляет — bucket_type &b = this->priv_bucket(n);
1578   Если (!slist_node_algorithms::is_empty(b.get_node_ptr()))
1579     Записывает в pbucketptr значение this->to_ptr(b)
1580     Возвращает siterator(b.begin_ptr())
1583 Записывает в pbucketptr значение this->priv_invalid_bucket_ptr()
1584 Возвращает this->priv_end_sit()
```

<a id="sym-1674742"></a>

## boost::intrusive::bucket_hash_equal_t::priv_insertion_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1587 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_insertion_update_cache(std::size_t)
```

AST · строки 1587–1588

```
1588 Пустое тело функции.
```

<a id="sym-1674743"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1590 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache_range(std::size_t,std::size_t)
```

AST · строки 1590–1591

```
1591 Пустое тело функции.
```

<a id="sym-1674744"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1593 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache(bucket_ptr)
```

AST · строки 1593–1594

```
1594 Пустое тело функции.
```

<a id="sym-1674745"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1596 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache()
```

AST · строки 1596–1597

```
1597 Пустое тело функции.
```

<a id="sym-1674746"></a>

## boost::intrusive::bucket_hash_equal_t::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1599 · function

```
const key_equal & boost::intrusive::bucket_hash_equal_t::priv_equal() const
```

Возвращает результат this->equal_holder_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1599–1600

```
1600 Возвращает this->equal_holder_t::get()
```

<a id="sym-1674747"></a>

## boost::intrusive::bucket_hash_equal_t::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1602 · function

```
key_equal & boost::intrusive::bucket_hash_equal_t::priv_equal()
```

Возвращает результат this->equal_holder_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1602–1603

```
1603 Возвращает this->equal_holder_t::get()
```

<a id="sym-1674748"></a>

## boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1636 · function

```
boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t(const ValueTraits & val_traits,const bucket_traits & b_traits,const hasher & h,const key_equal & e)
```

AST · строки 1636–1639

```
1637 Инициализирует — : bucket_hash_type(val_traits, b_traits, h) , equal_holder_t(e)
1639 Пустое тело функции.
```

<a id="sym-1674749"></a>

## boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1641 · function

```
boost::intrusive::bucket_hash_equal_t::bucket_hash_equal_t(BOOST_RV_REF (bucket_hash_equal_t)other)
```

AST · строки 1641–1644

```
1642 Инициализирует — : bucket_hash_type(BOOST_MOVE_BASE(bucket_hash_type, other)) , equal_holder_t(BOOST_MOVE_BASE(equal_holder_t, other))
1644 Пустое тело функции.
```

<a id="sym-1674750"></a>

## boost::intrusive::bucket_hash_equal_t::priv_get_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1649 · function

```
bucket_ptr boost::intrusive::bucket_hash_equal_t::priv_get_cache() const
```

AST · строки 1649–1650

```
1650 Возвращает cached_begin_
```

<a id="sym-1674751"></a>

## boost::intrusive::bucket_hash_equal_t::priv_set_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1652 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_set_cache(bucket_ptr p)
```

Выполняет присваивание cached_begin_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1652–1653

```
1653 Записывает в cached_begin_ значение p
```

<a id="sym-1674752"></a>

## boost::intrusive::bucket_hash_equal_t::priv_set_cache_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1655 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_set_cache_bucket_num(std::size_t insertion_bucket)
```

AST · строки 1655–1659

```
1657 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(insertion_bucket <= this->priv_usable_bucket_count())
1658 Записывает в this->cached_begin_ значение this->priv_bucket_pointer() + std::ptrdiff_t(insertion_bucket)
```

<a id="sym-1674753"></a>

## boost::intrusive::bucket_hash_equal_t::priv_get_cache_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1661 · function

```
std::size_t boost::intrusive::bucket_hash_equal_t::priv_get_cache_bucket_num()
```

AST · строки 1661–1662

```
1662 Возвращает std::size_t(this->cached_begin_ - this->priv_bucket_pointer())
```

<a id="sym-1674754"></a>

## boost::intrusive::bucket_hash_equal_t::priv_init_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1664 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_init_cache()
```

AST · строки 1664–1665

```
1665 Записывает в this->cached_begin_ значение this->priv_past_usable_bucket_ptr()
```

<a id="sym-1674755"></a>

## boost::intrusive::bucket_hash_equal_t::priv_swap_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1667 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_swap_cache(bucket_hash_equal_t & other)
```

AST · строки 1667–1668

```
1668 Вызывает ::boost::adl_move_swap(this->cached_begin_, other.cached_begin_)
```

<a id="sym-1674756"></a>

## boost::intrusive::bucket_hash_equal_t::priv_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1670 · function

```
siterator boost::intrusive::bucket_hash_equal_t::priv_begin(bucket_ptr & pbucketptr) const
```

AST · строки 1670–1679

```
1672 Записывает в pbucketptr значение this->cached_begin_
1673 Если (this->cached_begin_ == this->priv_past_usable_bucket_ptr())
1674   Возвращает this->priv_end_sit()
1676 Иначе
1677   Возвращает siterator(cached_begin_->begin_ptr())
```

<a id="sym-1674757"></a>

## boost::intrusive::bucket_hash_equal_t::priv_insertion_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1681 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_insertion_update_cache(std::size_t insertion_bucket)
```

AST · строки 1681–1688

```
1683 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(insertion_bucket < this->priv_usable_bucket_count())
1684 Объявляет — bucket_ptr p = this->priv_bucket_pointer() + std::ptrdiff_t(insertion_bucket);
1685 Если (p < this->cached_begin_)
1686   Записывает в this->cached_begin_ значение p
```

<a id="sym-1674758"></a>

## boost::intrusive::bucket_hash_equal_t::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1690 · function

```
const key_equal & boost::intrusive::bucket_hash_equal_t::priv_equal() const
```

Возвращает результат this->equal_holder_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1690–1691

```
1691 Возвращает this->equal_holder_t::get()
```

<a id="sym-1674759"></a>

## boost::intrusive::bucket_hash_equal_t::priv_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1693 · function

```
key_equal & boost::intrusive::bucket_hash_equal_t::priv_equal()
```

Возвращает результат this->equal_holder_t::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1693–1694

```
1694 Возвращает this->equal_holder_t::get()
```

<a id="sym-1674760"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1696 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache_range(std::size_t first_bucket_num,std::size_t last_bucket_num)
```

AST · строки 1696–1705

```
1700 Если (this->priv_get_cache_bucket_num() == first_bucket_num && this->priv_bucket_empty(first_bucket_num) )
1702   Вызывает this->priv_set_cache(this->priv_bucket_pointer() + std::ptrdiff_t(last_bucket_num))
1703   Вызывает this->priv_erasure_update_cache()
```

<a id="sym-1674761"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1707 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache(bucket_ptr first_bucket)
```

AST · строки 1707–1715

```
1711 Если (this->priv_get_cache() == first_bucket && this->priv_bucket_empty(first_bucket))
1713   Вызывает this->priv_erasure_update_cache()
```

<a id="sym-1674762"></a>

## boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1717 · function

```
void boost::intrusive::bucket_hash_equal_t::priv_erasure_update_cache()
```

AST · строки 1717–1726

```
1719 Объявляет — const bucket_ptr cache_end = this->priv_past_usable_bucket_ptr();
1720 Цикл с условием — while( cached_begin_ != cache_end)
1721   Если (!slist_node_algorithms::is_empty(cached_begin_->get_node_ptr()))
1722     Завершает вызов без значения
1724   Операция — ++cached_begin_
```

<a id="sym-1674763"></a>

## boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1743 · function

```
boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper(BOOST_FWD_REF (Base)base,BOOST_FWD_REF (Arg0)arg0,BOOST_FWD_REF (Arg1)arg1,BOOST_FWD_REF (Arg2)arg2)
```

Границы Ctags · строки 1743–1749

```
1749 Пустое тело функции.
```

<a id="sym-1674764"></a>

## boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1752 · function

```
boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper(BOOST_RV_REF (hashtable_size_wrapper)other)
```

AST · строки 1752–1754

```
1753 Инициализирует — : DeriveFrom(BOOST_MOVE_BASE(DeriveFrom, other))
1754 Пустое тело функции.
```

<a id="sym-1674765"></a>

## boost::intrusive::hashtable_size_wrapper::get_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1761 · function

```
SizeType boost::intrusive::hashtable_size_wrapper::get_hashtable_size_wrapper_size() const
```

Возвращает результат size_traits_.get_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1761–1762

```
1762 Возвращает size_traits_.get_size()
```

<a id="sym-1674766"></a>

## boost::intrusive::hashtable_size_wrapper::set_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1764 · function

```
void boost::intrusive::hashtable_size_wrapper::set_hashtable_size_wrapper_size(SizeType s)
```

Передаёт управление size_traits_.set_size с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 1764–1765

```
1765 Вызывает size_traits_.set_size(s)
```

<a id="sym-1674767"></a>

## boost::intrusive::hashtable_size_wrapper::inc_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1767 · function

```
void boost::intrusive::hashtable_size_wrapper::inc_hashtable_size_wrapper_size()
```

Передаёт управление size_traits_.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1767–1768

```
1768 Вызывает size_traits_.increment()
```

<a id="sym-1674768"></a>

## boost::intrusive::hashtable_size_wrapper::dec_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1770 · function

```
void boost::intrusive::hashtable_size_wrapper::dec_hashtable_size_wrapper_size()
```

Передаёт управление size_traits_.decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1770–1771

```
1771 Вызывает size_traits_.decrement()
```

<a id="sym-1674769"></a>

## boost::intrusive::hashtable_size_wrapper::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1773 · function

```
size_traits_t boost::intrusive::hashtable_size_wrapper::priv_size_traits()
```

AST · строки 1773–1774

```
1774 Возвращает size_traits_
```

<a id="sym-1674770"></a>

## boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1786 · function

```
boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper(BOOST_FWD_REF (Base)base,BOOST_FWD_REF (Arg0)arg0,BOOST_FWD_REF (Arg1)arg1,BOOST_FWD_REF (Arg2)arg2)
```

Границы Ctags · строки 1786–1792

```
1792 Пустое тело функции.
```

<a id="sym-1674771"></a>

## boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1794 · function

```
boost::intrusive::hashtable_size_wrapper::hashtable_size_wrapper(BOOST_RV_REF (hashtable_size_wrapper)other)
```

AST · строки 1794–1796

```
1795 Инициализирует — : DeriveFrom(BOOST_MOVE_BASE(DeriveFrom, other))
1796 Пустое тело функции.
```

<a id="sym-1674772"></a>

## boost::intrusive::hashtable_size_wrapper::get_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1803 · function

```
SizeType boost::intrusive::hashtable_size_wrapper::get_hashtable_size_wrapper_size() const
```

AST · строки 1803–1804

```
1804 Возвращает 0u
```

<a id="sym-1674773"></a>

## boost::intrusive::hashtable_size_wrapper::set_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1806 · function

```
void boost::intrusive::hashtable_size_wrapper::set_hashtable_size_wrapper_size(SizeType)
```

AST · строки 1806–1807

```
1807 Пустое тело функции.
```

<a id="sym-1674774"></a>

## boost::intrusive::hashtable_size_wrapper::inc_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1809 · function

```
void boost::intrusive::hashtable_size_wrapper::inc_hashtable_size_wrapper_size()
```

AST · строки 1809–1810

```
1810 Пустое тело функции.
```

<a id="sym-1674775"></a>

## boost::intrusive::hashtable_size_wrapper::dec_hashtable_size_wrapper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1812 · function

```
void boost::intrusive::hashtable_size_wrapper::dec_hashtable_size_wrapper_size()
```

AST · строки 1812–1813

```
1813 Пустое тело функции.
```

<a id="sym-1674776"></a>

## boost::intrusive::hashtable_size_wrapper::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1815 · function

```
size_traits boost::intrusive::hashtable_size_wrapper::priv_size_traits()
```

Возвращает результат size_traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1815–1816

```
1816 Возвращает size_traits()
```

<a id="sym-1674777"></a>

## boost::intrusive::hashdata_internal::hashdata_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1899 · function

```
boost::intrusive::hashdata_internal::hashdata_internal(const ValueTraits & val_traits,const bucket_traits & b_traits,const hasher & h,const key_equal & e)
```

AST · строки 1899–1902

```
1901 Инициализирует — : split_bucket_hash_equal_t(val_traits, b_traits, h, e)
1902 Пустое тело функции.
```

<a id="sym-1674778"></a>

## boost::intrusive::hashdata_internal::hashdata_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1904 · function

```
boost::intrusive::hashdata_internal::hashdata_internal(BOOST_RV_REF (hashdata_internal)other)
```

AST · строки 1904–1906

```
1905 Инициализирует — : split_bucket_hash_equal_t(BOOST_MOVE_BASE(split_bucket_hash_equal_t, other))
1906 Пустое тело функции.
```

<a id="sym-1674779"></a>

## boost::intrusive::hashdata_internal::priv_split_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1908 · function

```
split_bucket_hash_equal_t::size_traits_t boost::intrusive::hashdata_internal::priv_split_traits()
```

Возвращает результат this->priv_size_traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1908–1909

```
1909 Возвращает this->priv_size_traits()
```

<a id="sym-1674780"></a>

## boost::intrusive::hashdata_internal::~hashdata_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1911 · function

```
boost::intrusive::hashdata_internal::~hashdata_internal()
```

Передаёт управление this->priv_clear_buckets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1911–1912

```
1912 Вызывает this->priv_clear_buckets()
```

<a id="sym-1674781"></a>

## boost::intrusive::hashdata_internal::priv_clear_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1916 · function

```
void boost::intrusive::hashdata_internal::priv_clear_buckets()
```

AST · строки 1916–1920

```
1918 Объявляет — const std::size_t cache_num = this->priv_get_cache_bucket_num();
1919 Вызывает this->priv_clear_buckets(this->priv_get_cache(), this->priv_usable_bucket_count() - cache_num)
```

<a id="sym-1674782"></a>

## boost::intrusive::hashdata_internal::priv_clear_buckets_and_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1922 · function

```
void boost::intrusive::hashdata_internal::priv_clear_buckets_and_cache()
```

AST · строки 1922–1926

```
1924 Вызывает this->priv_clear_buckets()
1925 Вызывает this->priv_init_cache()
```

<a id="sym-1674783"></a>

## boost::intrusive::hashdata_internal::priv_init_buckets_and_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1928 · function

```
void boost::intrusive::hashdata_internal::priv_init_buckets_and_cache()
```

AST · строки 1928–1932

```
1930 Вызывает this->priv_init_buckets(this->priv_bucket_pointer(), this->priv_usable_bucket_count())
1931 Вызывает this->priv_init_cache()
```

<a id="sym-1674784"></a>

## boost::intrusive::hashdata_internal::split_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1938 · function

```
SizeType boost::intrusive::hashdata_internal::split_count() const
```

Возвращает результат this->split_bucket_hash_equal_t::get_hashtable_size_wrapper_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1938–1939

```
1939 Возвращает this->split_bucket_hash_equal_t::get_hashtable_size_wrapper_size()
```

<a id="sym-1674785"></a>

## boost::intrusive::hashdata_internal::split_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1941 · function

```
void boost::intrusive::hashdata_internal::split_count(SizeType s)
```

Передаёт управление this->split_bucket_hash_equal_t::set_hashtable_size_wrapper_size с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 1941–1942

```
1942 Вызывает this->split_bucket_hash_equal_t::set_hashtable_size_wrapper_size(s)
```

<a id="sym-1674786"></a>

## boost::intrusive::hashdata_internal::inc_split_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1945 · function

```
void boost::intrusive::hashdata_internal::inc_split_count()
```

Передаёт управление this->split_bucket_hash_equal_t::inc_hashtable_size_wrapper_size без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1945–1946

```
1946 Вызывает this->split_bucket_hash_equal_t::inc_hashtable_size_wrapper_size()
```

<a id="sym-1674787"></a>

## boost::intrusive::hashdata_internal::dec_split_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1948 · function

```
void boost::intrusive::hashdata_internal::dec_split_count()
```

Передаёт управление this->split_bucket_hash_equal_t::dec_hashtable_size_wrapper_size без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1948–1949

```
1949 Вызывает this->split_bucket_hash_equal_t::dec_hashtable_size_wrapper_size()
```

<a id="sym-1674788"></a>

## boost::intrusive::hashdata_internal::initial_split_from_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1951 · function

```
SizeType boost::intrusive::hashdata_internal::initial_split_from_bucket_count(SizeType bc)
```

AST с фрагментами · строки 1951–1969

```
1953 Вложенное определение — BOOST_IF_CONSTEXPR(fastmod_buckets) {
1960 Операция — else { BOOST_IF_CONSTEXPR(incremental) { BOOST_ASSERT(0 == (std::size_t(bc) & (std::size_t(bc) - 1u))); return size_type(bc >> 1u); } else{ return bc; } }
```

<a id="sym-1674789"></a>

## boost::intrusive::hashdata_internal::rehash_split_from_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1971 · function

```
SizeType boost::intrusive::hashdata_internal::rehash_split_from_bucket_count(SizeType bc)
```

AST с фрагментами · строки 1971–1985

```
1973 Вложенное определение — BOOST_IF_CONSTEXPR(fastmod_buckets) {
1976 Фрагмент с неоднозначным синтаксисом — else { BOOST_IF_CONSTEXPR(incremental) { BOOST_ASSERT(0 == (std::size_t(bc) & (std::size_t(bc) - 1u)))
1978 Операция — ;
1979 Возвращает bc
```

<a id="sym-1674790"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1987 · function

```
iterator boost::intrusive::hashdata_internal::iterator_to(reference value)
```

Границы Ctags · строки 1987–1988

```
1988 Возвращает iterator_to(value, linear_buckets_t())
```

<a id="sym-1674791"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1990 · function

```
const_iterator boost::intrusive::hashdata_internal::iterator_to(const_reference value) const
```

Границы Ctags · строки 1990–1991

```
1991 Возвращает iterator_to(value, linear_buckets_t())
```

<a id="sym-1674792"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 1993 · function

```
iterator boost::intrusive::hashdata_internal::iterator_to(reference value,detail::true_)
```

AST · строки 1993–1998

```
1995 Объявляет — const std::size_t h = this->priv_stored_or_compute_hash(value, store_hash_t());
1996 Объявляет — siterator sit(this->priv_value_to_node_ptr(value));
1997 Возвращает this->build_iterator(sit, this->priv_hash_to_bucket_ptr(h))
```

<a id="sym-1674793"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2000 · function

```
const_iterator boost::intrusive::hashdata_internal::iterator_to(const_reference value,detail::true_) const
```

AST · строки 2000–2007

```
2002 Объявляет — const std::size_t h = this->priv_stored_or_compute_hash(value, store_hash_t());
2003 Объявляет — siterator const sit = siterator ( pointer_traits<node_ptr>::const_cast_from(this->priv_value_to_node_ptr(value)) );
2006 Возвращает this->build_const_iterator(sit, this->priv_hash_to_bucket_ptr(h))
```

<a id="sym-1674794"></a>

## boost::intrusive::hashdata_internal::priv_hash_to_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2015 · function

```
bucket_type & boost::intrusive::hashdata_internal::priv_hash_to_bucket(std::size_t hash_value) const
```

Границы Ctags · строки 2015–2016

```
2016 Возвращает this->priv_bucket(this->priv_hash_to_nbucket(hash_value))
```

<a id="sym-1674795"></a>

## boost::intrusive::hashdata_internal::priv_hash_to_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2018 · function

```
bucket_ptr boost::intrusive::hashdata_internal::priv_hash_to_bucket_ptr(std::size_t hash_value) const
```

AST · строки 2018–2019

```
2019 Возвращает this->priv_bucket_ptr(this->priv_hash_to_nbucket(hash_value))
```

<a id="sym-1674796"></a>

## boost::intrusive::hashdata_internal::priv_hash_to_nbucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2021 · function

```
size_type boost::intrusive::hashdata_internal::priv_hash_to_nbucket(std::size_t hash_value) const
```

AST · строки 2021–2022

```
2022 Возвращает (priv_hash_to_nbucket)(hash_value, fastmod_buckets_t())
```

<a id="sym-1674797"></a>

## boost::intrusive::hashdata_internal::priv_hash_to_nbucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2024 · function

```
size_type boost::intrusive::hashdata_internal::priv_hash_to_nbucket(std::size_t hash_value,detail::true_) const
```

AST · строки 2024–2025

```
2025 Возвращает static_cast<size_type>(prime_fmod_size::position(hash_value, this->split_count()))
```

<a id="sym-1674798"></a>

## boost::intrusive::hashdata_internal::priv_hash_to_nbucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2027 · function

```
size_type boost::intrusive::hashdata_internal::priv_hash_to_nbucket(std::size_t hash_value,detail::false_) const
```

AST · строки 2027–2031

```
2029 Возвращает static_cast<size_type>(hash_to_bucket_split<power_2_buckets, incremental> (hash_value, this->priv_usable_bucket_count(), this->split_count(), detail::false_()))
```

<a id="sym-1674799"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2033 · function

```
iterator boost::intrusive::hashdata_internal::iterator_to(reference value,detail::false_)
```

AST · строки 2033–2037

```
2035 Возвращает iterator( siterator(this->priv_value_to_node_ptr(value)) , &this->get_bucket_value_traits())
```

<a id="sym-1674800"></a>

## boost::intrusive::hashdata_internal::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2039 · function

```
const_iterator boost::intrusive::hashdata_internal::iterator_to(const_reference value,detail::false_) const
```

AST · строки 2039–2044

```
2041 Объявляет — siterator const sit = siterator ( pointer_traits<node_ptr>::const_cast_from(this->priv_value_to_node_ptr(value)) );
2043 Возвращает const_iterator(sit, &this->get_bucket_value_traits())
```

<a id="sym-1674801"></a>

## boost::intrusive::hashdata_internal::s_local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2047 · function

```
local_iterator boost::intrusive::hashdata_internal::s_local_iterator_to(reference value)
```

AST · строки 2047–2052

```
2049 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
2050 Объявляет — siterator sit(value_traits::to_node_ptr(value));
2051 Возвращает local_iterator(sit, const_value_traits_ptr())
```

<a id="sym-1674802"></a>

## boost::intrusive::hashdata_internal::s_local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2054 · function

```
const_local_iterator boost::intrusive::hashdata_internal::s_local_iterator_to(const_reference value)
```

AST · строки 2054–2062

```
2056 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
2057 Объявляет — siterator const sit = siterator ( pointer_traits<node_ptr>::const_cast_from (value_traits::to_node_ptr(value)) );
2061 Возвращает const_local_iterator(sit, const_value_traits_ptr())
```

<a id="sym-1674803"></a>

## boost::intrusive::hashdata_internal::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2064 · function

```
local_iterator boost::intrusive::hashdata_internal::local_iterator_to(reference value)
```

AST · строки 2064–2068

```
2066 Объявляет — siterator sit(this->priv_value_to_node_ptr(value));
2067 Возвращает local_iterator(sit, this->priv_value_traits_ptr())
```

<a id="sym-1674804"></a>

## boost::intrusive::hashdata_internal::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2070 · function

```
const_local_iterator boost::intrusive::hashdata_internal::local_iterator_to(const_reference value) const
```

AST · строки 2070–2075

```
2072 Объявляет — siterator sit ( pointer_traits<node_ptr>::const_cast_from(this->priv_value_to_node_ptr(value)) );
2074 Возвращает const_local_iterator(sit, this->priv_value_traits_ptr())
```

<a id="sym-1674805"></a>

## boost::intrusive::hashdata_internal::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2077 · function

```
size_type boost::intrusive::hashdata_internal::bucket_count() const
```

AST · строки 2077–2078

```
2078 Возвращает size_type(this->priv_usable_bucket_count())
```

<a id="sym-1674806"></a>

## boost::intrusive::hashdata_internal::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2080 · function

```
size_type boost::intrusive::hashdata_internal::bucket_size(size_type n) const
```

AST · строки 2080–2081

```
2081 Возвращает (size_type)this->priv_bucket_size(n)
```

<a id="sym-1674807"></a>

## boost::intrusive::hashdata_internal::bucket_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2083 · function

```
bucket_ptr boost::intrusive::hashdata_internal::bucket_pointer() const
```

Возвращает результат this->priv_bucket_pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2083–2084

```
2084 Возвращает this->priv_bucket_pointer()
```

<a id="sym-1674808"></a>

## boost::intrusive::hashdata_internal::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2086 · function

```
local_iterator boost::intrusive::hashdata_internal::begin(size_type n)
```

AST · строки 2086–2087

```
2087 Возвращает local_iterator(this->priv_bucket_lbegin(n), this->priv_value_traits_ptr())
```

<a id="sym-1674809"></a>

## boost::intrusive::hashdata_internal::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2089 · function

```
const_local_iterator boost::intrusive::hashdata_internal::begin(size_type n) const
```

Возвращает результат this->cbegin с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2089–2090

```
2090 Возвращает this->cbegin(n)
```

<a id="sym-1674810"></a>

## boost::intrusive::hashdata_internal::suggested_upper_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2092 · function

```
size_type boost::intrusive::hashdata_internal::suggested_upper_bucket_count(size_type n)
```

AST с фрагментами · строки 2092–2101

```
2094 Вложенное определение — BOOST_IF_CONSTEXPR(fastmod_buckets){
2098 Операция — else{ return prime_list_holder<0>::suggested_upper_bucket_count(n)
```

<a id="sym-1674811"></a>

## boost::intrusive::hashdata_internal::suggested_lower_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2103 · function

```
size_type boost::intrusive::hashdata_internal::suggested_lower_bucket_count(size_type n)
```

AST с фрагментами · строки 2103–2112

```
2105 Вложенное определение — BOOST_IF_CONSTEXPR(fastmod_buckets){
2109 Операция — else{ return prime_list_holder<0>::suggested_lower_bucket_count(n)
```

<a id="sym-1674812"></a>

## boost::intrusive::hashdata_internal::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2114 · function

```
const_local_iterator boost::intrusive::hashdata_internal::cbegin(size_type n) const
```

AST · строки 2114–2119

```
2116 Возвращает const_local_iterator (this->priv_bucket_lbegin(n) , this->priv_value_traits_ptr())
```

<a id="sym-1674813"></a>

## boost::intrusive::hashdata_internal::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2124 · function

```
local_iterator boost::intrusive::hashdata_internal::end(size_type n)
```

AST · строки 2124–2125

```
2125 Возвращает local_iterator(this->priv_bucket_lend(n), this->priv_value_traits_ptr())
```

<a id="sym-1674814"></a>

## boost::intrusive::hashdata_internal::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2127 · function

```
const_local_iterator boost::intrusive::hashdata_internal::end(size_type n) const
```

Возвращает результат this->cend с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2128

```
2128 Возвращает this->cend(n)
```

<a id="sym-1674815"></a>

## boost::intrusive::hashdata_internal::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2130 · function

```
const_local_iterator boost::intrusive::hashdata_internal::cend(size_type n) const
```

AST · строки 2130–2135

```
2132 Возвращает const_local_iterator ( this->priv_bucket_lend(n) , this->priv_value_traits_ptr())
```

<a id="sym-1674816"></a>

## boost::intrusive::hashdata_internal::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2139 · function

```
iterator boost::intrusive::hashdata_internal::begin()
```

Границы Ctags · строки 2139–2144

```
2141 Объявляет — bucket_ptr p;
2142 Объявляет — siterator s = this->priv_begin(p);
2143 Возвращает this->build_iterator(s, p)
```

<a id="sym-1674817"></a>

## boost::intrusive::hashdata_internal::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2146 · function

```
const_iterator boost::intrusive::hashdata_internal::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2146–2147

```
2147 Возвращает this->cbegin()
```

<a id="sym-1674818"></a>

## boost::intrusive::hashdata_internal::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2149 · function

```
const_iterator boost::intrusive::hashdata_internal::cbegin() const
```

AST · строки 2149–2154

```
2151 Объявляет — bucket_ptr p;
2152 Объявляет — siterator s = this->priv_begin(p);
2153 Возвращает this->build_const_iterator(s, p)
```

<a id="sym-1674819"></a>

## boost::intrusive::hashdata_internal::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2156 · function

```
hasher boost::intrusive::hashdata_internal::hash_function() const
```

Возвращает результат this->priv_hasher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2156–2157

```
2157 Возвращает this->priv_hasher()
```

<a id="sym-1674820"></a>

## boost::intrusive::hashdata_internal::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2159 · function

```
key_equal boost::intrusive::hashdata_internal::key_eq() const
```

Возвращает результат this->priv_equal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2159–2160

```
2160 Возвращает this->priv_equal()
```

<a id="sym-1674821"></a>

## boost::intrusive::hashtable_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2345 · prototype

```
boost::intrusive::hashtable_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE(hashtable_impl) const
```

[Одноимённые определения макроса](macros.md#macro-105)

Комментарий исходника

```
noncopyable, movable
```

<a id="sym-1674822"></a>

## boost::intrusive::hashtable_impl::default_init_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2361 · function

```
void boost::intrusive::hashtable_impl::default_init_actions()
```

AST · строки 2361–2372

```
2363 Вызывает this->priv_set_sentinel_bucket()
2364 Вызывает this->priv_init_buckets_and_cache()
2365 Вызывает this->priv_size_count(size_type(0))
2366 Объявляет — size_type bucket_sz = this->bucket_count();
2367 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(bucket_sz != 0)
2369 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (!power_2_buckets || (0 == (bucket_sz & (bucket_sz - 1))))
2371 Вызывает this->split_count(this->initial_split_from_bucket_count(bucket_sz))
```

<a id="sym-1674823"></a>

## boost::intrusive::hashtable_impl::priv_size_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2374 · function

```
SizeType boost::intrusive::hashtable_impl::priv_size_count() const
```

Возвращает результат this->internal_type::get_hashtable_size_wrapper_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2374–2375

```
2375 Возвращает this->internal_type::get_hashtable_size_wrapper_size()
```

<a id="sym-1674824"></a>

## boost::intrusive::hashtable_impl::priv_size_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2377 · function

```
void boost::intrusive::hashtable_impl::priv_size_count(SizeType s)
```

Передаёт управление this->internal_type::set_hashtable_size_wrapper_size с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 2377–2378

```
2378 Вызывает this->internal_type::set_hashtable_size_wrapper_size(s)
```

<a id="sym-1674825"></a>

## boost::intrusive::hashtable_impl::priv_size_inc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2380 · function

```
void boost::intrusive::hashtable_impl::priv_size_inc()
```

Передаёт управление this->internal_type::inc_hashtable_size_wrapper_size без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2380–2381

```
2381 Вызывает this->internal_type::inc_hashtable_size_wrapper_size()
```

<a id="sym-1674826"></a>

## boost::intrusive::hashtable_impl::priv_size_dec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2383 · function

```
void boost::intrusive::hashtable_impl::priv_size_dec()
```

Передаёт управление this->internal_type::dec_hashtable_size_wrapper_size без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2383–2384

```
2384 Вызывает this->internal_type::dec_hashtable_size_wrapper_size()
```

<a id="sym-1674827"></a>

## boost::intrusive::hashtable_impl::hashtable_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2401 · function

```
boost::intrusive::hashtable_impl::hashtable_impl(const bucket_traits & b_traits,const hasher & hash_func=hasher (),const key_equal & equal_func=key_equal (),const value_traits & v_traits=value_traits ())
```

AST · строки 2401–2406

```
2405 Инициализирует — : internal_type(v_traits, b_traits, hash_func, equal_func)
2406 Вызывает this->default_init_actions()
```

<a id="sym-1674828"></a>

## boost::intrusive::hashtable_impl::hashtable_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2424 · function

```
boost::intrusive::hashtable_impl::hashtable_impl(bool unique,Iterator b,Iterator e,const bucket_traits & b_traits,const hasher & hash_func=hasher (),const key_equal & equal_func=key_equal (),const value_traits & v_traits=value_traits ())
```

AST · строки 2424–2438

```
2429 Инициализирует — : internal_type(v_traits, b_traits, hash_func, equal_func)
2431 Вызывает this->default_init_actions()
2434 Если (unique)
2435   Вызывает this->insert_unique(b, e)
2436 Иначе
2437   Вызывает this->insert_equal(b, e)
```

<a id="sym-1674829"></a>

## boost::intrusive::hashtable_impl::hashtable_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2449 · function

```
boost::intrusive::hashtable_impl::hashtable_impl(BOOST_RV_REF (hashtable_impl)x)
```

Границы Ctags · строки 2449–2458

```
2452 Вызывает this->priv_swap_cache(x)
2453 Вызывает x.priv_init_cache()
2454 Вызывает this->priv_size_count(x.priv_size_count())
2455 Вызывает x.priv_size_count(size_type(0))
2456 Вызывает this->split_count(x.split_count())
2457 Вызывает x.split_count(size_type(0))
```

<a id="sym-1674830"></a>

## boost::intrusive::hashtable_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2462 · function

```
hashtable_impl & boost::intrusive::hashtable_impl::operator =(BOOST_RV_REF (hashtable_impl)x)
```

Границы Ctags · строки 2462–2463

```
2463 Вызывает this->swap(x)
2463 Возвращает *this
```

<a id="sym-1674831"></a>

## boost::intrusive::hashtable_impl::~hashtable_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2472 · function

```
boost::intrusive::hashtable_impl::~hashtable_impl()
```

AST · строки 2472–2473

```
2473 Пустое тело функции.
```

<a id="sym-1674832"></a>

## boost::intrusive::hashtable_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2482 · prototype

```
iterator boost::intrusive::hashtable_impl::begin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator pointing to the beginning of the unordered_set.
!
! <b>Complexity</b>: Amortized constant time.
!   Worst case (empty unordered_set): O(this->bucket_count())
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674833"></a>

## boost::intrusive::hashtable_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2491 · prototype

```
const_iterator boost::intrusive::hashtable_impl::begin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the beginning
!   of the unordered_set.
!
! <b>Complexity</b>: Amortized constant time.
!   Worst case (empty unordered_set): O(this->bucket_count())
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674834"></a>

## boost::intrusive::hashtable_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2500 · prototype

```
const_iterator boost::intrusive::hashtable_impl::cbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the beginning
!   of the unordered_set.
!
! <b>Complexity</b>: Amortized constant time.
!   Worst case (empty unordered_set): O(this->bucket_count())
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674835"></a>

## boost::intrusive::hashtable_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2507 · prototype

```
iterator boost::intrusive::hashtable_impl::end()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator pointing to the end of the unordered_set.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674836"></a>

## boost::intrusive::hashtable_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2514 · prototype

```
const_iterator boost::intrusive::hashtable_impl::end() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the end of the unordered_set.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674837"></a>

## boost::intrusive::hashtable_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2521 · prototype

```
const_iterator boost::intrusive::hashtable_impl::cend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the end of the unordered_set.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674838"></a>

## boost::intrusive::hashtable_impl::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2528 · prototype

```
hasher boost::intrusive::hashtable_impl::hash_function() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the hasher object used by the unordered_set.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If hasher copy-constructor throws.
```

<a id="sym-1674839"></a>

## boost::intrusive::hashtable_impl::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2535 · prototype

```
key_equal boost::intrusive::hashtable_impl::key_eq() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the key_equal object used by the unordered_set.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If key_equal copy-constructor throws.
```

<a id="sym-1674840"></a>

## boost::intrusive::hashtable_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2546 · function

```
bool boost::intrusive::hashtable_impl::empty() const
```

Границы Ctags с фрагментами · строки 2546–2564

```
2548 Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
2551 Вложенное определение — else if(cache_begin){
2554 Операция — else{ size_type bucket_cnt = this->bucket_count()
2556 Объявляет — const bucket_type *b = boost::movelib::to_raw_pointer(this->priv_bucket_pointer());
2557 Цикл — for (size_type n = 0; n < bucket_cnt; ++n, ++b)
2558   Если (!slist_node_algorithms::is_empty(b->get_node_ptr()))
2559     Возвращает false
2562 Возвращает true
```

<a id="sym-1674841"></a>

## boost::intrusive::hashtable_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2572 · function

```
size_type boost::intrusive::hashtable_impl::size() const
```

Границы Ctags с фрагментами · строки 2572–2586

```
2574 Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
2575 Возвращает this->priv_size_count()
2576 Операция — else{ std::size_t len = 0
2578 Объявляет — std::size_t bucket_cnt = this->bucket_count();
2579 Объявляет — const bucket_type *b = boost::movelib::to_raw_pointer(this->priv_bucket_pointer());
2580 Цикл — for (std::size_t n = 0; n < bucket_cnt; ++n, ++b)
2581   Обновляет len операцией += с slist_node_algorithms::count(b->get_node_ptr()) - 1u
2583 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT((len <= SizeType(-1)))
2584 Возвращает size_type(len)
```

<a id="sym-1674842"></a>

## boost::intrusive::hashtable_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2598 · function

```
void boost::intrusive::hashtable_impl::swap(hashtable_impl & other)
```

AST · строки 2598–2609

```
2601 Вызывает ::boost::adl_move_swap(this->priv_equal(), other.priv_equal())
2602 Вызывает ::boost::adl_move_swap(this->priv_hasher(), other.priv_hasher())
2604 Вызывает ::boost::adl_move_swap(this->priv_bucket_traits(), other.priv_bucket_traits())
2605 Вызывает ::boost::adl_move_swap(this->priv_value_traits(), other.priv_value_traits())
2606 Вызывает this->priv_swap_cache(other)
2607 Вызывает this->priv_size_traits().swap(other.priv_size_traits())
2608 Вызывает this->priv_split_traits().swap(other.priv_split_traits())
```

<a id="sym-1674843"></a>

## boost::intrusive::hashtable_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2631 · function

```
void boost::intrusive::hashtable_impl::clone_from(const hashtable_impl & src,Cloner cloner,Disposer disposer)
```

Передаёт управление this->priv_clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 2631–2632

```
2632 Вызывает this->priv_clone_from(src, cloner, disposer)
```

<a id="sym-1674844"></a>

## boost::intrusive::hashtable_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2654 · function

```
void boost::intrusive::hashtable_impl::clone_from(BOOST_RV_REF (hashtable_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 2654–2655

```
2655 Вызывает this->priv_clone_from(static_cast<hashtable_impl&>(src), cloner, disposer)
```

<a id="sym-1674845"></a>

## boost::intrusive::hashtable_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2669 · function

```
iterator boost::intrusive::hashtable_impl::insert_equal(reference value)
```

AST · строки 2669–2678

```
2671 Объявляет — size_type bucket_num;
2672 Объявляет — std::size_t hash_value;
2673 Объявляет — siterator prev;
2674 Объявляет — siterator const it = this->priv_find (key_of_value()(value), this->priv_hasher(), this->priv_equal(), bucket_num, hash_value, prev);
2676 Объявляет — bool const next_is_in_group = optimize_multikey && it != this->priv_end_sit();
2677 Возвращает this->priv_insert_equal_after_find(value, bucket_num, hash_value, prev, next_is_in_group)
```

<a id="sym-1674846"></a>

## boost::intrusive::hashtable_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2693 · function

```
void boost::intrusive::hashtable_impl::insert_equal(Iterator b,Iterator e)
```

AST · строки 2693–2697

```
2695 Цикл — for (; b != e; ++b)
2696   Вызывает this->insert_equal(*b)
```

<a id="sym-1674847"></a>

## boost::intrusive::hashtable_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2715 · function

```
std::pair<iterator,bool> boost::intrusive::hashtable_impl::insert_unique(reference value)
```

AST · строки 2715–2723

```
2717 Объявляет — insert_commit_data commit_data;
2718 Объявляет — std::pair<iterator, bool> ret = this->insert_unique_check(key_of_value()(value), commit_data);
2719 Если (ret.second)
2720   Записывает в ret.first значение this->insert_unique_fast_commit(value, commit_data)
2722 Возвращает ret
```

<a id="sym-1674848"></a>

## boost::intrusive::hashtable_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2738 · function

```
void boost::intrusive::hashtable_impl::insert_unique(Iterator b,Iterator e)
```

AST · строки 2738–2742

```
2740 Цикл — for (; b != e; ++b)
2741   Вызывает this->insert_unique(*b)
```

<a id="sym-1674849"></a>

## boost::intrusive::hashtable_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2780 · function

```
std::pair<iterator,bool> boost::intrusive::hashtable_impl::insert_unique_check(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func,insert_commit_data & commit_data)
```

AST · строки 2780–2795

```
2786 Объявляет — const std::size_t h = hash_func(key);
2787 Объявляет — const std::size_t bn = this->priv_hash_to_nbucket(h);
2789 Записывает в commit_data.bucket_idx значение bn
2790 Вызывает commit_data.set_hash(h)
2792 Объявляет — bucket_ptr bp = this->priv_bucket_ptr(bn);
2793 Объявляет — siterator const s = this->priv_find_in_bucket(*bp, key, equal_func, h);
2794 Возвращает std::pair<iterator, bool>(this->build_iterator(s, bp), s == this->priv_end_sit())
```

<a id="sym-1674850"></a>

## boost::intrusive::hashtable_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2824 · function

```
std::pair<iterator,bool> boost::intrusive::hashtable_impl::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

AST · строки 2824–2826

```
2826 Возвращает this->insert_unique_check(key, this->priv_hasher(), this->priv_equal(), commit_data)
```

<a id="sym-1674851"></a>

## boost::intrusive::hashtable_impl::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2847 · function

```
iterator boost::intrusive::hashtable_impl::insert_unique_commit(reference value,const insert_commit_data & commit_data)
```

AST · строки 2847–2859

```
2849 Объявляет — size_type bucket_num = this->priv_hash_to_nbucket(commit_data.get_hash());
2850 Объявляет — bucket_type& b = this->priv_bucket(bucket_num);
2851 Вызывает this->priv_size_traits().increment()
2852 Объявляет — node_ptr const n = pointer_traits<node_ptr>::pointer_to(this->priv_value_to_node(value));
2853 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || slist_node_algorithms::unique(n))
2854 Вызывает node_functions_t::store_hash(n, commit_data.get_hash(), store_hash_t())
2855 Вызывает this->priv_insertion_update_cache(bucket_num)
2856 Вызывает group_functions_t::insert_in_group(n, n, optimize_multikey_t())
2857 Вызывает slist_node_algorithms::link_after(b.get_node_ptr(), n)
2858 Возвращает this->build_iterator(siterator(n), this->to_ptr(b))
```

<a id="sym-1674852"></a>

## boost::intrusive::hashtable_impl::insert_unique_fast_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2883 · function

```
iterator boost::intrusive::hashtable_impl::insert_unique_fast_commit(reference value,const insert_commit_data & commit_data)
```

AST · строки 2883–2894

```
2885 Вызывает this->priv_size_inc()
2886 Объявляет — node_ptr const n = this->priv_value_to_node_ptr(value);
2887 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || slist_node_algorithms::unique(n))
2888 Вызывает node_functions_t::store_hash(n, commit_data.get_hash(), store_hash_t())
2889 Вызывает this->priv_insertion_update_cache(static_cast<size_type>(commit_data.bucket_idx))
2890 Вызывает group_functions_t::insert_in_group(n, n, optimize_multikey_t())
2891 Объявляет — bucket_type& b = this->priv_bucket(commit_data.bucket_idx);
2892 Вызывает slist_node_algorithms::link_after(b.get_node_ptr(), n)
2893 Возвращает this->build_iterator(siterator(n), this->to_ptr(b))
```

<a id="sym-1674853"></a>

## boost::intrusive::hashtable_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2904 · function

```
void boost::intrusive::hashtable_impl::erase(const_iterator i)
```

AST · строки 2904–2905

```
2905 Вызывает this->erase_and_dispose(i, detail::null_disposer())
```

<a id="sym-1674854"></a>

## boost::intrusive::hashtable_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2916 · function

```
void boost::intrusive::hashtable_impl::erase(const_iterator b,const_iterator e)
```

AST · строки 2916–2917

```
2917 Вызывает this->erase_and_dispose(b, e, detail::null_disposer())
```

<a id="sym-1674855"></a>

## boost::intrusive::hashtable_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2931 · function

```
size_type boost::intrusive::hashtable_impl::erase(const key_type & key)
```

AST · строки 2931–2932

```
2932 Возвращает this->erase(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674856"></a>

## boost::intrusive::hashtable_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2955 · function

```
size_type boost::intrusive::hashtable_impl::erase(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func)
```

AST · строки 2955–2956

```
2956 Возвращает this->erase_and_dispose(key, hash_func, equal_func, detail::null_disposer())
```

<a id="sym-1674857"></a>

## boost::intrusive::hashtable_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2970 · function

```
boost::intrusive::hashtable_impl::BOOST_INTRUSIVE_DOC1ST(void,typename detail::disable_if_convertible<Disposer BOOST_INTRUSIVE_I const_iterator>::type)
```

Границы Ctags · строки 2970–2979

```
2975 Объявляет — const bucket_ptr bp = this->priv_get_bucket_ptr(i);
2976 Вызывает this->priv_erase_node(*bp, i.slist_it(), this->make_node_disposer(disposer), optimize_multikey_t())
2977 Вызывает this->priv_size_dec()
2978 Вызывает this->priv_erasure_update_cache(bp)
```

<a id="sym-1674858"></a>

## boost::intrusive::hashtable_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 2994 · function

```
void boost::intrusive::hashtable_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

AST · строки 2994–3021

```
2996 Если (b != e)
2998   Объявляет — size_type first_bucket_num = this->priv_get_bucket_num(b);
3000   Объявляет — siterator before_first_local_it = this->priv_get_previous(this->priv_bucket(first_bucket_num), b.slist_it(), optimize_multikey_t());
3002   Объявляет — size_type last_bucket_num;
3003   Объявляет — siterator last_local_it;
3007   Если (e == this->end())
3008     Записывает в last_bucket_num значение size_type(this->bucket_count() - 1u)
3009     Записывает в last_local_it значение this->sit_end(this->priv_bucket(last_bucket_num))
3011   Иначе
3012     Записывает в last_local_it значение e.slist_it()
3013     Записывает в last_bucket_num значение this->priv_get_bucket_num(e)
3015   Объявляет — size_type const num_erased = (size_type)this->priv_erase_node_range ( before_first_local_it, first_bucket_num, last_local_it, last_bucket_num , this->make_node_disposer(disposer), optimize_multikey_t());
3018   Вызывает this->priv_size_count(size_type(this->priv_size_count()-num_erased))
3019   Вызывает this->priv_erasure_update_cache_range(first_bucket_num, last_bucket_num)
```

<a id="sym-1674859"></a>

## boost::intrusive::hashtable_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3039 · function

```
size_type boost::intrusive::hashtable_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

AST · строки 3039–3040

```
3040 Возвращает this->erase_and_dispose(key, this->priv_hasher(), this->priv_equal(), disposer)
```

<a id="sym-1674860"></a>

## boost::intrusive::hashtable_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3058 · function

```
size_type boost::intrusive::hashtable_impl::erase_and_dispose(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func,Disposer disposer)
```

AST · строки 3058–3093

```
3061 Объявляет — size_type bucket_num;
3062 Объявляет — std::size_t h;
3063 Объявляет — siterator prev;
3064 Объявляет — siterator it = this->priv_find(key, hash_func, equal_func, bucket_num, h, prev);
3065 Объявляет — bool const success = it != this->priv_end_sit();
3067 Объявляет — std::size_t cnt(0);
3068 Если (success)
3069   Если (optimize_multikey)
3070     Объявляет — siterator past_last_in_group = it;
3071     Вызывает (priv_go_to_last_in_group)(past_last_in_group, optimize_multikey_t())
3072     Операция — ++past_last_in_group
3073     Записывает в cnt значение this->priv_erase_from_single_bucket ( this->priv_bucket(bucket_num), prev , past_last_in_group , this->make_node_disposer(disposer), optimize_multikey_t())
3078   Иначе
3079     Объявляет — siterator const end_sit = this->priv_bucket_lend(bucket_num);
3080     Тело цикла — do
3081       Операция — ++cnt
3082       Операция — ++it
3080     Условие продолжения — (it != end_sit && this->priv_is_value_equal_to_key (this->priv_value_from_siterator(it), h, key, equal_func, compare_hash_t()))
3086     Вызывает slist_node_algorithms::unlink_after_and_dispose(prev.pointed_node(), it.pointed_node(), this->make_node_disposer(disposer))
3088   Вызывает this->priv_size_count(size_type(this->priv_size_count()-cnt))
3089   Вызывает this->priv_erasure_update_cache()
3092 Возвращает static_cast<size_type>(cnt)
```

<a id="sym-1674861"></a>

## boost::intrusive::hashtable_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3104 · function

```
void boost::intrusive::hashtable_impl::clear()
```

Границы Ctags · строки 3104–3108

```
3106 Вызывает this->priv_clear_buckets_and_cache()
3107 Вызывает this->priv_size_count(size_type(0))
```

<a id="sym-1674862"></a>

## boost::intrusive::hashtable_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3122 · function

```
void boost::intrusive::hashtable_impl::clear_and_dispose(Disposer disposer)
```

AST · строки 3122–3135

```
3124 Если (!constant_time_size || !this->empty())
3125   Объявляет — size_type num_buckets = this->bucket_count();
3126   Объявляет — bucket_ptr b = this->priv_bucket_pointer();
3127   Объявляет — typename internal_type::template typeof_node_disposer<Disposer>::type d(disposer, &this->priv_value_traits());
3128   Цикл — for(; num_buckets; ++b)
3129     Операция — --num_buckets
3130     Вызывает slist_node_algorithms::detach_and_dispose(b->get_node_ptr(), d)
3132   Вызывает this->priv_size_count(size_type(0))
3134 Вызывает this->priv_init_cache()
```

<a id="sym-1674863"></a>

## boost::intrusive::hashtable_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3142 · function

```
size_type boost::intrusive::hashtable_impl::count(const key_type & key) const
```

AST · строки 3142–3143

```
3143 Возвращает this->count(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674864"></a>

## boost::intrusive::hashtable_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3159 · function

```
size_type boost::intrusive::hashtable_impl::count(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func) const
```

AST · строки 3159–3165

```
3161 Объявляет — size_type cnt;
3162 Объявляет — size_type n_bucket;
3163 Вызывает this->priv_local_equal_range(key, hash_func, equal_func, n_bucket, cnt)
3164 Возвращает cnt
```

<a id="sym-1674865"></a>

## boost::intrusive::hashtable_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3173 · function

```
iterator boost::intrusive::hashtable_impl::find(const key_type & key)
```

AST · строки 3173–3174

```
3174 Возвращает this->find(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674866"></a>

## boost::intrusive::hashtable_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3196 · function

```
iterator boost::intrusive::hashtable_impl::find(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func)
```

AST · строки 3196–3202

```
3198 Объявляет — std::size_t h = hash_func(key);
3199 Объявляет — bucket_ptr bp = this->priv_hash_to_bucket_ptr(h);
3200 Объявляет — siterator s = this->priv_find_in_bucket(*bp, key, equal_func, h);
3201 Возвращает this->build_iterator(s, bp)
```

<a id="sym-1674867"></a>

## boost::intrusive::hashtable_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3210 · function

```
const_iterator boost::intrusive::hashtable_impl::find(const key_type & key) const
```

AST · строки 3210–3211

```
3211 Возвращает this->find(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674868"></a>

## boost::intrusive::hashtable_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3233 · function

```
const_iterator boost::intrusive::hashtable_impl::find(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func) const
```

AST · строки 3233–3240

```
3236 Объявляет — std::size_t h = hash_func(key);
3237 Объявляет — bucket_ptr bp = this->priv_hash_to_bucket_ptr(h);
3238 Объявляет — siterator s = this->priv_find_in_bucket(*bp, key, equal_func, h);
3239 Возвращает this->build_const_iterator(s, bp)
```

<a id="sym-1674869"></a>

## boost::intrusive::hashtable_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3249 · function

```
std::pair<iterator,iterator> boost::intrusive::hashtable_impl::equal_range(const key_type & key)
```

AST · строки 3249–3250

```
3250 Возвращает this->equal_range(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674870"></a>

## boost::intrusive::hashtable_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3273 · function

```
std::pair<iterator,iterator> boost::intrusive::hashtable_impl::equal_range(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func)
```

AST · строки 3273–3281

```
3276 Объявляет — priv_equal_range_result ret = this->priv_equal_range(key, hash_func, equal_func);
3278 Возвращает std::pair<iterator, iterator> ( this->build_iterator(ret.first, ret.bucket_first) , this->build_iterator(ret.second, ret.bucket_second))
```

<a id="sym-1674871"></a>

## boost::intrusive::hashtable_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3291 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::hashtable_impl::equal_range(const key_type & key) const
```

AST · строки 3291–3292

```
3292 Возвращает this->equal_range(key, this->priv_hasher(), this->priv_equal())
```

<a id="sym-1674872"></a>

## boost::intrusive::hashtable_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3315 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::hashtable_impl::equal_range(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func) const
```

AST · строки 3315–3323

```
3318 Объявляет — priv_equal_range_result ret = this->priv_equal_range(key, hash_func, equal_func);
3320 Возвращает std::pair<const_iterator, const_iterator> ( this->build_const_iterator(ret.first, ret.bucket_first) , this->build_const_iterator(ret.second, ret.bucket_second))
```

<a id="sym-1674873"></a>

## boost::intrusive::hashtable_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3336 · prototype

```
iterator boost::intrusive::hashtable_impl::iterator_to(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid iterator belonging to the unordered_set
!   that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If the internal hash function throws.
```

<a id="sym-1674874"></a>

## boost::intrusive::hashtable_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3347 · prototype

```
const_iterator boost::intrusive::hashtable_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid const_iterator belonging to the
!   unordered_set that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If the internal hash function throws.
```

<a id="sym-1674875"></a>

## boost::intrusive::hashtable_impl::s_local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3361 · prototype

```
local_iterator boost::intrusive::hashtable_impl::s_local_iterator_to(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid local_iterator belonging to the unordered_set
!   that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>: This static function is available only if the <i>value traits</i>
!   is stateless.
```

<a id="sym-1674876"></a>

## boost::intrusive::hashtable_impl::s_local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3375 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::s_local_iterator_to(const_reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid const_local_iterator belonging to
!   the unordered_set that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>: This static function is available only if the <i>value traits</i>
!   is stateless.
```

<a id="sym-1674877"></a>

## boost::intrusive::hashtable_impl::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3386 · prototype

```
local_iterator boost::intrusive::hashtable_impl::local_iterator_to(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid local_iterator belonging to the unordered_set
!   that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674878"></a>

## boost::intrusive::hashtable_impl::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3397 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::local_iterator_to(const_reference value) const
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a unordered_set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid const_local_iterator belonging to
!   the unordered_set that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674879"></a>

## boost::intrusive::hashtable_impl::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3405 · prototype

```
size_type boost::intrusive::hashtable_impl::bucket_count() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the number of buckets passed in the constructor
!   or the last rehash function.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674880"></a>

## boost::intrusive::hashtable_impl::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3414 · prototype

```
size_type boost::intrusive::hashtable_impl::bucket_size(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns the number of elements in the nth bucket.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674881"></a>

## boost::intrusive::hashtable_impl::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3425 · function

```
size_type boost::intrusive::hashtable_impl::bucket(const key_type & k) const
```

AST · строки 3425–3426

```
3426 Возвращает this->priv_hash_to_nbucket(this->priv_hash(k))
```

<a id="sym-1674882"></a>

## boost::intrusive::hashtable_impl::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3441 · function

```
size_type boost::intrusive::hashtable_impl::bucket(const KeyType & k,KeyHasher hash_func) const
```

AST · строки 3441–3442

```
3442 Возвращает this->priv_hash_to_nbucket(hash_func(k))
```

<a id="sym-1674883"></a>

## boost::intrusive::hashtable_impl::bucket_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3451 · prototype

```
bucket_ptr boost::intrusive::hashtable_impl::bucket_pointer() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the bucket array pointer passed in the constructor
!   or the last rehash function.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674884"></a>

## boost::intrusive::hashtable_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3464 · prototype

```
local_iterator boost::intrusive::hashtable_impl::begin(size_type n)
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a local_iterator pointing to the beginning
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674885"></a>

## boost::intrusive::hashtable_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3477 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::begin(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a const_local_iterator pointing to the beginning
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674886"></a>

## boost::intrusive::hashtable_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3490 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::cbegin(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a const_local_iterator pointing to the beginning
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674887"></a>

## boost::intrusive::hashtable_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3503 · prototype

```
local_iterator boost::intrusive::hashtable_impl::end(size_type n)
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a local_iterator pointing to the end
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674888"></a>

## boost::intrusive::hashtable_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3516 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::end(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a const_local_iterator pointing to the end
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674889"></a>

## boost::intrusive::hashtable_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3529 · prototype

```
const_local_iterator boost::intrusive::hashtable_impl::cend(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: n is in the range [0, this->bucket_count()).
!
! <b>Effects</b>: Returns a const_local_iterator pointing to the end
!   of the sequence stored in the bucket n.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>:  [this->begin(n), this->end(n)) is a valid range
!   containing all of the elements in the nth bucket.
```

<a id="sym-1674890"></a>

## boost::intrusive::hashtable_impl::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3559 · function

```
void boost::intrusive::hashtable_impl::rehash(const bucket_traits & new_bucket_traits)
```

Передаёт управление this->priv_rehash_impl с аргументами new_bucket_traits, false. Сам вызов записан как отдельная инструкция.

AST · строки 3559–3560

```
3560 Вызывает this->priv_rehash_impl(new_bucket_traits, false)
```

<a id="sym-1674891"></a>

## boost::intrusive::hashtable_impl::full_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3582 · function

```
void boost::intrusive::hashtable_impl::full_rehash()
```

AST · строки 3582–3583

```
3583 Вызывает this->priv_rehash_impl(this->priv_bucket_traits(), true)
```

<a id="sym-1674892"></a>

## boost::intrusive::hashtable_impl::incremental_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3594 · function

```
bool boost::intrusive::hashtable_impl::incremental_rehash(bool grow=true)
```

AST · строки 3594–3644

```
3597 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(( incremental && power_2_buckets ))
3598 Объявляет — const std::size_t split_idx = this->split_count();
3599 Объявляет — const std::size_t bucket_cnt = this->bucket_count();
3600 Объявляет — bool ret = false;
3602 Если (grow)
3604   Если ((ret = split_idx < bucket_cnt))
3605     Объявляет — const std::size_t bucket_to_rehash = split_idx - bucket_cnt/2u;
3606     Объявляет — bucket_type &old_bucket = this->priv_bucket(bucket_to_rehash);
3607     Вызывает this->inc_split_count()
3612     Объявляет — incremental_rehash_rollback<bucket_type, split_traits, slist_node_algorithms> rollback ( this->priv_bucket(split_idx), old_bucket, this->priv_split_traits());
3614     Объявляет — siterator before_i(old_bucket.get_node_ptr());
3615     Объявляет — siterator i(before_i);
3615     Операция — ++i
3616     Объявляет — siterator end_sit = linear_buckets ? siterator() : before_i;
3617     Цикл — for( ; i != end_sit; i = before_i, ++i)
3618       Объявляет — const value_type &v = this->priv_value_from_siterator(i);
3619       Объявляет — const std::size_t hash_value = this->priv_stored_or_compute_hash(v, store_hash_t());
3620       Объявляет — const std::size_t new_n = this->priv_hash_to_nbucket(hash_value);
3621       Объявляет — siterator last = i;
3622       Вызывает (priv_go_to_last_in_group)(last, optimize_multikey_t())
3623       Если (new_n == bucket_to_rehash)
3624         Записывает в before_i значение last
3626       Иначе
3627         Объявляет — bucket_type &new_b = this->priv_bucket(new_n);
3628         Вызывает slist_node_algorithms::transfer_after(new_b.get_node_ptr(), before_i.pointed_node(), last.pointed_node())
3631     Вызывает rollback.release()
3632     Вызывает this->priv_erasure_update_cache()
3635 Иначе
3635   Если ((ret = split_idx > bucket_cnt/2u))
3636     Объявляет — const std::size_t target_bucket_num = split_idx - 1u - bucket_cnt/2u;
3637     Объявляет — bucket_type &target_bucket = this->priv_bucket(target_bucket_num);
3638     Объявляет — bucket_type &source_bucket = this->priv_bucket(split_idx-1u);
3639     Вызывает slist_node_algorithms::transfer_after(target_bucket.get_node_ptr(), source_bucket.get_node_ptr())
3640     Вызывает this->dec_split_count()
3641     Вызывает this->priv_insertion_update_cache(target_bucket_num)
3643 Возвращает ret
```

<a id="sym-1674893"></a>

## boost::intrusive::hashtable_impl::incremental_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3659 · function

```
bool boost::intrusive::hashtable_impl::incremental_rehash(const bucket_traits & new_bucket_traits)
```

AST · строки 3659–3704

```
3662 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(( incremental && power_2_buckets ))
3663 Объявляет — const bucket_ptr new_buckets = new_bucket_traits.bucket_begin();
3664 Объявляет — const size_type new_bucket_count_stdszt = static_cast<SizeType>(new_bucket_traits.bucket_count() - bucket_overhead);
3665 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(sizeof(size_type) >= sizeof(std::size_t) || new_bucket_count_stdszt <= size_type(-1))
3666 Объявляет — size_type new_bucket_count = static_cast<size_type>(new_bucket_count_stdszt);
3667 Объявляет — const size_type old_bucket_count = static_cast<size_type>(this->priv_usable_bucket_count());
3668 Объявляет — const size_type split_idx = this->split_count();
3671 Если (new_bucket_count/2 == old_bucket_count)
3672   Если (!(split_idx >= old_bucket_count))
3673     Возвращает false
3675 Иначе
3675   Если (new_bucket_count == old_bucket_count/2)
3676     Если (!(split_idx <= new_bucket_count))
3677       Возвращает false
3679   Иначе
3680     Возвращает false
3683 Объявляет — const size_type ini_n = (size_type)this->priv_get_cache_bucket_num();
3684 Объявляет — const bucket_ptr old_buckets = this->priv_bucket_pointer();
3687 Вызывает this->priv_unset_sentinel_bucket()
3688 Вызывает this->priv_initialize_new_buckets(old_buckets, old_bucket_count, new_buckets, new_bucket_count)
3689 Если (&new_bucket_traits != &this->priv_bucket_traits())
3690   Записывает в this->priv_bucket_traits() значение new_bucket_traits
3692 Если (old_buckets != new_buckets)
3693   Цикл — for(size_type n = ini_n; n < split_idx; ++n)
3694     Объявляет — slist_node_ptr new_bucket_nodeptr = new_bucket_traits.bucket_begin()[difference_type(n)].get_node_ptr();
3695     Объявляет — slist_node_ptr old_bucket_node_ptr = old_buckets[difference_type(n)].get_node_ptr();
3696     Вызывает slist_node_algorithms::transfer_after(new_bucket_nodeptr, old_bucket_node_ptr)
3699   Вызывает this->priv_set_cache_bucket_num(ini_n)
3702 Вызывает this->priv_set_sentinel_bucket()
3703 Возвращает true
```

<a id="sym-1674894"></a>

## boost::intrusive::hashtable_impl::split_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3715 · prototype

```
size_type boost::intrusive::hashtable_impl::split_count() const
```

Комментарий исходника

```
! <b>Requires</b>: incremental<> option must be set
!
! <b>Effects</b>: returns the current split count
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing
```

<a id="sym-1674895"></a>

## boost::intrusive::hashtable_impl::suggested_upper_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3726 · prototype

```
size_type boost::intrusive::hashtable_impl::suggested_upper_bucket_count(size_type n)
```

Комментарий исходника

```
! <b>Effects</b>: Returns the nearest new bucket count optimized for
!   the container that is bigger or equal than n. This suggestion can be
!   used to create bucket arrays with a size that will usually improve
!   container's performance. If such value does not exist, the
!   higher possible value is returned.
!
! <b>Complexity</b>: Amortized constant time.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674896"></a>

## boost::intrusive::hashtable_impl::suggested_lower_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3737 · prototype

```
size_type boost::intrusive::hashtable_impl::suggested_lower_bucket_count(size_type n)
```

Комментарий исходника

```
! <b>Effects</b>: Returns the nearest new bucket count optimized for
!   the container that is smaller or equal than n. This suggestion can be
!   used to create bucket arrays with a size that will usually improve
!   container's performance. If such value does not exist, the
!   lowest possible value is returned.
!
! <b>Complexity</b>: Amortized constant time.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674897"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3741 · function

```
bool boost::intrusive::operator ==(const hashtable_impl & x,const hashtable_impl & y)
```

AST · строки 3741–3762

```
3744 Если (constant_time_size && x.size() != y.size())
3745   Возвращает false
3748 Если (boost::intrusive::iterator_udistance(x.begin(), x.end()) != x.size())
3749   Возвращает false
3751 Цикл — for (const_iterator ix = x.cbegin(), ex = x.cend(); ix != ex; ++ix)
3752   Объявляет — std::pair<const_iterator, const_iterator> eqx(x.equal_range(key_of_value()(*ix))), eqy(y.equal_range(key_of_value()(*ix)));
3754   Если (boost::intrusive::iterator_distance(eqx.first, eqx.second) != boost::intrusive::iterator_distance(eqy.first, eqy.second) || !(priv_algo_is_permutation)(eqx.first, eqx.second, eqy.first) )
3757     Возвращает false
3759   Записывает в ix значение eqx.second
3761 Возвращает true
```

<a id="sym-1674898"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3764 · function

```
bool boost::intrusive::operator !=(const hashtable_impl & x,const hashtable_impl & y)
```

AST · строки 3764–3765

```
3765 Возвращает !(x == y)
```

<a id="sym-1674899"></a>

## boost::intrusive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3767 · function

```
bool boost::intrusive::operator <(const hashtable_impl & x,const hashtable_impl & y)
```

AST · строки 3767–3768

```
3768 Возвращает ::boost::intrusive::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1674900"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3770 · function

```
bool boost::intrusive::operator >(const hashtable_impl & x,const hashtable_impl & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 3770–3771

```
3771 Возвращает y < x
```

<a id="sym-1674901"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3773 · function

```
bool boost::intrusive::operator <=(const hashtable_impl & x,const hashtable_impl & y)
```

AST · строки 3773–3774

```
3774 Возвращает !(y < x)
```

<a id="sym-1674902"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3776 · function

```
bool boost::intrusive::operator >=(const hashtable_impl & x,const hashtable_impl & y)
```

AST · строки 3776–3777

```
3777 Возвращает !(x < y)
```

<a id="sym-1674903"></a>

## boost::intrusive::hashtable_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3780 · function

```
void boost::intrusive::hashtable_impl::check() const
```

AST · строки 3780–3780

```
3780 Пустое тело функции.
```

<a id="sym-1674904"></a>

## boost::intrusive::hashtable_impl::priv_initialize_new_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3783 · function

```
void boost::intrusive::hashtable_impl::priv_initialize_new_buckets(bucket_ptr old_buckets,size_type old_bucket_count,bucket_ptr new_buckets,size_type new_bucket_count)
```

AST · строки 3783–3806

```
3788 Объявляет — const bool same_buffer = old_buckets == new_buckets;
3789 Если (same_buffer && new_bucket_count <= old_bucket_count)
3792 Иначе
3793   Объявляет — bucket_ptr p;
3794   Объявляет — size_type c;
3796   Если (same_buffer)
3797     Записывает в p значение old_buckets + std::ptrdiff_t(old_bucket_count)
3798     Записывает в c значение size_type(new_bucket_count - old_bucket_count)
3800   Иначе
3801     Записывает в p значение new_buckets
3802     Записывает в c значение new_bucket_count
3804   Вызывает internal_type::priv_init_buckets(p, c)
```

<a id="sym-1674905"></a>

## boost::intrusive::hashtable_impl::priv_rehash_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3808 · function

```
void boost::intrusive::hashtable_impl::priv_rehash_impl(const bucket_traits & new_bucket_traits,bool do_full_rehash)
```

AST · строки 3808–3921

```
3810 Объявляет — const std::size_t nbc = new_bucket_traits.bucket_count() - bucket_overhead;
3811 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(sizeof(SizeType) >= sizeof(std::size_t) || nbc <= SizeType(-1))
3813 Объявляет — const bucket_ptr new_buckets = new_bucket_traits.bucket_begin();
3814 Объявляет — const size_type new_bucket_count = static_cast<SizeType>(nbc);
3815 Объявляет — const bucket_ptr old_buckets = this->priv_bucket_pointer();
3816 Объявляет — const size_type old_bucket_count = this->bucket_count();
3819 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (!power_2_buckets || (0 == (new_bucket_count & (new_bucket_count-1u))))
3822 Объявляет — const bool same_buffer = old_buckets == new_buckets;
3825 Объявляет — const bool fast_shrink = (!do_full_rehash) && (!incremental) && (old_bucket_count >= new_bucket_count) && (power_2_buckets || (old_bucket_count % new_bucket_count) == 0);
3829 Объявляет — size_type new_first_bucket_num = new_bucket_count;
3830 Объявляет — size_type old_bucket_cache = (size_type)this->priv_get_cache_bucket_num();
3831 Если (same_buffer && fast_shrink && (old_bucket_cache < new_bucket_count))
3832   Записывает в new_first_bucket_num значение old_bucket_cache
3833   Записывает в old_bucket_cache значение new_bucket_count
3836 Если (!do_full_rehash)
3837   Вызывает this->priv_initialize_new_buckets(old_buckets, old_bucket_count, new_buckets, new_bucket_count)
3843 Операция — typedef typename internal_type::template typeof_node_disposer<detail::null_disposer>::type NodeDisposer;
3844 Операция — typedef exception_bucket_disposer<bucket_type, slist_node_algorithms, NodeDisposer, size_type> ArrayDisposer;
3845 Объявляет — NodeDisposer nd(this->make_node_disposer(detail::null_disposer()));
3846 Объявляет — ArrayDisposer rollback1(new_buckets[0], nd, new_bucket_count);
3847 Объявляет — ArrayDisposer rollback2(old_buckets[0], nd, old_bucket_count);
3850 Объявляет — size_type const size_backup = this->priv_size_count();
3851 Вызывает this->priv_size_count(0)
3853 Вызывает this->priv_init_cache()
3854 Вызывает this->priv_unset_sentinel_bucket()
3856 Объявляет — const size_type split = this->rehash_split_from_bucket_count(new_bucket_count);
3859 Цикл — for(size_type n = old_bucket_cache; n < old_bucket_count; ++n)
3860   Объявляет — bucket_type &old_bucket = old_buckets[difference_type(n)];
3861   Если (!fast_shrink)
3862     Объявляет — siterator before_i(old_bucket.get_node_ptr());
3863     Объявляет — siterator i(before_i);
3863     Операция — ++i
3864     Объявляет — siterator end_sit(this->sit_end(old_bucket));
3865     Цикл — for( // ; i != end_sit ; i = before_i, ++i)
3870       Объявляет — std::size_t hash_value;
3871       Если (do_full_rehash)
3872         Объявляет — value_type &v = this->priv_value_from_siterator(i);
3873         Записывает в hash_value значение this->priv_hasher()(key_of_value()(v))
3874         Вызывает node_functions_t::store_hash(this->priv_value_to_node_ptr(v), hash_value, store_hash_t())
3876       Иначе
3877         Объявляет — const value_type &v = this->priv_value_from_siterator(i);
3878         Записывает в hash_value значение this->priv_stored_or_compute_hash(v, store_hash_t())
3882       Объявляет — const size_type new_n = (size_type)hash_to_bucket_split<power_2_buckets, incremental> (hash_value, new_bucket_count, split, fastmod_buckets_t());
3886       Если (cache_begin && new_n < new_first_bucket_num)
3887         Записывает в new_first_bucket_num значение new_n
3890       Объявляет — siterator last = i;
3891       Вызывает (priv_go_to_last_in_group)(i, optimize_multikey_t())
3893       Если (same_buffer && new_n == n)
3894         Записывает в before_i значение last
3896       Иначе
3897         Объявляет — bucket_type &new_b = new_buckets[difference_type(new_n)];
3898         Вызывает slist_node_algorithms::transfer_after(new_b.get_node_ptr(), before_i.pointed_node(), last.pointed_node())
3902   Иначе
3903     Объявляет — const size_type new_n = (size_type)hash_to_bucket_split<power_2_buckets, incremental> (n, new_bucket_count, split, fastmod_buckets_t());
3905     Если (cache_begin && new_n < new_first_bucket_num)
3906       Записывает в new_first_bucket_num значение new_n
3907     Объявляет — bucket_type &new_b = new_buckets[difference_type(new_n)];
3908     Объявляет — siterator last = this->priv_get_last(old_bucket, optimize_multikey_t());
3909     Вызывает slist_node_algorithms::transfer_after(new_b.get_node_ptr(), old_bucket.get_node_ptr(), last.pointed_node())
3913 Вызывает this->priv_size_count(size_backup)
3914 Вызывает this->split_count(split)
3915 Если (&new_bucket_traits != &this->priv_bucket_traits())
3916   Записывает в this->priv_bucket_traits() значение new_bucket_traits
3917 Вызывает this->priv_set_sentinel_bucket()
3918 Вызывает this->priv_set_cache_bucket_num(new_first_bucket_num)
3919 Вызывает rollback1.release()
3920 Вызывает rollback2.release()
```

<a id="sym-1674906"></a>

## boost::intrusive::hashtable_impl::priv_clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3924 · function

```
void boost::intrusive::hashtable_impl::priv_clone_from(MaybeConstHashtableImpl & src,Cloner cloner,Disposer disposer)
```

AST · строки 3924–3963

```
3926 Вызывает this->clear_and_dispose(disposer)
3927 Если (!constant_time_size || !src.empty())
3928   Объявляет — const size_type src_bucket_count = src.bucket_count();
3929   Объявляет — const size_type dst_bucket_count = this->bucket_count();
3931   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (!power_2_buckets || (0 == (src_bucket_count & (src_bucket_count-1))))
3933   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (!power_2_buckets || (0 == (dst_bucket_count & (dst_bucket_count-1))))
3936   Объявляет — const bool structural_copy = (!incremental) && (src_bucket_count >= dst_bucket_count) && (power_2_buckets || (src_bucket_count % dst_bucket_count) == 0);
3938   Если (structural_copy)
3939     Вызывает this->priv_structural_clone_from(src, cloner, disposer)
3941   Иначе
3944     Операция — typedef typename detail::if_c< detail::is_const<MaybeConstHashtableImpl>::value , typename MaybeConstHashtableImpl::const_iterator , typename MaybeConstHashtableImpl::iterator >::type clone_iterator;
3948     Объявляет — clone_iterator b(src.begin()), e(src.end());
3949     Объявляет — detail::exception_disposer<hashtable_impl, Disposer> rollback(*this, disposer);
3950     Цикл — for(; b != e; ++b)
3953       Объявляет — std::size_t const hash_to_store = this->priv_stored_or_compute_hash(*b, store_hash_t());
3954       Объявляет — size_type const bucket_number = this->priv_hash_to_nbucket(hash_to_store);
3955       Операция — typedef typename detail::if_c <detail::is_const<MaybeConstHashtableImpl>::value, const_reference, reference>::type reference_type;
3957       Объявляет — reference_type r = *b;
3958       Вызывает this->priv_clone_front_in_bucket<reference_type>(bucket_number, r, hash_to_store, cloner)
3960     Вызывает rollback.release()
```

<a id="sym-1674907"></a>

## boost::intrusive::hashtable_impl::priv_clone_front_in_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3966 · function

```
void boost::intrusive::hashtable_impl::priv_clone_front_in_bucket(size_type const bucket_number,typename detail::identity<ValueReference>::type src_ref,std::size_t const hash_to_store,Cloner cloner)
```

AST · строки 3966–3981

```
3972 Объявляет — bucket_type &cur_bucket = this->priv_bucket(bucket_number);
3973 Объявляет — siterator const prev(cur_bucket.get_node_ptr());
3977 Объявляет — bool const next_is_in_group = optimize_multikey && !this->priv_bucket_empty(bucket_number) && this->priv_equal()( key_of_value()(src_ref) , key_of_value()(this->priv_value_from_siterator(++siterator(prev))));
3980 Вызывает this->priv_insert_equal_after_find(*cloner(src_ref), bucket_number, hash_to_store, prev, next_is_in_group)
```

<a id="sym-1674908"></a>

## boost::intrusive::hashtable_impl::priv_structural_clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 3984 · function

```
void boost::intrusive::hashtable_impl::priv_structural_clone_from(MaybeConstHashtableImpl & src,Cloner cloner,Disposer disposer)
```

AST · строки 3984–4018

```
3987 Объявляет — const size_type src_bucket_count = src.bucket_count();
3988 Объявляет — const size_type dst_bucket_count = this->bucket_count();
3989 Объявляет — size_type constructed = 0;
3990 Операция — typedef typename internal_type::template typeof_node_disposer<Disposer>::type NodeDisposer;
3991 Объявляет — NodeDisposer node_disp(disposer, &this->priv_value_traits());
3993 Объявляет — exception_bucket_disposer<bucket_type, slist_node_algorithms, NodeDisposer, size_type> rollback(this->priv_bucket(0), node_disp, constructed);
3996 Цикл — for( //"constructed" already initialized ; constructed < src_bucket_count ; ++constructed)
4000   Объявляет — const size_type new_n = (size_type)hash_to_bucket_split<power_2_buckets, incremental> (constructed, dst_bucket_count, this->split_count(), fastmod_buckets_t());
4002   Объявляет — bucket_type &src_b = src.priv_bucket(constructed);
4003   Цикл — for( siterator b(this->priv_bucket_lbegin(src_b)), e(this->priv_bucket_lend(src_b)); b != e; ++b)
4004     Операция — typedef typename detail::if_c <detail::is_const<MaybeConstHashtableImpl>::value, const_reference, reference>::type reference_type;
4006     Объявляет — reference_type r = this->priv_value_from_siterator(b);
4007     Вызывает this->priv_clone_front_in_bucket<reference_type> (new_n, r, this->priv_stored_hash(b, store_hash_t()), cloner)
4011 Записывает в this->priv_hasher() значение src.priv_hasher()
4012 Записывает в this->priv_equal() значение src.priv_equal()
4013 Вызывает rollback.release()
4014 Вызывает this->priv_size_count(src.priv_size_count())
4015 Вызывает this->split_count(dst_bucket_count)
4016 Вызывает this->priv_set_cache_bucket_num(0u)
4017 Вызывает this->priv_erasure_update_cache()
```

<a id="sym-1674909"></a>

## boost::intrusive::hashtable_impl::priv_insert_equal_after_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4020 · function

```
iterator boost::intrusive::hashtable_impl::priv_insert_equal_after_find(reference value,size_type bucket_num,std::size_t hash_value,siterator prev,bool const next_is_in_group)
```

AST · строки 4020–4036

```
4023 Объявляет — node_ptr n = this->priv_value_to_node_ptr(value);
4024 Вызывает node_functions_t::store_hash(n, hash_value, store_hash_t())
4026 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || slist_node_algorithms::unique(n))
4028 Вызывает group_functions_t::insert_in_group ( next_is_in_group ? dcast_bucket_ptr<node>((++siterator(prev)).pointed_node()) : n , n, optimize_multikey_t())
4032 Вызывает this->priv_insertion_update_cache(bucket_num)
4033 Вызывает this->priv_size_inc()
4034 Вызывает slist_node_algorithms::link_after(prev.pointed_node(), n)
4035 Возвращает this->build_iterator(siterator(n), this->priv_bucket_ptr(bucket_num))
```

<a id="sym-1674910"></a>

## boost::intrusive::hashtable_impl::priv_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4039 · function

```
siterator boost::intrusive::hashtable_impl::priv_find(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func,size_type & bucket_number,std::size_t & h,siterator & previt) const
```

AST · строки 4039–4062

```
4043 Записывает в h значение hash_func(key)
4045 Записывает в bucket_number значение this->priv_hash_to_nbucket(h)
4046 Объявляет — bucket_type& b = this->priv_bucket(bucket_number);
4047 Объявляет — siterator prev = this->sit_bbegin(b);
4048 Объявляет — siterator it = prev;
4049 Объявляет — siterator const endit = this->sit_end(b);
4051 Цикл с условием — while (++it != endit)
4052   Если (this->priv_is_value_equal_to_key (this->priv_value_from_siterator(it), h, key, equal_func, compare_hash_t()))
4054     Записывает в previt значение prev
4055     Возвращает it
4057   Вызывает (priv_go_to_last_in_group)(it, optimize_multikey_t())
4058   Записывает в prev значение it
4060 Записывает в previt значение b.get_node_ptr()
4061 Возвращает this->priv_end_sit()
```

<a id="sym-1674911"></a>

## boost::intrusive::hashtable_impl::priv_find_in_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4066 · function

```
siterator boost::intrusive::hashtable_impl::priv_find_in_bucket(bucket_type & b,const KeyType & key,KeyEqual equal_func,const std::size_t h) const
```

AST · строки 4066–4079

```
4069 Объявляет — siterator it(this->sit_begin(b));
4070 Объявляет — siterator const endit(this->sit_end(b));
4072 Цикл — for (; it != endit; (priv_go_to_last_in_group)(it, optimize_multikey_t()), ++it)
4073   Если (BOOST_LIKELY(this->priv_is_value_equal_to_key (this->priv_value_from_siterator(it), h, key, equal_func, compare_hash_t())))
4075     Возвращает it
4078 Возвращает this->priv_end_sit()
```

<a id="sym-1674912"></a>

## boost::intrusive::hashtable_impl::priv_is_value_equal_to_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4082 · function

```
bool boost::intrusive::hashtable_impl::priv_is_value_equal_to_key(const value_type & v,const std::size_t h,const KeyType & key,KeyEqual equal_func,detail::true_) const
```

AST · строки 4082–4084

```
4084 Возвращает this->priv_stored_or_compute_hash(v, store_hash_t()) == h && equal_func(key, key_of_value()(v))
```

<a id="sym-1674913"></a>

## boost::intrusive::hashtable_impl::priv_is_value_equal_to_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4087 · function

```
bool boost::intrusive::hashtable_impl::priv_is_value_equal_to_key(const value_type & v,const std::size_t,const KeyType & key,KeyEqual equal_func,detail::false_) const
```

AST · строки 4087–4089

```
4089 Возвращает equal_func(key, key_of_value()(v))
```

<a id="sym-1674914"></a>

## boost::intrusive::hashtable_impl::priv_go_to_last_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4092 · function

```
void boost::intrusive::hashtable_impl::priv_go_to_last_in_group(siterator & it_first_in_group,detail::true_)
```

Границы Ctags · строки 4092–4098

```
4095 Записывает в it_first_in_group значение (group_functions_t::get_last_in_group (dcast_bucket_ptr<node>(it_first_in_group.pointed_node()), optimize_multikey_t()))
```

<a id="sym-1674915"></a>

## boost::intrusive::hashtable_impl::priv_go_to_last_in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4101 · function

```
void boost::intrusive::hashtable_impl::priv_go_to_last_in_group(siterator,detail::false_)
```

Границы Ctags · строки 4101–4103

```
4103 Пустое тело функции.
```

<a id="sym-1674916"></a>

## boost::intrusive::hashtable_impl::priv_local_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4106 · function

```
std::pair<siterator,siterator> boost::intrusive::hashtable_impl::priv_local_equal_range(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func,size_type & found_bucket,size_type & cnt) const
```

AST с фрагментами · строки 4106–4150

```
4113 Объявляет — std::size_t internal_cnt = 0;
4116 Объявляет — siterator prev;
4117 Объявляет — size_type n_bucket;
4118 Объявляет — std::size_t h;
4119 Объявляет — std::pair<siterator, siterator> to_return ( this->priv_find(key, hash_func, equal_func, n_bucket, h, prev) , this->priv_end_sit());
4123 Если (to_return.first != to_return.second)
4124   Записывает в found_bucket значение n_bucket
4127   Объявляет — siterator it = to_return.first;
4128   Объявляет — siterator const bend = this->priv_bucket_lend(n_bucket);
4129   Вложенное определение — BOOST_IF_CONSTEXPR(optimize_multikey){
4137   Операция — else{ do { ++internal_cnt; //At least one is found ++it; } while(it != bend && this->priv_is_value_equal_to_key (this->priv_value_from_siterator(it), h, key, equal_func, compare_hash_t()))
4144   Если (it != bend)
4145     Записывает в to_return.second значение it
```

<a id="sym-1674917"></a>

## boost::intrusive::hashtable_impl::priv_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4161 · function

```
priv_equal_range_result boost::intrusive::hashtable_impl::priv_equal_range(const KeyType & key,KeyHasher hash_func,KeyEqual equal_func) const
```

AST · строки 4161–4201

```
4166 Объявляет — size_type n_bucket;
4167 Объявляет — size_type cnt;
4170 Объявляет — const std::pair<siterator, siterator> to_return (this->priv_local_equal_range(key, hash_func, equal_func, n_bucket, cnt));
4172 Объявляет — priv_equal_range_result r;
4173 Записывает в r.first значение to_return.first
4174 Записывает в r.second значение to_return.second
4178 Если (to_return.first == to_return.second)
4179   Записывает в r.bucket_first значение r.bucket_second = this->priv_invalid_bucket_ptr()
4181 Иначе
4181   Если (to_return.second != this->priv_end_sit())
4182     Записывает в r.bucket_first значение this->priv_bucket_ptr(n_bucket)
4184   Иначе
4185     Записывает в r.bucket_first значение this->priv_bucket_ptr(n_bucket)
4186     Объявляет — const size_type max_bucket = this->bucket_count();
4187     Тело цикла — do
4188       Операция — ++n_bucket
4187     Условие продолжения — (n_bucket != max_bucket && this->priv_bucket_empty(n_bucket))
4191     Если (n_bucket == max_bucket)
4192       Записывает в r.bucket_second значение this->priv_invalid_bucket_ptr()
4194     Иначе
4195       Записывает в r.bucket_second значение this->priv_bucket_ptr(n_bucket)
4196       Записывает в r.second значение siterator(r.bucket_second->begin_ptr())
4200 Возвращает r
```

<a id="sym-1674918"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4203 · function

```
size_type boost::intrusive::hashtable_impl::priv_get_bucket_num(const_iterator it)
```

AST · строки 4203–4204

```
4204 Возвращает this->priv_get_bucket_num(it, linear_buckets_t())
```

<a id="sym-1674919"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4206 · function

```
size_type boost::intrusive::hashtable_impl::priv_get_bucket_num(const_iterator it,detail::true_)
```

Границы Ctags · строки 4206–4207

```
4207 Возвращает size_type(it.get_bucket_ptr() - this->priv_bucket_pointer())
```

<a id="sym-1674920"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4209 · function

```
size_type boost::intrusive::hashtable_impl::priv_get_bucket_num(const_iterator it,detail::false_)
```

Границы Ctags · строки 4209–4210

```
4210 Возвращает this->priv_get_bucket_num_hash_dispatch(it.slist_it(), store_hash_t())
```

<a id="sym-1674921"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_num_hash_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4212 · function

```
size_type boost::intrusive::hashtable_impl::priv_get_bucket_num_hash_dispatch(siterator it,detail::true_)
```

Границы Ctags · строки 4212–4213

```
4213 Возвращает (size_type)this->priv_hash_to_nbucket(this->priv_stored_hash(it, store_hash_t()))
```

<a id="sym-1674922"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_num_hash_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4215 · function

```
size_type boost::intrusive::hashtable_impl::priv_get_bucket_num_hash_dispatch(siterator it,detail::false_)
```

Границы Ctags · строки 4215–4228

```
4217 Объявляет — const bucket_type &f = this->priv_bucket(0u);
4218 Объявляет — slist_node_ptr bb = group_functions_t::get_bucket_before_begin ( this->priv_bucket_lbbegin(0u).pointed_node() , this->priv_bucket_lbbegin(this->priv_usable_bucket_count() - 1u).pointed_node() , it.pointed_node() , optimize_multikey_t());
4225 Объявляет — const bucket_type &b = static_cast<const bucket_type&>(*bb);
4227 Возвращает static_cast<size_type>(&b - &f)
```

<a id="sym-1674923"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4231 · function

```
bucket_ptr boost::intrusive::hashtable_impl::priv_get_bucket_ptr(const_iterator it)
```

AST · строки 4231–4232

```
4232 Возвращает this->priv_get_bucket_ptr(it, linear_buckets_t())
```

<a id="sym-1674924"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4234 · function

```
bucket_ptr boost::intrusive::hashtable_impl::priv_get_bucket_ptr(const_iterator it,detail::true_)
```

Возвращает результат it.get_bucket_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4234–4235

```
4235 Возвращает it.get_bucket_ptr()
```

<a id="sym-1674925"></a>

## boost::intrusive::hashtable_impl::priv_get_bucket_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4237 · function

```
bucket_ptr boost::intrusive::hashtable_impl::priv_get_bucket_ptr(const_iterator it,detail::false_)
```

Границы Ctags · строки 4237–4238

```
4238 Возвращает this->priv_bucket_ptr(this->priv_get_bucket_num_hash_dispatch(it.slist_it(), store_hash_t()))
```

<a id="sym-1674926"></a>

## boost::intrusive::hashtable::hashtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4362 · function

```
boost::intrusive::hashtable::hashtable(const bucket_traits & b_traits,const hasher & hash_func=hasher (),const key_equal & equal_func=key_equal (),const value_traits & v_traits=value_traits ())
```

AST · строки 4362–4367

```
4366 Инициализирует — : Base(b_traits, hash_func, equal_func, v_traits)
4367 Пустое тело функции.
```

<a id="sym-1674927"></a>

## boost::intrusive::hashtable::hashtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4369 · function

```
boost::intrusive::hashtable::hashtable(BOOST_RV_REF (hashtable)x)
```

AST · строки 4369–4371

```
4370 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
4371 Пустое тело функции.
```

<a id="sym-1674928"></a>

## boost::intrusive::hashtable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4373 · function

```
hashtable & boost::intrusive::hashtable::operator =(BOOST_RV_REF (hashtable)x)
```

Границы Ctags с фрагментами · строки 4373–4374

```
4374 Возвращает static_cast<hashtable&>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1674929"></a>

## boost::intrusive::hashtable::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4377 · function

```
void boost::intrusive::hashtable::clone_from(const hashtable & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 4377–4378

```
4378 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1674930"></a>

## boost::intrusive::hashtable::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/hashtable.hpp, строка 4381 · function

```
void boost::intrusive::hashtable::clone_from(BOOST_RV_REF (hashtable)src,Cloner cloner,Disposer disposer)
```

AST · строки 4381–4382

```
4382 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1674931"></a>

## boost::intrusive::linear_slist_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 81 · prototype

```
void boost::intrusive::linear_slist_algorithms::init(node_ptr this_node)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs an non-used list element, putting the next
!   pointer to null:
!  <tt>NodeTraits::get_next(this_node) == node_ptr()</tt>
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674932"></a>

## boost::intrusive::linear_slist_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 92 · prototype

```
bool boost::intrusive::linear_slist_algorithms::unique(const_node_ptr this_node)
```

Комментарий исходника

```
! <b>Requires</b>: this_node must be in a circular list or be an empty circular list.
!
! <b>Effects</b>: Returns true is "this_node" is the only node of a circular list:
!  or it's a not inserted node:
!  <tt>return node_ptr() == NodeTraits::get_next(this_node) || NodeTraits::get_next(this_node) == this_node</tt>
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674933"></a>

## boost::intrusive::linear_slist_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 100 · prototype

```
bool boost::intrusive::linear_slist_algorithms::inited(const_node_ptr this_node)
```

Комментарий исходника

```
! <b>Effects</b>: Returns true is "this_node" has the same state as if
!  it was inited using "init(node_ptr)"
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674934"></a>

## boost::intrusive::linear_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 109 · prototype

```
void boost::intrusive::linear_slist_algorithms::unlink_after(node_ptr prev_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node must be in a circular list or be an empty circular list.
!
! <b>Effects</b>: Unlinks the next node of prev_node from the circular list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674935"></a>

## boost::intrusive::linear_slist_algorithms::unlink_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 119 · prototype

```
void boost::intrusive::linear_slist_algorithms::unlink_after(node_ptr prev_node,node_ptr last_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node and last_node must be in a circular list
!  or be an empty circular list.
!
! <b>Effects</b>: Unlinks the range (prev_node, last_node) from the linear list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674936"></a>

## boost::intrusive::linear_slist_algorithms::link_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 128 · prototype

```
void boost::intrusive::linear_slist_algorithms::link_after(node_ptr prev_node,node_ptr this_node)
```

Комментарий исходника

```
! <b>Requires</b>: prev_node must be a node of a linear list.
!
! <b>Effects</b>: Links this_node after prev_node in the linear list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674937"></a>

## boost::intrusive::linear_slist_algorithms::transfer_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 139 · prototype

```
void boost::intrusive::linear_slist_algorithms::transfer_after(node_ptr p,node_ptr b,node_ptr e)
```

Комментарий исходника

```
! <b>Requires</b>: b and e must be nodes of the same linear list or an empty range.
!   and p must be a node of a different linear list.
!
! <b>Effects</b>: Removes the nodes from (b, e] range from their linear list and inserts
!   them after p in p's linear list.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1674938"></a>

## boost::intrusive::linear_slist_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 154 · function

```
void boost::intrusive::linear_slist_algorithms::init_header(node_ptr this_node)
```

AST · строки 154–155

```
155 Вызывает NodeTraits::set_next(this_node, node_ptr())
```

<a id="sym-1674939"></a>

## boost::intrusive::linear_slist_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 164 · function

```
node_ptr boost::intrusive::linear_slist_algorithms::end_node(const_node_ptr)
```

Возвращает результат node_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–165

```
165 Возвращает node_ptr()
```

<a id="sym-1674940"></a>

## boost::intrusive::linear_slist_algorithms::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 172 · function

```
bool boost::intrusive::linear_slist_algorithms::is_empty(const_node_ptr this_node)
```

AST · строки 172–173

```
173 Возвращает !NodeTraits::get_next(this_node)
```

<a id="sym-1674941"></a>

## boost::intrusive::linear_slist_algorithms::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 180 · function

```
bool boost::intrusive::linear_slist_algorithms::is_sentinel(const_node_ptr this_node)
```

AST · строки 180–181

```
181 Возвращает NodeTraits::get_next(this_node) == this_node
```

<a id="sym-1674942"></a>

## boost::intrusive::linear_slist_algorithms::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 189 · function

```
void boost::intrusive::linear_slist_algorithms::set_sentinel(node_ptr this_node)
```

Передаёт управление NodeTraits::set_next с аргументами this_node, this_node. Сам вызов записан как отдельная инструкция.

AST · строки 189–190

```
190 Вызывает NodeTraits::set_next(this_node, this_node)
```

<a id="sym-1674943"></a>

## boost::intrusive::linear_slist_algorithms::get_previous_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 202 · function

```
node_ptr boost::intrusive::linear_slist_algorithms::get_previous_node(node_ptr prev_init_node,node_ptr this_node)
```

Возвращает результат base_t::get_previous_node с аргументами prev_init_node, this_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–203

```
203 Возвращает base_t::get_previous_node(prev_init_node, this_node)
```

<a id="sym-1674944"></a>

## boost::intrusive::linear_slist_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 213 · function

```
std::size_t boost::intrusive::linear_slist_algorithms::count(const_node_ptr this_node)
```

AST · строки 213–222

```
215 Объявляет — std::size_t result = 0;
216 Объявляет — const_node_ptr p = this_node;
217 Тело цикла — do
218   Записывает в p значение NodeTraits::get_next(p)
219   Операция — ++result
217 Условие продолжения — (p)
221 Возвращает result
```

<a id="sym-1674945"></a>

## boost::intrusive::linear_slist_algorithms::swap_trailing_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 233 · function

```
void boost::intrusive::linear_slist_algorithms::swap_trailing_nodes(node_ptr this_node,node_ptr other_node)
```

AST · строки 233–239

```
235 Объявляет — node_ptr this_nxt = NodeTraits::get_next(this_node);
236 Объявляет — node_ptr other_nxt = NodeTraits::get_next(other_node);
237 Вызывает NodeTraits::set_next(this_node, other_nxt)
238 Вызывает NodeTraits::set_next(other_node, this_nxt)
```

<a id="sym-1674946"></a>

## boost::intrusive::linear_slist_algorithms::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 248 · function

```
node_ptr boost::intrusive::linear_slist_algorithms::reverse(node_ptr p)
```

AST · строки 248–261

```
250 Если (!p)
250   Возвращает node_ptr()
251 Объявляет — node_ptr i = NodeTraits::get_next(p);
252 Объявляет — node_ptr first(p);
253 Цикл с условием — while(i)
254   Объявляет — node_ptr nxti(NodeTraits::get_next(i));
255   Вызывает base_t::unlink_after(p)
256   Вызывает NodeTraits::set_next(i, first)
257   Записывает в first значение i
258   Записывает в i значение nxti
260 Возвращает first
```

<a id="sym-1674947"></a>

## boost::intrusive::linear_slist_algorithms::move_first_n_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 271 · function

```
node_pair boost::intrusive::linear_slist_algorithms::move_first_n_backwards(node_ptr p,std::size_t n)
```

AST · строки 271–316

```
273 Объявляет — node_pair ret;
275 Если (!n || !p || !NodeTraits::get_next(p))
276   Возвращает ret
279 Объявляет — node_ptr first = p;
280 Объявляет — bool end_found = false;
281 Объявляет — node_ptr new_last = node_ptr();
282 Объявляет — node_ptr old_last = node_ptr();
288 Цикл — for(std::size_t i = 1; i <= n; ++i)
289   Записывает в new_last значение first
290   Записывает в first значение NodeTraits::get_next(first)
291   Если (first == node_ptr())
293     Обновляет n операцией %= с i
294     Если (!n)
294       Возвращает ret
295     Записывает в old_last значение new_last
296     Записывает в i значение 0
298     Записывает в first значение p
300     Записывает в end_found значение true
306 Если (!end_found)
307   Записывает в old_last значение base_t::get_previous_node(first, node_ptr())
311 Вызывает NodeTraits::set_next(old_last, p)
312 Вызывает NodeTraits::set_next(new_last, node_ptr())
313 Записывает в ret.first значение first
314 Записывает в ret.second значение new_last
315 Возвращает ret
```

<a id="sym-1674948"></a>

## boost::intrusive::linear_slist_algorithms::move_first_n_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 326 · function

```
node_pair boost::intrusive::linear_slist_algorithms::move_first_n_forward(node_ptr p,std::size_t n)
```

AST · строки 326–370

```
328 Объявляет — node_pair ret;
330 Если (!n || !p || !NodeTraits::get_next(p))
331   Возвращает ret
333 Объявляет — node_ptr first = p;
338 Объявляет — node_ptr old_last(first), next_to_it, new_last(p);
339 Объявляет — std::size_t distance = 1;
340 Цикл с условием — while(!!(next_to_it = node_traits::get_next(old_last)))
341   Если (distance++ > n)
342     Записывает в new_last значение node_traits::get_next(new_last)
343   Записывает в old_last значение next_to_it
347 Если (distance <= n)
350   Объявляет — std::size_t new_before_last_pos = (distance - (n % distance))% distance;
352   Если (!new_before_last_pos)
353     Возвращает ret
355   Цикл — for( new_last = p ; --new_before_last_pos ; new_last = node_traits::get_next(new_last))
363 Объявляет — node_ptr new_first(node_traits::get_next(new_last));
365 Вызывает NodeTraits::set_next(old_last, p)
366 Вызывает NodeTraits::set_next(new_last, node_ptr())
367 Записывает в ret.first значение new_first
368 Записывает в ret.second значение new_last
369 Возвращает ret
```

<a id="sym-1674949"></a>

## boost::intrusive::linear_slist_algorithms::transfer_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 379 · function

```
void boost::intrusive::linear_slist_algorithms::transfer_after(node_ptr p,node_ptr other)
```

AST · строки 379–388

```
381 Если ((is_empty)(p))
382   Вызывает (swap_trailing_nodes)(p, other)
384 Иначе
385   Объявляет — node_ptr other_last((get_previous_node)(other, node_ptr()));
386   Вызывает base_t::transfer_after(p, other, other_last)
```

<a id="sym-1674950"></a>

## boost::intrusive::linear_slist_algorithms::detach_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/linear_slist_algorithms.hpp, строка 403 · function

```
std::size_t boost::intrusive::linear_slist_algorithms::detach_and_dispose(node_ptr p,Disposer disposer)
```

AST · строки 403–404

```
404 Возвращает base_t::unlink_after_and_dispose(p, node_ptr(), disposer)
```

<a id="sym-1674951"></a>

## boost::intrusive::list_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 120 · prototype

```
boost::intrusive::list_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE(list_impl) const
```

[Одноимённые определения макроса](macros.md#macro-105)

Комментарий исходника

```
noncopyable
```

<a id="sym-1674952"></a>

## boost::intrusive::list_impl::get_root_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 129 · function

```
node_ptr boost::intrusive::list_impl::get_root_node()
```

Возвращает результат data_.root_plus_size_.m_header.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–130

```
130 Возвращает data_.root_plus_size_.m_header.get_node()
```

<a id="sym-1674953"></a>

## boost::intrusive::list_impl::get_root_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 132 · function

```
const_node_ptr boost::intrusive::list_impl::get_root_node() const
```

Возвращает результат data_.root_plus_size_.m_header.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–133

```
133 Возвращает data_.root_plus_size_.m_header.get_node()
```

<a id="sym-1674954"></a>

## boost::intrusive::list_impl::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 143 · function

```
boost::intrusive::list_impl::data_t::data_t(const value_traits & val_traits)
```

AST · строки 143–145

```
144 Инициализирует — : value_traits(val_traits)
145 Пустое тело функции.
```

<a id="sym-1674955"></a>

## boost::intrusive::list_impl::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 150 · function

```
size_traits & boost::intrusive::list_impl::priv_size_traits()
```

Границы Ctags · строки 150–151

```
151 Возвращает data_.root_plus_size_
```

<a id="sym-1674956"></a>

## boost::intrusive::list_impl::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 153 · function

```
const size_traits & boost::intrusive::list_impl::priv_size_traits() const
```

Границы Ctags · строки 153–154

```
154 Возвращает data_.root_plus_size_
```

<a id="sym-1674957"></a>

## boost::intrusive::list_impl::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 156 · function

```
const value_traits & boost::intrusive::list_impl::priv_value_traits() const
```

Границы Ctags · строки 156–157

```
157 Возвращает data_
```

<a id="sym-1674958"></a>

## boost::intrusive::list_impl::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 159 · function

```
value_traits & boost::intrusive::list_impl::priv_value_traits()
```

Границы Ctags · строки 159–160

```
160 Возвращает data_
```

<a id="sym-1674959"></a>

## boost::intrusive::list_impl::priv_value_traits_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 165 · function

```
const_value_traits_ptr boost::intrusive::list_impl::priv_value_traits_ptr() const
```

AST · строки 165–166

```
166 Возвращает pointer_traits<const_value_traits_ptr>::pointer_to(this->priv_value_traits())
```

<a id="sym-1674960"></a>

## boost::intrusive::list_impl::list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 178 · function

```
boost::intrusive::list_impl::list_impl()
```

AST · строки 178–183

```
179 Инициализирует — : data_(value_traits())
181 Вызывает this->priv_size_traits().set_size(size_type(0))
182 Вызывает node_algorithms::init_header(this->get_root_node())
```

<a id="sym-1674961"></a>

## boost::intrusive::list_impl::list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 191 · function

```
boost::intrusive::list_impl::list_impl(const value_traits & v_traits)
```

AST · строки 191–196

```
192 Инициализирует — : data_(v_traits)
194 Вызывает this->priv_size_traits().set_size(size_type(0))
195 Вызывает node_algorithms::init_header(this->get_root_node())
```

<a id="sym-1674962"></a>

## boost::intrusive::list_impl::list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 207 · function

```
boost::intrusive::list_impl::list_impl(Iterator b,Iterator e,const value_traits & v_traits=value_traits ())
```

AST · строки 207–215

```
208 Инициализирует — : data_(v_traits)
211 Вызывает this->priv_size_traits().set_size(size_type(0))
212 Вызывает node_algorithms::init_header(this->get_root_node())
214 Вызывает this->insert(this->cend(), b, e)
```

<a id="sym-1674963"></a>

## boost::intrusive::list_impl::list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 226 · function

```
boost::intrusive::list_impl::list_impl(BOOST_RV_REF (list_impl)x)
```

Границы Ctags · строки 226–233

```
229 Вызывает this->priv_size_traits().set_size(size_type(0))
230 Вызывает node_algorithms::init_header(this->get_root_node())
232 Вызывает this->swap(x)
```

<a id="sym-1674964"></a>

## boost::intrusive::list_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 237 · function

```
list_impl & boost::intrusive::list_impl::operator =(BOOST_RV_REF (list_impl)x)
```

Границы Ctags · строки 237–238

```
238 Вызывает this->swap(x)
238 Возвращает *this
```

<a id="sym-1674965"></a>

## boost::intrusive::list_impl::~list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 251 · function

```
boost::intrusive::list_impl::~list_impl()
```

AST · строки 251–257

```
253 Вложенное определение — BOOST_IF_CONSTEXPR(is_safe_autounlink<ValueTraits::link_mode>::value){
```

<a id="sym-1674966"></a>

## boost::intrusive::list_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 269 · function

```
void boost::intrusive::list_impl::push_back(reference value)
```

AST · строки 269–275

```
271 Объявляет — node_ptr to_insert = priv_value_traits().to_node_ptr(value);
272 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(to_insert))
273 Вызывает node_algorithms::link_before(this->get_root_node(), to_insert)
274 Вызывает this->priv_size_traits().increment()
```

<a id="sym-1674967"></a>

## boost::intrusive::list_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 287 · function

```
void boost::intrusive::list_impl::push_front(reference value)
```

AST · строки 287–293

```
289 Объявляет — node_ptr to_insert = priv_value_traits().to_node_ptr(value);
290 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(to_insert))
291 Вызывает node_algorithms::link_before(node_traits::get_next(this->get_root_node()), to_insert)
292 Вызывает this->priv_size_traits().increment()
```

<a id="sym-1674968"></a>

## boost::intrusive::list_impl::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 303 · function

```
void boost::intrusive::list_impl::pop_back()
```

Границы Ctags · строки 303–304

```
304 Возвращает this->pop_back_and_dispose(detail::null_disposer())
```

<a id="sym-1674969"></a>

## boost::intrusive::list_impl::pop_back_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 318 · function

```
void boost::intrusive::list_impl::pop_back_and_dispose(Disposer disposer)
```

AST с фрагментами · строки 318–326

```
320 Объявляет — node_ptr to_erase = node_traits::get_previous(this->get_root_node());
321 Вызывает node_algorithms::unlink(to_erase)
322 Вызывает this->priv_size_traits().decrement()
323 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
324 Вызывает node_algorithms::init(to_erase)
325 Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
```

<a id="sym-1674970"></a>

## boost::intrusive::list_impl::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 336 · function

```
void boost::intrusive::list_impl::pop_front()
```

Границы Ctags · строки 336–337

```
337 Возвращает this->pop_front_and_dispose(detail::null_disposer())
```

<a id="sym-1674971"></a>

## boost::intrusive::list_impl::pop_front_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 351 · function

```
void boost::intrusive::list_impl::pop_front_and_dispose(Disposer disposer)
```

AST с фрагментами · строки 351–359

```
353 Объявляет — node_ptr to_erase = node_traits::get_next(this->get_root_node());
354 Вызывает node_algorithms::unlink(to_erase)
355 Вызывает this->priv_size_traits().decrement()
356 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
357 Вызывает node_algorithms::init(to_erase)
358 Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
```

<a id="sym-1674972"></a>

## boost::intrusive::list_impl::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 366 · function

```
reference boost::intrusive::list_impl::front()
```

Границы Ctags · строки 366–367

```
367 Возвращает *priv_value_traits().to_value_ptr(node_traits::get_next(this->get_root_node()))
```

<a id="sym-1674973"></a>

## boost::intrusive::list_impl::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 374 · function

```
const_reference boost::intrusive::list_impl::front() const
```

Границы Ctags · строки 374–375

```
375 Возвращает *priv_value_traits().to_value_ptr(node_traits::get_next(this->get_root_node()))
```

<a id="sym-1674974"></a>

## boost::intrusive::list_impl::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 382 · function

```
reference boost::intrusive::list_impl::back()
```

Границы Ctags · строки 382–383

```
383 Возвращает *priv_value_traits().to_value_ptr(node_traits::get_previous(this->get_root_node()))
```

<a id="sym-1674975"></a>

## boost::intrusive::list_impl::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 390 · function

```
const_reference boost::intrusive::list_impl::back() const
```

Границы Ctags · строки 390–391

```
391 Возвращает *priv_value_traits().to_value_ptr(detail::uncast(node_traits::get_previous(this->get_root_node())))
```

<a id="sym-1674976"></a>

## boost::intrusive::list_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 398 · function

```
iterator boost::intrusive::list_impl::begin()
```

Границы Ctags · строки 398–399

```
399 Возвращает iterator(node_traits::get_next(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1674977"></a>

## boost::intrusive::list_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 406 · function

```
const_iterator boost::intrusive::list_impl::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–407

```
407 Возвращает this->cbegin()
```

<a id="sym-1674978"></a>

## boost::intrusive::list_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 414 · function

```
const_iterator boost::intrusive::list_impl::cbegin() const
```

AST · строки 414–415

```
415 Возвращает const_iterator(node_traits::get_next(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1674979"></a>

## boost::intrusive::list_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 422 · function

```
iterator boost::intrusive::list_impl::end()
```

Границы Ctags · строки 422–423

```
423 Возвращает iterator(this->get_root_node(), this->priv_value_traits_ptr())
```

<a id="sym-1674980"></a>

## boost::intrusive::list_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 430 · function

```
const_iterator boost::intrusive::list_impl::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 430–431

```
431 Возвращает this->cend()
```

<a id="sym-1674981"></a>

## boost::intrusive::list_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 438 · function

```
const_iterator boost::intrusive::list_impl::cend() const
```

Границы Ctags · строки 438–439

```
439 Возвращает const_iterator(detail::uncast(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1674982"></a>

## boost::intrusive::list_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 447 · function

```
reverse_iterator boost::intrusive::list_impl::rbegin()
```

Границы Ctags · строки 447–448

```
448 Возвращает reverse_iterator(this->end())
```

<a id="sym-1674983"></a>

## boost::intrusive::list_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 456 · function

```
const_reverse_iterator boost::intrusive::list_impl::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–457

```
457 Возвращает this->crbegin()
```

<a id="sym-1674984"></a>

## boost::intrusive::list_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 465 · function

```
const_reverse_iterator boost::intrusive::list_impl::crbegin() const
```

AST · строки 465–466

```
466 Возвращает const_reverse_iterator(end())
```

<a id="sym-1674985"></a>

## boost::intrusive::list_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 474 · function

```
reverse_iterator boost::intrusive::list_impl::rend()
```

Границы Ctags · строки 474–475

```
475 Возвращает reverse_iterator(begin())
```

<a id="sym-1674986"></a>

## boost::intrusive::list_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 483 · function

```
const_reverse_iterator boost::intrusive::list_impl::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 483–484

```
484 Возвращает this->crend()
```

<a id="sym-1674987"></a>

## boost::intrusive::list_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 492 · function

```
const_reverse_iterator boost::intrusive::list_impl::crend() const
```

Границы Ctags · строки 492–493

```
493 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1674988"></a>

## boost::intrusive::list_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 504 · function

```
BOOST_INTRUSIVE_NO_DANGLING list_impl & boost::intrusive::list_impl::container_from_end_iterator(iterator end_iterator)
```

Возвращает результат list_impl::priv_container_from_end_iterator с аргументами end_iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 504–505

```
505 Возвращает list_impl::priv_container_from_end_iterator(end_iterator)
```

<a id="sym-1674989"></a>

## boost::intrusive::list_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 516 · function

```
BOOST_INTRUSIVE_NO_DANGLING const list_impl & boost::intrusive::list_impl::container_from_end_iterator(const_iterator end_iterator)
```

Возвращает результат list_impl::priv_container_from_end_iterator с аргументами end_iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 516–517

```
517 Возвращает list_impl::priv_container_from_end_iterator(end_iterator)
```

<a id="sym-1674990"></a>

## boost::intrusive::list_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 527 · function

```
size_type boost::intrusive::list_impl::size() const
```

Границы Ctags с фрагментами · строки 527–533

```
529 Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
530 Возвращает this->priv_size_traits().get_size()
531 Объявляет — else return node_algorithms::count(this->get_root_node())
532 Операция — - 1
```

<a id="sym-1674991"></a>

## boost::intrusive::list_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 542 · function

```
bool boost::intrusive::list_impl::empty() const
```

Границы Ctags · строки 542–543

```
543 Возвращает node_algorithms::unique(this->get_root_node())
```

<a id="sym-1674992"></a>

## boost::intrusive::list_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 552 · function

```
void boost::intrusive::list_impl::swap(list_impl & other)
```

AST · строки 552–556

```
554 Вызывает node_algorithms::swap_nodes(this->get_root_node(), other.get_root_node())
555 Вызывает this->priv_size_traits().swap(other.priv_size_traits())
```

<a id="sym-1674993"></a>

## boost::intrusive::list_impl::shift_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 567 · function

```
void boost::intrusive::list_impl::shift_backwards(size_type n=1)
```

AST · строки 567–568

```
568 Вызывает node_algorithms::move_forward(this->get_root_node(), n)
```

<a id="sym-1674994"></a>

## boost::intrusive::list_impl::shift_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 579 · function

```
void boost::intrusive::list_impl::shift_forward(size_type n=1)
```

AST · строки 579–580

```
580 Вызывает node_algorithms::move_backwards(this->get_root_node(), n)
```

<a id="sym-1674995"></a>

## boost::intrusive::list_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 594 · function

```
iterator boost::intrusive::list_impl::erase(const_iterator i)
```

AST · строки 594–595

```
595 Возвращает this->erase_and_dispose(i, detail::null_disposer())
```

<a id="sym-1674996"></a>

## boost::intrusive::list_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 612 · function

```
iterator boost::intrusive::list_impl::erase(const_iterator b,const_iterator e)
```

Границы Ctags с фрагментами · строки 612–621

```
614 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink || constant_time_size)
615 Возвращает this->erase_and_dispose(b, e, detail::null_disposer())
617 Операция — else{ node_algorithms::unlink(b.pointed_node(), e.pointed_node())
619 Возвращает e.unconst()
```

<a id="sym-1674997"></a>

## boost::intrusive::list_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 639 · function

```
iterator boost::intrusive::list_impl::erase(const_iterator b,const_iterator e,size_type n)
```

AST с фрагментами · строки 639–653

```
641 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_algorithms::distance(b.pointed_node(), e.pointed_node()) == n)
642 Операция — (void)n
643 Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
646 Операция — else{ BOOST_IF_CONSTEXPR(constant_time_size){ this->priv_size_traits().decrease(n); } node_algorithms::unlink(b.pointed_node(), e.pointed_node())
651 Возвращает e.unconst()
```

<a id="sym-1674998"></a>

## boost::intrusive::list_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 670 · function

```
iterator boost::intrusive::list_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

AST с фрагментами · строки 670–680

```
672 Объявляет — node_ptr to_erase(i.pointed_node());
673 Операция — ++i
674 Вызывает node_algorithms::unlink(to_erase)
675 Вызывает this->priv_size_traits().decrement()
676 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
677 Вызывает node_algorithms::init(to_erase)
678 Вызывает disposer(this->priv_value_traits().to_value_ptr(to_erase))
679 Возвращает i.unconst()
```

<a id="sym-1674999"></a>

## boost::intrusive::list_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 684 · function

```
iterator boost::intrusive::list_impl::erase_and_dispose(iterator i,Disposer disposer)
```

AST · строки 684–685

```
685 Возвращает this->erase_and_dispose(const_iterator(i), disposer)
```

<a id="sym-1675000"></a>

## boost::intrusive::list_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 703 · function

```
iterator boost::intrusive::list_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

AST с фрагментами · строки 703–716

```
705 Объявляет — node_ptr bp(b.pointed_node()), ep(e.pointed_node());
706 Вызывает node_algorithms::unlink(bp, ep)
707 Цикл с условием — while(bp != ep)
708   Объявляет — node_ptr to_erase(bp);
709   Записывает в bp значение node_traits::get_next(bp)
710   Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
711   Вызывает node_algorithms::init(to_erase)
712   Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
713   Вызывает this->priv_size_traits().decrement()
715 Возвращает e.unconst()
```

