# Записи 1743001–1744000

[По модулям](README.md) · [Предыдущий том](symbols-1743.md) · [Следующий том](symbols-1745.md)

<a id="sym-1743001"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1276 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_case(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1276–1283

```
1278 Объявляет — saved_change_case* pmp = static_cast<saved_change_case*>(m_backup_state);
1279 Записывает в icase значение pmp->icase
1280 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1281 Записывает в m_backup_state значение pmp
1282 Возвращает true
```

<a id="sym-1743002"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1286 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_paren(bool have_match)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST с фрагментами · строки 1286–1306

```
1288 Объявляет — saved_matched_paren<BidiIterator>* pmp = static_cast<saved_matched_paren<BidiIterator>*>(m_backup_state);
1290 Если (!have_match)
1292   Вызывает m_presult->set_first(pmp->sub.first, pmp->index, pmp->index == 0)
1293   Вызывает m_presult->set_second(pmp->sub.second, pmp->index, pmp->sub.matched, pmp->index == 0)
1295 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
1299   Объявляет — else if(pmp->sub.matched && (match_extra & m_match_flags))
1300   Вызывает ((*m_presult)[pmp->index]).get_captures().push_back(pmp->sub)
1303 Записывает в m_backup_state значение pmp+1
1304 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp)
1305 Возвращает true
```

<a id="sym-1743003"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1309 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_stopper(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1309–1314

```
1311 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1312 Записывает в pstate значение 0
1313 Возвращает false
```

<a id="sym-1743004"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1317 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_assertion(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1317–1328

```
1319 Объявляет — saved_assertion<BidiIterator>* pmp = static_cast<saved_assertion<BidiIterator>*>(m_backup_state);
1320 Записывает в pstate значение pmp->pstate
1321 Записывает в position значение pmp->position
1322 Объявляет — bool result = (r == pmp->positive);
1323 Записывает в m_recursive_result значение pmp->positive ? r : !r
1324 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1325 Записывает в m_backup_state значение pmp
1326 Записывает в m_unwound_lookahead значение true
1327 Возвращает !result
```

<a id="sym-1743005"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1331 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_alt(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1331–1343

```
1333 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
1334 Если (!r)
1336   Записывает в pstate значение pmp->pstate
1337   Записывает в position значение pmp->position
1339 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1340 Записывает в m_backup_state значение pmp
1341 Записывает в m_unwound_alt значение !r
1342 Возвращает r
```

<a id="sym-1743006"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1346 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_repeater_counter(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1346–1352

```
1348 Объявляет — saved_repeater<BidiIterator>* pmp = static_cast<saved_repeater<BidiIterator>*>(m_backup_state);
1349 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1350 Записывает в m_backup_state значение pmp
1351 Возвращает true
```

<a id="sym-1743007"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1355 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_extra_block(bool)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1355–1365

```
1357 Операция — ++used_block_count
1358 Объявляет — saved_extra_block* pmp = static_cast<saved_extra_block*>(m_backup_state);
1359 Объявляет — void* condemmed = m_stack_base;
1360 Записывает в m_stack_base значение pmp->base
1361 Записывает в m_backup_state значение pmp->end
1362 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp)
1363 Вызывает put_mem_block(condemmed)
1364 Возвращает true
```

<a id="sym-1743008"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1368 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::destroy_single_repeat()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1368–1373

```
1370 Объявляет — saved_single_repeat<BidiIterator>* p = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1371 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(p++)
1372 Записывает в m_backup_state значение p
```

<a id="sym-1743009"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1376 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_greedy_single_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1376–1422

```
1378 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1381 Если (r)
1383   Вызывает destroy_single_repeat()
1384   Возвращает true
1387 Объявляет — const re_repeat* rep = pmp->rep;
1388 Объявляет — std::size_t count = pmp->count;
1389 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1390 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1392 Обновляет count операцией -= с rep->min
1394 Если ((m_match_flags & match_partial) && (position == last))
1395   Записывает в m_has_partial_match значение true
1397 Вызывает BOOST_REGEX_ASSERT(count)
1398 Записывает в position значение pmp->last_position
1401 Тело цикла — do
1403   Операция — --position
1404   Операция — --count
1405   Операция — ++state_count
1401 Условие продолжения — (count && !can_start(*position, rep->_map, mask_skip))
1409 Если (count == 0)
1411   Вызывает destroy_single_repeat()
1412   Если (!can_start(*position, rep->_map, mask_skip))
1413     Возвращает true
1415 Иначе
1417   Записывает в pmp->count значение count + rep->min
1418   Записывает в pmp->last_position значение position
1420 Записывает в pstate значение rep->alt.p
1421 Возвращает false
```

<a id="sym-1743010"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1425 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_slow_dot_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1425–1486

```
1427 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1430 Если (r)
1432   Вызывает destroy_single_repeat()
1433   Возвращает true
1436 Объявляет — const re_repeat* rep = pmp->rep;
1437 Объявляет — std::size_t count = pmp->count;
1438 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_dot_rep)
1439 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1440 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1441 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_wild)
1443 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1444 Записывает в pstate значение rep->next.p
1445 Записывает в position значение pmp->last_position
1447 Если (position != last)
1450   Тело цикла — do
1452     Если (!match_wild())
1455       Вызывает destroy_single_repeat()
1456       Возвращает true
1458     Операция — ++count
1459     Операция — ++state_count
1460     Записывает в pstate значение rep->next.p
1450   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1463 Если (position == last)
1466   Вызывает destroy_single_repeat()
1467   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1468     Записывает в m_has_partial_match значение true
1469   Если (0 == (rep->can_be_null & mask_skip))
1470     Возвращает true
1472 Иначе
1472   Если (count == rep->max)
1475     Вызывает destroy_single_repeat()
1476     Если (!can_start(*position, rep->_map, mask_skip))
1477       Возвращает true
1479   Иначе
1481     Записывает в pmp->count значение count
1482     Записывает в pmp->last_position значение position
1484 Записывает в pstate значение rep->alt.p
1485 Возвращает false
```

<a id="sym-1743011"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1489 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_fast_dot_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1489–1543

```
1491 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1494 Если (r)
1496   Вызывает destroy_single_repeat()
1497   Возвращает true
1500 Объявляет — const re_repeat* rep = pmp->rep;
1501 Объявляет — std::size_t count = pmp->count;
1503 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1504 Записывает в position значение pmp->last_position
1505 Если (position != last)
1509   Тело цикла — do
1511     Операция — ++position
1512     Операция — ++count
1513     Операция — ++state_count
1509   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1518 Если ((rep->leading) && (count < rep->max))
1519   Записывает в restart значение position
1520 Если (position == last)
1523   Вызывает destroy_single_repeat()
1524   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1525     Записывает в m_has_partial_match значение true
1526   Если (0 == (rep->can_be_null & mask_skip))
1527     Возвращает true
1529 Иначе
1529   Если (count == rep->max)
1532     Вызывает destroy_single_repeat()
1533     Если (!can_start(*position, rep->_map, mask_skip))
1534       Возвращает true
1536   Иначе
1538     Записывает в pmp->count значение count
1539     Записывает в pmp->last_position значение position
1541 Записывает в pstate значение rep->alt.p
1542 Возвращает false
```

<a id="sym-1743012"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1546 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_char_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1546–1612

```
1548 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1551 Если (r)
1553   Вызывает destroy_single_repeat()
1554   Возвращает true
1557 Объявляет — const re_repeat* rep = pmp->rep;
1558 Объявляет — std::size_t count = pmp->count;
1559 Записывает в pstate значение rep->next.p
1560 Объявляет — const char_type what = *reinterpret_cast<const char_type*>(static_cast<const re_literal*>(pstate) + 1);
1561 Записывает в position значение pmp->last_position
1563 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_char_rep)
1564 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1565 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1566 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_literal)
1567 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1569 Если (position != last)
1572   Тело цикла — do
1574     Если (traits_inst.translate(*position, icase) != what)
1577       Вызывает destroy_single_repeat()
1578       Возвращает true
1580     Операция — ++count
1581     Операция — ++ position
1582     Операция — ++state_count
1583     Записывает в pstate значение rep->next.p
1572   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1587 Если ((rep->leading) && (count < rep->max))
1588   Записывает в restart значение position
1589 Если (position == last)
1592   Вызывает destroy_single_repeat()
1593   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1594     Записывает в m_has_partial_match значение true
1595   Если (0 == (rep->can_be_null & mask_skip))
1596     Возвращает true
1598 Иначе
1598   Если (count == rep->max)
1601     Вызывает destroy_single_repeat()
1602     Если (!can_start(*position, rep->_map, mask_skip))
1603       Возвращает true
1605   Иначе
1607     Записывает в pmp->count значение count
1608     Записывает в pmp->last_position значение position
1610 Записывает в pstate значение rep->alt.p
1611 Возвращает false
```

<a id="sym-1743013"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1615 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_short_set_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1615–1681

```
1617 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1620 Если (r)
1622   Вызывает destroy_single_repeat()
1623   Возвращает true
1626 Объявляет — const re_repeat* rep = pmp->rep;
1627 Объявляет — std::size_t count = pmp->count;
1628 Записывает в pstate значение rep->next.p
1629 Объявляет — const unsigned char* map = static_cast<const re_set*>(rep->next.p)->_map;
1630 Записывает в position значение pmp->last_position
1632 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_short_set_rep)
1633 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1634 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1635 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_set)
1636 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1638 Если (position != last)
1641   Тело цикла — do
1643     Если (!map[static_cast<unsigned char>(traits_inst.translate(*position, icase))])
1646       Вызывает destroy_single_repeat()
1647       Возвращает true
1649     Операция — ++count
1650     Операция — ++ position
1651     Операция — ++state_count
1652     Записывает в pstate значение rep->next.p
1641   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1656 Если ((rep->leading) && (count < rep->max))
1657   Записывает в restart значение position
1658 Если (position == last)
1661   Вызывает destroy_single_repeat()
1662   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1663     Записывает в m_has_partial_match значение true
1664   Если (0 == (rep->can_be_null & mask_skip))
1665     Возвращает true
1667 Иначе
1667   Если (count == rep->max)
1670     Вызывает destroy_single_repeat()
1671     Если (!can_start(*position, rep->_map, mask_skip))
1672       Возвращает true
1674   Иначе
1676     Записывает в pmp->count значение count
1677     Записывает в pmp->last_position значение position
1679 Записывает в pstate значение rep->alt.p
1680 Возвращает false
```

<a id="sym-1743014"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1684 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_long_set_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1684–1751

```
1686 Операция — typedef typename traits::char_class_type m_type;
1687 Объявляет — saved_single_repeat<BidiIterator>* pmp = static_cast<saved_single_repeat<BidiIterator>*>(m_backup_state);
1690 Если (r)
1692   Вызывает destroy_single_repeat()
1693   Возвращает true
1696 Объявляет — const re_repeat* rep = pmp->rep;
1697 Объявляет — std::size_t count = pmp->count;
1698 Записывает в pstate значение rep->next.p
1699 Объявляет — const re_set_long<m_type>* set = static_cast<const re_set_long<m_type>*>(pstate);
1700 Записывает в position значение pmp->last_position
1702 Вызывает BOOST_REGEX_ASSERT(rep->type == syntax_element_long_set_rep)
1703 Вызывает BOOST_REGEX_ASSERT(rep->next.p != 0)
1704 Вызывает BOOST_REGEX_ASSERT(rep->alt.p != 0)
1705 Вызывает BOOST_REGEX_ASSERT(rep->next.p->type == syntax_element_long_set)
1706 Вызывает BOOST_REGEX_ASSERT(count < rep->max)
1708 Если (position != last)
1711   Тело цикла — do
1713     Если (position == re_is_set_member(position, last, set, re.get_data(), icase))
1716       Вызывает destroy_single_repeat()
1717       Возвращает true
1719     Операция — ++position
1720     Операция — ++count
1721     Операция — ++state_count
1722     Записывает в pstate значение rep->next.p
1711   Условие продолжения — ((count < rep->max) && (position != last) && !can_start(*position, rep->_map, mask_skip))
1726 Если ((rep->leading) && (count < rep->max))
1727   Записывает в restart значение position
1728 Если (position == last)
1731   Вызывает destroy_single_repeat()
1732   Если ((m_match_flags & match_partial) && (position == last) && (position != search_base))
1733     Записывает в m_has_partial_match значение true
1734   Если (0 == (rep->can_be_null & mask_skip))
1735     Возвращает true
1737 Иначе
1737   Если (count == rep->max)
1740     Вызывает destroy_single_repeat()
1741     Если (!can_start(*position, rep->_map, mask_skip))
1742       Возвращает true
1744   Иначе
1746     Записывает в pmp->count значение count
1747     Записывает в pmp->last_position значение position
1749 Записывает в pstate значение rep->alt.p
1750 Возвращает false
```

<a id="sym-1743015"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1754 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_non_greedy_repeat(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1754–1766

```
1756 Объявляет — saved_position<BidiIterator>* pmp = static_cast<saved_position<BidiIterator>*>(m_backup_state);
1757 Если (!r)
1759   Записывает в position значение pmp->position
1760   Записывает в pstate значение pmp->pstate
1761   Операция — ++(*next_count)
1763 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1764 Записывает в m_backup_state значение pmp
1765 Возвращает r
```

<a id="sym-1743016"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1769 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1769–1787

```
1774 Объявляет — saved_recursion<results_type>* pmp = static_cast<saved_recursion<results_type>*>(m_backup_state);
1775 Если (!r)
1777   Вызывает recursion_stack.push_back(recursion_info<results_type>())
1778   Записывает в recursion_stack.back().idx значение pmp->recursion_id
1779   Записывает в recursion_stack.back().preturn_address значение pmp->preturn_address
1780   Записывает в recursion_stack.back().results значение pmp->prior_results
1781   Записывает в recursion_stack.back().location_of_start значение position
1782   Записывает в *m_presult значение pmp->internal_results
1784 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1785 Записывает в m_backup_state значение pmp
1786 Возвращает true
```

<a id="sym-1743017"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1790 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_recursion_pop(bool r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1790–1804

```
1794 Объявляет — saved_state* pmp = static_cast<saved_state*>(m_backup_state);
1795 Если (!r && !recursion_stack.empty())
1797   Записывает в *m_presult значение recursion_stack.back().results
1798   Записывает в position значение recursion_stack.back().location_of_start
1799   Вызывает recursion_stack.pop_back()
1801 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(pmp++)
1802 Записывает в m_backup_state значение pmp
1803 Возвращает true
```

<a id="sym-1743018"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1807 · function

```
void boost::BOOST_REGEX_DETAIL_NS::perl_matcher::push_recursion_pop()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1807–1819

```
1809 Объявляет — saved_state* pmp = static_cast<saved_state*>(m_backup_state);
1810 Операция — --pmp
1811 Если (pmp < m_stack_base)
1813   Вызывает extend_stack()
1814   Записывает в pmp значение static_cast<saved_state*>(m_backup_state)
1815   Операция — --pmp
1817 Операция — (void) new (pmp)saved_state(15)
1818 Записывает в m_backup_state значение pmp
```

<a id="sym-1743019"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1822 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_commit(bool b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1822–1847

```
1824 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1825 Цикл с условием — while(unwind(b) && !m_unwound_lookahead)
1826 Если (m_unwound_lookahead && pstate)
1832   Записывает в m_unwound_lookahead значение false
1833   Объявляет — saved_state* pmp = m_backup_state;
1834   Операция — --pmp
1835   Если (pmp < m_stack_base)
1837     Вызывает extend_stack()
1838     Записывает в pmp значение m_backup_state
1839     Операция — --pmp
1841   Операция — (void) new (pmp)saved_state(16)
1842   Записывает в m_backup_state значение pmp
1845 Записывает в m_independent значение false
1846 Возвращает false
```

<a id="sym-1743020"></a>

## boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/perl_matcher_non_recursive.hpp, строка 1850 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::perl_matcher::unwind_then(bool b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_V5_PERL_MATCHER_NON_RECURSIVE_HPP
```

AST · строки 1850–1865

```
1853 Вызывает boost::BOOST_REGEX_DETAIL_NS::inplace_destroy(m_backup_state++)
1854 Объявляет — bool result = false;
1855 Записывает в result значение unwind(b)
1856 Цикл с условием — while(result && !m_unwound_alt)
1858   Записывает в result значение unwind(b)
1862 Если (result && m_unwound_alt)
1863   Вызывает unwind(b)
1864 Возвращает false
```

<a id="sym-1743021"></a>

## boost::BOOST_REGEX_DETAIL_NS::count_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/primary_transform.hpp, строка 35 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::count_chars(const S & s,charT c)
```

AST · строки 35–49

```
43 Объявляет — unsigned int count = 0;
44 Цикл — for(unsigned pos = 0; pos < s.size(); ++pos)
46   Если (s[pos] == c)
46     Операция — ++count
48 Возвращает count
```

<a id="sym-1743022"></a>

## boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/primary_transform.hpp, строка 53 · function

```
unsigned boost::BOOST_REGEX_DETAIL_NS::find_sort_syntax(const traits * pt,charT * delim)
```

AST · строки 53–111

```
59 Операция — typedef typename traits::string_type string_type;
60 Операция — typedef typename traits::char_type char_type;
63 Операция — (void)pt
65 Объявляет — char_type a[2] = {'a', '\0', };
66 Объявляет — string_type sa(pt->transform(a, a+1));
67 Если (sa == a)
69   Записывает в *delim значение 0
70   Возвращает sort_C
72 Объявляет — char_type A[2] = { 'A', '\0', };
73 Объявляет — string_type sA(pt->transform(A, A+1));
74 Объявляет — char_type c[2] = { ';', '\0', };
75 Объявляет — string_type sc(pt->transform(c, c+1));
77 Объявляет — int pos = 0;
78 Цикл с условием — while((pos <= static_cast<int>(sa.size())) && (pos <= static_cast<int>(sA.size())) && (sa[pos] == sA[pos]))
78   Операция — ++pos
79 Операция — --pos
80 Если (pos < 0)
82   Записывает в *delim значение 0
83   Возвращает sort_unknown
89 Объявляет — charT maybe_delim = sa[pos];
90 Если ((pos != 0) && (count_chars(sa, maybe_delim) == count_chars(sA, maybe_delim)) && (count_chars(sa, maybe_delim) == count_chars(sc, maybe_delim)))
92   Записывает в *delim значение maybe_delim
93   Возвращает sort_delim
98 Если ((sa.size() == sA.size()) && (sa.size() == sc.size()))
103   Записывает в *delim значение static_cast<charT>(++pos)
104   Возвращает sort_fixed
109 Записывает в *delim значение 0
110 Возвращает sort_unknown
```

<a id="sym-1743023"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 47 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::length(const charT * p)
```

Возвращает результат global_length с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает global_length(p)
```

<a id="sym-1743024"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 51 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::tolower(charT c)
```

AST · строки 51–54

```
53 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_lower(c)
```

<a id="sym-1743025"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 55 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toupper(charT c)
```

AST · строки 55–58

```
57 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_upper(c)
```

<a id="sym-1743026"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 59 · function

```
int boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::value(const charT c,int radix)
```

AST · строки 59–63

```
61 Объявляет — int result = global_value(c);
62 Возвращает result >= radix ? -1 : result
```

<a id="sym-1743027"></a>

## boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 64 · function

```
int boost::BOOST_REGEX_DETAIL_NS::trivial_format_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

AST · строки 64–67

```
66 Возвращает (int)global_toi(p1, p2, radix, *this)
```

<a id="sym-1743028"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 79 · function

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter(OutputIterator o,const Results & r,const traits & t)
```

AST · строки 79–80

```
80 Инициализирует — : m_traits(t), m_results(r), m_out(o), m_position(), m_end(), m_flags(), m_state(output_copy), m_restore_state(output_copy), m_have_conditional(false)
80 Пустое тело функции.
```

<a id="sym-1743029"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 81 · prototype

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,ForwardIter p2,match_flag_type f)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741703) · [вариант 2](symbols-1744.md#sym-1743050)

<a id="sym-1743030"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 82 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,match_flag_type f)
```

AST · строки 82–85

```
84 Возвращает format(p1, p1 + m_traits.length(p1), f)
```

<a id="sym-1743031"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 98 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(char_type c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741710) · [вариант 2](symbols-1744.md#sym-1743057)

Употребления имени в той же области · [строка 236](symbols-1742.md#sym-1741704) · [строка 317](symbols-1742.md#sym-1741705) · [строка 425](symbols-1742.md#sym-1741706) · [строка 517](symbols-1742.md#sym-1741707)

<a id="sym-1743032"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 99 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(const sub_match_type & sub)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741711) · [вариант 2](symbols-1744.md#sym-1743058)

Употребления имени в той же области · [строка 236](symbols-1742.md#sym-1741704) · [строка 317](symbols-1742.md#sym-1741705) · [строка 425](symbols-1742.md#sym-1741706) · [строка 517](symbols-1742.md#sym-1741707)

<a id="sym-1743033"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 100 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741704) · [вариант 2](symbols-1744.md#sym-1743051)

Употребления имени в той же области · [строка 220](symbols-1742.md#sym-1741703) · [строка 718](symbols-1742.md#sym-1741708) · [строка 759](symbols-1742.md#sym-1741709) · [строка 197](symbols-1744.md#sym-1743050)

<a id="sym-1743034"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 101 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741705) · [вариант 2](symbols-1744.md#sym-1743052)

Употребления имени в той же области · [строка 290](symbols-1742.md#sym-1741704) · [строка 267](symbols-1744.md#sym-1743051)

<a id="sym-1743035"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 102 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741707) · [вариант 2](symbols-1744.md#sym-1743054)

Употребления имени в той же области · [строка 242](symbols-1742.md#sym-1741704) · [строка 219](symbols-1744.md#sym-1743051)

<a id="sym-1743036"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 103 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741708) · [вариант 2](symbols-1744.md#sym-1743055)

Употребления имени в той же области · [строка 281](symbols-1742.md#sym-1741704) · [строка 258](symbols-1744.md#sym-1743051)

<a id="sym-1743037"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 104 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741709) · [вариант 2](symbols-1744.md#sym-1743056)

Употребления имени в той же области · [строка 250](symbols-1742.md#sym-1741704) · [строка 728](symbols-1742.md#sym-1741708) · [строка 227](symbols-1744.md#sym-1743051) · [строка 705](symbols-1744.md#sym-1743055)

<a id="sym-1743038"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 105 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb(bool have_brace)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741706) · [вариант 2](symbols-1744.md#sym-1743053)

<a id="sym-1743039"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 107 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j,const std::integral_constant<bool,false> &)
```

Границы Ctags · строки 107–112

```
109 Объявляет — std::vector<char_type> v(i, j);
110 Возвращает (i != j) ? this->m_results.named_subexpression(&v[0], &v[0] + v.size()) : this->m_results.named_subexpression(static_cast<const char_type*>(0), static_cast<const char_type*>(0))
```

<a id="sym-1743040"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 113 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j,const std::integral_constant<bool,true> &)
```

Возвращает результат this->m_results.named_subexpression с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–116

```
115 Возвращает this->m_results.named_subexpression(i, j)
```

<a id="sym-1743041"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 117 · function

```
Results::value_type const & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub(ForwardIter i,ForwardIter j)
```

Границы Ctags · строки 117–121

```
119 Операция — typedef typename std::is_convertible<ForwardIter, const char_type*>::type tag_type;
120 Возвращает get_named_sub(i, j, tag_type())
```

<a id="sym-1743042"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 122 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j,const std::integral_constant<bool,false> &)
```

AST · строки 122–127

```
124 Объявляет — std::vector<char_type> v(i, j);
125 Возвращает (i != j) ? this->m_results.named_subexpression_index(&v[0], &v[0] + v.size()) : this->m_results.named_subexpression_index(static_cast<const char_type*>(0), static_cast<const char_type*>(0))
```

<a id="sym-1743043"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 128 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j,const std::integral_constant<bool,true> &)
```

Возвращает результат this->m_results.named_subexpression_index с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает this->m_results.named_subexpression_index(i, j)
```

<a id="sym-1743044"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 132 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::get_named_sub_index(ForwardIter i,ForwardIter j)
```

AST · строки 132–136

```
134 Операция — typedef typename std::is_convertible<ForwardIter, const char_type*>::type tag_type;
135 Возвращает get_named_sub_index(i, j, tag_type())
```

<a id="sym-1743045"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 142 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base,const std::integral_constant<bool,false> &)
```

AST · строки 142–154

```
144 Если (i != j)
146   Объявляет — std::vector<char_type> v(i, j);
147   Объявляет — const char_type* start = &v[0];
148   Объявляет — const char_type* pos = start;
149   Объявляет — int r = (int)m_traits.toi(pos, &v[0] + v.size(), base);
150   Вызывает std::advance(i, pos - start)
151   Возвращает r
153 Возвращает -1
```

<a id="sym-1743046"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 158 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base,const std::integral_constant<bool,true> &)
```

Возвращает результат m_traits.toi с аргументами i, j, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает m_traits.toi(i, j, base)
```

<a id="sym-1743047"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 162 · function

```
int boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::toi(ForwardIter & i,ForwardIter j,int base)
```

AST · строки 162–172

```
164 Ветка препроцессора — #if defined(_MSC_VER) && defined(__INTEL_COMPILER) && ((__INTEL_COMPILER == 9999) || (__INTEL_COMPILER == 1210))
167   Возвращает toi(i, j, base, std::integral_constant<bool, false>())
168   Ветка препроцессора — #else
169     Операция — typedef typename std::is_convertible<ForwardIter, const char_type*&>::type tag_type;
170     Возвращает toi(i, j, base, tag_type())
```

<a id="sym-1743048"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 184 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::basic_regex_formatter(const basic_regex_formatter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743049"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 185 · prototype

```
basic_regex_formatter & boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::operator =(const basic_regex_formatter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743050"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 192 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format(ForwardIter p1,ForwardIter p2,match_flag_type f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 192–199

```
194 Записывает в m_position значение p1
195 Записывает в m_end значение p2
196 Записывает в m_flags значение f
197 Вызывает format_all()
198 Возвращает m_out
```

<a id="sym-1743051"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 202 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_all()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 202–278

```
205 Цикл с условием — while(m_position != m_end)
207   Выбор ветви — switch(*m_position)
209     Ветка '&'
210       Если (m_flags & ::boost::regex_constants::format_sed)
212         Операция — ++m_position
213         Вызывает put(m_results[0])
214         Выходит из ближайшего цикла или switch — break;
216       Вызывает put(*m_position++)
217       Выходит из ближайшего цикла или switch — break;
218     Ветка '\\'
219       Вызывает format_escape()
220       Выходит из ближайшего цикла или switch — break;
221     Ветка '('
222       Если (m_flags & boost::regex_constants::format_all)
224         Операция — ++m_position
225         Объявляет — bool have_conditional = m_have_conditional;
226         Записывает в m_have_conditional значение false
227         Вызывает format_until_scope_end()
228         Записывает в m_have_conditional значение have_conditional
229         Если (m_position == m_end)
230           Завершает вызов без значения
231         Вызывает BOOST_REGEX_ASSERT(*m_position == static_cast<char_type>(')'))
232         Операция — ++m_position
233         Выходит из ближайшего цикла или switch — break;
235       Вызывает put(*m_position)
236       Операция — ++m_position
237       Выходит из ближайшего цикла или switch — break;
238     Ветка ')'
239       Если (m_flags & boost::regex_constants::format_all)
241         Завершает вызов без значения
243       Вызывает put(*m_position)
244       Операция — ++m_position
245       Выходит из ближайшего цикла или switch — break;
246     Ветка ':'
247       Если ((m_flags & boost::regex_constants::format_all) && m_have_conditional)
249         Завершает вызов без значения
251       Вызывает put(*m_position)
252       Операция — ++m_position
253       Выходит из ближайшего цикла или switch — break;
254     Ветка '?'
255       Если (m_flags & boost::regex_constants::format_all)
257         Операция — ++m_position
258         Вызывает format_conditional()
259         Выходит из ближайшего цикла или switch — break;
261       Вызывает put(*m_position)
262       Операция — ++m_position
263       Выходит из ближайшего цикла или switch — break;
264     Ветка '$'
265       Если ((m_flags & format_sed) == 0)
267         Вызывает format_perl()
268         Выходит из ближайшего цикла или switch — break;
271       Операция — BOOST_REGEX_FALLTHROUGH
272     Ветка default
273       Вызывает put(*m_position)
274       Операция — ++m_position
275       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1743052"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 281 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_perl()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 281–367

```
287 Вызывает BOOST_REGEX_ASSERT(*m_position == '$')
291 Если (++m_position == m_end)
293   Операция — --m_position
294   Вызывает put(*m_position)
295   Операция — ++m_position
296   Завершает вызов без значения
301 Объявляет — bool have_brace = false;
302 Объявляет — ForwardIter save_position = m_position;
303 Выбор ветви — switch(*m_position)
305   Ветка '&'
306     Операция — ++m_position
307     Вызывает put(this->m_results[0])
308     Выходит из ближайшего цикла или switch — break;
309   Ветка '`'
310     Операция — ++m_position
311     Вызывает put(this->m_results.prefix())
312     Выходит из ближайшего цикла или switch — break;
313   Ветка '\''
314     Операция — ++m_position
315     Вызывает put(this->m_results.suffix())
316     Выходит из ближайшего цикла или switch — break;
317   Ветка '$'
318     Вызывает put(*m_position++)
319     Выходит из ближайшего цикла или switch — break;
320   Ветка '+'
321     Если ((++m_position != m_end) && (*m_position == '{'))
323       Объявляет — ForwardIter base = ++m_position;
324       Цикл с условием — while((m_position != m_end) && (*m_position != '}'))
324         Операция — ++m_position
325       Если (m_position != m_end)
328         Вызывает put(get_named_sub(base, m_position))
329         Операция — ++m_position
330         Выходит из ближайшего цикла или switch — break;
332       Иначе
334         Записывает в m_position значение --base
337     Вызывает put((this->m_results)[this->m_results.size() > 1 ? static_cast<int>(this->m_results.size() - 1) : 1])
338     Выходит из ближайшего цикла или switch — break;
339   Ветка '{'
340     Записывает в have_brace значение true
341     Операция — ++m_position
342     Операция — BOOST_REGEX_FALLTHROUGH
343   Ветка default
346     Объявляет — std::ptrdiff_t len = std::distance(m_position, m_end);
348     Объявляет — int v = this->toi(m_position, m_position + len, 10);
349     Если ((v < 0) || (have_brace && ((m_position == m_end) || (*m_position != '}'))))
352       Если (!handle_perl_verb(have_brace))
355         Записывает в m_position значение --save_position
356         Вызывает put(*m_position)
357         Операция — ++m_position
359       Выходит из ближайшего цикла или switch — break;
362     Вызывает put(this->m_results[v])
363     Если (have_brace)
364       Операция — ++m_position
```

<a id="sym-1743053"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 370 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::handle_perl_verb(bool have_brace)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 370–486

```
375 Объявляет — static const char_type MATCH[] = { 'M', 'A', 'T', 'C', 'H' };
376 Объявляет — static const char_type PREMATCH[] = { 'P', 'R', 'E', 'M', 'A', 'T', 'C', 'H' };
377 Объявляет — static const char_type POSTMATCH[] = { 'P', 'O', 'S', 'T', 'M', 'A', 'T', 'C', 'H' };
378 Объявляет — static const char_type LAST_PAREN_MATCH[] = { 'L', 'A', 'S', 'T', '_', 'P', 'A', 'R', 'E', 'N', '_', 'M', 'A', 'T', 'C', 'H' };
379 Объявляет — static const char_type LAST_SUBMATCH_RESULT[] = { 'L', 'A', 'S', 'T', '_', 'S', 'U', 'B', 'M', 'A', 'T', 'C', 'H', '_', 'R', 'E', 'S', 'U', 'L', 'T' };
380 Объявляет — static const char_type LAST_SUBMATCH_RESULT_ALT[] = { '^', 'N' };
382 Если (m_position == m_end)
383   Возвращает false
384 Если (have_brace && (*m_position == '^'))
385   Операция — ++m_position
387 Объявляет — std::ptrdiff_t max_len = m_end - m_position;
389 Если ((max_len >= 5) && std::equal(m_position, m_position + 5, MATCH))
391   Обновляет m_position операцией += с 5
392   Если (have_brace)
394     Если ((m_position != m_end) && (*m_position == '}'))
395       Операция — ++m_position
396     Иначе
398       Обновляет m_position операцией -= с 5
399       Возвращает false
402   Вызывает put(this->m_results[0])
403   Возвращает true
405 Если ((max_len >= 8) && std::equal(m_position, m_position + 8, PREMATCH))
407   Обновляет m_position операцией += с 8
408   Если (have_brace)
410     Если ((m_position != m_end) && (*m_position == '}'))
411       Операция — ++m_position
412     Иначе
414       Обновляет m_position операцией -= с 8
415       Возвращает false
418   Вызывает put(this->m_results.prefix())
419   Возвращает true
421 Если ((max_len >= 9) && std::equal(m_position, m_position + 9, POSTMATCH))
423   Обновляет m_position операцией += с 9
424   Если (have_brace)
426     Если ((m_position != m_end) && (*m_position == '}'))
427       Операция — ++m_position
428     Иначе
430       Обновляет m_position операцией -= с 9
431       Возвращает false
434   Вызывает put(this->m_results.suffix())
435   Возвращает true
437 Если ((max_len >= 16) && std::equal(m_position, m_position + 16, LAST_PAREN_MATCH))
439   Обновляет m_position операцией += с 16
440   Если (have_brace)
442     Если ((m_position != m_end) && (*m_position == '}'))
443       Операция — ++m_position
444     Иначе
446       Обновляет m_position операцией -= с 16
447       Возвращает false
450   Вызывает put((this->m_results)[this->m_results.size() > 1 ? static_cast<int>(this->m_results.size() - 1) : 1])
451   Возвращает true
453 Если ((max_len >= 20) && std::equal(m_position, m_position + 20, LAST_SUBMATCH_RESULT))
455   Обновляет m_position операцией += с 20
456   Если (have_brace)
458     Если ((m_position != m_end) && (*m_position == '}'))
459       Операция — ++m_position
460     Иначе
462       Обновляет m_position операцией -= с 20
463       Возвращает false
466   Вызывает put(this->m_results.get_last_closed_paren())
467   Возвращает true
469 Если ((max_len >= 2) && std::equal(m_position, m_position + 2, LAST_SUBMATCH_RESULT_ALT))
471   Обновляет m_position операцией += с 2
472   Если (have_brace)
474     Если ((m_position != m_end) && (*m_position == '}'))
475       Операция — ++m_position
476     Иначе
478       Обновляет m_position операцией -= с 2
479       Возвращает false
482   Вызывает put(this->m_results.get_last_closed_paren())
483   Возвращает true
485 Возвращает false
```

<a id="sym-1743054"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 489 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_escape()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 489–644

```
492 Если (++m_position == m_end)
494   Вызывает put(static_cast<char_type>('\\'))
495   Завершает вызов без значения
498 Выбор ветви — switch(*m_position)
500   Ветка 'a'
501     Вызывает put(static_cast<char_type>('\a'))
502     Операция — ++m_position
503     Выходит из ближайшего цикла или switch — break;
504   Ветка 'f'
505     Вызывает put(static_cast<char_type>('\f'))
506     Операция — ++m_position
507     Выходит из ближайшего цикла или switch — break;
508   Ветка 'n'
509     Вызывает put(static_cast<char_type>('\n'))
510     Операция — ++m_position
511     Выходит из ближайшего цикла или switch — break;
512   Ветка 'r'
513     Вызывает put(static_cast<char_type>('\r'))
514     Операция — ++m_position
515     Выходит из ближайшего цикла или switch — break;
516   Ветка 't'
517     Вызывает put(static_cast<char_type>('\t'))
518     Операция — ++m_position
519     Выходит из ближайшего цикла или switch — break;
520   Ветка 'v'
521     Вызывает put(static_cast<char_type>('\v'))
522     Операция — ++m_position
523     Выходит из ближайшего цикла или switch — break;
524   Ветка 'x'
525     Если (++m_position == m_end)
527       Вызывает put(static_cast<char_type>('x'))
528       Завершает вызов без значения
531     Если (*m_position == static_cast<char_type>('{'))
533       Операция — ++m_position
534       Объявляет — int val = this->toi(m_position, m_end, 16);
535       Если (val < 0)
538         Вызывает put(static_cast<char_type>('x'))
539         Вызывает put(static_cast<char_type>('{'))
540         Завершает вызов без значения
542       Если ((m_position == m_end) || (*m_position != static_cast<char_type>('}')))
544         Операция — --m_position
545         Цикл с условием — while(*m_position != static_cast<char_type>('\\'))
546           Операция — --m_position
547         Операция — ++m_position
548         Вызывает put(*m_position++)
549         Завершает вызов без значения
551       Операция — ++m_position
552       Вызывает put(static_cast<char_type>(val))
553       Завершает вызов без значения
555     Иначе
557       Объявляет — std::ptrdiff_t len = std::distance(m_position, m_end);
558       Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(2), len)
559       Объявляет — int val = this->toi(m_position, m_position + len, 16);
560       Если (val < 0)
562         Операция — --m_position
563         Вызывает put(*m_position++)
564         Завершает вызов без значения
566       Вызывает put(static_cast<char_type>(val))
568     Выходит из ближайшего цикла или switch — break;
569   Ветка 'c'
570     Если (++m_position == m_end)
572       Операция — --m_position
573       Вызывает put(*m_position++)
574       Завершает вызов без значения
576     Вызывает put(static_cast<char_type>(*m_position++ % 32))
577     Выходит из ближайшего цикла или switch — break;
578   Ветка 'e'
579     Вызывает put(static_cast<char_type>(27))
580     Операция — ++m_position
581     Выходит из ближайшего цикла или switch — break;
582   Ветка default
584     Если ((m_flags & boost::regex_constants::format_sed) == 0)
586       Объявляет — bool breakout = false;
587       Выбор ветви — switch(*m_position)
589         Ветка 'l'
590           Операция — ++m_position
591           Записывает в m_restore_state значение m_state
592           Записывает в m_state значение output_next_lower
593           Записывает в breakout значение true
594           Выходит из ближайшего цикла или switch — break;
595         Ветка 'L'
596           Операция — ++m_position
597           Записывает в m_state значение output_lower
598           Записывает в breakout значение true
599           Выходит из ближайшего цикла или switch — break;
600         Ветка 'u'
601           Операция — ++m_position
602           Записывает в m_restore_state значение m_state
603           Записывает в m_state значение output_next_upper
604           Записывает в breakout значение true
605           Выходит из ближайшего цикла или switch — break;
606         Ветка 'U'
607           Операция — ++m_position
608           Записывает в m_state значение output_upper
609           Записывает в breakout значение true
610           Выходит из ближайшего цикла или switch — break;
611         Ветка 'E'
612           Операция — ++m_position
613           Записывает в m_state значение output_copy
614           Записывает в breakout значение true
615           Выходит из ближайшего цикла или switch — break;
617       Если (breakout)
618         Выходит из ближайшего цикла или switch — break;
621     Объявляет — std::ptrdiff_t len = std::distance(m_position, m_end);
622     Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(1), len)
623     Объявляет — int v = this->toi(m_position, m_position+len, 10);
624     Если ((v > 0) || ((v == 0) && (m_flags & ::boost::regex_constants::format_sed)))
626       Вызывает put(m_results[v])
627       Выходит из ближайшего цикла или switch — break;
629     Иначе
629       Если (v == 0)
632         Операция — --m_position
633         Записывает в len значение std::distance(m_position, m_end)
634         Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(4), len)
635         Записывает в v значение this->toi(m_position, m_position + len, 8)
636         Вызывает BOOST_REGEX_ASSERT(v >= 0)
637         Вызывает put(static_cast<char_type>(v))
638         Выходит из ближайшего цикла или switch — break;
641     Вызывает put(*m_position++)
642     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1743055"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 647 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_conditional()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 647–729

```
649 Если (m_position == m_end)
652   Вызывает put(static_cast<char_type>('?'))
653   Завершает вызов без значения
655 Объявляет — int v;
656 Если (*m_position == '{')
658   Объявляет — ForwardIter base = m_position;
659   Операция — ++m_position
660   Записывает в v значение this->toi(m_position, m_end, 10)
661   Если (v < 0)
664     Цикл с условием — while((m_position != m_end) && (*m_position != '}'))
665       Операция — ++m_position
666     Записывает в v значение this->get_named_sub_index(base + 1, m_position)
668   Если ((v < 0) || (*m_position != '}'))
670     Записывает в m_position значение base
672     Вызывает put(static_cast<char_type>('?'))
673     Завершает вызов без значения
676   Операция — ++m_position
678 Иначе
680   Объявляет — std::ptrdiff_t len = std::distance(m_position, m_end);
681   Записывает в len значение (std::min)(static_cast<std::ptrdiff_t>(2), len)
682   Записывает в v значение this->toi(m_position, m_position + len, 10)
684 Если (v < 0)
687   Вызывает put(static_cast<char_type>('?'))
688   Завершает вызов без значения
692 Если (m_results[v].matched)
694   Записывает в m_have_conditional значение true
695   Вызывает format_all()
696   Записывает в m_have_conditional значение false
697   Если ((m_position != m_end) && (*m_position == static_cast<char_type>(':')))
700     Операция — ++m_position
702     Объявляет — output_state saved_state = m_state;
703     Записывает в m_state значение output_none
705     Вызывает format_until_scope_end()
707     Записывает в m_state значение saved_state
710 Иначе
713   Объявляет — output_state saved_state = m_state;
714   Записывает в m_state значение output_none
716   Записывает в m_have_conditional значение true
717   Вызывает format_all()
718   Записывает в m_have_conditional значение false
720   Записывает в m_state значение saved_state
721   Если ((m_position != m_end) && (*m_position == static_cast<char_type>(':')))
724     Операция — ++m_position
726     Вызывает format_until_scope_end()
```

<a id="sym-1743056"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 732 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::format_until_scope_end()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 732–741

```
734 Тело цикла — do
736   Вызывает format_all()
737   Если ((m_position == m_end) || (*m_position == static_cast<char_type>(')')))
738     Завершает вызов без значения
739   Вызывает put(*m_position++)
734 Условие продолжения — (m_position != m_end)
```

<a id="sym-1743057"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 744 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(char_type c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 744–771

```
748 Выбор ветви — switch(this->m_state)
750   Ветка output_none
751     Завершает вызов без значения
752   Ветка output_next_lower
753     Записывает в c значение m_traits.tolower(c)
754     Записывает в this->m_state значение m_restore_state
755     Выходит из ближайшего цикла или switch — break;
756   Ветка output_next_upper
757     Записывает в c значение m_traits.toupper(c)
758     Записывает в this->m_state значение m_restore_state
759     Выходит из ближайшего цикла или switch — break;
760   Ветка output_lower
761     Записывает в c значение m_traits.tolower(c)
762     Выходит из ближайшего цикла или switch — break;
763   Ветка output_upper
764     Записывает в c значение m_traits.toupper(c)
765     Выходит из ближайшего цикла или switch — break;
766   Ветка default
767     Выходит из ближайшего цикла или switch — break;
769 Записывает в *m_out значение c
770 Операция — ++m_out
```

<a id="sym-1743058"></a>

## boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 774 · function

```
void boost::BOOST_REGEX_DETAIL_NS::basic_regex_formatter::put(const sub_match_type & sub)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_FORMAT_HPP
```

AST · строки 774–783

```
776 Операция — typedef typename sub_match_type::iterator iterator_type;
777 Объявляет — iterator_type i = sub.first;
778 Цикл с условием — while(i != sub.second)
780   Вызывает put(*i)
781   Операция — ++i
```

<a id="sym-1743059"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::string_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 790 · function

```
boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::string_out_iterator(S & s)
```

AST · строки 790–790

```
790 Инициализирует — : out(&s)
790 Пустое тело функции.
```

<a id="sym-1743060"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 791 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 791–791

```
791 Возвращает *this
```

<a id="sym-1743061"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 792 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 792–792

```
792 Возвращает *this
```

<a id="sym-1743062"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 793 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 793–793

```
793 Возвращает *this
```

<a id="sym-1743063"></a>

## boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 794 · function

```
string_out_iterator & boost::BOOST_REGEX_DETAIL_NS::string_out_iterator::operator =(typename S::value_type v)
```

Границы Ctags · строки 794–798

```
796 Вызывает out->append(1, v)
797 Возвращает *this
```

<a id="sym-1743064"></a>

## boost::BOOST_REGEX_DETAIL_NS::regex_format_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 808 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::regex_format_imp(OutputIterator out,const match_results<Iterator,Alloc> & m,ForwardIter p1,ForwardIter p2,match_flag_type flags,const traits & t)
```

AST · строки 808–825

```
815 Если (flags & regex_constants::format_literal)
817   Возвращает BOOST_REGEX_DETAIL_NS::copy(p1, p2, out)
820 Объявляет — BOOST_REGEX_DETAIL_NS::basic_regex_formatter< OutputIterator, match_results<Iterator, Alloc>, traits, ForwardIter> f(out, m, t);
824 Возвращает f.format(p1, p2, flags)
```

<a id="sym-1743065"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 831 · prototype

```
U::const_iterator boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::tester(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743066"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 832 · prototype

```
char boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::tester(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743067"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 834 · prototype

```
T * boost::BOOST_REGEX_DETAIL_NS::has_const_iterator::get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743068"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 842 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743069"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 844 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &,const U &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743070"></a>

## boost::BOOST_REGEX_DETAIL_NS::any_type::any_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 846 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::any_type::any_type(const T &,const U &,const V &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743071"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 853 · prototype

```
no_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743072"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 855 · prototype

```
unary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,binary_type,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743073"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 857 · prototype

```
binary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,T const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743074"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 859 · prototype

```
binary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,U const &,ternary_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743075"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 861 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,binary_type,T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743076"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 863 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,binary_type,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743077"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 865 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(unary_type,T const &,U const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743078"></a>

## boost::BOOST_REGEX_DETAIL_NS::check_is_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 867 · prototype

```
ternary_type boost::BOOST_REGEX_DETAIL_NS::check_is_formatter(T const &,U const &,V const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743079"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator unary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 874 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator unary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743080"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator binary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 875 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator binary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743081"></a>

## boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator ternary_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 876 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::unary_binary_ternary::operator ternary_fun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743082"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::formatter_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 884 · function

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::formatter_wrapper()
```

AST · строки 884–884

```
884 Пустое тело функции.
```

<a id="sym-1743083"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 891 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743084"></a>

## boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 898 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::formatter_wrapper::operator Formatter*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743085"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_unwrap_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 913 · function

```
T & boost::BOOST_REGEX_DETAIL_NS::do_unwrap_ref(T & r)
```

Границы Ctags · строки 913–913

```
913 Возвращает r
```

<a id="sym-1743086"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_unwrap_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 915 · function

```
T & boost::BOOST_REGEX_DETAIL_NS::do_unwrap_ref(std::reference_wrapper<T> const & r)
```

Возвращает результат r.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 915–915

```
915 Возвращает r.get()
```

<a id="sym-1743087"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 965 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3(Base b)
```

AST · строки 965–965

```
965 Инициализирует — : func(b)
965 Пустое тело функции.
```

<a id="sym-1743088"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 967 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f)
```

AST · строки 967–970

```
969 Возвращает do_unwrap_ref(func)(m, i, f)
```

<a id="sym-1743089"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 972 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 972–975

```
974 Возвращает (*this)(m, i, f)
```

<a id="sym-1743090"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 978 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor3::format_functor3(const format_functor3 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743091"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 979 · prototype

```
format_functor3 & boost::BOOST_REGEX_DETAIL_NS::format_functor3::operator =(const format_functor3 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743092"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 985 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2(Base b)
```

AST · строки 985–985

```
985 Инициализирует — : func(b)
985 Пустое тело функции.
```

<a id="sym-1743093"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 987 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type)
```

AST · строки 987–990

```
989 Возвращает do_unwrap_ref(func)(m, i)
```

<a id="sym-1743094"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 992 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 992–995

```
994 Возвращает (*this)(m, i, f)
```

<a id="sym-1743095"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 998 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor2::format_functor2(const format_functor2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743096"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 999 · prototype

```
format_functor2 & boost::BOOST_REGEX_DETAIL_NS::format_functor2::operator =(const format_functor2 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743097"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1005 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1(Base b)
```

AST · строки 1005–1005

```
1005 Инициализирует — : func(b)
1005 Пустое тело функции.
```

<a id="sym-1743098"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1008 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string(const S & s,OutputIter i)
```

AST · строки 1008–1011

```
1010 Возвращает std::copy(s.begin(), s.end(), i)
```

<a id="sym-1743099"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1013 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::do_format_string(const S * s,OutputIter i)
```

AST · строки 1013–1022

```
1015 Цикл с условием — while(s && *s)
1017   Записывает в *i значение *s
1018   Операция — ++i
1019   Операция — ++s
1021 Возвращает i
```

<a id="sym-1743100"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1024 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type)
```

AST · строки 1024–1027

```
1026 Возвращает do_format_string(do_unwrap_ref(func)(m), i)
```

<a id="sym-1743101"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1029 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits &)
```

AST · строки 1029–1032

```
1031 Возвращает (*this)(m, i, f)
```

<a id="sym-1743102"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1035 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor1::format_functor1(const format_functor1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743103"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1036 · prototype

```
format_functor1 & boost::BOOST_REGEX_DETAIL_NS::format_functor1::operator =(const format_functor1 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743104"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1042 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string(const charT * ps)
```

AST · строки 1042–1042

```
1042 Инициализирует — : func(ps)
1042 Пустое тело функции.
```

<a id="sym-1743105"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1045 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits & t=Traits ())
```

AST · строки 1045–1051

```
1048 Объявляет — const charT* end = func;
1049 Цикл с условием — while(*end)
1049   Операция — ++end
1050 Возвращает regex_format_imp(i, m, func, end, f, t)
```

<a id="sym-1743106"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1054 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::format_functor_c_string(const format_functor_c_string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743107"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1055 · prototype

```
format_functor_c_string & boost::BOOST_REGEX_DETAIL_NS::format_functor_c_string::operator =(const format_functor_c_string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743108"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1061 · function

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container(const Container & c)
```

AST · строки 1061–1061

```
1061 Инициализирует — : func(c)
1061 Пустое тело функции.
```

<a id="sym-1743109"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1064 · function

```
OutputIter boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator ()(const Match & m,OutputIter i,boost::regex_constants::match_flag_type f,const Traits & t=Traits ())
```

AST · строки 1064–1068

```
1067 Возвращает BOOST_REGEX_DETAIL_NS::regex_format_imp(i, m, func.begin(), func.end(), f, t)
```

<a id="sym-1743110"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1071 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::format_functor_container::format_functor_container(const format_functor_container &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743111"></a>

## boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1072 · prototype

```
format_functor_container & boost::BOOST_REGEX_DETAIL_NS::format_functor_container::operator =(const format_functor_container &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743112"></a>

## boost::regex_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1099 · function

```
OutputIterator boost::regex_format(OutputIterator out,const match_results<Iterator,Allocator> & m,Functor fmt,match_flag_type flags=format_all)
```

Возвращает результат m.format с аргументами out, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1106

```
1105 Возвращает m.format(out, fmt, flags)
```

<a id="sym-1743113"></a>

## boost::regex_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_format.hpp, строка 1109 · function

```
std::basic_string<typename match_results<Iterator,Allocator>::char_type> boost::regex_format(const match_results<Iterator,Allocator> & m,Functor fmt,match_flag_type flags=format_all)
```

Возвращает результат m.format с аргументами fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1114

```
1113 Возвращает m.format(fmt, flags)
```

<a id="sym-1743114"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_grep.hpp, строка 30 · function

```
unsigned int boost::regex_grep(Predicate foo,BidiIterator first,BidiIterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 30–74

```
36 Если (e.flags() & regex_constants::failbit)
37   Возвращает false
39 Операция — typedef typename match_results<BidiIterator>::allocator_type match_allocator_type;
41 Объявляет — match_results<BidiIterator> m;
42 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, match_allocator_type, traits> matcher(first, last, m, e, flags, first);
43 Объявляет — unsigned int count = 0;
44 Цикл с условием — while(matcher.find())
46   Операция — ++count
47   Если (0 == foo(m))
48     Возвращает count
49   Если (m[0].second == last)
50     Возвращает count
51   Если (m.length() == 0)
53     Если (m[0].second == last)
54       Возвращает count
57     Объявляет — match_results<BidiIterator, match_allocator_type> m2(m);
58     Вызывает matcher.setf(match_not_null | match_continuous)
59     Если (matcher.find())
61       Операция — ++count
62       Если (0 == foo(m))
63         Возвращает count
65     Иначе
68       Записывает в m значение m2
70     Вызывает matcher.unsetf((match_not_null | match_continuous) & ~flags)
73 Возвращает count
```

<a id="sym-1743115"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_grep.hpp, строка 80 · function

```
unsigned int boost::regex_grep(Predicate foo,const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 80–85

```
84 Возвращает regex_grep(foo, str, str + traits::length(str), e, flags)
```

<a id="sym-1743116"></a>

## boost::regex_grep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_grep.hpp, строка 88 · function

```
unsigned int boost::regex_grep(Predicate foo,const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 88–93

```
92 Возвращает regex_grep(foo, s.begin(), s.end(), e, flags)
```

<a id="sym-1743117"></a>

## boost::regex_iterator_implementation::regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 40 · function

```
boost::regex_iterator_implementation::regex_iterator_implementation(const regex_type * p,BidirectionalIterator last,match_flag_type f)
```

AST · строки 40–41

```
41 Инициализирует — : base(), end(last), re(*p), flags(f)
41 Пустое тело функции.
```

<a id="sym-1743118"></a>

## boost::regex_iterator_implementation::regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 42 · function

```
boost::regex_iterator_implementation::regex_iterator_implementation(const regex_iterator_implementation & other)
```

AST · строки 42–43

```
43 Инициализирует — :what(other.what), base(other.base), end(other.end), re(other.re), flags(other.flags)
43 Пустое тело функции.
```

<a id="sym-1743119"></a>

## boost::regex_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 44 · function

```
bool boost::regex_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 44–48

```
46 Записывает в base значение first
47 Возвращает regex_search(first, end, what, re, flags)
```

<a id="sym-1743120"></a>

## boost::regex_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 49 · function

```
bool boost::regex_iterator_implementation::compare(const regex_iterator_implementation & that)
```

AST · строки 49–53

```
51 Если (this == &that)
51   Возвращает true
52 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1743121"></a>

## boost::regex_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 54 · function

```
const match_results<BidirectionalIterator> & boost::regex_iterator_implementation::get()
```

Границы Ctags · строки 54–55

```
55 Возвращает what
```

<a id="sym-1743122"></a>

## boost::regex_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 56 · function

```
bool boost::regex_iterator_implementation::next()
```

AST · строки 56–70

```
60 Объявляет — BidirectionalIterator next_start = what[0].second;
61 Объявляет — match_flag_type f(flags);
62 Если (!what.length() || (f & regex_constants::match_posix))
63   Обновляет f операцией |= с regex_constants::match_not_initial_null
66 Объявляет — bool result = regex_search(next_start, end, what, re, f, base);
67 Если (result)
68   Вызывает what.set_base(base)
69 Возвращает result
```

<a id="sym-1743123"></a>

## boost::regex_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 72 · prototype

```
regex_iterator_implementation & boost::regex_iterator_implementation::operator =(const regex_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743124"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 92 · function

```
boost::regex_iterator::regex_iterator()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1743125"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 93 · function

```
boost::regex_iterator::regex_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,match_flag_type m=match_default)
```

AST · строки 93–102

```
96 Инициализирует — : pdata(new impl(&re, b, m))
98 Если (!pdata->init(a))
100   Вызывает pdata.reset()
```

<a id="sym-1743126"></a>

## boost::regex_iterator::regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 103 · function

```
boost::regex_iterator::regex_iterator(const regex_iterator & that)
```

AST · строки 103–104

```
104 Инициализирует — : pdata(that.pdata)
104 Пустое тело функции.
```

<a id="sym-1743127"></a>

## boost::regex_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 105 · function

```
regex_iterator & boost::regex_iterator::operator =(const regex_iterator & that)
```

Границы Ctags · строки 105–109

```
107 Записывает в pdata значение that.pdata
108 Возвращает *this
```

<a id="sym-1743128"></a>

## boost::regex_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 110 · function

```
bool boost::regex_iterator::operator ==(const regex_iterator & that) const
```

AST · строки 110–115

```
112 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
113   Возвращает pdata.get() == that.pdata.get()
114 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1743129"></a>

## boost::regex_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 116 · function

```
bool boost::regex_iterator::operator !=(const regex_iterator & that) const
```

AST · строки 116–117

```
117 Возвращает !(*this == that)
```

<a id="sym-1743130"></a>

## boost::regex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 118 · function

```
const value_type & boost::regex_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–119

```
119 Возвращает pdata->get()
```

<a id="sym-1743131"></a>

## boost::regex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 120 · function

```
const value_type * boost::regex_iterator::operator ->() const
```

AST · строки 120–121

```
121 Возвращает &(pdata->get())
```

<a id="sym-1743132"></a>

## boost::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 122 · function

```
regex_iterator & boost::regex_iterator::operator ++()
```

Границы Ctags · строки 122–130

```
124 Вызывает cow()
125 Если (0 == pdata->next())
127   Вызывает pdata.reset()
129 Возвращает *this
```

<a id="sym-1743133"></a>

## boost::regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 131 · function

```
regex_iterator boost::regex_iterator::operator ++(int)
```

AST · строки 131–136

```
133 Объявляет — regex_iterator result(*this);
134 Операция — ++(*this)
135 Возвращает result
```

<a id="sym-1743134"></a>

## boost::regex_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 141 · function

```
void boost::regex_iterator::cow()
```

AST · строки 141–148

```
144 Если (pdata.get() && (pdata.use_count() > 1))
146   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1743135"></a>

## boost::make_regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 160 · function

```
regex_iterator<const charT *,charT,traits> boost::make_regex_iterator(const charT * p,const basic_regex<charT,traits> & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 160–163

```
162 Возвращает regex_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, m)
```

<a id="sym-1743136"></a>

## boost::make_regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_iterator.hpp, строка 165 · function

```
regex_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 165–168

```
167 Возвращает regex_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, m)
```

<a id="sym-1743137"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 33 · function

```
bool boost::regex_match(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 33–40

```
38 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, Allocator, traits> matcher(first, last, m, e, flags, first);
39 Возвращает matcher.match()
```

<a id="sym-1743138"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 42 · function

```
bool boost::regex_match(iterator first,iterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 42–48

```
46 Объявляет — match_results<iterator> m;
47 Возвращает regex_match(first, last, m, e, flags | regex_constants::match_any)
```

<a id="sym-1743139"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 53 · function

```
bool boost::regex_match(const charT * str,match_results<const charT *,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 53–59

```
58 Возвращает regex_match(str, str + traits::length(str), m, e, flags)
```

<a id="sym-1743140"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 62 · function

```
bool boost::regex_match(const std::basic_string<charT,ST,SA> & s,match_results<typename std::basic_string<charT,ST,SA>::const_iterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 62–68

```
67 Возвращает regex_match(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1743141"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 70 · function

```
bool boost::regex_match(const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 70–76

```
74 Объявляет — match_results<const charT*> m;
75 Возвращает regex_match(str, str + traits::length(str), m, e, flags | regex_constants::match_any)
```

<a id="sym-1743142"></a>

## boost::regex_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_match.hpp, строка 79 · function

```
bool boost::regex_match(const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 79–86

```
83 Операция — typedef typename std::basic_string<charT, ST, SA>::const_iterator iterator;
84 Объявляет — match_results<iterator> m;
85 Возвращает regex_match(s.begin(), s.end(), m, e, flags | regex_constants::match_any)
```

<a id="sym-1743143"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_merge.hpp, строка 28 · function

```
OutputIterator boost::regex_merge(OutputIterator out,Iterator first,Iterator last,const basic_regex<charT,traits> & e,const charT * fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами out, first, last, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–36

```
35 Возвращает regex_replace(out, first, last, e, fmt, flags)
```

<a id="sym-1743144"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_merge.hpp, строка 39 · function

```
OutputIterator boost::regex_merge(OutputIterator out,Iterator first,Iterator last,const basic_regex<charT,traits> & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

AST · строки 39–47

```
46 Возвращает regex_merge(out, first, last, e, fmt.c_str(), flags)
```

<a id="sym-1743145"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_merge.hpp, строка 50 · function

```
std::basic_string<charT> boost::regex_merge(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,const charT * fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами s, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–56

```
55 Возвращает regex_replace(s, e, fmt, flags)
```

<a id="sym-1743146"></a>

## boost::regex_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_merge.hpp, строка 59 · function

```
std::basic_string<charT> boost::regex_merge(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,const std::basic_string<charT> & fmt,match_flag_type flags=match_default)
```

Возвращает результат regex_replace с аргументами s, e, fmt, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–65

```
64 Возвращает regex_replace(s, e, fmt, flags)
```

<a id="sym-1743147"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 107 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741845) · [вариант 2](symbols-1744.md#sym-1743160)

<a id="sym-1743148"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 108 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage(size_type n)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1742.md#sym-1741846) · [вариант 2](symbols-1744.md#sym-1743161)

<a id="sym-1743149"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::~raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 110 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::~raw_storage()
```

AST · строки 110–113

```
112 Вызывает ::operator delete(start)
```

<a id="sym-1743150"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 115 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raw_storage::resize(size_type n)
```

AST с фрагментами · строки 115–137

```
117 Объявляет — size_type newsize = start ? last - start : 1024;
118 Цикл с условием — while (newsize < n)
119   Обновляет newsize операцией *= с 2
120 Объявляет — size_type datasize = end - start;
122 Записывает в newsize значение (newsize + padding_mask) & ~(padding_mask)
125 Объявляет — pointer ptr = static_cast<pointer>(::operator new(newsize));
126 Вызывает BOOST_REGEX_NOEH_ASSERT(ptr)
127 Если (start)
128   Вызывает std::memcpy(ptr, start, datasize)
131 Вызывает ::operator delete(start)
134 Записывает в start значение ptr
135 Записывает в end значение ptr + datasize
136 Записывает в last значение ptr + newsize
```

<a id="sym-1743151"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 139 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::raw_storage::extend(size_type n)
```

AST · строки 139–146

```
141 Если (size_type(last - end) < n)
142   Вызывает resize(n + (end - start))
143 Объявляет — pointer result = end;
144 Обновляет end операцией += с n
145 Возвращает result
```

<a id="sym-1743152"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 148 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::raw_storage::insert(size_type pos,size_type n)
```

AST · строки 148–157

```
150 Вызывает BOOST_REGEX_ASSERT(pos <= size_type(end - start))
151 Если (size_type(last - end) < n)
152   Вызывает resize(n + (end - start))
153 Объявляет — void* result = start + pos;
154 Вызывает std::memmove(start + pos + n, start + pos, (end - start) - pos)
155 Обновляет end операцией += с n
156 Возвращает result
```

<a id="sym-1743153"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 159 · function

```
size_type boost::BOOST_REGEX_DETAIL_NS::raw_storage::size()
```

Возвращает результат size_type с аргументами end - start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает size_type(end - start)
```

<a id="sym-1743154"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 164 · function

```
size_type boost::BOOST_REGEX_DETAIL_NS::raw_storage::capacity()
```

Возвращает результат size_type с аргументами last - start. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает size_type(last - start)
```

<a id="sym-1743155"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 169 · function

```
void * boost::BOOST_REGEX_DETAIL_NS::raw_storage::data() const
```

AST · строки 169–172

```
171 Возвращает start
```

<a id="sym-1743156"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 174 · function

```
size_type boost::BOOST_REGEX_DETAIL_NS::raw_storage::index(void * ptr)
```

AST · строки 174–177

```
176 Возвращает size_type(static_cast<pointer>(ptr) - static_cast<pointer>(data()))
```

<a id="sym-1743157"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 179 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raw_storage::clear()
```

Выполняет присваивание end из start. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в end значение start
```

<a id="sym-1743158"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 184 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raw_storage::align()
```

AST · строки 184–188

```
187 Записывает в end значение start + (((end - start) + padding_mask) & ~padding_mask)
```

<a id="sym-1743159"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 189 · function

```
void boost::BOOST_REGEX_DETAIL_NS::raw_storage::swap(raw_storage & that)
```

AST · строки 189–194

```
191 Вызывает std::swap(start, that.start)
192 Вызывает std::swap(end, that.end)
193 Вызывает std::swap(last, that.last)
```

<a id="sym-1743160"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 197 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_RAW_BUFFER_HPP
```

AST · строки 197–200

```
199 Записывает в last значение start = end = 0
```

<a id="sym-1743161"></a>

## boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_raw_buffer.hpp, строка 202 · function

```
boost::BOOST_REGEX_DETAIL_NS::raw_storage::raw_storage(size_type n)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_REGEX_RAW_BUFFER_HPP
```

AST с фрагментами · строки 202–207

```
204 Записывает в start значение end = static_cast<pointer>(::operator new(n))
205 Обновляет BOOST_REGEX_NOEH_ASSERT(start) операцией last = с start + n
```

<a id="sym-1743162"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_replace.hpp, строка 28 · function

```
OutputIterator boost::regex_replace(OutputIterator out,BidirectionalIterator first,BidirectionalIterator last,const basic_regex<charT,traits> & e,Formatter fmt,match_flag_type flags=match_default)
```

AST · строки 28–59

```
35 Объявляет — regex_iterator<BidirectionalIterator, charT, traits> i(first, last, e, flags);
36 Объявляет — regex_iterator<BidirectionalIterator, charT, traits> j;
37 Если (i == j)
39   Если (!(flags & regex_constants::format_no_copy))
40     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(first, last, out)
42 Иначе
44   Объявляет — BidirectionalIterator last_m(first);
45   Цикл с условием — while(i != j)
47     Если (!(flags & regex_constants::format_no_copy))
48       Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(i->prefix().first, i->prefix().second, out)
49     Записывает в out значение i->format(out, fmt, flags, e)
50     Записывает в last_m значение (*i)[0].second
51     Если (flags & regex_constants::format_first_only)
52       Выходит из ближайшего цикла или switch — break;
53     Операция — ++i
55   Если (!(flags & regex_constants::format_no_copy))
56     Записывает в out значение BOOST_REGEX_DETAIL_NS::copy(last_m, last, out)
58 Возвращает out
```

<a id="sym-1743163"></a>

## boost::regex_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_replace.hpp, строка 62 · function

```
std::basic_string<charT> boost::regex_replace(const std::basic_string<charT> & s,const basic_regex<charT,traits> & e,Formatter fmt,match_flag_type flags=match_default)
```

AST · строки 62–71

```
67 Объявляет — std::basic_string<charT> result;
68 Объявляет — BOOST_REGEX_DETAIL_NS::string_out_iterator<std::basic_string<charT> > i(result);
69 Вызывает regex_replace(i, s.begin(), s.end(), e, fmt, flags)
70 Возвращает result
```

<a id="sym-1743164"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 26 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

Возвращает результат regex_search с аргументами first, last, m, e, flags, first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–32

```
31 Возвращает regex_search(first, last, m, e, flags, first)
```

<a id="sym-1743165"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 35 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,match_results<BidiIterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags,BidiIterator base)
```

AST · строки 35–46

```
41 Если (e.flags() & regex_constants::failbit)
42   Возвращает false
44 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, Allocator, traits> matcher(first, last, m, e, flags, base);
45 Возвращает matcher.find()
```

<a id="sym-1743166"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 52 · function

```
bool boost::regex_search(const charT * str,match_results<const charT *,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 52–58

```
57 Возвращает regex_search(str, str + traits::length(str), m, e, flags)
```

<a id="sym-1743167"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 61 · function

```
bool boost::regex_search(const std::basic_string<charT,ST,SA> & s,match_results<typename std::basic_string<charT,ST,SA>::const_iterator,Allocator> & m,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 61–67

```
66 Возвращает regex_search(s.begin(), s.end(), m, e, flags)
```

<a id="sym-1743168"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 70 · function

```
bool boost::regex_search(BidiIterator first,BidiIterator last,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 70–81

```
74 Если (e.flags() & regex_constants::failbit)
75   Возвращает false
77 Объявляет — match_results<BidiIterator> m;
78 Операция — typedef typename match_results<BidiIterator>::allocator_type match_alloc_type;
79 Объявляет — BOOST_REGEX_DETAIL_NS::perl_matcher<BidiIterator, match_alloc_type, traits> matcher(first, last, m, e, flags | regex_constants::match_any, first);
80 Возвращает matcher.find()
```

<a id="sym-1743169"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 84 · function

```
bool boost::regex_search(const charT * str,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 84–89

```
88 Возвращает regex_search(str, str + traits::length(str), e, flags)
```

<a id="sym-1743170"></a>

## boost::regex_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_search.hpp, строка 92 · function

```
bool boost::regex_search(const std::basic_string<charT,ST,SA> & s,const basic_regex<charT,traits> & e,match_flag_type flags=match_default)
```

AST · строки 92–97

```
96 Возвращает regex_search(s.begin(), s.end(), e, flags)
```

<a id="sym-1743171"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 36 · function

```
const basic_regex<charT> & boost::BOOST_REGEX_DETAIL_NS::get_default_expression(charT)
```

Границы Ctags · строки 36–41

```
38 Объявляет — static const charT expression_text[4] = { '\\', 's', '+', '\00', };
39 Объявляет — static const basic_regex<charT> e(expression_text);
40 Возвращает e
```

<a id="sym-1743172"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::split_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 53 · function

```
boost::BOOST_REGEX_DETAIL_NS::split_pred::split_pred(iterator_type * a,OutputIterator * b,std::size_t * c)
```

AST · строки 53–54

```
54 Инициализирует — : p_last(a), p_out(b), p_max(c), initial_max(*c)
54 Пустое тело функции.
```

<a id="sym-1743173"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 56 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::split_pred::operator ()(const match_results<iterator_type> & what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743174"></a>

## boost::BOOST_REGEX_DETAIL_NS::split_pred::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 60 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::split_pred::operator () (const match_results<iterator_type> & what)
```

AST · строки 60–89

```
63 Записывает в *p_last значение what[0].second
64 Если (what.size() > 1)
67   Цикл — for(unsigned i = 1; i < what.size(); ++i)
69     Записывает в *(*p_out) значение what.str(i)
70     Операция — ++(*p_out)
71     Если (0 == --*p_max)
71       Возвращает false
73   Возвращает *p_max != 0
75 Иначе
78   Объявляет — const sub_match<iterator_type>& sub = what[-1];
79   Если ((sub.first != sub.second) || (*p_max != initial_max))
81     Записывает в *(*p_out) значение sub.str()
82     Операция — ++(*p_out)
83     Возвращает --*p_max
88 Возвращает true
```

<a id="sym-1743175"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 94 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s,const basic_regex<charT,Traits2> & e,match_flag_type flags,std::size_t max_split)
```

AST · строки 94–126

```
100 Операция — typedef typename std::basic_string<charT, Traits1, Alloc1>::const_iterator ci_t;
102 Объявляет — ci_t last = s.begin();
103 Объявляет — std::size_t init_size = max_split;
104 Объявляет — BOOST_REGEX_DETAIL_NS::split_pred<OutputIterator, charT, Traits1, Alloc1> pred(&last, &out, &max_split);
105 Объявляет — ci_t i, j;
106 Записывает в i значение s.begin()
107 Записывает в j значение s.end()
108 Вызывает regex_grep(pred, i, j, e, flags)
113 Если (max_split && (last != s.end()) && (e.mark_count() == 0))
115   Записывает в *out значение std::basic_string<charT, Traits1, Alloc1>((ci_t)last, (ci_t)s.end())
116   Операция — ++out
117   Записывает в last значение s.end()
118   Операция — --max_split
122 Вызывает s.erase(0, last - s.begin())
125 Возвращает init_size - max_split
```

<a id="sym-1743176"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 129 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s,const basic_regex<charT,Traits2> & e,match_flag_type flags=match_default)
```

Возвращает результат regex_split с аргументами out, s, e, flags, UINT_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–135

```
134 Возвращает regex_split(out, s, e, flags, UINT_MAX)
```

<a id="sym-1743177"></a>

## boost::regex_split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_split.hpp, строка 138 · function

```
std::size_t boost::regex_split(OutputIterator out,std::basic_string<charT,Traits1,Alloc1> & s)
```

AST · строки 138–142

```
141 Возвращает regex_split(out, s, BOOST_REGEX_DETAIL_NS::get_default_expression(charT(0)), match_default, UINT_MAX)
```

<a id="sym-1743178"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 44 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,int sub,match_flag_type f)
```

AST · строки 44–45

```
45 Инициализирует — : end(last), re(*p), flags(f), N(0)
45 Вызывает subs.push_back(sub)
```

<a id="sym-1743179"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 46 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const std::vector<int> & v,match_flag_type f)
```

AST · строки 46–47

```
47 Инициализирует — : end(last), re(*p), flags(f), N(0), subs(v)
47 Пустое тело функции.
```

<a id="sym-1743180"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 49 · function

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const int (& submatches)[CN],match_flag_type f)
```

AST · строки 49–56

```
50 Инициализирует — : end(last), re(*p), flags(f), N(0)
52 Цикл — for(std::size_t i = 0; i < CN; ++i)
54   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1743181"></a>

## boost::regex_token_iterator_implementation::regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 57 · prototype

```
boost::regex_token_iterator_implementation::regex_token_iterator_implementation(const regex_token_iterator_implementation & other)
```

[Разбор связанной реализации](symbols-1742.md#sym-1741873)

<a id="sym-1743182"></a>

## boost::regex_token_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 58 · function

```
bool boost::regex_token_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 58–77

```
60 Записывает в N значение 0
61 Записывает в base значение first
62 Если (regex_search(first, end, what, re, flags, base) == true)
64   Записывает в N значение 0
65   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[(int)subs[N]])
66   Возвращает true
68 Иначе
68   Если ((subs[N] == -1) && (first != end))
70     Записывает в result.first значение first
71     Записывает в result.second значение end
72     Записывает в result.matched значение (first != end)
73     Записывает в N значение -1
74     Возвращает true
76 Возвращает false
```

<a id="sym-1743183"></a>

## boost::regex_token_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 78 · function

```
bool boost::regex_token_iterator_implementation::compare(const regex_token_iterator_implementation & that)
```

AST · строки 78–87

```
80 Если (this == &that)
80   Возвращает true
81 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (N == that.N) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1743184"></a>

## boost::regex_token_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 88 · function

```
const value_type & boost::regex_token_iterator_implementation::get()
```

Границы Ctags · строки 88–89

```
89 Возвращает result
```

<a id="sym-1743185"></a>

## boost::regex_token_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 90 · function

```
bool boost::regex_token_iterator_implementation::next()
```

AST · строки 90–118

```
92 Если (N == -1)
93   Возвращает false
94 Если (N+1 < (int)subs.size())
96   Операция — ++N
97   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
98   Возвращает true
102 Объявляет — BidirectionalIterator last_end(what[0].second);
103 Если (regex_search(last_end, end, what, re, ((what[0].first == what[0].second) ? flags | regex_constants::match_not_initial_null : flags), base))
105   Записывает в N значение 0
106   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
107   Возвращает true
109 Иначе
109   Если ((last_end != end) && (subs[0] == -1))
111     Записывает в N значение -1
112     Записывает в result.first значение last_end
113     Записывает в result.second значение end
114     Записывает в result.matched значение (last_end != end)
115     Возвращает true
117 Возвращает false
```

<a id="sym-1743186"></a>

## boost::regex_token_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 120 · prototype

```
regex_token_iterator_implementation & boost::regex_token_iterator_implementation::operator =(const regex_token_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743187"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 140 · function

```
boost::regex_token_iterator::regex_token_iterator()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1743188"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 141 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,int submatch=0,match_flag_type m=match_default)
```

AST · строки 141–147

```
143 Инициализирует — : pdata(new impl(&re, b, submatch, m))
145 Если (!pdata->init(a))
146   Вызывает pdata.reset()
```

<a id="sym-1743189"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 148 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const std::vector<int> & submatches,match_flag_type m=match_default)
```

AST · строки 148–154

```
150 Инициализирует — : pdata(new impl(&re, b, submatches, m))
152 Если (!pdata->init(a))
153   Вызывает pdata.reset()
```

<a id="sym-1743190"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 156 · function

```
boost::regex_token_iterator::regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const int (& submatches)[N],match_flag_type m=match_default)
```

AST · строки 156–162

```
158 Инициализирует — : pdata(new impl(&re, b, submatches, m))
160 Если (!pdata->init(a))
161   Вызывает pdata.reset()
```

<a id="sym-1743191"></a>

## boost::regex_token_iterator::regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 163 · function

```
boost::regex_token_iterator::regex_token_iterator(const regex_token_iterator & that)
```

AST · строки 163–164

```
164 Инициализирует — : pdata(that.pdata)
164 Пустое тело функции.
```

<a id="sym-1743192"></a>

## boost::regex_token_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 165 · function

```
regex_token_iterator & boost::regex_token_iterator::operator =(const regex_token_iterator & that)
```

Границы Ctags · строки 165–169

```
167 Записывает в pdata значение that.pdata
168 Возвращает *this
```

<a id="sym-1743193"></a>

## boost::regex_token_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 170 · function

```
bool boost::regex_token_iterator::operator ==(const regex_token_iterator & that) const
```

AST · строки 170–175

```
172 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
173   Возвращает pdata.get() == that.pdata.get()
174 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1743194"></a>

## boost::regex_token_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 176 · function

```
bool boost::regex_token_iterator::operator !=(const regex_token_iterator & that) const
```

AST · строки 176–177

```
177 Возвращает !(*this == that)
```

<a id="sym-1743195"></a>

## boost::regex_token_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 178 · function

```
const value_type & boost::regex_token_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–179

```
179 Возвращает pdata->get()
```

<a id="sym-1743196"></a>

## boost::regex_token_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 180 · function

```
const value_type * boost::regex_token_iterator::operator ->() const
```

AST · строки 180–181

```
181 Возвращает &(pdata->get())
```

<a id="sym-1743197"></a>

## boost::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 182 · function

```
regex_token_iterator & boost::regex_token_iterator::operator ++()
```

Границы Ctags · строки 182–190

```
184 Вызывает cow()
185 Если (0 == pdata->next())
187   Вызывает pdata.reset()
189 Возвращает *this
```

<a id="sym-1743198"></a>

## boost::regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 191 · function

```
regex_token_iterator boost::regex_token_iterator::operator ++(int)
```

AST · строки 191–196

```
193 Объявляет — regex_token_iterator result(*this);
194 Операция — ++(*this)
195 Возвращает result
```

<a id="sym-1743199"></a>

## boost::regex_token_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 201 · function

```
void boost::regex_token_iterator::cow()
```

AST · строки 201–208

```
204 Если (pdata.get() && (pdata.use_count() > 1))
206   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1743200"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 219 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 219–222

```
221 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1743201"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 224 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 224–227

```
226 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743202"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 229 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 229–232

```
231 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1743203"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 234 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 234–237

```
236 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743204"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 239 · function

```
regex_token_iterator<const charT *,charT,traits> boost::make_regex_token_iterator(const charT * p,const basic_regex<charT,traits> & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 239–242

```
241 Возвращает regex_token_iterator<const charT*, charT, traits>(p, p+traits::length(p), e, submatch, m)
```

<a id="sym-1743205"></a>

## boost::make_regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_token_iterator.hpp, строка 244 · function

```
regex_token_iterator<typename std::basic_string<charT,ST,SA>::const_iterator,charT,traits> boost::make_regex_token_iterator(const std::basic_string<charT,ST,SA> & p,const basic_regex<charT,traits> & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 244–247

```
246 Возвращает regex_token_iterator<typename std::basic_string<charT, ST, SA>::const_iterator, charT, traits>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743206"></a>

## boost::regex_traits::regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 39 · function

```
boost::regex_traits::regex_traits()
```

AST · строки 39–39

```
39 Инициализирует — : implementationT()
39 Пустое тело функции.
```

<a id="sym-1743207"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 55 · prototype

```
double boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::checker(U *,typename U::boost_extensions_tag * =nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743208"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 56 · prototype

```
char boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::checker(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743209"></a>

## boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 57 · prototype

```
T * boost::BOOST_REGEX_DETAIL_NS::has_boost_extensions_tag::get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743210"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 67 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::default_wrapper::error_string(::boost::regex_constants::error_type e) const
```

AST · строки 67–70

```
69 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(e)
```

<a id="sym-1743211"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 71 · function

```
::boost::regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::syntax_type(char_type c) const
```

AST · строки 71–74

```
73 Возвращает (char_type(c & 0x7f) == c) ? get_default_syntax_type(static_cast<char>(c)) : ::boost::regex_constants::syntax_char
```

<a id="sym-1743212"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 75 · function

```
::boost::regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::escape_syntax_type(char_type c) const
```

AST · строки 75–78

```
77 Возвращает (char_type(c & 0x7f) == c) ? get_default_escape_syntax_type(static_cast<char>(c)) : ::boost::regex_constants::escape_type_identity
```

<a id="sym-1743213"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 79 · function

```
std::intmax_t boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toi(const char_type * & p1,const char_type * p2,int radix) const
```

AST · строки 79–82

```
81 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1743214"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 83 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate(char_type c,bool icase) const
```

AST · строки 83–86

```
85 Возвращает (icase ? this->translate_nocase(c) : this->translate(c))
```

<a id="sym-1743215"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 87 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::translate(char_type c) const
```

Возвращает результат BaseT::translate с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает BaseT::translate(c)
```

<a id="sym-1743216"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 91 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::tolower(char_type c) const
```

AST · строки 91–94

```
93 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_lower(c)
```

<a id="sym-1743217"></a>

## boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 95 · function

```
char_type boost::BOOST_REGEX_DETAIL_NS::default_wrapper::toupper(char_type c) const
```

AST · строки 95–98

```
97 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_upper(c)
```

<a id="sym-1743218"></a>

## boost::regex_traits_wrapper::regex_traits_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 121 · function

```
boost::regex_traits_wrapper::regex_traits_wrapper()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1743219"></a>

## boost::regex_traits_wrapper::regex_traits_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 123 · prototype

```
boost::regex_traits_wrapper::regex_traits_wrapper(const regex_traits_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743220"></a>

## boost::regex_traits_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits.hpp, строка 124 · prototype

```
regex_traits_wrapper & boost::regex_traits_wrapper::operator =(const regex_traits_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743221"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 41 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_extended(charT c)
```

AST · строки 41–45

```
43 Операция — typedef typename std::make_unsigned<charT>::type unsigned_type;
44 Возвращает (sizeof(charT) > 1) && (static_cast<unsigned_type>(c) >= 256u)
```

<a id="sym-1743222"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 46 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_extended(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–47

```
47 Возвращает false
```

<a id="sym-1743223"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 49 · function

```
const char * boost::BOOST_REGEX_DETAIL_NS::get_default_syntax(regex_constants::syntax_type n)
```

AST · строки 49–117

```
53 Объявляет — const char* messages[] = { "", "(", ")", "$", "^", ".", "*", "+", "?", "[", "]", "|", "\\", "#", "-", "{", "}", "0123456789", "b", "B", "<", ">", "", "", "A`", "z'", "\n", ",", "a", "f", "n", "r", "t", "v", "x", "c", ":", "=", "e", "", "", "", "", "", "", "", "", "E", "Q", "X", "C", "Z", "G", "!", "p", "P", "N", "gk", "K", "R", };
116 Возвращает ((n >= (sizeof(messages) / sizeof(messages[1]))) ? "" : messages[n])
```

<a id="sym-1743224"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 119 · function

```
const char * boost::BOOST_REGEX_DETAIL_NS::get_default_error_string(regex_constants::error_type n)
```

AST · строки 119–150

```
121 Объявляет — static const char* const s_default_error_messages[] = { "Success", /* REG_NOERROR 0 error_ok */ "No match", /* REG_NOMATCH 1 error_no_match */ "Invalid regular expression.", /* REG_BADPAT 2 error_bad_pattern */ "Invalid collation character.", /* REG_ECOLLATE 3 error_collate */ "Invalid character class name, collating name, or character range.", /* REG_ECTYPE 4 error_ctype */ "Invalid or unterminated escape sequence.", /* REG_EESCAPE 5 error_escape */ "Invalid back reference: specified capturing group does not exist.", /* REG_ESUBREG 6 error_backref */ "Unmatched [ or [^ in character class declaration.", /* REG_EBRACK 7 error_brack */ "Unmatched marking parenthesis ( or \\(.", /* REG_EPAREN 8 error_paren */ "Unmatched quantified repeat operator { or \\{.", /* REG_EBRACE 9 error_brace */ "Invalid content of repeat range.", /* REG_BADBR 10 error_badbrace */ "Invalid range end in character class", /* REG_ERANGE 11 error_range */ "Out of memory.", /* REG_ESPACE 12 error_space NOT USED */ "Invalid preceding regular expression prior to repetition operator.", /* REG_BADRPT 13 error_badrepeat */ "Premature end of regular expression", /* REG_EEND 14 error_end NOT USED */ "Regular expression is too large.", /* REG_ESIZE 15 error_size NOT USED */ "Unmatched ) or \\)", /* REG_ERPAREN 16 error_right_paren NOT USED */ "Empty regular expression.", /* REG_EMPTY 17 error_empty */ "The complexity of matching the regular expression exceeded predefined bounds.  " "Try refactoring the regular expression to make each choice made by the state machine unambiguous.  " "This exception is thrown to prevent \"eternal\" matches that take an " "indefinite period time to locate.", /* REG_ECOMPLEXITY 18 error_complexity */ "Ran out of stack space trying to match the regular expression.", /* REG_ESTACK 19 error_stack */ "Invalid or unterminated Perl (?...) sequence.", /* REG_E_PERL 20 error_perl */ "Unknown error.", /* REG_E_UNKNOWN 21 error_unknown */ };
149 Возвращает (n > ::boost::regex_constants::error_unknown) ? s_default_error_messages[::boost::regex_constants::error_unknown] : s_default_error_messages[n]
```

<a id="sym-1743225"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 152 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::get_default_syntax_type(char c)
```

AST · строки 152–345

```
158 Объявляет — static regex_constants::syntax_type char_syntax[] = { regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_newline, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /* */ // 32 regex_constants::syntax_not, /*!*/ regex_constants::syntax_char, /*"*/ regex_constants::syntax_hash, /*#*/ regex_constants::syntax_dollar, /*$*/ regex_constants::syntax_char, /*%*/ regex_constants::syntax_char, /*&*/ regex_constants::escape_type_end_buffer, /*'*/ regex_constants::syntax_open_mark, /*(*/ regex_constants::syntax_close_mark, /*)*/ regex_constants::syntax_star, /***/ regex_constants::syntax_plus, /*+*/ regex_constants::syntax_comma, /*,*/ regex_constants::syntax_dash, /*-*/ regex_constants::syntax_dot, /*.*/ regex_constants::syntax_char, /*/*/ regex_constants::syntax_digit, /*0*/ regex_constants::syntax_digit, /*1*/ regex_constants::syntax_digit, /*2*/ regex_constants::syntax_digit, /*3*/ regex_constants::syntax_digit, /*4*/ regex_constants::syntax_digit, /*5*/ regex_constants::syntax_digit, /*6*/ regex_constants::syntax_digit, /*7*/ regex_constants::syntax_digit, /*8*/ regex_constants::syntax_digit, /*9*/ regex_constants::syntax_colon, /*:*/ regex_constants::syntax_char, /*;*/ regex_constants::escape_type_left_word, /*<*/ regex_constants::syntax_equal, /*=*/ regex_constants::escape_type_right_word, /*>*/ regex_constants::syntax_question, /*?*/ regex_constants::syntax_char, /*@*/ regex_constants::syntax_char, /*A*/ regex_constants::syntax_char, /*B*/ regex_constants::syntax_char, /*C*/ regex_constants::syntax_char, /*D*/ regex_constants::syntax_char, /*E*/ regex_constants::syntax_char, /*F*/ regex_constants::syntax_char, /*G*/ regex_constants::syntax_char, /*H*/ regex_constants::syntax_char, /*I*/ regex_constants::syntax_char, /*J*/ regex_constants::syntax_char, /*K*/ regex_constants::syntax_char, /*L*/ regex_constants::syntax_char, /*M*/ regex_constants::syntax_char, /*N*/ regex_constants::syntax_char, /*O*/ regex_constants::syntax_char, /*P*/ regex_constants::syntax_char, /*Q*/ regex_constants::syntax_char, /*R*/ regex_constants::syntax_char, /*S*/ regex_constants::syntax_char, /*T*/ regex_constants::syntax_char, /*U*/ regex_constants::syntax_char, /*V*/ regex_constants::syntax_char, /*W*/ regex_constants::syntax_char, /*X*/ regex_constants::syntax_char, /*Y*/ regex_constants::syntax_char, /*Z*/ regex_constants::syntax_open_set, /*[*/ regex_constants::syntax_escape, /*\*/ regex_constants::syntax_close_set, /*]*/ regex_constants::syntax_caret, /*^*/ regex_constants::syntax_char, /*_*/ regex_constants::syntax_char, /*`*/ regex_constants::syntax_char, /*a*/ regex_constants::syntax_char, /*b*/ regex_constants::syntax_char, /*c*/ regex_constants::syntax_char, /*d*/ regex_constants::syntax_char, /*e*/ regex_constants::syntax_char, /*f*/ regex_constants::syntax_char, /*g*/ regex_constants::syntax_char, /*h*/ regex_constants::syntax_char, /*i*/ regex_constants::syntax_char, /*j*/ regex_constants::syntax_char, /*k*/ regex_constants::syntax_char, /*l*/ regex_constants::syntax_char, /*m*/ regex_constants::syntax_char, /*n*/ regex_constants::syntax_char, /*o*/ regex_constants::syntax_char, /*p*/ regex_constants::syntax_char, /*q*/ regex_constants::syntax_char, /*r*/ regex_constants::syntax_char, /*s*/ regex_constants::syntax_char, /*t*/ regex_constants::syntax_char, /*u*/ regex_constants::syntax_char, /*v*/ regex_constants::syntax_char, /*w*/ regex_constants::syntax_char, /*x*/ regex_constants::syntax_char, /*y*/ regex_constants::syntax_char, /*z*/ regex_constants::syntax_open_brace, /*{*/ regex_constants::syntax_or, /*|*/ regex_constants::syntax_close_brace, /*}*/ regex_constants::syntax_char, /*~*/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ regex_constants::syntax_char, /**/ };
344 Возвращает char_syntax[(unsigned char)c]
```

<a id="sym-1743226"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 347 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::get_default_escape_syntax_type(char c)
```

AST · строки 347–540

```
353 Объявляет — static regex_constants::escape_syntax_type char_syntax[] = { regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /* */ // 32 regex_constants::escape_type_identity, /*!*/ regex_constants::escape_type_identity, /*"*/ regex_constants::escape_type_identity, /*#*/ regex_constants::escape_type_identity, /*$*/ regex_constants::escape_type_identity, /*%*/ regex_constants::escape_type_identity, /*&*/ regex_constants::escape_type_end_buffer, /*'*/ regex_constants::syntax_open_mark, /*(*/ regex_constants::syntax_close_mark, /*)*/ regex_constants::escape_type_identity, /***/ regex_constants::syntax_plus, /*+*/ regex_constants::escape_type_identity, /*,*/ regex_constants::escape_type_identity, /*-*/ regex_constants::escape_type_identity, /*.*/ regex_constants::escape_type_identity, /*/*/ regex_constants::escape_type_decimal, /*0*/ regex_constants::escape_type_backref, /*1*/ regex_constants::escape_type_backref, /*2*/ regex_constants::escape_type_backref, /*3*/ regex_constants::escape_type_backref, /*4*/ regex_constants::escape_type_backref, /*5*/ regex_constants::escape_type_backref, /*6*/ regex_constants::escape_type_backref, /*7*/ regex_constants::escape_type_backref, /*8*/ regex_constants::escape_type_backref, /*9*/ regex_constants::escape_type_identity, /*:*/ regex_constants::escape_type_identity, /*;*/ regex_constants::escape_type_left_word, /*<*/ regex_constants::escape_type_identity, /*=*/ regex_constants::escape_type_right_word, /*>*/ regex_constants::syntax_question, /*?*/ regex_constants::escape_type_identity, /*@*/ regex_constants::escape_type_start_buffer, /*A*/ regex_constants::escape_type_not_word_assert, /*B*/ regex_constants::escape_type_C, /*C*/ regex_constants::escape_type_not_class, /*D*/ regex_constants::escape_type_E, /*E*/ regex_constants::escape_type_not_class, /*F*/ regex_constants::escape_type_G, /*G*/ regex_constants::escape_type_not_class, /*H*/ regex_constants::escape_type_not_class, /*I*/ regex_constants::escape_type_not_class, /*J*/ regex_constants::escape_type_reset_start_mark, /*K*/ regex_constants::escape_type_not_class, /*L*/ regex_constants::escape_type_not_class, /*M*/ regex_constants::escape_type_named_char, /*N*/ regex_constants::escape_type_not_class, /*O*/ regex_constants::escape_type_not_property, /*P*/ regex_constants::escape_type_Q, /*Q*/ regex_constants::escape_type_line_ending, /*R*/ regex_constants::escape_type_not_class, /*S*/ regex_constants::escape_type_not_class, /*T*/ regex_constants::escape_type_not_class, /*U*/ regex_constants::escape_type_not_class, /*V*/ regex_constants::escape_type_not_class, /*W*/ regex_constants::escape_type_X, /*X*/ regex_constants::escape_type_not_class, /*Y*/ regex_constants::escape_type_Z, /*Z*/ regex_constants::escape_type_identity, /*[*/ regex_constants::escape_type_identity, /*\*/ regex_constants::escape_type_identity, /*]*/ regex_constants::escape_type_identity, /*^*/ regex_constants::escape_type_identity, /*_*/ regex_constants::escape_type_start_buffer, /*`*/ regex_constants::escape_type_control_a, /*a*/ regex_constants::escape_type_word_assert, /*b*/ regex_constants::escape_type_ascii_control, /*c*/ regex_constants::escape_type_class, /*d*/ regex_constants::escape_type_e, /*e*/ regex_constants::escape_type_control_f, /*f*/ regex_constants::escape_type_extended_backref, /*g*/ regex_constants::escape_type_class, /*h*/ regex_constants::escape_type_class, /*i*/ regex_constants::escape_type_class, /*j*/ regex_constants::escape_type_extended_backref, /*k*/ regex_constants::escape_type_class, /*l*/ regex_constants::escape_type_class, /*m*/ regex_constants::escape_type_control_n, /*n*/ regex_constants::escape_type_class, /*o*/ regex_constants::escape_type_property, /*p*/ regex_constants::escape_type_class, /*q*/ regex_constants::escape_type_control_r, /*r*/ regex_constants::escape_type_class, /*s*/ regex_constants::escape_type_control_t, /*t*/ regex_constants::escape_type_class, /*u*/ regex_constants::escape_type_control_v, /*v*/ regex_constants::escape_type_class, /*w*/ regex_constants::escape_type_hex, /*x*/ regex_constants::escape_type_class, /*y*/ regex_constants::escape_type_end_buffer, /*z*/ regex_constants::syntax_open_brace, /*{*/ regex_constants::syntax_or, /*|*/ regex_constants::syntax_close_brace, /*}*/ regex_constants::escape_type_identity, /*~*/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ regex_constants::escape_type_identity, /**/ };
539 Возвращает char_syntax[(unsigned char)c]
```

<a id="sym-1743227"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 543 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining_implementation(std::uint_least16_t c)
```

AST · строки 543–590

```
545 Объявляет — const std::uint_least16_t combining_ranges[] = { 0x0300, 0x0361, 0x0483, 0x0486, 0x0903, 0x0903, 0x093E, 0x0940, 0x0949, 0x094C, 0x0982, 0x0983, 0x09BE, 0x09C0, 0x09C7, 0x09CC, 0x09D7, 0x09D7, 0x0A3E, 0x0A40, 0x0A83, 0x0A83, 0x0ABE, 0x0AC0, 0x0AC9, 0x0ACC, 0x0B02, 0x0B03, 0x0B3E, 0x0B3E, 0x0B40, 0x0B40, 0x0B47, 0x0B4C, 0x0B57, 0x0B57, 0x0B83, 0x0B83, 0x0BBE, 0x0BBF, 0x0BC1, 0x0BCC, 0x0BD7, 0x0BD7, 0x0C01, 0x0C03, 0x0C41, 0x0C44, 0x0C82, 0x0C83, 0x0CBE, 0x0CBE, 0x0CC0, 0x0CC4, 0x0CC7, 0x0CCB, 0x0CD5, 0x0CD6, 0x0D02, 0x0D03, 0x0D3E, 0x0D40, 0x0D46, 0x0D4C, 0x0D57, 0x0D57, 0x0F7F, 0x0F7F, 0x20D0, 0x20E1, 0x3099, 0x309A, 0xFE20, 0xFE23, 0xffff, 0xffff, };
584 Объявляет — const std::uint_least16_t* p = combining_ranges + 1;
585 Цикл с условием — while (*p < c)
585   Обновляет p операцией += с 2
586 Операция — --p
587 Если ((c >= *p) && (c <= *(p + 1)))
588   Возвращает true
589 Возвращает false
```

<a id="sym-1743228"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 593 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(charT c)
```

AST · строки 593–596

```
595 Возвращает (c <= static_cast<charT>(0)) ? false : ((c >= static_cast<charT>((std::numeric_limits<uint_least16_t>::max)())) ? false : is_combining_implementation(static_cast<unsigned short>(c)))
```

<a id="sym-1743229"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 598 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 598–601

```
600 Возвращает false
```

<a id="sym-1743230"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 603 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(signed char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 603–606

```
605 Возвращает false
```

<a id="sym-1743231"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 608 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(unsigned char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–611

```
610 Возвращает false
```

<a id="sym-1743232"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 614 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 614–617

```
616 Возвращает is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1743233"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 621 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 621–624

```
623 Возвращает is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1743234"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 627 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_combining(wchar_t c)
```

AST · строки 627–630

```
629 Возвращает (c >= (std::numeric_limits<uint_least16_t>::max)()) ? false : is_combining_implementation(static_cast<unsigned short>(c))
```

<a id="sym-1743235"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 638 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_separator(charT c)
```

AST · строки 638–647

```
640 Возвращает BOOST_REGEX_MAKE_BOOL( (c == static_cast<charT>('\n')) || (c == static_cast<charT>('\r')) || (c == static_cast<charT>('\f')) || (static_cast<std::uint16_t>(c) == 0x2028u) || (static_cast<std::uint16_t>(c) == 0x2029u) || (static_cast<std::uint16_t>(c) == 0x85u))
```

<a id="sym-1743236"></a>

## boost::BOOST_REGEX_DETAIL_NS::is_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 649 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::is_separator(char c)
```

AST · строки 649–652

```
651 Возвращает BOOST_REGEX_MAKE_BOOL((c == '\n') || (c == '\r') || (c == '\f'))
```

<a id="sym-1743237"></a>

## boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 657 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::lookup_default_collate_name(const std::string & name)
```

AST · строки 657–727

```
662 Объявляет — static const char* def_coll_names[] = { "NUL", "SOH", "STX", "ETX", "EOT", "ENQ", "ACK", "alert", "backspace", "tab", "newline", "vertical-tab", "form-feed", "carriage-return", "SO", "SI", "DLE", "DC1", "DC2", "DC3", "DC4", "NAK", "SYN", "ETB", "CAN", "EM", "SUB", "ESC", "IS4", "IS3", "IS2", "IS1", "space", "exclamation-mark", "quotation-mark", "number-sign", "dollar-sign", "percent-sign", "ampersand", "apostrophe", "left-parenthesis", "right-parenthesis", "asterisk", "plus-sign", "comma", "hyphen", "period", "slash", "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "colon", "semicolon", "less-than-sign", "equals-sign", "greater-than-sign", "question-mark", "commercial-at", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "left-square-bracket", "backslash", "right-square-bracket", "circumflex", "underscore", "grave-accent", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "left-curly-bracket", "vertical-line", "right-curly-bracket", "tilde", "DEL", "", };
683 Объявляет — static const char* def_multi_coll[] = { "ae", "Ae", "AE", "ch", "Ch", "CH", "ll", "Ll", "LL", "ss", "Ss", "SS", "nj", "Nj", "NJ", "dz", "Dz", "DZ", "lj", "Lj", "LJ", "", };
708 Объявляет — unsigned int i = 0;
709 Цикл с условием — while (*def_coll_names[i])
711   Если (def_coll_names[i] == name)
713     Возвращает std::string(1, char(i))
715   Операция — ++i
717 Записывает в i значение 0
718 Цикл с условием — while (*def_multi_coll[i])
720   Если (def_multi_coll[i] == name)
722     Возвращает def_multi_coll[i]
724   Операция — ++i
726 Возвращает std::string()
```

<a id="sym-1743238"></a>

## boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 739 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator <(const character_pointer_range & r) const
```

Возвращает результат std::lexicographical_compare с аргументами p1, p2, r.p1, r.p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает std::lexicographical_compare(p1, p2, r.p1, r.p2)
```

<a id="sym-1743239"></a>

## boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 743 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::character_pointer_range::operator ==(const character_pointer_range & r) const
```

AST · строки 743–763

```
749 Ветка препроцессора — #ifdef __cpp_lib_robust_nonmodifying_seq_ops
750   Возвращает std::equal(p1, p2, r.p1, r.p2)
751   Ветка препроцессора — #elif defined(BOOST_REGEX_MSVC)
752     Если (((p2 - p1) != (r.p2 - r.p1)))
753       Возвращает false
754     Объявляет — const charT* with = r.p1;
755     Объявляет — const charT* pos = p1;
756     Цикл с условием — while (pos != p2)
757       Если (*pos++ != *with++)
757         Возвращает false
758     Возвращает true
760     Ветка препроцессора — #else
761       Возвращает ((p2 - p1) == (r.p2 - r.p1)) && std::equal(p1, p2, r.p1)
```

<a id="sym-1743240"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_default_class_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 766 · function

```
int boost::BOOST_REGEX_DETAIL_NS::get_default_class_id(const charT * p1,const charT * p2)
```

AST · строки 766–818

```
768 Объявляет — static const charT data[73] = { 'a', 'l', 'n', 'u', 'm', 'a', 'l', 'p', 'h', 'a', 'b', 'l', 'a', 'n', 'k', 'c', 'n', 't', 'r', 'l', 'd', 'i', 'g', 'i', 't', 'g', 'r', 'a', 'p', 'h', 'l', 'o', 'w', 'e', 'r', 'p', 'r', 'i', 'n', 't', 'p', 'u', 'n', 'c', 't', 's', 'p', 'a', 'c', 'e', 'u', 'n', 'i', 'c', 'o', 'd', 'e', 'u', 'p', 'p', 'e', 'r', 'v', 'w', 'o', 'r', 'd', 'x', 'd', 'i', 'g', 'i', 't', };
786 Объявляет — static const character_pointer_range<charT> ranges[21] = { {data+0, data+5,}, // alnum {data+5, data+10,}, // alpha {data+10, data+15,}, // blank {data+15, data+20,}, // cntrl {data+20, data+21,}, // d {data+20, data+25,}, // digit {data+25, data+30,}, // graph {data+29, data+30,}, // h {data+30, data+31,}, // l {data+30, data+35,}, // lower {data+35, data+40,}, // print {data+40, data+45,}, // punct {data+45, data+46,}, // s {data+45, data+50,}, // space {data+57, data+58,}, // u {data+50, data+57,}, // unicode {data+57, data+62,}, // upper {data+62, data+63,}, // v {data+63, data+64,}, // w {data+63, data+67,}, // word {data+67, data+73,}, // xdigit };
810 Объявляет — const character_pointer_range<charT>* ranges_begin = ranges;
811 Объявляет — const character_pointer_range<charT>* ranges_end = ranges + (sizeof(ranges)/sizeof(ranges[0]));
813 Объявляет — character_pointer_range<charT> t = { p1, p2, };
814 Объявляет — const character_pointer_range<charT>* p = std::lower_bound(ranges_begin, ranges_end, t);
815 Если ((p != ranges_end) && (t == *p))
816   Возвращает static_cast<int>(p - ranges)
817 Возвращает -1
```

<a id="sym-1743241"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 824 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const charT * p)
```

AST · строки 824–833

```
826 Объявляет — std::ptrdiff_t n = 0;
827 Цикл с условием — while(*p)
829   Операция — ++p
830   Операция — ++n
832 Возвращает n
```

<a id="sym-1743242"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 835 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const char * p)
```

AST · строки 835–838

```
837 Возвращает (std::strlen)(p)
```

<a id="sym-1743243"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 841 · function

```
std::ptrdiff_t boost::BOOST_REGEX_DETAIL_NS::global_length(const wchar_t * p)
```

AST · строки 841–844

```
843 Возвращает (std::ptrdiff_t)(std::wcslen)(p)
```

<a id="sym-1743244"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 847 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::global_lower(charT c)
```

AST · строки 847–850

```
849 Возвращает c
```

<a id="sym-1743245"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 852 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::global_upper(charT c)
```

AST · строки 852–855

```
854 Возвращает c
```

<a id="sym-1743246"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 857 · function

```
char boost::BOOST_REGEX_DETAIL_NS::do_global_lower(char c)
```

AST · строки 857–860

```
859 Возвращает static_cast<char>((std::tolower)((unsigned char)c))
```

<a id="sym-1743247"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 862 · function

```
char boost::BOOST_REGEX_DETAIL_NS::do_global_upper(char c)
```

AST · строки 862–865

```
864 Возвращает static_cast<char>((std::toupper)((unsigned char)c))
```

<a id="sym-1743248"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 867 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::do_global_lower(wchar_t c)
```

AST · строки 867–870

```
869 Возвращает (std::towlower)(c)
```

<a id="sym-1743249"></a>

## boost::BOOST_REGEX_DETAIL_NS::do_global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 872 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::do_global_upper(wchar_t c)
```

AST · строки 872–875

```
874 Возвращает (std::towupper)(c)
```

<a id="sym-1743250"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 887 · function

```
char boost::BOOST_REGEX_DETAIL_NS::global_lower(char c)
```

Возвращает результат do_global_lower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–887

```
887 Возвращает do_global_lower(c)
```

<a id="sym-1743251"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 888 · function

```
char boost::BOOST_REGEX_DETAIL_NS::global_upper(char c)
```

Возвращает результат do_global_upper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает do_global_upper(c)
```

<a id="sym-1743252"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 890 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::global_lower(wchar_t c)
```

Возвращает результат do_global_lower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает do_global_lower(c)
```

<a id="sym-1743253"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 891 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::global_upper(wchar_t c)
```

Возвращает результат do_global_upper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает do_global_upper(c)
```

<a id="sym-1743254"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 895 · function

```
int boost::BOOST_REGEX_DETAIL_NS::global_value(charT c)
```

AST · строки 895–911

```
897 Объявляет — static const charT zero = '0';
898 Объявляет — static const charT nine = '9';
899 Объявляет — static const charT a = 'a';
900 Объявляет — static const charT f = 'f';
901 Объявляет — static const charT A = 'A';
902 Объявляет — static const charT F = 'F';
904 Если (c > f)
904   Возвращает -1
905 Если (c >= a)
905   Возвращает 10 + (c - a)
906 Если (c > F)
906   Возвращает -1
907 Если (c >= A)
907   Возвращает 10 + (c - A)
908 Если (c > nine)
908   Возвращает -1
909 Если (c >= zero)
909   Возвращает c - zero
910 Возвращает -1
```

<a id="sym-1743255"></a>

## boost::BOOST_REGEX_DETAIL_NS::global_toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 913 · function

```
std::intmax_t boost::BOOST_REGEX_DETAIL_NS::global_toi(const charT * & p1,const charT * p2,int radix,const traits & t)
```

AST · строки 913–933

```
915 Операция — (void)t
916 Объявляет — std::intmax_t limit = (std::numeric_limits<std::intmax_t>::max)() / radix;
917 Объявляет — std::intmax_t next_value = t.value(*p1, radix);
918 Если ((p1 == p2) || (next_value < 0) || (next_value >= radix))
919   Возвращает -1
920 Объявляет — std::intmax_t result = 0;
921 Цикл с условием — while(p1 != p2)
923   Записывает в next_value значение t.value(*p1, radix)
924   Если ((next_value < 0) || (next_value >= radix))
925     Выходит из ближайшего цикла или switch — break;
926   Обновляет result операцией *= с radix
927   Обновляет result операцией += с next_value
928   Операция — ++p1
929   Если (result > limit)
930     Возвращает -1
932 Возвращает result
```

<a id="sym-1743256"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 936 · function

```
std::enable_if<(sizeof (charT)>1),const charT * >::type boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string()
```

AST · строки 936–955

```
938 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
939   Операция — # pragma warning(push)
940   Операция — # pragma warning(disable:4309 4245)
942 Объявляет — static const charT e1[] = { '(', '?', '-', 'x', ':', '(', '?', '>', '\x0D', '\x0A', '?', '|', '[', '\x0A', '\x0B', '\x0C', static_cast<charT>(0x85), static_cast<charT>(0x2028), static_cast<charT>(0x2029), ']', ')', ')', '\0' };
945 Объявляет — static const charT e2[] = { '(', '?', '-', 'x', ':', '(', '?', '>', '\x0D', '\x0A', '?', '|', '[', '\x0A', '\x0B', '\x0C', static_cast<charT>(0x85), ']', ')', ')', '\0' };
948 Объявляет — charT c = static_cast<charT>(0x2029u);
949 Объявляет — bool b = (static_cast<unsigned>(c) == 0x2029u);
951 Возвращает (b ? e1 : e2)
952 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
953   Операция — # pragma warning(pop)
```

<a id="sym-1743257"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_traits_defaults.hpp, строка 958 · function

```
std::enable_if<(sizeof (charT)==1),const charT * >::type boost::BOOST_REGEX_DETAIL_NS::get_escape_R_string()
```

AST · строки 958–991

```
960 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
961   Операция — # pragma warning(push)
962   Операция — # pragma warning(disable:4309 4245)
964 Объявляет — static const charT e2[] = { static_cast<charT>('('), static_cast<charT>('?'), static_cast<charT>('-'), static_cast<charT>('x'), static_cast<charT>(':'), static_cast<charT>('('), static_cast<charT>('?'), static_cast<charT>('>'), static_cast<charT>('\x0D'), static_cast<charT>('\x0A'), static_cast<charT>('?'), static_cast<charT>('|'), static_cast<charT>('['), static_cast<charT>('\x0A'), static_cast<charT>('\x0B'), static_cast<charT>('\x0C'), static_cast<charT>('\x85'), static_cast<charT>(']'), static_cast<charT>(')'), static_cast<charT>(')'), static_cast<charT>('\0') };
987 Возвращает e2
988 Ветка препроцессора — #ifdef BOOST_REGEX_MSVC
989   Операция — # pragma warning(pop)
```

<a id="sym-1743258"></a>

## boost::BOOST_REGEX_DETAIL_NS::pointer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 53 · function

```
void boost::BOOST_REGEX_DETAIL_NS::pointer_destroy(T * p)
```

AST · строки 53–54

```
54 Вызывает p->~T()
54 Операция — (void)p
```

<a id="sym-1743259"></a>

## boost::BOOST_REGEX_DETAIL_NS::pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 61 · function

```
void boost::BOOST_REGEX_DETAIL_NS::pointer_construct(T * p,const T & t)
```

AST · строки 61–62

```
62 Операция — new (p) T(t)
```

<a id="sym-1743260"></a>

## boost::BOOST_REGEX_DETAIL_NS::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 92 · function

```
OutputIterator boost::BOOST_REGEX_DETAIL_NS::copy(InputIterator first,InputIterator last,OutputIterator dest)
```

AST · строки 92–101

```
98 Цикл с условием — while (first != last)
99   Записывает в *dest++ значение *first++
100 Возвращает dest
```

<a id="sym-1743261"></a>

## boost::BOOST_REGEX_DETAIL_NS::strcpy_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 113 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::strcpy_s(char * strDestination,std::size_t sizeInBytes,const char * strSource)
```

AST · строки 113–124

```
119 Объявляет — std::size_t lenSourceWithNull = std::strlen(strSource) + 1;
120 Если (lenSourceWithNull > sizeInBytes)
121   Возвращает 1
122 Вызывает std::memcpy(strDestination, strSource, lenSourceWithNull)
123 Возвращает 0
```

<a id="sym-1743262"></a>

## boost::BOOST_REGEX_DETAIL_NS::strcat_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 125 · function

```
std::size_t boost::BOOST_REGEX_DETAIL_NS::strcat_s(char * strDestination,std::size_t sizeInBytes,const char * strSource)
```

AST · строки 125–137

```
131 Объявляет — std::size_t lenSourceWithNull = std::strlen(strSource) + 1;
132 Объявляет — std::size_t lenDestination = std::strlen(strDestination);
133 Если (lenSourceWithNull + lenDestination > sizeInBytes)
134   Возвращает 1
135 Вызывает std::memcpy(strDestination + lenDestination, strSource, lenSourceWithNull)
136 Возвращает 0
```

<a id="sym-1743263"></a>

## boost::BOOST_REGEX_DETAIL_NS::overflow_error_if_not_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/regex_workaround.hpp, строка 141 · function

```
void boost::BOOST_REGEX_DETAIL_NS::overflow_error_if_not_zero(std::size_t i)
```

AST · строки 141–152

```
143 Если (i)
145   Объявляет — std::overflow_error e("String buffer too small");
146   Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
147     Вызывает boost::throw_exception(e)
148     Ветка препроцессора — #else
149       Выбрасывает исключение — throw e;
```

<a id="sym-1743264"></a>

## boost::BOOST_REGEX_DETAIL_NS::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/states.hpp, строка 122 · prototype

```
std::ostream & boost::BOOST_REGEX_DETAIL_NS::operator <<(std::ostream &,syntax_element_type)
```

Комментарий исходника

```
dwa 09/26/00 - This is needed to suppress warnings about an ambiguous conversion
```

<a id="sym-1743265"></a>

## boost::BOOST_REGEX_DETAIL_NS::re_is_set_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/states.hpp, строка 288 · prototype

```
iterator boost::BOOST_REGEX_DETAIL_NS::re_is_set_member(iterator next,iterator last,const re_set_long<char_classT> * set_,const regex_data<charT,traits_type> & e,bool icase)
```

[Разбор связанной реализации](symbols-1743.md#sym-1742827)

<a id="sym-1743266"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 35 · function

```
boost::sub_match::sub_match()
```

AST · строки 35–35

```
35 Инициализирует — : std::pair<BidiIterator, BidiIterator>(), matched(false)
35 Пустое тело функции.
```

<a id="sym-1743267"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 36 · function

```
boost::sub_match::sub_match(BidiIterator i)
```

AST · строки 36–36

```
36 Инициализирует — : std::pair<BidiIterator, BidiIterator>(i, i), matched(false)
36 Пустое тело функции.
```

<a id="sym-1743268"></a>

## boost::sub_match::operator std::basic_string<value_type,T,A>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 38 · function

```
boost::sub_match::operator std::basic_string<value_type,T,A>() const
```

Границы Ctags · строки 38–41

```
40 Возвращает matched ? std::basic_string<value_type, T, A>(this->first, this->second) : std::basic_string<value_type, T, A>()
```

<a id="sym-1743269"></a>

## boost::sub_match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 42 · function

```
difference_type boost::sub_match::length() const
```

AST · строки 42–46

```
44 Объявляет — difference_type n = matched ? std::distance((BidiIterator)this->first, (BidiIterator)this->second) : 0;
45 Возвращает n
```

<a id="sym-1743270"></a>

## boost::sub_match::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 47 · function

```
std::basic_string<value_type> boost::sub_match::str() const
```

AST · строки 47–62

```
49 Объявляет — std::basic_string<value_type> result;
50 Если (matched)
52   Объявляет — std::size_t len = std::distance((BidiIterator)this->first, (BidiIterator)this->second);
53   Вызывает result.reserve(len)
54   Объявляет — BidiIterator i = this->first;
55   Цикл с условием — while(i != this->second)
57     Вызывает result.append(1, *i)
58     Операция — ++i
61 Возвращает result
```

<a id="sym-1743271"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 63 · function

```
int boost::sub_match::compare(const sub_match & s) const
```

AST · строки 63–68

```
65 Если (matched != s.matched)
66   Возвращает static_cast<int>(matched) - static_cast<int>(s.matched)
67 Возвращает str().compare(s.str())
```

<a id="sym-1743272"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 69 · function

```
int boost::sub_match::compare(const std::basic_string<value_type> & s) const
```

AST · строки 69–72

```
71 Возвращает str().compare(s)
```

<a id="sym-1743273"></a>

## boost::sub_match::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 73 · function

```
int boost::sub_match::compare(const value_type * p) const
```

AST · строки 73–76

```
75 Возвращает str().compare(p)
```

<a id="sym-1743274"></a>

## boost::sub_match::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 78 · function

```
bool boost::sub_match::operator ==(const sub_match & that) const
```

AST · строки 78–79

```
79 Возвращает compare(that) == 0
```

<a id="sym-1743275"></a>

## boost::sub_match::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 80 · function

```
bool boost::sub_match::operator !=(const sub_match & that) const
```

AST · строки 80–81

```
81 Возвращает compare(that) != 0
```

<a id="sym-1743276"></a>

## boost::sub_match::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 82 · function

```
bool boost::sub_match::operator <(const sub_match & that) const
```

AST · строки 82–83

```
83 Возвращает compare(that) < 0
```

<a id="sym-1743277"></a>

## boost::sub_match::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 84 · function

```
bool boost::sub_match::operator >(const sub_match & that) const
```

AST · строки 84–85

```
85 Возвращает compare(that) > 0
```

<a id="sym-1743278"></a>

## boost::sub_match::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 86 · function

```
bool boost::sub_match::operator <=(const sub_match & that) const
```

AST · строки 86–87

```
87 Возвращает compare(that) <= 0
```

<a id="sym-1743279"></a>

## boost::sub_match::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 88 · function

```
bool boost::sub_match::operator >=(const sub_match & that) const
```

AST · строки 88–89

```
89 Возвращает compare(that) >= 0
```

<a id="sym-1743280"></a>

## boost::sub_match::captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 94 · function

```
const capture_sequence_type & boost::sub_match::captures() const
```

Границы Ctags · строки 94–99

```
96 Если (!m_captures)
97   Вызывает m_captures.reset(new capture_sequence_type())
98 Возвращает *m_captures
```

<a id="sym-1743281"></a>

## boost::sub_match::get_captures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 103 · function

```
capture_sequence_type & boost::sub_match::get_captures() const
```

Границы Ctags · строки 103–108

```
105 Если (!m_captures)
106   Вызывает m_captures.reset(new capture_sequence_type())
107 Возвращает *m_captures
```

<a id="sym-1743282"></a>

## boost::sub_match::sub_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 115 · function

```
boost::sub_match::sub_match(const sub_match & that,bool deep_copy=true)
```

Границы Ctags · строки 115–129

```
124 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
125   Если (that.m_captures)
126     Если (deep_copy)
127       Вызывает m_captures.reset(new capture_sequence_type(*(that.m_captures)))
```

<a id="sym-1743283"></a>

## boost::sub_match::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 130 · function

```
sub_match & boost::sub_match::operator =(const sub_match & that)
```

Границы Ctags · строки 130–140

```
132 Записывает в this->first значение that.first
133 Записывает в this->second значение that.second
134 Записывает в matched значение that.matched
135 Ветка препроцессора — #ifdef BOOST_REGEX_MATCH_EXTRA
136   Если (that.m_captures)
137     Записывает в get_captures() значение *(that.m_captures)
139 Возвращает *this
```

<a id="sym-1743284"></a>

## boost::sub_match::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 144 · function

```
BidiIterator boost::sub_match::begin() const
```

AST · строки 144–144

```
144 Возвращает this->first
```

<a id="sym-1743285"></a>

## boost::sub_match::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 145 · function

```
BidiIterator boost::sub_match::end() const
```

AST · строки 145–145

```
145 Возвращает this->second
```

<a id="sym-1743286"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 157 · function

```
bool boost::operator ==(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 157–159

```
159 Возвращает s.compare(m.str()) == 0
```

<a id="sym-1743287"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 161 · function

```
bool boost::operator !=(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 161–163

```
163 Возвращает s.compare(m.str()) != 0
```

<a id="sym-1743288"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 165 · function

```
bool boost::operator <(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 165–167

```
167 Возвращает s.compare(m.str()) < 0
```

<a id="sym-1743289"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 169 · function

```
bool boost::operator <=(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 169–171

```
171 Возвращает s.compare(m.str()) <= 0
```

<a id="sym-1743290"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 173 · function

```
bool boost::operator >=(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 173–175

```
175 Возвращает s.compare(m.str()) >= 0
```

<a id="sym-1743291"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 177 · function

```
bool boost::operator >(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 177–179

```
179 Возвращает s.compare(m.str()) > 0
```

<a id="sym-1743292"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 182 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 182–184

```
184 Возвращает m.str().compare(s) == 0
```

<a id="sym-1743293"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 186 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 186–188

```
188 Возвращает m.str().compare(s) != 0
```

<a id="sym-1743294"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 190 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 190–192

```
192 Возвращает m.str().compare(s) < 0
```

<a id="sym-1743295"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 194 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 194–196

```
196 Возвращает m.str().compare(s) > 0
```

<a id="sym-1743296"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 198 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 198–200

```
200 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1743297"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 202 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 202–204

```
204 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1743298"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 207 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 207–209

```
209 Возвращает m.str().compare(s) == 0
```

<a id="sym-1743299"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 211 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 211–213

```
213 Возвращает m.str().compare(s) != 0
```

<a id="sym-1743300"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 215 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 215–217

```
217 Возвращает m.str().compare(s) > 0
```

<a id="sym-1743301"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 219 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 219–221

```
221 Возвращает m.str().compare(s) < 0
```

<a id="sym-1743302"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 223 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 223–225

```
225 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1743303"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 227 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 227–229

```
229 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1743304"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 232 · function

```
bool boost::operator ==(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 232–234

```
234 Возвращает m.str().compare(s) == 0
```

<a id="sym-1743305"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 236 · function

```
bool boost::operator !=(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 236–238

```
238 Возвращает m.str().compare(s) != 0
```

<a id="sym-1743306"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 240 · function

```
bool boost::operator <(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 240–242

```
242 Возвращает m.str().compare(s) > 0
```

<a id="sym-1743307"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 244 · function

```
bool boost::operator >(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 244–246

```
246 Возвращает m.str().compare(s) < 0
```

<a id="sym-1743308"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 248 · function

```
bool boost::operator <=(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 248–250

```
250 Возвращает m.str().compare(s) >= 0
```

<a id="sym-1743309"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 252 · function

```
bool boost::operator >=(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 252–254

```
254 Возвращает m.str().compare(s) <= 0
```

<a id="sym-1743310"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 258 · function

```
bool boost::operator ==(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 258–260

```
260 Возвращает m.str().compare(0, m.length(), &s, 1) == 0
```

<a id="sym-1743311"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 262 · function

```
bool boost::operator !=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 262–264

```
264 Возвращает m.str().compare(0, m.length(), &s, 1) != 0
```

<a id="sym-1743312"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 266 · function

```
bool boost::operator >(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 266–268

```
268 Возвращает m.str().compare(0, m.length(), &s, 1) > 0
```

<a id="sym-1743313"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 270 · function

```
bool boost::operator <(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 270–272

```
272 Возвращает m.str().compare(0, m.length(), &s, 1) < 0
```

<a id="sym-1743314"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 274 · function

```
bool boost::operator >=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 274–276

```
276 Возвращает m.str().compare(0, m.length(), &s, 1) >= 0
```

<a id="sym-1743315"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 278 · function

```
bool boost::operator <=(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 278–280

```
280 Возвращает m.str().compare(0, m.length(), &s, 1) <= 0
```

<a id="sym-1743316"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 283 · function

```
bool boost::operator ==(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 283–285

```
285 Возвращает m.str().compare(0, m.length(), &s, 1) == 0
```

<a id="sym-1743317"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 287 · function

```
bool boost::operator !=(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 287–289

```
289 Возвращает m.str().compare(0, m.length(), &s, 1) != 0
```

<a id="sym-1743318"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 291 · function

```
bool boost::operator <(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 291–293

```
293 Возвращает m.str().compare(0, m.length(), &s, 1) > 0
```

<a id="sym-1743319"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 295 · function

```
bool boost::operator >(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 295–297

```
297 Возвращает m.str().compare(0, m.length(), &s, 1) < 0
```

<a id="sym-1743320"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 299 · function

```
bool boost::operator <=(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 299–301

```
301 Возвращает m.str().compare(0, m.length(), &s, 1) >= 0
```

<a id="sym-1743321"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 303 · function

```
bool boost::operator >=(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 303–305

```
305 Возвращает m.str().compare(0, m.length(), &s, 1) <= 0
```

<a id="sym-1743322"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 310 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> boost::operator +(const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 310–316

```
313 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type, traits, Allocator> result;
314 Вызывает result.reserve(s.size() + m.length() + 1)
315 Возвращает result.append(s).append(m.first, m.second)
```

<a id="sym-1743323"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 319 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> boost::operator +(const sub_match<RandomAccessIterator> & m,const std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type,traits,Allocator> & s)
```

AST · строки 319–325

```
322 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type, traits, Allocator> result;
323 Вызывает result.reserve(s.size() + m.length() + 1)
324 Возвращает result.append(m.first, m.second).append(s)
```

<a id="sym-1743324"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 328 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> boost::operator +(typename std::iterator_traits<RandomAccessIterator>::value_type const * s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 328–334

```
331 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> result;
332 Вызывает result.reserve(std::char_traits<typename std::iterator_traits<RandomAccessIterator>::value_type>::length(s) + m.length() + 1)
333 Возвращает result.append(s).append(m.first, m.second)
```

<a id="sym-1743325"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 337 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const * s)
```

AST · строки 337–343

```
340 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> result;
341 Вызывает result.reserve(std::char_traits<typename std::iterator_traits<RandomAccessIterator>::value_type>::length(s) + m.length() + 1)
342 Возвращает result.append(m.first, m.second).append(s)
```

<a id="sym-1743326"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 346 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> boost::operator +(typename std::iterator_traits<RandomAccessIterator>::value_type const & s,const sub_match<RandomAccessIterator> & m)
```

AST · строки 346–352

```
349 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> result;
350 Вызывает result.reserve(m.length() + 2)
351 Возвращает result.append(1, s).append(m.first, m.second)
```

<a id="sym-1743327"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 355 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m,typename std::iterator_traits<RandomAccessIterator>::value_type const & s)
```

AST · строки 355–361

```
358 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> result;
359 Вызывает result.reserve(m.length() + 2)
360 Возвращает result.append(m.first, m.second).append(1, s)
```

<a id="sym-1743328"></a>

## boost::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 364 · function

```
std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> boost::operator +(const sub_match<RandomAccessIterator> & m1,const sub_match<RandomAccessIterator> & m2)
```

AST · строки 364–370

```
367 Объявляет — std::basic_string<typename std::iterator_traits<RandomAccessIterator>::value_type> result;
368 Вызывает result.reserve(m1.length() + m2.length() + 1)
369 Возвращает result.append(m1.first, m1.second).append(m2.first, m2.second)
```

<a id="sym-1743329"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/sub_match.hpp, строка 373 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const sub_match<RandomAccessIterator> & s)
```

AST · строки 373–377

```
376 Возвращает (os << s.str())
```

<a id="sym-1743330"></a>

## boost::u32regex_iterator_implementation::u32regex_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 36 · function

```
boost::u32regex_iterator_implementation::u32regex_iterator_implementation(const regex_type * p,BidirectionalIterator last,match_flag_type f)
```

AST · строки 36–37

```
37 Инициализирует — : base(), end(last), re(*p), flags(f)
37 Пустое тело функции.
```

<a id="sym-1743331"></a>

## boost::u32regex_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 38 · function

```
bool boost::u32regex_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 38–42

```
40 Записывает в base значение first
41 Возвращает u32regex_search(first, end, what, re, flags, base)
```

<a id="sym-1743332"></a>

## boost::u32regex_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 43 · function

```
bool boost::u32regex_iterator_implementation::compare(const u32regex_iterator_implementation & that)
```

AST · строки 43–47

```
45 Если (this == &that)
45   Возвращает true
46 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1743333"></a>

## boost::u32regex_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 48 · function

```
const match_results<BidirectionalIterator> & boost::u32regex_iterator_implementation::get()
```

Границы Ctags · строки 48–49

```
49 Возвращает what
```

<a id="sym-1743334"></a>

## boost::u32regex_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 50 · function

```
bool boost::u32regex_iterator_implementation::next()
```

AST · строки 50–64

```
54 Объявляет — BidirectionalIterator next_start = what[0].second;
55 Объявляет — match_flag_type f(flags);
56 Если (!what.length())
57   Обновляет f операцией |= с regex_constants::match_not_initial_null
60 Объявляет — bool result = u32regex_search(next_start, end, what, re, f, base);
61 Если (result)
62   Вызывает what.set_base(base)
63 Возвращает result
```

<a id="sym-1743335"></a>

## boost::u32regex_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 66 · prototype

```
u32regex_iterator_implementation & boost::u32regex_iterator_implementation::operator =(const u32regex_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743336"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 84 · function

```
boost::u32regex_iterator::u32regex_iterator()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1743337"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 85 · function

```
boost::u32regex_iterator::u32regex_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,match_flag_type m=match_default)
```

AST · строки 85–94

```
88 Инициализирует — : pdata(new impl(&re, b, m))
90 Если (!pdata->init(a))
92   Вызывает pdata.reset()
```

<a id="sym-1743338"></a>

## boost::u32regex_iterator::u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 95 · function

```
boost::u32regex_iterator::u32regex_iterator(const u32regex_iterator & that)
```

AST · строки 95–96

```
96 Инициализирует — : pdata(that.pdata)
96 Пустое тело функции.
```

<a id="sym-1743339"></a>

## boost::u32regex_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 97 · function

```
u32regex_iterator & boost::u32regex_iterator::operator =(const u32regex_iterator & that)
```

Границы Ctags · строки 97–101

```
99 Записывает в pdata значение that.pdata
100 Возвращает *this
```

<a id="sym-1743340"></a>

## boost::u32regex_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 102 · function

```
bool boost::u32regex_iterator::operator ==(const u32regex_iterator & that) const
```

AST · строки 102–107

```
104 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
105   Возвращает pdata.get() == that.pdata.get()
106 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1743341"></a>

## boost::u32regex_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 108 · function

```
bool boost::u32regex_iterator::operator !=(const u32regex_iterator & that) const
```

AST · строки 108–109

```
109 Возвращает !(*this == that)
```

<a id="sym-1743342"></a>

## boost::u32regex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 110 · function

```
const value_type & boost::u32regex_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–111

```
111 Возвращает pdata->get()
```

<a id="sym-1743343"></a>

## boost::u32regex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 112 · function

```
const value_type * boost::u32regex_iterator::operator ->() const
```

AST · строки 112–113

```
113 Возвращает &(pdata->get())
```

<a id="sym-1743344"></a>

## boost::u32regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 114 · function

```
u32regex_iterator & boost::u32regex_iterator::operator ++()
```

Границы Ctags · строки 114–122

```
116 Вызывает cow()
117 Если (0 == pdata->next())
119   Вызывает pdata.reset()
121 Возвращает *this
```

<a id="sym-1743345"></a>

## boost::u32regex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 123 · function

```
u32regex_iterator boost::u32regex_iterator::operator ++(int)
```

AST · строки 123–128

```
125 Объявляет — u32regex_iterator result(*this);
126 Операция — ++(*this)
127 Возвращает result
```

<a id="sym-1743346"></a>

## boost::u32regex_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 133 · function

```
void boost::u32regex_iterator::cow()
```

AST · строки 133–140

```
136 Если (pdata.get() && (pdata.use_count() > 1))
138   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1743347"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 147 · function

```
u32regex_iterator<const char * > boost::make_u32regex_iterator(const char * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 147–150

```
149 Возвращает u32regex_iterator<const char*>(p, p+std::strlen(p), e, m)
```

<a id="sym-1743348"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 152 · function

```
u32regex_iterator<const wchar_t * > boost::make_u32regex_iterator(const wchar_t * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 152–155

```
154 Возвращает u32regex_iterator<const wchar_t*>(p, p+std::wcslen(p), e, m)
```

<a id="sym-1743349"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 158 · function

```
u32regex_iterator<const UChar * > boost::make_u32regex_iterator(const UChar * p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 158–161

```
160 Возвращает u32regex_iterator<const UChar*>(p, p+u_strlen(p), e, m)
```

<a id="sym-1743350"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 164 · function

```
u32regex_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 164–168

```
166 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
167 Возвращает u32regex_iterator<iter_type>(p.begin(), p.end(), e, m)
```

<a id="sym-1743351"></a>

## boost::make_u32regex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_iterator.hpp, строка 169 · function

```
u32regex_iterator<const UChar * > boost::make_u32regex_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 169–172

```
171 Возвращает u32regex_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, m)
```

<a id="sym-1743352"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 45 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,int sub,match_flag_type f)
```

AST · строки 45–46

```
46 Инициализирует — : end(last), re(*p), flags(f)
46 Вызывает subs.push_back(sub)
```

<a id="sym-1743353"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 47 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const std::vector<int> & v,match_flag_type f)
```

AST · строки 47–48

```
48 Инициализирует — : end(last), re(*p), flags(f), subs(v)
48 Пустое тело функции.
```

<a id="sym-1743354"></a>

## boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 50 · function

```
boost::u32regex_token_iterator_implementation::u32regex_token_iterator_implementation(const regex_type * p,BidirectionalIterator last,const int (& submatches)[CN],match_flag_type f)
```

AST · строки 50–57

```
51 Инициализирует — : end(last), re(*p), flags(f)
53 Цикл — for(std::size_t i = 0; i < CN; ++i)
55   Вызывает subs.push_back(submatches[i])
```

<a id="sym-1743355"></a>

## boost::u32regex_token_iterator_implementation::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 59 · function

```
bool boost::u32regex_token_iterator_implementation::init(BidirectionalIterator first)
```

AST · строки 59–78

```
61 Записывает в base значение first
62 Записывает в N значение 0
63 Если (u32regex_search(first, end, what, re, flags, base) == true)
65   Записывает в N значение 0
66   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[(int)subs[N]])
67   Возвращает true
69 Иначе
69   Если ((subs[N] == -1) && (first != end))
71     Записывает в result.first значение first
72     Записывает в result.second значение end
73     Записывает в result.matched значение (first != end)
74     Записывает в N значение -1
75     Возвращает true
77 Возвращает false
```

<a id="sym-1743356"></a>

## boost::u32regex_token_iterator_implementation::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 79 · function

```
bool boost::u32regex_token_iterator_implementation::compare(const u32regex_token_iterator_implementation & that)
```

AST · строки 79–88

```
81 Если (this == &that)
81   Возвращает true
82 Возвращает (&re.get_data() == &that.re.get_data()) && (end == that.end) && (flags == that.flags) && (N == that.N) && (what[0].first == that.what[0].first) && (what[0].second == that.what[0].second)
```

<a id="sym-1743357"></a>

## boost::u32regex_token_iterator_implementation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 89 · function

```
const value_type & boost::u32regex_token_iterator_implementation::get()
```

Границы Ctags · строки 89–90

```
90 Возвращает result
```

<a id="sym-1743358"></a>

## boost::u32regex_token_iterator_implementation::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 91 · function

```
bool boost::u32regex_token_iterator_implementation::next()
```

AST · строки 91–119

```
93 Если (N == -1)
94   Возвращает false
95 Если (N+1 < (int)subs.size())
97   Операция — ++N
98   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
99   Возвращает true
103 Объявляет — BidirectionalIterator last_end(what[0].second);
104 Если (u32regex_search(last_end, end, what, re, ((what[0].first == what[0].second) ? flags | regex_constants::match_not_initial_null : flags), base))
106   Записывает в N значение 0
107   Записывает в result значение ((subs[N] == -1) ? what.prefix() : what[subs[N]])
108   Возвращает true
110 Иначе
110   Если ((last_end != end) && (subs[0] == -1))
112     Записывает в N значение -1
113     Записывает в result.first значение last_end
114     Записывает в result.second значение end
115     Записывает в result.matched значение (last_end != end)
116     Возвращает true
118 Возвращает false
```

<a id="sym-1743359"></a>

## boost::u32regex_token_iterator_implementation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 121 · prototype

```
u32regex_token_iterator_implementation & boost::u32regex_token_iterator_implementation::operator =(const u32regex_token_iterator_implementation &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743360"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 139 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1743361"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 140 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,int submatch=0,match_flag_type m=match_default)
```

AST · строки 140–146

```
142 Инициализирует — : pdata(new impl(&re, b, submatch, m))
144 Если (!pdata->init(a))
145   Вызывает pdata.reset()
```

<a id="sym-1743362"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 147 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const std::vector<int> & submatches,match_flag_type m=match_default)
```

AST · строки 147–153

```
149 Инициализирует — : pdata(new impl(&re, b, submatches, m))
151 Если (!pdata->init(a))
152   Вызывает pdata.reset()
```

<a id="sym-1743363"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 155 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(BidirectionalIterator a,BidirectionalIterator b,const regex_type & re,const int (& submatches)[N],match_flag_type m=match_default)
```

AST · строки 155–161

```
157 Инициализирует — : pdata(new impl(&re, b, submatches, m))
159 Если (!pdata->init(a))
160   Вызывает pdata.reset()
```

<a id="sym-1743364"></a>

## boost::u32regex_token_iterator::u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 162 · function

```
boost::u32regex_token_iterator::u32regex_token_iterator(const u32regex_token_iterator & that)
```

AST · строки 162–163

```
163 Инициализирует — : pdata(that.pdata)
163 Пустое тело функции.
```

<a id="sym-1743365"></a>

## boost::u32regex_token_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 164 · function

```
u32regex_token_iterator & boost::u32regex_token_iterator::operator =(const u32regex_token_iterator & that)
```

Границы Ctags · строки 164–168

```
166 Записывает в pdata значение that.pdata
167 Возвращает *this
```

<a id="sym-1743366"></a>

## boost::u32regex_token_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 169 · function

```
bool boost::u32regex_token_iterator::operator ==(const u32regex_token_iterator & that) const
```

AST · строки 169–174

```
171 Если ((pdata.get() == 0) || (that.pdata.get() == 0))
172   Возвращает pdata.get() == that.pdata.get()
173 Возвращает pdata->compare(*(that.pdata.get()))
```

<a id="sym-1743367"></a>

## boost::u32regex_token_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 175 · function

```
bool boost::u32regex_token_iterator::operator !=(const u32regex_token_iterator & that) const
```

AST · строки 175–176

```
176 Возвращает !(*this == that)
```

<a id="sym-1743368"></a>

## boost::u32regex_token_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 177 · function

```
const value_type & boost::u32regex_token_iterator::operator *() const
```

Возвращает результат pdata->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–178

```
178 Возвращает pdata->get()
```

<a id="sym-1743369"></a>

## boost::u32regex_token_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 179 · function

```
const value_type * boost::u32regex_token_iterator::operator ->() const
```

AST · строки 179–180

```
180 Возвращает &(pdata->get())
```

<a id="sym-1743370"></a>

## boost::u32regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 181 · function

```
u32regex_token_iterator & boost::u32regex_token_iterator::operator ++()
```

Границы Ctags · строки 181–189

```
183 Вызывает cow()
184 Если (0 == pdata->next())
186   Вызывает pdata.reset()
188 Возвращает *this
```

<a id="sym-1743371"></a>

## boost::u32regex_token_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 190 · function

```
u32regex_token_iterator boost::u32regex_token_iterator::operator ++(int)
```

AST · строки 190–195

```
192 Объявляет — u32regex_token_iterator result(*this);
193 Операция — ++(*this)
194 Возвращает result
```

<a id="sym-1743372"></a>

## boost::u32regex_token_iterator::cow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 200 · function

```
void boost::u32regex_token_iterator::cow()
```

AST · строки 200–207

```
203 Если (pdata.get() && (pdata.use_count() > 1))
205   Вызывает pdata.reset(new impl(*(pdata.get())))
```

<a id="sym-1743373"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 215 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 215–218

```
217 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1743374"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 220 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 220–223

```
222 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1743375"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 226 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 226–229

```
228 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1743376"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 232 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 232–236

```
234 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
235 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743377"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 237 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,int submatch=0,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 237–240

```
239 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1743378"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 244 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 244–247

```
246 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1743379"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 250 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 250–253

```
252 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1743380"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 257 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 257–260

```
259 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1743381"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 263 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 263–267

```
265 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
266 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743382"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 269 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const int (& submatch)[N],regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 269–272

```
271 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1743383"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 275 · function

```
u32regex_token_iterator<const char * > boost::make_u32regex_token_iterator(const char * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 275–278

```
277 Возвращает u32regex_token_iterator<const char*>(p, p+std::strlen(p), e, submatch, m)
```

<a id="sym-1743384"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 280 · function

```
u32regex_token_iterator<const wchar_t * > boost::make_u32regex_token_iterator(const wchar_t * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 280–283

```
282 Возвращает u32regex_token_iterator<const wchar_t*>(p, p+std::wcslen(p), e, submatch, m)
```

<a id="sym-1743385"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 286 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const UChar * p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 286–289

```
288 Возвращает u32regex_token_iterator<const UChar*>(p, p+u_strlen(p), e, submatch, m)
```

<a id="sym-1743386"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 292 · function

```
u32regex_token_iterator<typename std::basic_string<charT,Traits,Alloc>::const_iterator> boost::make_u32regex_token_iterator(const std::basic_string<charT,Traits,Alloc> & p,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 292–296

```
294 Операция — typedef typename std::basic_string<charT, Traits, Alloc>::const_iterator iter_type;
295 Возвращает u32regex_token_iterator<iter_type>(p.begin(), p.end(), e, submatch, m)
```

<a id="sym-1743387"></a>

## boost::make_u32regex_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/u32regex_token_iterator.hpp, строка 297 · function

```
u32regex_token_iterator<const UChar * > boost::make_u32regex_token_iterator(const U_NAMESPACE_QUALIFIER UnicodeString & s,const u32regex & e,const std::vector<int> & submatch,regex_constants::match_flag_type m=regex_constants::match_default)
```

AST · строки 297–300

```
299 Возвращает u32regex_token_iterator<const UChar*>(s.getBuffer(), s.getBuffer() + s.length(), e, submatch, m)
```

<a id="sym-1743388"></a>

## boost::detail::is_high_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 82 · function

```
bool boost::detail::is_high_surrogate(std::uint16_t v)
```

AST · строки 82–85

```
84 Возвращает (v & 0xFFFFFC00u) == 0xd800u
```

<a id="sym-1743389"></a>

## boost::detail::is_low_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 86 · function

```
bool boost::detail::is_low_surrogate(std::uint16_t v)
```

AST · строки 86–89

```
88 Возвращает (v & 0xFFFFFC00u) == 0xdc00u
```

<a id="sym-1743390"></a>

## boost::detail::is_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 91 · function

```
bool boost::detail::is_surrogate(T v)
```

AST · строки 91–94

```
93 Возвращает (v & 0xFFFFF800u) == 0xd800
```

<a id="sym-1743391"></a>

## boost::detail::utf8_byte_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 96 · function

```
unsigned boost::detail::utf8_byte_count(std::uint8_t c)
```

AST · строки 96–108

```
100 Объявляет — std::uint8_t mask = 0x80u;
101 Объявляет — unsigned result = 0;
102 Цикл с условием — while(c & mask)
104   Операция — ++result
105   Обновляет mask операцией >>= с 1
107 Возвращает (result == 0) ? 1 : ((result > 4) ? 4 : result)
```

<a id="sym-1743392"></a>

## boost::detail::utf8_trailing_byte_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 110 · function

```
unsigned boost::detail::utf8_trailing_byte_count(std::uint8_t c)
```

AST · строки 110–113

```
112 Возвращает utf8_byte_count(c) - 1
```

<a id="sym-1743393"></a>

## boost::detail::invalid_utf32_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 122 · function

```
BOOST_REGEX_NORETURN void boost::detail::invalid_utf32_code_point(std::uint32_t val)
```

AST · строки 122–132

```
124 Объявляет — std::stringstream ss;
125 Операция — ss << "Invalid UTF-32 code point U+" << std::showbase << std::hex << val << " encountered while trying to encode UTF-16 sequence"
126 Объявляет — std::out_of_range e(ss.str());
127 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
128   Вызывает boost::throw_exception(e)
129   Ветка препроцессора — #else
130     Выбрасывает исключение — throw e;
```

<a id="sym-1743394"></a>

## boost::u32_to_u16_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 155 · function

```
reference boost::u32_to_u16_iterator::operator *() const
```

AST · строки 155–160

```
157 Если (m_current == 2)
158   Вызывает extract_current()
159 Возвращает m_values[m_current]
```

<a id="sym-1743395"></a>

## boost::u32_to_u16_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 161 · function

```
bool boost::u32_to_u16_iterator::operator ==(const u32_to_u16_iterator & that) const
```

AST · строки 161–170

```
163 Если (m_position == that.m_position)
167   Возвращает (m_current + that.m_current) & 1u ? false : true
169 Возвращает false
```

<a id="sym-1743396"></a>

## boost::u32_to_u16_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 171 · function

```
bool boost::u32_to_u16_iterator::operator !=(const u32_to_u16_iterator & that) const
```

AST · строки 171–174

```
173 Возвращает !(*this == that)
```

<a id="sym-1743397"></a>

## boost::u32_to_u16_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 175 · function

```
u32_to_u16_iterator & boost::u32_to_u16_iterator::operator ++()
```

Границы Ctags · строки 175–193

```
179 Если (m_current == 2)
182   Вызывает extract_current()
185 Операция — ++m_current
187 Если (m_values[m_current] == 0)
189   Записывает в m_current значение 2
190   Операция — ++m_position
192 Возвращает *this
```

<a id="sym-1743398"></a>

## boost::u32_to_u16_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 194 · function

```
u32_to_u16_iterator boost::u32_to_u16_iterator::operator ++(int)
```

AST · строки 194–199

```
196 Объявляет — u32_to_u16_iterator r(*this);
197 Операция — ++(*this)
198 Возвращает r
```

<a id="sym-1743399"></a>

## boost::u32_to_u16_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 200 · function

```
u32_to_u16_iterator & boost::u32_to_u16_iterator::operator --()
```

Границы Ctags · строки 200–214

```
202 Если (m_current != 1)
205   Операция — --m_position
206   Вызывает extract_current()
207   Записывает в m_current значение m_values[1] ? 1 : 0
209 Иначе
211   Записывает в m_current значение 0
213 Возвращает *this
```

<a id="sym-1743400"></a>

## boost::u32_to_u16_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 215 · function

```
u32_to_u16_iterator boost::u32_to_u16_iterator::operator --(int)
```

AST · строки 215–220

```
217 Объявляет — u32_to_u16_iterator r(*this);
218 Операция — --(*this)
219 Возвращает r
```

<a id="sym-1743401"></a>

## boost::u32_to_u16_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 221 · function

```
BaseIterator boost::u32_to_u16_iterator::base() const
```

AST · строки 221–224

```
223 Возвращает m_position
```

<a id="sym-1743402"></a>

## boost::u32_to_u16_iterator::u32_to_u16_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 226 · function

```
boost::u32_to_u16_iterator::u32_to_u16_iterator()
```

AST · строки 226–231

```
226 Инициализирует — : m_position(), m_current(0)
228 Записывает в m_values[0] значение 0
229 Записывает в m_values[1] значение 0
230 Записывает в m_values[2] значение 0
```

<a id="sym-1743403"></a>

## boost::u32_to_u16_iterator::u32_to_u16_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 232 · function

```
boost::u32_to_u16_iterator::u32_to_u16_iterator(BaseIterator b)
```

AST · строки 232–237

```
232 Инициализирует — : m_position(b), m_current(2)
234 Записывает в m_values[0] значение 0
235 Записывает в m_values[1] значение 0
236 Записывает в m_values[2] значение 0
```

<a id="sym-1743404"></a>

## boost::u32_to_u16_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 240 · function

```
void boost::u32_to_u16_iterator::extract_current() const
```

AST · строки 240–265

```
243 Объявляет — std::uint32_t v = *m_position;
244 Если (v >= 0x10000u)
246   Если (v > 0x10FFFFu)
247     Вызывает detail::invalid_utf32_code_point(*m_position)
249   Записывает в m_values[0] значение static_cast<U16Type>(v >> 10) + detail::high_surrogate_base
250   Записывает в m_values[1] значение static_cast<U16Type>(v & detail::ten_bit_mask) + detail::low_surrogate_base
251   Записывает в m_current значение 0
252   Вызывает BOOST_REGEX_ASSERT(detail::is_high_surrogate(m_values[0]))
253   Вызывает BOOST_REGEX_ASSERT(detail::is_low_surrogate(m_values[1]))
255 Иначе
258   Записывает в m_values[0] значение static_cast<U16Type>(*m_position)
259   Записывает в m_values[1] значение 0
260   Записывает в m_current значение 0
262   Если (detail::is_surrogate(m_values[0]))
263     Вызывает detail::invalid_utf32_code_point(*m_position)
```

<a id="sym-1743405"></a>

## boost::u16_to_u32_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 289 · function

```
reference boost::u16_to_u32_iterator::operator *() const
```

AST · строки 289–294

```
291 Если (m_value == pending_read)
292   Вызывает extract_current()
293 Возвращает m_value
```

<a id="sym-1743406"></a>

## boost::u16_to_u32_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 295 · function

```
bool boost::u16_to_u32_iterator::operator ==(const u16_to_u32_iterator & that) const
```

Результат определяет оператор == для левого операнда m_position и правого операнда that.m_position.

AST · строки 295–298

```
297 Возвращает m_position == that.m_position
```

<a id="sym-1743407"></a>

## boost::u16_to_u32_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 299 · function

```
bool boost::u16_to_u32_iterator::operator !=(const u16_to_u32_iterator & that) const
```

AST · строки 299–302

```
301 Возвращает !(*this == that)
```

<a id="sym-1743408"></a>

## boost::u16_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 303 · function

```
u16_to_u32_iterator & boost::u16_to_u32_iterator::operator ++()
```

Границы Ctags · строки 303–310

```
306 Если (detail::is_high_surrogate(*m_position))
306   Операция — ++m_position
307 Операция — ++m_position
308 Записывает в m_value значение pending_read
309 Возвращает *this
```

<a id="sym-1743409"></a>

## boost::u16_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 311 · function

```
u16_to_u32_iterator boost::u16_to_u32_iterator::operator ++(int)
```

AST · строки 311–316

```
313 Объявляет — u16_to_u32_iterator r(*this);
314 Операция — ++(*this)
315 Возвращает r
```

<a id="sym-1743410"></a>

## boost::u16_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 317 · function

```
u16_to_u32_iterator & boost::u16_to_u32_iterator::operator --()
```

Границы Ctags · строки 317–325

```
319 Операция — --m_position
321 Если (detail::is_low_surrogate(*m_position))
322   Операция — --m_position
323 Записывает в m_value значение pending_read
324 Возвращает *this
```

<a id="sym-1743411"></a>

## boost::u16_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 326 · function

```
u16_to_u32_iterator boost::u16_to_u32_iterator::operator --(int)
```

AST · строки 326–331

```
328 Объявляет — u16_to_u32_iterator r(*this);
329 Операция — --(*this)
330 Возвращает r
```

<a id="sym-1743412"></a>

## boost::u16_to_u32_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 332 · function

```
BaseIterator boost::u16_to_u32_iterator::base() const
```

AST · строки 332–335

```
334 Возвращает m_position
```

<a id="sym-1743413"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 337 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator()
```

AST · строки 337–340

```
337 Инициализирует — : m_position()
339 Записывает в m_value значение pending_read
```

<a id="sym-1743414"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 341 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator(BaseIterator b)
```

AST · строки 341–344

```
341 Инициализирует — : m_position(b)
343 Записывает в m_value значение pending_read
```

<a id="sym-1743415"></a>

## boost::u16_to_u32_iterator::u16_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 348 · function

```
boost::u16_to_u32_iterator::u16_to_u32_iterator(BaseIterator b,BaseIterator start,BaseIterator end)
```

AST · строки 348–372

```
348 Инициализирует — : m_position(b)
350 Записывает в m_value значение pending_read
356 Объявляет — std::uint16_t val;
357 Если (start != end)
359   Если ((b != start) && (b != end))
361     Записывает в val значение *b
362     Если (detail::is_surrogate(val) && ((val & 0xFC00u) == 0xDC00u))
363       Вызывает invalid_code_point(val)
365   Записывает в val значение *start
366   Если (detail::is_surrogate(val) && ((val & 0xFC00u) == 0xDC00u))
367     Вызывает invalid_code_point(val)
368   Записывает в val значение *--end
369   Если (detail::is_high_surrogate(val))
370     Вызывает invalid_code_point(val)
```

<a id="sym-1743416"></a>

## boost::u16_to_u32_iterator::invalid_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 374 · function

```
void boost::u16_to_u32_iterator::invalid_code_point(std::uint16_t val)
```

AST · строки 374–384

```
376 Объявляет — std::stringstream ss;
377 Операция — ss << "Misplaced UTF-16 surrogate U+" << std::showbase << std::hex << val << " encountered while trying to encode UTF-32 sequence"
378 Объявляет — std::out_of_range e(ss.str());
379 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
380   Вызывает boost::throw_exception(e)
381   Ветка препроцессора — #else
382     Выбрасывает исключение — throw e;
```

<a id="sym-1743417"></a>

## boost::u16_to_u32_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 385 · function

```
void boost::u16_to_u32_iterator::extract_current() const
```

AST · строки 385–402

```
387 Записывает в m_value значение static_cast<U32Type>(static_cast< std::uint16_t>(*m_position))
389 Если (detail::is_high_surrogate(*m_position))
392   Объявляет — BaseIterator next(m_position);
393   Объявляет — std::uint16_t t = *++next;
394   Если ((t & 0xFC00u) != 0xDC00u)
395     Вызывает invalid_code_point(t)
396   Записывает в m_value значение (m_value - detail::high_surrogate_base) << 10
397   Обновляет m_value операцией |= с (static_cast<U32Type>(static_cast< std::uint16_t>(t)) & detail::ten_bit_mask)
400 Если (detail::is_surrogate(m_value))
401   Вызывает invalid_code_point(static_cast< std::uint16_t>(m_value))
```

<a id="sym-1743418"></a>

## boost::u32_to_u8_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 422 · function

```
reference boost::u32_to_u8_iterator::operator *() const
```

AST · строки 422–427

```
424 Если (m_current == 4)
425   Вызывает extract_current()
426 Возвращает m_values[m_current]
```

<a id="sym-1743419"></a>

## boost::u32_to_u8_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 428 · function

```
bool boost::u32_to_u8_iterator::operator ==(const u32_to_u8_iterator & that) const
```

AST · строки 428–438

```
430 Если (m_position == that.m_position)
434   Возвращает (m_current == that.m_current) || (((m_current | that.m_current) & 3) == 0)
437 Возвращает false
```

<a id="sym-1743420"></a>

## boost::u32_to_u8_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 439 · function

```
bool boost::u32_to_u8_iterator::operator !=(const u32_to_u8_iterator & that) const
```

AST · строки 439–442

```
441 Возвращает !(*this == that)
```

<a id="sym-1743421"></a>

## boost::u32_to_u8_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 443 · function

```
u32_to_u8_iterator & boost::u32_to_u8_iterator::operator ++()
```

Границы Ctags · строки 443–461

```
447 Если (m_current == 4)
450   Вызывает extract_current()
453 Операция — ++m_current
455 Если (m_values[m_current] == 0)
457   Записывает в m_current значение 4
458   Операция — ++m_position
460 Возвращает *this
```

<a id="sym-1743422"></a>

## boost::u32_to_u8_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 462 · function

```
u32_to_u8_iterator boost::u32_to_u8_iterator::operator ++(int)
```

AST · строки 462–467

```
464 Объявляет — u32_to_u8_iterator r(*this);
465 Операция — ++(*this)
466 Возвращает r
```

<a id="sym-1743423"></a>

## boost::u32_to_u8_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 468 · function

```
u32_to_u8_iterator & boost::u32_to_u8_iterator::operator --()
```

Границы Ctags · строки 468–481

```
470 Если ((m_current & 3) == 0)
472   Операция — --m_position
473   Вызывает extract_current()
474   Записывает в m_current значение 3
475   Цикл с условием — while(m_current && (m_values[m_current] == 0))
476     Операция — --m_current
478 Иначе
479   Операция — --m_current
480 Возвращает *this
```

<a id="sym-1743424"></a>

## boost::u32_to_u8_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 482 · function

```
u32_to_u8_iterator boost::u32_to_u8_iterator::operator --(int)
```

AST · строки 482–487

```
484 Объявляет — u32_to_u8_iterator r(*this);
485 Операция — --(*this)
486 Возвращает r
```

<a id="sym-1743425"></a>

## boost::u32_to_u8_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 488 · function

```
BaseIterator boost::u32_to_u8_iterator::base() const
```

AST · строки 488–491

```
490 Возвращает m_position
```

<a id="sym-1743426"></a>

## boost::u32_to_u8_iterator::u32_to_u8_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 493 · function

```
boost::u32_to_u8_iterator::u32_to_u8_iterator()
```

AST · строки 493–500

```
493 Инициализирует — : m_position(), m_current(0)
495 Записывает в m_values[0] значение 0
496 Записывает в m_values[1] значение 0
497 Записывает в m_values[2] значение 0
498 Записывает в m_values[3] значение 0
499 Записывает в m_values[4] значение 0
```

<a id="sym-1743427"></a>

## boost::u32_to_u8_iterator::u32_to_u8_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 501 · function

```
boost::u32_to_u8_iterator::u32_to_u8_iterator(BaseIterator b)
```

AST · строки 501–508

```
501 Инициализирует — : m_position(b), m_current(4)
503 Записывает в m_values[0] значение 0
504 Записывает в m_values[1] значение 0
505 Записывает в m_values[2] значение 0
506 Записывает в m_values[3] значение 0
507 Записывает в m_values[4] значение 0
```

<a id="sym-1743428"></a>

## boost::u32_to_u8_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 511 · function

```
void boost::u32_to_u8_iterator::extract_current() const
```

AST · строки 511–545

```
513 Объявляет — std::uint32_t c = *m_position;
514 Если (c > 0x10FFFFu)
515   Вызывает detail::invalid_utf32_code_point(c)
516 Если (c < 0x80u)
518   Записывает в m_values[0] значение static_cast<unsigned char>(c)
519   Записывает в m_values[1] значение static_cast<unsigned char>(0u)
520   Записывает в m_values[2] значение static_cast<unsigned char>(0u)
521   Записывает в m_values[3] значение static_cast<unsigned char>(0u)
523 Иначе
523   Если (c < 0x800u)
525     Записывает в m_values[0] значение static_cast<unsigned char>(0xC0u + (c >> 6))
526     Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
527     Записывает в m_values[2] значение static_cast<unsigned char>(0u)
528     Записывает в m_values[3] значение static_cast<unsigned char>(0u)
530   Иначе
530     Если (c < 0x10000u)
532       Записывает в m_values[0] значение static_cast<unsigned char>(0xE0u + (c >> 12))
533       Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
534       Записывает в m_values[2] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
535       Записывает в m_values[3] значение static_cast<unsigned char>(0u)
537     Иначе
539       Записывает в m_values[0] значение static_cast<unsigned char>(0xF0u + (c >> 18))
540       Записывает в m_values[1] значение static_cast<unsigned char>(0x80u + ((c >> 12) & 0x3Fu))
541       Записывает в m_values[2] значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
542       Записывает в m_values[3] значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
544 Записывает в m_current значение 0
```

<a id="sym-1743429"></a>

## boost::u8_to_u32_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 569 · function

```
reference boost::u8_to_u32_iterator::operator *() const
```

AST · строки 569–574

```
571 Если (m_value == pending_read)
572   Вызывает extract_current()
573 Возвращает m_value
```

<a id="sym-1743430"></a>

## boost::u8_to_u32_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 575 · function

```
bool boost::u8_to_u32_iterator::operator ==(const u8_to_u32_iterator & that) const
```

Результат определяет оператор == для левого операнда m_position и правого операнда that.m_position.

AST · строки 575–578

```
577 Возвращает m_position == that.m_position
```

<a id="sym-1743431"></a>

## boost::u8_to_u32_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 579 · function

```
bool boost::u8_to_u32_iterator::operator !=(const u8_to_u32_iterator & that) const
```

AST · строки 579–582

```
581 Возвращает !(*this == that)
```

<a id="sym-1743432"></a>

## boost::u8_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 583 · function

```
u8_to_u32_iterator & boost::u8_to_u32_iterator::operator ++()
```

Границы Ctags · строки 583–607

```
586 Если ((static_cast<std::uint8_t>(*m_position) & 0xC0) == 0x80)
587   Вызывает invalid_sequence()
589 Объявляет — unsigned c = detail::utf8_byte_count(*m_position);
590 Если (m_value == pending_read)
593   Цикл — for(unsigned i = 0; i < c; ++i)
595     Операция — ++m_position
597     Если ((i != c - 1) && ((static_cast<std::uint8_t>(*m_position) & 0xC0) != 0x80))
598       Вызывает invalid_sequence()
601 Иначе
603   Вызывает std::advance(m_position, c)
605 Записывает в m_value значение pending_read
606 Возвращает *this
```

<a id="sym-1743433"></a>

## boost::u8_to_u32_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 608 · function

```
u8_to_u32_iterator boost::u8_to_u32_iterator::operator ++(int)
```

AST · строки 608–613

```
610 Объявляет — u8_to_u32_iterator r(*this);
611 Операция — ++(*this)
612 Возвращает r
```

<a id="sym-1743434"></a>

## boost::u8_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 614 · function

```
u8_to_u32_iterator & boost::u8_to_u32_iterator::operator --()
```

Границы Ctags · строки 614–624

```
617 Объявляет — unsigned count = 0;
618 Цикл с условием — while((*--m_position & 0xC0u) == 0x80u)
618   Операция — ++count
620 Если (count != detail::utf8_trailing_byte_count(*m_position))
621   Вызывает invalid_sequence()
622 Записывает в m_value значение pending_read
623 Возвращает *this
```

<a id="sym-1743435"></a>

## boost::u8_to_u32_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 625 · function

```
u8_to_u32_iterator boost::u8_to_u32_iterator::operator --(int)
```

AST · строки 625–630

```
627 Объявляет — u8_to_u32_iterator r(*this);
628 Операция — --(*this)
629 Возвращает r
```

<a id="sym-1743436"></a>

## boost::u8_to_u32_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 631 · function

```
BaseIterator boost::u8_to_u32_iterator::base() const
```

AST · строки 631–634

```
633 Возвращает m_position
```

<a id="sym-1743437"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 636 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator()
```

AST · строки 636–639

```
636 Инициализирует — : m_position()
638 Записывает в m_value значение pending_read
```

<a id="sym-1743438"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 640 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator(BaseIterator b)
```

AST · строки 640–643

```
640 Инициализирует — : m_position(b)
642 Записывает в m_value значение pending_read
```

<a id="sym-1743439"></a>

## boost::u8_to_u32_iterator::u8_to_u32_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 647 · function

```
boost::u8_to_u32_iterator::u8_to_u32_iterator(BaseIterator b,BaseIterator start,BaseIterator end)
```

AST · строки 647–672

```
647 Инициализирует — : m_position(b)
649 Записывает в m_value значение pending_read
655 Если (start != end)
657   Объявляет — unsigned char v = *start;
658   Если ((v & 0xC0u) == 0x80u)
659     Вызывает invalid_sequence()
660   Если ((b != start) && (b != end) && ((*b & 0xC0u) == 0x80u))
661     Вызывает invalid_sequence()
662   Объявляет — BaseIterator pos = end;
663   Тело цикла — do
665     Записывает в v значение *--pos
663   Условие продолжения — ((start != pos) && ((v & 0xC0u) == 0x80u))
668   Объявляет — std::ptrdiff_t extra = detail::utf8_byte_count(v);
669   Если (std::distance(pos, end) < extra)
670     Вызывает invalid_sequence()
```

<a id="sym-1743440"></a>

## boost::u8_to_u32_iterator::invalid_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 674 · function

```
void boost::u8_to_u32_iterator::invalid_sequence()
```

AST · строки 674–682

```
676 Объявляет — std::out_of_range e("Invalid UTF-8 sequence encountered while trying to encode UTF-32 character");
677 Ветка препроцессора — #ifndef BOOST_REGEX_STANDALONE
678   Вызывает boost::throw_exception(e)
679   Ветка препроцессора — #else
680     Выбрасывает исключение — throw e;
```

<a id="sym-1743441"></a>

## boost::u8_to_u32_iterator::extract_current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 683 · function

```
void boost::u8_to_u32_iterator::extract_current() const
```

AST · строки 683–721

```
685 Записывает в m_value значение static_cast<U32Type>(static_cast< std::uint8_t>(*m_position))
687 Если ((m_value & 0xC0u) == 0x80u)
688   Вызывает invalid_sequence()
690 Объявляет — unsigned extra = detail::utf8_trailing_byte_count(*m_position);
692 Объявляет — BaseIterator next(m_position);
693 Цикл — for(unsigned c = 0; c < extra; ++c)
695   Операция — ++next
696   Обновляет m_value операцией <<= с 6
698   Если ((static_cast<std::uint8_t>(*next) & 0xC0) != 0x80)
699     Вызывает invalid_sequence()
700   Обновляет m_value операцией += с static_cast<std::uint8_t>(*next) & 0x3Fu
704 Объявляет — static const std::uint32_t masks[4] = { 0x7Fu, 0x7FFu, 0xFFFFu, 0x1FFFFFu, };
711 Обновляет m_value операцией &= с masks[extra]
713 Если (m_value > static_cast<U32Type>(0x10FFFFu))
714   Вызывает invalid_sequence()
716 Если ((m_value >= static_cast<U32Type>(0xD800)) && (m_value <= static_cast<U32Type>(0xDFFF)))
717   Вызывает invalid_sequence()
719 Если ((extra > 0) && (m_value <= static_cast<U32Type>(masks[extra - 1])))
720   Вызывает invalid_sequence()
```

<a id="sym-1743442"></a>

## boost::utf16_output_iterator::utf16_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 736 · function

```
boost::utf16_output_iterator::utf16_output_iterator(const BaseIterator & b)
```

AST · строки 736–737

```
737 Инициализирует — : m_position(b)
737 Пустое тело функции.
```

<a id="sym-1743443"></a>

## boost::utf16_output_iterator::utf16_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 738 · function

```
boost::utf16_output_iterator::utf16_output_iterator(const utf16_output_iterator & that)
```

AST · строки 738–739

```
739 Инициализирует — : m_position(that.m_position)
739 Пустое тело функции.
```

<a id="sym-1743444"></a>

## boost::utf16_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 740 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator =(const utf16_output_iterator & that)
```

Границы Ctags · строки 740–744

```
742 Записывает в m_position значение that.m_position
743 Возвращает *this
```

<a id="sym-1743445"></a>

## boost::utf16_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 745 · function

```
const utf16_output_iterator & boost::utf16_output_iterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 745–748

```
747 Возвращает *this
```

<a id="sym-1743446"></a>

## boost::utf16_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 749 · function

```
void boost::utf16_output_iterator::operator =(std::uint32_t val) const
```

Передаёт управление push с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает push(val)
```

<a id="sym-1743447"></a>

## boost::utf16_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 753 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 753–756

```
755 Возвращает *this
```

<a id="sym-1743448"></a>

## boost::utf16_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 757 · function

```
utf16_output_iterator & boost::utf16_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 757–760

```
759 Возвращает *this
```

<a id="sym-1743449"></a>

## boost::utf16_output_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 761 · function

```
BaseIterator boost::utf16_output_iterator::base() const
```

AST · строки 761–764

```
763 Возвращает m_position
```

<a id="sym-1743450"></a>

## boost::utf16_output_iterator::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 766 · function

```
void boost::utf16_output_iterator::push(std::uint32_t v) const
```

AST · строки 766–785

```
768 Если (v >= 0x10000u)
771   Если (v > 0x10FFFFu)
772     Вызывает detail::invalid_utf32_code_point(v)
774   Записывает в *m_position++ значение static_cast<std::uint16_t>(v >> 10) + detail::high_surrogate_base
775   Записывает в *m_position++ значение static_cast<std::uint16_t>(v & detail::ten_bit_mask) + detail::low_surrogate_base
777 Иначе
781   Если (detail::is_surrogate(v))
782     Вызывает detail::invalid_utf32_code_point(v)
783   Записывает в *m_position++ значение static_cast<std::uint16_t>(v)
```

<a id="sym-1743451"></a>

## boost::utf8_output_iterator::utf8_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 799 · function

```
boost::utf8_output_iterator::utf8_output_iterator(const BaseIterator & b)
```

AST · строки 799–800

```
800 Инициализирует — : m_position(b)
800 Пустое тело функции.
```

<a id="sym-1743452"></a>

## boost::utf8_output_iterator::utf8_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 801 · function

```
boost::utf8_output_iterator::utf8_output_iterator(const utf8_output_iterator & that)
```

AST · строки 801–802

```
802 Инициализирует — : m_position(that.m_position)
802 Пустое тело функции.
```

<a id="sym-1743453"></a>

## boost::utf8_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 803 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator =(const utf8_output_iterator & that)
```

Границы Ctags · строки 803–807

```
805 Записывает в m_position значение that.m_position
806 Возвращает *this
```

<a id="sym-1743454"></a>

## boost::utf8_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 808 · function

```
const utf8_output_iterator & boost::utf8_output_iterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 808–811

```
810 Возвращает *this
```

<a id="sym-1743455"></a>

## boost::utf8_output_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 812 · function

```
void boost::utf8_output_iterator::operator =(std::uint32_t val) const
```

Передаёт управление push с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 812–815

```
814 Вызывает push(val)
```

<a id="sym-1743456"></a>

## boost::utf8_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 816 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 816–819

```
818 Возвращает *this
```

<a id="sym-1743457"></a>

## boost::utf8_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 820 · function

```
utf8_output_iterator & boost::utf8_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 820–823

```
822 Возвращает *this
```

<a id="sym-1743458"></a>

## boost::utf8_output_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 824 · function

```
BaseIterator boost::utf8_output_iterator::base() const
```

AST · строки 824–827

```
826 Возвращает m_position
```

<a id="sym-1743459"></a>

## boost::utf8_output_iterator::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/unicode_iterator.hpp, строка 829 · function

```
void boost::utf8_output_iterator::push(std::uint32_t c) const
```

AST · строки 829–855

```
831 Если (c > 0x10FFFFu)
832   Вызывает detail::invalid_utf32_code_point(c)
833 Если (c < 0x80u)
835   Записывает в *m_position++ значение static_cast<unsigned char>(c)
837 Иначе
837   Если (c < 0x800u)
839     Записывает в *m_position++ значение static_cast<unsigned char>(0xC0u + (c >> 6))
840     Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
842   Иначе
842     Если (c < 0x10000u)
844       Записывает в *m_position++ значение static_cast<unsigned char>(0xE0u + (c >> 12))
845       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
846       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
848     Иначе
850       Записывает в *m_position++ значение static_cast<unsigned char>(0xF0u + (c >> 18))
851       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 12) & 0x3Fu))
852       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + ((c >> 6) & 0x3Fu))
853       Записывает в *m_position++ значение static_cast<unsigned char>(0x80u + (c & 0x3Fu))
```

<a id="sym-1743460"></a>

## BOOST_RE_DETAIL_DECLARE_HANDLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 64 · prototype

```
BOOST_RE_DETAIL_DECLARE_HANDLE(HINSTANCE)
```

[Одноимённые определения макроса](macros.md#macro-130)

<a id="sym-1743461"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 88 · prototype

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()
```

[Разбор связанной реализации](symbols-1744.md#sym-1743551)

Комментарий исходника

```

then add wrappers around the actual Win32 API's (ie implementation hiding):
```

<a id="sym-1743462"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 89 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(char,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743552)

<a id="sym-1743463"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 91 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(wchar_t,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743553)

<a id="sym-1743464"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 93 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(char,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743554)

<a id="sym-1743465"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 95 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(wchar_t,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743555)

<a id="sym-1743466"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 97 · prototype

```
cat_type boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(const std::string & name)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743557)

<a id="sym-1743467"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 98 · prototype

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type state_id,int i,const std::string & def)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743558)

<a id="sym-1743468"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 100 · prototype

```
std::wstring boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type state_id,int i,const std::wstring & def)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743559)

<a id="sym-1743469"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 102 · prototype

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type state_id,const char * p1,const char * p2)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743560)

<a id="sym-1743470"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 104 · prototype

```
std::wstring boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type state_id,const wchar_t * p1,const wchar_t * p2)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743561)

<a id="sym-1743471"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 106 · prototype

```
char boost::BOOST_REGEX_DETAIL_NS::w32_tolower(char c,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743562)

<a id="sym-1743472"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 108 · prototype

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::w32_tolower(wchar_t c,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743563)

<a id="sym-1743473"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 110 · prototype

```
char boost::BOOST_REGEX_DETAIL_NS::w32_toupper(char c,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743564)

<a id="sym-1743474"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 112 · prototype

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::w32_toupper(wchar_t c,lcid_type)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743565)

<a id="sym-1743475"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 114 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type,std::uint32_t mask,char c)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743566)

<a id="sym-1743476"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 116 · prototype

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type,std::uint32_t mask,wchar_t c)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743567)

<a id="sym-1743477"></a>

## boost::BOOST_REGEX_DETAIL_NS::FreeLibrary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 176 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::FreeLibrary(HMODULE hLibModule)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 996](symbols-1744.md#sym-1743556)

<a id="sym-1743478"></a>

## boost::BOOST_REGEX_DETAIL_NS::LCMapStringA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 177 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LCMapStringA(lcid_type Locale,dword dwMapFlags,const char * lpSrcStr,int cchSrc,char * lpDestStr,int cchDest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743479"></a>

## boost::BOOST_REGEX_DETAIL_NS::LCMapStringW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 178 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LCMapStringW(lcid_type Locale,dword dwMapFlags,const wchar_t * lpSrcStr,int cchSrc,wchar_t * lpDestStr,int cchDest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743480"></a>

## boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 179 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(unsigned int CodePage,dword dwFlags,const char * lpMultiByteStr,int cbMultiByte,wchar_t * lpWideCharStr,int cchWideChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743481"></a>

## boost::BOOST_REGEX_DETAIL_NS::LCMapStringW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 180 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LCMapStringW(lcid_type Locale,dword dwMapFlags,const wchar_t * lpSrcStr,int cchSrc,wchar_t * lpDestStr,int cchDest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743482"></a>

## boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 181 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(unsigned int CodePage,dword dwFlags,const wchar_t * lpWideCharStr,int cchWideChar,char * lpMultiByteStr,int cbMultiByte,const char * lpDefaultChar,int * lpUsedDefaultChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743483"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 182 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(lcid_type Locale,dword dwInfoType,const char * lpSrcStr,int cchSrc,word * lpCharType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743484"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 183 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(lcid_type Locale,dword dwInfoType,const wchar_t * lpSrcStr,int cchSrc,word * lpCharType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743485"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetUserDefaultLCID

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 184 · prototype

```
BOOST_RE_IMPORT lcid_type BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetUserDefaultLCID()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 929](symbols-1744.md#sym-1743551)

<a id="sym-1743486"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 185 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(lcid_type Locale,dword dwInfoType,const char * lpSrcStr,int cchSrc,word * lpCharType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743487"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 186 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(lcid_type Locale,dword dwInfoType,const wchar_t * lpSrcStr,int cchSrc,word * lpCharType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743488"></a>

## boost::BOOST_REGEX_DETAIL_NS::LoadLibraryA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 187 · prototype

```
BOOST_RE_IMPORT HMODULE BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LoadLibraryA(const char * lpLibFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743489"></a>

## boost::BOOST_REGEX_DETAIL_NS::LoadLibraryW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 188 · prototype

```
BOOST_RE_IMPORT HMODULE BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LoadLibraryW(const wchar_t * lpLibFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743490"></a>

## boost::BOOST_REGEX_DETAIL_NS::LoadStringW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 189 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LoadStringW(HINSTANCE hInstance,unsigned int uID,wchar_t * lpBuffer,int cchBufferMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743491"></a>

## boost::BOOST_REGEX_DETAIL_NS::LoadStringA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 190 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::LoadStringA(HINSTANCE hInstance,unsigned int uID,char * lpBuffer,int cchBufferMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743492"></a>

## boost::BOOST_REGEX_DETAIL_NS::GetLocaleInfoW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 191 · prototype

```
BOOST_RE_IMPORT int BOOST_RE_STDCALL boost::BOOST_REGEX_DETAIL_NS::GetLocaleInfoW(lcid_type Locale,lctype LCType,wchar_t * lpLCData,int cchData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743493"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::w32_regex_traits_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 244 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::w32_regex_traits_base(lcid_type l)
```

Передаёт управление imbue с аргументами l. Сам вызов записан как отдельная инструкция.

AST · строки 244–245

```
245 Вызывает imbue(l)
```

<a id="sym-1743494"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 246 · prototype

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue(lcid_type l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742190) · [вариант 2](symbols-1744.md#sym-1743495)

Употребления имени в той же области · [строка 125](symbols-1743.md#sym-1742188) · [строка 245](symbols-1744.md#sym-1743493)

<a id="sym-1743495"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 252 · function

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_base::imbue(lcid_type l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 252–257

```
254 Объявляет — lcid_type result(m_locale);
255 Записывает в m_locale значение l
256 Возвращает result
```

<a id="sym-1743496"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 270 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(const lcid_type l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743497"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 272 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type(charT c) const
```

AST · строки 272–276

```
274 Объявляет — map_iterator_type i = m_char_map.find(c);
275 Возвращает ((i == m_char_map.end()) ? 0 : i->second)
```

<a id="sym-1743498"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 277 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type(charT c) const
```

AST · строки 277–287

```
279 Объявляет — map_iterator_type i = m_char_map.find(c);
280 Если (i == m_char_map.end())
282   Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(c, this->m_locale))
282     Возвращает regex_constants::escape_type_class
283   Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(c, this->m_locale))
283     Возвращает regex_constants::escape_type_not_class
284   Возвращает 0
286 Возвращает i->second
```

<a id="sym-1743499"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 288 · function

```
charT boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower(charT c) const
```

AST · строки 288–291

```
290 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_tolower(c, this->m_locale)
```

<a id="sym-1743500"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 292 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype(std::uint32_t mask,charT c) const
```

AST · строки 292–295

```
294 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, mask, c)
```

<a id="sym-1743501"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 298 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message(regex_constants::syntax_type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742198) · [вариант 2](symbols-1744.md#sym-1743503)

<a id="sym-1743502"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 304 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 304–347

```
305 Инициализирует — : w32_regex_traits_base<charT>(l)
309 Объявляет — cat_type cat;
310 Объявляет — std::string cat_name(w32_regex_traits<charT>::get_catalog_name());
311 Если (cat_name.size())
313   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
314   Если (!cat)
316     Объявляет — std::string m("Unable to open message catalog: ");
317     Объявляет — std::runtime_error err(m + cat_name);
318     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
324 Если (cat)
326   Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
328     Объявляет — string_type mss = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i, get_default_message(i));
329     Цикл — for(typename string_type::size_type j = 0; j < mss.size(); ++j)
331       Записывает в this->m_char_map[mss[j]] значение i
335 Иначе
337   Цикл — for(regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
339     Объявляет — const char* ptr = get_default_syntax(i);
340     Цикл с условием — while(ptr && *ptr)
342       Записывает в this->m_char_map[static_cast<charT>(*ptr)] значение i
343       Операция — ++ptr
```

<a id="sym-1743503"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 351 · function

```
w32_regex_traits_char_layer<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::get_default_message(regex_constants::syntax_type i)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 351–361

```
353 Объявляет — const char* ptr = get_default_syntax(i);
354 Объявляет — string_type result;
355 Цикл с условием — while(ptr && *ptr)
357   Вызывает result.append(1, static_cast<charT>(*ptr))
358   Операция — ++ptr
360 Возвращает result
```

<a id="sym-1743504"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 371 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::w32_regex_traits_char_layer(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 371–375

```
372 Инициализирует — : w32_regex_traits_base<char>(l)
374 Вызывает init<char>()
```

<a id="sym-1743505"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 377 · function

```
regex_constants::syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::syntax_type(char c) const
```

AST · строки 377–380

```
379 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1743506"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 381 · function

```
regex_constants::escape_syntax_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::escape_syntax_type(char c) const
```

AST · строки 381–384

```
383 Возвращает m_char_map[static_cast<unsigned char>(c)]
```

<a id="sym-1743507"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 385 · function

```
char boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::tolower(char c) const
```

AST · строки 385–388

```
387 Возвращает m_lower_map[static_cast<unsigned char>(c)]
```

<a id="sym-1743508"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 389 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::isctype(std::uint32_t mask,char c) const
```

AST · строки 389–392

```
391 Возвращает m_type_map[static_cast<unsigned char>(c)] & mask
```

<a id="sym-1743509"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 399 · prototype

```
void boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742250) · [вариант 2](symbols-1744.md#sym-1743550)

<a id="sym-1743510"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 419 · prototype

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742219) · [вариант 2](symbols-1744.md#sym-1743519)

<a id="sym-1743511"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 420 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::error_string(regex_constants::error_type n) const
```

AST · строки 420–428

```
422 Если (!m_error_strings.empty())
424   Объявляет — std::map<int, std::string>::const_iterator p = m_error_strings.find(n);
425   Возвращает (p == m_error_strings.end()) ? std::string(get_default_error_string(n)) : p->second
427 Возвращает get_default_error_string(n)
```

<a id="sym-1743512"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 429 · function

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname(const charT * p1,const charT * p2) const
```

AST · строки 429–441

```
431 Объявляет — char_class_type result = lookup_classname_imp(p1, p2);
432 Если (result == 0)
434   Операция — typedef typename string_type::size_type size_type;
435   Объявляет — string_type temp(p1, p2);
436   Цикл — for(size_type i = 0; i < temp.size(); ++i)
437     Записывает в temp[i] значение this->tolower(temp[i])
438   Записывает в result значение lookup_classname_imp(&*temp.begin(), &*temp.begin() + temp.size())
440 Возвращает result
```

<a id="sym-1743513"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 442 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742218) · [вариант 2](symbols-1744.md#sym-1743518)

<a id="sym-1743514"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 443 · prototype

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742217) · [вариант 2](symbols-1744.md#sym-1743517)

<a id="sym-1743515"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 444 · function

```
string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform(const charT * p1,const charT * p2) const
```

AST · строки 444–447

```
446 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_transform(this->m_locale, p1, p2)
```

<a id="sym-1743516"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 457 · prototype

```
char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742220) · [вариант 2](symbols-1744.md#sym-1743520)

Комментарий исходника

```

helpers:
```

<a id="sym-1743517"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 462 · function

```
w32_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::transform_primary(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 462–504

```
464 Объявляет — string_type result;
469 Выбор ветви — switch(m_collate_type)
471   Ветка sort_C
472   Ветка sort_unknown
475     Вызывает result.assign(p1, p2)
476     Операция — typedef typename string_type::size_type size_type;
477     Цикл — for(size_type i = 0; i < result.size(); ++i)
478       Записывает в result[i] значение this->tolower(result[i])
479     Записывает в result значение this->transform(&*result.begin(), &*result.begin() + result.size())
480     Выходит из ближайшего цикла или switch — break;
482   Ветка sort_fixed
485     Вызывает result.assign(this->transform(p1, p2))
486     Вызывает result.erase(this->m_collate_delim)
487     Выходит из ближайшего цикла или switch — break;
489   Ветка sort_delim
491     Вызывает result.assign(this->transform(p1, p2))
492     Объявляет — std::size_t i;
493     Цикл — for(i = 0; i < result.size(); ++i)
495       Если (result[i] == m_collate_delim)
496         Выходит из ближайшего цикла или switch — break;
498     Вызывает result.erase(i)
499     Выходит из ближайшего цикла или switch — break;
501 Если (result.empty())
502   Записывает в result значение string_type(1, charT(0))
503 Возвращает result
```

<a id="sym-1743518"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 508 · function

```
w32_regex_traits_implementation<charT>::string_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_collatename(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 508–524

```
510 Операция — typedef typename std::map<string_type, string_type>::const_iterator iter_type;
511 Если (m_custom_collate_names.size())
513   Объявляет — iter_type pos = m_custom_collate_names.find(string_type(p1, p2));
514   Если (pos != m_custom_collate_names.end())
515     Возвращает pos->second
517 Объявляет — std::string name(p1, p2);
518 Записывает в name значение lookup_default_collate_name(name)
519 Если (name.size())
520   Возвращает string_type(name.begin(), name.end())
521 Если (p2 - p1 == 1)
522   Возвращает string_type(1, *p1)
523 Возвращает string_type()
```

<a id="sym-1743519"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 527 · function

```
boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::w32_regex_traits_implementation(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 527–601

```
528 Инициализирует — : w32_regex_traits_char_layer<charT>(l)
530 Объявляет — cat_type cat;
531 Объявляет — std::string cat_name(w32_regex_traits<charT>::get_catalog_name());
532 Если (cat_name.size())
534   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
535   Если (!cat)
537     Объявляет — std::string m("Unable to open message catalog: ");
538     Объявляет — std::runtime_error err(m + cat_name);
539     Вызывает boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
545 Если (cat)
550   Цикл — for(boost::regex_constants::error_type i = static_cast<boost::regex_constants::error_type>(0); i <= boost::regex_constants::error_unknown; i = static_cast<boost::regex_constants::error_type>(i + 1))
554     Объявляет — const char* p = get_default_error_string(i);
555     Объявляет — string_type default_message;
556     Цикл с условием — while(*p)
558       Вызывает default_message.append(1, static_cast<charT>(*p))
559       Операция — ++p
561     Объявляет — string_type s = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i+200, default_message);
562     Объявляет — std::string result;
563     Цикл — for(std::string::size_type j = 0; j < s.size(); ++j)
565       Вызывает result.append(1, static_cast<char>(s[j]))
567     Записывает в m_error_strings[i] значение result
572   Объявляет — static const char_class_type masks[14] = { 0x0104u, // C1_ALPHA | C1_DIGIT 0x0100u, // C1_ALPHA 0x0020u, // C1_CNTRL 0x0004u, // C1_DIGIT (~(0x0020u|0x0008u) & 0x01ffu) | 0x0400u, // not C1_CNTRL or C1_SPACE 0x0002u, // C1_LOWER (~0x0020u & 0x01ffu) | 0x0400, // not C1_CNTRL 0x0010u, // C1_PUNCT 0x0008u, // C1_SPACE 0x0001u, // C1_UPPER 0x0080u, // C1_XDIGIT 0x0040u, // C1_BLANK w32_regex_traits_implementation<charT>::mask_word, w32_regex_traits_implementation<charT>::mask_unicode, };
589   Объявляет — static const string_type null_string;
590   Цикл — for(unsigned int j = 0; j <= 13; ++j)
592     Объявляет — string_type s(::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, j+300, null_string));
593     Если (s.size())
594       Записывает в this->m_custom_class_names[s] значение masks[j]
600 Записывает в m_collate_type значение BOOST_REGEX_DETAIL_NS::find_sort_syntax(this, &m_collate_delim)
```

<a id="sym-1743520"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 605 · function

```
w32_regex_traits_implementation<charT>::char_class_type boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation::lookup_classname_imp(const charT * p1,const charT * p2) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 605–643

```
607 Объявляет — static const char_class_type masks[22] = { 0, 0x0104u, // C1_ALPHA | C1_DIGIT 0x0100u, // C1_ALPHA 0x0040u, // C1_BLANK 0x0020u, // C1_CNTRL 0x0004u, // C1_DIGIT 0x0004u, // C1_DIGIT (~(0x0020u|0x0008u|0x0040) & 0x01ffu) | 0x0400u, // not C1_CNTRL or C1_SPACE or C1_BLANK w32_regex_traits_implementation<charT>::mask_horizontal, 0x0002u, // C1_LOWER 0x0002u, // C1_LOWER (~0x0020u & 0x01ffu) | 0x0400, // not C1_CNTRL 0x0010u, // C1_PUNCT 0x0008u, // C1_SPACE 0x0008u, // C1_SPACE 0x0001u, // C1_UPPER w32_regex_traits_implementation<charT>::mask_unicode, 0x0001u, // C1_UPPER w32_regex_traits_implementation<charT>::mask_vertical, 0x0104u | w32_regex_traits_implementation<charT>::mask_word, 0x0104u | w32_regex_traits_implementation<charT>::mask_word, 0x0080u, // C1_XDIGIT };
632 Если (m_custom_class_names.size())
634   Операция — typedef typename std::map<std::basic_string<charT>, char_class_type>::const_iterator map_iter;
635   Объявляет — map_iter pos = m_custom_class_names.find(string_type(p1, p2));
636   Если (pos != m_custom_class_names.end())
637     Возвращает pos->second
639 Объявляет — std::size_t state_id = 1u + (std::size_t)BOOST_REGEX_DETAIL_NS::get_default_class_id(p1, p2);
640 Если (state_id < sizeof(masks) / sizeof(masks[0]))
641   Возвращает masks[state_id]
642 Возвращает masks[0]
```

<a id="sym-1743521"></a>

## boost::BOOST_REGEX_DETAIL_NS::create_w32_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 647 · function

```
std::shared_ptr<const w32_regex_traits_implementation<charT>> boost::BOOST_REGEX_DETAIL_NS::create_w32_regex_traits(::boost::BOOST_REGEX_DETAIL_NS::lcid_type l)
```

AST · строки 647–651

```
650 Возвращает boost::object_cache< ::boost::BOOST_REGEX_DETAIL_NS::lcid_type, w32_regex_traits_implementation<charT> >::get(l, 5)
```

<a id="sym-1743522"></a>

## boost::w32_regex_traits::w32_regex_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 667 · function

```
boost::w32_regex_traits::w32_regex_traits()
```

AST · строки 667–669

```
668 Инициализирует — : m_pimpl(BOOST_REGEX_DETAIL_NS::create_w32_regex_traits<charT>(::boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()))
669 Пустое тело функции.
```

<a id="sym-1743523"></a>

## boost::w32_regex_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 670 · function

```
size_type boost::w32_regex_traits::length(const char_type * p)
```

AST · строки 670–673

```
672 Возвращает std::char_traits<charT>::length(p)
```

<a id="sym-1743524"></a>

## boost::w32_regex_traits::syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 674 · function

```
regex_constants::syntax_type boost::w32_regex_traits::syntax_type(charT c) const
```

Возвращает результат m_pimpl->syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает m_pimpl->syntax_type(c)
```

<a id="sym-1743525"></a>

## boost::w32_regex_traits::escape_syntax_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 678 · function

```
regex_constants::escape_syntax_type boost::w32_regex_traits::escape_syntax_type(charT c) const
```

Возвращает результат m_pimpl->escape_syntax_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает m_pimpl->escape_syntax_type(c)
```

<a id="sym-1743526"></a>

## boost::w32_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 682 · function

```
charT boost::w32_regex_traits::translate(charT c) const
```

AST · строки 682–685

```
684 Возвращает c
```

<a id="sym-1743527"></a>

## boost::w32_regex_traits::translate_nocase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 686 · function

```
charT boost::w32_regex_traits::translate_nocase(charT c) const
```

Возвращает результат this->m_pimpl->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает this->m_pimpl->tolower(c)
```

<a id="sym-1743528"></a>

## boost::w32_regex_traits::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 690 · function

```
charT boost::w32_regex_traits::translate(charT c,bool icase) const
```

AST · строки 690–693

```
692 Возвращает icase ? this->m_pimpl->tolower(c) : c
```

<a id="sym-1743529"></a>

## boost::w32_regex_traits::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 694 · function

```
charT boost::w32_regex_traits::tolower(charT c) const
```

Возвращает результат this->m_pimpl->tolower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает this->m_pimpl->tolower(c)
```

<a id="sym-1743530"></a>

## boost::w32_regex_traits::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 698 · function

```
charT boost::w32_regex_traits::toupper(charT c) const
```

AST · строки 698–701

```
700 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_toupper(c, this->m_pimpl->m_locale)
```

<a id="sym-1743531"></a>

## boost::w32_regex_traits::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 702 · function

```
string_type boost::w32_regex_traits::transform(const charT * p1,const charT * p2) const
```

AST · строки 702–705

```
704 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::w32_transform(this->m_pimpl->m_locale, p1, p2)
```

<a id="sym-1743532"></a>

## boost::w32_regex_traits::transform_primary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 706 · function

```
string_type boost::w32_regex_traits::transform_primary(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->transform_primary с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает m_pimpl->transform_primary(p1, p2)
```

<a id="sym-1743533"></a>

## boost::w32_regex_traits::lookup_classname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 710 · function

```
char_class_type boost::w32_regex_traits::lookup_classname(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_classname с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает m_pimpl->lookup_classname(p1, p2)
```

<a id="sym-1743534"></a>

## boost::w32_regex_traits::lookup_collatename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 714 · function

```
string_type boost::w32_regex_traits::lookup_collatename(const charT * p1,const charT * p2) const
```

Возвращает результат m_pimpl->lookup_collatename с аргументами p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–717

```
716 Возвращает m_pimpl->lookup_collatename(p1, p2)
```

<a id="sym-1743535"></a>

## boost::w32_regex_traits::isctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 718 · function

```
bool boost::w32_regex_traits::isctype(charT c,char_class_type f) const
```

AST · строки 718–734

```
720 Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_base) && (this->m_pimpl->isctype(f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_base, c)))
722   Возвращает true
723 Иначе
723   Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_unicode) && BOOST_REGEX_DETAIL_NS::is_extended(c))
724     Возвращает true
725   Иначе
725     Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_word) && (c == '_'))
726       Возвращает true
727     Иначе
727       Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_vertical) && (::boost::BOOST_REGEX_DETAIL_NS::is_separator(c) || (c == '\v')))
729         Возвращает true
730       Иначе
730         Если ((f & BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_horizontal) && this->isctype(c, 0x0008u) && !this->isctype(c, BOOST_REGEX_DETAIL_NS::w32_regex_traits_implementation<charT>::mask_vertical))
732           Возвращает true
733 Возвращает false
```

<a id="sym-1743536"></a>

## boost::w32_regex_traits::toi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 735 · function

```
std::intmax_t boost::w32_regex_traits::toi(const charT * & p1,const charT * p2,int radix) const
```

AST · строки 735–738

```
737 Возвращает ::boost::BOOST_REGEX_DETAIL_NS::global_toi(p1, p2, radix, *this)
```

<a id="sym-1743537"></a>

## boost::w32_regex_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 739 · function

```
int boost::w32_regex_traits::value(charT c,int radix) const
```

AST · строки 739–743

```
741 Объявляет — int result = (int)::boost::BOOST_REGEX_DETAIL_NS::global_value(c);
742 Возвращает result < radix ? result : -1
```

<a id="sym-1743538"></a>

## boost::w32_regex_traits::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 744 · function

```
locale_type boost::w32_regex_traits::imbue(locale_type l)
```

AST · строки 744–749

```
746 Объявляет — ::boost::BOOST_REGEX_DETAIL_NS::lcid_type result(getloc());
747 Записывает в m_pimpl значение BOOST_REGEX_DETAIL_NS::create_w32_regex_traits<charT>(l)
748 Возвращает result
```

<a id="sym-1743539"></a>

## boost::w32_regex_traits::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 750 · function

```
locale_type boost::w32_regex_traits::getloc() const
```

AST · строки 750–753

```
752 Возвращает m_pimpl->m_locale
```

<a id="sym-1743540"></a>

## boost::w32_regex_traits::error_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 754 · function

```
std::string boost::w32_regex_traits::error_string(regex_constants::error_type n) const
```

Возвращает результат m_pimpl->error_string с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает m_pimpl->error_string(n)
```

<a id="sym-1743541"></a>

## boost::w32_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 763 · prototype

```
std::string boost::w32_regex_traits::catalog_name(const std::string & name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742245) · [вариант 2](symbols-1744.md#sym-1743545)

Комментарий исходника

```

extension:
set the name of the message catalog in use (defaults to "boost_regex").
```

<a id="sym-1743542"></a>

## boost::w32_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 764 · prototype

```
std::string boost::w32_regex_traits::get_catalog_name()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742247) · [вариант 2](symbols-1744.md#sym-1743547)

<a id="sym-1743543"></a>

## boost::w32_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 771 · prototype

```
std::string & boost::w32_regex_traits::get_catalog_name_inst()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1743.md#sym-1742246) · [вариант 2](symbols-1744.md#sym-1743546)

Комментарий исходника

```

catalog name handler:
```

<a id="sym-1743544"></a>

## boost::w32_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 774 · prototype

```
std::mutex & boost::w32_regex_traits::get_mutex_inst()
```

[Разбор связанной реализации](symbols-1744.md#sym-1743548)

<a id="sym-1743545"></a>

## boost::w32_regex_traits::catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 779 · function

```
std::string boost::w32_regex_traits::catalog_name(const std::string & name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 779–787

```
781 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
782   Объявляет — std::lock_guard<std::mutex> lk(get_mutex_inst());
784 Объявляет — std::string result(get_catalog_name_inst());
785 Записывает в get_catalog_name_inst() значение name
786 Возвращает result
```

<a id="sym-1743546"></a>

## boost::w32_regex_traits::get_catalog_name_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 790 · function

```
std::string & boost::w32_regex_traits::get_catalog_name_inst()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

Границы Ctags · строки 790–794

```
792 Объявляет — static std::string s_name;
793 Возвращает s_name
```

<a id="sym-1743547"></a>

## boost::w32_regex_traits::get_catalog_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 797 · function

```
std::string boost::w32_regex_traits::get_catalog_name()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 797–804

```
799 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
800   Объявляет — std::lock_guard<std::mutex> lk(get_mutex_inst());
802 Объявляет — std::string result(get_catalog_name_inst());
803 Возвращает result
```

<a id="sym-1743548"></a>

## boost::w32_regex_traits::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 808 · function

```
std::mutex & boost::w32_regex_traits::get_mutex_inst()
```

Границы Ctags · строки 808–812

```
810 Объявляет — static std::mutex s_mutex;
811 Возвращает s_mutex
```

<a id="sym-1743549"></a>

## boost::BOOST_REGEX_DETAIL_NS::get_code_page_for_locale_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 818 · function

```
unsigned int boost::BOOST_REGEX_DETAIL_NS::get_code_page_for_locale_id(lcid_type idx)
```

AST · строки 818–825

```
820 Объявляет — wchar_t code_page_string[7];
821 Если (boost::BOOST_REGEX_DETAIL_NS::GetLocaleInfoW(idx, locale_idefaultansicodepage, code_page_string, 7) == 0)
822   Возвращает 0
824 Возвращает static_cast<unsigned int>(_wtol(code_page_string))
```

<a id="sym-1743550"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 829 · function

```
void boost::BOOST_REGEX_DETAIL_NS::w32_regex_traits_char_layer::init()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_W32_REGEX_TRAITS_HPP_INCLUDED
#ifndef BOOST_REGEX_NO_WIN32_LOCALE
```

AST · строки 829–925

```
833 Вызывает std::memset(m_char_map, 0, sizeof(m_char_map))
834 Объявляет — cat_type cat;
835 Объявляет — std::string cat_name(w32_regex_traits<char>::get_catalog_name());
836 Если (cat_name.size())
838   Записывает в cat значение ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(cat_name)
839   Если (!cat)
841     Объявляет — std::string m("Unable to open message catalog: ");
842     Объявляет — std::runtime_error err(m + cat_name);
843     Вызывает ::boost::BOOST_REGEX_DETAIL_NS::raise_runtime_error(err)
849 Если (cat)
851   Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
853     Объявляет — string_type mss = ::boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(cat, this->m_locale, i, get_default_syntax(i));
854     Цикл — for (string_type::size_type j = 0; j < mss.size(); ++j)
856       Записывает в m_char_map[static_cast<unsigned char>(mss[j])] значение i
860 Иначе
862   Цикл — for (regex_constants::syntax_type i = 1; i < regex_constants::syntax_max; ++i)
864     Объявляет — const char* ptr = get_default_syntax(i);
865     Цикл с условием — while (ptr && *ptr)
867       Записывает в m_char_map[static_cast<unsigned char>(*ptr)] значение i
868       Операция — ++ptr
875 Объявляет — unsigned char i = 'A';
876 Тело цикла — do
878   Если (m_char_map[i] == 0)
880     Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, 0x0002u, (char)i))
881       Записывает в m_char_map[i] значение regex_constants::escape_type_class
882     Иначе
882       Если (::boost::BOOST_REGEX_DETAIL_NS::w32_is(this->m_locale, 0x0001u, (char)i))
883         Записывает в m_char_map[i] значение regex_constants::escape_type_not_class
876 Условие продолжения — (0xFF != i++)
890 Объявляет — char char_map[1 << CHAR_BIT];
891 Цикл — for (int ii = 0; ii < (1 << CHAR_BIT); ++ii)
892   Записывает в char_map[ii] значение static_cast<char>(ii)
893 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
894   Объявляет — int r = boost::BOOST_REGEX_DETAIL_NS::LCMapStringA(this->m_locale, lcmap_lowercase, char_map, 1 << CHAR_BIT, this->m_lower_map, 1 << CHAR_BIT);
895   Вызывает BOOST_REGEX_ASSERT(r != 0)
896   Ветка препроцессора — #else
897     Объявляет — unsigned int code_page = get_code_page_for_locale_id(this->m_locale);
898     Вызывает BOOST_REGEX_ASSERT(code_page != 0)
900     Объявляет — wchar_t wide_char_map[1 << CHAR_BIT];
901     Объявляет — int conv_r = boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, char_map, 1 << CHAR_BIT, wide_char_map, 1 << CHAR_BIT);
902     Вызывает BOOST_REGEX_ASSERT(conv_r != 0)
904     Объявляет — wchar_t wide_lower_map[1 << CHAR_BIT];
905     Объявляет — int r = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW(this->m_locale, lcmap_lowercase, wide_char_map, 1 << CHAR_BIT, wide_lower_map, 1 << CHAR_BIT);
906     Вызывает BOOST_REGEX_ASSERT(r != 0)
908     Записывает в conv_r значение boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(code_page, 0, wide_lower_map, r, this->m_lower_map, 1 << CHAR_BIT, NULL, NULL)
909     Вызывает BOOST_REGEX_ASSERT(conv_r != 0)
911 Если (r < (1 << CHAR_BIT))
915   Цикл — for (int jj = r; jj < (1 << CHAR_BIT); ++jj)
916     Записывает в this->m_lower_map[jj] значение static_cast<char>(jj)
919 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
920   Записывает в r значение boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(this->m_locale, ct_ctype1, char_map, 1 << CHAR_BIT, this->m_type_map)
921   Ветка препроцессора — #else
922     Записывает в r значение boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(this->m_locale, ct_ctype1, wide_char_map, 1 << CHAR_BIT, this->m_type_map)
924 Вызывает BOOST_REGEX_ASSERT(0 != r)
```

<a id="sym-1743551"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 927 · function

```
lcid_type boost::BOOST_REGEX_DETAIL_NS::w32_get_default_locale()
```

Возвращает результат boost::BOOST_REGEX_DETAIL_NS::GetUserDefaultLCID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает boost::BOOST_REGEX_DETAIL_NS::GetUserDefaultLCID()
```

<a id="sym-1743552"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 932 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(char c,lcid_type idx)
```

AST · строки 932–953

```
934 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
935   Объявляет — word mask;
936   Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(idx, ct_ctype1, &c, 1, &mask) && (mask & c1_lower))
937     Возвращает true
938   Возвращает false
939   Ветка препроцессора — #else
940     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
941     Если (code_page == 0)
942       Возвращает false
944     Объявляет — wchar_t wide_c;
945     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
946       Возвращает false
948     Объявляет — word mask;
949     Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &wide_c, 1, &mask) && (mask & c1_lower))
950       Возвращает true
951     Возвращает false
```

<a id="sym-1743553"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 955 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_lower(wchar_t c,lcid_type idx)
```

AST · строки 955–961

```
957 Объявляет — word mask;
958 Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &c, 1, &mask) && (mask & c1_lower))
959   Возвращает true
960 Возвращает false
```

<a id="sym-1743554"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 963 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(char c,lcid_type idx)
```

AST · строки 963–984

```
965 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
966   Объявляет — word mask;
967   Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(idx, ct_ctype1, &c, 1, &mask) && (mask & c1_upper))
968     Возвращает true
969   Возвращает false
970   Ветка препроцессора — #else
971     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
972     Если (code_page == 0)
973       Возвращает false
975     Объявляет — wchar_t wide_c;
976     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
977       Возвращает false
979     Объявляет — word mask;
980     Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &wide_c, 1, &mask) && (mask & c1_upper))
981       Возвращает true
982     Возвращает false
```

<a id="sym-1743555"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 986 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is_upper(wchar_t c,lcid_type idx)
```

AST · строки 986–992

```
988 Объявляет — word mask;
989 Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &c, 1, &mask) && (mask & c1_upper))
990   Возвращает true
991 Возвращает false
```

<a id="sym-1743556"></a>

## boost::BOOST_REGEX_DETAIL_NS::free_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 994 · function

```
void boost::BOOST_REGEX_DETAIL_NS::free_module(void * mod)
```

AST · строки 994–997

```
996 Вызывает boost::BOOST_REGEX_DETAIL_NS::FreeLibrary(static_cast<HMODULE>(mod))
```

<a id="sym-1743557"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 999 · function

```
cat_type boost::BOOST_REGEX_DETAIL_NS::w32_cat_open(const std::string & name)
```

AST · строки 999–1012

```
1001 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1002   Объявляет — cat_type result(boost::BOOST_REGEX_DETAIL_NS::LoadLibraryA(name.c_str()), &free_module);
1003   Возвращает result
1004   Ветка препроцессора — #else
1005     Объявляет — wchar_t* wide_name = (wchar_t*)_alloca((name.size() + 1) * sizeof(wchar_t));
1006     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(cp_acp, 0, name.c_str(), (int)name.size(), wide_name, (int)(name.size() + 1)) == 0)
1007       Возвращает cat_type()
1009     Объявляет — cat_type result(boost::BOOST_REGEX_DETAIL_NS::LoadLibraryW(wide_name), &free_module);
1010     Возвращает result
```

<a id="sym-1743558"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1014 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type,int i,const std::string & def)
```

AST · строки 1014–1045

```
1016 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1017   Объявляет — char buf[256];
1018   Если (0 == boost::BOOST_REGEX_DETAIL_NS::LoadStringA( static_cast<HMODULE>(cat.get()), i, buf, 256 ))
1025     Возвращает def
1027   Ветка препроцессора — #else
1028     Объявляет — wchar_t wbuf[256];
1029     Объявляет — int r = boost::BOOST_REGEX_DETAIL_NS::LoadStringW( static_cast<HMODULE>(cat.get()), i, wbuf, 256 );
1035     Если (r == 0)
1036       Возвращает def
1039     Объявляет — int buf_size = 1 + boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(cp_acp, 0, wbuf, r, NULL, 0, NULL, NULL);
1040     Объявляет — char* buf = (char*)_alloca(buf_size);
1041     Если (boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(cp_acp, 0, wbuf, r, buf, buf_size, NULL, NULL) == 0)
1042       Возвращает def
1044 Возвращает std::string(buf)
```

<a id="sym-1743559"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_cat_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1048 · function

```
std::wstring boost::BOOST_REGEX_DETAIL_NS::w32_cat_get(const cat_type & cat,lcid_type,int i,const std::wstring & def)
```

AST · строки 1048–1056

```
1050 Объявляет — wchar_t buf[256];
1051 Если (0 == boost::BOOST_REGEX_DETAIL_NS::LoadStringW(static_cast<HMODULE>(cat.get()), i, buf, 256))
1053   Возвращает def
1055 Возвращает std::wstring(buf)
```

<a id="sym-1743560"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1058 · function

```
std::string boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type idx,const char * p1,const char * p2)
```

AST · строки 1058–1117

```
1060 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1061   Объявляет — int bytes = boost::BOOST_REGEX_DETAIL_NS::LCMapStringA( idx, // locale identifier lcmap_sortkey, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
1069   Если (!bytes)
1070     Возвращает std::string(p1, p2)
1071   Объявляет — std::string result(++bytes, '\0');
1072   Записывает в bytes значение boost::BOOST_REGEX_DETAIL_NS::LCMapStringA( idx, // locale identifier lcmap_sortkey, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string &*result.begin(), // destination buffer bytes // size of destination buffer )
1080   Ветка препроцессора — #else
1081     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
1082     Если (code_page == 0)
1083       Возвращает std::string(p1, p2)
1085     Объявляет — int src_len = static_cast<int>(p2 - p1);
1086     Объявляет — wchar_t* wide_p1 = (wchar_t*)_alloca((src_len + 1) * 2);
1087     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, p1, src_len, wide_p1, src_len + 1) == 0)
1088       Возвращает std::string(p1, p2)
1090     Объявляет — int bytes = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_sortkey, // mapping transformation type wide_p1, // source string src_len, // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
1098     Если (!bytes)
1099       Возвращает std::string(p1, p2)
1100     Объявляет — std::string result(++bytes, '\0');
1101     Записывает в bytes значение boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_sortkey, // mapping transformation type wide_p1, // source string src_len, // number of characters in source string (wchar_t*) & *result.begin(), // destination buffer bytes // size of destination buffer )
1110 Если (bytes > static_cast<int>(result.size()))
1111   Возвращает std::string(p1, p2)
1112 Цикл с условием — while (result.size() && result[result.size() - 1] == '\0')
1114   Вызывает result.erase(result.size() - 1)
1116 Возвращает result
```

<a id="sym-1743561"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1120 · function

```
std::wstring boost::BOOST_REGEX_DETAIL_NS::w32_transform(lcid_type idx,const wchar_t * p1,const wchar_t * p2)
```

AST · строки 1120–1151

```
1122 Объявляет — int bytes = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_sortkey, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string 0, // destination buffer 0 // size of destination buffer );
1130 Если (!bytes)
1131   Возвращает std::wstring(p1, p2)
1132 Объявляет — std::string result(++bytes, '\0');
1133 Записывает в bytes значение boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_sortkey, // mapping transformation type p1, // source string static_cast<int>(p2 - p1), // number of characters in source string reinterpret_cast<wchar_t*>(&*result.begin()), // destination buffer *of bytes* bytes // size of destination buffer )
1141 Если (bytes > static_cast<int>(result.size()))
1142   Возвращает std::wstring(p1, p2)
1143 Цикл с условием — while (result.size() && result[result.size() - 1] == L'\0')
1145   Вызывает result.erase(result.size() - 1)
1147 Объявляет — std::wstring r2;
1148 Цикл — for (std::string::size_type i = 0; i < result.size(); ++i)
1149   Вызывает r2.append(1, static_cast<wchar_t>(static_cast<unsigned char>(result[i])))
1150 Возвращает r2
```

<a id="sym-1743562"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1153 · function

```
char boost::BOOST_REGEX_DETAIL_NS::w32_tolower(char c,lcid_type idx)
```

AST · строки 1153–1190

```
1155 Объявляет — char result[2];
1156 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1157   Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringA( idx, // locale identifier lcmap_lowercase, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1164   Если (b == 0)
1165     Возвращает c
1166   Ветка препроцессора — #else
1167     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
1168     Если (code_page == 0)
1169       Возвращает c
1171     Объявляет — wchar_t wide_c;
1172     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1173       Возвращает c
1175     Объявляет — wchar_t wide_result;
1176     Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_lowercase, // mapping transformation type &wide_c, // source string 1, // number of characters in source string &wide_result, // destination buffer 1);
1183     Если (b == 0)
1184       Возвращает c
1186     Если (boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(code_page, 0, &wide_result, 1, result, 2, NULL, NULL) == 0)
1187       Возвращает c
1189 Возвращает result[0]
```

<a id="sym-1743563"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1193 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::w32_tolower(wchar_t c,lcid_type idx)
```

AST · строки 1193–1206

```
1195 Объявляет — wchar_t result[2];
1196 Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_lowercase, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1203 Если (b == 0)
1204   Возвращает c
1205 Возвращает result[0]
```

<a id="sym-1743564"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1208 · function

```
char boost::BOOST_REGEX_DETAIL_NS::w32_toupper(char c,lcid_type idx)
```

AST · строки 1208–1245

```
1210 Объявляет — char result[2];
1211 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1212   Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringA( idx, // locale identifier lcmap_uppercase, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1219   Если (b == 0)
1220     Возвращает c
1221   Ветка препроцессора — #else
1222     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
1223     Если (code_page == 0)
1224       Возвращает c
1226     Объявляет — wchar_t wide_c;
1227     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1228       Возвращает c
1230     Объявляет — wchar_t wide_result;
1231     Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_uppercase, // mapping transformation type &wide_c, // source string 1, // number of characters in source string &wide_result, // destination buffer 1);
1238     Если (b == 0)
1239       Возвращает c
1241     Если (boost::BOOST_REGEX_DETAIL_NS::WideCharToMultiByte(code_page, 0, &wide_result, 1, result, 2, NULL, NULL) == 0)
1242       Возвращает c
1244 Возвращает result[0]
```

<a id="sym-1743565"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1248 · function

```
wchar_t boost::BOOST_REGEX_DETAIL_NS::w32_toupper(wchar_t c,lcid_type idx)
```

AST · строки 1248–1261

```
1250 Объявляет — wchar_t result[2];
1251 Объявляет — int b = boost::BOOST_REGEX_DETAIL_NS::LCMapStringW( idx, // locale identifier lcmap_uppercase, // mapping transformation type &c, // source string 1, // number of characters in source string result, // destination buffer 1);
1258 Если (b == 0)
1259   Возвращает c
1260 Возвращает result[0]
```

<a id="sym-1743566"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1263 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type idx,std::uint32_t m,char c)
```

AST · строки 1263–1284

```
1265 Объявляет — word mask;
1266 Ветка препроцессора — #ifndef BOOST_NO_ANSI_APIS
1267   Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExA(idx, ct_ctype1, &c, 1, &mask) && (mask & m & w32_regex_traits_implementation<char>::mask_base))
1268     Возвращает true
1269   Ветка препроцессора — #else
1270     Объявляет — unsigned int code_page = get_code_page_for_locale_id(idx);
1271     Если (code_page == 0)
1272       Возвращает false
1274     Объявляет — wchar_t wide_c;
1275     Если (boost::BOOST_REGEX_DETAIL_NS::MultiByteToWideChar(code_page, 0, &c, 1, &wide_c, 1) == 0)
1276       Возвращает false
1278     Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &wide_c, 1, &mask) && (mask & m & w32_regex_traits_implementation<char>::mask_base))
1279       Возвращает true
1281 Если ((m & w32_regex_traits_implementation<char>::mask_word) && (c == '_'))
1282   Возвращает true
1283 Возвращает false
```

<a id="sym-1743567"></a>

## boost::BOOST_REGEX_DETAIL_NS::w32_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/regex/v5/w32_regex_traits.hpp, строка 1287 · function

```
bool boost::BOOST_REGEX_DETAIL_NS::w32_is(lcid_type idx,std::uint32_t m,wchar_t c)
```

AST · строки 1287–1297

```
1289 Объявляет — word mask;
1290 Если (boost::BOOST_REGEX_DETAIL_NS::GetStringTypeExW(idx, ct_ctype1, &c, 1, &mask) && (mask & m & w32_regex_traits_implementation<wchar_t>::mask_base))
1291   Возвращает true
1292 Если ((m & w32_regex_traits_implementation<wchar_t>::mask_word) && (c == '_'))
1293   Возвращает true
1294 Если ((m & w32_regex_traits_implementation<wchar_t>::mask_unicode) && (c > 0xff))
1295   Возвращает true
1296 Возвращает false
```

<a id="sym-1743568"></a>

## boost::safe_numerics::automatic::division_result::rx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/automatic.hpp, строка 198 · function

```
r_interval_type boost::safe_numerics::automatic::division_result::rx()
```

AST · строки 198–214

```
199 Если (u_interval.u < r_type(0) || u_interval.l > r_type(0))
201   Возвращает t_interval / u_interval
202 Возвращает utility::minmax( std::initializer_list<r_type> { t_interval.l / u_interval.l, t_interval.l / r_type(-1), t_interval.l / r_type(1), t_interval.l / u_interval.u, t_interval.u / u_interval.l, t_interval.u / r_type(-1), t_interval.u / r_type(1), t_interval.u / u_interval.u, } )
```

<a id="sym-1743569"></a>

## boost::safe_numerics::automatic::modulus_result::rx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/automatic.hpp, строка 258 · function

```
r_interval_type boost::safe_numerics::automatic::modulus_result::rx()
```

AST · строки 258–274

```
259 Если (u_interval.u < r_type(0) || u_interval.l > r_type(0))
261   Возвращает t_interval / u_interval
262 Возвращает utility::minmax( std::initializer_list<r_type> { t_interval.l % u_interval.l, t_interval.l % r_type(-1), t_interval.l % r_type(1), t_interval.l % u_interval.u, t_interval.u % u_interval.l, t_interval.u % r_type(-1), t_interval.u % r_type(1), t_interval.u % u_interval.u, } )
```

<a id="sym-1743570"></a>

## boost::safe_numerics::automatic::comparison_result::union_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/automatic.hpp, строка 340 · function

```
r_interval_type boost::safe_numerics::automatic::comparison_result::union_interval(const r_interval_type & t,const r_interval_type & u)
```

AST · строки 340–349

```
345 Объявляет — const r_type & rmin = static_cast<bool>(t.l < u.l) ? t.l : u.l;
347 Объявляет — const r_type & rmax = static_cast<bool>(t.u < u.u) ? u.u : t.u;
348 Возвращает r_interval_type(rmin, rmax)
```

<a id="sym-1743571"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 57 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 57–59

```
58 Возвращает static_cast<R>(t)
```

<a id="sym-1743572"></a>

## boost::safe_numerics::checked_operation::minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 69 · function

```
checked_result<R> boost::safe_numerics::checked_operation::minus(const R & t)
```

AST · строки 69–71

```
70 Возвращает - t
```

<a id="sym-1743573"></a>

## boost::safe_numerics::checked_operation::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 73 · function

```
checked_result<R> boost::safe_numerics::checked_operation::add(const R & t,const R & u)
```

AST · строки 73–75

```
74 Возвращает t + u
```

<a id="sym-1743574"></a>

## boost::safe_numerics::checked_operation::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 77 · function

```
checked_result<R> boost::safe_numerics::checked_operation::subtract(const R & t,const R & u)
```

AST · строки 77–79

```
78 Возвращает t - u
```

<a id="sym-1743575"></a>

## boost::safe_numerics::checked_operation::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 81 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply(const R & t,const R & u)
```

AST · строки 81–83

```
82 Возвращает t * u
```

<a id="sym-1743576"></a>

## boost::safe_numerics::checked_operation::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 85 · function

```
checked_result<R> boost::safe_numerics::checked_operation::divide(const R & t,const R & u)
```

AST · строки 85–87

```
86 Возвращает t / u
```

<a id="sym-1743577"></a>

## boost::safe_numerics::checked_operation::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 89 · function

```
checked_result<R> boost::safe_numerics::checked_operation::modulus(const R & t,const R & u)
```

AST · строки 89–91

```
90 Возвращает t % u
```

<a id="sym-1743578"></a>

## boost::safe_numerics::checked_operation::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 93 · function

```
boost::logic::tribool boost::safe_numerics::checked_operation::less_than(const R & t,const R & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 93–95

```
94 Возвращает t < u
```

<a id="sym-1743579"></a>

## boost::safe_numerics::checked_operation::greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 97 · function

```
boost::logic::tribool boost::safe_numerics::checked_operation::greater_than(const R & t,const R & u)
```

Результат определяет оператор > для левого операнда t и правого операнда u.

AST · строки 97–99

```
98 Возвращает t > u
```

<a id="sym-1743580"></a>

## boost::safe_numerics::checked_operation::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 101 · function

```
boost::logic::tribool boost::safe_numerics::checked_operation::equal(const R & t,const R & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 101–103

```
102 Возвращает t < u
```

<a id="sym-1743581"></a>

## boost::safe_numerics::checked_operation::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 105 · function

```
checked_result<R> boost::safe_numerics::checked_operation::left_shift(const R & t,const R & u)
```

AST · строки 105–107

```
106 Возвращает t << u
```

<a id="sym-1743582"></a>

## boost::safe_numerics::checked_operation::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 109 · function

```
checked_result<R> boost::safe_numerics::checked_operation::right_shift(const R & t,const R & u)
```

AST · строки 109–111

```
110 Возвращает t >> u
```

<a id="sym-1743583"></a>

## boost::safe_numerics::checked_operation::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 113 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_or(const R & t,const R & u)
```

AST · строки 113–115

```
114 Возвращает t | u
```

<a id="sym-1743584"></a>

## boost::safe_numerics::checked_operation::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 117 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_xor(const R & t,const R & u)
```

AST · строки 117–119

```
118 Возвращает t ^ u
```

<a id="sym-1743585"></a>

## boost::safe_numerics::checked_operation::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 121 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_and(const R & t,const R & u)
```

AST · строки 121–123

```
122 Возвращает t & u
```

<a id="sym-1743586"></a>

## boost::safe_numerics::checked_operation::bitwise_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 125 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_not(const R & t)
```

AST · строки 125–127

```
126 Возвращает ~t
```

<a id="sym-1743587"></a>

## boost::safe_numerics::checked::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 136 · function

```
checked_result<R> boost::safe_numerics::checked::cast(const T & t)
```

AST · строки 136–143

```
137 Возвращает heterogeneous_checked_operation< R, std::numeric_limits<R>::min(), std::numeric_limits<R>::max(), T >::cast(t)
```

<a id="sym-1743588"></a>

## boost::safe_numerics::checked::minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 145 · function

```
checked_result<R> boost::safe_numerics::checked::minus(const R & t)
```

AST · строки 145–147

```
146 Возвращает checked_operation<R>::minus(t)
```

<a id="sym-1743589"></a>

## boost::safe_numerics::checked::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 149 · function

```
checked_result<R> boost::safe_numerics::checked::add(const R & t,const R & u)
```

AST · строки 149–151

```
150 Возвращает checked_operation<R>::add(t, u)
```

<a id="sym-1743590"></a>

## boost::safe_numerics::checked::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 153 · function

```
checked_result<R> boost::safe_numerics::checked::subtract(const R & t,const R & u)
```

AST · строки 153–155

```
154 Возвращает checked_operation<R>::subtract(t, u)
```

<a id="sym-1743591"></a>

## boost::safe_numerics::checked::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 157 · function

```
checked_result<R> boost::safe_numerics::checked::multiply(const R & t,const R & u)
```

AST · строки 157–159

```
158 Возвращает checked_operation<R>::multiply(t, u)
```

<a id="sym-1743592"></a>

## boost::safe_numerics::checked::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 161 · function

```
checked_result<R> boost::safe_numerics::checked::divide(const R & t,const R & u)
```

AST · строки 161–163

```
162 Возвращает checked_operation<R>::divide(t, u)
```

<a id="sym-1743593"></a>

## boost::safe_numerics::checked::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 165 · function

```
checked_result<R> boost::safe_numerics::checked::modulus(const R & t,const R & u)
```

AST · строки 165–167

```
166 Возвращает checked_operation<R>::modulus(t, u)
```

<a id="sym-1743594"></a>

## boost::safe_numerics::checked::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 169 · function

```
checked_result<bool> boost::safe_numerics::checked::less_than(const R & t,const R & u)
```

AST · строки 169–171

```
170 Возвращает checked_operation<R>::less_than(t, u)
```

<a id="sym-1743595"></a>

## boost::safe_numerics::checked::greater_than_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 173 · function

```
checked_result<bool> boost::safe_numerics::checked::greater_than_equal(const R & t,const R & u)
```

AST · строки 173–175

```
174 Возвращает ! checked_operation<R>::less_than(t, u)
```

<a id="sym-1743596"></a>

## boost::safe_numerics::checked::greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 177 · function

```
checked_result<bool> boost::safe_numerics::checked::greater_than(const R & t,const R & u)
```

AST · строки 177–179

```
178 Возвращает checked_operation<R>::greater_than(t, u)
```

<a id="sym-1743597"></a>

## boost::safe_numerics::checked::less_than_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 181 · function

```
checked_result<bool> boost::safe_numerics::checked::less_than_equal(const R & t,const R & u)
```

AST · строки 181–183

```
182 Возвращает ! checked_operation<R>::greater_than(t, u)
```

<a id="sym-1743598"></a>

## boost::safe_numerics::checked::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 185 · function

```
checked_result<bool> boost::safe_numerics::checked::equal(const R & t,const R & u)
```

AST · строки 185–187

```
186 Возвращает checked_operation<R>::equal(t, u)
```

<a id="sym-1743599"></a>

## boost::safe_numerics::checked::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 189 · function

```
checked_result<R> boost::safe_numerics::checked::left_shift(const R & t,const R & u)
```

AST · строки 189–191

```
190 Возвращает checked_operation<R>::left_shift(t, u)
```

<a id="sym-1743600"></a>

## boost::safe_numerics::checked::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 193 · function

```
checked_result<R> boost::safe_numerics::checked::right_shift(const R & t,const R & u)
```

AST · строки 193–195

```
194 Возвращает checked_operation<R>::right_shift(t, u)
```

<a id="sym-1743601"></a>

## boost::safe_numerics::checked::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 197 · function

```
checked_result<R> boost::safe_numerics::checked::bitwise_or(const R & t,const R & u)
```

AST · строки 197–199

```
198 Возвращает checked_operation<R>::bitwise_or(t, u)
```

<a id="sym-1743602"></a>

## boost::safe_numerics::checked::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 201 · function

```
checked_result<R> boost::safe_numerics::checked::bitwise_xor(const R & t,const R & u)
```

AST · строки 201–203

```
202 Возвращает checked_operation<R>::bitwise_xor(t, u)
```

<a id="sym-1743603"></a>

## boost::safe_numerics::checked::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 205 · function

```
checked_result<R> boost::safe_numerics::checked::bitwise_and(const R & t,const R & u)
```

AST · строки 205–207

```
206 Возвращает checked_operation<R>::bitwise_and(t, u)
```

<a id="sym-1743604"></a>

## boost::safe_numerics::checked::bitwise_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_default.hpp, строка 209 · function

```
checked_result<R> boost::safe_numerics::checked::bitwise_not(const R & t)
```

AST · строки 209–211

```
210 Возвращает checked_operation<R>::bitwise_not(t)
```

<a id="sym-1743605"></a>

## boost::safe_numerics::checked::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 43 · function

```
checked_result<R> boost::safe_numerics::checked::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 43–45

```
44 Возвращает t
```

<a id="sym-1743606"></a>

## boost::safe_numerics::checked::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 68 · function

```
checked_result<R> boost::safe_numerics::checked::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 68–70

```
69 Возвращает t
```

<a id="sym-1743607"></a>

## boost::safe_numerics::checked::checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 79 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::cast(const T & t)
```

AST · строки 79–86

```
80 Возвращает cast_impl_detail::cast_impl( t, std::is_signed<R>(), std::is_signed<T>() )
```

<a id="sym-1743608"></a>

## boost::safe_numerics::checked::checked_operation::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 87 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::add(const T & t,const U & u)
```

AST · строки 87–89

```
88 Возвращает t + u
```

<a id="sym-1743609"></a>

## boost::safe_numerics::checked::checked_operation::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 91 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::subtract(const T & t,const U & u)
```

AST · строки 91–96

```
95 Возвращает t - u
```

<a id="sym-1743610"></a>

## boost::safe_numerics::checked::checked_operation::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 98 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::multiply(const T & t,const U & u)
```

AST · строки 98–103

```
102 Возвращает t * u
```

<a id="sym-1743611"></a>

## boost::safe_numerics::checked::checked_operation::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 105 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::divide(const T & t,const U & u)
```

AST · строки 105–110

```
109 Возвращает t / u
```

<a id="sym-1743612"></a>

## boost::safe_numerics::checked::checked_operation::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 112 · function

```
checked_result<R> boost::safe_numerics::checked::checked_operation::modulus(const T & t,const U & u)
```

AST · строки 112–117

```
116 Возвращает t % u
```

<a id="sym-1743613"></a>

## boost::safe_numerics::checked::checked_operation::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 119 · function

```
bool boost::safe_numerics::checked::checked_operation::less_than(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 119–121

```
120 Возвращает t < u
```

<a id="sym-1743614"></a>

## boost::safe_numerics::checked::checked_operation::greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 123 · function

```
bool boost::safe_numerics::checked::checked_operation::greater_than(const T & t,const U & u)
```

Результат определяет оператор > для левого операнда t и правого операнда u.

AST · строки 123–125

```
124 Возвращает t > u
```

<a id="sym-1743615"></a>

## boost::safe_numerics::checked::checked_operation::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 127 · function

```
bool boost::safe_numerics::checked::checked_operation::equal(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 127–129

```
128 Возвращает t < u
```

<a id="sym-1743616"></a>

## boost::safe_numerics::checked::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 140 · function

```
boost::safe_numerics::checked::less_than(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 140–142

```
141 Возвращает t < u
```

<a id="sym-1743617"></a>

## boost::safe_numerics::checked::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 151 · function

```
boost::safe_numerics::checked::equal(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 151–153

```
152 Возвращает t < u
```

<a id="sym-1743618"></a>

## boost::safe_numerics::checked::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 162 · function

```
boost::safe_numerics::checked::left_shift(const T & t,const U & u)
```

AST · строки 162–164

```
163 Возвращает t << u
```

<a id="sym-1743619"></a>

## boost::safe_numerics::checked::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 173 · function

```
boost::safe_numerics::checked::right_shift(const T & t,const U & u)
```

AST · строки 173–175

```
174 Возвращает t >> u
```

<a id="sym-1743620"></a>

## boost::safe_numerics::checked::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 184 · function

```
boost::safe_numerics::checked::bitwise_or(const T & t,const U & u)
```

AST · строки 184–186

```
185 Возвращает t | u
```

<a id="sym-1743621"></a>

## boost::safe_numerics::checked::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 195 · function

```
boost::safe_numerics::checked::bitwise_xor(const T & t,const U & u)
```

AST · строки 195–197

```
196 Возвращает t ^ u
```

<a id="sym-1743622"></a>

## boost::safe_numerics::checked::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_float.hpp, строка 206 · function

```
boost::safe_numerics::checked::bitwise_and(const T & t,const U & u)
```

AST · строки 206–208

```
207 Возвращает t & u
```

<a id="sym-1743623"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 59 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl(const T & t,std::true_type,std::true_type)
```

AST · строки 59–78

```
66 Возвращает boost::safe_numerics::safe_compare::greater_than(t, Max) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted signed value too large" ) : boost::safe_numerics::safe_compare::less_than(t, Min) ? F::template invoke<safe_numerics_error::negative_overflow_error>( "converted signed value too small" ) : checked_result<R>(static_cast<R>(t))
```

<a id="sym-1743624"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 80 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl(const T & t,std::true_type,std::false_type)
```

AST · строки 80–100

```
87 Возвращает boost::safe_numerics::safe_compare::greater_than(t, Max) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted unsigned value too large" ) : boost::safe_numerics::safe_compare::less_than(t, Min) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted unsigned value too small" ) : checked_result<R>(static_cast<R>(t))
```

<a id="sym-1743625"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 102 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl(const T & t,std::false_type,std::false_type)
```

AST · строки 102–122

```
109 Возвращает boost::safe_numerics::safe_compare::greater_than(t, Max) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted unsigned value too large" ) : boost::safe_numerics::safe_compare::less_than(t, Min) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted unsigned value too small" ) : checked_result<R>(static_cast<R>(t))
```

<a id="sym-1743626"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 124 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast_impl_detail::cast_impl(const T & t,std::false_type,std::true_type)
```

AST · строки 124–142

```
129 Возвращает boost::safe_numerics::safe_compare::less_than(t, Min) ? F::template invoke<safe_numerics_error::domain_error>( "converted value to low or negative" ) : boost::safe_numerics::safe_compare::greater_than(t, Max) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "converted signed value too large" ) : checked_result<R>(static_cast<R>(t))
```

<a id="sym-1743627"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 146 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 146–153

```
147 Возвращает cast_impl_detail::cast_impl( t, std::is_signed<R>(), std::is_signed<T>() )
```

<a id="sym-1743628"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 176 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 176–178

```
177 Возвращает static_cast<R>(t)
```

<a id="sym-1743629"></a>

## boost::safe_numerics::heterogeneous_checked_operation::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 203 · function

```
checked_result<R> boost::safe_numerics::heterogeneous_checked_operation::cast(const T & t)
```

AST · строки 203–213

```
204 Если (std::numeric_limits<R>::digits < std::numeric_limits<T>::digits)
205   Если (utility::significant_bits(t) > std::numeric_limits<R>::digits)
206     Возвращает F::invoke( safe_numerics_error::precision_overflow_error, "keep precision" )
212 Возвращает t
```

<a id="sym-1743630"></a>

## boost::safe_numerics::checked_operation::add_impl_detail::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 232 · function

```
checked_result<R> boost::safe_numerics::checked_operation::add_impl_detail::add(const R t,const R u,std::false_type)
```

AST · строки 232–246

```
237 Возвращает // INT30-C. Ensure that unsigned integer operations do not wrap std::numeric_limits<R>::max() - u < t ? F::template invoke<safe_numerics_error::positive_overflow_error>( "addition result too large" ) : checked_result<R>(t + u)
```

<a id="sym-1743631"></a>

## boost::safe_numerics::checked_operation::add_impl_detail::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 249 · function

```
checked_result<R> boost::safe_numerics::checked_operation::add_impl_detail::add(const R t,const R u,std::true_type)
```

AST · строки 249–269

```
255 Возвращает // INT32-C. Ensure that operations on signed integers do not result in overflow ((u > 0) && (t > (std::numeric_limits<R>::max() - u))) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "addition result too large" ) : ((u < 0) && (t < (std::numeric_limits<R>::min() - u))) ? F::template invoke<safe_numerics_error::negative_overflow_error>( "addition result too low" ) : checked_result<R>(t + u)
```

<a id="sym-1743632"></a>

## boost::safe_numerics::checked_operation::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 273 · function

```
checked_result<R> boost::safe_numerics::checked_operation::add(const R & t,const R & u)
```

AST · строки 273–275

```
274 Возвращает add_impl_detail::add(t, u, std::is_signed<R>())
```

<a id="sym-1743633"></a>

## boost::safe_numerics::checked_operation::subtract_impl_detail::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 282 · function

```
checked_result<R> boost::safe_numerics::checked_operation::subtract_impl_detail::subtract(const R t,const R u,std::false_type)
```

AST · строки 282–296

```
288 Возвращает t < u ? F::template invoke<safe_numerics_error::negative_overflow_error>( "subtraction result cannot be negative" ) : checked_result<R>(t - u)
```

<a id="sym-1743634"></a>

## boost::safe_numerics::checked_operation::subtract_impl_detail::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 299 · function

```
checked_result<R> boost::safe_numerics::checked_operation::subtract_impl_detail::subtract(const R t,const R u,std::true_type)
```

AST · строки 299–318

```
304 Возвращает // INT32-C. Ensure that operations on signed integers do not result in overflow ((u > 0) && (t < (std::numeric_limits<R>::min() + u))) ? F::template invoke<safe_numerics_error::negative_overflow_error>( "subtraction result overflows result type" ) : ((u < 0) && (t > (std::numeric_limits<R>::max() + u))) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "subtraction result overflows result type" ) : checked_result<R>(t - u)
```

<a id="sym-1743635"></a>

## boost::safe_numerics::checked_operation::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 322 · function

```
checked_result<R> boost::safe_numerics::checked_operation::subtract(const R & t,const R & u)
```

AST · строки 322–324

```
323 Возвращает subtract_impl_detail::subtract(t, u, std::is_signed<R>())
```

<a id="sym-1743636"></a>

## boost::safe_numerics::checked_operation::minus_impl_detail::minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 331 · function

```
checked_result<R> boost::safe_numerics::checked_operation::minus_impl_detail::minus(const R t,std::false_type)
```

AST · строки 331–343

```
335 Возвращает t > 0 ? F::template invoke<safe_numerics_error::negative_overflow_error>( "minus unsigned would be negative" ) : // t == 0 checked_result<R>(0)
```

<a id="sym-1743637"></a>

## boost::safe_numerics::checked_operation::minus_impl_detail::minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 346 · function

```
checked_result<R> boost::safe_numerics::checked_operation::minus_impl_detail::minus(const R t,std::true_type)
```

AST · строки 346–357

```
350 Возвращает t == std::numeric_limits<R>::min() ? F::template invoke<safe_numerics_error::positive_overflow_error>( "subtraction result overflows result type" ) : checked_result<R>(-t)
```

<a id="sym-1743638"></a>

## boost::safe_numerics::checked_operation::minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 361 · function

```
checked_result<R> boost::safe_numerics::checked_operation::minus(const R & t)
```

AST · строки 361–363

```
362 Возвращает minus_impl_detail::minus(t, std::is_signed<R>())
```

<a id="sym-1743639"></a>

## boost::safe_numerics::checked_operation::multiply_impl_detail::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 371 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply_impl_detail::multiply(const R t,const R u,std::false_type,std::false_type)
```

AST · строки 371–391

```
381 Операция — using i_type = std::uintmax_t;
382 Возвращает static_cast<i_type>(t) * static_cast<i_type>(u) > std::numeric_limits<R>::max() ? F::template invoke<safe_numerics_error::positive_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u)
```

<a id="sym-1743640"></a>

## boost::safe_numerics::checked_operation::multiply_impl_detail::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 392 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply_impl_detail::multiply(const R t,const R u,std::false_type,std::true_type)
```

AST · строки 392–408

```
400 Возвращает u > 0 && t > std::numeric_limits<R>::max() / u ? F::template invoke<safe_numerics_error::positive_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u)
```

<a id="sym-1743641"></a>

## boost::safe_numerics::checked_operation::multiply_impl_detail::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 411 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply_impl_detail::multiply(const R t,const R u,std::true_type,std::false_type)
```

AST · строки 411–441

```
421 Операция — using i_type = std::intmax_t;
422 Возвращает ( static_cast<i_type>(t) * static_cast<i_type>(u) > static_cast<i_type>(std::numeric_limits<R>::max()) ) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "multiplication overflow" ) : ( static_cast<i_type>(t) * static_cast<i_type>(u) < static_cast<i_type>(std::numeric_limits<R>::min()) ) ? F::template invoke<safe_numerics_error::negative_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u)
```

<a id="sym-1743642"></a>

## boost::safe_numerics::checked_operation::multiply_impl_detail::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 442 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply_impl_detail::multiply(const R t,const R u,std::true_type,std::true_type)
```

AST · строки 442–479

```
448 Возвращает t > 0 ? u > 0 ? t > std::numeric_limits<R>::max() / u ? F::template invoke<safe_numerics_error::positive_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u) : // u <= 0 u < std::numeric_limits<R>::min() / t ? F::template invoke<safe_numerics_error::negative_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u) : // t <= 0 u > 0 ? t < std::numeric_limits<R>::min() / u ? F::template invoke<safe_numerics_error::negative_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u) : // u <= 0 t != 0 && u < std::numeric_limits<R>::max() / t ? F::template invoke<safe_numerics_error::positive_overflow_error>( "multiplication overflow" ) : checked_result<R>(t * u)
```

<a id="sym-1743643"></a>

## boost::safe_numerics::checked_operation::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 482 · function

```
checked_result<R> boost::safe_numerics::checked_operation::multiply(const R & t,const R & u)
```

AST · строки 482–492

```
483 Возвращает multiply_impl_detail::multiply( t, u, std::is_signed<R>(), std::integral_constant< bool, (sizeof(R) > sizeof(std::uintmax_t) / 2) >() )
```

<a id="sym-1743644"></a>

## boost::safe_numerics::checked_operation::divide_impl_detail::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 498 · function

```
checked_result<R> boost::safe_numerics::checked_operation::divide_impl_detail::divide(const R & t,const R & u,std::false_type)
```

AST · строки 498–504

```
503 Возвращает t / u
```

<a id="sym-1743645"></a>

## boost::safe_numerics::checked_operation::divide_impl_detail::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 506 · function

```
checked_result<R> boost::safe_numerics::checked_operation::divide_impl_detail::divide(const R & t,const R & u,std::true_type)
```

AST · строки 506–519

```
511 Возвращает (u == -1 && t == std::numeric_limits<R>::min()) ? F::template invoke<safe_numerics_error::positive_overflow_error>( "result cannot be represented" ) : checked_result<R>(t / u)
```

<a id="sym-1743646"></a>

## boost::safe_numerics::checked_operation::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 523 · function

```
checked_result<R> boost::safe_numerics::checked_operation::divide(const R & t,const R & u)
```

AST · строки 523–530

```
524 Если (u == 0)
525   Возвращает F::template invoke<safe_numerics_error::domain_error>( "divide by zero" )
529 Возвращает divide_impl_detail::divide(t, u, std::is_signed<R>())
```

<a id="sym-1743647"></a>

## boost::safe_numerics::checked_operation::modulus_impl_detail::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 536 · function

```
checked_result<R> boost::safe_numerics::checked_operation::modulus_impl_detail::modulus(const R & t,const R & u,std::false_type)
```

AST · строки 536–542

```
541 Возвращает t % u
```

<a id="sym-1743648"></a>

## boost::safe_numerics::checked_operation::modulus_impl_detail::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 544 · function

```
checked_result<R> boost::safe_numerics::checked_operation::modulus_impl_detail::modulus(const R & t,const R & u,std::true_type)
```

AST · строки 544–555

```
549 Если (u >= 0)
550   Возвращает t % u
551 Объявляет — checked_result<R> ux = checked::minus(u);
552 Если (ux.exception())
553   Возвращает t
554 Возвращает t % static_cast<R>(ux)
```

<a id="sym-1743649"></a>

## boost::safe_numerics::checked_operation::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 558 · function

```
checked_result<R> boost::safe_numerics::checked_operation::modulus(const R & t,const R & u)
```

AST с фрагментами · строки 558–572

```
559 Если (0 == u)
560   Возвращает F::template invoke<safe_numerics_error::domain_error>( "denominator is zero" )
571 Возвращает modulus_impl_detail::modulus(t, u, typename std::is_signed<R>::type())
```

<a id="sym-1743650"></a>

## boost::safe_numerics::checked_operation::left_shift_integer_detail::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 607 · function

```
checked_result<R> boost::safe_numerics::checked_operation::left_shift_integer_detail::left_shift(const R & t,const R & u,std::false_type)
```

AST · строки 607–630

```
618 Если ( safe_compare::greater_than( u, std::numeric_limits<R>::digits - utility::significant_bits(t) ) )
625   Возвращает F::template invoke<safe_numerics_error::shift_too_large>( "shifting left more bits than available is undefined behavior" )
629 Возвращает t << u
```

<a id="sym-1743651"></a>

## boost::safe_numerics::checked_operation::left_shift_integer_detail::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 632 · function

```
checked_result<R> boost::safe_numerics::checked_operation::left_shift_integer_detail::left_shift(const R & t,const R & u,std::true_type)
```

AST · строки 632–664

```
638 Если (t >= 0)
645   Если ( safe_compare::greater_than( u, std::numeric_limits<R>::digits - utility::significant_bits(t) ) )
652     Возвращает F::template invoke<safe_numerics_error::shift_too_large>( "shifting left more bits than available" )
656   Иначе
657     Возвращает t << u
661 Возвращает F::template invoke<safe_numerics_error::negative_shift>( "shifting a negative value" )
```

<a id="sym-1743652"></a>

## boost::safe_numerics::checked_operation::left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 668 · function

```
checked_result<R> boost::safe_numerics::checked_operation::left_shift(const R & t,const R & u)
```

AST · строки 668–691

```
676 Если (u == 0)
677   Возвращает t
679 Если (u < 0)
680   Возвращает F::template invoke<safe_numerics_error::negative_shift>( "shifting negative amount" )
684 Если (u > std::numeric_limits<R>::digits)
686   Возвращает F::template invoke<safe_numerics_error::shift_too_large>( "shifting more bits than available" )
690 Возвращает left_shift_integer_detail::left_shift(t, u, std::is_signed<R>())
```

<a id="sym-1743653"></a>

## boost::safe_numerics::checked_operation::right_shift_integer_detail::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 702 · function

```
checked_result<R> boost::safe_numerics::checked_operation::right_shift_integer_detail::right_shift(const R & t,const R & u,std::false_type)
```

AST · строки 702–710

```
709 Возвращает t >> u
```

<a id="sym-1743654"></a>

## boost::safe_numerics::checked_operation::right_shift_integer_detail::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 712 · function

```
checked_result<R> boost::safe_numerics::checked_operation::right_shift_integer_detail::right_shift(const R & t,const R & u,std::true_type)
```

AST · строки 712–727

```
717 Если (t < 0)
720   Возвращает F::template invoke<safe_numerics_error::negative_value_shift>( "shifting a negative value" )
726 Возвращает t >> u
```

<a id="sym-1743655"></a>

## boost::safe_numerics::checked_operation::right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 730 · function

```
checked_result<R> boost::safe_numerics::checked_operation::right_shift(const R & t,const R & u)
```

AST · строки 730–750

```
738 Если (u < 0)
739   Возвращает F::template invoke<safe_numerics_error::negative_shift>( "shifting negative amount" )
743 Если (u > std::numeric_limits<R>::digits)
745   Возвращает F::template invoke<safe_numerics_error::shift_too_large>( "shifting more bits than available" )
749 Возвращает right_shift_integer_detail::right_shift(t, u ,std::is_signed<R>())
```

<a id="sym-1743656"></a>

## boost::safe_numerics::checked_operation::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 759 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_or(const R & t,const R & u)
```

AST · строки 759–770

```
760 Объявляет — using namespace boost::safe_numerics::utility;
761 Объявляет — const unsigned int result_size = std::max(significant_bits(t), significant_bits(u));
764 Если (result_size > bits_type<R>::value)
765   Возвращает F::template invoke<safe_numerics_error::positive_overflow_error>( "result type too small to hold bitwise or" )
769 Возвращает t | u
```

<a id="sym-1743657"></a>

## boost::safe_numerics::checked_operation::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 772 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_xor(const R & t,const R & u)
```

AST · строки 772–783

```
773 Объявляет — using namespace boost::safe_numerics::utility;
774 Объявляет — const unsigned int result_size = std::max(significant_bits(t), significant_bits(u));
777 Если (result_size > bits_type<R>::value)
778   Возвращает F::template invoke<safe_numerics_error::positive_overflow_error>( "result type too small to hold bitwise or" )
782 Возвращает t ^ u
```

<a id="sym-1743658"></a>

## boost::safe_numerics::checked_operation::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 785 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_and(const R & t,const R & u)
```

AST · строки 785–796

```
786 Объявляет — using namespace boost::safe_numerics::utility;
787 Объявляет — const unsigned int result_size = std::min(significant_bits(t), significant_bits(u));
790 Если (result_size > bits_type<R>::value)
791   Возвращает F::template invoke<safe_numerics_error::positive_overflow_error>( "result type too small to hold bitwise and" )
795 Возвращает t & u
```

<a id="sym-1743659"></a>

## boost::safe_numerics::checked_operation::bitwise_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_integer.hpp, строка 798 · function

```
checked_result<R> boost::safe_numerics::checked_operation::bitwise_not(const R & t)
```

AST · строки 798–807

```
799 Объявляет — using namespace boost::safe_numerics::utility;
801 Если (significant_bits(t) > bits_type<R>::value)
802   Возвращает F::template invoke<safe_numerics_error::positive_overflow_error>( "result type too small to hold bitwise inverse" )
806 Возвращает ~t
```

<a id="sym-1743660"></a>

## boost::safe_numerics::checked_result::contents::contents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 26 · function

```
boost::safe_numerics::checked_result::contents::contents(const R & r)
```

AST · строки 26–26

```
26 Инициализирует — : m_r(r)
26 Пустое тело функции.
```

<a id="sym-1743661"></a>

## boost::safe_numerics::checked_result::contents::contents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 27 · function

```
boost::safe_numerics::checked_result::contents::contents(char const * msg)
```

AST · строки 27–27

```
27 Инициализирует — : m_msg(msg)
27 Пустое тело функции.
```

<a id="sym-1743662"></a>

## boost::safe_numerics::checked_result::contents::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 28 · function

```
boost::safe_numerics::checked_result::contents::operator R()
```

Границы Ctags · строки 28–30

```
29 Возвращает m_r
```

<a id="sym-1743663"></a>

## boost::safe_numerics::checked_result::contents::operator char const*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 31 · function

```
boost::safe_numerics::checked_result::contents::operator char const*()
```

Границы Ctags · строки 31–33

```
32 Возвращает m_msg
```

<a id="sym-1743664"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 38 · prototype

```
boost::safe_numerics::checked_result::checked_result()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1743665"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 39 · prototype

```
boost::safe_numerics::checked_result::checked_result(const checked_result & r)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743666"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 40 · prototype

```
boost::safe_numerics::checked_result::checked_result(checked_result && r)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743667"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 42 · function

```
boost::safe_numerics::checked_result::checked_result(const R & r)
```

AST · строки 42–45

```
42 Инициализирует — : m_e(safe_numerics_error::success), m_contents{r}
45 Пустое тело функции.
```

<a id="sym-1743668"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 47 · function

```
boost::safe_numerics::checked_result::checked_result(const safe_numerics_error & e,const char * msg="")
```

AST · строки 47–55

```
50 Инициализирует — : m_e(e), m_contents{msg}
54 Вызывает assert(m_e != safe_numerics_error::success)
```

<a id="sym-1743669"></a>

## boost::safe_numerics::checked_result::checked_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 59 · function

```
boost::safe_numerics::checked_result::checked_result(const checked_result<T> & t)
```

AST · строки 59–70

```
59 Инициализирует — : m_e(t.m_e)
62 Операция — static_assert( std::is_convertible<T, R>::value, "T must be convertible to R" );
66 Если (safe_numerics_error::success == t.m_e)
67   Записывает в m_contents.m_r значение t.m_r
68 Иначе
69   Записывает в m_contents.m_msg значение t.m_msg
```

<a id="sym-1743670"></a>

## boost::safe_numerics::checked_result::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 72 · function

```
bool boost::safe_numerics::checked_result::exception() const
```

Результат определяет оператор != для левого операнда m_e и правого операнда safe_numerics_error::success.

AST · строки 72–74

```
73 Возвращает m_e != safe_numerics_error::success
```

<a id="sym-1743671"></a>

## boost::safe_numerics::checked_result::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 77 · function

```
boost::safe_numerics::checked_result::operator R() const
```

Границы Ctags · строки 77–81

```
80 Возвращает m_contents.m_r
```

<a id="sym-1743672"></a>

## boost::safe_numerics::checked_result::operator safe_numerics_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 83 · function

```
boost::safe_numerics::checked_result::operator safe_numerics_error() const
```

Границы Ctags · строки 83–87

```
86 Возвращает m_e
```

<a id="sym-1743673"></a>

## boost::safe_numerics::checked_result::operator const char*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 88 · function

```
boost::safe_numerics::checked_result::operator const char*() const
```

Границы Ctags · строки 88–91

```
89 Вызывает assert(exception())
90 Возвращает m_contents.m_msg
```

<a id="sym-1743674"></a>

## boost::safe_numerics::checked_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 94 · prototype

```
checked_result & boost::safe_numerics::checked_result::operator =(const checked_result &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1743675"></a>

## boost::safe_numerics::make_checked_result::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result.hpp, строка 101 · function

```
checked_result<R> boost::safe_numerics::make_checked_result::invoke(char const * const & m)
```

AST · строки 101–105

```
104 Возвращает checked_result<R>(E, m)
```

<a id="sym-1743676"></a>

## boost::safe_numerics::display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 37 · function

```
void boost::safe_numerics::display(const boost::safe_numerics::checked_result<T> & c)
```

AST · строки 37–62

```
38 Выбор ветви — switch(c.m_e)
39   Ветка safe_numerics_error::success
40     Вызывает std::terminate()
41   Ветка safe_numerics_error::positive_overflow_error
42     Вызывает std::terminate()
43   Ветка safe_numerics_error::negative_overflow_error
44     Вызывает std::terminate()
45   Ветка safe_numerics_error::domain_error
46     Вызывает std::terminate()
47   Ветка safe_numerics_error::range_error
48     Вызывает std::terminate()
49   Ветка safe_numerics_error::precision_overflow_error
50     Вызывает std::terminate()
51   Ветка safe_numerics_error::underflow_error
52     Вызывает std::terminate()
53   Ветка safe_numerics_error::negative_value_shift
54     Вызывает std::terminate()
55   Ветка safe_numerics_error::negative_shift
56     Вызывает std::terminate()
57   Ветка safe_numerics_error::shift_too_large
58     Вызывает std::terminate()
59   Ветка safe_numerics_error::uninitialized_value
60     Вызывает std::terminate()
```

<a id="sym-1743677"></a>

## boost::safe_numerics::sum_value_type::to_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 77 · function

```
flag boost::safe_numerics::sum_value_type::to_flag(const checked_result<T> & t) const
```

AST · строки 77–90

```
78 Выбор ветви — switch(static_cast<safe_numerics_error>(t))
79   Ветка safe_numerics_error::success
80     Возвращает known_value
81   Ветка safe_numerics_error::negative_overflow_error
83     Возвращает less_than_min
84   Ветка safe_numerics_error::positive_overflow_error
86     Возвращает greater_than_max
87   Ветка default
88     Возвращает indeterminate
```

<a id="sym-1743678"></a>

## boost::safe_numerics::sum_value_type::sum_value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 92 · function

```
boost::safe_numerics::sum_value_type::sum_value_type(const checked_result<T> & t)
```

AST · строки 92–94

```
92 Инициализирует — : m_flag(to_flag(t))
94 Пустое тело функции.
```

<a id="sym-1743679"></a>

## boost::safe_numerics::sum_value_type::operator std::uint8_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 95 · function

```
boost::safe_numerics::sum_value_type::operator std::uint8_t() const
```

Границы Ctags · строки 95–97

```
96 Возвращает static_cast<std::uint8_t>(m_flag)
```

<a id="sym-1743680"></a>

## boost::safe_numerics::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 106 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator +(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 106–159

```
110 Операция — using value_type = sum_value_type;
111 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
117 Объявляет — const enum safe_numerics_error result[order * order] = { // t == known_value //{ // u == ... safe_numerics_error::success, // known_value, safe_numerics_error::negative_overflow_error, // less_than_min, safe_numerics_error::positive_overflow_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == less_than_min, //{ // u == ... safe_numerics_error::negative_overflow_error, // known_value, safe_numerics_error::negative_overflow_error, // less_than_min, safe_numerics_error::range_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_max, //{ // u == ... safe_numerics_error::positive_overflow_error, // known_value, safe_numerics_error::range_error, // less_than_min, safe_numerics_error::positive_overflow_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == indeterminate, //{ // u == ... safe_numerics_error::range_error, // known_value, safe_numerics_error::range_error, // less_than_min, safe_numerics_error::range_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, };
152 Объявляет — const value_type tx(t);
153 Объявляет — const value_type ux(u);
155 Объявляет — const safe_numerics_error e = result[tx * order + ux];
156 Если (safe_numerics_error::success == e)
157   Возвращает checked::add<T>(t, u)
158 Возвращает checked_result<T>(e, "addition result")
```

<a id="sym-1743681"></a>

## boost::safe_numerics::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 167 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator +(const checked_result<T> & t)
```

AST · строки 167–171

```
170 Возвращает t
```

<a id="sym-1743682"></a>

## boost::safe_numerics::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 179 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator -(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 179–228

```
183 Операция — using value_type = sum_value_type;
184 Объявляет — constexpr const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
186 Объявляет — constexpr const enum safe_numerics_error result[order * order] = { // t == known_value //{ // u == ... safe_numerics_error::success, // known_value, safe_numerics_error::positive_overflow_error, // less_than_min, safe_numerics_error::negative_overflow_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == less_than_min, //{ // u == ... safe_numerics_error::negative_overflow_error, // known_value, safe_numerics_error::range_error, // less_than_min, safe_numerics_error::negative_overflow_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_max, //{ // u == ... safe_numerics_error::positive_overflow_error, // known_value, safe_numerics_error::positive_overflow_error, // less_than_min, safe_numerics_error::range_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, // t == indeterminate, //{ // u == ... safe_numerics_error::range_error, // known_value, safe_numerics_error::range_error, // less_than_min, safe_numerics_error::range_error, // greater_than_max, safe_numerics_error::range_error, // indeterminate, //}, };
221 Объявляет — const value_type tx(t);
222 Объявляет — const value_type ux(u);
224 Объявляет — const safe_numerics_error e = result[tx * order + ux];
225 Если (safe_numerics_error::success == e)
226   Возвращает checked::subtract<T>(t, u)
227 Возвращает checked_result<T>(e, "subtraction result")
```

<a id="sym-1743683"></a>

## boost::safe_numerics::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 236 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator -(const checked_result<T> & t)
```

AST · строки 236–241

```
240 Возвращает checked_result<T>(0) - t
```

<a id="sym-1743684"></a>

## boost::safe_numerics::product_value_type::to_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 260 · function

```
flag boost::safe_numerics::product_value_type::to_flag(const checked_result<T> & t) const
```

AST · строки 260–277

```
261 Выбор ветви — switch(static_cast<safe_numerics_error>(t))
262   Ветка safe_numerics_error::success
263     Возвращает (t < checked_result<T>(0)) ? less_than_zero : (t > checked_result<T>(0)) ? greater_than_zero : zero
268   Ветка safe_numerics_error::negative_overflow_error
270     Возвращает less_than_min
271   Ветка safe_numerics_error::positive_overflow_error
273     Возвращает greater_than_max
274   Ветка default
275     Возвращает indeterminate
```

<a id="sym-1743685"></a>

## boost::safe_numerics::product_value_type::product_value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 279 · function

```
boost::safe_numerics::product_value_type::product_value_type(const checked_result<T> & t)
```

AST · строки 279–281

```
279 Инициализирует — : m_flag(to_flag(t))
281 Пустое тело функции.
```

<a id="sym-1743686"></a>

## boost::safe_numerics::product_value_type::operator std::uint8_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 282 · function

```
boost::safe_numerics::product_value_type::operator std::uint8_t() const
```

Границы Ctags · строки 282–284

```
283 Возвращает static_cast<std::uint8_t>(m_flag)
```

<a id="sym-1743687"></a>

## boost::safe_numerics::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 293 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator *(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 293–380

```
297 Операция — using value_type = product_value_type;
298 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
300 Объявляет — constexpr const enum value_type::flag result[order * order] = { // t == less_than_min //{ // u == ... value_type::greater_than_max, // less_than_min, value_type::greater_than_max, // less_than_zero, value_type::zero, // zero, value_type::less_than_min, // greater_than_zero, value_type::less_than_min, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == less_than_zero, //{ // u == ... value_type::greater_than_max, // less_than_min, value_type::greater_than_zero, // less_than_zero, value_type::zero, // zero, value_type::less_than_zero, // greater_than_zero, value_type::less_than_min, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == zero, //{ // u == ... value_type::zero, // less_than_min, value_type::zero, // less_than_zero, value_type::zero, // zero, value_type::zero, // greater_than_zero, value_type::zero, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_zero, //{ // u == ... value_type::less_than_min, // less_than_min, value_type::less_than_zero, // less_than_zero, value_type::zero, // zero, value_type::greater_than_zero, // greater_than_zero, value_type::greater_than_max, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_max //{ value_type::less_than_min, // less_than_min, value_type::less_than_min, // less_than_zero, value_type::zero, // zero, value_type::greater_than_max, // greater_than_zero, value_type::greater_than_max, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == indeterminate //{ value_type::indeterminate, // less_than_min, value_type::indeterminate, // less_than_zero, value_type::indeterminate, // zero, value_type::indeterminate, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //} };
361 Объявляет — const value_type tx(t);
362 Объявляет — const value_type ux(u);
364 Выбор ветви — switch(result[tx * order + ux])
365   Ветка value_type::less_than_min
366     Возвращает safe_numerics_error::negative_overflow_error
367   Ветка value_type::zero
368     Возвращает T(0)
369   Ветка value_type::greater_than_max
370     Возвращает safe_numerics_error::positive_overflow_error
371   Ветка value_type::less_than_zero
372   Ветка value_type::greater_than_zero
373     Возвращает checked::multiply<T>(t, u)
374   Ветка value_type::indeterminate
375     Возвращает safe_numerics_error::range_error
376   Ветка default
377     Вызывает assert(false)
379 Возвращает checked_result<T>(0)
```

<a id="sym-1743688"></a>

## boost::safe_numerics::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 388 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator /(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 388–475

```
392 Операция — using value_type = product_value_type;
393 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
395 Объявляет — constexpr const enum value_type::flag result[order * order] = { // t == less_than_min //{ // u == ... value_type::indeterminate, // less_than_min, value_type::greater_than_max, // less_than_zero, value_type::less_than_min, // zero, value_type::less_than_min, // greater_than_zero, value_type::less_than_min, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == less_than_zero, //{ // u == ... value_type::zero, // less_than_min, value_type::greater_than_zero, // less_than_zero, value_type::less_than_min, // zero, value_type::less_than_zero, // greater_than_zero, value_type::zero, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == zero, //{ // u == ... value_type::zero, // less_than_min, value_type::zero, // less_than_zero, value_type::indeterminate, // zero, value_type::zero, // greater_than_zero, value_type::zero, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_zero, //{ // u == ... value_type::zero, // less_than_min, value_type::less_than_zero, // less_than_zero, value_type::greater_than_max, // zero, value_type::greater_than_zero, // greater_than_zero, value_type::zero, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_max //{ value_type::less_than_min, // less_than_min, value_type::less_than_min, // less_than_zero, value_type::greater_than_max, // zero, value_type::greater_than_max, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == indeterminate //{ value_type::indeterminate, // less_than_min, value_type::indeterminate, // less_than_zero, value_type::indeterminate, // zero, value_type::indeterminate, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //} };
456 Объявляет — const value_type tx(t);
457 Объявляет — const value_type ux(u);
459 Выбор ветви — switch(result[tx * order + ux])
460   Ветка value_type::less_than_min
461     Возвращает safe_numerics_error::negative_overflow_error
462   Ветка value_type::zero
463     Возвращает 0
464   Ветка value_type::greater_than_max
465     Возвращает safe_numerics_error::positive_overflow_error
466   Ветка value_type::less_than_zero
467   Ветка value_type::greater_than_zero
468     Возвращает checked::divide<T>(t, u)
469   Ветка value_type::indeterminate
470     Возвращает safe_numerics_error::range_error
471   Ветка default
472     Вызывает assert(false)
474 Возвращает checked_result<T>(0)
```

<a id="sym-1743689"></a>

## boost::safe_numerics::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 483 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator %(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 483–575

```
487 Операция — using value_type = product_value_type;
488 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
490 Объявляет — constexpr const enum value_type::flag result[order * order] = { // t == less_than_min //{ // u == ... value_type::indeterminate, // less_than_min, value_type::z_value, // less_than_zero, value_type::indeterminate, // zero, value_type::z_value, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == less_than_zero, //{ // u == ... value_type::t_value, // less_than_min, value_type::greater_than_zero, // less_than_zero, value_type::indeterminate, // zero, value_type::less_than_zero, // greater_than_zero, value_type::t_value, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == zero, //{ // u == ... value_type::zero, // less_than_min, value_type::zero, // less_than_zero, value_type::indeterminate, // zero, value_type::zero, // greater_than_zero, value_type::zero, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_zero, //{ // u == ... value_type::t_value, // less_than_min, value_type::less_than_zero, // less_than_zero, value_type::indeterminate, // zero, value_type::greater_than_zero, // greater_than_zero, value_type::t_value, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == greater_than_max //{ value_type::indeterminate, // less_than_min, value_type::u_value, // less_than_zero, value_type::indeterminate, // zero, value_type::u_value, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //}, // t == indeterminate //{ value_type::indeterminate, // less_than_min, value_type::indeterminate, // less_than_zero, value_type::indeterminate, // zero, value_type::indeterminate, // greater_than_zero, value_type::indeterminate, // greater than max, value_type::indeterminate, // indeterminate, //} };
551 Объявляет — const value_type tx(t);
552 Объявляет — const value_type ux(u);
554 Выбор ветви — switch(result[tx * order + ux])
555   Ветка value_type::zero
556     Возвращает 0
557   Ветка value_type::less_than_zero
558   Ветка value_type::greater_than_zero
559     Возвращает checked::modulus<T>(t, u)
560   Ветка value_type::indeterminate
561     Возвращает safe_numerics_error::range_error
562   Ветка value_type::t_value
563     Возвращает t
564   Ветка value_type::u_value
565     Возвращает checked::subtract<T>(u, 1)
566   Ветка value_type::z_value
567     Возвращает checked::subtract<T>(1, u)
568   Ветка value_type::greater_than_max
569   Ветка value_type::less_than_min
570   Ветка default
571     Вызывает assert(false)
574 Возвращает checked_result<T>(0)
```

<a id="sym-1743690"></a>

## boost::safe_numerics::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 580 · function

```
boost::logic::tribool boost::safe_numerics::operator <(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 580–654

```
584 Операция — using value_type = sum_value_type;
585 Объявляет — constexpr const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
597 Операция — enum class result_type : std::uint8_t { runtime, false_value, true_value, indeterminate, }
603 Объявляет — constexpr const result_type resultx[order * order]{ // t == known_value //{ // u == ... result_type::runtime, // known_value, result_type::false_value, // less_than_min, result_type::true_value, // greater_than_max, result_type::indeterminate, // indeterminate, //}, // t == less_than_min //{ // u == ... result_type::true_value, // known_value, result_type::indeterminate, // less_than_min, see above argument result_type::true_value, // greater_than_max, result_type::indeterminate, // indeterminate, //}, // t == greater_than_max //{ // u == ... result_type::false_value, // known_value, result_type::false_value, // less_than_min, result_type::indeterminate, // greater_than_max, see above argument result_type::indeterminate, // indeterminate, //}, // t == indeterminate //{ // u == ... result_type::indeterminate, // known_value, result_type::indeterminate, // less_than_min, result_type::indeterminate, // greater_than_max, result_type::indeterminate, // indeterminate, //}, };
638 Объявляет — const value_type tx(t);
639 Объявляет — const value_type ux(u);
641 Выбор ветви — switch(resultx[tx * order + ux])
642   Ветка result_type::runtime
643     Возвращает static_cast<const T &>(t) < static_cast<const T &>(u)
644   Ветка result_type::false_value
645     Возвращает false
646   Ветка result_type::true_value
647     Возвращает true
648   Ветка result_type::indeterminate
649     Возвращает boost::logic::indeterminate
650   Ветка default
651     Вызывает assert(false)
653 Возвращает true
```

<a id="sym-1743691"></a>

## boost::safe_numerics::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 658 · function

```
boost::logic::tribool boost::safe_numerics::operator >=(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 658–663

```
662 Возвращает !(t < u)
```

<a id="sym-1743692"></a>

## boost::safe_numerics::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 667 · function

```
boost::logic::tribool boost::safe_numerics::operator >(const checked_result<T> & t,const checked_result<T> & u)
```

Результат определяет оператор < для левого операнда u и правого операнда t.

AST · строки 667–672

```
671 Возвращает u < t
```

<a id="sym-1743693"></a>

## boost::safe_numerics::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 676 · function

```
boost::logic::tribool boost::safe_numerics::operator <=(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 676–681

```
680 Возвращает !(u < t)
```

<a id="sym-1743694"></a>

## boost::safe_numerics::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 685 · function

```
boost::logic::tribool boost::safe_numerics::operator ==(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 685–751

```
689 Операция — using value_type = sum_value_type;
690 Объявляет — constexpr const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
692 Операция — enum class result_type : std::uint8_t { runtime, false_value, true_value, indeterminate, }
699 Объявляет — constexpr const result_type result[order * order]{ // t == known_value //{ // u == ... result_type::runtime, // known_value, result_type::false_value, // less_than_min, result_type::false_value, // greater_than_max, result_type::indeterminate, // indeterminate, //}, // t == less_than_min //{ // u == ... result_type::false_value, // known_value, result_type::indeterminate, // less_than_min, result_type::false_value, // greater_than_max, result_type::indeterminate, // indeterminate, //}, // t == greater_than_max //{ // u == ... result_type::false_value, // known_value, result_type::false_value, // less_than_min, result_type::indeterminate, // greater_than_max, result_type::indeterminate, // indeterminate, //}, // t == indeterminate //{ // u == ... result_type::indeterminate, // known_value, result_type::indeterminate, // less_than_min, result_type::indeterminate, // greater_than_max, result_type::indeterminate, // indeterminate, //}, };
734 Объявляет — const value_type tx(t);
735 Объявляет — const value_type ux(u);
737 Выбор ветви — switch(result[tx * order + ux])
738   Ветка result_type::runtime
739     Возвращает static_cast<const T &>(t) == static_cast<const T &>(u)
740   Ветка result_type::false_value
741     Возвращает false
742   Ветка result_type::true_value
743     Возвращает true
744   Ветка result_type::indeterminate
745     Возвращает boost::logic::indeterminate
746   Ветка default
747     Вызывает assert(false)
750 Возвращает false
```

<a id="sym-1743695"></a>

## boost::safe_numerics::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 755 · function

```
boost::logic::tribool boost::safe_numerics::operator !=(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 755–760

```
759 Возвращает ! (t == u)
```

<a id="sym-1743696"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 767 · prototype

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator >>(const checked_result<T> & t,const checked_result<T> & u)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743699)

<a id="sym-1743697"></a>

## boost::safe_numerics::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 777 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator ~(const checked_result<T> & t)
```

AST · строки 777–782

```
781 Возвращает ~t.m_r
```

<a id="sym-1743698"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 789 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator <<(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 789–925

```
793 Операция — using value_type = product_value_type;
794 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
796 Объявляет — constexpr const std::uint8_t result[order * order] = { // t == less_than_min //{ // u == ... 1, // -1, // less_than_min, 2, // safe_numerics_error::negative_overflow_error, // less_than_zero, 2, // safe_numerics_error::negative_overflow_error, // zero, 2, // safe_numerics_error::negative_overflow_error, // greater_than_zero, 2, // safe_numerics_error::negative_overflow_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == less_than_zero, //{ // u == ... 3, // -1, // less_than_min, 4, // - (-t >> -u), // less_than_zero, 5, // safe_numerics_error::negative_overflow_error, // zero, 6, // - (-t << u), // greater_than_zero, 2, // safe_numerics_error::negative_overflow_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == zero, //{ // u == ... 3, // 0 // less_than_min, 3, // 0 // less_than_zero, 3, // 0, // zero, 3, // 0, // greater_than_zero, 3, // 0, // greater than max, 3, // safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_zero, //{ // u == ... 3, // 0, // less_than_min, 7, // t << -u, // less_than_zero, 5, // t, // zero, 8, // t << u // greater_than_zero, 9, // safe_numerics_error::positive_overflow_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_max //{ // u == ... 1, // safe_numerics_error::range_error, // less_than_min, 9, // safe_numerics_error::positive_overflow_error), // less_than_zero, 9, // safe_numerics_error::positive_overflow_error, // zero, 9, // safe_numerics_error::positive_overflow_error), // greater_than_zero, 9, // safe_numerics_error::positive_overflow_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == indeterminate //{ 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, //} };
858 Объявляет — const value_type tx(t);
859 Объявляет — const value_type ux(u);
860 Вызывает assert(tx * order + ux < order * order)
866 Объявляет — const unsigned int i = result[tx * order + ux];
867 Вызывает assert(i <= 9)
868 Если (1 == i)
869   Возвращает safe_numerics_error::range_error
871 Иначе
872   Если (2 == i)
873     Возвращает safe_numerics_error::negative_overflow_error
875   Иначе
876     Если (3 == i)
877       Возвращает checked_result<T>(0)
884     Иначе
885       Если (4 == i)
886         Вызывает assert(static_cast<bool>(t < checked_result<T>(0)))
887         Вызывает assert(static_cast<bool>(u < checked_result<T>(0)))
888         Возвращает t >> -u
890       Иначе
891         Если (5 == i)
892           Возвращает t
894         Иначе
895           Если (6 == i)
896             Вызывает assert(static_cast<bool>(t < checked_result<T>(0)))
897             Вызывает assert(static_cast<bool>(u > checked_result<T>(0)))
898             Объявляет — const checked_result<T> temp_t = t * checked_result<T>(2);
899             Объявляет — const checked_result<T> temp_u = u - checked_result<T>(1);
900             Возвращает - (-temp_t << temp_u)
902           Иначе
903             Если (7 == i)
904               Вызывает assert(static_cast<bool>(t > checked_result<T>(0)))
905               Вызывает assert(static_cast<bool>(u < checked_result<T>(0)))
906               Возвращает t >> -u
908             Иначе
909               Если (8 == i)
910                 Вызывает assert(static_cast<bool>(t > checked_result<T>(0)))
911                 Вызывает assert(static_cast<bool>(u > checked_result<T>(0)))
912                 Объявляет — checked_result<T> r = checked::left_shift<T>(t, u);
913                 Возвращает (r.m_e == safe_numerics_error::shift_too_large) ? checked_result<T>(safe_numerics_error::positive_overflow_error) : r
917               Иначе
918                 Если (9 == i)
919                   Возвращает safe_numerics_error::positive_overflow_error
921                 Иначе
922                   Вызывает assert(false)
923 Операция — ;
924 Возвращает checked_result<T>(0)
```

<a id="sym-1743699"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 932 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator >>(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 932–1063

```
936 Операция — using value_type = product_value_type;
937 Объявляет — const std::uint8_t order = static_cast<std::uint8_t>(value_type::count);
939 Объявляет — const std::uint8_t result[order * order] = { // t == less_than_min //{ // u == ... 2, // safe_numerics_error::negative_overflow_error, // less_than_min, 2, // safe_numerics_error::negative_overflow_error, // less_than_zero, 2, // safe_numerics_error::negative_overflow_error, // zero, 2, // safe_numerics_error::negative_overflow_error, // greater_than_zero, 1, // safe_numerics_error::range_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == less_than_zero, //{ // u == ... 2, // safe_numerics_error::negative_overflow_error // less_than_min, 4, // - (-t << -u), // less_than_zero, 5, // safe_numerics_error::negative_overflow_error. // zero, 6, // - (-t >> u), // greater_than_zero, 3, // 0, ? or -1 // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == zero, //{ // u == ... 3, // 0 // less_than_min, 3, // 0 // less_than_zero, 3, // 0, // zero, 3, // 0, // greater_than_zero, 3, // 0, // greater than max, 3, // safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_zero, //{ // u == ... 9, // safe_numerics_error::positive_overflow_error // less_than_min, 7, // t << -u, // less_than_zero, 5, // t, // zero, 8, // t >> u // greater_than_zero, 3, // 0, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == greater_than_max //{ // u == ... 9, // safe_numerics_error::positive_overflow_error, // less_than_min, 9, // safe_numerics_error::positive_overflow_error, // less_than_zero, 9, // safe_numerics_error::positive_overflow_error, // zero, 9, // safe_numerics_error::positive_overflow_error, // greater_than_zero, 1, // safe_numerics_error::range_error, // greater than max, 1, // safe_numerics_error::range_error, // indeterminate, //}, // t == indeterminate //{ 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, 1, // safe_numerics_error::range_error, // indeterminate, //} };
1001 Объявляет — const value_type tx(t);
1002 Объявляет — const value_type ux(u);
1003 Вызывает assert(tx * order + ux < order * order)
1009 Объявляет — const unsigned int i = result[tx * order + ux];
1010 Вызывает assert(i <= 9)
1011 Если (1 == i)
1012   Возвращает safe_numerics_error::range_error
1014 Иначе
1015   Если (2 == i)
1016     Возвращает safe_numerics_error::negative_overflow_error
1018   Иначе
1019     Если (3 == i)
1020       Возвращает checked_result<T>(0)
1022     Иначе
1023       Если (4 == i)
1024         Вызывает assert(static_cast<bool>(t < checked_result<T>(0)))
1025         Вызывает assert(static_cast<bool>(u < checked_result<T>(0)))
1026         Возвращает t << -u
1028       Иначе
1029         Если (5 == i)
1030           Возвращает t
1032         Иначе
1033           Если (6 == i)
1034             Вызывает assert(static_cast<bool>(t < checked_result<T>(0)))
1035             Вызывает assert(static_cast<bool>(u > checked_result<T>(0)))
1036             Объявляет — const checked_result<T> temp_t = t / checked_result<T>(2);
1037             Объявляет — const checked_result<T> temp_u = u - checked_result<T>(1);
1038             Возвращает - (-temp_t >> temp_u)
1040           Иначе
1041             Если (7 == i)
1042               Вызывает assert(static_cast<bool>(t > checked_result<T>(0)))
1043               Вызывает assert(static_cast<bool>(u < checked_result<T>(0)))
1044               Возвращает t << -u
1046             Иначе
1047               Если (8 == i)
1048                 Вызывает assert(static_cast<bool>(t > checked_result<T>(0)))
1049                 Вызывает assert(static_cast<bool>(u > checked_result<T>(0)))
1050                 Объявляет — checked_result<T> r = checked::right_shift<T>(t, u);
1051                 Возвращает (r.m_e == safe_numerics_error::shift_too_large) ? checked_result<T>(0) : r
1055               Иначе
1056                 Если (9 == i)
1057                   Возвращает safe_numerics_error::positive_overflow_error
1059                 Иначе
1060                   Вызывает assert(false)
1061 Операция — ;
1062 Возвращает checked_result<T>(0)
```

<a id="sym-1743700"></a>

## boost::safe_numerics::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1070 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator |(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 1070–1081

```
1074 Возвращает t.exception() || u.exception() ? checked_result<T>(safe_numerics_error::range_error) : checked::bitwise_or<T>( static_cast<T>(t), static_cast<T>(u) )
```

<a id="sym-1743701"></a>

## boost::safe_numerics::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1087 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator ^(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 1087–1098

```
1091 Возвращает t.exception() || u.exception() ? checked_result<T>(safe_numerics_error::range_error) : checked::bitwise_xor<T>( static_cast<T>(t), static_cast<T>(u) )
```

<a id="sym-1743702"></a>

## boost::safe_numerics::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1105 · function

```
std::enable_if<std::is_integral<T>::value,checked_result<T>>::type  boost::safe_numerics::operator &(const checked_result<T> & t,const checked_result<T> & u)
```

AST · строки 1105–1116

```
1109 Возвращает t.exception() || u.exception() ? checked_result<T>(safe_numerics_error::range_error) : checked::bitwise_and<T>( static_cast<T>(t), static_cast<T>(u) )
```

<a id="sym-1743703"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1126 · function

```
std::basic_ostream<CharT,Traits> & std::operator <<(std::basic_ostream<CharT,Traits> & os,const boost::safe_numerics::checked_result<R> & r)
```

Границы Ctags · строки 1126–1137

```
1130 Объявляет — bool e = r.exception();
1131 Операция — os << e
1132 Если (!e)
1133   Операция — os << static_cast<R>(r)
1134 Иначе
1135   Операция — os << std::error_code(r.m_e).message() << ':' << static_cast<char const *>(r)
1136 Возвращает os
```

<a id="sym-1743704"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1140 · function

```
std::basic_ostream<CharT,Traits> & std::operator <<(std::basic_ostream<CharT,Traits> & os,const boost::safe_numerics::checked_result<signed char> & r)
```

Границы Ctags · строки 1140–1151

```
1144 Объявляет — bool e = r.exception();
1145 Операция — os << e
1146 Если (! e)
1147   Операция — os << static_cast<std::int16_t>(r)
1148 Иначе
1149   Операция — os << std::error_code(r.m_e).message() << ':' << static_cast<char const *>(r)
1150 Возвращает os
```

<a id="sym-1743705"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1154 · function

```
std::basic_istream<CharT,Traits> & std::operator >>(std::basic_istream<CharT,Traits> & is,boost::safe_numerics::checked_result<R> & r)
```

Границы Ctags · строки 1154–1165

```
1158 Объявляет — bool e;
1159 Операция — is >> e
1160 Если (!e)
1161   Операция — is >> static_cast<R>(r)
1162 Иначе
1163   Операция — is >> std::error_code(r.m_e).message() >> ':' >> static_cast<char const *>(r)
1164 Возвращает is
```

<a id="sym-1743706"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1168 · function

```
std::basic_istream<CharT,Traits> & std::operator >>(std::basic_istream<CharT,Traits> & is,boost::safe_numerics::checked_result<signed char> & r)
```

Границы Ctags · строки 1168–1182

```
1172 Объявляет — bool e;
1173 Операция — is >> e
1174 Если (!e)
1175   Объявляет — std::int16_t i;
1176   Операция — is >> i
1177   Записывает в r.m_contents.m_r значение static_cast<signed char>(i)
1179 Иначе
1180   Операция — is >> std::error_code(r.m_e).message() >> ':' >> static_cast<char const *>(r)
1181 Возвращает is
```

<a id="sym-1743707"></a>

## std::numeric_limits::min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1199 · function

```
this_type std::numeric_limits::min()
```

AST · строки 1199–1201

```
1200 Возвращает this_type(std::numeric_limits<R>::min())
```

<a id="sym-1743708"></a>

## std::numeric_limits::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/checked_result_operations.hpp, строка 1202 · function

```
this_type std::numeric_limits::max()
```

AST · строки 1202–1204

```
1203 Возвращает this_type(std::numeric_limits<R>::max())
```

<a id="sym-1743709"></a>

## boost::safe_numerics::SafeNumeric::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/concept/safe_numeric.hpp, строка 20 · function

```
boost::safe_numerics::SafeNumeric::BOOST_CONCEPT_USAGE(SafeNumeric<T>)
```

AST · строки 20–24

```
21 Операция — using t1 = get_exception_policy<T>;
22 Операция — using t2 = get_promotion_policy<T>;
23 Операция — using t3 = base_type<T>;
```

<a id="sym-1743710"></a>

## boost::safe_numerics::SafeNumeric::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/concept/safe_numeric.hpp, строка 26 · function

```
boost::safe_numerics::SafeNumeric::operator bool()
```

Границы Ctags · строки 26–28

```
27 Возвращает value
```

<a id="sym-1743711"></a>

## boost::safe_numerics::literal_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 48 · function

```
const char * boost::safe_numerics::literal_string(const safe_numerics_error & e)
```

AST · строки 48–64

```
49 Выбор ветви — switch(e)
50   Ветка safe_numerics_error::success
50     Возвращает "success"
51   Ветка safe_numerics_error::positive_overflow_error
51     Возвращает "positive_overflow_error"
52   Ветка safe_numerics_error::negative_overflow_error
52     Возвращает "negative_overflow_error"
53   Ветка safe_numerics_error::domain_error
53     Возвращает "domain_error"
54   Ветка safe_numerics_error::range_error
54     Возвращает "range_error"
55   Ветка safe_numerics_error::precision_overflow_error
55     Возвращает "precision_overflow_error"
56   Ветка safe_numerics_error::underflow_error
56     Возвращает "underflow_error"
57   Ветка safe_numerics_error::negative_value_shift
57     Возвращает "negative_value_shift"
58   Ветка safe_numerics_error::negative_shift
58     Возвращает "negative_shift"
59   Ветка safe_numerics_error::shift_too_large
59     Возвращает "shift_too_large"
60   Ветка safe_numerics_error::uninitialized_value
60     Возвращает "uninitialized_value"
61   Ветка default
62     Вызывает assert(false)
```

<a id="sym-1743712"></a>

## boost::safe_numerics::__anon19365d020110::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 86 · function

```
const char * boost::safe_numerics::__anon19365d020110::name() const
```

AST · строки 86–88

```
87 Возвращает "safe numerics error"
```

<a id="sym-1743713"></a>

## boost::safe_numerics::__anon19365d020110::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 89 · function

```
std::string boost::safe_numerics::__anon19365d020110::message(int ev) const
```

AST · строки 89–117

```
90 Выбор ветви — switch(static_cast<safe_numerics_error>(ev))
91   Ветка safe_numerics_error::success
92     Возвращает "success"
93   Ветка safe_numerics_error::positive_overflow_error
94     Возвращает "positive overflow error"
95   Ветка safe_numerics_error::negative_overflow_error
96     Возвращает "negative overflow error"
97   Ветка safe_numerics_error::underflow_error
98     Возвращает "underflow error"
99   Ветка safe_numerics_error::range_error
100     Возвращает "range error"
101   Ветка safe_numerics_error::precision_overflow_error
102     Возвращает "precision_overflow_error"
103   Ветка safe_numerics_error::domain_error
104     Возвращает "domain error"
105   Ветка safe_numerics_error::negative_shift
106     Возвращает "negative shift"
107   Ветка safe_numerics_error::negative_value_shift
108     Возвращает "negative value shift"
109   Ветка safe_numerics_error::shift_too_large
110     Возвращает "shift too large"
111   Ветка safe_numerics_error::uninitialized_value
112     Возвращает "uninitialized value"
113   Ветка default
114     Вызывает assert(false)
116 Возвращает ""
```

<a id="sym-1743714"></a>

## boost::safe_numerics::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 121 · function

```
std::error_code boost::safe_numerics::make_error_code(const safe_numerics_error & e)
```

AST · строки 121–123

```
122 Возвращает std::error_code(static_cast<int>(e), safe_numerics_error_category)
```

<a id="sym-1743715"></a>

## boost::safe_numerics::__anon19365d020210::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 151 · function

```
const char * boost::safe_numerics::__anon19365d020210::name() const
```

AST · строки 151–153

```
152 Возвращает "safe numerics error group"
```

<a id="sym-1743716"></a>

## boost::safe_numerics::__anon19365d020210::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 154 · function

```
std::string boost::safe_numerics::__anon19365d020210::message(int) const
```

AST · строки 154–156

```
155 Возвращает "safe numerics error group"
```

<a id="sym-1743717"></a>

## boost::safe_numerics::__anon19365d020210::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception.hpp, строка 159 · function

```
bool boost::safe_numerics::__anon19365d020210::equivalent(const std::error_code & code,int condition) const
```

AST · строки 159–189

```
163 Если (code.category() != safe_numerics_error_category)
164   Возвращает false
165 Выбор ветви — switch (static_cast<safe_numerics_actions>(condition))
166   Ветка safe_numerics_actions::no_action
167     Возвращает code == safe_numerics_error::success
168   Ветка safe_numerics_actions::uninitialized_value
169     Возвращает code == safe_numerics_error::uninitialized_value
170   Ветка safe_numerics_actions::arithmetic_error
171     Возвращает code == safe_numerics_error::positive_overflow_error || code == safe_numerics_error::negative_overflow_error || code == safe_numerics_error::underflow_error || code == safe_numerics_error::range_error || code == safe_numerics_error::domain_error
176   Ветка safe_numerics_actions::implementation_defined_behavior
177     Возвращает code == safe_numerics_error::negative_value_shift || code == safe_numerics_error::negative_shift || code == safe_numerics_error::shift_too_large
180   Ветка safe_numerics_actions::undefined_behavior
181     Возвращает false
182   Ветка default
183     Операция — ;
186 Вызывает assert(false)
188 Возвращает false
```

<a id="sym-1743718"></a>

## boost::safe_numerics::exception_policy::on_arithmetic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 24 · function

```
void boost::safe_numerics::exception_policy::on_arithmetic_error(const safe_numerics_error & e,const char * msg)
```

AST · строки 24–29

```
28 Вызывает AE()(e, msg)
```

<a id="sym-1743719"></a>

## boost::safe_numerics::exception_policy::on_implementation_defined_behavior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 30 · function

```
void boost::safe_numerics::exception_policy::on_implementation_defined_behavior(const safe_numerics_error & e,const char * msg)
```

AST · строки 30–35

```
34 Вызывает IDB()(e, msg)
```

<a id="sym-1743720"></a>

## boost::safe_numerics::exception_policy::on_undefined_behavior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 36 · function

```
void boost::safe_numerics::exception_policy::on_undefined_behavior(const safe_numerics_error & e,const char * msg)
```

AST · строки 36–41

```
40 Вызывает UB()(e, msg)
```

<a id="sym-1743721"></a>

## boost::safe_numerics::exception_policy::on_uninitialized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 42 · function

```
void boost::safe_numerics::exception_policy::on_uninitialized_value(const safe_numerics_error & e,const char * msg)
```

AST · строки 42–47

```
46 Вызывает UV()(e, msg)
```

<a id="sym-1743722"></a>

## boost::safe_numerics::ignore_exception::ignore_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 55 · prototype

```
boost::safe_numerics::ignore_exception::ignore_exception()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743723"></a>

## boost::safe_numerics::ignore_exception::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 56 · function

```
void boost::safe_numerics::ignore_exception::operator () (const boost::safe_numerics::safe_numerics_error &,const char *)
```

AST · строки 56–59

```
59 Пустое тело функции.
```

<a id="sym-1743724"></a>

## boost::safe_numerics::trap_exception::trap_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 64 · prototype

```
boost::safe_numerics::trap_exception::trap_exception()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743725"></a>

## boost::safe_numerics::throw_exception::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 71 · prototype

```
boost::safe_numerics::throw_exception::throw_exception()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743726"></a>

## boost::safe_numerics::throw_exception::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 73 · function

```
void boost::safe_numerics::throw_exception::operator ()(const safe_numerics_error & e,const char * message)
```

AST · строки 73–78

```
77 Выбрасывает исключение — throw std::system_error(std::error_code(e), message);
```

<a id="sym-1743727"></a>

## boost::safe_numerics::throw_exception::trap_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 80 · prototype

```
boost::safe_numerics::throw_exception::trap_exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1743728"></a>

## boost::safe_numerics::make_safe_numerics_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/exception_policies.hpp, строка 86 · function

```
safe_numerics_actions boost::safe_numerics::make_safe_numerics_action(const safe_numerics_error & e)
```

AST · строки 86–114

```
89 Выбор ветви — switch(e)
90   Ветка safe_numerics_error::negative_overflow_error
91   Ветка safe_numerics_error::underflow_error
92   Ветка safe_numerics_error::range_error
93   Ветка safe_numerics_error::domain_error
94   Ветка safe_numerics_error::positive_overflow_error
95   Ветка safe_numerics_error::precision_overflow_error
96     Возвращает safe_numerics_actions::arithmetic_error
98   Ветка safe_numerics_error::negative_value_shift
99   Ветка safe_numerics_error::negative_shift
100   Ветка safe_numerics_error::shift_too_large
101     Возвращает safe_numerics_actions::implementation_defined_behavior
103   Ветка safe_numerics_error::uninitialized_value
104     Возвращает safe_numerics_actions::uninitialized_value
106   Ветка safe_numerics_error::success
107     Возвращает safe_numerics_actions::no_action
108   Ветка default
109     Вызывает assert(false)
113 Возвращает safe_numerics_actions::no_action
```

<a id="sym-1743729"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 32 · function

```
boost::safe_numerics::interval::interval(const T & lower,const T & upper)
```

AST · строки 32–37

```
32 Инициализирует — : l(lower), u(upper)
35 Пустое тело функции.
```

<a id="sym-1743730"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 39 · function

```
boost::safe_numerics::interval::interval(const std::pair<T,T> & p)
```

AST · строки 39–42

```
39 Инициализирует — : l(p.first), u(p.second)
42 Пустое тело функции.
```

<a id="sym-1743731"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 44 · function

```
boost::safe_numerics::interval::interval(const interval<T> & rhs)
```

AST · строки 44–47

```
44 Инициализирует — : l(rhs.l), u(rhs.u)
47 Пустое тело функции.
```

<a id="sym-1743732"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 48 · function

```
boost::safe_numerics::interval::interval()
```

AST · строки 48–51

```
48 Инициализирует — : l(std::numeric_limits<R>::min()), u(std::numeric_limits<R>::max())
51 Пустое тело функции.
```

<a id="sym-1743733"></a>

## boost::safe_numerics::interval::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 53 · function

```
tribool boost::safe_numerics::interval::includes(const R & t) const
```

AST · строки 53–55

```
54 Возвращает l <= t && t <= u
```

<a id="sym-1743734"></a>

## boost::safe_numerics::interval::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 60 · function

```
tribool boost::safe_numerics::interval::includes(const interval<R> & t) const
```

AST · строки 60–62

```
61 Возвращает u >= t.u && l <= t.l
```

<a id="sym-1743735"></a>

## boost::safe_numerics::interval::excludes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 65 · function

```
tribool boost::safe_numerics::interval::excludes(const R & t) const
```

AST · строки 65–67

```
66 Возвращает t < l || t > u
```

<a id="sym-1743736"></a>

## boost::safe_numerics::interval::excludes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 72 · function

```
tribool boost::safe_numerics::interval::excludes(const interval<R> & t) const
```

AST · строки 72–74

```
73 Возвращает t.u < l || u < t.l
```

<a id="sym-1743737"></a>

## boost::safe_numerics::make_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 79 · function

```
interval<R> boost::safe_numerics::make_interval()
```

AST · строки 79–81

```
80 Возвращает interval<R>()
```

<a id="sym-1743738"></a>

## boost::safe_numerics::make_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 83 · function

```
interval<R> boost::safe_numerics::make_interval(const R &)
```

AST · строки 83–85

```
84 Возвращает interval<R>()
```

<a id="sym-1743739"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 91 · function

```
boost::safe_numerics::interval::interval()
```

AST · строки 91–94

```
91 Инициализирует — : l(std::numeric_limits<float>::lowest()), u(std::numeric_limits<float>::max())
94 Пустое тело функции.
```

<a id="sym-1743740"></a>

## boost::safe_numerics::interval::interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 96 · function

```
boost::safe_numerics::interval::interval()
```

AST · строки 96–99

```
96 Инициализирует — : l(std::numeric_limits<double>::lowest()), u(std::numeric_limits<double>::max())
99 Пустое тело функции.
```

<a id="sym-1743741"></a>

## boost::safe_numerics::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 102 · function

```
interval<T> boost::safe_numerics::operator +(const interval<T> & t,const interval<T> & u)
```

AST · строки 102–105

```
104 Возвращает {t.l + u.l, t.u + u.u}
```

<a id="sym-1743742"></a>

## boost::safe_numerics::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 108 · function

```
interval<T> boost::safe_numerics::operator -(const interval<T> & t,const interval<T> & u)
```

AST · строки 108–111

```
110 Возвращает {t.l - u.u, t.u - u.l}
```

<a id="sym-1743743"></a>

## boost::safe_numerics::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 114 · function

```
interval<T> boost::safe_numerics::operator *(const interval<T> & t,const interval<T> & u)
```

AST · строки 114–124

```
116 Возвращает utility::minmax<T>( std::initializer_list<T> { t.l * u.l, t.l * u.u, t.u * u.l, t.u * u.u } )
```

<a id="sym-1743744"></a>

## boost::safe_numerics::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 129 · function

```
interval<T> boost::safe_numerics::operator /(const interval<T> & t,const interval<T> & u)
```

AST · строки 129–139

```
130 Вызывает assert(static_cast<bool>(u.excludes(T(0))))
131 Возвращает utility::minmax<T>( std::initializer_list<T> { t.l / u.l, t.l / u.u, t.u / u.l, t.u / u.u } )
```

<a id="sym-1743745"></a>

## boost::safe_numerics::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 144 · function

```
interval<T> boost::safe_numerics::operator %(const interval<T> & t,const interval<T> & u)
```

AST · строки 144–154

```
145 Вызывает assert(static_cast<bool>(u.excludes(T(0))))
146 Возвращает utility::minmax<T>( std::initializer_list<T> { t.l % u.l, t.l % u.u, t.u % u.l, t.u % u.u } )
```

<a id="sym-1743746"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 157 · function

```
interval<T> boost::safe_numerics::operator <<(const interval<T> & t,const interval<T> & u)
```

AST · строки 157–167

```
159 Возвращает utility::minmax<T>( std::initializer_list<T> { t.l << u.l, t.l << u.u, t.u << u.l, t.u << u.u } )
```

<a id="sym-1743747"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 170 · function

```
interval<T> boost::safe_numerics::operator >>(const interval<T> & t,const interval<T> & u)
```

AST · строки 170–180

```
172 Возвращает utility::minmax<T>( std::initializer_list<T> { t.l >> u.l, t.l >> u.u, t.u >> u.l, t.u >> u.u } )
```

<a id="sym-1743748"></a>

## boost::safe_numerics::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 184 · function

```
interval<T> boost::safe_numerics::operator |(const interval<T> & t,const interval<T> & u)
```

AST · строки 184–188

```
185 Объявляет — const T & rl = std::min(t.l, u.l);
186 Объявляет — const T & ru = std::max(t.u, u.u);
187 Возвращает interval<T>(rl, ru)
```

<a id="sym-1743749"></a>

## boost::safe_numerics::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 192 · function

```
interval<T> boost::safe_numerics::operator &(const interval<T> & t,const interval<T> & u)
```

AST · строки 192–196

```
193 Объявляет — const T & rl = std::max(t.l, u.l);
194 Объявляет — const T & ru = std::min(t.u, u.u);
195 Возвращает interval<T>(rl, ru)
```

<a id="sym-1743750"></a>

## boost::safe_numerics::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 200 · function

```
boost::logic::tribool boost::safe_numerics::intersect(const interval<T> & t,const interval<T> & u)
```

AST · строки 200–202

```
201 Возвращает t.u >= u.l || t.l <= u.u
```

<a id="sym-1743751"></a>

## boost::safe_numerics::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 205 · function

```
boost::logic::tribool boost::safe_numerics::operator <(const interval<T> & t,const interval<T> & u)
```

AST · строки 205–217

```
209 Возвращает // if every element in t is less than every element in u t.u < u.l ? boost::logic::tribool(true): // if every element in t is greater than every element in u t.l > u.u ? boost::logic::tribool(false): // otherwise some element(s) in t are greater than some element in u boost::logic::indeterminate
```

<a id="sym-1743752"></a>

## boost::safe_numerics::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 220 · function

```
boost::logic::tribool boost::safe_numerics::operator >(const interval<T> & t,const interval<T> & u)
```

AST · строки 220–232

```
224 Возвращает // if every element in t is greater than every element in u t.l > u.u ? boost::logic::tribool(true) : // if every element in t is less than every element in u t.u < u.l ? boost::logic::tribool(false) : // otherwise some element(s) in t are greater than some element in u boost::logic::indeterminate
```

<a id="sym-1743753"></a>

## boost::safe_numerics::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 235 · function

```
bool boost::safe_numerics::operator ==(const interval<T> & t,const interval<T> & u)
```

AST · строки 235–241

```
240 Возвращает t.l == u.l && t.u == u.u
```

<a id="sym-1743754"></a>

## boost::safe_numerics::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 244 · function

```
bool boost::safe_numerics::operator !=(const interval<T> & t,const interval<T> & u)
```

AST · строки 244–249

```
248 Возвращает ! (t == u)
```

<a id="sym-1743755"></a>

## boost::safe_numerics::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 252 · function

```
boost::logic::tribool boost::safe_numerics::operator <=(const interval<T> & t,const interval<T> & u)
```

AST · строки 252–257

```
256 Возвращает ! (t > u)
```

<a id="sym-1743756"></a>

## boost::safe_numerics::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 260 · function

```
boost::logic::tribool boost::safe_numerics::operator >=(const interval<T> & t,const interval<T> & u)
```

AST · строки 260–265

```
264 Возвращает ! (t < u)
```

<a id="sym-1743757"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 276 · function

```
std::basic_ostream<CharT,Traits> & std::operator <<(std::basic_ostream<CharT,Traits> & os,const boost::safe_numerics::interval<T> & i)
```

AST · строки 276–281

```
280 Возвращает os << '[' << i.l << ',' << i.u << ']'
```

<a id="sym-1743758"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 284 · function

```
std::basic_ostream<CharT,Traits> & std::operator <<(std::basic_ostream<CharT,Traits> & os,const boost::safe_numerics::interval<unsigned char> & i)
```

AST · строки 284–290

```
288 Операция — os << "[" << (unsigned)i.l << "," << (unsigned)i.u << "]"
289 Возвращает os
```

<a id="sym-1743759"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/interval.hpp, строка 294 · function

```
std::basic_ostream<CharT,Traits> & std::operator <<(std::basic_ostream<CharT,Traits> & os,const boost::safe_numerics::interval<signed char> & i)
```

AST · строки 294–300

```
298 Операция — os << "[" << (int)i.l << "," << (int)i.u << "]"
299 Возвращает os
```

<a id="sym-1743760"></a>

## range_value::range_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 19 · function

```
range_value::range_value(const T & t)
```

AST · строки 19–21

```
20 Инициализирует — : m_t(t)
21 Пустое тело функции.
```

<a id="sym-1743761"></a>

## make_range_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 26 · function

```
range_value<T> make_range_value(const T & t)
```

AST · строки 26–28

```
27 Возвращает range_value<T>(t)
```

<a id="sym-1743762"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 37 · function

```
std::basic_ostream<CharT,Traits> & operator <<(std::basic_ostream<CharT,Traits> & os,const range_value<T> & t)
```

Границы Ctags · строки 37–44

```
41 Возвращает os << boost::safe_numerics::make_interval<T>() << t.m_t
```

<a id="sym-1743763"></a>

## result_display::result_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 49 · function

```
result_display::result_display(const T & t)
```

AST · строки 49–51

```
49 Инициализирует — : m_t(t)
51 Пустое тело функции.
```

<a id="sym-1743764"></a>

## make_result_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 55 · function

```
result_display<T> make_result_display(const T & t)
```

AST · строки 55–57

```
56 Возвращает result_display<T>(t)
```

<a id="sym-1743765"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/range_value.hpp, строка 61 · function

```
std::basic_ostream<CharT,Traits> & operator <<(std::basic_ostream<CharT,Traits> & os,const result_display<T> & r)
```

AST · строки 61–69

```
65 Возвращает os << std::hex << make_range_value(r.m_t) << "(" << std::dec << r.m_t << ")"
```

<a id="sym-1743766"></a>

## boost::safe_numerics::base_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 87 · function

```
T boost::safe_numerics::base_value(const safe_base<T,Min,Max,P,E> & st)
```

AST · строки 87–91

```
90 Возвращает static_cast<T>(st)
```

<a id="sym-1743767"></a>

## boost::safe_numerics::safe_base::validated_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 130 · prototype

```
Stored boost::safe_numerics::safe_base::validated_cast(const T & t) const
```

[Разбор связанной реализации](symbols-1744.md#sym-1743802)

<a id="sym-1743768"></a>

## boost::safe_numerics::safe_base::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 135 · prototype

```
void boost::safe_numerics::safe_base::output(std::basic_ostream<CharT,Traits> & os) const
```

[Разбор связанной реализации](symbols-1744.md#sym-1743889)

<a id="sym-1743769"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 146 · function

```
std::basic_ostream<CharT,Traits> & boost::safe_numerics::operator <<(std::basic_ostream<CharT,Traits> & os,const safe_base & t)
```

AST · строки 146–152

```
150 Вызывает t.output(os)
151 Возвращает os
```

<a id="sym-1743770"></a>

## boost::safe_numerics::safe_base::input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 155 · prototype

```
void boost::safe_numerics::safe_base::input(std::basic_istream<CharT,Traits> & is)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743890)

<a id="sym-1743771"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 160 · function

```
std::basic_istream<CharT,Traits> & boost::safe_numerics::operator >>(std::basic_istream<CharT,Traits> & is,safe_base & t)
```

AST · строки 160–166

```
164 Вызывает t.input(is)
165 Возвращает is
```

<a id="sym-1743772"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 172 · prototype

```
boost::safe_numerics::safe_base::safe_base()
```

[Разбор связанной реализации](symbols-1744.md#sym-1743803)

<a id="sym-1743773"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 176 · prototype

```
boost::safe_numerics::safe_base::safe_base(const Stored & rhs,skip_validation)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743804)

<a id="sym-1743774"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 186 · prototype

```
boost::safe_numerics::safe_base::safe_base(const T & t)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743805)

<a id="sym-1743775"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 190 · prototype

```
boost::safe_numerics::safe_base::safe_base(const safe_literal_impl<T,N,Px,Ex> & t)
```

[Разбор связанной реализации](symbols-1744.md#sym-1743806)

Комментарий исходника

```
construct an instance of a safe type from a literal value
```

<a id="sym-1743776"></a>

## boost::safe_numerics::safe_base::~safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 194 · prototype

```
boost::safe_numerics::safe_base::~safe_base()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743777"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 196 · prototype

```
boost::safe_numerics::safe_base::safe_base(const safe_base &)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743778"></a>

## boost::safe_numerics::safe_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 198 · prototype

```
safe_base & boost::safe_numerics::safe_base::operator =(const safe_base &)
```

Явное объявление · строки 198–198

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743779"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 200 · prototype

```
boost::safe_numerics::safe_base::safe_base(safe_base &&)
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743780"></a>

## boost::safe_numerics::safe_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 202 · prototype

```
safe_base & boost::safe_numerics::safe_base::operator =(safe_base &&)
```

Явное объявление · строки 202–202

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743781"></a>

## boost::safe_numerics::safe_base::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 217 · prototype

```
boost::safe_numerics::safe_base::operator R() const
```

[Разбор связанной реализации](symbols-1744.md#sym-1743807)

<a id="sym-1743782"></a>

## boost::safe_numerics::safe_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 223 · function

```
safe_base & boost::safe_numerics::safe_base::operator =(const T & rhs)
```

AST · строки 223–226

```
224 Записывает в m_t значение validated_cast(rhs)
225 Возвращает *this
```

<a id="sym-1743783"></a>

## boost::safe_numerics::safe_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 229 · function

```
safe_base & boost::safe_numerics::safe_base::operator ++()
```

Границы Ctags · строки 229–231

```
230 Возвращает *this = *this + 1
```

<a id="sym-1743784"></a>

## boost::safe_numerics::safe_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 232 · function

```
safe_base & boost::safe_numerics::safe_base::operator --()
```

Границы Ctags · строки 232–234

```
233 Возвращает *this = *this - 1
```

<a id="sym-1743785"></a>

## boost::safe_numerics::safe_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 235 · function

```
safe_base boost::safe_numerics::safe_base::operator ++(int)
```

AST · строки 235–239

```
236 Объявляет — safe_base old_t = *this;
237 Операция — ++(*this)
238 Возвращает old_t
```

<a id="sym-1743786"></a>

## boost::safe_numerics::safe_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 240 · function

```
safe_base boost::safe_numerics::safe_base::operator --(int)
```

AST · строки 240–244

```
241 Объявляет — safe_base old_t = *this;
242 Операция — --(*this)
243 Возвращает old_t
```

<a id="sym-1743787"></a>

## boost::safe_numerics::safe_base::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 246 · function

```
auto boost::safe_numerics::safe_base::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 246–248

```
247 Возвращает *this
```

<a id="sym-1743788"></a>

## boost::safe_numerics::safe_base::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 261 · function

```
auto boost::safe_numerics::safe_base::operator -() const
```

AST · строки 261–268

```
267 Возвращает 0 - *this
```

<a id="sym-1743789"></a>

## boost::safe_numerics::safe_base::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 274 · function

```
auto boost::safe_numerics::safe_base::operator ~() const
```

AST · строки 274–276

```
275 Возвращает ~Stored(0u) ^ *this
```

<a id="sym-1743790"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 301 · function

```
SB std::numeric_limits::lowest()
```

AST с фрагментами · строки 301–303

```
302 Возвращает SB(Min, typename SB::skip_validation())
```

<a id="sym-1743791"></a>

## std::numeric_limits::min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 304 · function

```
SB std::numeric_limits::min()
```

AST с фрагментами · строки 304–306

```
305 Возвращает SB(Min, typename SB::skip_validation())
```

<a id="sym-1743792"></a>

## std::numeric_limits::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base.hpp, строка 307 · function

```
SB std::numeric_limits::max()
```

AST с фрагментами · строки 307–309

```
308 Возвращает SB(Max, typename SB::skip_validation())
```

<a id="sym-1743793"></a>

## boost::safe_numerics::dispatch_switch::dispatch_case::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 53 · function

```
void boost::safe_numerics::dispatch_switch::dispatch_case::invoke(const safe_numerics_error & e,const char * msg)
```

Передаёт управление EP::on_uninitialized_value с аргументами e, msg. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает EP::on_uninitialized_value(e, msg)
```

<a id="sym-1743794"></a>

## boost::safe_numerics::dispatch_switch::dispatch_case::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 59 · function

```
void boost::safe_numerics::dispatch_switch::dispatch_case::invoke(const safe_numerics_error & e,const char * msg)
```

Передаёт управление EP::on_arithmetic_error с аргументами e, msg. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает EP::on_arithmetic_error(e, msg)
```

<a id="sym-1743795"></a>

## boost::safe_numerics::dispatch_switch::dispatch_case::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 65 · function

```
void boost::safe_numerics::dispatch_switch::dispatch_case::invoke(const safe_numerics_error & e,const char * msg)
```

Передаёт управление EP::on_implementation_defined_behavior с аргументами e, msg. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает EP::on_implementation_defined_behavior(e, msg)
```

<a id="sym-1743796"></a>

## boost::safe_numerics::dispatch_switch::dispatch_case::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 71 · function

```
void boost::safe_numerics::dispatch_switch::dispatch_case::invoke(const safe_numerics_error & e,const char * msg)
```

Передаёт управление EP::on_undefined_behavior с аргументами e, msg. Сам вызов записан как отдельная инструкция.

AST · строки 71–73

```
72 Вызывает EP::on_undefined_behavior(e, msg)
```

<a id="sym-1743797"></a>

## boost::safe_numerics::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 80 · function

```
void boost::safe_numerics::dispatch(const char * msg)
```

AST · строки 80–83

```
81 Объявляет — constexpr safe_numerics_actions a = make_safe_numerics_action(E);
82 Вызывает dispatch_switch::dispatch_case<EP, a>::invoke(E, msg)
```

<a id="sym-1743798"></a>

## boost::safe_numerics::dispatch_and_return::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 89 · function

```
checked_result<R> boost::safe_numerics::dispatch_and_return::invoke(char const * const & msg)
```

AST · строки 89–94

```
92 Вызывает dispatch<EP, E>(msg)
93 Возвращает checked_result<R>(E, msg)
```

<a id="sym-1743799"></a>

## boost::safe_numerics::validate_detail::exception_possible::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 106 · function

```
R boost::safe_numerics::validate_detail::exception_possible::return_value(const T & t)
```

AST · строки 106–119

```
110 Объявляет — const r_type rx = heterogeneous_checked_operation< R, Min, Max, typename base_type<T>::type, dispatch_and_return<E, R> >::cast(t);
118 Возвращает rx
```

<a id="sym-1743800"></a>

## boost::safe_numerics::validate_detail::exception_not_possible::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 123 · function

```
R boost::safe_numerics::validate_detail::exception_not_possible::return_value(const T & t)
```

AST · строки 123–127

```
126 Возвращает static_cast<R>(base_value(t))
```

<a id="sym-1743801"></a>

## boost::safe_numerics::validate_detail::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 131 · function

```
R boost::safe_numerics::validate_detail::return_value(const T & t)
```

AST · строки 131–147

```
132 Объявляет — constexpr const interval<r_type> t_interval{ checked::cast<R>(base_value(std::numeric_limits<T>::min())), checked::cast<R>(base_value(std::numeric_limits<T>::max())) };
136 Объявляет — constexpr const interval<r_type> r_interval{r_type(Min), r_type(Max)};
138 Операция — static_assert( true != static_cast<bool>(r_interval.excludes(t_interval)), "can't cast from ranges that don't overlap" );
142 Возвращает std::conditional< static_cast<bool>(r_interval.includes(t_interval)), exception_not_possible, exception_possible >::type::return_value(t)
```

<a id="sym-1743802"></a>

## boost::safe_numerics::safe_base::validated_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 153 · function

```
Stored boost::safe_numerics::safe_base::validated_cast(const T & t) const
```

AST · строки 153–155

```
154 Возвращает validate_detail<Stored,Min,Max,E>::return_value(t)
```

<a id="sym-1743803"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 162 · function

```
boost::safe_numerics::safe_base::safe_base()
```

AST · строки 162–170

```
163 Операция — static_assert( std::is_arithmetic<Stored>(), "currently, safe numeric base types must currently be arithmetic types" );
167 Вызывает dispatch<E, safe_numerics_error::uninitialized_value>( "safe values must be initialized" )
```

<a id="sym-1743804"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 173 · function

```
boost::safe_numerics::safe_base::safe_base(const Stored & rhs,skip_validation)
```

AST · строки 173–183

```
176 Инициализирует — : m_t(rhs)
179 Операция — static_assert( std::is_arithmetic<Stored>(), "currently, safe numeric base types must currently be arithmetic types" );
```

<a id="sym-1743805"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 194 · function

```
boost::safe_numerics::safe_base::safe_base(const T & t)
```

AST · строки 194–201

```
194 Инициализирует — : m_t(validated_cast(t))
197 Операция — static_assert( std::is_arithmetic<Stored>(), "currently, safe numeric base types must currently be arithmetic types" );
```

<a id="sym-1743806"></a>

## boost::safe_numerics::safe_base::safe_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 206 · function

```
boost::safe_numerics::safe_base::safe_base(const safe_literal_impl<T,N,Px,Ex> & t)
```

AST · строки 206–214

```
208 Инициализирует — : m_t(validated_cast(t))
210 Операция — static_assert( std::is_arithmetic<Stored>(), "currently, safe numeric base types must currently be arithmetic types" );
```

<a id="sym-1743807"></a>

## boost::safe_numerics::safe_base::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 229 · function

```
boost::safe_numerics::safe_base::operator R() const
```

Границы Ctags · строки 229–243

```
231 Объявляет — constexpr const interval<R> r_interval;
232 Объявляет — constexpr const interval<Stored> this_interval(Min, Max);
233 Операция — static_assert( ! r_interval.excludes(this_interval), "safe type cannot be constructed with this type" );
237 Возвращает validate_detail< R, std::numeric_limits<R>::min(), std::numeric_limits<R>::max(), E >::return_value(m_t)
```

<a id="sym-1743808"></a>

## boost::safe_numerics::casting_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 333 · function

```
std::pair<R,R> boost::safe_numerics::casting_helper(const T & t,const U & u)
```

AST · строки 333–357

```
334 Операция — using r_type = checked_result<R>;
335 Объявляет — const r_type tx = heterogeneous_checked_operation< R, std::numeric_limits<R>::min(), std::numeric_limits<R>::max(), typename base_type<T>::type, dispatch_and_return<EP, R> >::cast(base_value(t));
342 Объявляет — const R tr = tx.exception() ? static_cast<R>(t) : tx.m_contents.m_r;
346 Объявляет — const r_type ux = heterogeneous_checked_operation< R, std::numeric_limits<R>::min(), std::numeric_limits<R>::max(), typename base_type<U>::type, dispatch_and_return<EP, R> >::cast(base_value(u));
353 Объявляет — const R ur = ux.exception() ? static_cast<R>(u) : ux.m_contents.m_r;
356 Возвращает std::pair<R, R>(tr, ur)
```

<a id="sym-1743809"></a>

## boost::safe_numerics::addition_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 386 · function

```
result_base_type boost::safe_numerics::addition_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 386–390

```
387 Возвращает static_cast<result_base_type>(base_value(t)) + static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743810"></a>

## boost::safe_numerics::addition_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 398 · function

```
result_base_type boost::safe_numerics::addition_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 398–413

```
399 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
404 Объявляет — const r_type rx = checked_operation< result_base_type, dispatch_and_return<exception_policy, result_base_type> >::add(r.first, r.second);
409 Возвращает rx.exception() ? r.first + r.second : rx.m_contents.m_r
```

<a id="sym-1743811"></a>

## boost::safe_numerics::addition_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 417 · function

```
const r_type_interval_t boost::safe_numerics::addition_result::get_r_type_interval()
```

AST · строки 417–427

```
418 Объявляет — constexpr const r_type_interval_t t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
422 Объявляет — constexpr const r_type_interval_t u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
426 Возвращает t_interval + u_interval
```

<a id="sym-1743812"></a>

## boost::safe_numerics::addition_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 439 · function

```
bool boost::safe_numerics::addition_result::exception_possible()
```

AST · строки 439–447

```
440 Если (r_type_interval.l.exception())
441   Возвращает true
442 Если (r_type_interval.u.exception())
443   Возвращает true
444 Если (! return_interval.includes(r_type_interval))
445   Возвращает true
446 Возвращает false
```

<a id="sym-1743813"></a>

## boost::safe_numerics::addition_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 462 · function

```
type boost::safe_numerics::addition_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 462–471

```
463 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743814"></a>

## boost::safe_numerics::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 482 · function

```
boost::lazy_enable_if_c<legal_overload<addition_operator,T,U>::value,addition_result<T,U>>::type  boost::safe_numerics::operator +(const T & t,const U & u)
```

AST · строки 482–484

```
483 Возвращает addition_result<T, U>::return_value(t, u)
```

<a id="sym-1743815"></a>

## boost::safe_numerics::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 491 · function

```
std::enable_if<legal_overload<addition_operator,T,U>::value,T>::type  boost::safe_numerics::operator +=(T & t,const U & u)
```

AST · строки 491–494

```
492 Записывает в t значение static_cast<T>(t + u)
493 Возвращает t
```

<a id="sym-1743816"></a>

## boost::safe_numerics::subtraction_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 508 · function

```
result_base_type boost::safe_numerics::subtraction_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 508–512

```
509 Возвращает static_cast<result_base_type>(base_value(t)) - static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743817"></a>

## boost::safe_numerics::subtraction_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 520 · function

```
result_base_type boost::safe_numerics::subtraction_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 520–535

```
521 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
526 Объявляет — const r_type rx = checked_operation< result_base_type, dispatch_and_return<exception_policy, result_base_type> >::subtract(r.first, r.second);
531 Возвращает rx.exception() ? r.first + r.second : rx.m_contents.m_r
```

<a id="sym-1743818"></a>

## boost::safe_numerics::subtraction_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 538 · function

```
const r_type_interval_t boost::safe_numerics::subtraction_result::get_r_type_interval()
```

AST · строки 538–550

```
539 Объявляет — constexpr const r_type_interval_t t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
544 Объявляет — constexpr const r_type_interval_t u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
549 Возвращает t_interval - u_interval
```

<a id="sym-1743819"></a>

## boost::safe_numerics::subtraction_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 562 · function

```
bool boost::safe_numerics::subtraction_result::exception_possible()
```

AST · строки 562–570

```
563 Если (r_type_interval.l.exception())
564   Возвращает true
565 Если (r_type_interval.u.exception())
566   Возвращает true
567 Если (! return_interval.includes(r_type_interval))
568   Возвращает true
569 Возвращает false
```

<a id="sym-1743820"></a>

## boost::safe_numerics::subtraction_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 585 · function

```
type boost::safe_numerics::subtraction_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 585–594

```
586 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743821"></a>

## boost::safe_numerics::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 605 · function

```
boost::lazy_enable_if_c<legal_overload<subtraction_operator,T,U>::value,subtraction_result<T,U>>::type  boost::safe_numerics::operator -(const T & t,const U & u)
```

AST · строки 605–607

```
606 Возвращает subtraction_result<T, U>::return_value(t, u)
```

<a id="sym-1743822"></a>

## boost::safe_numerics::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 614 · function

```
std::enable_if<legal_overload<subtraction_operator,T,U>::value,T>::type  boost::safe_numerics::operator -=(T & t,const U & u)
```

AST · строки 614–617

```
615 Записывает в t значение static_cast<T>(t - u)
616 Возвращает t
```

<a id="sym-1743823"></a>

## boost::safe_numerics::multiplication_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 631 · function

```
result_base_type boost::safe_numerics::multiplication_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 631–635

```
632 Возвращает static_cast<result_base_type>(base_value(t)) * static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743824"></a>

## boost::safe_numerics::multiplication_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 643 · function

```
result_base_type boost::safe_numerics::multiplication_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 643–658

```
644 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
649 Объявляет — const r_type rx = checked_operation< result_base_type, dispatch_and_return<exception_policy, result_base_type> >::multiply(r.first, r.second);
654 Возвращает rx.exception() ? r.first * r.second : rx.m_contents.m_r
```

<a id="sym-1743825"></a>

## boost::safe_numerics::multiplication_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 662 · function

```
r_type_interval_t boost::safe_numerics::multiplication_result::get_r_type_interval()
```

AST · строки 662–674

```
663 Объявляет — constexpr const r_type_interval_t t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
668 Объявляет — constexpr const r_type_interval_t u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
673 Возвращает t_interval * u_interval
```

<a id="sym-1743826"></a>

## boost::safe_numerics::multiplication_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 687 · function

```
bool boost::safe_numerics::multiplication_result::exception_possible()
```

AST · строки 687–695

```
688 Если (r_type_interval.l.exception())
689   Возвращает true
690 Если (r_type_interval.u.exception())
691   Возвращает true
692 Если (! return_interval.includes(r_type_interval))
693   Возвращает true
694 Возвращает false
```

<a id="sym-1743827"></a>

## boost::safe_numerics::multiplication_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 710 · function

```
type boost::safe_numerics::multiplication_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 710–719

```
711 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743828"></a>

## boost::safe_numerics::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 730 · function

```
boost::lazy_enable_if_c<legal_overload<multiplication_operator,T,U>::value,multiplication_result<T,U>>::type  boost::safe_numerics::operator *(const T & t,const U & u)
```

AST · строки 730–732

```
731 Возвращает multiplication_result<T, U>::return_value(t, u)
```

<a id="sym-1743829"></a>

## boost::safe_numerics::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 739 · function

```
std::enable_if<legal_overload<multiplication_operator,T,U>::value,T>::type  boost::safe_numerics::operator *=(T & t,const U & u)
```

AST · строки 739–742

```
740 Записывает в t значение static_cast<T>(t * u)
741 Возвращает t
```

<a id="sym-1743830"></a>

## boost::safe_numerics::division_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 757 · function

```
result_base_type boost::safe_numerics::division_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 757–761

```
758 Возвращает static_cast<result_base_type>(base_value(t)) / static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743831"></a>

## boost::safe_numerics::division_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 778 · function

```
result_base_type boost::safe_numerics::division_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 778–800

```
779 Операция — using temp_base = typename std::conditional< std::numeric_limits<result_base_type>::is_signed, typename boost::int_t<bits>::least, typename boost::uint_t<bits>::least >::type;
784 Операция — using t_type = checked_result<temp_base>;
786 Объявляет — const std::pair<t_type, t_type> r = casting_helper< exception_policy, temp_base >(t, u);
791 Объявляет — const t_type rx = checked_operation< temp_base, dispatch_and_return<exception_policy, temp_base> >::divide(r.first, r.second);
796 Возвращает rx.exception() ? r.first / r.second : rx
```

<a id="sym-1743832"></a>

## boost::safe_numerics::division_result::t_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 803 · function

```
r_type_interval_t boost::safe_numerics::division_result::t_interval()
```

AST · строки 803–808

```
804 Возвращает r_type_interval_t{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) }
```

<a id="sym-1743833"></a>

## boost::safe_numerics::division_result::u_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 810 · function

```
r_type_interval_t boost::safe_numerics::division_result::u_interval()
```

AST · строки 810–815

```
811 Возвращает r_type_interval_t{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) }
```

<a id="sym-1743834"></a>

## boost::safe_numerics::division_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 817 · function

```
r_type_interval_t boost::safe_numerics::division_result::get_r_type_interval()
```

AST · строки 817–835

```
818 Объявляет — constexpr const r_type_interval_t t = t_interval();
819 Объявляет — constexpr const r_type_interval_t u = u_interval();
821 Если (u.u < r_type(0) || u.l > r_type(0))
822   Возвращает t / u
823 Возвращает utility::minmax( std::initializer_list<r_type> { t.l / u.l, t.l / r_type(-1), t.l / r_type(1), t.l / u.u, t.u / u.l, t.u / r_type(-1), t.u / r_type(1), t.u / u.u, } )
```

<a id="sym-1743835"></a>

## boost::safe_numerics::division_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 848 · function

```
bool boost::safe_numerics::division_result::exception_possible()
```

AST · строки 848–855

```
849 Объявляет — constexpr const r_type_interval_t ri = get_r_type_interval();
850 Объявляет — constexpr const r_type_interval_t ui = u_interval();
851 Возвращает static_cast<bool>(ui.includes(r_type(0))) || ri.l.exception() || ri.u.exception()
```

<a id="sym-1743836"></a>

## boost::safe_numerics::division_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 870 · function

```
type boost::safe_numerics::division_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 870–879

```
871 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743837"></a>

## boost::safe_numerics::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 890 · function

```
boost::lazy_enable_if_c<legal_overload<division_operator,T,U>::value,division_result<T,U>>::type  boost::safe_numerics::operator /(const T & t,const U & u)
```

AST · строки 890–892

```
891 Возвращает division_result<T, U>::return_value(t, u)
```

<a id="sym-1743838"></a>

## boost::safe_numerics::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 899 · function

```
std::enable_if<legal_overload<division_operator,T,U>::value,T>::type  boost::safe_numerics::operator /=(T & t,const U & u)
```

AST · строки 899–902

```
900 Записывает в t значение static_cast<T>(t / u)
901 Возвращает t
```

<a id="sym-1743839"></a>

## boost::safe_numerics::modulus_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 915 · function

```
result_base_type boost::safe_numerics::modulus_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 915–919

```
916 Возвращает static_cast<result_base_type>(base_value(t)) % static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743840"></a>

## boost::safe_numerics::modulus_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 936 · function

```
result_base_type boost::safe_numerics::modulus_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 936–958

```
937 Операция — using temp_base = typename std::conditional< std::numeric_limits<result_base_type>::is_signed, typename boost::int_t<bits>::least, typename boost::uint_t<bits>::least >::type;
942 Операция — using t_type = checked_result<temp_base>;
944 Объявляет — const std::pair<t_type, t_type> r = casting_helper< exception_policy, temp_base >(t, u);
949 Объявляет — const t_type rx = checked_operation< temp_base, dispatch_and_return<exception_policy, temp_base> >::modulus(r.first, r.second);
954 Возвращает rx.exception() ? r.first % r.second : rx
```

<a id="sym-1743841"></a>

## boost::safe_numerics::modulus_result::t_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 962 · function

```
const r_type_interval_t boost::safe_numerics::modulus_result::t_interval()
```

AST · строки 962–967

```
963 Возвращает r_type_interval_t{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) }
```

<a id="sym-1743842"></a>

## boost::safe_numerics::modulus_result::u_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 969 · function

```
const r_type_interval_t boost::safe_numerics::modulus_result::u_interval()
```

AST · строки 969–974

```
970 Возвращает r_type_interval_t{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) }
```

<a id="sym-1743843"></a>

## boost::safe_numerics::modulus_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 976 · function

```
const r_type_interval_t boost::safe_numerics::modulus_result::get_r_type_interval()
```

AST · строки 976–995

```
977 Объявляет — constexpr const r_type_interval_t t = t_interval();
978 Объявляет — constexpr const r_type_interval_t u = u_interval();
980 Если (u.u < r_type(0) || u.l > r_type(0))
982   Возвращает t % u
983 Возвращает utility::minmax( std::initializer_list<r_type> { t.l % u.l, t.l % r_type(-1), t.l % r_type(1), t.l % u.u, t.u % u.l, t.u % r_type(-1), t.u % r_type(1), t.u % u.u, } )
```

<a id="sym-1743844"></a>

## boost::safe_numerics::modulus_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1008 · function

```
bool boost::safe_numerics::modulus_result::exception_possible()
```

AST · строки 1008–1015

```
1009 Объявляет — constexpr const r_type_interval_t ri = get_r_type_interval();
1010 Объявляет — constexpr const r_type_interval_t ui = u_interval();
1011 Возвращает static_cast<bool>(ui.includes(r_type(0))) || ri.l.exception() || ri.u.exception()
```

<a id="sym-1743845"></a>

## boost::safe_numerics::modulus_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1030 · function

```
type boost::safe_numerics::modulus_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1030–1039

```
1031 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743846"></a>

## boost::safe_numerics::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1050 · function

```
boost::lazy_enable_if_c<legal_overload<modulus_operator,T,U>::value,modulus_result<T,U>>::type  boost::safe_numerics::operator %(const T & t,const U & u)
```

AST · строки 1050–1053

```
1052 Возвращает modulus_result<T, U>::return_value(t, u)
```

<a id="sym-1743847"></a>

## boost::safe_numerics::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1060 · function

```
std::enable_if<legal_overload<modulus_operator,T,U>::value,T>::type  boost::safe_numerics::operator %=(T & t,const U & u)
```

AST · строки 1060–1063

```
1061 Записывает в t значение static_cast<T>(t % u)
1062 Возвращает t
```

<a id="sym-1743848"></a>

## boost::safe_numerics::less_than_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1080 · function

```
bool boost::safe_numerics::less_than_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 1080–1084

```
1081 Возвращает static_cast<result_base_type>(base_value(t)) < static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743849"></a>

## boost::safe_numerics::less_than_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1092 · function

```
bool boost::safe_numerics::less_than_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 1092–1099

```
1093 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
1098 Возвращает safe_compare::less_than(r.first, r.second)
```

<a id="sym-1743850"></a>

## boost::safe_numerics::less_than_result::interval_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1103 · function

```
bool boost::safe_numerics::less_than_result::interval_open(const r_type_interval_t & t)
```

AST · строки 1103–1105

```
1104 Возвращает t.l.exception() || t.u.exception()
```

<a id="sym-1743851"></a>

## boost::safe_numerics::less_than_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1109 · function

```
bool boost::safe_numerics::less_than_result::return_value(const T & t,const U & u)
```

AST · строки 1109–1132

```
1110 Объявляет — constexpr const r_type_interval_t t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
1114 Объявляет — constexpr const r_type_interval_t u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
1119 Если (t_interval < u_interval)
1120   Возвращает true
1121 Если (t_interval > u_interval)
1122   Возвращает false
1124 Объявляет — constexpr bool exception_possible = interval_open(t_interval) || interval_open(u_interval);
1127 Возвращает return_value( t, u, std::integral_constant<bool, exception_possible>() )
```

<a id="sym-1743852"></a>

## boost::safe_numerics::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1149 · function

```
std::enable_if<legal_overload<less_than_operator,T,U>::value,bool>::type  boost::safe_numerics::operator <(const T & lhs,const U & rhs)
```

AST · строки 1149–1151

```
1150 Возвращает less_than_result<T, U>::return_value(lhs, rhs)
```

<a id="sym-1743853"></a>

## boost::safe_numerics::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1158 · function

```
std::enable_if<legal_overload<greater_than_operator,T,U>::value,bool>::type  boost::safe_numerics::operator >(const T & lhs,const U & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 1158–1160

```
1159 Возвращает rhs < lhs
```

<a id="sym-1743854"></a>

## boost::safe_numerics::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1167 · function

```
std::enable_if<legal_overload<greater_than_or_equal_operator,T,U>::value,bool>::type  boost::safe_numerics::operator >=(const T & lhs,const U & rhs)
```

AST · строки 1167–1169

```
1168 Возвращает ! ( lhs < rhs )
```

<a id="sym-1743855"></a>

## boost::safe_numerics::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1176 · function

```
std::enable_if<legal_overload<less_than_or_equal_operator,T,U>::value,bool>::type  boost::safe_numerics::operator <=(const T & lhs,const U & rhs)
```

AST · строки 1176–1178

```
1177 Возвращает ! ( lhs > rhs )
```

<a id="sym-1743856"></a>

## boost::safe_numerics::equal_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1192 · function

```
bool boost::safe_numerics::equal_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 1192–1196

```
1193 Возвращает static_cast<result_base_type>(base_value(t)) == static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743857"></a>

## boost::safe_numerics::equal_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1204 · function

```
bool boost::safe_numerics::equal_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 1204–1211

```
1205 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
1210 Возвращает safe_compare::equal(r.first, r.second)
```

<a id="sym-1743858"></a>

## boost::safe_numerics::equal_result::interval_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1215 · function

```
bool boost::safe_numerics::equal_result::interval_open(const r_type_interval & t)
```

AST · строки 1215–1217

```
1216 Возвращает t.l.exception() || t.u.exception()
```

<a id="sym-1743859"></a>

## boost::safe_numerics::equal_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1221 · function

```
bool boost::safe_numerics::equal_result::return_value(const T & t,const U & u)
```

AST · строки 1221–1243

```
1222 Объявляет — constexpr const r_type_interval t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
1227 Объявляет — constexpr const r_type_interval u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
1232 Если (! intersect(t_interval, u_interval))
1233   Возвращает false
1235 Объявляет — constexpr bool exception_possible = interval_open(t_interval) || interval_open(u_interval);
1238 Возвращает return_value( t, u, std::integral_constant<bool, exception_possible>() )
```

<a id="sym-1743860"></a>

## boost::safe_numerics::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1256 · function

```
std::enable_if<legal_overload<equal_to_operator,T,U>::value,bool>::type  boost::safe_numerics::operator ==(const T & lhs,const U & rhs)
```

AST · строки 1256–1258

```
1257 Возвращает equal_result<T, U>::return_value(lhs, rhs)
```

<a id="sym-1743861"></a>

## boost::safe_numerics::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1265 · function

```
std::enable_if<legal_overload<not_equal_to_operator,T,U>::value,bool>::type  boost::safe_numerics::operator !=(const T & lhs,const U & rhs)
```

AST · строки 1265–1267

```
1266 Возвращает ! (lhs == rhs)
```

<a id="sym-1743862"></a>

## boost::safe_numerics::left_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1285 · function

```
result_base_type boost::safe_numerics::left_shift_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 1285–1289

```
1286 Возвращает static_cast<result_base_type>(base_value(t)) << static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743863"></a>

## boost::safe_numerics::left_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1297 · function

```
result_base_type boost::safe_numerics::left_shift_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 1297–1312

```
1298 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
1303 Объявляет — const r_type rx = checked_operation< result_base_type, dispatch_and_return<exception_policy, result_base_type> >::left_shift(r.first, r.second);
1308 Возвращает rx.exception() ? r.first << r.second : rx.m_contents.m_r
```

<a id="sym-1743864"></a>

## boost::safe_numerics::left_shift_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1316 · function

```
r_type_interval_t boost::safe_numerics::left_shift_result::get_r_type_interval()
```

AST · строки 1316–1327

```
1317 Объявляет — constexpr const r_type_interval_t t_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) };
1322 Объявляет — constexpr const r_type_interval_t u_interval{ checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) };
1326 Возвращает (t_interval << u_interval)
```

<a id="sym-1743865"></a>

## boost::safe_numerics::left_shift_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1340 · function

```
bool boost::safe_numerics::left_shift_result::exception_possible()
```

AST · строки 1340–1348

```
1341 Если (r_type_interval.l.exception())
1342   Возвращает true
1343 Если (r_type_interval.u.exception())
1344   Возвращает true
1345 Если (! return_interval.includes(r_type_interval))
1346   Возвращает true
1347 Возвращает false
```

<a id="sym-1743866"></a>

## boost::safe_numerics::left_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1363 · function

```
type boost::safe_numerics::left_shift_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1363–1372

```
1364 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743867"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1385 · function

```
boost::safe_numerics::operator <<(const T & t,const U & u)
```

AST · строки 1385–1389

```
1388 Возвращает left_shift_result<T, U>::return_value(t, u)
```

<a id="sym-1743868"></a>

## boost::safe_numerics::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1398 · function

```
std::enable_if<boost::safe_numerics::Numeric<T> ()&& legal_overload<left_shift_operator,T,U>::value,T>::type  boost::safe_numerics::operator <<=(T & t,const U & u)
```

AST · строки 1398–1401

```
1399 Записывает в t значение static_cast<T>(t << u)
1400 Возвращает t
```

<a id="sym-1743869"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1411 · function

```
boost::safe_numerics::operator >>(std::basic_ostream<CharT,Traits> & os,const T & t)
```

AST · строки 1411–1419

```
1417 Вызывает t.output(os)
1418 Возвращает os
```

<a id="sym-1743870"></a>

## boost::safe_numerics::right_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1431 · function

```
result_base_type boost::safe_numerics::right_shift_result::return_value(const T & t,const U & u,std::false_type)
```

AST · строки 1431–1435

```
1432 Возвращает static_cast<result_base_type>(base_value(t)) >> static_cast<result_base_type>(base_value(u))
```

<a id="sym-1743871"></a>

## boost::safe_numerics::right_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1443 · function

```
result_base_type boost::safe_numerics::right_shift_result::return_value(const T & t,const U & u,std::true_type)
```

AST · строки 1443–1458

```
1444 Объявляет — const std::pair<result_base_type, result_base_type> r = casting_helper< exception_policy, result_base_type >(t, u);
1449 Объявляет — const r_type rx = checked_operation< result_base_type, dispatch_and_return<exception_policy, result_base_type> >::right_shift(r.first, r.second);
1454 Возвращает rx.exception() ? r.first >> r.second : rx.m_contents.m_r
```

<a id="sym-1743872"></a>

## boost::safe_numerics::right_shift_result::t_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1462 · function

```
r_type_interval_t boost::safe_numerics::right_shift_result::t_interval()
```

AST · строки 1462–1467

```
1463 Возвращает r_type_interval_t( checked::cast<result_base_type>(base_value(std::numeric_limits<T>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<T>::max())) )
```

<a id="sym-1743873"></a>

## boost::safe_numerics::right_shift_result::u_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1469 · function

```
r_type_interval_t boost::safe_numerics::right_shift_result::u_interval()
```

AST · строки 1469–1474

```
1470 Возвращает r_type_interval_t( checked::cast<result_base_type>(base_value(std::numeric_limits<U>::min())), checked::cast<result_base_type>(base_value(std::numeric_limits<U>::max())) )
```

<a id="sym-1743874"></a>

## boost::safe_numerics::right_shift_result::get_r_type_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1475 · function

```
r_type_interval_t boost::safe_numerics::right_shift_result::get_r_type_interval()
```

AST · строки 1475–1477

```
1475 Операция — ;
1476 Возвращает (t_interval() >> u_interval())
```

<a id="sym-1743875"></a>

## boost::safe_numerics::right_shift_result::exception_possible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1490 · function

```
bool boost::safe_numerics::right_shift_result::exception_possible()
```

AST · строки 1490–1504

```
1491 Объявляет — constexpr const r_type_interval_t ri = r_type_interval;
1492 Объявляет — constexpr const r_type_interval_t ti = t_interval();
1493 Объявляет — constexpr const r_type_interval_t ui = u_interval();
1494 Возвращает static_cast<bool>( // note undesirable coupling with checked::shift right here ! ui.u > checked_result<result_base_type>( std::numeric_limits<result_base_type>::digits ) || ti.l < checked_result<result_base_type>(0) || ui.l < checked_result<result_base_type>(0) || ri.l.exception() || ri.u.exception() )
```

<a id="sym-1743876"></a>

## boost::safe_numerics::right_shift_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1519 · function

```
type boost::safe_numerics::right_shift_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1519–1528

```
1520 Возвращает type( return_value( t, u, std::integral_constant<bool, exception_possible()>() ), typename type::skip_validation() )
```

<a id="sym-1743877"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1541 · function

```
boost::safe_numerics::operator >>(const T & t,const U & u)
```

AST · строки 1541–1545

```
1544 Возвращает right_shift_result<T, U>::return_value(t, u)
```

<a id="sym-1743878"></a>

## boost::safe_numerics::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1554 · function

```
std::enable_if<boost::safe_numerics::Numeric<T> ()&& legal_overload<right_shift_operator,T,U>::value,T>::type  boost::safe_numerics::operator >>=(T & t,const U & u)
```

AST · строки 1554–1557

```
1555 Записывает в t значение static_cast<T>(t >> u)
1556 Возвращает t
```

<a id="sym-1743879"></a>

## boost::safe_numerics::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1567 · function

```
boost::safe_numerics::operator >>(std::basic_istream<CharT,Traits> & is,const T & t)
```

AST · строки 1567–1575

```
1573 Вызывает t.input(is)
1574 Возвращает is
```

<a id="sym-1743880"></a>

## boost::safe_numerics::bitwise_or_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1613 · function

```
type boost::safe_numerics::bitwise_or_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1613–1619

```
1614 Возвращает type( static_cast<result_base_type>(base_value(t)) | static_cast<result_base_type>(base_value(u)), typename type::skip_validation() )
```

<a id="sym-1743881"></a>

## boost::safe_numerics::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1630 · function

```
boost::lazy_enable_if_c<legal_overload<bitwise_or_operator,T,U>::value,bitwise_or_result<T,U>>::type  boost::safe_numerics::operator |(const T & t,const U & u)
```

AST · строки 1630–1632

```
1631 Возвращает bitwise_or_result<T, U>::return_value(t, u)
```

<a id="sym-1743882"></a>

## boost::safe_numerics::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1639 · function

```
std::enable_if<legal_overload<bitwise_or_operator,T,U>::value,T>::type  boost::safe_numerics::operator |=(T & t,const U & u)
```

AST · строки 1639–1642

```
1640 Записывает в t значение static_cast<T>(t | u)
1641 Возвращает t
```

<a id="sym-1743883"></a>

## boost::safe_numerics::bitwise_and_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1677 · function

```
type boost::safe_numerics::bitwise_and_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1677–1683

```
1678 Возвращает type( static_cast<result_base_type>(base_value(t)) & static_cast<result_base_type>(base_value(u)), typename type::skip_validation() )
```

<a id="sym-1743884"></a>

## boost::safe_numerics::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1694 · function

```
boost::lazy_enable_if_c<legal_overload<bitwise_and_operator,T,U>::value,bitwise_and_result<T,U>>::type  boost::safe_numerics::operator &(const T & t,const U & u)
```

AST · строки 1694–1696

```
1695 Возвращает bitwise_and_result<T, U>::return_value(t, u)
```

<a id="sym-1743885"></a>

## boost::safe_numerics::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1703 · function

```
std::enable_if<legal_overload<bitwise_and_operator,T,U>::value,T>::type  boost::safe_numerics::operator &=(T & t,const U & u)
```

AST · строки 1703–1706

```
1704 Записывает в t значение static_cast<T>(t & u)
1705 Возвращает t
```

<a id="sym-1743886"></a>

## boost::safe_numerics::bitwise_xor_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1740 · function

```
type boost::safe_numerics::bitwise_xor_result::return_value(const T & t,const U & u)
```

AST с фрагментами · строки 1740–1746

```
1741 Возвращает type( static_cast<result_base_type>(base_value(t)) ^ static_cast<result_base_type>(base_value(u)), typename type::skip_validation() )
```

<a id="sym-1743887"></a>

## boost::safe_numerics::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1757 · function

```
boost::lazy_enable_if_c<legal_overload<bitwise_xor_operator,T,U>::value,bitwise_xor_result<T,U>>::type  boost::safe_numerics::operator ^(const T & t,const U & u)
```

AST · строки 1757–1759

```
1758 Возвращает bitwise_xor_result<T, U>::return_value(t, u)
```

<a id="sym-1743888"></a>

## boost::safe_numerics::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1766 · function

```
std::enable_if<legal_overload<bitwise_xor_operator,T,U>::value,T>::type  boost::safe_numerics::operator ^=(T & t,const U & u)
```

AST · строки 1766–1769

```
1767 Записывает в t значение static_cast<T>(t ^ u)
1768 Возвращает t
```

<a id="sym-1743889"></a>

## boost::safe_numerics::safe_base::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1785 · function

```
void boost::safe_numerics::safe_base::output(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 1785–1797

```
1788 Операция — os << ( (std::is_same<T, signed char>::value || std::is_same<T, unsigned char>::value || std::is_same<T, wchar_t>::value ) ? static_cast<int>(m_t) : m_t )
```

<a id="sym-1743890"></a>

## boost::safe_numerics::safe_base::input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_base_operations.hpp, строка 1810 · function

```
void boost::safe_numerics::safe_base::input(std::basic_istream<CharT,Traits> & is)
```

AST · строки 1810–1847

```
1813 Если (std::is_same<T, signed char>::value || std::is_same<T, unsigned char>::value || std::is_same<T, wchar_t>::value )
1817   Объявляет — int x;
1818   Операция — is >> x
1819   Записывает в m_t значение validated_cast(x)
1821 Иначе
1822   Если (std::is_unsigned<T>::value)
1827     Операция — is >> std::ws
1828     Объявляет — int x = is.peek();
1830     Если (x == '-')
1832       Вызывает is.setstate(std::ios_base::failbit)
1835   Операция — is >> m_t
1836   Если (is.fail())
1837     Вызывает boost::safe_numerics::dispatch< E, boost::safe_numerics::safe_numerics_error::domain_error >( "error in file input" )
1844   Иначе
1845     Вызывает validated_cast(m_t)
```

<a id="sym-1743891"></a>

## boost::safe_numerics::base_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_common.hpp, строка 26 · function

```
const typename base_type<T>::type & boost::safe_numerics::base_value(const T & t)
```

Границы Ctags · строки 26–28

```
27 Возвращает static_cast<const typename base_type<T>::type & >(t)
```

<a id="sym-1743892"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 31 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 31–33

```
32 Возвращает t < u
```

<a id="sym-1743893"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 40 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke(const T & t,const U & u)
```

AST · строки 40–50

```
41 Возвращает (u < 0) ? false : less_than<false, false>::invoke( t, static_cast<const typename make_unsigned<U>::type &>(u) )
```

<a id="sym-1743894"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 56 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::less_than::invoke(const T & t,const U & u)
```

AST · строки 56–66

```
57 Возвращает (t < 0) ? true : less_than<false, false>::invoke( static_cast<const typename make_unsigned<T>::type &>(t), u )
```

<a id="sym-1743895"></a>

## boost::safe_numerics::safe_compare::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 75 · function

```
std::enable_if<std::is_integral<T>::value && std::is_integral<U>::value,bool>::type  boost::safe_numerics::safe_compare::less_than(const T & lhs,const U & rhs)
```

AST · строки 75–80

```
76 Возвращает safe_compare_detail::less_than< std::is_signed<T>::value, std::is_signed<U>::value >:: invoke(lhs, rhs)
```

<a id="sym-1743896"></a>

## boost::safe_numerics::safe_compare::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 87 · function

```
std::enable_if<std::is_floating_point<T>::value && std::is_floating_point<U>::value,bool>::type  boost::safe_numerics::safe_compare::less_than(const T & lhs,const U & rhs)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 87–89

```
88 Возвращает lhs < rhs
```

<a id="sym-1743897"></a>

## boost::safe_numerics::safe_compare::greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 92 · function

```
bool boost::safe_numerics::safe_compare::greater_than(const T & lhs,const U & rhs)
```

Возвращает результат less_than с аргументами rhs, lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает less_than(rhs, lhs)
```

<a id="sym-1743898"></a>

## boost::safe_numerics::safe_compare::less_than_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 97 · function

```
bool boost::safe_numerics::safe_compare::less_than_equal(const T & lhs,const U & rhs)
```

AST · строки 97–99

```
98 Возвращает ! greater_than(lhs, rhs)
```

<a id="sym-1743899"></a>

## boost::safe_numerics::safe_compare::greater_than_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 102 · function

```
bool boost::safe_numerics::safe_compare::greater_than_equal(const T & lhs,const U & rhs)
```

AST · строки 102–104

```
103 Возвращает ! less_than(lhs, rhs)
```

<a id="sym-1743900"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 111 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke(const T & t,const U & u)
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 111–113

```
112 Возвращает t == u
```

<a id="sym-1743901"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 120 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke(const T & t,const U & u)
```

AST · строки 120–130

```
121 Возвращает (u < 0) ? false : equal<false, false>::invoke( t, static_cast<const typename make_unsigned<U>::type &>(u) )
```

<a id="sym-1743902"></a>

## boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 136 · function

```
bool boost::safe_numerics::safe_compare::safe_compare_detail::equal::invoke(const T & t,const U & u)
```

AST · строки 136–146

```
137 Возвращает (t < 0) ? false : equal<false, false>::invoke( static_cast<const typename make_unsigned<T>::type &>(t), u )
```

<a id="sym-1743903"></a>

## boost::safe_numerics::safe_compare::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 155 · function

```
std::enable_if<std::is_integral<T>::value && std::is_integral<U>::value,bool>::type  boost::safe_numerics::safe_compare::equal(const T & lhs,const U & rhs)
```

AST · строки 155–160

```
156 Возвращает safe_compare_detail::equal< std::numeric_limits<T>::is_signed, std::numeric_limits<U>::is_signed >:: invoke(lhs, rhs)
```

<a id="sym-1743904"></a>

## boost::safe_numerics::safe_compare::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 167 · function

```
std::enable_if<std::is_floating_point<T>::value && std::is_floating_point<U>::value,bool>::type  boost::safe_numerics::safe_compare::equal(const T & lhs,const U & rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 167–169

```
168 Возвращает lhs == rhs
```

<a id="sym-1743905"></a>

## boost::safe_numerics::safe_compare::not_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_compare.hpp, строка 172 · function

```
bool boost::safe_numerics::safe_compare::not_equal(const T & lhs,const U & rhs)
```

AST · строки 172–174

```
173 Возвращает ! equal(lhs, rhs)
```

<a id="sym-1743906"></a>

## boost::safe_numerics::base_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 44 · function

```
T boost::safe_numerics::base_value(const safe_literal_impl<T,N,P,E> &)
```

AST · строки 44–48

```
47 Возвращает N
```

<a id="sym-1743907"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 51 · function

```
std::basic_ostream<CharT,Traits> & boost::safe_numerics::operator <<(std::basic_ostream<CharT,Traits> & os,const safe_literal_impl<T,N,P,E> &)
```

Границы Ctags · строки 51–63

```
55 Возвращает os << ( (std::is_same<T, signed char>::value || std::is_same<T, unsigned char>::value ) ? static_cast<int>(N) : N )
```

<a id="sym-1743908"></a>

## boost::safe_numerics::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 72 · function

```
std::basic_ostream<CharT,Traits> & boost::safe_numerics::operator <<(std::basic_ostream<CharT,Traits> & os,const safe_literal_impl &)
```

AST · строки 72–85

```
76 Возвращает os << ( (::std::is_same<T, signed char>::value || ::std::is_same<T, unsigned char>::value || ::std::is_same<T, wchar_t>::value ) ? static_cast<int>(N) : N )
```

<a id="sym-1743909"></a>

## boost::safe_numerics::safe_literal_impl::safe_literal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 92 · function

```
boost::safe_numerics::safe_literal_impl::safe_literal_impl()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1743910"></a>

## boost::safe_numerics::safe_literal_impl::operator R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 106 · function

```
boost::safe_numerics::safe_literal_impl::operator R() const
```

Границы Ctags · строки 106–122

```
108 Ветка препроцессора — #if 1
109   Объявляет — constexpr const interval<R> r_interval;
110   Операция — static_assert( ! r_interval.excludes(N), "safe type cannot be constructed with this type" );
116 Возвращает validate_detail< R, std::numeric_limits<R>::min(), std::numeric_limits<R>::max(), E >::return_value(*this)
```

<a id="sym-1743911"></a>

## boost::safe_numerics::safe_literal_impl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 125 · function

```
safe_literal_impl<T,N,P,E> boost::safe_numerics::safe_literal_impl::operator +() const
```

AST · строки 125–127

```
126 Возвращает safe_literal_impl<T, N, P, E>()
```

<a id="sym-1743912"></a>

## boost::safe_numerics::safe_literal_impl::minus_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 143 · function

```
auto boost::safe_numerics::safe_literal_impl::minus_helper() const
```

AST · строки 143–145

```
144 Возвращает safe_literal_impl<Tx, -N, P, E>()
```

<a id="sym-1743913"></a>

## boost::safe_numerics::safe_literal_impl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 147 · function

```
auto boost::safe_numerics::safe_literal_impl::operator -() const
```

AST · строки 147–149

```
148 Возвращает minus_helper<T, N>()
```

<a id="sym-1743914"></a>

## boost::safe_numerics::safe_literal_impl::not_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 162 · function

```
auto boost::safe_numerics::safe_literal_impl::not_helper() const
```

AST · строки 162–164

```
163 Возвращает safe_literal_impl<Tx, ~N, P, E>()
```

<a id="sym-1743915"></a>

## boost::safe_numerics::safe_literal_impl::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 166 · function

```
auto boost::safe_numerics::safe_literal_impl::operator ~() const
```

AST · строки 166–168

```
167 Возвращает not_helper<T, N>()
```

<a id="sym-1743916"></a>

## boost::safe_numerics::make_safe_literal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 205 · function

```
auto boost::safe_numerics::make_safe_literal_impl()
```

AST · строки 205–207

```
206 Возвращает boost::safe_numerics::safe_signed_literal<N, P, E>()
```

<a id="sym-1743917"></a>

## boost::safe_numerics::make_safe_literal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 219 · function

```
auto boost::safe_numerics::make_safe_literal_impl()
```

AST · строки 219–221

```
220 Возвращает boost::safe_numerics::safe_unsigned_literal<N, P, E>()
```

<a id="sym-1743918"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 247 · function

```
SL std::numeric_limits::lowest()
```

Возвращает результат SL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает SL()
```

<a id="sym-1743919"></a>

## std::numeric_limits::min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 250 · function

```
SL std::numeric_limits::min()
```

Возвращает результат SL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает SL()
```

<a id="sym-1743920"></a>

## std::numeric_limits::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/safe_integer_literal.hpp, строка 253 · function

```
SL std::numeric_limits::max()
```

Возвращает результат SL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает SL()
```

<a id="sym-1743921"></a>

## boost::safe_numerics::utility::static_test::static_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 53 · function

```
boost::safe_numerics::utility::static_test::static_test()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1743922"></a>

## boost::safe_numerics::utility::ilog2_detail::ilog2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 113 · function

```
unsigned int boost::safe_numerics::utility::ilog2_detail::ilog2(const typename boost::uint_t<N>::exact & t)
```

AST · строки 113–118

```
114 Операция — using half_type = typename boost::uint_t<N/2>::exact;
115 Объявляет — const half_type upper_half = static_cast<half_type>(t >> N/2);
116 Объявляет — const half_type lower_half = static_cast<half_type>(t);
117 Возвращает upper_half == 0 ? ilog2<N/2>(lower_half) : N/2 + ilog2<N/2>(upper_half)
```

<a id="sym-1743923"></a>

## boost::safe_numerics::utility::ilog2_detail::ilog2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 120 · function

```
unsigned int boost::safe_numerics::utility::ilog2_detail::ilog2(const typename boost::uint_t<8>::exact & t)
```

AST · строки 120–128

```
121 Операция — #define LT(n) n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n
122 Объявляет — const char LogTable256[256] = { static_cast<char>(-1), 0, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, LT(4), LT(5), LT(5), LT(6), LT(6), LT(6), LT(6), LT(7), LT(7), LT(7), LT(7), LT(7), LT(7), LT(7), LT(7) };
127 Возвращает LogTable256[t]
```

<a id="sym-1743924"></a>

## boost::safe_numerics::utility::ilog2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 133 · function

```
unsigned int boost::safe_numerics::utility::ilog2(const T & t)
```

AST · строки 133–145

```
136 Если (t == 0)
137   Возвращает 0
138 Возвращает ilog2_detail::ilog2<bits_type<T>::value>( static_cast< typename boost::uint_t< bits_type<T>::value >::least >(t) )
```

<a id="sym-1743925"></a>

## boost::safe_numerics::utility::significant_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 150 · function

```
unsigned int boost::safe_numerics::utility::significant_bits(const T & t)
```

AST · строки 150–152

```
151 Возвращает 1 + ((t < 0) ? ilog2(~t) : ilog2(t))
```

<a id="sym-1743926"></a>

## boost::safe_numerics::utility::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 179 · function

```
T boost::safe_numerics::utility::max(const T & lhs,const T & rhs)
```

AST · строки 179–184

```
183 Возвращает lhs > rhs ? lhs : rhs
```

<a id="sym-1743927"></a>

## boost::safe_numerics::utility::minmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 218 · function

```
std::pair<T,T> boost::safe_numerics::utility::minmax(const std::initializer_list<T> & l)
```

AST · строки 218–230

```
219 Вызывает assert(l.size() > 0)
220 Объявляет — const T * minimum = l.begin();
221 Объявляет — const T * maximum = l.begin();
222 Цикл — for(const T * i = l.begin(); i != l.end(); ++i)
223   Если (*i < * minimum)
224     Записывает в minimum значение i
225   Иначе
226     Если (* maximum < *i)
227       Записывает в maximum значение i
229 Возвращает std::pair<T, T>{* minimum, * maximum}
```

<a id="sym-1743928"></a>

## boost::safe_numerics::utility::round_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/safe_numerics/utility.hpp, строка 239 · function

```
T boost::safe_numerics::utility::round_out(const T & t)
```

AST · строки 239–252

```
240 Если (t >= 0)
241   Объявляет — const std::uint8_t sb = utility::significant_bits(t);
242   Возвращает (sb < sizeof(T) * 8) ? ((T)1 << sb) - 1 : std::numeric_limits<T>::max()
246 Иначе
247   Объявляет — const std::uint8_t sb = utility::significant_bits(~t);
248   Возвращает (sb < sizeof(T) * 8) ? ~(((T)1 << sb) - 1) : std::numeric_limits<T>::min()
```

<a id="sym-1743929"></a>

## boost::scope::defer_guard::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 66 · function

```
boost::scope::defer_guard::data::data(F && func,std::true_type)
```

AST · строки 66–69

```
66 Инициализирует — : m_func(static_cast< F&& >(func))
68 Пустое тело функции.
```

<a id="sym-1743930"></a>

## boost::scope::defer_guard::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 72 · function

```
boost::scope::defer_guard::data::data(F && func,std::false_type)
```

Передаёт управление func без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 72–79

```
78 Вызывает func()
```

<a id="sym-1743931"></a>

## boost::scope::defer_guard::defer_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 113 · function

```
boost::scope::defer_guard::defer_guard(F && func)
```

AST · строки 113–127

```
120 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< F, Func >::type >(func), typename std::is_nothrow_constructible< Func, typename detail::move_or_copy_construct_ref< F, Func >::type >::type() )
126 Пустое тело функции.
```

<a id="sym-1743932"></a>

## boost::scope::defer_guard::defer_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 129 · prototype

```
boost::scope::defer_guard::defer_guard(defer_guard const &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1743933"></a>

## boost::scope::defer_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 130 · prototype

```
defer_guard & boost::scope::defer_guard::operator =(defer_guard const &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1743934"></a>

## boost::scope::defer_guard::~defer_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 137 · function

```
boost::scope::defer_guard::~defer_guard()
```

Передаёт управление m_data.m_func без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает m_data.m_func()
```

<a id="sym-1743935"></a>

## boost::scope::defer_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/defer.hpp, строка 145 · prototype

```
boost::scope::defer_guard(Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743936"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 44 · function

```
boost::scope::detail::compact_storage::compact_storage(Args &&...args)
```

AST · строки 44–47

```
44 Инициализирует — : T(static_cast< Args&& >(args)...)
46 Пустое тело функции.
```

<a id="sym-1743937"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 49 · prototype

```
boost::scope::detail::compact_storage::compact_storage(compact_storage &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743938"></a>

## boost::scope::detail::compact_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 50 · prototype

```
compact_storage & boost::scope::detail::compact_storage::operator =(compact_storage &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743939"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 52 · prototype

```
boost::scope::detail::compact_storage::compact_storage(compact_storage const &)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743940"></a>

## boost::scope::detail::compact_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 53 · prototype

```
compact_storage & boost::scope::detail::compact_storage::operator =(compact_storage const &)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743941"></a>

## boost::scope::detail::compact_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 55 · function

```
T & boost::scope::detail::compact_storage::get()
```

Границы Ctags · строки 55–58

```
57 Возвращает *static_cast< T* >(this)
```

<a id="sym-1743942"></a>

## boost::scope::detail::compact_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 60 · function

```
T const & boost::scope::detail::compact_storage::get() const
```

Границы Ctags · строки 60–63

```
62 Возвращает *static_cast< const T* >(this)
```

<a id="sym-1743943"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 74 · function

```
boost::scope::detail::compact_storage::compact_storage(Args &&...args)
```

AST · строки 74–77

```
74 Инициализирует — : m_data(static_cast< Args&& >(args)...)
76 Пустое тело функции.
```

<a id="sym-1743944"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 79 · prototype

```
boost::scope::detail::compact_storage::compact_storage(compact_storage &&)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743945"></a>

## boost::scope::detail::compact_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 80 · prototype

```
compact_storage & boost::scope::detail::compact_storage::operator =(compact_storage &&)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743946"></a>

## boost::scope::detail::compact_storage::compact_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 82 · prototype

```
boost::scope::detail::compact_storage::compact_storage(compact_storage const &)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1743947"></a>

## boost::scope::detail::compact_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 83 · prototype

```
compact_storage & boost::scope::detail::compact_storage::operator =(compact_storage const &)
```

Явное объявление · строки 83–83

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1743948"></a>

## boost::scope::detail::compact_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 85 · function

```
T & boost::scope::detail::compact_storage::get()
```

Границы Ctags · строки 85–88

```
87 Возвращает m_data
```

<a id="sym-1743949"></a>

## boost::scope::detail::compact_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/compact_storage.hpp, строка 90 · function

```
T const & boost::scope::detail::compact_storage::get() const
```

Границы Ctags · строки 90–93

```
92 Возвращает m_data
```

<a id="sym-1743950"></a>

## boost::scope::detail::is_invocable_impl::_check_invocable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/type_traits/is_invocable.hpp, строка 48 · prototype

```
std::true_type boost::scope::detail::is_invocable_impl::_check_invocable(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743951"></a>

## boost::scope::detail::is_invocable_impl::_check_invocable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/detail/type_traits/is_invocable.hpp, строка 49 · prototype

```
std::false_type boost::scope::detail::is_invocable_impl::_check_invocable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743952"></a>

## boost::scope::error_code_checker::error_code_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/error_code_checker.hpp, строка 69 · function

```
boost::scope::error_code_checker::error_code_checker(ErrorCode & ec)
```

AST · строки 69–72

```
69 Инициализирует — : m_error_code(boost::addressof(ec))
71 Пустое тело функции.
```

<a id="sym-1743953"></a>

## boost::scope::error_code_checker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/error_code_checker.hpp, строка 81 · function

```
result_type boost::scope::error_code_checker::operator ()() const
```

AST · строки 81–84

```
83 Возвращает !!(*m_error_code)
```

<a id="sym-1743954"></a>

## boost::scope::check_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/error_code_checker.hpp, строка 93 · function

```
error_code_checker<ErrorCode> boost::scope::check_error_code(ErrorCode & ec)
```

AST · строки 93–96

```
95 Возвращает error_code_checker< ErrorCode >(ec)
```

<a id="sym-1743955"></a>

## boost::scope::exception_checker::exception_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/exception_checker.hpp, строка 66 · function

```
boost::scope::exception_checker::exception_checker()
```

AST · строки 66–69

```
66 Инициализирует — : m_uncaught_count(boost::core::uncaught_exceptions())
68 Пустое тело функции.
```

<a id="sym-1743956"></a>

## boost::scope::exception_checker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/exception_checker.hpp, строка 80 · function

```
result_type boost::scope::exception_checker::operator ()() const
```

AST · строки 80–88

```
82 Объявляет — const unsigned int uncaught_count = boost::core::uncaught_exceptions();
86 Вызывает BOOST_ASSERT((uncaught_count - m_uncaught_count) <= 1u)
87 Возвращает uncaught_count > m_uncaught_count
```

<a id="sym-1743957"></a>

## boost::scope::check_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/exception_checker.hpp, строка 96 · function

```
exception_checker boost::scope::check_exception()
```

Возвращает результат exception_checker без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает exception_checker()
```

<a id="sym-1743958"></a>

## boost::scope::fd_deleter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/fd_deleter.hpp, строка 44 · function

```
result_type boost::scope::fd_deleter::operator () (int fd) const
```

AST · строки 44–74

```
46 Ветка препроцессора — #if !defined(BOOST_WINDOWS)
47   Ветка препроцессора — #if defined(hpux) || defined(_hpux) || defined(__hpux)
55     Объявляет — int res;
56     Цикл с условием — while (true)
58       Записывает в res значение ::close(fd)
59       Если (BOOST_UNLIKELY(res < 0))
61         Объявляет — int err = errno;
62         Если (err == EINTR)
63           Переходит к следующей итерации — continue;
66       Выходит из ближайшего цикла или switch — break;
68     Ветка препроцессора — #else
69       Вызывает ::close(fd)
71   Ветка препроцессора — #else // !defined(BOOST_WINDOWS)
72     Вызывает ::_close(fd)
```

<a id="sym-1743959"></a>

## boost::scope::fd_resource_traits::make_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/fd_resource_traits.hpp, строка 32 · function

```
int boost::scope::fd_resource_traits::make_default()
```

AST · строки 32–35

```
34 Возвращает -1
```

<a id="sym-1743960"></a>

## boost::scope::fd_resource_traits::is_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/fd_resource_traits.hpp, строка 38 · function

```
bool boost::scope::fd_resource_traits::is_allocated(int fd)
```

Результат определяет оператор >= для левого операнда fd и правого операнда 0.

AST · строки 38–41

```
40 Возвращает fd >= 0
```

<a id="sym-1743961"></a>

## boost::scope::detail::init_guard::init_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 54 · function

```
boost::scope::detail::init_guard::init_guard(Func & func,Cond & cond,bool active)
```

AST · строки 54–59

```
54 Инициализирует — : m_func(func), m_cond(cond), m_active(active)
58 Пустое тело функции.
```

<a id="sym-1743962"></a>

## boost::scope::detail::init_guard::init_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 61 · prototype

```
boost::scope::detail::init_guard::init_guard(init_guard const &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1743963"></a>

## boost::scope::detail::init_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 62 · prototype

```
init_guard & boost::scope::detail::init_guard::operator =(init_guard const &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1743964"></a>

## boost::scope::detail::init_guard::~init_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 64 · function

```
boost::scope::detail::init_guard::~init_guard()
```

AST · строки 64–72

```
70 Если (m_active && m_cond())
71   Вызывает m_func()
```

<a id="sym-1743965"></a>

## boost::scope::detail::init_guard::get_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 74 · function

```
Func && boost::scope::detail::init_guard::get_func()
```

Границы Ctags · строки 74–77

```
76 Возвращает static_cast< Func&& >(m_func)
```

<a id="sym-1743966"></a>

## boost::scope::detail::init_guard::get_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 79 · function

```
Cond && boost::scope::detail::init_guard::get_cond()
```

Границы Ctags · строки 79–82

```
81 Возвращает static_cast< Cond&& >(m_cond)
```

<a id="sym-1743967"></a>

## boost::scope::detail::init_guard::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 84 · function

```
void boost::scope::detail::init_guard::deactivate()
```

Выполняет присваивание m_active из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в m_active значение false
```

<a id="sym-1743968"></a>

## boost::scope::always_true::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 109 · function

```
result_type boost::scope::always_true::operator ()() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1743969"></a>

## boost::scope::scope_exit::func_holder::func_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 165 · function

```
boost::scope::scope_exit::func_holder::func_holder(F && func,C && cond,bool active,std::true_type)
```

AST · строки 165–168

```
165 Инициализирует — : func_base(static_cast< F&& >(func))
167 Пустое тело функции.
```

<a id="sym-1743970"></a>

## boost::scope::scope_exit::func_holder::func_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 175 · function

```
boost::scope::scope_exit::func_holder::func_holder(F && func,C && cond,bool active,std::false_type)
```

AST · строки 175–178

```
175 Инициализирует — : func_holder(detail::init_guard< F, C >(func, cond, active))
177 Пустое тело функции.
```

<a id="sym-1743971"></a>

## boost::scope::scope_exit::func_holder::func_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 182 · function

```
boost::scope::scope_exit::func_holder::func_holder(detail::init_guard<F,C> && init)
```

AST · строки 182–186

```
182 Инициализирует — : func_base(init.get_func())
185 Вызывает init.deactivate()
```

<a id="sym-1743972"></a>

## boost::scope::scope_exit::cond_holder::cond_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 198 · function

```
boost::scope::scope_exit::cond_holder::cond_holder(C && cond,Func & func,bool active,std::true_type)
```

AST · строки 198–201

```
198 Инициализирует — : cond_base(static_cast< C&& >(cond))
200 Пустое тело функции.
```

<a id="sym-1743973"></a>

## boost::scope::scope_exit::cond_holder::cond_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 207 · function

```
boost::scope::scope_exit::cond_holder::cond_holder(C && cond,Func & func,bool active,std::false_type)
```

AST · строки 207–210

```
207 Инициализирует — : cond_holder(detail::init_guard< Func&, C >(func, cond, active))
209 Пустое тело функции.
```

<a id="sym-1743974"></a>

## boost::scope::scope_exit::cond_holder::cond_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 214 · function

```
boost::scope::scope_exit::cond_holder::cond_holder(detail::init_guard<Func &,C> && init)
```

AST · строки 214–218

```
214 Инициализирует — : cond_base(init.get_cond())
217 Вызывает init.deactivate()
```

<a id="sym-1743975"></a>

## boost::scope::scope_exit::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 235 · function

```
boost::scope::scope_exit::data::data(F && func,C && cond,bool active)
```

AST · строки 235–241

```
236 Инициализирует — : func_holder(static_cast< F&& >(func), static_cast< C&& >(cond), active, typename std::is_nothrow_constructible< Func, F >::type()), cond_holder(static_cast< C&& >(cond), func_holder::get(), active, typename std::is_nothrow_constructible< Cond, C >::type()), m_active(active)
240 Пустое тело функции.
```

<a id="sym-1743976"></a>

## boost::scope::scope_exit::data::get_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 243 · function

```
Func & boost::scope::scope_exit::data::get_func()
```

Возвращает результат func_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–246

```
245 Возвращает func_holder::get()
```

<a id="sym-1743977"></a>

## boost::scope::scope_exit::data::get_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 248 · function

```
Func const & boost::scope::scope_exit::data::get_func() const
```

Возвращает результат func_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–251

```
250 Возвращает func_holder::get()
```

<a id="sym-1743978"></a>

## boost::scope::scope_exit::data::get_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 253 · function

```
Cond & boost::scope::scope_exit::data::get_cond()
```

Возвращает результат cond_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–256

```
255 Возвращает cond_holder::get()
```

<a id="sym-1743979"></a>

## boost::scope::scope_exit::data::get_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 258 · function

```
Cond const & boost::scope::scope_exit::data::get_cond() const
```

Возвращает результат cond_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–261

```
260 Возвращает cond_holder::get()
```

<a id="sym-1743980"></a>

## boost::scope::scope_exit::data::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 263 · function

```
bool boost::scope::scope_exit::data::deactivate()
```

AST · строки 263–268

```
265 Объявляет — bool active = m_active;
266 Записывает в m_active значение false
267 Возвращает active
```

<a id="sym-1743981"></a>

## boost::scope::scope_exit::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 310 · function

```
boost::scope::scope_exit::scope_exit(F && func,bool active=true)
```

AST · строки 310–326

```
318 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< F, Func >::type >(func), static_cast< typename detail::move_or_copy_construct_ref< Cond >::type >(Cond()), active )
325 Пустое тело функции.
```

<a id="sym-1743982"></a>

## boost::scope::scope_exit::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 364 · function

```
boost::scope::scope_exit::scope_exit(F && func,C && cond,bool active=true)
```

AST · строки 364–380

```
372 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< F, Func >::type >(func), static_cast< typename detail::move_or_copy_construct_ref< C, Cond >::type >(cond), active )
379 Пустое тело функции.
```

<a id="sym-1743983"></a>

## boost::scope::scope_exit::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 416 · function

```
boost::scope::scope_exit::scope_exit(scope_exit && that)
```

AST · строки 416–432

```
424 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< Func >::type >(that.m_data.get_func()), static_cast< typename detail::move_or_copy_construct_ref< Cond >::type >(that.m_data.get_cond()), that.m_data.deactivate() )
431 Пустое тело функции.
```

<a id="sym-1743984"></a>

## boost::scope::scope_exit::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 434 · prototype

```
scope_exit & boost::scope::scope_exit::operator =(scope_exit &&)
```

Явное объявление · строки 434–434

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1743985"></a>

## boost::scope::scope_exit::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 436 · prototype

```
boost::scope::scope_exit::scope_exit(scope_exit const &)
```

Явное объявление · строки 436–436

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1743986"></a>

## boost::scope::scope_exit::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 437 · prototype

```
scope_exit & boost::scope::scope_exit::operator =(scope_exit const &)
```

Явное объявление · строки 437–437

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1743987"></a>

## boost::scope::scope_exit::~scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 445 · function

```
boost::scope::scope_exit::~scope_exit()
```

AST · строки 445–455

```
453 Если (BOOST_LIKELY(m_data.m_active && m_data.get_cond()()))
454   Вызывает m_data.get_func()()
```

<a id="sym-1743988"></a>

## boost::scope::scope_exit::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 464 · function

```
bool boost::scope::scope_exit::active() const
```

AST · строки 464–467

```
466 Возвращает m_data.m_active
```

<a id="sym-1743989"></a>

## boost::scope::scope_exit::set_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 478 · function

```
void boost::scope::scope_exit::set_active(bool active)
```

Выполняет присваивание m_data.m_active из active. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–481

```
480 Записывает в m_data.m_active значение active
```

<a id="sym-1743990"></a>

## boost::scope::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 486 · prototype

```
boost::scope::scope_exit(Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743991"></a>

## boost::scope::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 489 · prototype

```
boost::scope::scope_exit(Func,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743992"></a>

## boost::scope::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 492 · prototype

```
boost::scope::scope_exit(Func,Cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743993"></a>

## boost::scope::scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 495 · prototype

```
boost::scope::scope_exit(Func,Cond,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1743994"></a>

## boost::scope::make_scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 508 · function

```
scope_exit<typename std::decay<F>::type> boost::scope::make_scope_exit(F && func,bool active=true)
```

AST · строки 508–516

```
515 Возвращает scope_exit< typename std::decay< F >::type >(static_cast< F&& >(func), active)
```

<a id="sym-1743995"></a>

## boost::scope::make_scope_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_exit.hpp, строка 544 · function

```
boost::scope::make_scope_exit(F && func,C && cond,bool active=true)
```

AST · строки 544–553

```
552 Возвращает scope_exit< typename std::decay< F >::type, typename std::decay< C >::type >(static_cast< F&& >(func), static_cast< C&& >(cond), active)
```

<a id="sym-1743996"></a>

## boost::scope::scope_fail::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 105 · function

```
boost::scope::scope_fail::scope_fail(F && func,bool active=true)
```

AST · строки 105–109

```
106 Инициализирует — : base_type(static_cast< F&& >(func), active)
108 Пустое тело функции.
```

<a id="sym-1743997"></a>

## boost::scope::scope_fail::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 139 · function

```
boost::scope::scope_fail::scope_fail(F && func,C && cond,bool active=true)
```

AST · строки 139–143

```
140 Инициализирует — : base_type(static_cast< F&& >(func), static_cast< C&& >(cond), active)
142 Пустое тело функции.
```

<a id="sym-1743998"></a>

## boost::scope::scope_fail::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 174 · function

```
boost::scope::scope_fail::scope_fail(scope_fail && that)
```

AST · строки 174–178

```
175 Инициализирует — : base_type(static_cast< base_type&& >(that))
177 Пустое тело функции.
```

<a id="sym-1743999"></a>

## boost::scope::scope_fail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 180 · prototype

```
scope_fail & boost::scope::scope_fail::operator =(scope_fail &&)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744000"></a>

## boost::scope::scope_fail::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 182 · prototype

```
boost::scope::scope_fail::scope_fail(scope_fail const &)
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

