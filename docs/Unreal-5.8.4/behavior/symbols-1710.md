# Записи 1709001–1710000

[По модулям](README.md) · [Предыдущий том](symbols-1709.md) · [Следующий том](symbols-1711.md)

<a id="sym-1709001"></a>

## boost::numeric::ublas::matrix_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1376 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_norm_inf::apply(const matrix_expression<E> & e)
```

AST · строки 1376–1391

```
1377 Объявляет — real_type t = real_type ();
1378 Операция — typedef typename E::size_type matrix_size_type;
1379 Объявляет — matrix_size_type size1 (e ().size1 ());
1380 Цикл — for (matrix_size_type i = 0; i < size1; ++ i)
1381   Объявляет — real_type u = real_type ();
1382   Объявляет — matrix_size_type size2 (e ().size2 ());
1383   Цикл — for (matrix_size_type j = 0; j < size2; ++ j)
1384     Объявляет — real_type v (type_traits<value_type>::norm_inf (e () (i, j)));
1385     Обновляет u операцией += с v
1387   Если (u > t)
1388     Записывает в t значение u
1390 Возвращает t
```

<a id="sym-1709002"></a>

## boost::numeric::ublas::basic_row_major::storage_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1408 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::storage_size(size_type size_i,size_type size_j)
```

AST · строки 1408–1412

```
1410 Вызывает BOOST_UBLAS_CHECK (size_j == 0 || size_i <= (std::numeric_limits<size_type>::max) () / size_j, bad_size ())
1411 Возвращает size_i * size_j
```

<a id="sym-1709003"></a>

## boost::numeric::ublas::basic_row_major::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1417 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1417–1424

```
1418 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1419 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1420 Вызывает detail::ignore_unused_variable_warning(size_i)
1422 Вызывает BOOST_UBLAS_CHECK (i <= ((std::numeric_limits<size_type>::max) () - j) / size_j, bad_index ())
1423 Возвращает i * size_j + j
```

<a id="sym-1709004"></a>

## boost::numeric::ublas::basic_row_major::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::address(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1427–1434

```
1428 Вызывает BOOST_UBLAS_CHECK (i <= size_i, bad_index ())
1429 Вызывает BOOST_UBLAS_CHECK (j <= size_j, bad_index ())
1431 Вызывает BOOST_UBLAS_CHECK (size_j == 0 || i <= ((std::numeric_limits<size_type>::max) () - j) / size_j, bad_index ())
1432 Вызывает detail::ignore_unused_variable_warning(size_i)
1433 Возвращает i * size_j + j
```

<a id="sym-1709005"></a>

## boost::numeric::ublas::basic_row_major::distance_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1439 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::basic_row_major::distance_i(difference_type k,size_type,size_type size_j)
```

AST · строки 1439–1441

```
1440 Возвращает size_j != 0 ? k / size_j : 0
```

<a id="sym-1709006"></a>

## boost::numeric::ublas::basic_row_major::distance_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1444 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::basic_row_major::distance_j(difference_type k,size_type,size_type)
```

AST · строки 1444–1446

```
1445 Возвращает k
```

<a id="sym-1709007"></a>

## boost::numeric::ublas::basic_row_major::index_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1449 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::index_i(difference_type k,size_type,size_type size_j)
```

AST · строки 1449–1451

```
1450 Возвращает size_j != 0 ? k / size_j : 0
```

<a id="sym-1709008"></a>

## boost::numeric::ublas::basic_row_major::index_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1454 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::index_j(difference_type k,size_type,size_type size_j)
```

AST · строки 1454–1456

```
1455 Возвращает size_j != 0 ? k % size_j : 0
```

<a id="sym-1709009"></a>

## boost::numeric::ublas::basic_row_major::fast_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1459 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_row_major::fast_i()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1459–1461

```
1460 Возвращает false
```

<a id="sym-1709010"></a>

## boost::numeric::ublas::basic_row_major::fast_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1464 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_row_major::fast_j()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1464–1466

```
1465 Возвращает true
```

<a id="sym-1709011"></a>

## boost::numeric::ublas::basic_row_major::increment_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1472 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::increment_i(I & it,size_type,size_type size_j)
```

AST · строки 1472–1474

```
1473 Обновляет it операцией += с size_j
```

<a id="sym-1709012"></a>

## boost::numeric::ublas::basic_row_major::increment_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1478 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::increment_i(I & it,difference_type n,size_type,size_type size_j)
```

AST · строки 1478–1480

```
1479 Обновляет it операцией += с n * size_j
```

<a id="sym-1709013"></a>

## boost::numeric::ublas::basic_row_major::decrement_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1484 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::decrement_i(I & it,size_type,size_type size_j)
```

AST · строки 1484–1486

```
1485 Обновляет it операцией -= с size_j
```

<a id="sym-1709014"></a>

## boost::numeric::ublas::basic_row_major::decrement_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1490 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::decrement_i(I & it,difference_type n,size_type,size_type size_j)
```

AST · строки 1490–1492

```
1491 Обновляет it операцией -= с n * size_j
```

<a id="sym-1709015"></a>

## boost::numeric::ublas::basic_row_major::increment_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1496 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::increment_j(I & it,size_type,size_type)
```

AST · строки 1496–1498

```
1497 Операция — ++ it
```

<a id="sym-1709016"></a>

## boost::numeric::ublas::basic_row_major::increment_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1502 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::increment_j(I & it,difference_type n,size_type,size_type)
```

AST · строки 1502–1504

```
1503 Обновляет it операцией += с n
```

<a id="sym-1709017"></a>

## boost::numeric::ublas::basic_row_major::decrement_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1508 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::decrement_j(I & it,size_type,size_type)
```

AST · строки 1508–1510

```
1509 Операция — -- it
```

<a id="sym-1709018"></a>

## boost::numeric::ublas::basic_row_major::decrement_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1514 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_row_major::decrement_j(I & it,difference_type n,size_type,size_type)
```

AST · строки 1514–1516

```
1515 Обновляет it операцией -= с n
```

<a id="sym-1709019"></a>

## boost::numeric::ublas::basic_row_major::triangular_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1521 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::triangular_size(size_type size_i,size_type size_j)
```

AST · строки 1521–1526

```
1522 Объявляет — size_type size = (std::max) (size_i, size_j);
1524 Вызывает BOOST_UBLAS_CHECK (size == 0 || size / 2 < (std::numeric_limits<size_type>::max) () / size /* +1/2 */, bad_size ())
1525 Возвращает ((size + 1) * size) / 2
```

<a id="sym-1709020"></a>

## boost::numeric::ublas::basic_row_major::lower_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1529 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::lower_element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1529–1539

```
1530 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1531 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1532 Вызывает BOOST_UBLAS_CHECK (i >= j, bad_index ())
1533 Вызывает detail::ignore_unused_variable_warning(size_i)
1534 Вызывает detail::ignore_unused_variable_warning(size_j)
1538 Возвращает ((i + 1) * i) / 2 + j
```

<a id="sym-1709021"></a>

## boost::numeric::ublas::basic_row_major::upper_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1542 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::upper_element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1542–1550

```
1543 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1544 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1545 Вызывает BOOST_UBLAS_CHECK (i <= j, bad_index ())
1549 Возвращает (i * (2 * (std::max) (size_i, size_j) - i + 1)) / 2 + j - i
```

<a id="sym-1709022"></a>

## boost::numeric::ublas::basic_row_major::index_M

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1555 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::index_M(size_type index1,size_type)
```

AST · строки 1555–1557

```
1556 Возвращает index1
```

<a id="sym-1709023"></a>

## boost::numeric::ublas::basic_row_major::index_m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1560 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::index_m(size_type,size_type index2)
```

AST · строки 1560–1562

```
1561 Возвращает index2
```

<a id="sym-1709024"></a>

## boost::numeric::ublas::basic_row_major::size_M

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1565 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::size_M(size_type size_i,size_type)
```

AST · строки 1565–1567

```
1566 Возвращает size_i
```

<a id="sym-1709025"></a>

## boost::numeric::ublas::basic_row_major::size_m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1570 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_row_major::size_m(size_type,size_type size_j)
```

AST · строки 1570–1572

```
1571 Возвращает size_j
```

<a id="sym-1709026"></a>

## boost::numeric::ublas::basic_column_major::storage_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1586 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::storage_size(size_type size_i,size_type size_j)
```

AST · строки 1586–1590

```
1588 Вызывает BOOST_UBLAS_CHECK (size_i == 0 || size_j <= (std::numeric_limits<size_type>::max) () / size_i, bad_size ())
1589 Возвращает size_i * size_j
```

<a id="sym-1709027"></a>

## boost::numeric::ublas::basic_column_major::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1595 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1595–1602

```
1596 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1597 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1598 Вызывает detail::ignore_unused_variable_warning(size_j)
1600 Вызывает BOOST_UBLAS_CHECK (j <= ((std::numeric_limits<size_type>::max) () - i) / size_i, bad_index ())
1601 Возвращает i + j * size_i
```

<a id="sym-1709028"></a>

## boost::numeric::ublas::basic_column_major::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1605 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::address(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1605–1612

```
1606 Вызывает BOOST_UBLAS_CHECK (i <= size_i, bad_index ())
1607 Вызывает BOOST_UBLAS_CHECK (j <= size_j, bad_index ())
1608 Вызывает detail::ignore_unused_variable_warning(size_j)
1610 Вызывает BOOST_UBLAS_CHECK (size_i == 0 || j <= ((std::numeric_limits<size_type>::max) () - i) / size_i, bad_index ())
1611 Возвращает i + j * size_i
```

<a id="sym-1709029"></a>

## boost::numeric::ublas::basic_column_major::distance_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1617 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::basic_column_major::distance_i(difference_type k,size_type,size_type)
```

AST · строки 1617–1619

```
1618 Возвращает k
```

<a id="sym-1709030"></a>

## boost::numeric::ublas::basic_column_major::distance_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1622 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::basic_column_major::distance_j(difference_type k,size_type size_i,size_type)
```

AST · строки 1622–1624

```
1623 Возвращает size_i != 0 ? k / size_i : 0
```

<a id="sym-1709031"></a>

## boost::numeric::ublas::basic_column_major::index_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1627 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::index_i(difference_type k,size_type size_i,size_type)
```

AST · строки 1627–1629

```
1628 Возвращает size_i != 0 ? k % size_i : 0
```

<a id="sym-1709032"></a>

## boost::numeric::ublas::basic_column_major::index_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1632 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::index_j(difference_type k,size_type size_i,size_type)
```

AST · строки 1632–1634

```
1633 Возвращает size_i != 0 ? k / size_i : 0
```

<a id="sym-1709033"></a>

## boost::numeric::ublas::basic_column_major::fast_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1637 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_column_major::fast_i()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1637–1639

```
1638 Возвращает true
```

<a id="sym-1709034"></a>

## boost::numeric::ublas::basic_column_major::fast_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1642 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_column_major::fast_j()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1642–1644

```
1643 Возвращает false
```

<a id="sym-1709035"></a>

## boost::numeric::ublas::basic_column_major::increment_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1650 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::increment_i(I & it,size_type,size_type)
```

AST · строки 1650–1652

```
1651 Операция — ++ it
```

<a id="sym-1709036"></a>

## boost::numeric::ublas::basic_column_major::increment_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1656 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::increment_i(I & it,difference_type n,size_type,size_type)
```

AST · строки 1656–1658

```
1657 Обновляет it операцией += с n
```

<a id="sym-1709037"></a>

## boost::numeric::ublas::basic_column_major::decrement_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1662 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::decrement_i(I & it,size_type,size_type)
```

AST · строки 1662–1664

```
1663 Операция — -- it
```

<a id="sym-1709038"></a>

## boost::numeric::ublas::basic_column_major::decrement_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1668 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::decrement_i(I & it,difference_type n,size_type,size_type)
```

AST · строки 1668–1670

```
1669 Обновляет it операцией -= с n
```

<a id="sym-1709039"></a>

## boost::numeric::ublas::basic_column_major::increment_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1674 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::increment_j(I & it,size_type size_i,size_type)
```

AST · строки 1674–1676

```
1675 Обновляет it операцией += с size_i
```

<a id="sym-1709040"></a>

## boost::numeric::ublas::basic_column_major::increment_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1680 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::increment_j(I & it,difference_type n,size_type size_i,size_type)
```

AST · строки 1680–1682

```
1681 Обновляет it операцией += с n * size_i
```

<a id="sym-1709041"></a>

## boost::numeric::ublas::basic_column_major::decrement_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::decrement_j(I & it,size_type size_i,size_type)
```

AST · строки 1686–1688

```
1687 Обновляет it операцией -= с size_i
```

<a id="sym-1709042"></a>

## boost::numeric::ublas::basic_column_major::decrement_j

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1692 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::basic_column_major::decrement_j(I & it,difference_type n,size_type size_i,size_type)
```

AST · строки 1692–1694

```
1693 Обновляет it операцией -= с n* size_i
```

<a id="sym-1709043"></a>

## boost::numeric::ublas::basic_column_major::triangular_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1699 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::triangular_size(size_type size_i,size_type size_j)
```

AST · строки 1699–1704

```
1700 Объявляет — size_type size = (std::max) (size_i, size_j);
1702 Вызывает BOOST_UBLAS_CHECK (size == 0 || size / 2 < (std::numeric_limits<size_type>::max) () / size /* +1/2 */, bad_size ())
1703 Возвращает ((size + 1) * size) / 2
```

<a id="sym-1709044"></a>

## boost::numeric::ublas::basic_column_major::lower_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1707 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::lower_element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1707–1715

```
1708 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1709 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1710 Вызывает BOOST_UBLAS_CHECK (i >= j, bad_index ())
1714 Возвращает i - j + (j * (2 * (std::max) (size_i, size_j) - j + 1)) / 2
```

<a id="sym-1709045"></a>

## boost::numeric::ublas::basic_column_major::upper_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1718 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::upper_element(size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1718–1727

```
1719 Вызывает BOOST_UBLAS_CHECK (i < size_i, bad_index ())
1720 Вызывает BOOST_UBLAS_CHECK (j < size_j, bad_index ())
1721 Вызывает BOOST_UBLAS_CHECK (i <= j, bad_index ())
1722 Вызывает boost::ignore_unused(size_i, size_j)
1726 Возвращает i + ((j + 1) * j) / 2
```

<a id="sym-1709046"></a>

## boost::numeric::ublas::basic_column_major::index_M

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1732 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::index_M(size_type,size_type index2)
```

AST · строки 1732–1734

```
1733 Возвращает index2
```

<a id="sym-1709047"></a>

## boost::numeric::ublas::basic_column_major::index_m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1737 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::index_m(size_type index1,size_type)
```

AST · строки 1737–1739

```
1738 Возвращает index1
```

<a id="sym-1709048"></a>

## boost::numeric::ublas::basic_column_major::size_M

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1742 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::size_M(size_type,size_type size_j)
```

AST · строки 1742–1744

```
1743 Возвращает size_j
```

<a id="sym-1709049"></a>

## boost::numeric::ublas::basic_column_major::size_m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1747 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_column_major::size_m(size_type size_i,size_type)
```

AST · строки 1747–1749

```
1748 Возвращает size_i
```

<a id="sym-1709050"></a>

## boost::numeric::ublas::basic_full::packed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1760 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_full::packed_size(L,size_type size_i,size_type size_j)
```

AST · строки 1760–1762

```
1761 Возвращает L::storage_size (size_i, size_j)
```

<a id="sym-1709051"></a>

## boost::numeric::ublas::basic_full::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1766 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_full::zero(size_type,size_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1766–1768

```
1767 Возвращает false
```

<a id="sym-1709052"></a>

## boost::numeric::ublas::basic_full::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1771 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_full::one(size_type,size_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1771–1773

```
1772 Возвращает false
```

<a id="sym-1709053"></a>

## boost::numeric::ublas::basic_full::other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1776 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_full::other(size_type,size_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1776–1778

```
1777 Возвращает true
```

<a id="sym-1709054"></a>

## boost::numeric::ublas::basic_full::restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1782 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_full::restrict1(size_type i,size_type)
```

AST · строки 1782–1784

```
1783 Возвращает i
```

<a id="sym-1709055"></a>

## boost::numeric::ublas::basic_full::restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1787 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_full::restrict2(size_type,size_type j)
```

AST · строки 1787–1789

```
1788 Возвращает j
```

<a id="sym-1709056"></a>

## boost::numeric::ublas::basic_full::mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1792 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_full::mutable_restrict1(size_type i,size_type)
```

AST · строки 1792–1794

```
1793 Возвращает i
```

<a id="sym-1709057"></a>

## boost::numeric::ublas::basic_full::mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1797 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_full::mutable_restrict2(size_type,size_type j)
```

AST · строки 1797–1799

```
1798 Возвращает j
```

<a id="sym-1709058"></a>

## boost::numeric::ublas::detail::transposed_structure::packed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1810 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::packed_size(LAYOUT l,size_type size_i,size_type size_j)
```

Возвращает результат L::packed_size с аргументами l, size_j, size_i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1810–1812

```
1811 Возвращает L::packed_size(l, size_j, size_i)
```

<a id="sym-1709059"></a>

## boost::numeric::ublas::detail::transposed_structure::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1816 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::transposed_structure::zero(size_type i,size_type j)
```

Возвращает результат L::zero с аргументами j, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1816–1818

```
1817 Возвращает L::zero(j, i)
```

<a id="sym-1709060"></a>

## boost::numeric::ublas::detail::transposed_structure::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1821 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::transposed_structure::one(size_type i,size_type j)
```

Возвращает результат L::one с аргументами j, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1821–1823

```
1822 Возвращает L::one(j, i)
```

<a id="sym-1709061"></a>

## boost::numeric::ublas::detail::transposed_structure::other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1826 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::transposed_structure::other(size_type i,size_type j)
```

Возвращает результат L::other с аргументами j, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1826–1828

```
1827 Возвращает L::other(j, i)
```

<a id="sym-1709062"></a>

## boost::numeric::ublas::detail::transposed_structure::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1832 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::element(LAYOUT,size_type i,size_type size_i,size_type j,size_type size_j)
```

AST с фрагментами · строки 1832–1834

```
1833 Возвращает L::element(typename LAYOUT::transposed_layout(), j, size_j, i, size_i)
```

<a id="sym-1709063"></a>

## boost::numeric::ublas::detail::transposed_structure::restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1838 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::restrict1(size_type i,size_type j,size_type size1,size_type size2)
```

Возвращает результат L::restrict2 с аргументами j, i, size2, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1838–1840

```
1839 Возвращает L::restrict2(j, i, size2, size1)
```

<a id="sym-1709064"></a>

## boost::numeric::ublas::detail::transposed_structure::restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1843 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::restrict2(size_type i,size_type j,size_type size1,size_type size2)
```

Возвращает результат L::restrict1 с аргументами j, i, size2, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1843–1845

```
1844 Возвращает L::restrict1(j, i, size2, size1)
```

<a id="sym-1709065"></a>

## boost::numeric::ublas::detail::transposed_structure::mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1848 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::mutable_restrict1(size_type i,size_type j,size_type size1,size_type size2)
```

Возвращает результат L::mutable_restrict2 с аргументами j, i, size2, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1850

```
1849 Возвращает L::mutable_restrict2(j, i, size2, size1)
```

<a id="sym-1709066"></a>

## boost::numeric::ublas::detail::transposed_structure::mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1853 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::mutable_restrict2(size_type i,size_type j,size_type size1,size_type size2)
```

Возвращает результат L::mutable_restrict1 с аргументами j, i, size2, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1853–1855

```
1854 Возвращает L::mutable_restrict1(j, i, size2, size1)
```

<a id="sym-1709067"></a>

## boost::numeric::ublas::detail::transposed_structure::global_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1859 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::global_restrict1(size_type index1,size_type size1,size_type index2,size_type size2)
```

Возвращает результат L::global_restrict2 с аргументами index2, size2, index1, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1859–1861

```
1860 Возвращает L::global_restrict2(index2, size2, index1, size1)
```

<a id="sym-1709068"></a>

## boost::numeric::ublas::detail::transposed_structure::global_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1864 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::global_restrict2(size_type index1,size_type size1,size_type index2,size_type size2)
```

Возвращает результат L::global_restrict1 с аргументами index2, size2, index1, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1864–1866

```
1865 Возвращает L::global_restrict1(index2, size2, index1, size1)
```

<a id="sym-1709069"></a>

## boost::numeric::ublas::detail::transposed_structure::global_mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1869 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::global_mutable_restrict1(size_type index1,size_type size1,size_type index2,size_type size2)
```

Возвращает результат L::global_mutable_restrict2 с аргументами index2, size2, index1, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1869–1871

```
1870 Возвращает L::global_mutable_restrict2(index2, size2, index1, size1)
```

<a id="sym-1709070"></a>

## boost::numeric::ublas::detail::transposed_structure::global_mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1874 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::detail::transposed_structure::global_mutable_restrict2(size_type index1,size_type size1,size_type index2,size_type size2)
```

Возвращает результат L::global_mutable_restrict1 с аргументами index2, size2, index1, size1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1874–1876

```
1875 Возвращает L::global_mutable_restrict1(index2, size2, index1, size1)
```

<a id="sym-1709071"></a>

## boost::numeric::ublas::basic_lower::packed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1888 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::packed_size(L,size_type size_i,size_type size_j)
```

AST · строки 1888–1890

```
1889 Возвращает L::triangular_size (size_i, size_j)
```

<a id="sym-1709072"></a>

## boost::numeric::ublas::basic_lower::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1894 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_lower::zero(size_type i,size_type j)
```

Результат определяет оператор > для левого операнда j и правого операнда i.

AST · строки 1894–1896

```
1895 Возвращает j > i
```

<a id="sym-1709073"></a>

## boost::numeric::ublas::basic_lower::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1899 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_lower::one(size_type,size_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1899–1901

```
1900 Возвращает false
```

<a id="sym-1709074"></a>

## boost::numeric::ublas::basic_lower::other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1904 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_lower::other(size_type i,size_type j)
```

Результат определяет оператор <= для левого операнда j и правого операнда i.

AST · строки 1904–1906

```
1905 Возвращает j <= i
```

<a id="sym-1709075"></a>

## boost::numeric::ublas::basic_lower::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1910 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::element(L,size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1910–1912

```
1911 Возвращает L::lower_element (i, size_i, j, size_j)
```

<a id="sym-1709076"></a>

## boost::numeric::ublas::basic_lower::restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1917 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::restrict1(size_type i,size_type j,size_type size1,size_type)
```

AST · строки 1917–1919

```
1918 Возвращает (std::max)(j, (std::min) (size1, i))
```

<a id="sym-1709077"></a>

## boost::numeric::ublas::basic_lower::restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1923 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::restrict2(size_type i,size_type j,size_type,size_type)
```

AST · строки 1923–1925

```
1924 Возвращает (std::max)(size_type(0), (std::min) (i+1, j))
```

<a id="sym-1709078"></a>

## boost::numeric::ublas::basic_lower::mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1929 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::mutable_restrict1(size_type i,size_type j,size_type size1,size_type)
```

AST · строки 1929–1931

```
1930 Возвращает (std::max)(j, (std::min) (size1, i))
```

<a id="sym-1709079"></a>

## boost::numeric::ublas::basic_lower::mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1935 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::mutable_restrict2(size_type i,size_type j,size_type,size_type)
```

AST · строки 1935–1937

```
1936 Возвращает (std::max)(size_type(0), (std::min) (i+1, j))
```

<a id="sym-1709080"></a>

## boost::numeric::ublas::basic_lower::global_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1942 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::global_restrict1(size_type index1,size_type size1,size_type,size_type)
```

AST · строки 1942–1944

```
1943 Возвращает (std::max)(size_type(0), (std::min)(size1, index1) )
```

<a id="sym-1709081"></a>

## boost::numeric::ublas::basic_lower::global_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1948 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::global_restrict2(size_type,size_type,size_type index2,size_type size2)
```

AST · строки 1948–1950

```
1949 Возвращает (std::max)(size_type(0), (std::min)(size2, index2) )
```

<a id="sym-1709082"></a>

## boost::numeric::ublas::basic_lower::global_mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1955 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::global_mutable_restrict1(size_type index1,size_type size1,size_type,size_type)
```

AST · строки 1955–1957

```
1956 Возвращает (std::max)(size_type(0), (std::min)(size1, index1) )
```

<a id="sym-1709083"></a>

## boost::numeric::ublas::basic_lower::global_mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1961 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_lower::global_mutable_restrict2(size_type,size_type,size_type index2,size_type size2)
```

AST · строки 1961–1963

```
1962 Возвращает (std::max)(size_type(0), (std::min)(size2, index2) )
```

<a id="sym-1709084"></a>

## boost::numeric::ublas::basic_unit_lower::packed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1975 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::packed_size(L,size_type size_i,size_type size_j)
```

AST · строки 1975–1979

```
1977 Вызывает BOOST_UBLAS_CHECK (size_i != 0 && size_j != 0, bad_index ())
1978 Возвращает L::triangular_size (size_i - 1, size_j - 1)
```

<a id="sym-1709085"></a>

## boost::numeric::ublas::basic_unit_lower::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1983 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_unit_lower::one(size_type i,size_type j)
```

Результат определяет оператор == для левого операнда j и правого операнда i.

AST · строки 1983–1985

```
1984 Возвращает j == i
```

<a id="sym-1709086"></a>

## boost::numeric::ublas::basic_unit_lower::other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1988 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_unit_lower::other(size_type i,size_type j)
```

Результат определяет оператор < для левого операнда j и правого операнда i.

AST · строки 1988–1990

```
1989 Возвращает j < i
```

<a id="sym-1709087"></a>

## boost::numeric::ublas::basic_unit_lower::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1994 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::element(L,size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 1994–1998

```
1996 Вызывает BOOST_UBLAS_CHECK (size_i != 0 && size_j != 0 && i != 0, bad_index ())
1997 Возвращает L::lower_element (i-1, size_i - 1, j, size_j - 1)
```

<a id="sym-1709088"></a>

## boost::numeric::ublas::basic_unit_lower::mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2002 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::mutable_restrict1(size_type i,size_type j,size_type size1,size_type)
```

AST · строки 2002–2004

```
2003 Возвращает (std::max)(j+1, (std::min) (size1, i))
```

<a id="sym-1709089"></a>

## boost::numeric::ublas::basic_unit_lower::mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2007 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::mutable_restrict2(size_type i,size_type j,size_type,size_type)
```

AST · строки 2007–2009

```
2008 Возвращает (std::max)(size_type(0), (std::min) (i, j))
```

<a id="sym-1709090"></a>

## boost::numeric::ublas::basic_unit_lower::global_mutable_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2014 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::global_mutable_restrict1(size_type index1,size_type size1,size_type,size_type)
```

AST · строки 2014–2016

```
2015 Возвращает (std::max)(size_type(1), (std::min)(size1, index1) )
```

<a id="sym-1709091"></a>

## boost::numeric::ublas::basic_unit_lower::global_mutable_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2020 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_unit_lower::global_mutable_restrict2(size_type,size_type,size_type index2,size_type size2)
```

AST · строки 2020–2023

```
2021 Вызывает BOOST_UBLAS_CHECK( size2 >= 1 , external_logic() )
2022 Возвращает (std::max)(size_type(0), (std::min)(size2-1, index2) )
```

<a id="sym-1709092"></a>

## boost::numeric::ublas::basic_strict_lower::packed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2035 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::packed_size(L,size_type size_i,size_type size_j)
```

AST · строки 2035–2039

```
2037 Вызывает BOOST_UBLAS_CHECK (size_i != 0 && size_j != 0, bad_index ())
2038 Возвращает L::triangular_size (size_i - 1, size_j - 1)
```

<a id="sym-1709093"></a>

## boost::numeric::ublas::basic_strict_lower::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2043 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_strict_lower::zero(size_type i,size_type j)
```

Результат определяет оператор >= для левого операнда j и правого операнда i.

AST · строки 2043–2045

```
2044 Возвращает j >= i
```

<a id="sym-1709094"></a>

## boost::numeric::ublas::basic_strict_lower::one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2048 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_strict_lower::one(size_type,size_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2048–2050

```
2049 Возвращает false
```

<a id="sym-1709095"></a>

## boost::numeric::ublas::basic_strict_lower::other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2053 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_strict_lower::other(size_type i,size_type j)
```

Результат определяет оператор < для левого операнда j и правого операнда i.

AST · строки 2053–2055

```
2054 Возвращает j < i
```

<a id="sym-1709096"></a>

## boost::numeric::ublas::basic_strict_lower::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2059 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::element(L,size_type i,size_type size_i,size_type j,size_type size_j)
```

AST · строки 2059–2063

```
2061 Вызывает BOOST_UBLAS_CHECK (size_i != 0 && size_j != 0 && i != 0, bad_index ())
2062 Возвращает L::lower_element (i-1, size_i - 1, j, size_j - 1)
```

<a id="sym-1709097"></a>

## boost::numeric::ublas::basic_strict_lower::restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2067 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::restrict1(size_type i,size_type j,size_type size1,size_type size2)
```

AST · строки 2067–2069

```
2068 Возвращает basic_unit_lower<Z>::mutable_restrict1(i, j, size1, size2)
```

<a id="sym-1709098"></a>

## boost::numeric::ublas::basic_strict_lower::restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2072 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::restrict2(size_type i,size_type j,size_type size1,size_type size2)
```

AST · строки 2072–2074

```
2073 Возвращает basic_unit_lower<Z>::mutable_restrict2(i, j, size1, size2)
```

<a id="sym-1709099"></a>

## boost::numeric::ublas::basic_strict_lower::global_restrict1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2079 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::global_restrict1(size_type index1,size_type size1,size_type index2,size_type size2)
```

AST · строки 2079–2081

```
2080 Возвращает basic_unit_lower<Z>::global_mutable_restrict1(index1, size1, index2, size2)
```

<a id="sym-1709100"></a>

## boost::numeric::ublas::basic_strict_lower::global_restrict2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 2085 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_strict_lower::global_restrict2(size_type index1,size_type size1,size_type index2,size_type size2)
```

AST · строки 2085–2087

```
2086 Возвращает basic_unit_lower<Z>::global_mutable_restrict2(index1, size1, index2, size2)
```

<a id="sym-1709101"></a>

## boost::numeric::ublas::is_hermitian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 26 · function

```
bool boost::numeric::ublas::is_hermitian(const M & m)
```

AST · строки 26–39

```
27 Операция — typedef typename M::size_type size_type;
29 Если (m.size1 () != m.size2 ())
30   Возвращает false
31 Объявляет — size_type size = BOOST_UBLAS_SAME (m.size1 (), m.size2 ());
32 Цикл — for (size_type i = 0; i < size; ++ i)
33   Цикл — for (size_type j = i; j < size; ++ j)
34     Если (m (i, j) != conj (m (j, i)))
35       Возвращает false
38 Возвращает true
```

<a id="sym-1709102"></a>

## boost::numeric::ublas::hermitian_matrix_element::hermitian_matrix_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 56 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix_element::hermitian_matrix_element(matrix_type & m,size_type i,size_type j,value_type d)
```

AST · строки 56–57

```
56 Инициализирует — : container_reference<matrix_type> (m), i_ (i), j_ (j), d_ (d), dirty_ (false)
57 Пустое тело функции.
```

<a id="sym-1709103"></a>

## boost::numeric::ublas::hermitian_matrix_element::~hermitian_matrix_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 59 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix_element::~hermitian_matrix_element()
```

AST · строки 59–62

```
60 Если (dirty_)
61   Вызывает (*this) ().insert_element (i_, j_, d_)
```

<a id="sym-1709104"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 66 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator =(const hermitian_matrix_element & p)
```

Границы Ctags · строки 66–71

```
68 Записывает в d_ значение p.d_
69 Записывает в dirty_ значение true
70 Возвращает *this
```

<a id="sym-1709105"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 74 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator =(const D & d)
```

Границы Ctags · строки 74–78

```
75 Записывает в d_ значение d
76 Записывает в dirty_ значение true
77 Возвращает *this
```

<a id="sym-1709106"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 81 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator +=(const D & d)
```

Границы Ctags · строки 81–85

```
82 Обновляет d_ операцией += с d
83 Записывает в dirty_ значение true
84 Возвращает *this
```

<a id="sym-1709107"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator -=(const D & d)
```

Границы Ctags · строки 88–92

```
89 Обновляет d_ операцией -= с d
90 Записывает в dirty_ значение true
91 Возвращает *this
```

<a id="sym-1709108"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 95 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator *=(const D & d)
```

Границы Ctags · строки 95–99

```
96 Обновляет d_ операцией *= с d
97 Записывает в dirty_ значение true
98 Возвращает *this
```

<a id="sym-1709109"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 102 · function

```
BOOST_UBLAS_INLINE hermitian_matrix_element & boost::numeric::ublas::hermitian_matrix_element::operator /=(const D & d)
```

Границы Ctags · строки 102–106

```
103 Обновляет d_ операцией /= с d
104 Записывает в dirty_ значение true
105 Возвращает *this
```

<a id="sym-1709110"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 111 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix_element::operator ==(const D & d) const
```

Результат определяет оператор == для левого операнда d_ и правого операнда d.

AST · строки 111–113

```
112 Возвращает d_ == d
```

<a id="sym-1709111"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 116 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix_element::operator !=(const D & d) const
```

Результат определяет оператор != для левого операнда d_ и правого операнда d.

AST · строки 116–118

```
117 Возвращает d_ != d
```

<a id="sym-1709112"></a>

## boost::numeric::ublas::hermitian_matrix_element::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix_element::operator const_reference() const
```

Границы Ctags · строки 122–124

```
123 Возвращает d_
```

<a id="sym-1709113"></a>

## boost::numeric::ublas::hermitian_matrix_element::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix_element::swap(hermitian_matrix_element p)
```

AST · строки 128–134

```
129 Если (this != &p)
130   Записывает в dirty_ значение true
131   Записывает в p.dirty_ значение true
132   Вызывает std::swap (d_, p.d_)
```

<a id="sym-1709114"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 136 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(hermitian_matrix_element p1,hermitian_matrix_element p2)
```

AST · строки 136–138

```
137 Вызывает p1.swap (p2)
```

<a id="sym-1709115"></a>

## boost::numeric::ublas::type_traits::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 162 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::real(const_reference t)
```

AST · строки 162–164

```
163 Возвращает type_traits<element_type>::real (t)
```

<a id="sym-1709116"></a>

## boost::numeric::ublas::type_traits::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 167 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::imag(const_reference t)
```

AST · строки 167–169

```
168 Возвращает type_traits<element_type>::imag (t)
```

<a id="sym-1709117"></a>

## boost::numeric::ublas::type_traits::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 172 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::conj(const_reference t)
```

AST · строки 172–174

```
173 Возвращает type_traits<element_type>::conj (t)
```

<a id="sym-1709118"></a>

## boost::numeric::ublas::type_traits::type_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 178 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::type_abs(const_reference t)
```

AST · строки 178–180

```
179 Возвращает type_traits<element_type>::type_abs (t)
```

<a id="sym-1709119"></a>

## boost::numeric::ublas::type_traits::type_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::type_sqrt(const_reference t)
```

AST · строки 183–185

```
184 Возвращает type_traits<element_type>::type_sqrt (t)
```

<a id="sym-1709120"></a>

## boost::numeric::ublas::type_traits::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 189 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_1(const_reference t)
```

AST · строки 189–191

```
190 Возвращает type_traits<element_type>::norm_1 (t)
```

<a id="sym-1709121"></a>

## boost::numeric::ublas::type_traits::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 194 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_2(const_reference t)
```

AST · строки 194–196

```
195 Возвращает type_traits<element_type>::norm_2 (t)
```

<a id="sym-1709122"></a>

## boost::numeric::ublas::type_traits::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_inf(const_reference t)
```

AST · строки 199–201

```
200 Возвращает type_traits<element_type>::norm_inf (t)
```

<a id="sym-1709123"></a>

## boost::numeric::ublas::type_traits::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 205 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::type_traits::equals(const_reference t1,const_reference t2)
```

AST · строки 205–207

```
206 Возвращает type_traits<element_type>::equals (t1, t2)
```

<a id="sym-1709124"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix()
```

AST · строки 278–280

```
278 Инициализирует — : matrix_container<self_type> (), size_ (0), data_ (0)
280 Пустое тело функции.
```

<a id="sym-1709125"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix(size_type size)
```

AST · строки 282–285

```
282 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (size, size)), data_ (triangular_type::packed_size (layout_type (), size, size))
284 Пустое тело функции.
```

<a id="sym-1709126"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 287 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix(size_type size1,size_type size2)
```

AST · строки 287–290

```
287 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (size1, size2)), data_ (triangular_type::packed_size (layout_type (), size1, size2))
289 Пустое тело функции.
```

<a id="sym-1709127"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 292 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix(size_type size,const array_type & data)
```

AST · строки 292–294

```
292 Инициализирует — : matrix_container<self_type> (), size_ (size), data_ (data)
294 Пустое тело функции.
```

<a id="sym-1709128"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 296 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix(const hermitian_matrix & m)
```

AST · строки 296–298

```
296 Инициализирует — : matrix_container<self_type> (), size_ (m.size_), data_ (m.data_)
298 Пустое тело функции.
```

<a id="sym-1709129"></a>

## boost::numeric::ublas::hermitian_matrix::hermitian_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 301 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::hermitian_matrix(const matrix_expression<AE> & ae)
```

AST · строки 301–306

```
301 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (ae ().size1 (), ae ().size2 ())), data_ (triangular_type::packed_size (layout_type (), size_, size_))
305 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1709130"></a>

## boost::numeric::ublas::hermitian_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 310 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::size1() const
```

AST · строки 310–312

```
311 Возвращает size_
```

<a id="sym-1709131"></a>

## boost::numeric::ublas::hermitian_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 314 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::size2() const
```

AST · строки 314–316

```
315 Возвращает size_
```

<a id="sym-1709132"></a>

## boost::numeric::ublas::hermitian_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 320 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::hermitian_matrix::data() const
```

Границы Ctags · строки 320–322

```
321 Возвращает data_
```

<a id="sym-1709133"></a>

## boost::numeric::ublas::hermitian_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 324 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::hermitian_matrix::data()
```

Границы Ctags · строки 324–326

```
325 Возвращает data_
```

<a id="sym-1709134"></a>

## boost::numeric::ublas::hermitian_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 330 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::resize(size_type size,bool preserve=true)
```

AST · строки 330–339

```
331 Если (preserve)
332   Объявляет — self_type temporary (size, size);
333   Вызывает detail::matrix_resize_preserve<layout_type, triangular_type> (*this, temporary)
335 Иначе
336   Вызывает data ().resize (triangular_type::packed_size (layout_type (), size, size))
337   Записывает в size_ значение size
```

<a id="sym-1709135"></a>

## boost::numeric::ublas::hermitian_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 341–343

```
342 Вызывает resize (BOOST_UBLAS_SAME (size1, size2), preserve)
```

<a id="sym-1709136"></a>

## boost::numeric::ublas::hermitian_matrix::resize_packed_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 345 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::resize_packed_preserve(size_type size)
```

AST · строки 345–348

```
346 Записывает в size_ значение BOOST_UBLAS_SAME (size, size)
347 Вызывает data ().resize (triangular_type::packed_size (layout_type (), size_, size_), value_type ())
```

<a id="sym-1709137"></a>

## boost::numeric::ublas::hermitian_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 352 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_matrix::operator () (size_type i,size_type j) const
```

AST · строки 352–362

```
353 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
354 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
358 Если (triangular_type::other (i, j))
359   Возвращает data () [triangular_type::element (layout_type (), i, size_, j, size_)]
360 Иначе
361   Возвращает type_traits<value_type>::conj (data () [triangular_type::element (layout_type (), j, size_, i, size_)])
```

<a id="sym-1709138"></a>

## boost::numeric::ublas::hermitian_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 364 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::hermitian_matrix::at_element(size_type i,size_type j)
```

AST · строки 364–369

```
365 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
366 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
367 Вызывает BOOST_UBLAS_CHECK (triangular_type::other (i, j), bad_index ())
368 Возвращает data () [triangular_type::element (layout_type (), i, size_, j, size_)]
```

<a id="sym-1709139"></a>

## boost::numeric::ublas::hermitian_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_matrix::operator () (size_type i,size_type j)
```

AST · строки 371–384

```
372 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_HERMITIAN
373   Если (!triangular_type::other (i, j))
374     Вызывает bad_index ().raise ()
377   Возвращает at_element (i, j)
378   Ветка препроцессора — #else
379     Если (triangular_type::other (i, j))
380       Возвращает reference (*this, i, j, data () [triangular_type::element (layout_type (), i, size_, j, size_)])
381     Иначе
382       Возвращает reference (*this, i, j, type_traits<value_type>::conj (data () [triangular_type::element (layout_type (), j, size_, i, size_)]))
```

<a id="sym-1709140"></a>

## boost::numeric::ublas::hermitian_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 388 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::hermitian_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 388–396

```
389 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
390 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
391 Если (triangular_type::other (i, j))
392   Возвращает (data () [triangular_type::element (layout_type (), i, size_, j, size_)] = t)
393 Иначе
394   Возвращает (data () [triangular_type::element (layout_type (), j, size_, i, size_)] = type_traits<value_type>::conj (t))
```

<a id="sym-1709141"></a>

## boost::numeric::ublas::hermitian_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 398 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::erase_element(size_type i,size_type j)
```

AST · строки 398–402

```
399 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
400 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
401 Записывает в data () [triangular_type::element (layout_type (), i, size_, j, size_)] значение value_type/*zero*/()
```

<a id="sym-1709142"></a>

## boost::numeric::ublas::hermitian_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 406 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::clear()
```

AST · строки 406–408

```
407 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1709143"></a>

## boost::numeric::ublas::hermitian_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 412 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator =(const hermitian_matrix & m)
```

Границы Ctags · строки 412–416

```
413 Записывает в size_ значение m.size_
414 Записывает в data () значение m.data ()
415 Возвращает *this
```

<a id="sym-1709144"></a>

## boost::numeric::ublas::hermitian_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 418 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::assign_temporary(hermitian_matrix & m)
```

Границы Ctags · строки 418–421

```
419 Вызывает swap (m)
420 Возвращает *this
```

<a id="sym-1709145"></a>

## boost::numeric::ublas::hermitian_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 424 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 424–427

```
425 Объявляет — self_type temporary (ae);
426 Возвращает assign_temporary (temporary)
```

<a id="sym-1709146"></a>

## boost::numeric::ublas::hermitian_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 430 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 430–433

```
431 Вызывает matrix_assign<scalar_assign> (*this, ae)
432 Возвращает *this
```

<a id="sym-1709147"></a>

## boost::numeric::ublas::hermitian_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 436 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 436–439

```
437 Объявляет — self_type temporary (*this + ae);
438 Возвращает assign_temporary (temporary)
```

<a id="sym-1709148"></a>

## boost::numeric::ublas::hermitian_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 442 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 442–445

```
443 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
444 Возвращает *this
```

<a id="sym-1709149"></a>

## boost::numeric::ublas::hermitian_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 448 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 448–451

```
449 Объявляет — self_type temporary (*this - ae);
450 Возвращает assign_temporary (temporary)
```

<a id="sym-1709150"></a>

## boost::numeric::ublas::hermitian_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 454 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 454–457

```
455 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
456 Возвращает *this
```

<a id="sym-1709151"></a>

## boost::numeric::ublas::hermitian_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 460 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 460–467

```
464 Вызывает BOOST_UBLAS_CHECK (type_traits<value_type>::imag (at) == 0, non_real ())
465 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
466 Возвращает *this
```

<a id="sym-1709152"></a>

## boost::numeric::ublas::hermitian_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE hermitian_matrix & boost::numeric::ublas::hermitian_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 470–477

```
474 Вызывает BOOST_UBLAS_CHECK (type_traits<value_type>::imag (at) == 0, non_real ())
475 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
476 Возвращает *this
```

<a id="sym-1709153"></a>

## boost::numeric::ublas::hermitian_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 481 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_matrix::swap(hermitian_matrix & m)
```

AST · строки 481–486

```
482 Если (this != &m)
483   Вызывает std::swap (size_, m.size_)
484   Вызывает data ().swap (m.data ())
```

<a id="sym-1709154"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 488 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(hermitian_matrix & m1,hermitian_matrix & m2)
```

AST · строки 488–490

```
489 Вызывает m1.swap (m2)
```

<a id="sym-1709155"></a>

## boost::numeric::ublas::hermitian_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 511 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_matrix::find1(int,size_type i,size_type j) const
```

AST · строки 511–513

```
512 Возвращает const_iterator1 (*this, i, j)
```

<a id="sym-1709156"></a>

## boost::numeric::ublas::hermitian_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_matrix::find1(int rank,size_type i,size_type j)
```

AST · строки 515–521

```
516 Если (rank == 1)
517   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1(), size2())
518 Если (rank == 0)
519   Записывает в i значение triangular_type::global_mutable_restrict1 (i, size1(), j, size2())
520 Возвращает iterator1 (*this, i, j)
```

<a id="sym-1709157"></a>

## boost::numeric::ublas::hermitian_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 523 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_matrix::find2(int,size_type i,size_type j) const
```

AST · строки 523–525

```
524 Возвращает const_iterator2 (*this, i, j)
```

<a id="sym-1709158"></a>

## boost::numeric::ublas::hermitian_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 527 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_matrix::find2(int rank,size_type i,size_type j)
```

AST · строки 527–533

```
528 Если (rank == 1)
529   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1(), size2())
530 Если (rank == 0)
531   Записывает в j значение triangular_type::global_mutable_restrict2 (i, size1(), j, size2())
532 Возвращает iterator2 (*this, i, j)
```

<a id="sym-1709159"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 553 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1()
```

AST · строки 553–554

```
553 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
554 Пустое тело функции.
```

<a id="sym-1709160"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 556 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1(const self_type & m,size_type it1,size_type it2)
```

AST · строки 556–557

```
556 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
557 Пустое тело функции.
```

<a id="sym-1709161"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 559 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 559–560

```
559 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
560 Пустое тело функции.
```

<a id="sym-1709162"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 564 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 564–567

```
565 Операция — ++ it1_
566 Возвращает *this
```

<a id="sym-1709163"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 569 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 569–572

```
570 Операция — -- it1_
571 Возвращает *this
```

<a id="sym-1709164"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 574 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 574–577

```
575 Обновляет it1_ операцией += с n
576 Возвращает *this
```

<a id="sym-1709165"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 579 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 579–582

```
580 Обновляет it1_ операцией -= с n
581 Возвращает *this
```

<a id="sym-1709166"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 584 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 584–588

```
585 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
586 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
587 Возвращает it1_ - it.it1_
```

<a id="sym-1709167"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 592 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_matrix::const_iterator1::operator *() const
```

AST · строки 592–594

```
593 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1709168"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 596 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 596–598

```
597 Возвращает *(*this + n)
```

<a id="sym-1709169"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 605 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::begin() const
```

AST · строки 605–607

```
606 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1709170"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 612 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::cbegin() const
```

AST · строки 612–614

```
613 Возвращает begin ()
```

<a id="sym-1709171"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 619 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::end() const
```

AST · строки 619–621

```
620 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1709172"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 626 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::cend() const
```

AST · строки 626–628

```
627 Возвращает end ()
```

<a id="sym-1709173"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 633 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::rbegin() const
```

AST · строки 633–635

```
634 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709174"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 640 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::crbegin() const
```

AST · строки 640–642

```
641 Возвращает rbegin ()
```

<a id="sym-1709175"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 647 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::rend() const
```

AST · строки 647–649

```
648 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709176"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::const_iterator1::crend() const
```

AST · строки 654–656

```
655 Возвращает rend ()
```

<a id="sym-1709177"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 661 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::const_iterator1::index1() const
```

AST · строки 661–663

```
662 Возвращает it1_
```

<a id="sym-1709178"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 665 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::const_iterator1::index2() const
```

AST · строки 665–667

```
666 Возвращает it2_
```

<a id="sym-1709179"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 671 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 671–676

```
672 Вызывает container_const_reference<self_type>::assign (&it ())
673 Записывает в it1_ значение it.it1_
674 Записывает в it2_ значение it.it2_
675 Возвращает *this
```

<a id="sym-1709180"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 680 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 680–684

```
681 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
682 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
683 Возвращает it1_ == it.it1_
```

<a id="sym-1709181"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 686 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 686–690

```
687 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
688 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
689 Возвращает it1_ < it.it1_
```

<a id="sym-1709182"></a>

## boost::numeric::ublas::hermitian_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 699 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_matrix::begin1() const
```

AST · строки 699–701

```
700 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709183"></a>

## boost::numeric::ublas::hermitian_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 703 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_matrix::cbegin1() const
```

AST · строки 703–705

```
704 Возвращает begin1 ()
```

<a id="sym-1709184"></a>

## boost::numeric::ublas::hermitian_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 707 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_matrix::end1() const
```

AST · строки 707–709

```
708 Возвращает find1 (0, size_, 0)
```

<a id="sym-1709185"></a>

## boost::numeric::ublas::hermitian_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 711 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_matrix::cend1() const
```

AST · строки 711–713

```
712 Возвращает end1 ()
```

<a id="sym-1709186"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 731 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::iterator1::iterator1()
```

AST · строки 731–732

```
731 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
732 Пустое тело функции.
```

<a id="sym-1709187"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 734 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::iterator1::iterator1(self_type & m,size_type it1,size_type it2)
```

AST · строки 734–735

```
734 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
735 Пустое тело функции.
```

<a id="sym-1709188"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 739 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_matrix::iterator1::operator ++()
```

Границы Ctags · строки 739–742

```
740 Операция — ++ it1_
741 Возвращает *this
```

<a id="sym-1709189"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 744 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_matrix::iterator1::operator --()
```

Границы Ctags · строки 744–747

```
745 Операция — -- it1_
746 Возвращает *this
```

<a id="sym-1709190"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 749 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 749–752

```
750 Обновляет it1_ операцией += с n
751 Возвращает *this
```

<a id="sym-1709191"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 754 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 754–757

```
755 Обновляет it1_ операцией -= с n
756 Возвращает *this
```

<a id="sym-1709192"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 759 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 759–763

```
760 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
761 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
762 Возвращает it1_ - it.it1_
```

<a id="sym-1709193"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 767 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_matrix::iterator1::operator *() const
```

AST · строки 767–769

```
768 Возвращает (*this) ().at_element (it1_, it2_)
```

<a id="sym-1709194"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 771 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 771–773

```
772 Возвращает *(*this + n)
```

<a id="sym-1709195"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 780 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::hermitian_matrix::iterator1::begin() const
```

AST · строки 780–782

```
781 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1709196"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::hermitian_matrix::iterator1::end() const
```

AST · строки 787–789

```
788 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1709197"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 794 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::hermitian_matrix::iterator1::rbegin() const
```

AST · строки 794–796

```
795 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1709198"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 801 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::hermitian_matrix::iterator1::rend() const
```

AST · строки 801–803

```
802 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1709199"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 808 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::iterator1::index1() const
```

AST · строки 808–810

```
809 Возвращает it1_
```

<a id="sym-1709200"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 812 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::iterator1::index2() const
```

AST · строки 812–814

```
813 Возвращает it2_
```

<a id="sym-1709201"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 818 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 818–823

```
819 Вызывает container_reference<self_type>::assign (&it ())
820 Записывает в it1_ значение it.it1_
821 Записывает в it2_ значение it.it2_
822 Возвращает *this
```

<a id="sym-1709202"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 827 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 827–831

```
828 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
829 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
830 Возвращает it1_ == it.it1_
```

<a id="sym-1709203"></a>

## boost::numeric::ublas::hermitian_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 833 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 833–837

```
834 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
835 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
836 Возвращает it1_ < it.it1_
```

<a id="sym-1709204"></a>

## boost::numeric::ublas::hermitian_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 848 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_matrix::begin1()
```

AST · строки 848–850

```
849 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709205"></a>

## boost::numeric::ublas::hermitian_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 852 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_matrix::end1()
```

AST · строки 852–854

```
853 Возвращает find1 (0, size_, 0)
```

<a id="sym-1709206"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 872 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2()
```

AST · строки 872–873

```
872 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
873 Пустое тело функции.
```

<a id="sym-1709207"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 875 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2(const self_type & m,size_type it1,size_type it2)
```

AST · строки 875–876

```
875 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
876 Пустое тело функции.
```

<a id="sym-1709208"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 878–879

```
878 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
879 Пустое тело функции.
```

<a id="sym-1709209"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 883–886

```
884 Операция — ++ it2_
885 Возвращает *this
```

<a id="sym-1709210"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 888 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 888–891

```
889 Операция — -- it2_
890 Возвращает *this
```

<a id="sym-1709211"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 893 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 893–896

```
894 Обновляет it2_ операцией += с n
895 Возвращает *this
```

<a id="sym-1709212"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 898 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 898–901

```
899 Обновляет it2_ операцией -= с n
900 Возвращает *this
```

<a id="sym-1709213"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 903 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 903–907

```
904 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
905 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
906 Возвращает it2_ - it.it2_
```

<a id="sym-1709214"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 911 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_matrix::const_iterator2::operator *() const
```

AST · строки 911–913

```
912 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1709215"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 915 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 915–917

```
916 Возвращает *(*this + n)
```

<a id="sym-1709216"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 924 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::begin() const
```

AST · строки 924–926

```
925 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1709217"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 931 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::cbegin() const
```

AST · строки 931–933

```
932 Возвращает begin ()
```

<a id="sym-1709218"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 938 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::end() const
```

AST · строки 938–940

```
939 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1709219"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 945 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::cend() const
```

AST · строки 945–947

```
946 Возвращает end ()
```

<a id="sym-1709220"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 952 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::rbegin() const
```

AST · строки 952–954

```
953 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709221"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 959 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::crbegin() const
```

AST · строки 959–961

```
960 Возвращает rbegin ()
```

<a id="sym-1709222"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 966 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::rend() const
```

AST · строки 966–968

```
967 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709223"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 973 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_matrix::const_iterator2::crend() const
```

AST · строки 973–975

```
974 Возвращает rend ()
```

<a id="sym-1709224"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 980 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::const_iterator2::index1() const
```

AST · строки 980–982

```
981 Возвращает it1_
```

<a id="sym-1709225"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 984 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::const_iterator2::index2() const
```

AST · строки 984–986

```
985 Возвращает it2_
```

<a id="sym-1709226"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 990 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 990–995

```
991 Вызывает container_const_reference<self_type>::assign (&it ())
992 Записывает в it1_ значение it.it1_
993 Записывает в it2_ значение it.it2_
994 Возвращает *this
```

<a id="sym-1709227"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 999 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 999–1003

```
1000 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1001 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1002 Возвращает it2_ == it.it2_
```

<a id="sym-1709228"></a>

## boost::numeric::ublas::hermitian_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1005 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 1005–1009

```
1006 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1007 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1008 Возвращает it2_ < it.it2_
```

<a id="sym-1709229"></a>

## boost::numeric::ublas::hermitian_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1018 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_matrix::begin2() const
```

AST · строки 1018–1020

```
1019 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709230"></a>

## boost::numeric::ublas::hermitian_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1022 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_matrix::cbegin2() const
```

AST · строки 1022–1024

```
1023 Возвращает begin2 ()
```

<a id="sym-1709231"></a>

## boost::numeric::ublas::hermitian_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_matrix::end2() const
```

AST · строки 1026–1028

```
1027 Возвращает find2 (0, 0, size_)
```

<a id="sym-1709232"></a>

## boost::numeric::ublas::hermitian_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1030 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_matrix::cend2() const
```

AST · строки 1030–1032

```
1031 Возвращает end2 ()
```

<a id="sym-1709233"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1050 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::iterator2::iterator2()
```

AST · строки 1050–1051

```
1050 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
1051 Пустое тело функции.
```

<a id="sym-1709234"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1053 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_matrix::iterator2::iterator2(self_type & m,size_type it1,size_type it2)
```

AST · строки 1053–1054

```
1053 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
1054 Пустое тело функции.
```

<a id="sym-1709235"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1058 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_matrix::iterator2::operator ++()
```

Границы Ctags · строки 1058–1061

```
1059 Операция — ++ it2_
1060 Возвращает *this
```

<a id="sym-1709236"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1063 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_matrix::iterator2::operator --()
```

Границы Ctags · строки 1063–1066

```
1064 Операция — -- it2_
1065 Возвращает *this
```

<a id="sym-1709237"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1068 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1068–1071

```
1069 Обновляет it2_ операцией += с n
1070 Возвращает *this
```

<a id="sym-1709238"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1073 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1073–1076

```
1074 Обновляет it2_ операцией -= с n
1075 Возвращает *this
```

<a id="sym-1709239"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1078 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 1078–1082

```
1079 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1080 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1081 Возвращает it2_ - it.it2_
```

<a id="sym-1709240"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1086 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_matrix::iterator2::operator *() const
```

AST · строки 1086–1088

```
1087 Возвращает (*this) ().at_element (it1_, it2_)
```

<a id="sym-1709241"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1090 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 1090–1092

```
1091 Возвращает *(*this + n)
```

<a id="sym-1709242"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1099 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::hermitian_matrix::iterator2::begin() const
```

AST · строки 1099–1101

```
1100 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1709243"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1106 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::hermitian_matrix::iterator2::end() const
```

AST · строки 1106–1108

```
1107 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1709244"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1113 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::hermitian_matrix::iterator2::rbegin() const
```

AST · строки 1113–1115

```
1114 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1709245"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1120 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::hermitian_matrix::iterator2::rend() const
```

AST · строки 1120–1122

```
1121 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1709246"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1127 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::iterator2::index1() const
```

AST · строки 1127–1129

```
1128 Возвращает it1_
```

<a id="sym-1709247"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1131 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_matrix::iterator2::index2() const
```

AST · строки 1131–1133

```
1132 Возвращает it2_
```

<a id="sym-1709248"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1137 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1137–1142

```
1138 Вызывает container_reference<self_type>::assign (&it ())
1139 Записывает в it1_ значение it.it1_
1140 Записывает в it2_ значение it.it2_
1141 Возвращает *this
```

<a id="sym-1709249"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1146 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1146–1150

```
1147 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1148 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1149 Возвращает it2_ == it.it2_
```

<a id="sym-1709250"></a>

## boost::numeric::ublas::hermitian_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1152 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 1152–1156

```
1153 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1154 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1155 Возвращает it2_ < it.it2_
```

<a id="sym-1709251"></a>

## boost::numeric::ublas::hermitian_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1167 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_matrix::begin2()
```

AST · строки 1167–1169

```
1168 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709252"></a>

## boost::numeric::ublas::hermitian_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1171 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_matrix::end2()
```

AST · строки 1171–1173

```
1172 Возвращает find2 (0, 0, size_)
```

<a id="sym-1709253"></a>

## boost::numeric::ublas::hermitian_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1178 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::rbegin1() const
```

AST · строки 1178–1180

```
1179 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709254"></a>

## boost::numeric::ublas::hermitian_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1182 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::crbegin1() const
```

AST · строки 1182–1184

```
1183 Возвращает rbegin1 ()
```

<a id="sym-1709255"></a>

## boost::numeric::ublas::hermitian_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1186 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::rend1() const
```

AST · строки 1186–1188

```
1187 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709256"></a>

## boost::numeric::ublas::hermitian_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1190 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_matrix::crend1() const
```

AST · строки 1190–1192

```
1191 Возвращает rend1 ()
```

<a id="sym-1709257"></a>

## boost::numeric::ublas::hermitian_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1195 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::hermitian_matrix::rbegin1()
```

AST · строки 1195–1197

```
1196 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1709258"></a>

## boost::numeric::ublas::hermitian_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1199 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::hermitian_matrix::rend1()
```

AST · строки 1199–1201

```
1200 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1709259"></a>

## boost::numeric::ublas::hermitian_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1204 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::rbegin2() const
```

AST · строки 1204–1206

```
1205 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709260"></a>

## boost::numeric::ublas::hermitian_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1208 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::crbegin2() const
```

Возвращает результат rbegin2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1210

```
1209 Возвращает rbegin2()
```

<a id="sym-1709261"></a>

## boost::numeric::ublas::hermitian_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1212 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::rend2() const
```

AST · строки 1212–1214

```
1213 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709262"></a>

## boost::numeric::ublas::hermitian_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1216 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_matrix::crend2() const
```

AST · строки 1216–1218

```
1217 Возвращает rend2 ()
```

<a id="sym-1709263"></a>

## boost::numeric::ublas::hermitian_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1221 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::hermitian_matrix::rbegin2()
```

AST · строки 1221–1223

```
1222 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1709264"></a>

## boost::numeric::ublas::hermitian_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1225 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::hermitian_matrix::rend2()
```

AST · строки 1225–1227

```
1226 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1709265"></a>

## boost::numeric::ublas::hermitian_adaptor::hermitian_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1283 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::hermitian_adaptor(matrix_type & data)
```

AST · строки 1283–1287

```
1283 Инициализирует — : matrix_expression<self_type> (), data_ (data)
1286 Вызывает BOOST_UBLAS_CHECK (data_.size1 () == data_.size2 (), bad_size ())
```

<a id="sym-1709266"></a>

## boost::numeric::ublas::hermitian_adaptor::hermitian_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1289 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::hermitian_adaptor(const hermitian_adaptor & m)
```

AST · строки 1289–1293

```
1289 Инициализирует — : matrix_expression<self_type> (), data_ (m.data_)
1292 Вызывает BOOST_UBLAS_CHECK (data_.size1 () == data_.size2 (), bad_size ())
```

<a id="sym-1709267"></a>

## boost::numeric::ublas::hermitian_adaptor::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1297 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::size1() const
```

AST · строки 1297–1299

```
1298 Возвращает data_.size1 ()
```

<a id="sym-1709268"></a>

## boost::numeric::ublas::hermitian_adaptor::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1301 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::size2() const
```

AST · строки 1301–1303

```
1302 Возвращает data_.size2 ()
```

<a id="sym-1709269"></a>

## boost::numeric::ublas::hermitian_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1307 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::hermitian_adaptor::data() const
```

Границы Ctags · строки 1307–1309

```
1308 Возвращает data_
```

<a id="sym-1709270"></a>

## boost::numeric::ublas::hermitian_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1311 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::hermitian_adaptor::data()
```

Границы Ctags · строки 1311–1313

```
1312 Возвращает data_
```

<a id="sym-1709271"></a>

## boost::numeric::ublas::hermitian_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1318 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1318–1328

```
1319 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1320 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1324 Если (triangular_type::other (i, j))
1325   Возвращает data () (i, j)
1326 Иначе
1327   Возвращает type_traits<value_type>::conj (data () (j, i))
```

<a id="sym-1709272"></a>

## boost::numeric::ublas::hermitian_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1330 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::operator () (size_type i,size_type j)
```

AST · строки 1330–1346

```
1331 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1332 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1333 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_HERMITIAN
1334   Если (triangular_type::other (i, j))
1335     Возвращает data () (i, j)
1336   Иначе
1337     Вызывает external_logic ().raise ()
1338     Возвращает conj_ = type_traits<value_type>::conj (data () (j, i))
1340   Ветка препроцессора — #else
1341     Если (triangular_type::other (i, j))
1342       Возвращает reference (*this, i, j, data () (i, j))
1343     Иначе
1344       Возвращает reference (*this, i, j, type_traits<value_type>::conj (data () (j, i)))
```

<a id="sym-1709273"></a>

## boost::numeric::ublas::hermitian_adaptor::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1348 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::hermitian_adaptor::insert_element(size_type i,size_type j,value_type t)
```

AST · строки 1348–1358

```
1349 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1350 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1354 Если (triangular_type::other (i, j))
1355   Возвращает data () (i, j) = t
1356 Иначе
1357   Возвращает data () (j, i) = type_traits<value_type>::conj (t)
```

<a id="sym-1709274"></a>

## boost::numeric::ublas::hermitian_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1361 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::operator () (size_type i,size_type j)
```

AST · строки 1361–1377

```
1362 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1363 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1364 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_HERMITIAN
1365   Если (triangular_type::other (i, j))
1366     Возвращает data () (i, j)
1367   Иначе
1368     Вызывает external_logic ().raise ()
1369     Возвращает conj_ = type_traits<value_type>::conj (data () (j, i))
1371   Ветка препроцессора — #else
1372     Если (triangular_type::other (i, j))
1373       Возвращает reference (*this, i, j, data () (i, j))
1374     Иначе
1375       Возвращает reference (*this, i, j, type_traits<value_type>::conj (data () (j, i)))
```

<a id="sym-1709275"></a>

## boost::numeric::ublas::hermitian_adaptor::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1379 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::hermitian_adaptor::insert_element(size_type i,size_type j,value_type t)
```

AST · строки 1379–1389

```
1380 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1381 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1385 Если (triangular_type::other (i, j))
1386   Возвращает data () (i, j) = t
1387 Иначе
1388   Возвращает data () (j, i) = type_traits<value_type>::conj (t)
```

<a id="sym-1709276"></a>

## boost::numeric::ublas::hermitian_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1394 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator =(const hermitian_adaptor & m)
```

Границы Ctags · строки 1394–1397

```
1395 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, m)
1396 Возвращает *this
```

<a id="sym-1709277"></a>

## boost::numeric::ublas::hermitian_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1399 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::assign_temporary(hermitian_adaptor & m)
```

Границы Ctags · строки 1399–1402

```
1400 Записывает в *this значение m
1401 Возвращает *this
```

<a id="sym-1709278"></a>

## boost::numeric::ublas::hermitian_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1405 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1405–1408

```
1406 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (ae))
1407 Возвращает *this
```

<a id="sym-1709279"></a>

## boost::numeric::ublas::hermitian_adaptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1411 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1411–1414

```
1412 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, ae)
1413 Возвращает *this
```

<a id="sym-1709280"></a>

## boost::numeric::ublas::hermitian_adaptor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1417 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1417–1420

```
1418 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (*this + ae))
1419 Возвращает *this
```

<a id="sym-1709281"></a>

## boost::numeric::ublas::hermitian_adaptor::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1423 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1423–1426

```
1424 Вызывает matrix_assign<scalar_plus_assign, triangular_type> (*this, ae)
1425 Возвращает *this
```

<a id="sym-1709282"></a>

## boost::numeric::ublas::hermitian_adaptor::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1429 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1429–1432

```
1430 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (*this - ae))
1431 Возвращает *this
```

<a id="sym-1709283"></a>

## boost::numeric::ublas::hermitian_adaptor::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1435 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1435–1438

```
1436 Вызывает matrix_assign<scalar_minus_assign, triangular_type> (*this, ae)
1437 Возвращает *this
```

<a id="sym-1709284"></a>

## boost::numeric::ublas::hermitian_adaptor::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1441 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator *=(const AT & at)
```

Границы Ctags · строки 1441–1448

```
1445 Вызывает BOOST_UBLAS_CHECK (type_traits<value_type>::imag (at) == 0, non_real ())
1446 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1447 Возвращает *this
```

<a id="sym-1709285"></a>

## boost::numeric::ublas::hermitian_adaptor::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1451 · function

```
BOOST_UBLAS_INLINE hermitian_adaptor & boost::numeric::ublas::hermitian_adaptor::operator /=(const AT & at)
```

Границы Ctags · строки 1451–1458

```
1455 Вызывает BOOST_UBLAS_CHECK (type_traits<value_type>::imag (at) == 0, non_real ())
1456 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1457 Возвращает *this
```

<a id="sym-1709286"></a>

## boost::numeric::ublas::hermitian_adaptor::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1462 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::same_closure(const hermitian_adaptor & ha) const
```

AST · строки 1462–1464

```
1463 Возвращает (*this).data ().same_closure (ha.data ())
```

<a id="sym-1709287"></a>

## boost::numeric::ublas::hermitian_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1468 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::hermitian_adaptor::swap(hermitian_adaptor & m)
```

AST · строки 1468–1471

```
1469 Если (this != &m)
1470   Вызывает matrix_swap<scalar_swap, triangular_type> (*this, m)
```

<a id="sym-1709288"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1473 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(hermitian_adaptor & m1,hermitian_adaptor & m2)
```

AST · строки 1473–1475

```
1474 Вызывает m1.swap (m2)
```

<a id="sym-1709289"></a>

## boost::numeric::ublas::hermitian_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1508 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_adaptor::find1(int rank,size_type i,size_type j) const
```

AST · строки 1508–1530

```
1509 Если (triangular_type::other (i, j))
1510   Если (triangular_type::other (size1 (), j))
1511     Возвращает const_iterator1 (*this, 0, 0, data ().find1 (rank, i, j), data ().find1 (rank, size1 (), j), data ().find2 (rank, size2 (), size1 ()), data ().find2 (rank, size2 (), size1 ()))
1514   Иначе
1515     Возвращает const_iterator1 (*this, 0, 1, data ().find1 (rank, i, j), data ().find1 (rank, j, j), data ().find2 (rank, j, j), data ().find2 (rank, j, size1 ()))
1519 Иначе
1520   Если (triangular_type::other (size1 (), j))
1521     Возвращает const_iterator1 (*this, 1, 0, data ().find1 (rank, j, j), data ().find1 (rank, size1 (), j), data ().find2 (rank, j, i), data ().find2 (rank, j, j))
1524   Иначе
1525     Возвращает const_iterator1 (*this, 1, 1, data ().find1 (rank, size1 (), size2 ()), data ().find1 (rank, size1 (), size2 ()), data ().find2 (rank, j, i), data ().find2 (rank, j, size1 ()))
```

<a id="sym-1709290"></a>

## boost::numeric::ublas::hermitian_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1532 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_adaptor::find1(int rank,size_type i,size_type j)
```

AST · строки 1532–1538

```
1533 Если (rank == 1)
1534   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1(), size2())
1535 Если (rank == 0)
1536   Записывает в i значение triangular_type::global_mutable_restrict1 (i, size1(), j, size2())
1537 Возвращает iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1709291"></a>

## boost::numeric::ublas::hermitian_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1540 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_adaptor::find2(int rank,size_type i,size_type j) const
```

AST · строки 1540–1562

```
1541 Если (triangular_type::other (i, j))
1542   Если (triangular_type::other (i, size2 ()))
1543     Возвращает const_iterator2 (*this, 1, 1, data ().find1 (rank, size2 (), size1 ()), data ().find1 (rank, size2 (), size1 ()), data ().find2 (rank, i, j), data ().find2 (rank, i, size2 ()))
1546   Иначе
1547     Возвращает const_iterator2 (*this, 1, 0, data ().find1 (rank, i, i), data ().find1 (rank, size2 (), i), data ().find2 (rank, i, j), data ().find2 (rank, i, i))
1551 Иначе
1552   Если (triangular_type::other (i, size2 ()))
1553     Возвращает const_iterator2 (*this, 0, 1, data ().find1 (rank, j, i), data ().find1 (rank, i, i), data ().find2 (rank, i, i), data ().find2 (rank, i, size2 ()))
1556   Иначе
1557     Возвращает const_iterator2 (*this, 0, 0, data ().find1 (rank, j, i), data ().find1 (rank, size2 (), i), data ().find2 (rank, size1 (), size2 ()), data ().find2 (rank, size2 (), size2 ()))
```

<a id="sym-1709292"></a>

## boost::numeric::ublas::hermitian_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1564 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_adaptor::find2(int rank,size_type i,size_type j)
```

AST · строки 1564–1570

```
1565 Если (rank == 1)
1566   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1(), size2())
1567 Если (rank == 0)
1568   Записывает в j значение triangular_type::global_mutable_restrict2 (i, size1(), j, size2())
1569 Возвращает iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1709293"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1593 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1()
```

AST · строки 1593–1597

```
1593 Инициализирует — : container_const_reference<self_type> (), begin_ (-1), end_ (-1), current_ (-1), it1_begin_ (), it1_end_ (), it1_ (), it2_begin_ (), it2_end_ (), it2_ ()
1597 Пустое тело функции.
```

<a id="sym-1709294"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1599 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1(const self_type & m,int begin,int end,const const_subiterator1_type & it1_begin,const const_subiterator1_type & it1_end,const const_subiterator2_type & it2_begin,const const_subiterator2_type & it2_end)
```

AST · строки 1599–1616

```
1601 Инициализирует — : container_const_reference<self_type> (m), begin_ (begin), end_ (end), current_ (begin), it1_begin_ (it1_begin), it1_end_ (it1_end), it1_ (it1_begin_), it2_begin_ (it2_begin), it2_end_ (it2_end), it2_ (it2_begin_)
1606 Если (current_ == 0 && it1_ == it1_end_)
1607   Записывает в current_ значение 1
1608 Если (current_ == 1 && it2_ == it2_end_)
1609   Записывает в current_ значение 0
1610 Если ((current_ == 0 && it1_ == it1_end_) || (current_ == 1 && it2_ == it2_end_))
1612   Записывает в current_ значение end_
1613 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1709295"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1620 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1620–1628

```
1620 Инициализирует — : container_const_reference<self_type> (it ()), begin_ (it.begin_), end_ (it.end_), current_ (it.current_), it1_begin_ (it.it1_begin_), it1_end_ (it.it1_end_), it1_ (it.it1_), it2_begin_ (it.it2_begin_), it2_end_ (it.it2_end_), it2_ (it.it2_)
1625 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1709296"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1632 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator ++()
```

Границы Ctags · строки 1632–1650

```
1633 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1634 Если (current_ == 0)
1635   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1636   Операция — ++ it1_
1637   Если (it1_ == it1_end_ && end_ == 1)
1638     Записывает в it2_ значение it2_begin_
1639     Записывает в current_ значение 1
1641 Иначе
1642   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1643   Операция — ++ it2_
1644   Если (it2_ == it2_end_ && end_ == 0)
1645     Записывает в it1_ значение it1_begin_
1646     Записывает в current_ значение 0
1649 Возвращает *this
```

<a id="sym-1709297"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1652 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator --()
```

Границы Ctags · строки 1652–1674

```
1653 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1654 Если (current_ == 0)
1655   Если (it1_ == it1_begin_ && begin_ == 1)
1656     Записывает в it2_ значение it2_end_
1657     Вызывает BOOST_UBLAS_CHECK (it2_ != it2_begin_, internal_logic ())
1658     Операция — -- it2_
1659     Записывает в current_ значение 1
1660   Иначе
1661     Операция — -- it1_
1663 Иначе
1664   Если (it2_ == it2_begin_ && begin_ == 0)
1665     Записывает в it1_ значение it1_end_
1666     Вызывает BOOST_UBLAS_CHECK (it1_ != it1_begin_, internal_logic ())
1667     Операция — -- it1_
1668     Записывает в current_ значение 0
1669   Иначе
1670     Операция — -- it2_
1673 Возвращает *this
```

<a id="sym-1709298"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1676 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1676–1703

```
1677 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1678 Если (current_ == 0)
1679   Объявляет — size_type d = (std::min) (n, it1_end_ - it1_);
1680   Обновляет it1_ операцией += с d
1681   Обновляет n операцией -= с d
1682   Если (n > 0 || (end_ == 1 && it1_ == it1_end_))
1683     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1684     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1685     Записывает в it2_ значение it2_begin_ + d
1686     Обновляет n операцией -= с d
1687     Записывает в current_ значение 1
1689 Иначе
1690   Объявляет — size_type d = (std::min) (n, it2_end_ - it2_);
1691   Обновляет it2_ операцией += с d
1692   Обновляет n операцией -= с d
1693   Если (n > 0 || (end_ == 0 && it2_ == it2_end_))
1694     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1695     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1696     Записывает в it1_ значение it1_begin_ + d
1697     Обновляет n операцией -= с d
1698     Записывает в current_ значение 0
1701 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1702 Возвращает *this
```

<a id="sym-1709299"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1705 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1705–1732

```
1706 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1707 Если (current_ == 0)
1708   Объявляет — size_type d = (std::min) (n, it1_ - it1_begin_);
1709   Обновляет it1_ операцией -= с d
1710   Обновляет n операцией -= с d
1711   Если (n > 0)
1712     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1713     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1714     Записывает в it2_ значение it2_end_ - d
1715     Обновляет n операцией -= с d
1716     Записывает в current_ значение 1
1718 Иначе
1719   Объявляет — size_type d = (std::min) (n, it2_ - it2_begin_);
1720   Обновляет it2_ операцией -= с d
1721   Обновляет n операцией -= с d
1722   Если (n > 0)
1723     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1724     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1725     Записывает в it1_ значение it1_end_ - d
1726     Обновляет n операцией -= с d
1727     Записывает в current_ значение 0
1730 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1731 Возвращает *this
```

<a id="sym-1709300"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1734 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1734–1757

```
1735 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1736 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1737 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
1738 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
1739 Если (current_ == 0 && it.current_ == 0)
1740   Возвращает it1_ - it.it1_
1741 Иначе
1741   Если (current_ == 0 && it.current_ == 1)
1742     Если (end_ == 1 && it.end_ == 1)
1743       Возвращает (it1_ - it.it1_end_) + (it.it2_begin_ - it.it2_)
1744     Иначе
1745       Возвращает (it1_ - it.it1_begin_) + (it.it2_end_ - it.it2_)
1748   Иначе
1748     Если (current_ == 1 && it.current_ == 0)
1749       Если (end_ == 1 && it.end_ == 1)
1750         Возвращает (it2_ - it.it2_begin_) + (it.it1_end_ - it.it1_)
1751       Иначе
1752         Возвращает (it2_ - it.it2_end_) + (it.it1_begin_ - it.it1_)
1754     Иначе
1755       Возвращает it2_ - it.it2_
```

<a id="sym-1709301"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1761 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator *() const
```

AST · строки 1761–1776

```
1762 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1763 Если (current_ == 0)
1764   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1765   Если (triangular_type::other (index1 (), index2 ()))
1766     Возвращает *it1_
1767   Иначе
1768     Возвращает type_traits<value_type>::conj (*it1_)
1769 Иначе
1770   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1771   Если (triangular_type::other (index1 (), index2 ()))
1772     Возвращает *it2_
1773   Иначе
1774     Возвращает type_traits<value_type>::conj (*it2_)
```

<a id="sym-1709302"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1778 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1778–1780

```
1779 Возвращает *(*this + n)
```

<a id="sym-1709303"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1787 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::begin() const
```

AST · строки 1787–1789

```
1788 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1709304"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1794 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::cbegin() const
```

AST · строки 1794–1796

```
1795 Возвращает begin ()
```

<a id="sym-1709305"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1801 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::end() const
```

AST · строки 1801–1803

```
1802 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1709306"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1808 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::cend() const
```

AST · строки 1808–1810

```
1809 Возвращает end ()
```

<a id="sym-1709307"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1815 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::rbegin() const
```

AST · строки 1815–1817

```
1816 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709308"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1822 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::crbegin() const
```

AST · строки 1822–1824

```
1823 Возвращает rbegin ()
```

<a id="sym-1709309"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1829 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::rend() const
```

AST · строки 1829–1831

```
1830 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709310"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1836 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::const_iterator1::crend() const
```

AST · строки 1836–1838

```
1837 Возвращает rend ()
```

<a id="sym-1709311"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1843 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::const_iterator1::index1() const
```

AST · строки 1843–1852

```
1844 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1845 Если (current_ == 0)
1846   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1847   Возвращает it1_.index1 ()
1848 Иначе
1849   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1850   Возвращает it2_.index2 ()
```

<a id="sym-1709312"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1854 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::const_iterator1::index2() const
```

AST · строки 1854–1863

```
1855 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1856 Если (current_ == 0)
1857   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1858   Возвращает it1_.index2 ()
1859 Иначе
1860   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1861   Возвращает it2_.index1 ()
```

<a id="sym-1709313"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1867 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1867–1879

```
1868 Вызывает container_const_reference<self_type>::assign (&it ())
1869 Записывает в begin_ значение it.begin_
1870 Записывает в end_ значение it.end_
1871 Записывает в current_ значение it.current_
1872 Записывает в it1_begin_ значение it.it1_begin_
1873 Записывает в it1_end_ значение it.it1_end_
1874 Записывает в it1_ значение it.it1_
1875 Записывает в it2_begin_ значение it.it2_begin_
1876 Записывает в it2_end_ значение it.it2_end_
1877 Записывает в it2_ значение it.it2_
1878 Возвращает *this
```

<a id="sym-1709314"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1883 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1883–1890

```
1884 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1885 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1886 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
1887 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
1888 Возвращает (current_ == 0 && it.current_ == 0 && it1_ == it.it1_) || (current_ == 1 && it.current_ == 1 && it2_ == it.it2_)
```

<a id="sym-1709315"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1892 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1892–1895

```
1893 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1894 Возвращает it - *this > 0
```

<a id="sym-1709316"></a>

## boost::numeric::ublas::hermitian_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1911 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_adaptor::begin1() const
```

AST · строки 1911–1913

```
1912 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709317"></a>

## boost::numeric::ublas::hermitian_adaptor::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1915 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_adaptor::cbegin1() const
```

AST · строки 1915–1917

```
1916 Возвращает begin1 ()
```

<a id="sym-1709318"></a>

## boost::numeric::ublas::hermitian_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1919 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_adaptor::end1() const
```

AST · строки 1919–1921

```
1920 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1709319"></a>

## boost::numeric::ublas::hermitian_adaptor::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1923 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::hermitian_adaptor::cend1() const
```

AST · строки 1923–1925

```
1924 Возвращает end1 ()
```

<a id="sym-1709320"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1944 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::iterator1::iterator1()
```

AST · строки 1944–1945

```
1944 Инициализирует — : container_reference<self_type> (), it1_ ()
1945 Пустое тело функции.
```

<a id="sym-1709321"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1947 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::iterator1::iterator1(self_type & m,const subiterator1_type & it1)
```

AST · строки 1947–1948

```
1947 Инициализирует — : container_reference<self_type> (m), it1_ (it1)
1948 Пустое тело функции.
```

<a id="sym-1709322"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1952 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_adaptor::iterator1::operator ++()
```

Границы Ctags · строки 1952–1955

```
1953 Операция — ++ it1_
1954 Возвращает *this
```

<a id="sym-1709323"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1957 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_adaptor::iterator1::operator --()
```

Границы Ctags · строки 1957–1960

```
1958 Операция — -- it1_
1959 Возвращает *this
```

<a id="sym-1709324"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1962 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_adaptor::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1962–1965

```
1963 Обновляет it1_ операцией += с n
1964 Возвращает *this
```

<a id="sym-1709325"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1967 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_adaptor::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1967–1970

```
1968 Обновляет it1_ операцией -= с n
1969 Возвращает *this
```

<a id="sym-1709326"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1972 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_adaptor::iterator1::operator -(const iterator1 & it) const
```

AST · строки 1972–1975

```
1973 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1974 Возвращает it1_ - it.it1_
```

<a id="sym-1709327"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1979 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::iterator1::operator *() const
```

AST · строки 1979–1981

```
1980 Возвращает *it1_
```

<a id="sym-1709328"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1983 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::iterator1::operator [] (difference_type n) const
```

AST · строки 1983–1985

```
1984 Возвращает *(*this + n)
```

<a id="sym-1709329"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1992 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::hermitian_adaptor::iterator1::begin() const
```

AST · строки 1992–1994

```
1993 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1709330"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 1999 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::hermitian_adaptor::iterator1::end() const
```

AST · строки 1999–2001

```
2000 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1709331"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2006 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::iterator1::rbegin() const
```

AST · строки 2006–2008

```
2007 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1709332"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2013 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::iterator1::rend() const
```

AST · строки 2013–2015

```
2014 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1709333"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2020 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::iterator1::index1() const
```

AST · строки 2020–2022

```
2021 Возвращает it1_.index1 ()
```

<a id="sym-1709334"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2024 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::iterator1::index2() const
```

AST · строки 2024–2026

```
2025 Возвращает it1_.index2 ()
```

<a id="sym-1709335"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2030 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::hermitian_adaptor::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 2030–2034

```
2031 Вызывает container_reference<self_type>::assign (&it ())
2032 Записывает в it1_ значение it.it1_
2033 Возвращает *this
```

<a id="sym-1709336"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2038 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 2038–2041

```
2039 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2040 Возвращает it1_ == it.it1_
```

<a id="sym-1709337"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2043 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::iterator1::operator <(const iterator1 & it) const
```

AST · строки 2043–2046

```
2044 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2045 Возвращает it1_ < it.it1_
```

<a id="sym-1709338"></a>

## boost::numeric::ublas::hermitian_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2056 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_adaptor::begin1()
```

AST · строки 2056–2058

```
2057 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709339"></a>

## boost::numeric::ublas::hermitian_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2060 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::hermitian_adaptor::end1()
```

AST · строки 2060–2062

```
2061 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1709340"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2083 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2()
```

AST · строки 2083–2087

```
2083 Инициализирует — : container_const_reference<self_type> (), begin_ (-1), end_ (-1), current_ (-1), it1_begin_ (), it1_end_ (), it1_ (), it2_begin_ (), it2_end_ (), it2_ ()
2087 Пустое тело функции.
```

<a id="sym-1709341"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2089 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2(const self_type & m,int begin,int end,const const_subiterator1_type & it1_begin,const const_subiterator1_type & it1_end,const const_subiterator2_type & it2_begin,const const_subiterator2_type & it2_end)
```

AST · строки 2089–2106

```
2091 Инициализирует — : container_const_reference<self_type> (m), begin_ (begin), end_ (end), current_ (begin), it1_begin_ (it1_begin), it1_end_ (it1_end), it1_ (it1_begin_), it2_begin_ (it2_begin), it2_end_ (it2_end), it2_ (it2_begin_)
2096 Если (current_ == 0 && it1_ == it1_end_)
2097   Записывает в current_ значение 1
2098 Если (current_ == 1 && it2_ == it2_end_)
2099   Записывает в current_ значение 0
2100 Если ((current_ == 0 && it1_ == it1_end_) || (current_ == 1 && it2_ == it2_end_))
2102   Записывает в current_ значение end_
2103 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1709342"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2110 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 2110–2118

```
2110 Инициализирует — : container_const_reference<self_type> (it ()), begin_ (it.begin_), end_ (it.end_), current_ (it.current_), it1_begin_ (it.it1_begin_), it1_end_ (it.it1_end_), it1_ (it.it1_), it2_begin_ (it.it2_begin_), it2_end_ (it.it2_end_), it2_ (it.it2_)
2115 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1709343"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2122 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator ++()
```

Границы Ctags · строки 2122–2140

```
2123 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2124 Если (current_ == 0)
2125   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2126   Операция — ++ it1_
2127   Если (it1_ == it1_end_ && end_ == 1)
2128     Записывает в it2_ значение it2_begin_
2129     Записывает в current_ значение 1
2131 Иначе
2132   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2133   Операция — ++ it2_
2134   Если (it2_ == it2_end_ && end_ == 0)
2135     Записывает в it1_ значение it1_begin_
2136     Записывает в current_ значение 0
2139 Возвращает *this
```

<a id="sym-1709344"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2142 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator --()
```

Границы Ctags · строки 2142–2164

```
2143 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2144 Если (current_ == 0)
2145   Если (it1_ == it1_begin_ && begin_ == 1)
2146     Записывает в it2_ значение it2_end_
2147     Вызывает BOOST_UBLAS_CHECK (it2_ != it2_begin_, internal_logic ())
2148     Операция — -- it2_
2149     Записывает в current_ значение 1
2150   Иначе
2151     Операция — -- it1_
2153 Иначе
2154   Если (it2_ == it2_begin_ && begin_ == 0)
2155     Записывает в it1_ значение it1_end_
2156     Вызывает BOOST_UBLAS_CHECK (it1_ != it1_begin_, internal_logic ())
2157     Операция — -- it1_
2158     Записывает в current_ значение 0
2159   Иначе
2160     Операция — -- it2_
2163 Возвращает *this
```

<a id="sym-1709345"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2166 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2166–2193

```
2167 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2168 Если (current_ == 0)
2169   Объявляет — size_type d = (std::min) (n, it1_end_ - it1_);
2170   Обновляет it1_ операцией += с d
2171   Обновляет n операцией -= с d
2172   Если (n > 0 || (end_ == 1 && it1_ == it1_end_))
2173     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
2174     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
2175     Записывает в it2_ значение it2_begin_ + d
2176     Обновляет n операцией -= с d
2177     Записывает в current_ значение 1
2179 Иначе
2180   Объявляет — size_type d = (std::min) (n, it2_end_ - it2_);
2181   Обновляет it2_ операцией += с d
2182   Обновляет n операцией -= с d
2183   Если (n > 0 || (end_ == 0 && it2_ == it2_end_))
2184     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
2185     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
2186     Записывает в it1_ значение it1_begin_ + d
2187     Обновляет n операцией -= с d
2188     Записывает в current_ значение 0
2191 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
2192 Возвращает *this
```

<a id="sym-1709346"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2195 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2195–2222

```
2196 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2197 Если (current_ == 0)
2198   Объявляет — size_type d = (std::min) (n, it1_ - it1_begin_);
2199   Обновляет it1_ операцией -= с d
2200   Обновляет n операцией -= с d
2201   Если (n > 0)
2202     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
2203     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
2204     Записывает в it2_ значение it2_end_ - d
2205     Обновляет n операцией -= с d
2206     Записывает в current_ значение 1
2208 Иначе
2209   Объявляет — size_type d = (std::min) (n, it2_ - it2_begin_);
2210   Обновляет it2_ операцией -= с d
2211   Обновляет n операцией -= с d
2212   Если (n > 0)
2213     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
2214     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
2215     Записывает в it1_ значение it1_end_ - d
2216     Обновляет n операцией -= с d
2217     Записывает в current_ значение 0
2220 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
2221 Возвращает *this
```

<a id="sym-1709347"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2224 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 2224–2247

```
2225 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2226 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2227 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
2228 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
2229 Если (current_ == 0 && it.current_ == 0)
2230   Возвращает it1_ - it.it1_
2231 Иначе
2231   Если (current_ == 0 && it.current_ == 1)
2232     Если (end_ == 1 && it.end_ == 1)
2233       Возвращает (it1_ - it.it1_end_) + (it.it2_begin_ - it.it2_)
2234     Иначе
2235       Возвращает (it1_ - it.it1_begin_) + (it.it2_end_ - it.it2_)
2238   Иначе
2238     Если (current_ == 1 && it.current_ == 0)
2239       Если (end_ == 1 && it.end_ == 1)
2240         Возвращает (it2_ - it.it2_begin_) + (it.it1_end_ - it.it1_)
2241       Иначе
2242         Возвращает (it2_ - it.it2_end_) + (it.it1_begin_ - it.it1_)
2244     Иначе
2245       Возвращает it2_ - it.it2_
```

<a id="sym-1709348"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2251 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator *() const
```

AST · строки 2251–2266

```
2252 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2253 Если (current_ == 0)
2254   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2255   Если (triangular_type::other (index1 (), index2 ()))
2256     Возвращает *it1_
2257   Иначе
2258     Возвращает type_traits<value_type>::conj (*it1_)
2259 Иначе
2260   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2261   Если (triangular_type::other (index1 (), index2 ()))
2262     Возвращает *it2_
2263   Иначе
2264     Возвращает type_traits<value_type>::conj (*it2_)
```

<a id="sym-1709349"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2268 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator [] (difference_type n) const
```

AST · строки 2268–2270

```
2269 Возвращает *(*this + n)
```

<a id="sym-1709350"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2277 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::begin() const
```

AST · строки 2277–2279

```
2278 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1709351"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2284 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::cbegin() const
```

AST · строки 2284–2286

```
2285 Возвращает begin ()
```

<a id="sym-1709352"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2291 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::end() const
```

AST · строки 2291–2293

```
2292 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1709353"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2298 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::cend() const
```

AST · строки 2298–2300

```
2299 Возвращает end ()
```

<a id="sym-1709354"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2305 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::rbegin() const
```

AST · строки 2305–2307

```
2306 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709355"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2312 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::crbegin() const
```

AST · строки 2312–2314

```
2313 Возвращает rbegin ()
```

<a id="sym-1709356"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2319 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::rend() const
```

AST · строки 2319–2321

```
2320 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709357"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2326 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::const_iterator2::crend() const
```

AST · строки 2326–2328

```
2327 Возвращает end ()
```

<a id="sym-1709358"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2333 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::const_iterator2::index1() const
```

AST · строки 2333–2342

```
2334 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2335 Если (current_ == 0)
2336   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2337   Возвращает it1_.index2 ()
2338 Иначе
2339   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2340   Возвращает it2_.index1 ()
```

<a id="sym-1709359"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2344 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::const_iterator2::index2() const
```

AST · строки 2344–2353

```
2345 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2346 Если (current_ == 0)
2347   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2348   Возвращает it1_.index1 ()
2349 Иначе
2350   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2351   Возвращает it2_.index2 ()
```

<a id="sym-1709360"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2357 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2357–2369

```
2358 Вызывает container_const_reference<self_type>::assign (&it ())
2359 Записывает в begin_ значение it.begin_
2360 Записывает в end_ значение it.end_
2361 Записывает в current_ значение it.current_
2362 Записывает в it1_begin_ значение it.it1_begin_
2363 Записывает в it1_end_ значение it.it1_end_
2364 Записывает в it1_ значение it.it1_
2365 Записывает в it2_begin_ значение it.it2_begin_
2366 Записывает в it2_end_ значение it.it2_end_
2367 Записывает в it2_ значение it.it2_
2368 Возвращает *this
```

<a id="sym-1709361"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2373 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2373–2380

```
2374 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2375 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2376 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
2377 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
2378 Возвращает (current_ == 0 && it.current_ == 0 && it1_ == it.it1_) || (current_ == 1 && it.current_ == 1 && it2_ == it.it2_)
```

<a id="sym-1709362"></a>

## boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2382 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 2382–2385

```
2383 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2384 Возвращает it - *this > 0
```

<a id="sym-1709363"></a>

## boost::numeric::ublas::hermitian_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2401 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_adaptor::begin2() const
```

AST · строки 2401–2403

```
2402 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709364"></a>

## boost::numeric::ublas::hermitian_adaptor::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2405 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_adaptor::cbegin2() const
```

AST · строки 2405–2407

```
2406 Возвращает begin2 ()
```

<a id="sym-1709365"></a>

## boost::numeric::ublas::hermitian_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2409 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_adaptor::end2() const
```

AST · строки 2409–2411

```
2410 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1709366"></a>

## boost::numeric::ublas::hermitian_adaptor::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2413 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::hermitian_adaptor::cend2() const
```

AST · строки 2413–2415

```
2414 Возвращает end2 ()
```

<a id="sym-1709367"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2434 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::iterator2::iterator2()
```

AST · строки 2434–2435

```
2434 Инициализирует — : container_reference<self_type> (), it2_ ()
2435 Пустое тело функции.
```

<a id="sym-1709368"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2437 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::hermitian_adaptor::iterator2::iterator2(self_type & m,const subiterator2_type & it2)
```

AST · строки 2437–2438

```
2437 Инициализирует — : container_reference<self_type> (m), it2_ (it2)
2438 Пустое тело функции.
```

<a id="sym-1709369"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2442 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_adaptor::iterator2::operator ++()
```

Границы Ctags · строки 2442–2445

```
2443 Операция — ++ it2_
2444 Возвращает *this
```

<a id="sym-1709370"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2447 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_adaptor::iterator2::operator --()
```

Границы Ctags · строки 2447–2450

```
2448 Операция — -- it2_
2449 Возвращает *this
```

<a id="sym-1709371"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2452 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_adaptor::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2452–2455

```
2453 Обновляет it2_ операцией += с n
2454 Возвращает *this
```

<a id="sym-1709372"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2457 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_adaptor::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2457–2460

```
2458 Обновляет it2_ операцией -= с n
2459 Возвращает *this
```

<a id="sym-1709373"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2462 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::hermitian_adaptor::iterator2::operator -(const iterator2 & it) const
```

AST · строки 2462–2465

```
2463 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2464 Возвращает it2_ - it.it2_
```

<a id="sym-1709374"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2469 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::iterator2::operator *() const
```

AST · строки 2469–2471

```
2470 Возвращает *it2_
```

<a id="sym-1709375"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2473 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::hermitian_adaptor::iterator2::operator [] (difference_type n) const
```

AST · строки 2473–2475

```
2474 Возвращает *(*this + n)
```

<a id="sym-1709376"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2482 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::hermitian_adaptor::iterator2::begin() const
```

AST · строки 2482–2484

```
2483 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1709377"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2489 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::hermitian_adaptor::iterator2::end() const
```

AST · строки 2489–2491

```
2490 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1709378"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2496 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::iterator2::rbegin() const
```

AST · строки 2496–2498

```
2497 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1709379"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2503 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::iterator2::rend() const
```

AST · строки 2503–2505

```
2504 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1709380"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2510 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::iterator2::index1() const
```

AST · строки 2510–2512

```
2511 Возвращает it2_.index1 ()
```

<a id="sym-1709381"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2514 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::hermitian_adaptor::iterator2::index2() const
```

AST · строки 2514–2516

```
2515 Возвращает it2_.index2 ()
```

<a id="sym-1709382"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2520 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::hermitian_adaptor::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 2520–2524

```
2521 Вызывает container_reference<self_type>::assign (&it ())
2522 Записывает в it2_ значение it.it2_
2523 Возвращает *this
```

<a id="sym-1709383"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2528 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 2528–2531

```
2529 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2530 Возвращает it2_ == it.it2_
```

<a id="sym-1709384"></a>

## boost::numeric::ublas::hermitian_adaptor::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2533 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::hermitian_adaptor::iterator2::operator <(const iterator2 & it) const
```

AST · строки 2533–2536

```
2534 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2535 Возвращает it2_ < it.it2_
```

<a id="sym-1709385"></a>

## boost::numeric::ublas::hermitian_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2546 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_adaptor::begin2()
```

AST · строки 2546–2548

```
2547 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709386"></a>

## boost::numeric::ublas::hermitian_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2550 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::hermitian_adaptor::end2()
```

AST · строки 2550–2552

```
2551 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1709387"></a>

## boost::numeric::ublas::hermitian_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2557 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::rbegin1() const
```

AST · строки 2557–2559

```
2558 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709388"></a>

## boost::numeric::ublas::hermitian_adaptor::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2561 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::crbegin1() const
```

Возвращает результат rbegin1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2561–2563

```
2562 Возвращает rbegin1()
```

<a id="sym-1709389"></a>

## boost::numeric::ublas::hermitian_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2565 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::rend1() const
```

AST · строки 2565–2567

```
2566 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709390"></a>

## boost::numeric::ublas::hermitian_adaptor::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2569 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::crend1() const
```

AST · строки 2569–2571

```
2570 Возвращает rend1 ()
```

<a id="sym-1709391"></a>

## boost::numeric::ublas::hermitian_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2574 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::rbegin1()
```

AST · строки 2574–2576

```
2575 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1709392"></a>

## boost::numeric::ublas::hermitian_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2578 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::hermitian_adaptor::rend1()
```

AST · строки 2578–2580

```
2579 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1709393"></a>

## boost::numeric::ublas::hermitian_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2583 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::rbegin2() const
```

AST · строки 2583–2585

```
2584 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709394"></a>

## boost::numeric::ublas::hermitian_adaptor::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2587 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::crbegin2() const
```

AST · строки 2587–2589

```
2588 Возвращает rbegin2 ()
```

<a id="sym-1709395"></a>

## boost::numeric::ublas::hermitian_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2591 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::rend2() const
```

AST · строки 2591–2593

```
2592 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709396"></a>

## boost::numeric::ublas::hermitian_adaptor::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2595 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::crend2() const
```

AST · строки 2595–2597

```
2596 Возвращает rend2 ()
```

<a id="sym-1709397"></a>

## boost::numeric::ublas::hermitian_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2600 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::rbegin2()
```

AST · строки 2600–2602

```
2601 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1709398"></a>

## boost::numeric::ublas::hermitian_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/hermitian.hpp, строка 2604 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::hermitian_adaptor::rend2()
```

AST · строки 2604–2606

```
2605 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1709399"></a>

## boost::numeric::ublas::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/io.hpp, строка 48 · function

```
std::basic_ostream<E,T> & boost::numeric::ublas::operator <<(std::basic_ostream<E,T> & os,const vector_expression<VE> & v)
```

Границы Ctags · строки 48–63

```
50 Операция — typedef typename VE::size_type size_type;
51 Объявляет — size_type size = v ().size ();
52 Объявляет — std::basic_ostringstream<E, T, std::allocator<E> > s;
53 Вызывает s.flags (os.flags ())
54 Вызывает s.imbue (os.getloc ())
55 Вызывает s.precision (os.precision ())
56 Операция — s << '[' << size << "]("
57 Если (size > 0)
58   Операция — s << v () (0)
59 Цикл — for (size_type i = 1; i < size; ++ i)
60   Операция — s << ',' << v () (i)
61 Операция — s << ')'
62 Возвращает os << s.str ().c_str ()
```

<a id="sym-1709400"></a>

## boost::numeric::ublas::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/io.hpp, строка 89 · function

```
std::basic_istream<E,T> & boost::numeric::ublas::operator >>(std::basic_istream<E,T> & is,vector<VT,VA> & v)
```

Границы Ctags · строки 89–123

```
91 Операция — typedef typename vector<VT, VA>::size_type size_type;
92 Объявляет — E ch;
93 Объявляет — size_type size;
94 Если (is >> ch && ch != '[')
95   Вызывает is.putback (ch)
96   Вызывает is.setstate (std::ios_base::failbit)
97 Иначе
97   Если (is >> size >> ch && ch != ']')
98     Вызывает is.putback (ch)
99     Вызывает is.setstate (std::ios_base::failbit)
100   Иначе
100     Если (! is.fail ())
101       Объявляет — vector<VT, VA> s (size);
102       Если (is >> ch && ch != '(')
103         Вызывает is.putback (ch)
104         Вызывает is.setstate (std::ios_base::failbit)
105       Иначе
105         Если (! is.fail ())
106           Цикл — for (size_type i = 0; i < size; i ++)
107             Если (is >> s (i) >> ch && ch != ',')
108               Вызывает is.putback (ch)
109               Если (i < size - 1)
110                 Вызывает is.setstate (std::ios_base::failbit)
111               Выходит из ближайшего цикла или switch — break;
114           Если (is >> ch && ch != ')')
115             Вызывает is.putback (ch)
116             Вызывает is.setstate (std::ios_base::failbit)
119       Если (! is.fail ())
120         Вызывает v.swap (s)
122 Возвращает is
```

<a id="sym-1709401"></a>

## boost::numeric::ublas::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/io.hpp, строка 150 · function

```
std::basic_ostream<E,T> & boost::numeric::ublas::operator <<(std::basic_ostream<E,T> & os,const matrix_expression<ME> & m)
```

Границы Ctags · строки 150–178

```
152 Операция — typedef typename ME::size_type size_type;
153 Объявляет — size_type size1 = m ().size1 ();
154 Объявляет — size_type size2 = m ().size2 ();
155 Объявляет — std::basic_ostringstream<E, T, std::allocator<E> > s;
156 Вызывает s.flags (os.flags ())
157 Вызывает s.imbue (os.getloc ())
158 Вызывает s.precision (os.precision ())
159 Операция — s << '[' << size1 << ',' << size2 << "]("
160 Если (size1 > 0)
161   Операция — s << '('
162   Если (size2 > 0)
163     Операция — s << m () (0, 0)
164   Цикл — for (size_type j = 1; j < size2; ++ j)
165     Операция — s << ',' << m () (0, j)
166   Операция — s << ')'
168 Цикл — for (size_type i = 1; i < size1; ++ i)
169   Операция — s << ",("
170   Если (size2 > 0)
171     Операция — s << m () (i, 0)
172   Цикл — for (size_type j = 1; j < size2; ++ j)
173     Операция — s << ',' << m () (i, j)
174   Операция — s << ')'
176 Операция — s << ')'
177 Возвращает os << s.str ().c_str ()
```

<a id="sym-1709402"></a>

## boost::numeric::ublas::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/io.hpp, строка 201 · function

```
std::basic_istream<E,T> & boost::numeric::ublas::operator >>(std::basic_istream<E,T> & is,matrix<MT,MF,MA> & m)
```

Границы Ctags · строки 201–258

```
203 Операция — typedef typename matrix<MT, MF, MA>::size_type size_type;
204 Объявляет — E ch;
205 Объявляет — size_type size1, size2;
206 Если (is >> ch && ch != '[')
207   Вызывает is.putback (ch)
208   Вызывает is.setstate (std::ios_base::failbit)
209 Иначе
209   Если (is >> size1 >> ch && ch != ',')
210     Вызывает is.putback (ch)
211     Вызывает is.setstate (std::ios_base::failbit)
212   Иначе
212     Если (is >> size2 >> ch && ch != ']')
213       Вызывает is.putback (ch)
214       Вызывает is.setstate (std::ios_base::failbit)
215     Иначе
215       Если (! is.fail ())
216         Объявляет — matrix<MT, MF, MA> s (size1, size2);
217         Если (is >> ch && ch != '(')
218           Вызывает is.putback (ch)
219           Вызывает is.setstate (std::ios_base::failbit)
220         Иначе
220           Если (! is.fail ())
221             Цикл — for (size_type i = 0; i < size1; i ++)
222               Если (is >> ch && ch != '(')
223                 Вызывает is.putback (ch)
224                 Вызывает is.setstate (std::ios_base::failbit)
225                 Выходит из ближайшего цикла или switch — break;
227               Цикл — for (size_type j = 0; j < size2; j ++)
228                 Если (is >> s (i, j) >> ch && ch != ',')
229                   Вызывает is.putback (ch)
230                   Если (j < size2 - 1)
231                     Вызывает is.setstate (std::ios_base::failbit)
232                     Выходит из ближайшего цикла или switch — break;
236               Если (is >> ch && ch != ')')
237                 Вызывает is.putback (ch)
238                 Вызывает is.setstate (std::ios_base::failbit)
239                 Выходит из ближайшего цикла или switch — break;
241               Если (is >> ch && ch != ',')
242                 Вызывает is.putback (ch)
243                 Если (i < size1 - 1)
244                   Вызывает is.setstate (std::ios_base::failbit)
245                   Выходит из ближайшего цикла или switch — break;
249             Если (is >> ch && ch != ')')
250               Вызывает is.putback (ch)
251               Вызывает is.setstate (std::ios_base::failbit)
254         Если (! is.fail ())
255           Вызывает m.swap (s)
257 Возвращает is
```

<a id="sym-1709403"></a>

## boost::numeric::ublas::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/io.hpp, строка 283 · function

```
std::basic_istream<E,T> & boost::numeric::ublas::operator >>(std::basic_istream<E,T> & is,symmetric_matrix<MT,MF1,MF2,MA> & m)
```

Границы Ctags · строки 283–350

```
285 Операция — typedef typename symmetric_matrix<MT, MF1, MF2, MA>::size_type size_type;
286 Объявляет — E ch;
287 Объявляет — size_type size1, size2;
288 Объявляет — MT value;
289 Если (is >> ch && ch != '[')
290   Вызывает is.putback (ch)
291   Вызывает is.setstate (std::ios_base::failbit)
292 Иначе
292   Если (is >> size1 >> ch && ch != ',')
293     Вызывает is.putback (ch)
294     Вызывает is.setstate (std::ios_base::failbit)
295   Иначе
295     Если (is >> size2 >> ch && (size2 != size1 || ch != ']'))
296       Вызывает is.putback (ch)
297       Вызывает is.setstate (std::ios_base::failbit)
298     Иначе
298       Если (! is.fail ())
299         Объявляет — symmetric_matrix<MT, MF1, MF2, MA> s (size1, size2);
300         Если (is >> ch && ch != '(')
301           Вызывает is.putback (ch)
302           Вызывает is.setstate (std::ios_base::failbit)
303         Иначе
303           Если (! is.fail ())
304             Цикл — for (size_type i = 0; i < size1; i ++)
305               Если (is >> ch && ch != '(')
306                 Вызывает is.putback (ch)
307                 Вызывает is.setstate (std::ios_base::failbit)
308                 Выходит из ближайшего цикла или switch — break;
310               Цикл — for (size_type j = 0; j < size2; j ++)
311                 Если (is >> value >> ch && ch != ',')
312                   Вызывает is.putback (ch)
313                   Если (j < size2 - 1)
314                     Вызывает is.setstate (std::ios_base::failbit)
315                     Выходит из ближайшего цикла или switch — break;
318                 Если (i <= j)
320                   Записывает в s(i,j) значение value
322                 Иначе
322                   Если ( s(i,j) != value )
324                     Вызывает is.setstate (std::ios_base::failbit)
325                     Выходит из ближайшего цикла или switch — break;
328               Если (is >> ch && ch != ')')
329                 Вызывает is.putback (ch)
330                 Вызывает is.setstate (std::ios_base::failbit)
331                 Выходит из ближайшего цикла или switch — break;
333               Если (is >> ch && ch != ',')
334                 Вызывает is.putback (ch)
335                 Если (i < size1 - 1)
336                   Вызывает is.setstate (std::ios_base::failbit)
337                   Выходит из ближайшего цикла или switch — break;
341             Если (is >> ch && ch != ')')
342               Вызывает is.putback (ch)
343               Вызывает is.setstate (std::ios_base::failbit)
346         Если (! is.fail ())
347           Вызывает m.swap (s)
349 Возвращает is
```

<a id="sym-1709404"></a>

## boost::numeric::ublas::permutation_matrix::permutation_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 41 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::permutation_matrix::permutation_matrix(size_type size)
```

AST · строки 41–45

```
41 Инициализирует — : vector<T, A> (size)
43 Цикл — for (size_type i = 0; i < size; ++ i)
44   Записывает в (*this) (i) значение i
```

<a id="sym-1709405"></a>

## boost::numeric::ublas::permutation_matrix::permutation_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 48 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::permutation_matrix::permutation_matrix(const vector_type & init)
```

AST · строки 48–50

```
49 Инициализирует — : vector_type(init)
50 Пустое тело функции.
```

<a id="sym-1709406"></a>

## boost::numeric::ublas::permutation_matrix::~permutation_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 52 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::permutation_matrix::~permutation_matrix()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1709407"></a>

## boost::numeric::ublas::permutation_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 56 · function

```
BOOST_UBLAS_INLINE permutation_matrix & boost::numeric::ublas::permutation_matrix::operator =(const permutation_matrix & m)
```

Границы Ctags · строки 56–59

```
57 Вызывает vector_type::operator = (m)
58 Возвращает *this
```

<a id="sym-1709408"></a>

## boost::numeric::ublas::swap_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 64 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap_rows(const PM & pm,MV & mv,vector_tag)
```

AST · строки 64–72

```
65 Операция — typedef typename PM::size_type size_type;
67 Объявляет — size_type size = pm.size ();
68 Цикл — for (size_type i = 0; i < size; ++ i)
69   Если (i != pm (i))
70     Вызывает std::swap (mv (i), mv (pm (i)))
```

<a id="sym-1709409"></a>

## boost::numeric::ublas::swap_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 75 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap_rows(const PM & pm,MV & mv,matrix_tag)
```

AST · строки 75–83

```
76 Операция — typedef typename PM::size_type size_type;
78 Объявляет — size_type size = pm.size ();
79 Цикл — for (size_type i = 0; i < size; ++ i)
80   Если (i != pm (i))
81     Вызывает row (mv, i).swap (row (mv, pm (i)))
```

<a id="sym-1709410"></a>

## boost::numeric::ublas::swap_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 87 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap_rows(const PM & pm,MV & mv)
```

AST с фрагментами · строки 87–89

```
88 Фрагмент с неоднозначным синтаксисом — swap_rows (pm, mv, typename MV::type_category ())
88 Операция — ;
```

<a id="sym-1709411"></a>

## boost::numeric::ublas::lu_factorize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 93 · function

```
M::size_type boost::numeric::ublas::lu_factorize(M & m)
```

AST · строки 93–126

```
95 Операция — typedef typename M::size_type size_type;
96 Операция — typedef typename M::value_type value_type;
98 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
99   Операция — typedef M matrix_type;
100   Объявляет — matrix_type cm (m);
102 Объявляет — size_type singular = 0;
103 Объявляет — size_type size1 = m.size1 ();
104 Объявляет — size_type size2 = m.size2 ();
105 Объявляет — size_type size = (std::min) (size1, size2);
106 Цикл — for (size_type i = 0; i < size; ++ i)
107   Объявляет — matrix_column<M> mci (column (m, i));
108   Объявляет — matrix_row<M> mri (row (m, i));
109   Если (m (i, i) != value_type/*zero*/())
110     Объявляет — value_type m_inv = value_type (1) / m (i, i);
111     Обновляет project (mci, range (i + 1, size1)) операцией *= с m_inv
112   Иначе
112     Если (singular == 0)
113       Записывает в singular значение i + 1
115   Вызывает project (m, range (i + 1, size1), range (i + 1, size2)).minus_assign ( outer_prod (project (mci, range (i + 1, size1)), project (mri, range (i + 1, size2))))
119 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
120   Вызывает BOOST_UBLAS_CHECK (singular != 0 || detail::expression_type_check (prod (triangular_adaptor<matrix_type, unit_lower> (m), triangular_adaptor<matrix_type, upper> (m)), cm), internal_logic ())
125 Возвращает singular
```

<a id="sym-1709412"></a>

## boost::numeric::ublas::lu_factorize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 130 · function

```
M::size_type boost::numeric::ublas::lu_factorize(M & m,PM & pm)
```

AST · строки 130–170

```
131 Операция — typedef typename M::size_type size_type;
132 Операция — typedef typename M::value_type value_type;
134 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
135   Операция — typedef M matrix_type;
136   Объявляет — matrix_type cm (m);
138 Объявляет — size_type singular = 0;
139 Объявляет — size_type size1 = m.size1 ();
140 Объявляет — size_type size2 = m.size2 ();
141 Объявляет — size_type size = (std::min) (size1, size2);
142 Цикл — for (size_type i = 0; i < size; ++ i)
143   Объявляет — matrix_column<M> mci (column (m, i));
144   Объявляет — matrix_row<M> mri (row (m, i));
145   Объявляет — size_type i_norm_inf = i + index_norm_inf (project (mci, range (i, size1)));
146   Вызывает BOOST_UBLAS_CHECK (i_norm_inf < size1, external_logic ())
147   Если (m (i_norm_inf, i) != value_type/*zero*/())
148     Если (i_norm_inf != i)
149       Записывает в pm (i) значение i_norm_inf
150       Вызывает row (m, i_norm_inf).swap (mri)
151     Иначе
152       Вызывает BOOST_UBLAS_CHECK (pm (i) == i_norm_inf, external_logic ())
154     Объявляет — value_type m_inv = value_type (1) / m (i, i);
155     Обновляет project (mci, range (i + 1, size1)) операцией *= с m_inv
156   Иначе
156     Если (singular == 0)
157       Записывает в singular значение i + 1
159   Вызывает project (m, range (i + 1, size1), range (i + 1, size2)).minus_assign ( outer_prod (project (mci, range (i + 1, size1)), project (mri, range (i + 1, size2))))
163 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
164   Вызывает swap_rows (pm, cm)
165   Вызывает BOOST_UBLAS_CHECK (singular != 0 || detail::expression_type_check (prod (triangular_adaptor<matrix_type, unit_lower> (m), triangular_adaptor<matrix_type, upper> (m)), cm), internal_logic ())
169 Возвращает singular
```

<a id="sym-1709413"></a>

## boost::numeric::ublas::axpy_lu_factorize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 173 · function

```
M::size_type boost::numeric::ublas::axpy_lu_factorize(M & m,PM & pm)
```

AST · строки 173–262

```
174 Операция — typedef M matrix_type;
175 Операция — typedef typename M::size_type size_type;
176 Операция — typedef typename M::value_type value_type;
177 Операция — typedef vector<value_type> vector_type;
179 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
180   Объявляет — matrix_type cm (m);
182 Объявляет — size_type singular = 0;
183 Объявляет — size_type size1 = m.size1 ();
184 Объявляет — size_type size2 = m.size2 ();
185 Объявляет — size_type size = (std::min) (size1, size2);
186 Ветка препроцессора — #ifndef BOOST_UBLAS_LU_WITH_INPLACE_SOLVE
187   Объявляет — matrix_type mr (m);
188   Вызывает mr.assign (zero_matrix<value_type> (size1, size2))
189   Объявляет — vector_type v (size1);
190   Цикл — for (size_type i = 0; i < size; ++ i)
191     Объявляет — matrix_range<matrix_type> lrr (project (mr, range (0, i), range (0, i)));
192     Объявляет — vector_range<matrix_column<matrix_type> > urr (project (column (mr, i), range (0, i)));
193     Вызывает urr.assign (solve (lrr, project (column (m, i), range (0, i)), unit_lower_tag ()))
194     Вызывает project (v, range (i, size1)).assign ( project (column (m, i), range (i, size1)) - axpy_prod<vector_type> (project (mr, range (i, size1), range (0, i)), urr))
197     Объявляет — size_type i_norm_inf = i + index_norm_inf (project (v, range (i, size1)));
198     Вызывает BOOST_UBLAS_CHECK (i_norm_inf < size1, external_logic ())
199     Если (v (i_norm_inf) != value_type/*zero*/())
200       Если (i_norm_inf != i)
201         Записывает в pm (i) значение i_norm_inf
202         Вызывает std::swap (v (i_norm_inf), v (i))
203         Вызывает project (row (m, i_norm_inf), range (i + 1, size2)).swap (project (row (m, i), range (i + 1, size2)))
204       Иначе
205         Вызывает BOOST_UBLAS_CHECK (pm (i) == i_norm_inf, external_logic ())
207       Вызывает project (column (mr, i), range (i + 1, size1)).assign ( project (v, range (i + 1, size1)) / v (i))
209       Если (i_norm_inf != i)
210         Вызывает project (row (mr, i_norm_inf), range (0, i)).swap (project (row (mr, i), range (0, i)))
212     Иначе
212       Если (singular == 0)
213         Записывает в singular значение i + 1
215     Записывает в mr (i, i) значение v (i)
217   Вызывает m.assign (mr)
218   Ветка препроцессора — #else
219     Объявляет — matrix_type lr (m);
220     Объявляет — matrix_type ur (m);
221     Вызывает lr.assign (identity_matrix<value_type> (size1, size2))
222     Вызывает ur.assign (zero_matrix<value_type> (size1, size2))
223     Объявляет — vector_type v (size1);
224     Цикл — for (size_type i = 0; i < size; ++ i)
225       Объявляет — matrix_range<matrix_type> lrr (project (lr, range (0, i), range (0, i)));
226       Объявляет — vector_range<matrix_column<matrix_type> > urr (project (column (ur, i), range (0, i)));
227       Вызывает urr.assign (project (column (m, i), range (0, i)))
228       Вызывает inplace_solve (lrr, urr, unit_lower_tag ())
229       Вызывает project (v, range (i, size1)).assign ( project (column (m, i), range (i, size1)) - axpy_prod<vector_type> (project (lr, range (i, size1), range (0, i)), urr))
232       Объявляет — size_type i_norm_inf = i + index_norm_inf (project (v, range (i, size1)));
233       Вызывает BOOST_UBLAS_CHECK (i_norm_inf < size1, external_logic ())
234       Если (v (i_norm_inf) != value_type/*zero*/())
235         Если (i_norm_inf != i)
236           Записывает в pm (i) значение i_norm_inf
237           Вызывает std::swap (v (i_norm_inf), v (i))
238           Вызывает project (row (m, i_norm_inf), range (i + 1, size2)).swap (project (row (m, i), range (i + 1, size2)))
239         Иначе
240           Вызывает BOOST_UBLAS_CHECK (pm (i) == i_norm_inf, external_logic ())
242         Вызывает project (column (lr, i), range (i + 1, size1)).assign ( project (v, range (i + 1, size1)) / v (i))
244         Если (i_norm_inf != i)
245           Вызывает project (row (lr, i_norm_inf), range (0, i)).swap (project (row (lr, i), range (0, i)))
247       Иначе
247         Если (singular == 0)
248           Записывает в singular значение i + 1
250       Записывает в ur (i, i) значение v (i)
252     Вызывает m.assign (triangular_adaptor<matrix_type, strict_lower> (lr) + triangular_adaptor<matrix_type, upper> (ur))
255 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
256   Вызывает swap_rows (pm, cm)
257   Вызывает BOOST_UBLAS_CHECK (singular != 0 || detail::expression_type_check (prod (triangular_adaptor<matrix_type, unit_lower> (m), triangular_adaptor<matrix_type, upper> (m)), cm), internal_logic ())
261 Возвращает singular
```

<a id="sym-1709414"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 266 · function

```
void boost::numeric::ublas::lu_substitute(const M & m,vector_expression<E> & e)
```

AST · строки 266–282

```
267 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
268   Операция — typedef const M const_matrix_type;
269   Операция — typedef vector<typename E::value_type> vector_type;
271   Объявляет — vector_type cv1 (e);
273 Вызывает inplace_solve (m, e, unit_lower_tag ())
274 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
275   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (triangular_adaptor<const_matrix_type, unit_lower> (m), e), cv1), internal_logic ())
276   Объявляет — vector_type cv2 (e);
278 Вызывает inplace_solve (m, e, upper_tag ())
279 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
280   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (triangular_adaptor<const_matrix_type, upper> (m), e), cv2), internal_logic ())
```

<a id="sym-1709415"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 284 · function

```
void boost::numeric::ublas::lu_substitute(const M & m,matrix_expression<E> & e)
```

AST · строки 284–300

```
285 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
286   Операция — typedef const M const_matrix_type;
287   Операция — typedef matrix<typename E::value_type> matrix_type;
289   Объявляет — matrix_type cm1 (e);
291 Вызывает inplace_solve (m, e, unit_lower_tag ())
292 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
293   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (triangular_adaptor<const_matrix_type, unit_lower> (m), e), cm1), internal_logic ())
294   Объявляет — matrix_type cm2 (e);
296 Вызывает inplace_solve (m, e, upper_tag ())
297 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
298   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (triangular_adaptor<const_matrix_type, upper> (m), e), cm2), internal_logic ())
```

<a id="sym-1709416"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 302 · function

```
void boost::numeric::ublas::lu_substitute(const M & m,const permutation_matrix<PMT,PMA> & pm,MV & mv)
```

AST · строки 302–305

```
303 Вызывает swap_rows (pm, mv)
304 Вызывает lu_substitute (m, mv)
```

<a id="sym-1709417"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 307 · function

```
void boost::numeric::ublas::lu_substitute(vector_expression<E> & e,const M & m)
```

AST · строки 307–323

```
308 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
309   Операция — typedef const M const_matrix_type;
310   Операция — typedef vector<typename E::value_type> vector_type;
312   Объявляет — vector_type cv1 (e);
314 Вызывает inplace_solve (e, m, upper_tag ())
315 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
316   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (e, triangular_adaptor<const_matrix_type, upper> (m)), cv1), internal_logic ())
317   Объявляет — vector_type cv2 (e);
319 Вызывает inplace_solve (e, m, unit_lower_tag ())
320 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
321   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (e, triangular_adaptor<const_matrix_type, unit_lower> (m)), cv2), internal_logic ())
```

<a id="sym-1709418"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 325 · function

```
void boost::numeric::ublas::lu_substitute(matrix_expression<E> & e,const M & m)
```

AST · строки 325–341

```
326 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
327   Операция — typedef const M const_matrix_type;
328   Операция — typedef matrix<typename E::value_type> matrix_type;
330   Объявляет — matrix_type cm1 (e);
332 Вызывает inplace_solve (e, m, upper_tag ())
333 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
334   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (e, triangular_adaptor<const_matrix_type, upper> (m)), cm1), internal_logic ())
335   Объявляет — matrix_type cm2 (e);
337 Вызывает inplace_solve (e, m, unit_lower_tag ())
338 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
339   Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (prod (e, triangular_adaptor<const_matrix_type, unit_lower> (m)), cm2), internal_logic ())
```

<a id="sym-1709419"></a>

## boost::numeric::ublas::lu_substitute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/lu.hpp, строка 343 · function

```
void boost::numeric::ublas::lu_substitute(MV & mv,const M & m,const permutation_matrix<PMT,PMA> & pm)
```

AST · строки 343–346

```
344 Вызывает swap_rows (pm, mv)
345 Вызывает lu_substitute (mv, m)
```

<a id="sym-1709420"></a>

## boost::numeric::ublas::detail::matrix_resize_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 50 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::matrix_resize_preserve(M & m,M & temporary)
```

AST · строки 50–74

```
51 Операция — typedef L layout_type;
52 Операция — typedef typename M::size_type size_type;
53 Объявляет — const size_type msize1 (m.size1 ());
54 Объявляет — const size_type msize2 (m.size2 ());
55 Объявляет — const size_type size1 (temporary.size1 ());
56 Объявляет — const size_type size2 (temporary.size2 ());
58 Объявляет — const size_type size1_min = (std::min) (size1, msize1);
59 Объявляет — const size_type size2_min = (std::min) (size2, msize2);
61 Объявляет — const size_type major_size = layout_type::size_M (size1_min, size2_min);
62 Объявляет — const size_type minor_size = layout_type::size_m (size1_min, size2_min);
64 Цикл — for (size_type major = 0; major != major_size; ++major)
65   Цикл — for (size_type minor = 0; minor != minor_size; ++minor)
67     Объявляет — const size_type i1 = layout_type::index_M(major, minor);
68     Объявляет — const size_type i2 = layout_type::index_m(major, minor);
69     Записывает в temporary.data () [layout_type::element (i1, size1, i2, size2)] значение m.data() [layout_type::element (i1, msize1, i2, msize2)]
73 Вызывает m.assign_temporary (temporary)
```

<a id="sym-1709421"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::matrix()
```

AST · строки 122–124

```
122 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ ()
124 Пустое тело функции.
```

<a id="sym-1709422"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 131 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::matrix(size_type size1,size_type size2)
```

AST · строки 131–134

```
131 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (layout_type::storage_size (size1, size2))
133 Пустое тело функции.
```

<a id="sym-1709423"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 141 · function

```
boost::numeric::ublas::matrix::matrix(size_type size1,size_type size2,const value_type & init)
```

AST · строки 141–144

```
141 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (layout_type::storage_size (size1, size2), init)
143 Пустое тело функции.
```

<a id="sym-1709424"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 152 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::matrix(size_type size1,size_type size2,const array_type & data)
```

AST · строки 152–154

```
152 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (data)
154 Пустое тело функции.
```

<a id="sym-1709425"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 160 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::matrix(const matrix & m)
```

AST · строки 160–162

```
160 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
162 Пустое тело функции.
```

<a id="sym-1709426"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 169 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::matrix(const matrix_expression<AE> & ae)
```

AST · строки 169–173

```
169 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ (layout_type::storage_size (size1_, size2_))
172 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1709427"></a>

## boost::numeric::ublas::matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 180 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::size1() const
```

AST · строки 180–182

```
181 Возвращает size1_
```

<a id="sym-1709428"></a>

## boost::numeric::ublas::matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 188 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::size2() const
```

AST · строки 188–190

```
189 Возвращает size2_
```

<a id="sym-1709429"></a>

## boost::numeric::ublas::matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 197 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::matrix::data() const
```

Границы Ctags · строки 197–199

```
198 Возвращает data_
```

<a id="sym-1709430"></a>

## boost::numeric::ublas::matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 204 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::matrix::data()
```

Границы Ctags · строки 204–206

```
205 Возвращает data_
```

<a id="sym-1709431"></a>

## boost::numeric::ublas::matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 217–227

```
218 Если (preserve)
219   Объявляет — self_type temporary (size1, size2);
220   Вызывает detail::matrix_resize_preserve<layout_type> (*this, temporary)
222 Иначе
223   Вызывает data ().resize (layout_type::storage_size (size1, size2))
224   Записывает в size1_ значение size1
225   Записывает в size2_ значение size2
```

<a id="sym-1709432"></a>

## boost::numeric::ublas::matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 237 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::operator () (size_type i,size_type j) const
```

AST · строки 237–239

```
238 Возвращает data () [layout_type::element (i, size1_, j, size2_)]
```

<a id="sym-1709433"></a>

## boost::numeric::ublas::matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 247 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::at_element(size_type i,size_type j)
```

AST · строки 247–249

```
248 Возвращает data () [layout_type::element (i, size1_, j, size2_)]
```

<a id="sym-1709434"></a>

## boost::numeric::ublas::matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 257 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::operator () (size_type i,size_type j)
```

AST · строки 257–259

```
258 Возвращает at_element (i, j)
```

<a id="sym-1709435"></a>

## boost::numeric::ublas::matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 267 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::operator () (size_type i)
```

AST · строки 267–269

```
268 Возвращает data()[i]
```

<a id="sym-1709436"></a>

## boost::numeric::ublas::matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 272 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::operator () (size_type i) const
```

AST · строки 272–274

```
273 Возвращает data()[i]
```

<a id="sym-1709437"></a>

## boost::numeric::ublas::matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 294–296

```
295 Возвращает (at_element (i, j) = t)
```

<a id="sym-1709438"></a>

## boost::numeric::ublas::matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 305 · function

```
void boost::numeric::ublas::matrix::erase_element(size_type i,size_type j)
```

AST · строки 305–307

```
306 Записывает в at_element (i, j) значение value_type/*zero*/()
```

<a id="sym-1709439"></a>

## boost::numeric::ublas::matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 316 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix::clear()
```

AST · строки 316–318

```
317 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1709440"></a>

## boost::numeric::ublas::matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 325 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator =(matrix m)
```

Границы Ctags · строки 325–328

```
326 Вызывает assign_temporary(m)
327 Возвращает *this
```

<a id="sym-1709441"></a>

## boost::numeric::ublas::matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator =(const matrix & m)
```

Границы Ctags · строки 331–336

```
332 Записывает в size1_ значение m.size1_
333 Записывает в size2_ значение m.size2_
334 Записывает в data () значение m.data ()
335 Возвращает *this
```

<a id="sym-1709442"></a>

## boost::numeric::ublas::matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 340 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 340–344

```
341 Вызывает resize (m ().size1 (), m ().size2 (), false)
342 Вызывает assign (m)
343 Возвращает *this
```

<a id="sym-1709443"></a>

## boost::numeric::ublas::matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 346 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::assign_temporary(matrix & m)
```

Границы Ctags · строки 346–349

```
347 Вызывает swap (m)
348 Возвращает *this
```

<a id="sym-1709444"></a>

## boost::numeric::ublas::matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 352 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 352–355

```
353 Объявляет — self_type temporary (ae);
354 Возвращает assign_temporary (temporary)
```

<a id="sym-1709445"></a>

## boost::numeric::ublas::matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 358 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 358–361

```
359 Вызывает matrix_assign<scalar_assign> (*this, ae)
360 Возвращает *this
```

<a id="sym-1709446"></a>

## boost::numeric::ublas::matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 364 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 364–367

```
365 Объявляет — self_type temporary (*this + ae);
366 Возвращает assign_temporary (temporary)
```

<a id="sym-1709447"></a>

## boost::numeric::ublas::matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 370 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 370–373

```
371 Вызывает plus_assign (m)
372 Возвращает *this
```

<a id="sym-1709448"></a>

## boost::numeric::ublas::matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 376 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 376–379

```
377 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
378 Возвращает *this
```

<a id="sym-1709449"></a>

## boost::numeric::ublas::matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 382 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 382–385

```
383 Объявляет — self_type temporary (*this - ae);
384 Возвращает assign_temporary (temporary)
```

<a id="sym-1709450"></a>

## boost::numeric::ublas::matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 388 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 388–391

```
389 Вызывает minus_assign (m)
390 Возвращает *this
```

<a id="sym-1709451"></a>

## boost::numeric::ublas::matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 394 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 394–397

```
395 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
396 Возвращает *this
```

<a id="sym-1709452"></a>

## boost::numeric::ublas::matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 400 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator *=(const AT & at)
```

Границы Ctags · строки 400–403

```
401 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
402 Возвращает *this
```

<a id="sym-1709453"></a>

## boost::numeric::ublas::matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 406 · function

```
BOOST_UBLAS_INLINE matrix & boost::numeric::ublas::matrix::operator /=(const AT & at)
```

Границы Ctags · строки 406–409

```
407 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
408 Возвращает *this
```

<a id="sym-1709454"></a>

## boost::numeric::ublas::matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 413 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix::swap(matrix & m)
```

AST · строки 413–419

```
414 Если (this != &m)
415   Вызывает std::swap (size1_, m.size1_)
416   Вызывает std::swap (size2_, m.size2_)
417   Вызывает data ().swap (m.data ())
```

<a id="sym-1709455"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 421 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix & m1,matrix & m2)
```

AST · строки 421–423

```
422 Вызывает m1.swap (m2)
```

<a id="sym-1709456"></a>

## boost::numeric::ublas::matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 450 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix::find1(int,size_type i,size_type j) const
```

AST · строки 450–456

```
451 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
452   Возвращает const_iterator1 (*this, i, j)
453   Ветка препроцессора — #else
454     Возвращает const_iterator1 (*this, data ().begin () + layout_type::address (i, size1_, j, size2_))
```

<a id="sym-1709457"></a>

## boost::numeric::ublas::matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 458 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix::find1(int,size_type i,size_type j)
```

AST · строки 458–464

```
459 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
460   Возвращает iterator1 (*this, i, j)
461   Ветка препроцессора — #else
462     Возвращает iterator1 (*this, data ().begin () + layout_type::address (i, size1_, j, size2_))
```

<a id="sym-1709458"></a>

## boost::numeric::ublas::matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix::find2(int,size_type i,size_type j) const
```

AST · строки 466–472

```
467 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
468   Возвращает const_iterator2 (*this, i, j)
469   Ветка препроцессора — #else
470     Возвращает const_iterator2 (*this, data ().begin () + layout_type::address (i, size1_, j, size2_))
```

<a id="sym-1709459"></a>

## boost::numeric::ublas::matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 474 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix::find2(int,size_type i,size_type j)
```

AST · строки 474–480

```
475 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
476   Возвращает iterator2 (*this, i, j)
477   Ветка препроцессора — #else
478     Возвращает iterator2 (*this, data ().begin () + layout_type::address (i, size1_, j, size2_))
```

<a id="sym-1709460"></a>

## boost::numeric::ublas::matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 499 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator1::const_iterator1()
```

AST · строки 499–500

```
499 Инициализирует — : container_const_reference<self_type> (), it_ ()
500 Пустое тело функции.
```

<a id="sym-1709461"></a>

## boost::numeric::ublas::matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 502 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator1::const_iterator1(const self_type & m,const const_subiterator_type & it)
```

AST · строки 502–503

```
502 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
503 Пустое тело функции.
```

<a id="sym-1709462"></a>

## boost::numeric::ublas::matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 505 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 505–506

```
505 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
506 Пустое тело функции.
```

<a id="sym-1709463"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 510 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 510–513

```
511 Вызывает layout_type::increment_i (it_, (*this) ().size1 (), (*this) ().size2 ())
512 Возвращает *this
```

<a id="sym-1709464"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix::const_iterator1::operator --()
```

Границы Ctags · строки 515–518

```
516 Вызывает layout_type::decrement_i (it_, (*this) ().size1 (), (*this) ().size2 ())
517 Возвращает *this
```

<a id="sym-1709465"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 520 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 520–523

```
521 Вызывает layout_type::increment_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
522 Возвращает *this
```

<a id="sym-1709466"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 525 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 525–528

```
526 Вызывает layout_type::decrement_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
527 Возвращает *this
```

<a id="sym-1709467"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 530 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 530–533

```
531 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
532 Возвращает layout_type::distance_i (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709468"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 537 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::const_iterator1::operator *() const
```

AST · строки 537–541

```
538 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
539 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
540 Возвращает *it_
```

<a id="sym-1709469"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 543 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 543–545

```
544 Возвращает *(*this + n)
```

<a id="sym-1709470"></a>

## boost::numeric::ublas::matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 552 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix::const_iterator1::begin() const
```

AST · строки 552–555

```
553 Объявляет — const self_type &m = (*this) ();
554 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709471"></a>

## boost::numeric::ublas::matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 560 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix::const_iterator1::cbegin() const
```

AST · строки 560–562

```
561 Возвращает begin ()
```

<a id="sym-1709472"></a>

## boost::numeric::ublas::matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 567 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix::const_iterator1::end() const
```

AST · строки 567–570

```
568 Объявляет — const self_type &m = (*this) ();
569 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709473"></a>

## boost::numeric::ublas::matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 575 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix::const_iterator1::cend() const
```

AST · строки 575–577

```
576 Возвращает end ()
```

<a id="sym-1709474"></a>

## boost::numeric::ublas::matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 582 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix::const_iterator1::rbegin() const
```

AST · строки 582–584

```
583 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709475"></a>

## boost::numeric::ublas::matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 589 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix::const_iterator1::crbegin() const
```

AST · строки 589–591

```
590 Возвращает rbegin ()
```

<a id="sym-1709476"></a>

## boost::numeric::ublas::matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 596 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix::const_iterator1::rend() const
```

AST · строки 596–598

```
597 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709477"></a>

## boost::numeric::ublas::matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 603 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix::const_iterator1::crend() const
```

AST · строки 603–605

```
604 Возвращает rend ()
```

<a id="sym-1709478"></a>

## boost::numeric::ublas::matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 610 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::const_iterator1::index1() const
```

AST · строки 610–613

```
611 Объявляет — const self_type &m = (*this) ();
612 Возвращает layout_type::index_i (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709479"></a>

## boost::numeric::ublas::matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 615 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::const_iterator1::index2() const
```

AST · строки 615–618

```
616 Объявляет — const self_type &m = (*this) ();
617 Возвращает layout_type::index_j (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709480"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 622 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 622–626

```
623 Вызывает container_const_reference<self_type>::assign (&it ())
624 Записывает в it_ значение it.it_
625 Возвращает *this
```

<a id="sym-1709481"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 630 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 630–633

```
631 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
632 Возвращает it_ == it.it_
```

<a id="sym-1709482"></a>

## boost::numeric::ublas::matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 635 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 635–638

```
636 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
637 Возвращает it_ < it.it_
```

<a id="sym-1709483"></a>

## boost::numeric::ublas::matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 648 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix::begin1() const
```

AST · строки 648–650

```
649 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709484"></a>

## boost::numeric::ublas::matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 652 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix::cbegin1() const
```

AST · строки 652–654

```
653 Возвращает begin1 ()
```

<a id="sym-1709485"></a>

## boost::numeric::ublas::matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 656 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix::end1() const
```

AST · строки 656–658

```
657 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1709486"></a>

## boost::numeric::ublas::matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 660 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix::cend1() const
```

AST · строки 660–662

```
661 Возвращает end1 ()
```

<a id="sym-1709487"></a>

## boost::numeric::ublas::matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 680 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::iterator1::iterator1()
```

AST · строки 680–681

```
680 Инициализирует — : container_reference<self_type> (), it_ ()
681 Пустое тело функции.
```

<a id="sym-1709488"></a>

## boost::numeric::ublas::matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 683 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::iterator1::iterator1(self_type & m,const subiterator_type & it)
```

AST · строки 683–684

```
683 Инициализирует — : container_reference<self_type> (m), it_ (it)
684 Пустое тело функции.
```

<a id="sym-1709489"></a>

## boost::numeric::ublas::matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 688 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix::iterator1::operator ++()
```

Границы Ctags · строки 688–691

```
689 Вызывает layout_type::increment_i (it_, (*this) ().size1 (), (*this) ().size2 ())
690 Возвращает *this
```

<a id="sym-1709490"></a>

## boost::numeric::ublas::matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix::iterator1::operator --()
```

Границы Ctags · строки 693–696

```
694 Вызывает layout_type::decrement_i (it_, (*this) ().size1 (), (*this) ().size2 ())
695 Возвращает *this
```

<a id="sym-1709491"></a>

## boost::numeric::ublas::matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 698 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 698–701

```
699 Вызывает layout_type::increment_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
700 Возвращает *this
```

<a id="sym-1709492"></a>

## boost::numeric::ublas::matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 703 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 703–706

```
704 Вызывает layout_type::decrement_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
705 Возвращает *this
```

<a id="sym-1709493"></a>

## boost::numeric::ublas::matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 708 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 708–711

```
709 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
710 Возвращает layout_type::distance_i (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709494"></a>

## boost::numeric::ublas::matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 715 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::iterator1::operator *() const
```

AST · строки 715–719

```
716 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
717 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
718 Возвращает *it_
```

<a id="sym-1709495"></a>

## boost::numeric::ublas::matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 721 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 721–723

```
722 Возвращает *(*this + n)
```

<a id="sym-1709496"></a>

## boost::numeric::ublas::matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 730 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix::iterator1::begin() const
```

AST · строки 730–733

```
731 Объявляет — self_type &m = (*this) ();
732 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709497"></a>

## boost::numeric::ublas::matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 738 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix::iterator1::end() const
```

AST · строки 738–741

```
739 Объявляет — self_type &m = (*this) ();
740 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709498"></a>

## boost::numeric::ublas::matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 746 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix::iterator1::rbegin() const
```

AST · строки 746–748

```
747 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1709499"></a>

## boost::numeric::ublas::matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 753 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix::iterator1::rend() const
```

AST · строки 753–755

```
754 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1709500"></a>

## boost::numeric::ublas::matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 760 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::iterator1::index1() const
```

AST · строки 760–763

```
761 Объявляет — self_type &m = (*this) ();
762 Возвращает layout_type::index_i (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709501"></a>

## boost::numeric::ublas::matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 765 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::iterator1::index2() const
```

AST · строки 765–768

```
766 Объявляет — self_type &m = (*this) ();
767 Возвращает layout_type::index_j (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709502"></a>

## boost::numeric::ublas::matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 772 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 772–776

```
773 Вызывает container_reference<self_type>::assign (&it ())
774 Записывает в it_ значение it.it_
775 Возвращает *this
```

<a id="sym-1709503"></a>

## boost::numeric::ublas::matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 780 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 780–783

```
781 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
782 Возвращает it_ == it.it_
```

<a id="sym-1709504"></a>

## boost::numeric::ublas::matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 785 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 785–788

```
786 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
787 Возвращает it_ < it.it_
```

<a id="sym-1709505"></a>

## boost::numeric::ublas::matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 798 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix::begin1()
```

AST · строки 798–800

```
799 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709506"></a>

## boost::numeric::ublas::matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 802 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix::end1()
```

AST · строки 802–804

```
803 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1709507"></a>

## boost::numeric::ublas::matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 822 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator2::const_iterator2()
```

AST · строки 822–823

```
822 Инициализирует — : container_const_reference<self_type> (), it_ ()
823 Пустое тело функции.
```

<a id="sym-1709508"></a>

## boost::numeric::ublas::matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 825 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator2::const_iterator2(const self_type & m,const const_subiterator_type & it)
```

AST · строки 825–826

```
825 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
826 Пустое тело функции.
```

<a id="sym-1709509"></a>

## boost::numeric::ublas::matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 828 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 828–829

```
828 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
829 Пустое тело функции.
```

<a id="sym-1709510"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 833 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 833–836

```
834 Вызывает layout_type::increment_j (it_, (*this) ().size1 (), (*this) ().size2 ())
835 Возвращает *this
```

<a id="sym-1709511"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 838 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix::const_iterator2::operator --()
```

Границы Ctags · строки 838–841

```
839 Вызывает layout_type::decrement_j (it_, (*this) ().size1 (), (*this) ().size2 ())
840 Возвращает *this
```

<a id="sym-1709512"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 843 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 843–846

```
844 Вызывает layout_type::increment_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
845 Возвращает *this
```

<a id="sym-1709513"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 848 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 848–851

```
849 Вызывает layout_type::decrement_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
850 Возвращает *this
```

<a id="sym-1709514"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 853 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 853–856

```
854 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
855 Возвращает layout_type::distance_j (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709515"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 860 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::const_iterator2::operator *() const
```

AST · строки 860–864

```
861 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
862 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
863 Возвращает *it_
```

<a id="sym-1709516"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 866 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 866–868

```
867 Возвращает *(*this + n)
```

<a id="sym-1709517"></a>

## boost::numeric::ublas::matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 875 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix::const_iterator2::begin() const
```

AST · строки 875–878

```
876 Объявляет — const self_type &m = (*this) ();
877 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709518"></a>

## boost::numeric::ublas::matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix::const_iterator2::cbegin() const
```

AST · строки 883–885

```
884 Возвращает begin ()
```

<a id="sym-1709519"></a>

## boost::numeric::ublas::matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 890 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix::const_iterator2::end() const
```

AST · строки 890–893

```
891 Объявляет — const self_type &m = (*this) ();
892 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709520"></a>

## boost::numeric::ublas::matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 898 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix::const_iterator2::cend() const
```

AST · строки 898–900

```
899 Возвращает end ()
```

<a id="sym-1709521"></a>

## boost::numeric::ublas::matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 905 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix::const_iterator2::rbegin() const
```

AST · строки 905–907

```
906 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709522"></a>

## boost::numeric::ublas::matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 912 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix::const_iterator2::crbegin() const
```

AST · строки 912–914

```
913 Возвращает rbegin ()
```

<a id="sym-1709523"></a>

## boost::numeric::ublas::matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 919 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix::const_iterator2::rend() const
```

AST · строки 919–921

```
920 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709524"></a>

## boost::numeric::ublas::matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 926 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix::const_iterator2::crend() const
```

AST · строки 926–928

```
927 Возвращает rend ()
```

<a id="sym-1709525"></a>

## boost::numeric::ublas::matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 933 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::const_iterator2::index1() const
```

AST · строки 933–936

```
934 Объявляет — const self_type &m = (*this) ();
935 Возвращает layout_type::index_i (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709526"></a>

## boost::numeric::ublas::matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 938 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::const_iterator2::index2() const
```

AST · строки 938–941

```
939 Объявляет — const self_type &m = (*this) ();
940 Возвращает layout_type::index_j (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709527"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 945 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 945–949

```
946 Вызывает container_const_reference<self_type>::assign (&it ())
947 Записывает в it_ значение it.it_
948 Возвращает *this
```

<a id="sym-1709528"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 953 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 953–956

```
954 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
955 Возвращает it_ == it.it_
```

<a id="sym-1709529"></a>

## boost::numeric::ublas::matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 958 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 958–961

```
959 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
960 Возвращает it_ < it.it_
```

<a id="sym-1709530"></a>

## boost::numeric::ublas::matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 971 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix::begin2() const
```

AST · строки 971–973

```
972 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709531"></a>

## boost::numeric::ublas::matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 975 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix::cbegin2() const
```

AST · строки 975–977

```
976 Возвращает begin2 ()
```

<a id="sym-1709532"></a>

## boost::numeric::ublas::matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 979 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix::end2() const
```

AST · строки 979–981

```
980 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1709533"></a>

## boost::numeric::ublas::matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 983 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix::cend2() const
```

AST · строки 983–985

```
984 Возвращает end2 ()
```

<a id="sym-1709534"></a>

## boost::numeric::ublas::matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1003 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::iterator2::iterator2()
```

AST · строки 1003–1004

```
1003 Инициализирует — : container_reference<self_type> (), it_ ()
1004 Пустое тело функции.
```

<a id="sym-1709535"></a>

## boost::numeric::ublas::matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1006 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix::iterator2::iterator2(self_type & m,const subiterator_type & it)
```

AST · строки 1006–1007

```
1006 Инициализирует — : container_reference<self_type> (m), it_ (it)
1007 Пустое тело функции.
```

<a id="sym-1709536"></a>

## boost::numeric::ublas::matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1011 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix::iterator2::operator ++()
```

Границы Ctags · строки 1011–1014

```
1012 Вызывает layout_type::increment_j (it_, (*this) ().size1 (), (*this) ().size2 ())
1013 Возвращает *this
```

<a id="sym-1709537"></a>

## boost::numeric::ublas::matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1016 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix::iterator2::operator --()
```

Границы Ctags · строки 1016–1019

```
1017 Вызывает layout_type::decrement_j (it_, (*this) ().size1 (), (*this) ().size2 ())
1018 Возвращает *this
```

<a id="sym-1709538"></a>

## boost::numeric::ublas::matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1021 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1021–1024

```
1022 Вызывает layout_type::increment_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1023 Возвращает *this
```

<a id="sym-1709539"></a>

## boost::numeric::ublas::matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1026–1029

```
1027 Вызывает layout_type::decrement_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1028 Возвращает *this
```

<a id="sym-1709540"></a>

## boost::numeric::ublas::matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1031 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 1031–1034

```
1032 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1033 Возвращает layout_type::distance_j (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709541"></a>

## boost::numeric::ublas::matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1038 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::iterator2::operator *() const
```

AST · строки 1038–1042

```
1039 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1040 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1041 Возвращает *it_
```

<a id="sym-1709542"></a>

## boost::numeric::ublas::matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1044 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 1044–1046

```
1045 Возвращает *(*this + n)
```

<a id="sym-1709543"></a>

## boost::numeric::ublas::matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1053 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix::iterator2::begin() const
```

AST · строки 1053–1056

```
1054 Объявляет — self_type &m = (*this) ();
1055 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709544"></a>

## boost::numeric::ublas::matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1061 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix::iterator2::end() const
```

AST · строки 1061–1064

```
1062 Объявляет — self_type &m = (*this) ();
1063 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709545"></a>

## boost::numeric::ublas::matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1069 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix::iterator2::rbegin() const
```

AST · строки 1069–1071

```
1070 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1709546"></a>

## boost::numeric::ublas::matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1076 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix::iterator2::rend() const
```

AST · строки 1076–1078

```
1077 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1709547"></a>

## boost::numeric::ublas::matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1083 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::iterator2::index1() const
```

AST · строки 1083–1086

```
1084 Объявляет — self_type &m = (*this) ();
1085 Возвращает layout_type::index_i (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709548"></a>

## boost::numeric::ublas::matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1088 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix::iterator2::index2() const
```

AST · строки 1088–1091

```
1089 Объявляет — self_type &m = (*this) ();
1090 Возвращает layout_type::index_j (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709549"></a>

## boost::numeric::ublas::matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1095 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1095–1099

```
1096 Вызывает container_reference<self_type>::assign (&it ())
1097 Записывает в it_ значение it.it_
1098 Возвращает *this
```

<a id="sym-1709550"></a>

## boost::numeric::ublas::matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1103 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1103–1106

```
1104 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1105 Возвращает it_ == it.it_
```

<a id="sym-1709551"></a>

## boost::numeric::ublas::matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1108 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 1108–1111

```
1109 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1110 Возвращает it_ < it.it_
```

<a id="sym-1709552"></a>

## boost::numeric::ublas::matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1121 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix::begin2()
```

AST · строки 1121–1123

```
1122 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709553"></a>

## boost::numeric::ublas::matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1125 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix::end2()
```

AST · строки 1125–1127

```
1126 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1709554"></a>

## boost::numeric::ublas::matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1132 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix::rbegin1() const
```

AST · строки 1132–1134

```
1133 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709555"></a>

## boost::numeric::ublas::matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1136 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix::crbegin1() const
```

AST · строки 1136–1138

```
1137 Возвращает rbegin1 ()
```

<a id="sym-1709556"></a>

## boost::numeric::ublas::matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1140 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix::rend1() const
```

AST · строки 1140–1142

```
1141 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709557"></a>

## boost::numeric::ublas::matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1144 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix::crend1() const
```

AST · строки 1144–1146

```
1145 Возвращает rend1 ()
```

<a id="sym-1709558"></a>

## boost::numeric::ublas::matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1149 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix::rbegin1()
```

AST · строки 1149–1151

```
1150 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1709559"></a>

## boost::numeric::ublas::matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1153 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix::rend1()
```

AST · строки 1153–1155

```
1154 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1709560"></a>

## boost::numeric::ublas::matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1158 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix::rbegin2() const
```

AST · строки 1158–1160

```
1159 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709561"></a>

## boost::numeric::ublas::matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1162 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix::crbegin2() const
```

AST · строки 1162–1164

```
1163 Возвращает rbegin2 ()
```

<a id="sym-1709562"></a>

## boost::numeric::ublas::matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1166 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix::rend2() const
```

AST · строки 1166–1168

```
1167 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709563"></a>

## boost::numeric::ublas::matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1170 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix::crend2() const
```

AST · строки 1170–1172

```
1171 Возвращает rend2 ()
```

<a id="sym-1709564"></a>

## boost::numeric::ublas::matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1175 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix::rbegin2()
```

AST · строки 1175–1177

```
1176 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1709565"></a>

## boost::numeric::ublas::matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1179 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix::rend2()
```

AST · строки 1179–1181

```
1180 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1709566"></a>

## boost::numeric::ublas::matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1185 · function

```
void boost::numeric::ublas::matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 1185–1202

```
1189 Объявляет — serialization::collection_size_type s1 (size1_);
1190 Объявляет — serialization::collection_size_type s2 (size2_);
1193 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
1197 Если (Archive::is_loading::value)
1198   Записывает в size1_ значение s1
1199   Записывает в size2_ значение s2
1201 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1709567"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1257 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::fixed_matrix()
```

AST · строки 1257–1259

```
1257 Инициализирует — : matrix_container<self_type> (), data_ ()
1259 Пустое тело функции.
```

<a id="sym-1709568"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1264 · function

```
boost::numeric::ublas::fixed_matrix::fixed_matrix(const value_type & init)
```

AST · строки 1264–1268

```
1264 Инициализирует — : matrix_container<self_type> (), data_ ( )
1267 Вызывает data_.fill(init)
```

<a id="sym-1709569"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1274 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::fixed_matrix(const array_type & data)
```

AST · строки 1274–1276

```
1274 Инициализирует — : matrix_container<self_type> (), data_ (data)
1276 Пустое тело функции.
```

<a id="sym-1709570"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1282 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::fixed_matrix(const fixed_matrix & m)
```

AST · строки 1282–1284

```
1282 Инициализирует — : matrix_container<self_type> (), data_ (m.data_)
1284 Пустое тело функции.
```

<a id="sym-1709571"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1291 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::fixed_matrix(const matrix_expression<AE> & ae)
```

AST · строки 1291–1295

```
1291 Инициализирует — : matrix_container<self_type> (), data_ ()
1294 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1709572"></a>

## boost::numeric::ublas::fixed_matrix::fixed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1302 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::fixed_matrix(value_type v0,Types...vrest)
```

AST · строки 1302–1304

```
1302 Инициализирует — : matrix_container<self_type> (), data_( array_type{ v0, vrest... } )
1304 Пустое тело функции.
```

<a id="sym-1709573"></a>

## boost::numeric::ublas::fixed_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1311 · function

```
BOOST_UBLAS_INLINE BOOST_CONSTEXPR size_type boost::numeric::ublas::fixed_matrix::size1() const
```

Границы Ctags · строки 1311–1313

```
1312 Возвращает M
```

<a id="sym-1709574"></a>

## boost::numeric::ublas::fixed_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1319 · function

```
BOOST_UBLAS_INLINE BOOST_CONSTEXPR size_type boost::numeric::ublas::fixed_matrix::size2() const
```

Границы Ctags · строки 1319–1321

```
1320 Возвращает N
```

<a id="sym-1709575"></a>

## boost::numeric::ublas::fixed_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1328 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::fixed_matrix::data() const
```

Границы Ctags · строки 1328–1330

```
1329 Возвращает data_
```

<a id="sym-1709576"></a>

## boost::numeric::ublas::fixed_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1335 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::fixed_matrix::data()
```

Границы Ctags · строки 1335–1337

```
1336 Возвращает data_
```

<a id="sym-1709577"></a>

## boost::numeric::ublas::fixed_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1348 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_matrix::operator () (size_type i,size_type j) const
```

AST · строки 1348–1350

```
1349 Возвращает data () [layout_type::element (i, M, j, N)]
```

<a id="sym-1709578"></a>

## boost::numeric::ublas::fixed_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1358 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::at_element(size_type i,size_type j)
```

AST · строки 1358–1360

```
1359 Возвращает data () [layout_type::element (i, M, j, N)]
```

<a id="sym-1709579"></a>

## boost::numeric::ublas::fixed_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1368 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::operator () (size_type i,size_type j)
```

AST · строки 1368–1370

```
1369 Возвращает at_element (i, j)
```

<a id="sym-1709580"></a>

## boost::numeric::ublas::fixed_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1381 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 1381–1383

```
1382 Возвращает (at_element (i, j) = t)
```

<a id="sym-1709581"></a>

## boost::numeric::ublas::fixed_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1392 · function

```
void boost::numeric::ublas::fixed_matrix::erase_element(size_type i,size_type j)
```

AST · строки 1392–1394

```
1393 Записывает в at_element (i, j) значение value_type/*zero*/()
```

<a id="sym-1709582"></a>

## boost::numeric::ublas::fixed_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1403 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fixed_matrix::clear()
```

AST · строки 1403–1405

```
1404 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1709583"></a>

## boost::numeric::ublas::fixed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1412 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator =(fixed_matrix m)
```

Границы Ctags · строки 1412–1415

```
1413 Вызывает assign_temporary(m)
1414 Возвращает *this
```

<a id="sym-1709584"></a>

## boost::numeric::ublas::fixed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1418 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator =(const fixed_matrix & m)
```

Границы Ctags · строки 1418–1421

```
1419 Записывает в data () значение m.data ()
1420 Возвращает *this
```

<a id="sym-1709585"></a>

## boost::numeric::ublas::fixed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1425 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 1425–1429

```
1426 Вызывает resize (m ().size1 (), m ().size2 (), false)
1427 Вызывает assign (m)
1428 Возвращает *this
```

<a id="sym-1709586"></a>

## boost::numeric::ublas::fixed_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1431 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::assign_temporary(fixed_matrix & m)
```

Границы Ctags · строки 1431–1434

```
1432 Вызывает swap (m)
1433 Возвращает *this
```

<a id="sym-1709587"></a>

## boost::numeric::ublas::fixed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1437 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1437–1440

```
1438 Объявляет — self_type temporary (ae);
1439 Возвращает assign_temporary (temporary)
```

<a id="sym-1709588"></a>

## boost::numeric::ublas::fixed_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1443 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1443–1446

```
1444 Вызывает matrix_assign<scalar_assign> (*this, ae)
1445 Возвращает *this
```

<a id="sym-1709589"></a>

## boost::numeric::ublas::fixed_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1449 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1449–1452

```
1450 Объявляет — self_type temporary (*this + ae);
1451 Возвращает assign_temporary (temporary)
```

<a id="sym-1709590"></a>

## boost::numeric::ublas::fixed_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1455 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 1455–1458

```
1456 Вызывает plus_assign (m)
1457 Возвращает *this
```

<a id="sym-1709591"></a>

## boost::numeric::ublas::fixed_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1461 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1461–1464

```
1462 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
1463 Возвращает *this
```

<a id="sym-1709592"></a>

## boost::numeric::ublas::fixed_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1467 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1467–1470

```
1468 Объявляет — self_type temporary (*this - ae);
1469 Возвращает assign_temporary (temporary)
```

<a id="sym-1709593"></a>

## boost::numeric::ublas::fixed_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1473 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 1473–1476

```
1474 Вызывает minus_assign (m)
1475 Возвращает *this
```

<a id="sym-1709594"></a>

## boost::numeric::ublas::fixed_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1479 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1479–1482

```
1480 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
1481 Возвращает *this
```

<a id="sym-1709595"></a>

## boost::numeric::ublas::fixed_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1485 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 1485–1488

```
1486 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1487 Возвращает *this
```

<a id="sym-1709596"></a>

## boost::numeric::ublas::fixed_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1491 · function

```
BOOST_UBLAS_INLINE fixed_matrix & boost::numeric::ublas::fixed_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 1491–1494

```
1492 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1493 Возвращает *this
```

<a id="sym-1709597"></a>

## boost::numeric::ublas::fixed_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1498 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fixed_matrix::swap(fixed_matrix & m)
```

AST · строки 1498–1502

```
1499 Если (this != &m)
1500   Вызывает data ().swap (m.data ())
```

<a id="sym-1709598"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1504 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(fixed_matrix & m1,fixed_matrix & m2)
```

AST · строки 1504–1506

```
1505 Вызывает m1.swap (m2)
```

<a id="sym-1709599"></a>

## boost::numeric::ublas::fixed_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::fixed_matrix::find1(int,size_type i,size_type j) const
```

AST · строки 1533–1539

```
1534 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1535   Возвращает const_iterator1 (*this, i, j)
1536   Ветка препроцессора — #else
1537     Возвращает const_iterator1 (*this, data ().begin () + layout_type::address (i, M, j, N))
```

<a id="sym-1709600"></a>

## boost::numeric::ublas::fixed_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1541 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::fixed_matrix::find1(int,size_type i,size_type j)
```

AST · строки 1541–1547

```
1542 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1543   Возвращает iterator1 (*this, i, j)
1544   Ветка препроцессора — #else
1545     Возвращает iterator1 (*this, data ().begin () + layout_type::address (i, M, j, N))
```

<a id="sym-1709601"></a>

## boost::numeric::ublas::fixed_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1549 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::fixed_matrix::find2(int,size_type i,size_type j) const
```

AST · строки 1549–1555

```
1550 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1551   Возвращает const_iterator2 (*this, i, j)
1552   Ветка препроцессора — #else
1553     Возвращает const_iterator2 (*this, data ().begin () + layout_type::address (i, M, j, N))
```

<a id="sym-1709602"></a>

## boost::numeric::ublas::fixed_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1557 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::fixed_matrix::find2(int,size_type i,size_type j)
```

AST · строки 1557–1563

```
1558 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1559   Возвращает iterator2 (*this, i, j)
1560   Ветка препроцессора — #else
1561     Возвращает iterator2 (*this, data ().begin () + layout_type::address (i, M, j, N))
```

<a id="sym-1709603"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1582 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1()
```

AST · строки 1582–1583

```
1582 Инициализирует — : container_const_reference<self_type> (), it_ ()
1583 Пустое тело функции.
```

<a id="sym-1709604"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1585 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1(const self_type & m,const const_subiterator_type & it)
```

AST · строки 1585–1586

```
1585 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
1586 Пустое тело функции.
```

<a id="sym-1709605"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1588 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1588–1589

```
1588 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
1589 Пустое тело функции.
```

<a id="sym-1709606"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1593 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::fixed_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 1593–1596

```
1594 Вызывает layout_type::increment_i (it_, (*this) ().size1 (), (*this) ().size2 ())
1595 Возвращает *this
```

<a id="sym-1709607"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1598 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::fixed_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 1598–1601

```
1599 Вызывает layout_type::decrement_i (it_, (*this) ().size1 (), (*this) ().size2 ())
1600 Возвращает *this
```

<a id="sym-1709608"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1603 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::fixed_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1603–1606

```
1604 Вызывает layout_type::increment_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1605 Возвращает *this
```

<a id="sym-1709609"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1608 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::fixed_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1608–1611

```
1609 Вызывает layout_type::decrement_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1610 Возвращает *this
```

<a id="sym-1709610"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1613 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1613–1616

```
1614 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1615 Возвращает layout_type::distance_i (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709611"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1620 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_matrix::const_iterator1::operator *() const
```

AST · строки 1620–1624

```
1621 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1622 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1623 Возвращает *it_
```

<a id="sym-1709612"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1626 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1626–1628

```
1627 Возвращает *(*this + n)
```

<a id="sym-1709613"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1635 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::begin() const
```

AST · строки 1635–1638

```
1636 Объявляет — const self_type &m = (*this) ();
1637 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709614"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1643 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::cbegin() const
```

AST · строки 1643–1645

```
1644 Возвращает begin ()
```

<a id="sym-1709615"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1650 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::end() const
```

AST · строки 1650–1653

```
1651 Объявляет — const self_type &m = (*this) ();
1652 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709616"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1658 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::cend() const
```

AST · строки 1658–1660

```
1659 Возвращает end ()
```

<a id="sym-1709617"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1665 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::rbegin() const
```

AST · строки 1665–1667

```
1666 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709618"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1672 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::crbegin() const
```

AST · строки 1672–1674

```
1673 Возвращает rbegin ()
```

<a id="sym-1709619"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1679 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::rend() const
```

AST · строки 1679–1681

```
1680 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709620"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::const_iterator1::crend() const
```

AST · строки 1686–1688

```
1687 Возвращает rend ()
```

<a id="sym-1709621"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1693 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::const_iterator1::index1() const
```

AST · строки 1693–1696

```
1694 Объявляет — const self_type &m = (*this) ();
1695 Возвращает layout_type::index_i (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709622"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1698 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::const_iterator1::index2() const
```

AST · строки 1698–1701

```
1699 Объявляет — const self_type &m = (*this) ();
1700 Возвращает layout_type::index_j (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709623"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1705 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::fixed_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1705–1709

```
1706 Вызывает container_const_reference<self_type>::assign (&it ())
1707 Записывает в it_ значение it.it_
1708 Возвращает *this
```

<a id="sym-1709624"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1713 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1713–1716

```
1714 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1715 Возвращает it_ == it.it_
```

<a id="sym-1709625"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1718 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1718–1721

```
1719 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1720 Возвращает it_ < it.it_
```

<a id="sym-1709626"></a>

## boost::numeric::ublas::fixed_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1731 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::fixed_matrix::begin1() const
```

AST · строки 1731–1733

```
1732 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709627"></a>

## boost::numeric::ublas::fixed_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1735 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::fixed_matrix::cbegin1() const
```

AST · строки 1735–1737

```
1736 Возвращает begin1 ()
```

<a id="sym-1709628"></a>

## boost::numeric::ublas::fixed_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1739 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::fixed_matrix::end1() const
```

AST · строки 1739–1741

```
1740 Возвращает find1 (0, M, 0)
```

<a id="sym-1709629"></a>

## boost::numeric::ublas::fixed_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1743 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::fixed_matrix::cend1() const
```

AST · строки 1743–1745

```
1744 Возвращает end1 ()
```

<a id="sym-1709630"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1763 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::iterator1::iterator1()
```

AST · строки 1763–1764

```
1763 Инициализирует — : container_reference<self_type> (), it_ ()
1764 Пустое тело функции.
```

<a id="sym-1709631"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1766 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::iterator1::iterator1(self_type & m,const subiterator_type & it)
```

AST · строки 1766–1767

```
1766 Инициализирует — : container_reference<self_type> (m), it_ (it)
1767 Пустое тело функции.
```

<a id="sym-1709632"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1771 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::fixed_matrix::iterator1::operator ++()
```

Границы Ctags · строки 1771–1774

```
1772 Вызывает layout_type::increment_i (it_, (*this) ().size1 (), (*this) ().size2 ())
1773 Возвращает *this
```

<a id="sym-1709633"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1776 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::fixed_matrix::iterator1::operator --()
```

Границы Ctags · строки 1776–1779

```
1777 Вызывает layout_type::decrement_i (it_, (*this) ().size1 (), (*this) ().size2 ())
1778 Возвращает *this
```

<a id="sym-1709634"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1781 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::fixed_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1781–1784

```
1782 Вызывает layout_type::increment_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1783 Возвращает *this
```

<a id="sym-1709635"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1786 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::fixed_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1786–1789

```
1787 Вызывает layout_type::decrement_i (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1788 Возвращает *this
```

<a id="sym-1709636"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1791 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 1791–1794

```
1792 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1793 Возвращает layout_type::distance_i (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709637"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1798 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::iterator1::operator *() const
```

AST · строки 1798–1802

```
1799 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1800 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1801 Возвращает *it_
```

<a id="sym-1709638"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1804 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 1804–1806

```
1805 Возвращает *(*this + n)
```

<a id="sym-1709639"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1813 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::fixed_matrix::iterator1::begin() const
```

AST · строки 1813–1816

```
1814 Объявляет — self_type &m = (*this) ();
1815 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709640"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1821 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::fixed_matrix::iterator1::end() const
```

AST · строки 1821–1824

```
1822 Объявляет — self_type &m = (*this) ();
1823 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709641"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1829 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::fixed_matrix::iterator1::rbegin() const
```

AST · строки 1829–1831

```
1830 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1709642"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1836 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::fixed_matrix::iterator1::rend() const
```

AST · строки 1836–1838

```
1837 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1709643"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1843 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::iterator1::index1() const
```

AST · строки 1843–1846

```
1844 Объявляет — self_type &m = (*this) ();
1845 Возвращает layout_type::index_i (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709644"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1848 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::iterator1::index2() const
```

AST · строки 1848–1851

```
1849 Объявляет — self_type &m = (*this) ();
1850 Возвращает layout_type::index_j (it_ - m.begin1 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709645"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1855 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::fixed_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 1855–1859

```
1856 Вызывает container_reference<self_type>::assign (&it ())
1857 Записывает в it_ значение it.it_
1858 Возвращает *this
```

<a id="sym-1709646"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1863 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 1863–1866

```
1864 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1865 Возвращает it_ == it.it_
```

<a id="sym-1709647"></a>

## boost::numeric::ublas::fixed_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1868 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 1868–1871

```
1869 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1870 Возвращает it_ < it.it_
```

<a id="sym-1709648"></a>

## boost::numeric::ublas::fixed_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1881 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::fixed_matrix::begin1()
```

AST · строки 1881–1883

```
1882 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709649"></a>

## boost::numeric::ublas::fixed_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1885 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::fixed_matrix::end1()
```

AST · строки 1885–1887

```
1886 Возвращает find1 (0, M, 0)
```

<a id="sym-1709650"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1905 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2()
```

AST · строки 1905–1906

```
1905 Инициализирует — : container_const_reference<self_type> (), it_ ()
1906 Пустое тело функции.
```

<a id="sym-1709651"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1908 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2(const self_type & m,const const_subiterator_type & it)
```

AST · строки 1908–1909

```
1908 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
1909 Пустое тело функции.
```

<a id="sym-1709652"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1911 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 1911–1912

```
1911 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
1912 Пустое тело функции.
```

<a id="sym-1709653"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1916 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::fixed_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 1916–1919

```
1917 Вызывает layout_type::increment_j (it_, (*this) ().size1 (), (*this) ().size2 ())
1918 Возвращает *this
```

<a id="sym-1709654"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1921 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::fixed_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 1921–1924

```
1922 Вызывает layout_type::decrement_j (it_, (*this) ().size1 (), (*this) ().size2 ())
1923 Возвращает *this
```

<a id="sym-1709655"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1926 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::fixed_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1926–1929

```
1927 Вызывает layout_type::increment_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1928 Возвращает *this
```

<a id="sym-1709656"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1931 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::fixed_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1931–1934

```
1932 Вызывает layout_type::decrement_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
1933 Возвращает *this
```

<a id="sym-1709657"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1936 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1936–1939

```
1937 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1938 Возвращает layout_type::distance_j (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709658"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1943 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_matrix::const_iterator2::operator *() const
```

AST · строки 1943–1947

```
1944 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1945 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1946 Возвращает *it_
```

<a id="sym-1709659"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1949 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1949–1951

```
1950 Возвращает *(*this + n)
```

<a id="sym-1709660"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1958 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::begin() const
```

AST · строки 1958–1961

```
1959 Объявляет — const self_type &m = (*this) ();
1960 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709661"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1966 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::cbegin() const
```

AST · строки 1966–1968

```
1967 Возвращает begin ()
```

<a id="sym-1709662"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1973 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::end() const
```

AST · строки 1973–1976

```
1974 Объявляет — const self_type &m = (*this) ();
1975 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709663"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1981 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::cend() const
```

AST · строки 1981–1983

```
1982 Возвращает end ()
```

<a id="sym-1709664"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1988 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::rbegin() const
```

AST · строки 1988–1990

```
1989 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709665"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 1995 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::crbegin() const
```

AST · строки 1995–1997

```
1996 Возвращает rbegin ()
```

<a id="sym-1709666"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2002 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::rend() const
```

AST · строки 2002–2004

```
2003 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709667"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2009 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::const_iterator2::crend() const
```

AST · строки 2009–2011

```
2010 Возвращает rend ()
```

<a id="sym-1709668"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2016 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::const_iterator2::index1() const
```

AST · строки 2016–2019

```
2017 Объявляет — const self_type &m = (*this) ();
2018 Возвращает layout_type::index_i (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709669"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2021 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::const_iterator2::index2() const
```

AST · строки 2021–2024

```
2022 Объявляет — const self_type &m = (*this) ();
2023 Возвращает layout_type::index_j (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709670"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2028 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::fixed_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2028–2032

```
2029 Вызывает container_const_reference<self_type>::assign (&it ())
2030 Записывает в it_ значение it.it_
2031 Возвращает *this
```

<a id="sym-1709671"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2036 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2036–2039

```
2037 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2038 Возвращает it_ == it.it_
```

<a id="sym-1709672"></a>

## boost::numeric::ublas::fixed_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2041 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 2041–2044

```
2042 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2043 Возвращает it_ < it.it_
```

<a id="sym-1709673"></a>

## boost::numeric::ublas::fixed_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2054 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::fixed_matrix::begin2() const
```

AST · строки 2054–2056

```
2055 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709674"></a>

## boost::numeric::ublas::fixed_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2058 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::fixed_matrix::cbegin2() const
```

AST · строки 2058–2060

```
2059 Возвращает begin2 ()
```

<a id="sym-1709675"></a>

## boost::numeric::ublas::fixed_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2062 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::fixed_matrix::end2() const
```

AST · строки 2062–2064

```
2063 Возвращает find2 (0, 0, N)
```

<a id="sym-1709676"></a>

## boost::numeric::ublas::fixed_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2066 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::fixed_matrix::cend2() const
```

AST · строки 2066–2068

```
2067 Возвращает end2 ()
```

<a id="sym-1709677"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2086 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::iterator2::iterator2()
```

AST · строки 2086–2087

```
2086 Инициализирует — : container_reference<self_type> (), it_ ()
2087 Пустое тело функции.
```

<a id="sym-1709678"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2089 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_matrix::iterator2::iterator2(self_type & m,const subiterator_type & it)
```

AST · строки 2089–2090

```
2089 Инициализирует — : container_reference<self_type> (m), it_ (it)
2090 Пустое тело функции.
```

<a id="sym-1709679"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2094 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::fixed_matrix::iterator2::operator ++()
```

Границы Ctags · строки 2094–2097

```
2095 Вызывает layout_type::increment_j (it_, (*this) ().size1 (), (*this) ().size2 ())
2096 Возвращает *this
```

<a id="sym-1709680"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2099 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::fixed_matrix::iterator2::operator --()
```

Границы Ctags · строки 2099–2102

```
2100 Вызывает layout_type::decrement_j (it_, (*this) ().size1 (), (*this) ().size2 ())
2101 Возвращает *this
```

<a id="sym-1709681"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2104 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::fixed_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2104–2107

```
2105 Вызывает layout_type::increment_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
2106 Возвращает *this
```

<a id="sym-1709682"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2109 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::fixed_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2109–2112

```
2110 Вызывает layout_type::decrement_j (it_, n, (*this) ().size1 (), (*this) ().size2 ())
2111 Возвращает *this
```

<a id="sym-1709683"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2114 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 2114–2117

```
2115 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2116 Возвращает layout_type::distance_j (it_ - it.it_, (*this) ().size1 (), (*this) ().size2 ())
```

<a id="sym-1709684"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2121 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::iterator2::operator *() const
```

AST · строки 2121–2125

```
2122 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2123 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2124 Возвращает *it_
```

<a id="sym-1709685"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2127 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 2127–2129

```
2128 Возвращает *(*this + n)
```

<a id="sym-1709686"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2136 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::fixed_matrix::iterator2::begin() const
```

AST · строки 2136–2139

```
2137 Объявляет — self_type &m = (*this) ();
2138 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709687"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2144 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::fixed_matrix::iterator2::end() const
```

AST · строки 2144–2147

```
2145 Объявляет — self_type &m = (*this) ();
2146 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709688"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2152 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::fixed_matrix::iterator2::rbegin() const
```

AST · строки 2152–2154

```
2153 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1709689"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2159 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::fixed_matrix::iterator2::rend() const
```

AST · строки 2159–2161

```
2160 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1709690"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2166 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::iterator2::index1() const
```

AST · строки 2166–2169

```
2167 Объявляет — self_type &m = (*this) ();
2168 Возвращает layout_type::index_i (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709691"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2171 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_matrix::iterator2::index2() const
```

AST · строки 2171–2174

```
2172 Объявляет — self_type &m = (*this) ();
2173 Возвращает layout_type::index_j (it_ - m.begin2 ().it_, m.size1 (), m.size2 ())
```

<a id="sym-1709692"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2178 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::fixed_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 2178–2182

```
2179 Вызывает container_reference<self_type>::assign (&it ())
2180 Записывает в it_ значение it.it_
2181 Возвращает *this
```

<a id="sym-1709693"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2186 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 2186–2189

```
2187 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2188 Возвращает it_ == it.it_
```

<a id="sym-1709694"></a>

## boost::numeric::ublas::fixed_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2191 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 2191–2194

```
2192 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2193 Возвращает it_ < it.it_
```

<a id="sym-1709695"></a>

## boost::numeric::ublas::fixed_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2204 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::fixed_matrix::begin2()
```

AST · строки 2204–2206

```
2205 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709696"></a>

## boost::numeric::ublas::fixed_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2208 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::fixed_matrix::end2()
```

AST · строки 2208–2210

```
2209 Возвращает find2 (0, 0, N)
```

<a id="sym-1709697"></a>

## boost::numeric::ublas::fixed_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2215 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::rbegin1() const
```

AST · строки 2215–2217

```
2216 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709698"></a>

## boost::numeric::ublas::fixed_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2219 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::crbegin1() const
```

AST · строки 2219–2221

```
2220 Возвращает rbegin1 ()
```

<a id="sym-1709699"></a>

## boost::numeric::ublas::fixed_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2223 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::rend1() const
```

AST · строки 2223–2225

```
2224 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709700"></a>

## boost::numeric::ublas::fixed_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2227 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::fixed_matrix::crend1() const
```

AST · строки 2227–2229

```
2228 Возвращает rend1 ()
```

<a id="sym-1709701"></a>

## boost::numeric::ublas::fixed_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2232 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::fixed_matrix::rbegin1()
```

AST · строки 2232–2234

```
2233 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1709702"></a>

## boost::numeric::ublas::fixed_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2236 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::fixed_matrix::rend1()
```

AST · строки 2236–2238

```
2237 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1709703"></a>

## boost::numeric::ublas::fixed_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2241 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::rbegin2() const
```

AST · строки 2241–2243

```
2242 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709704"></a>

## boost::numeric::ublas::fixed_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2245 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::crbegin2() const
```

AST · строки 2245–2247

```
2246 Возвращает rbegin2 ()
```

<a id="sym-1709705"></a>

## boost::numeric::ublas::fixed_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2249 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::rend2() const
```

AST · строки 2249–2251

```
2250 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709706"></a>

## boost::numeric::ublas::fixed_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2253 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::fixed_matrix::crend2() const
```

AST · строки 2253–2255

```
2254 Возвращает rend2 ()
```

<a id="sym-1709707"></a>

## boost::numeric::ublas::fixed_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2258 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::fixed_matrix::rbegin2()
```

AST · строки 2258–2260

```
2259 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1709708"></a>

## boost::numeric::ublas::fixed_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2262 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::fixed_matrix::rend2()
```

AST · строки 2262–2264

```
2263 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1709709"></a>

## boost::numeric::ublas::fixed_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2268 · function

```
void boost::numeric::ublas::fixed_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 2268–2270

```
2269 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1709710"></a>

## boost::numeric::ublas::bounded_matrix::bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2306 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::bounded_matrix()
```

AST · строки 2306–2307

```
2306 Инициализирует — : matrix_type (M, N)
2307 Пустое тело функции.
```

<a id="sym-1709711"></a>

## boost::numeric::ublas::bounded_matrix::bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2309 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::bounded_matrix(size_type size1,size_type size2)
```

AST · строки 2309–2310

```
2309 Инициализирует — : matrix_type (size1, size2)
2310 Пустое тело функции.
```

<a id="sym-1709712"></a>

## boost::numeric::ublas::bounded_matrix::bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2312 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::bounded_matrix(const bounded_matrix & m)
```

AST · строки 2312–2313

```
2312 Инициализирует — : matrix_type (m)
2313 Пустое тело функции.
```

<a id="sym-1709713"></a>

## boost::numeric::ublas::bounded_matrix::bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2316 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::bounded_matrix(const matrix<T,L,A2> & m)
```

AST · строки 2316–2317

```
2316 Инициализирует — : matrix_type (m)
2317 Пустое тело функции.
```

<a id="sym-1709714"></a>

## boost::numeric::ublas::bounded_matrix::bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2320 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::bounded_matrix(const matrix_expression<AE> & ae)
```

AST · строки 2320–2321

```
2320 Инициализирует — : matrix_type (ae)
2321 Пустое тело функции.
```

<a id="sym-1709715"></a>

## boost::numeric::ublas::bounded_matrix::~bounded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2323 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_matrix::~bounded_matrix()
```

AST · строки 2323–2323

```
2323 Пустое тело функции.
```

<a id="sym-1709716"></a>

## boost::numeric::ublas::bounded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2330 · function

```
BOOST_UBLAS_INLINE bounded_matrix & boost::numeric::ublas::bounded_matrix::operator =(bounded_matrix m)
```

Границы Ctags · строки 2330–2333

```
2331 Вызывает matrix_type::operator = (m)
2332 Возвращает *this
```

<a id="sym-1709717"></a>

## boost::numeric::ublas::bounded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2336 · function

```
BOOST_UBLAS_INLINE bounded_matrix & boost::numeric::ublas::bounded_matrix::operator =(const bounded_matrix & m)
```

Границы Ctags · строки 2336–2339

```
2337 Вызывает matrix_type::operator = (m)
2338 Возвращает *this
```

<a id="sym-1709718"></a>

## boost::numeric::ublas::bounded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2343 · function

```
BOOST_UBLAS_INLINE bounded_matrix & boost::numeric::ublas::bounded_matrix::operator =(const matrix<T,L2,A2> & m)
```

Границы Ctags · строки 2343–2346

```
2344 Вызывает matrix_type::operator = (m)
2345 Возвращает *this
```

<a id="sym-1709719"></a>

## boost::numeric::ublas::bounded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2349 · function

```
BOOST_UBLAS_INLINE bounded_matrix & boost::numeric::ublas::bounded_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 2349–2352

```
2350 Вызывает matrix_type::operator = (m)
2351 Возвращает *this
```

<a id="sym-1709720"></a>

## boost::numeric::ublas::bounded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2355 · function

```
BOOST_UBLAS_INLINE bounded_matrix & boost::numeric::ublas::bounded_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2355–2358

```
2356 Вызывает matrix_type::operator = (ae)
2357 Возвращает *this
```

<a id="sym-1709721"></a>

## boost::numeric::ublas::vector_of_vector::vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2406 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::vector_of_vector()
```

AST · строки 2406–2408

```
2406 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ (1)
2408 Пустое тело функции.
```

<a id="sym-1709722"></a>

## boost::numeric::ublas::vector_of_vector::vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2410 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::vector_of_vector(size_type size1,size_type size2)
```

AST · строки 2410–2414

```
2410 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (1)
2413 Вызывает resize (size1, size2, true)
```

<a id="sym-1709723"></a>

## boost::numeric::ublas::vector_of_vector::vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2416 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::vector_of_vector(const vector_of_vector & m)
```

AST · строки 2416–2418

```
2416 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
2418 Пустое тело функции.
```

<a id="sym-1709724"></a>

## boost::numeric::ublas::vector_of_vector::vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2421 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::vector_of_vector(const matrix_expression<AE> & ae)
```

AST · строки 2421–2427

```
2421 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ (layout_type::size_M (size1_, size2_) + 1)
2424 Цикл — for (size_type k = 0; k < layout_type::size_M (size1_, size2_); ++ k)
2425   Вызывает data ()[k].resize (layout_type::size_m (size1_, size2_))
2426 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1709725"></a>

## boost::numeric::ublas::vector_of_vector::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2431 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::size1() const
```

AST · строки 2431–2433

```
2432 Возвращает size1_
```

<a id="sym-1709726"></a>

## boost::numeric::ublas::vector_of_vector::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2435 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::size2() const
```

AST · строки 2435–2437

```
2436 Возвращает size2_
```

<a id="sym-1709727"></a>

## boost::numeric::ublas::vector_of_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2441 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::vector_of_vector::data() const
```

Границы Ctags · строки 2441–2443

```
2442 Возвращает data_
```

<a id="sym-1709728"></a>

## boost::numeric::ublas::vector_of_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2445 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::vector_of_vector::data()
```

Границы Ctags · строки 2445–2447

```
2446 Возвращает data_
```

<a id="sym-1709729"></a>

## boost::numeric::ublas::vector_of_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2451 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_of_vector::resize(size_type size1,size_type size2,bool preserve=true)
```

AST с фрагментами · строки 2451–2464

```
2452 Записывает в size1_ значение size1
2453 Записывает в size2_ значение size2
2454 Если (preserve)
2455   Вызывает data ().resize (layout_type::size_M (size1, size2) + 1, typename array_type::value_type ())
2456 Иначе
2457   Вызывает data ().resize (layout_type::size_M (size1, size2) + 1)
2458 Цикл — for (size_type k = 0; k < layout_type::size_M (size1, size2); ++ k)
2459   Если (preserve)
2460     Вызывает data () [k].resize (layout_type::size_m (size1, size2), value_type ())
2461   Иначе
2462     Вызывает data () [k].resize (layout_type::size_m (size1, size2))
```

<a id="sym-1709730"></a>

## boost::numeric::ublas::vector_of_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2468 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_of_vector::operator () (size_type i,size_type j) const
```

AST · строки 2468–2470

```
2469 Возвращает data () [layout_type::index_M (i, j)] [layout_type::index_m (i, j)]
```

<a id="sym-1709731"></a>

## boost::numeric::ublas::vector_of_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2472 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::at_element(size_type i,size_type j)
```

AST · строки 2472–2474

```
2473 Возвращает data () [layout_type::index_M (i, j)] [layout_type::index_m (i, j)]
```

<a id="sym-1709732"></a>

## boost::numeric::ublas::vector_of_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2476 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::operator () (size_type i,size_type j)
```

AST · строки 2476–2478

```
2477 Возвращает at_element (i, j)
```

<a id="sym-1709733"></a>

## boost::numeric::ublas::vector_of_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2482 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 2482–2484

```
2483 Возвращает (at_element (i, j) = t)
```

<a id="sym-1709734"></a>

## boost::numeric::ublas::vector_of_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2486 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_of_vector::erase_element(size_type i,size_type j)
```

AST · строки 2486–2488

```
2487 Записывает в at_element (i, j) значение value_type/*zero*/()
```

<a id="sym-1709735"></a>

## boost::numeric::ublas::vector_of_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2492 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_of_vector::clear()
```

AST · строки 2492–2495

```
2493 Цикл — for (size_type k = 0; k < layout_type::size_M (size1_, size2_); ++ k)
2494   Вызывает std::fill (data () [k].begin (), data () [k].end (), value_type/*zero*/())
```

<a id="sym-1709736"></a>

## boost::numeric::ublas::vector_of_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2499 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator =(const vector_of_vector & m)
```

Границы Ctags · строки 2499–2504

```
2500 Записывает в size1_ значение m.size1_
2501 Записывает в size2_ значение m.size2_
2502 Записывает в data () значение m.data ()
2503 Возвращает *this
```

<a id="sym-1709737"></a>

## boost::numeric::ublas::vector_of_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2506 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::assign_temporary(vector_of_vector & m)
```

Границы Ctags · строки 2506–2509

```
2507 Вызывает swap (m)
2508 Возвращает *this
```

<a id="sym-1709738"></a>

## boost::numeric::ublas::vector_of_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2512 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2512–2515

```
2513 Объявляет — self_type temporary (ae);
2514 Возвращает assign_temporary (temporary)
```

<a id="sym-1709739"></a>

## boost::numeric::ublas::vector_of_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2518 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 2518–2522

```
2519 Вызывает resize (m ().size1 (), m ().size2 (), false)
2520 Вызывает assign (m)
2521 Возвращает *this
```

<a id="sym-1709740"></a>

## boost::numeric::ublas::vector_of_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2525 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2525–2528

```
2526 Вызывает matrix_assign<scalar_assign> (*this, ae)
2527 Возвращает *this
```

<a id="sym-1709741"></a>

## boost::numeric::ublas::vector_of_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2531 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2531–2534

```
2532 Объявляет — self_type temporary (*this + ae);
2533 Возвращает assign_temporary (temporary)
```

<a id="sym-1709742"></a>

## boost::numeric::ublas::vector_of_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2537 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 2537–2540

```
2538 Вызывает plus_assign (m)
2539 Возвращает *this
```

<a id="sym-1709743"></a>

## boost::numeric::ublas::vector_of_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2543 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2543–2546

```
2544 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
2545 Возвращает *this
```

<a id="sym-1709744"></a>

## boost::numeric::ublas::vector_of_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2549 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2549–2552

```
2550 Объявляет — self_type temporary (*this - ae);
2551 Возвращает assign_temporary (temporary)
```

<a id="sym-1709745"></a>

## boost::numeric::ublas::vector_of_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2555 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 2555–2558

```
2556 Вызывает minus_assign (m)
2557 Возвращает *this
```

<a id="sym-1709746"></a>

## boost::numeric::ublas::vector_of_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2561 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2561–2564

```
2562 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
2563 Возвращает *this
```

<a id="sym-1709747"></a>

## boost::numeric::ublas::vector_of_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2567 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator *=(const AT & at)
```

Границы Ctags · строки 2567–2570

```
2568 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
2569 Возвращает *this
```

<a id="sym-1709748"></a>

## boost::numeric::ublas::vector_of_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2573 · function

```
BOOST_UBLAS_INLINE vector_of_vector & boost::numeric::ublas::vector_of_vector::operator /=(const AT & at)
```

Границы Ctags · строки 2573–2576

```
2574 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
2575 Возвращает *this
```

<a id="sym-1709749"></a>

## boost::numeric::ublas::vector_of_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2580 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_of_vector::swap(vector_of_vector & m)
```

AST · строки 2580–2586

```
2581 Если (this != &m)
2582   Вызывает std::swap (size1_, m.size1_)
2583   Вызывает std::swap (size2_, m.size2_)
2584   Вызывает data ().swap (m.data ())
```

<a id="sym-1709750"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2588 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(vector_of_vector & m1,vector_of_vector & m2)
```

AST · строки 2588–2590

```
2589 Вызывает m1.swap (m2)
```

<a id="sym-1709751"></a>

## boost::numeric::ublas::vector_of_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2616 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_of_vector::find1(int,size_type i,size_type j) const
```

AST · строки 2616–2622

```
2617 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2618   Возвращает const_iterator1 (*this, i, j)
2619   Ветка препроцессора — #else
2620     Возвращает const_iterator1 (*this, i, j, data () [layout_type::index_M (i, j)].begin () + layout_type::index_m (i, j))
```

<a id="sym-1709752"></a>

## boost::numeric::ublas::vector_of_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2624 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::vector_of_vector::find1(int,size_type i,size_type j)
```

AST · строки 2624–2630

```
2625 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2626   Возвращает iterator1 (*this, i, j)
2627   Ветка препроцессора — #else
2628     Возвращает iterator1 (*this, i, j, data () [layout_type::index_M (i, j)].begin () + layout_type::index_m (i, j))
```

<a id="sym-1709753"></a>

## boost::numeric::ublas::vector_of_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2632 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_of_vector::find2(int,size_type i,size_type j) const
```

AST · строки 2632–2638

```
2633 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2634   Возвращает const_iterator2 (*this, i, j)
2635   Ветка препроцессора — #else
2636     Возвращает const_iterator2 (*this, i, j, data () [layout_type::index_M (i, j)].begin () + layout_type::index_m (i, j))
```

<a id="sym-1709754"></a>

## boost::numeric::ublas::vector_of_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2640 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::vector_of_vector::find2(int,size_type i,size_type j)
```

AST · строки 2640–2646

```
2641 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2642   Возвращает iterator2 (*this, i, j)
2643   Ветка препроцессора — #else
2644     Возвращает iterator2 (*this, i, j, data () [layout_type::index_M (i, j)].begin () + layout_type::index_m (i, j))
```

<a id="sym-1709755"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2665 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1()
```

AST · строки 2665–2666

```
2665 Инициализирует — : container_const_reference<self_type> (), i_ (), j_ (), it_ ()
2666 Пустое тело функции.
```

<a id="sym-1709756"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2668 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1(const self_type & m,size_type i,size_type j,const const_subiterator_type & it)
```

AST · строки 2668–2669

```
2668 Инициализирует — : container_const_reference<self_type> (m), i_ (i), j_ (j), it_ (it)
2669 Пустое тело функции.
```

<a id="sym-1709757"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2671 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 2671–2672

```
2671 Инициализирует — : container_const_reference<self_type> (it ()), i_ (it.i_), j_ (it.j_), it_ (it.it_)
2672 Пустое тело функции.
```

<a id="sym-1709758"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2676 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_of_vector::const_iterator1::operator ++()
```

Границы Ctags · строки 2676–2684

```
2677 Операция — ++ i_
2678 Объявляет — const self_type &m = (*this) ();
2679 Если (layout_type::fast_i ())
2680   Операция — ++ it_
2681 Иначе
2682   Записывает в it_ значение m.find1 (1, i_, j_).it_
2683 Возвращает *this
```

<a id="sym-1709759"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2686 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_of_vector::const_iterator1::operator --()
```

Границы Ctags · строки 2686–2694

```
2687 Операция — -- i_
2688 Объявляет — const self_type &m = (*this) ();
2689 Если (layout_type::fast_i ())
2690   Операция — -- it_
2691 Иначе
2692   Записывает в it_ значение m.find1 (1, i_, j_).it_
2693 Возвращает *this
```

<a id="sym-1709760"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2696 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_of_vector::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 2696–2701

```
2697 Обновляет i_ операцией += с n
2698 Объявляет — const self_type &m = (*this) ();
2699 Записывает в it_ значение m.find1 (1, i_, j_).it_
2700 Возвращает *this
```

<a id="sym-1709761"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2703 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_of_vector::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 2703–2708

```
2704 Обновляет i_ операцией -= с n
2705 Объявляет — const self_type &m = (*this) ();
2706 Записывает в it_ значение m.find1 (1, i_, j_).it_
2707 Возвращает *this
```

<a id="sym-1709762"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2710 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_of_vector::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 2710–2714

```
2711 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2712 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2713 Возвращает index1 () - it.index1 ()
```

<a id="sym-1709763"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2718 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_of_vector::const_iterator1::operator *() const
```

AST · строки 2718–2722

```
2719 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2720 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2721 Возвращает *it_
```

<a id="sym-1709764"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2724 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_of_vector::const_iterator1::operator [] (difference_type n) const
```

AST · строки 2724–2726

```
2725 Возвращает *(*this + n)
```

<a id="sym-1709765"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2733 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::begin() const
```

AST · строки 2733–2736

```
2734 Объявляет — const self_type &m = (*this) ();
2735 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709766"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2741 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::cbegin() const
```

AST · строки 2741–2743

```
2742 Возвращает begin ()
```

<a id="sym-1709767"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2748 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::end() const
```

AST · строки 2748–2751

```
2749 Объявляет — const self_type &m = (*this) ();
2750 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709768"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2756 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::cend() const
```

AST · строки 2756–2758

```
2757 Возвращает end ()
```

<a id="sym-1709769"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2763 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::rbegin() const
```

AST · строки 2763–2765

```
2764 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709770"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2770 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::crbegin() const
```

AST · строки 2770–2772

```
2771 Возвращает rbegin ()
```

<a id="sym-1709771"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2777 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::rend() const
```

AST · строки 2777–2779

```
2778 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709772"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2784 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator1::crend() const
```

AST · строки 2784–2786

```
2785 Возвращает rend ()
```

<a id="sym-1709773"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2791 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::const_iterator1::index1() const
```

AST · строки 2791–2793

```
2792 Возвращает i_
```

<a id="sym-1709774"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2795 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::const_iterator1::index2() const
```

AST · строки 2795–2797

```
2796 Возвращает j_
```

<a id="sym-1709775"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2801 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_of_vector::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 2801–2805

```
2802 Вызывает container_const_reference<self_type>::assign (&it ())
2803 Записывает в it_ значение it.it_
2804 Возвращает *this
```

<a id="sym-1709776"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2809 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 2809–2813

```
2810 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2811 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2812 Возвращает it_ == it.it_
```

<a id="sym-1709777"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2815 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 2815–2819

```
2816 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2817 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2818 Возвращает it_ < it.it_
```

<a id="sym-1709778"></a>

## boost::numeric::ublas::vector_of_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2831 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_of_vector::begin1() const
```

AST · строки 2831–2833

```
2832 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709779"></a>

## boost::numeric::ublas::vector_of_vector::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2835 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_of_vector::cbegin1() const
```

AST · строки 2835–2837

```
2836 Возвращает begin1 ()
```

<a id="sym-1709780"></a>

## boost::numeric::ublas::vector_of_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2839 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_of_vector::end1() const
```

AST · строки 2839–2841

```
2840 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1709781"></a>

## boost::numeric::ublas::vector_of_vector::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2843 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_of_vector::cend1() const
```

AST · строки 2843–2845

```
2844 Возвращает end1 ()
```

<a id="sym-1709782"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2863 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::iterator1::iterator1()
```

AST · строки 2863–2864

```
2863 Инициализирует — : container_reference<self_type> (), i_ (), j_ (), it_ ()
2864 Пустое тело функции.
```

<a id="sym-1709783"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2866 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::iterator1::iterator1(self_type & m,size_type i,size_type j,const subiterator_type & it)
```

AST · строки 2866–2867

```
2866 Инициализирует — : container_reference<self_type> (m), i_ (i), j_ (j), it_ (it)
2867 Пустое тело функции.
```

<a id="sym-1709784"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2871 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::vector_of_vector::iterator1::operator ++()
```

Границы Ctags · строки 2871–2879

```
2872 Операция — ++ i_
2873 Объявляет — self_type &m = (*this) ();
2874 Если (layout_type::fast_i ())
2875   Операция — ++ it_
2876 Иначе
2877   Записывает в it_ значение m.find1 (1, i_, j_).it_
2878 Возвращает *this
```

<a id="sym-1709785"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2881 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::vector_of_vector::iterator1::operator --()
```

Границы Ctags · строки 2881–2889

```
2882 Операция — -- i_
2883 Объявляет — self_type &m = (*this) ();
2884 Если (layout_type::fast_i ())
2885   Операция — -- it_
2886 Иначе
2887   Записывает в it_ значение m.find1 (1, i_, j_).it_
2888 Возвращает *this
```

<a id="sym-1709786"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2891 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::vector_of_vector::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 2891–2896

```
2892 Обновляет i_ операцией += с n
2893 Объявляет — self_type &m = (*this) ();
2894 Записывает в it_ значение m.find1 (1, i_, j_).it_
2895 Возвращает *this
```

<a id="sym-1709787"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2898 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::vector_of_vector::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 2898–2903

```
2899 Обновляет i_ операцией -= с n
2900 Объявляет — self_type &m = (*this) ();
2901 Записывает в it_ значение m.find1 (1, i_, j_).it_
2902 Возвращает *this
```

<a id="sym-1709788"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2905 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_of_vector::iterator1::operator -(const iterator1 & it) const
```

AST · строки 2905–2909

```
2906 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2907 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2908 Возвращает index1 () - it.index1 ()
```

<a id="sym-1709789"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2913 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::iterator1::operator *() const
```

AST · строки 2913–2917

```
2914 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2915 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2916 Возвращает *it_
```

<a id="sym-1709790"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2919 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::iterator1::operator [] (difference_type n) const
```

AST · строки 2919–2921

```
2920 Возвращает *(*this + n)
```

<a id="sym-1709791"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2928 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::vector_of_vector::iterator1::begin() const
```

AST · строки 2928–2931

```
2929 Объявляет — self_type &m = (*this) ();
2930 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1709792"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2936 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::vector_of_vector::iterator1::end() const
```

AST · строки 2936–2939

```
2937 Объявляет — self_type &m = (*this) ();
2938 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1709793"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2944 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::vector_of_vector::iterator1::rbegin() const
```

AST · строки 2944–2946

```
2945 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1709794"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2951 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::vector_of_vector::iterator1::rend() const
```

AST · строки 2951–2953

```
2952 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1709795"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2958 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::iterator1::index1() const
```

AST · строки 2958–2960

```
2959 Возвращает i_
```

<a id="sym-1709796"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2962 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::iterator1::index2() const
```

AST · строки 2962–2964

```
2963 Возвращает j_
```

<a id="sym-1709797"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2968 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::vector_of_vector::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 2968–2972

```
2969 Вызывает container_reference<self_type>::assign (&it ())
2970 Записывает в it_ значение it.it_
2971 Возвращает *this
```

<a id="sym-1709798"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2976 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 2976–2980

```
2977 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2978 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2979 Возвращает it_ == it.it_
```

<a id="sym-1709799"></a>

## boost::numeric::ublas::vector_of_vector::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2982 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::iterator1::operator <(const iterator1 & it) const
```

AST · строки 2982–2986

```
2983 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2984 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), bad_index ())
2985 Возвращает it_ < it.it_
```

<a id="sym-1709800"></a>

## boost::numeric::ublas::vector_of_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 2998 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::vector_of_vector::begin1()
```

AST · строки 2998–3000

```
2999 Возвращает find1 (0, 0, 0)
```

<a id="sym-1709801"></a>

## boost::numeric::ublas::vector_of_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3002 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::vector_of_vector::end1()
```

AST · строки 3002–3004

```
3003 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1709802"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3022 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2()
```

AST · строки 3022–3023

```
3022 Инициализирует — : container_const_reference<self_type> (), i_ (), j_ (), it_ ()
3023 Пустое тело функции.
```

<a id="sym-1709803"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3025 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2(const self_type & m,size_type i,size_type j,const const_subiterator_type & it)
```

AST · строки 3025–3026

```
3025 Инициализирует — : container_const_reference<self_type> (m), i_ (i), j_ (j), it_ (it)
3026 Пустое тело функции.
```

<a id="sym-1709804"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3028 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 3028–3029

```
3028 Инициализирует — : container_const_reference<self_type> (it ()), i_ (it.i_), j_ (it.j_), it_ (it.it_)
3029 Пустое тело функции.
```

<a id="sym-1709805"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3033 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_of_vector::const_iterator2::operator ++()
```

Границы Ctags · строки 3033–3041

```
3034 Операция — ++ j_
3035 Объявляет — const self_type &m = (*this) ();
3036 Если (layout_type::fast_j ())
3037   Операция — ++ it_
3038 Иначе
3039   Записывает в it_ значение m.find2 (1, i_, j_).it_
3040 Возвращает *this
```

<a id="sym-1709806"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3043 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_of_vector::const_iterator2::operator --()
```

Границы Ctags · строки 3043–3051

```
3044 Операция — -- j_
3045 Объявляет — const self_type &m = (*this) ();
3046 Если (layout_type::fast_j ())
3047   Операция — -- it_
3048 Иначе
3049   Записывает в it_ значение m.find2 (1, i_, j_).it_
3050 Возвращает *this
```

<a id="sym-1709807"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3053 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_of_vector::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3053–3058

```
3054 Обновляет j_ операцией += с n
3055 Объявляет — const self_type &m = (*this) ();
3056 Записывает в it_ значение m.find2 (1, i_, j_).it_
3057 Возвращает *this
```

<a id="sym-1709808"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3060 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_of_vector::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3060–3065

```
3061 Обновляет j_ операцией -= с n
3062 Объявляет — const self_type &m = (*this) ();
3063 Записывает в it_ значение m.find2 (1, i_, j_).it_
3064 Возвращает *this
```

<a id="sym-1709809"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3067 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_of_vector::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 3067–3071

```
3068 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3069 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3070 Возвращает index2 () - it.index2 ()
```

<a id="sym-1709810"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3075 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_of_vector::const_iterator2::operator *() const
```

AST · строки 3075–3079

```
3076 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
3077 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
3078 Возвращает *it_
```

<a id="sym-1709811"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3081 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_of_vector::const_iterator2::operator [] (difference_type n) const
```

AST · строки 3081–3083

```
3082 Возвращает *(*this + n)
```

<a id="sym-1709812"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3090 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::begin() const
```

AST · строки 3090–3093

```
3091 Объявляет — const self_type &m = (*this) ();
3092 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709813"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3098 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::cbegin() const
```

AST · строки 3098–3100

```
3099 Возвращает begin ()
```

<a id="sym-1709814"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3105 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::end() const
```

AST · строки 3105–3108

```
3106 Объявляет — const self_type &m = (*this) ();
3107 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709815"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3113 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::cend() const
```

AST · строки 3113–3115

```
3114 Возвращает end ()
```

<a id="sym-1709816"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3120 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::rbegin() const
```

AST · строки 3120–3122

```
3121 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709817"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3127 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::crbegin() const
```

AST · строки 3127–3129

```
3128 Возвращает rbegin ()
```

<a id="sym-1709818"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3134 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::const_iterator2::rend() const
```

AST · строки 3134–3136

```
3135 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709819"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3141 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::const_iterator2::crend() const
```

AST · строки 3141–3143

```
3142 Возвращает rend ()
```

<a id="sym-1709820"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3148 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::const_iterator2::index1() const
```

AST · строки 3148–3150

```
3149 Возвращает i_
```

<a id="sym-1709821"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3152 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::const_iterator2::index2() const
```

AST · строки 3152–3154

```
3153 Возвращает j_
```

<a id="sym-1709822"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3158 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_of_vector::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3158–3162

```
3159 Вызывает container_const_reference<self_type>::assign (&it ())
3160 Записывает в it_ значение it.it_
3161 Возвращает *this
```

<a id="sym-1709823"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3166 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3166–3170

```
3167 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3168 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3169 Возвращает it_ == it.it_
```

<a id="sym-1709824"></a>

## boost::numeric::ublas::vector_of_vector::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3172 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 3172–3176

```
3173 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3174 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3175 Возвращает it_ < it.it_
```

<a id="sym-1709825"></a>

## boost::numeric::ublas::vector_of_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3188 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_of_vector::begin2() const
```

AST · строки 3188–3190

```
3189 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709826"></a>

## boost::numeric::ublas::vector_of_vector::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3192 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_of_vector::cbegin2() const
```

AST · строки 3192–3194

```
3193 Возвращает begin2 ()
```

<a id="sym-1709827"></a>

## boost::numeric::ublas::vector_of_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3196 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_of_vector::end2() const
```

AST · строки 3196–3198

```
3197 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1709828"></a>

## boost::numeric::ublas::vector_of_vector::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3200 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_of_vector::cend2() const
```

AST · строки 3200–3202

```
3201 Возвращает end2 ()
```

<a id="sym-1709829"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3220 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::iterator2::iterator2()
```

AST · строки 3220–3221

```
3220 Инициализирует — : container_reference<self_type> (), i_ (), j_ (), it_ ()
3221 Пустое тело функции.
```

<a id="sym-1709830"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3223 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_of_vector::iterator2::iterator2(self_type & m,size_type i,size_type j,const subiterator_type & it)
```

AST · строки 3223–3224

```
3223 Инициализирует — : container_reference<self_type> (m), i_ (i), j_ (j), it_ (it)
3224 Пустое тело функции.
```

<a id="sym-1709831"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3228 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::vector_of_vector::iterator2::operator ++()
```

Границы Ctags · строки 3228–3236

```
3229 Операция — ++ j_
3230 Объявляет — self_type &m = (*this) ();
3231 Если (layout_type::fast_j ())
3232   Операция — ++ it_
3233 Иначе
3234   Записывает в it_ значение m.find2 (1, i_, j_).it_
3235 Возвращает *this
```

<a id="sym-1709832"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3238 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::vector_of_vector::iterator2::operator --()
```

Границы Ctags · строки 3238–3246

```
3239 Операция — -- j_
3240 Объявляет — self_type &m = (*this) ();
3241 Если (layout_type::fast_j ())
3242   Операция — -- it_
3243 Иначе
3244   Записывает в it_ значение m.find2 (1, i_, j_).it_
3245 Возвращает *this
```

<a id="sym-1709833"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3248 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::vector_of_vector::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3248–3253

```
3249 Обновляет j_ операцией += с n
3250 Объявляет — self_type &m = (*this) ();
3251 Записывает в it_ значение m.find2 (1, i_, j_).it_
3252 Возвращает *this
```

<a id="sym-1709834"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3255 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::vector_of_vector::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3255–3260

```
3256 Обновляет j_ операцией -= с n
3257 Объявляет — self_type &m = (*this) ();
3258 Записывает в it_ значение m.find2 (1, i_, j_).it_
3259 Возвращает *this
```

<a id="sym-1709835"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3262 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_of_vector::iterator2::operator -(const iterator2 & it) const
```

AST · строки 3262–3266

```
3263 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3264 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3265 Возвращает index2 () - it.index2 ()
```

<a id="sym-1709836"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3270 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::iterator2::operator *() const
```

AST · строки 3270–3274

```
3271 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
3272 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
3273 Возвращает *it_
```

<a id="sym-1709837"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3276 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_of_vector::iterator2::operator [] (difference_type n) const
```

AST · строки 3276–3278

```
3277 Возвращает *(*this + n)
```

<a id="sym-1709838"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3285 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::vector_of_vector::iterator2::begin() const
```

AST · строки 3285–3288

```
3286 Объявляет — self_type &m = (*this) ();
3287 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1709839"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3293 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::vector_of_vector::iterator2::end() const
```

AST · строки 3293–3296

```
3294 Объявляет — self_type &m = (*this) ();
3295 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1709840"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3301 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::vector_of_vector::iterator2::rbegin() const
```

AST · строки 3301–3303

```
3302 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1709841"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3308 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::vector_of_vector::iterator2::rend() const
```

AST · строки 3308–3310

```
3309 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1709842"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3315 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::iterator2::index1() const
```

AST · строки 3315–3317

```
3316 Возвращает i_
```

<a id="sym-1709843"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3319 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_of_vector::iterator2::index2() const
```

AST · строки 3319–3321

```
3320 Возвращает j_
```

<a id="sym-1709844"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3325 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::vector_of_vector::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 3325–3329

```
3326 Вызывает container_reference<self_type>::assign (&it ())
3327 Записывает в it_ значение it.it_
3328 Возвращает *this
```

<a id="sym-1709845"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3333 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 3333–3337

```
3334 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3335 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3336 Возвращает it_ == it.it_
```

<a id="sym-1709846"></a>

## boost::numeric::ublas::vector_of_vector::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3339 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_of_vector::iterator2::operator <(const iterator2 & it) const
```

AST · строки 3339–3343

```
3340 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3341 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), bad_index ())
3342 Возвращает it_ < it.it_
```

<a id="sym-1709847"></a>

## boost::numeric::ublas::vector_of_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3355 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::vector_of_vector::begin2()
```

AST · строки 3355–3357

```
3356 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709848"></a>

## boost::numeric::ublas::vector_of_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3359 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::vector_of_vector::end2()
```

AST · строки 3359–3361

```
3360 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1709849"></a>

## boost::numeric::ublas::vector_of_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3366 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::rbegin1() const
```

AST · строки 3366–3368

```
3367 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709850"></a>

## boost::numeric::ublas::vector_of_vector::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3370 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::crbegin1() const
```

AST · строки 3370–3372

```
3371 Возвращает rbegin1 ()
```

<a id="sym-1709851"></a>

## boost::numeric::ublas::vector_of_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3374 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::rend1() const
```

AST · строки 3374–3376

```
3375 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709852"></a>

## boost::numeric::ublas::vector_of_vector::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3378 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_of_vector::crend1() const
```

AST · строки 3378–3380

```
3379 Возвращает rend1 ()
```

<a id="sym-1709853"></a>

## boost::numeric::ublas::vector_of_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3383 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::vector_of_vector::rbegin1()
```

AST · строки 3383–3385

```
3384 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1709854"></a>

## boost::numeric::ublas::vector_of_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3387 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::vector_of_vector::rend1()
```

AST · строки 3387–3389

```
3388 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1709855"></a>

## boost::numeric::ublas::vector_of_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3392 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::rbegin2() const
```

AST · строки 3392–3394

```
3393 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709856"></a>

## boost::numeric::ublas::vector_of_vector::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3396 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::crbegin2() const
```

AST · строки 3396–3398

```
3397 Возвращает rbegin2 ()
```

<a id="sym-1709857"></a>

## boost::numeric::ublas::vector_of_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3400 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::rend2() const
```

AST · строки 3400–3402

```
3401 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709858"></a>

## boost::numeric::ublas::vector_of_vector::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3404 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_of_vector::crend2() const
```

AST · строки 3404–3406

```
3405 Возвращает rend2 ()
```

<a id="sym-1709859"></a>

## boost::numeric::ublas::vector_of_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3409 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::vector_of_vector::rbegin2()
```

AST · строки 3409–3411

```
3410 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1709860"></a>

## boost::numeric::ublas::vector_of_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3413 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::vector_of_vector::rend2()
```

AST · строки 3413–3415

```
3414 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1709861"></a>

## boost::numeric::ublas::vector_of_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3419 · function

```
void boost::numeric::ublas::vector_of_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 3419–3436

```
3423 Объявляет — serialization::collection_size_type s1 (size1_);
3424 Объявляет — serialization::collection_size_type s2 (size2_);
3427 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
3431 Если (Archive::is_loading::value)
3432   Записывает в size1_ значение s1
3433   Записывает в size2_ значение s2
3435 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1709862"></a>

## boost::numeric::ublas::zero_matrix::zero_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3475 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::zero_matrix()
```

AST · строки 3475–3477

```
3475 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0)
3477 Пустое тело функции.
```

<a id="sym-1709863"></a>

## boost::numeric::ublas::zero_matrix::zero_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3479 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::zero_matrix(size_type size)
```

AST · строки 3479–3481

```
3479 Инициализирует — : matrix_container<self_type> (), size1_ (size), size2_ (size)
3481 Пустое тело функции.
```

<a id="sym-1709864"></a>

## boost::numeric::ublas::zero_matrix::zero_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3483 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::zero_matrix(size_type size1,size_type size2)
```

AST · строки 3483–3485

```
3483 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2)
3485 Пустое тело функции.
```

<a id="sym-1709865"></a>

## boost::numeric::ublas::zero_matrix::zero_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3487 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::zero_matrix(const zero_matrix & m)
```

AST · строки 3487–3489

```
3487 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_)
3489 Пустое тело функции.
```

<a id="sym-1709866"></a>

## boost::numeric::ublas::zero_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3493 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::size1() const
```

AST · строки 3493–3495

```
3494 Возвращает size1_
```

<a id="sym-1709867"></a>

## boost::numeric::ublas::zero_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3497 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::size2() const
```

AST · строки 3497–3499

```
3498 Возвращает size2_
```

<a id="sym-1709868"></a>

## boost::numeric::ublas::zero_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3503 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::zero_matrix::resize(size_type size,bool=true)
```

AST · строки 3503–3506

```
3504 Записывает в size1_ значение size
3505 Записывает в size2_ значение size
```

<a id="sym-1709869"></a>

## boost::numeric::ublas::zero_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3508 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::zero_matrix::resize(size_type size1,size_type size2,bool=true)
```

AST · строки 3508–3511

```
3509 Записывает в size1_ значение size1
3510 Записывает в size2_ значение size2
```

<a id="sym-1709870"></a>

## boost::numeric::ublas::zero_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3515 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_matrix::operator () (size_type,size_type) const
```

AST · строки 3515–3517

```
3516 Возвращает zero_
```

<a id="sym-1709871"></a>

## boost::numeric::ublas::zero_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3521 · function

```
BOOST_UBLAS_INLINE zero_matrix & boost::numeric::ublas::zero_matrix::operator =(const zero_matrix & m)
```

Границы Ctags · строки 3521–3525

```
3522 Записывает в size1_ значение m.size1_
3523 Записывает в size2_ значение m.size2_
3524 Возвращает *this
```

<a id="sym-1709872"></a>

## boost::numeric::ublas::zero_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3527 · function

```
BOOST_UBLAS_INLINE zero_matrix & boost::numeric::ublas::zero_matrix::assign_temporary(zero_matrix & m)
```

Границы Ctags · строки 3527–3530

```
3528 Вызывает swap (m)
3529 Возвращает *this
```

<a id="sym-1709873"></a>

## boost::numeric::ublas::zero_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3534 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::zero_matrix::swap(zero_matrix & m)
```

AST · строки 3534–3539

```
3535 Если (this != &m)
3536   Вызывает std::swap (size1_, m.size1_)
3537   Вызывает std::swap (size2_, m.size2_)
```

<a id="sym-1709874"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3541 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(zero_matrix & m1,zero_matrix & m2)
```

AST · строки 3541–3543

```
3542 Вызывает m1.swap (m2)
```

<a id="sym-1709875"></a>

## boost::numeric::ublas::zero_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3554 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::zero_matrix::find1(int,size_type,size_type) const
```

AST · строки 3554–3556

```
3555 Возвращает const_iterator1 (*this)
```

<a id="sym-1709876"></a>

## boost::numeric::ublas::zero_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3558 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::zero_matrix::find2(int,size_type,size_type) const
```

AST · строки 3558–3560

```
3559 Возвращает const_iterator2 (*this)
```

<a id="sym-1709877"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3577 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::const_iterator1::const_iterator1()
```

AST · строки 3577–3578

```
3577 Инициализирует — : container_const_reference<self_type> ()
3578 Пустое тело функции.
```

<a id="sym-1709878"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3580 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::const_iterator1::const_iterator1(const self_type & m)
```

AST · строки 3580–3581

```
3580 Инициализирует — : container_const_reference<self_type> (m)
3581 Пустое тело функции.
```

<a id="sym-1709879"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3585 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::zero_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 3585–3588

```
3586 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3587 Возвращает *this
```

<a id="sym-1709880"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3590 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::zero_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 3590–3593

```
3591 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3592 Возвращает *this
```

<a id="sym-1709881"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3597 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_matrix::const_iterator1::operator *() const
```

AST · строки 3597–3600

```
3598 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3599 Возвращает zero_
```

<a id="sym-1709882"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3607 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::begin() const
```

AST · строки 3607–3609

```
3608 Возвращает const_iterator2 ((*this) ())
```

<a id="sym-1709883"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3614 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::cbegin() const
```

AST · строки 3614–3616

```
3615 Возвращает begin ()
```

<a id="sym-1709884"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3621 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::end() const
```

AST · строки 3621–3623

```
3622 Возвращает const_iterator2 ((*this) ())
```

<a id="sym-1709885"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3628 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::cend() const
```

AST · строки 3628–3630

```
3629 Возвращает end ()
```

<a id="sym-1709886"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3635 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::rbegin() const
```

AST · строки 3635–3637

```
3636 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709887"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3642 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::crbegin() const
```

AST · строки 3642–3644

```
3643 Возвращает rbegin ()
```

<a id="sym-1709888"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3649 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::rend() const
```

AST · строки 3649–3651

```
3650 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709889"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3656 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::zero_matrix::const_iterator1::crend() const
```

AST · строки 3656–3658

```
3657 Возвращает rend ()
```

<a id="sym-1709890"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3663 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::const_iterator1::index1() const
```

AST · строки 3663–3666

```
3664 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3665 Возвращает 0
```

<a id="sym-1709891"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3668 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::const_iterator1::index2() const
```

AST · строки 3668–3671

```
3669 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3670 Возвращает 0
```

<a id="sym-1709892"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3675 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::zero_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 3675–3678

```
3676 Вызывает container_const_reference<self_type>::assign (&it ())
3677 Возвращает *this
```

<a id="sym-1709893"></a>

## boost::numeric::ublas::zero_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3682 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::zero_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 3682–3686

```
3683 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3684 Вызывает detail::ignore_unused_variable_warning(it)
3685 Возвращает true
```

<a id="sym-1709894"></a>

## boost::numeric::ublas::zero_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3692 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::zero_matrix::begin1() const
```

AST · строки 3692–3694

```
3693 Возвращает const_iterator1 (*this)
```

<a id="sym-1709895"></a>

## boost::numeric::ublas::zero_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3696 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::zero_matrix::cbegin1() const
```

AST · строки 3696–3698

```
3697 Возвращает begin1 ()
```

<a id="sym-1709896"></a>

## boost::numeric::ublas::zero_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3700 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::zero_matrix::end1() const
```

AST · строки 3700–3702

```
3701 Возвращает const_iterator1 (*this)
```

<a id="sym-1709897"></a>

## boost::numeric::ublas::zero_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3704 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::zero_matrix::cend1() const
```

AST · строки 3704–3706

```
3705 Возвращает end1 ()
```

<a id="sym-1709898"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3723 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::const_iterator2::const_iterator2()
```

AST · строки 3723–3724

```
3723 Инициализирует — : container_const_reference<self_type> ()
3724 Пустое тело функции.
```

<a id="sym-1709899"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3726 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_matrix::const_iterator2::const_iterator2(const self_type & m)
```

AST · строки 3726–3727

```
3726 Инициализирует — : container_const_reference<self_type> (m)
3727 Пустое тело функции.
```

<a id="sym-1709900"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3731 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::zero_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 3731–3734

```
3732 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3733 Возвращает *this
```

<a id="sym-1709901"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3736 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::zero_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 3736–3739

```
3737 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3738 Возвращает *this
```

<a id="sym-1709902"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3743 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_matrix::const_iterator2::operator *() const
```

AST · строки 3743–3746

```
3744 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3745 Возвращает zero_
```

<a id="sym-1709903"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3753 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::begin() const
```

AST · строки 3753–3755

```
3754 Возвращает const_iterator1 ((*this) ())
```

<a id="sym-1709904"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3760 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::cbegin() const
```

AST · строки 3760–3762

```
3761 Возвращает begin ()
```

<a id="sym-1709905"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3767 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::end() const
```

AST · строки 3767–3769

```
3768 Возвращает const_iterator1 ((*this) ())
```

<a id="sym-1709906"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3774 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::cend() const
```

AST · строки 3774–3776

```
3775 Возвращает end ()
```

<a id="sym-1709907"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3781 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::rbegin() const
```

AST · строки 3781–3783

```
3782 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709908"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3788 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::crbegin() const
```

AST · строки 3788–3790

```
3789 Возвращает rbegin ()
```

<a id="sym-1709909"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3795 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::rend() const
```

AST · строки 3795–3797

```
3796 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709910"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3802 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::zero_matrix::const_iterator2::crend() const
```

AST · строки 3802–3804

```
3803 Возвращает rend ()
```

<a id="sym-1709911"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3809 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::const_iterator2::index1() const
```

AST · строки 3809–3812

```
3810 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3811 Возвращает 0
```

<a id="sym-1709912"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3814 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_matrix::const_iterator2::index2() const
```

AST · строки 3814–3817

```
3815 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
3816 Возвращает 0
```

<a id="sym-1709913"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3821 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::zero_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3821–3824

```
3822 Вызывает container_const_reference<self_type>::assign (&it ())
3823 Возвращает *this
```

<a id="sym-1709914"></a>

## boost::numeric::ublas::zero_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3828 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::zero_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3828–3832

```
3829 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3830 Вызывает detail::ignore_unused_variable_warning(it)
3831 Возвращает true
```

<a id="sym-1709915"></a>

## boost::numeric::ublas::zero_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3838 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::zero_matrix::begin2() const
```

AST · строки 3838–3840

```
3839 Возвращает find2 (0, 0, 0)
```

<a id="sym-1709916"></a>

## boost::numeric::ublas::zero_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3842 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::zero_matrix::cbegin2() const
```

AST · строки 3842–3844

```
3843 Возвращает begin2 ()
```

<a id="sym-1709917"></a>

## boost::numeric::ublas::zero_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3846 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::zero_matrix::end2() const
```

AST · строки 3846–3848

```
3847 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1709918"></a>

## boost::numeric::ublas::zero_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3850 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::zero_matrix::cend2() const
```

AST · строки 3850–3852

```
3851 Возвращает end2 ()
```

<a id="sym-1709919"></a>

## boost::numeric::ublas::zero_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3857 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::zero_matrix::rbegin1() const
```

AST · строки 3857–3859

```
3858 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709920"></a>

## boost::numeric::ublas::zero_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3861 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::zero_matrix::crbegin1() const
```

AST · строки 3861–3863

```
3862 Возвращает rbegin1 ()
```

<a id="sym-1709921"></a>

## boost::numeric::ublas::zero_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3865 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::zero_matrix::rend1() const
```

AST · строки 3865–3867

```
3866 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709922"></a>

## boost::numeric::ublas::zero_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3869 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::zero_matrix::crend1() const
```

AST · строки 3869–3871

```
3870 Возвращает rend1 ()
```

<a id="sym-1709923"></a>

## boost::numeric::ublas::zero_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3874 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::zero_matrix::rbegin2() const
```

AST · строки 3874–3876

```
3875 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709924"></a>

## boost::numeric::ublas::zero_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3878 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::zero_matrix::crbegin2() const
```

AST · строки 3878–3880

```
3879 Возвращает rbegin2 ()
```

<a id="sym-1709925"></a>

## boost::numeric::ublas::zero_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3882 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::zero_matrix::rend2() const
```

AST · строки 3882–3884

```
3883 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709926"></a>

## boost::numeric::ublas::zero_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3886 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::zero_matrix::crend2() const
```

AST · строки 3886–3888

```
3887 Возвращает rend2 ()
```

<a id="sym-1709927"></a>

## boost::numeric::ublas::zero_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3892 · function

```
void boost::numeric::ublas::zero_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 3892–3908

```
3896 Объявляет — serialization::collection_size_type s1 (size1_);
3897 Объявляет — serialization::collection_size_type s2 (size2_);
3900 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
3904 Если (Archive::is_loading::value)
3905   Записывает в size1_ значение s1
3906   Записывает в size2_ значение s2
```

<a id="sym-1709928"></a>

## boost::numeric::ublas::identity_matrix::identity_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3950 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::identity_matrix()
```

AST · строки 3950–3952

```
3950 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), size_common_ (0)
3952 Пустое тело функции.
```

<a id="sym-1709929"></a>

## boost::numeric::ublas::identity_matrix::identity_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3954 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::identity_matrix(size_type size)
```

AST · строки 3954–3956

```
3954 Инициализирует — : matrix_container<self_type> (), size1_ (size), size2_ (size), size_common_ ((std::min) (size1_, size2_))
3956 Пустое тело функции.
```

<a id="sym-1709930"></a>

## boost::numeric::ublas::identity_matrix::identity_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3958 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::identity_matrix(size_type size1,size_type size2)
```

AST · строки 3958–3960

```
3958 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), size_common_ ((std::min) (size1_, size2_))
3960 Пустое тело функции.
```

<a id="sym-1709931"></a>

## boost::numeric::ublas::identity_matrix::identity_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3962 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::identity_matrix(const identity_matrix & m)
```

AST · строки 3962–3964

```
3962 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), size_common_ ((std::min) (size1_, size2_))
3964 Пустое тело функции.
```

<a id="sym-1709932"></a>

## boost::numeric::ublas::identity_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3968 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::size1() const
```

AST · строки 3968–3970

```
3969 Возвращает size1_
```

<a id="sym-1709933"></a>

## boost::numeric::ublas::identity_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3972 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::size2() const
```

AST · строки 3972–3974

```
3973 Возвращает size2_
```

<a id="sym-1709934"></a>

## boost::numeric::ublas::identity_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3978 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::identity_matrix::resize(size_type size,bool=true)
```

AST · строки 3978–3982

```
3979 Записывает в size1_ значение size
3980 Записывает в size2_ значение size
3981 Записывает в size_common_ значение ((std::min)(size1_, size2_))
```

<a id="sym-1709935"></a>

## boost::numeric::ublas::identity_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3984 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::identity_matrix::resize(size_type size1,size_type size2,bool=true)
```

AST · строки 3984–3988

```
3985 Записывает в size1_ значение size1
3986 Записывает в size2_ значение size2
3987 Записывает в size_common_ значение ((std::min)(size1_, size2_))
```

<a id="sym-1709936"></a>

## boost::numeric::ublas::identity_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 3992 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::identity_matrix::operator () (size_type i,size_type j) const
```

AST · строки 3992–3997

```
3993 Если (i == j)
3994   Возвращает one_
3995 Иначе
3996   Возвращает zero_
```

<a id="sym-1709937"></a>

## boost::numeric::ublas::identity_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4001 · function

```
BOOST_UBLAS_INLINE identity_matrix & boost::numeric::ublas::identity_matrix::operator =(const identity_matrix & m)
```

Границы Ctags · строки 4001–4006

```
4002 Записывает в size1_ значение m.size1_
4003 Записывает в size2_ значение m.size2_
4004 Записывает в size_common_ значение m.size_common_
4005 Возвращает *this
```

<a id="sym-1709938"></a>

## boost::numeric::ublas::identity_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4008 · function

```
BOOST_UBLAS_INLINE identity_matrix & boost::numeric::ublas::identity_matrix::assign_temporary(identity_matrix & m)
```

Границы Ctags · строки 4008–4011

```
4009 Вызывает swap (m)
4010 Возвращает *this
```

<a id="sym-1709939"></a>

## boost::numeric::ublas::identity_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4015 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::identity_matrix::swap(identity_matrix & m)
```

AST · строки 4015–4021

```
4016 Если (this != &m)
4017   Вызывает std::swap (size1_, m.size1_)
4018   Вызывает std::swap (size2_, m.size2_)
4019   Вызывает std::swap (size_common_, m.size_common_)
```

<a id="sym-1709940"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4023 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(identity_matrix & m1,identity_matrix & m2)
```

AST · строки 4023–4025

```
4024 Вызывает m1.swap (m2)
```

<a id="sym-1709941"></a>

## boost::numeric::ublas::identity_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4040 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::identity_matrix::find1(int rank,size_type i,size_type j) const
```

AST · строки 4040–4046

```
4041 Если (rank == 1)
4042   Записывает в i значение (std::max) (i, j)
4043   Записывает в i значение (std::min) (i, j + 1)
4045 Возвращает const_iterator1 (*this, i)
```

<a id="sym-1709942"></a>

## boost::numeric::ublas::identity_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4048 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::identity_matrix::find2(int rank,size_type i,size_type j) const
```

AST · строки 4048–4054

```
4049 Если (rank == 1)
4050   Записывает в j значение (std::max) (j, i)
4051   Записывает в j значение (std::min) (j, i + 1)
4053 Возвращает const_iterator2 (*this, j)
```

<a id="sym-1709943"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4072 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::const_iterator1::const_iterator1()
```

AST · строки 4072–4073

```
4072 Инициализирует — : container_const_reference<self_type> (), it_ ()
4073 Пустое тело функции.
```

<a id="sym-1709944"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4075 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::const_iterator1::const_iterator1(const self_type & m,const const_subiterator_type & it)
```

AST · строки 4075–4076

```
4075 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
4076 Пустое тело функции.
```

<a id="sym-1709945"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4080 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::identity_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 4080–4084

```
4081 Вызывает BOOST_UBLAS_CHECK (it_ < (*this) ().size1 (), bad_index ())
4082 Операция — ++it_
4083 Возвращает *this
```

<a id="sym-1709946"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4086 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::identity_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 4086–4090

```
4087 Вызывает BOOST_UBLAS_CHECK (it_ > 0, bad_index ())
4088 Операция — --it_
4089 Возвращает *this
```

<a id="sym-1709947"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4094 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::identity_matrix::const_iterator1::operator *() const
```

AST · строки 4094–4096

```
4095 Возвращает one_
```

<a id="sym-1709948"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4103 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::begin() const
```

AST · строки 4103–4105

```
4104 Возвращает const_iterator2 ((*this) (), it_)
```

<a id="sym-1709949"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4110 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::cbegin() const
```

AST · строки 4110–4112

```
4111 Возвращает begin ()
```

<a id="sym-1709950"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4117 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::end() const
```

AST · строки 4117–4119

```
4118 Возвращает const_iterator2 ((*this) (), it_ + 1)
```

<a id="sym-1709951"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4124 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::cend() const
```

AST · строки 4124–4126

```
4125 Возвращает end ()
```

<a id="sym-1709952"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4131 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::rbegin() const
```

AST · строки 4131–4133

```
4132 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1709953"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4138 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::crbegin() const
```

AST · строки 4138–4140

```
4139 Возвращает rbegin ()
```

<a id="sym-1709954"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4145 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::rend() const
```

AST · строки 4145–4147

```
4146 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1709955"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4152 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::identity_matrix::const_iterator1::crend() const
```

AST · строки 4152–4154

```
4153 Возвращает rend ()
```

<a id="sym-1709956"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4159 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::const_iterator1::index1() const
```

AST · строки 4159–4161

```
4160 Возвращает it_
```

<a id="sym-1709957"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4163 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::const_iterator1::index2() const
```

AST · строки 4163–4165

```
4164 Возвращает it_
```

<a id="sym-1709958"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4169 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::identity_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 4169–4173

```
4170 Вызывает container_const_reference<self_type>::assign (&it ())
4171 Записывает в it_ значение it.it_
4172 Возвращает *this
```

<a id="sym-1709959"></a>

## boost::numeric::ublas::identity_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4177 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::identity_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 4177–4180

```
4178 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4179 Возвращает it_ == it.it_
```

<a id="sym-1709960"></a>

## boost::numeric::ublas::identity_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4189 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::identity_matrix::begin1() const
```

AST · строки 4189–4191

```
4190 Возвращает const_iterator1 (*this, 0)
```

<a id="sym-1709961"></a>

## boost::numeric::ublas::identity_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4193 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::identity_matrix::cbegin1() const
```

AST · строки 4193–4195

```
4194 Возвращает begin1 ()
```

<a id="sym-1709962"></a>

## boost::numeric::ublas::identity_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4197 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::identity_matrix::end1() const
```

AST · строки 4197–4199

```
4198 Возвращает const_iterator1 (*this, size_common_)
```

<a id="sym-1709963"></a>

## boost::numeric::ublas::identity_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4201 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::identity_matrix::cend1() const
```

AST · строки 4201–4203

```
4202 Возвращает end1 ()
```

<a id="sym-1709964"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4220 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::const_iterator2::const_iterator2()
```

AST · строки 4220–4221

```
4220 Инициализирует — : container_const_reference<self_type> (), it_ ()
4221 Пустое тело функции.
```

<a id="sym-1709965"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4223 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::identity_matrix::const_iterator2::const_iterator2(const self_type & m,const const_subiterator_type & it)
```

AST · строки 4223–4224

```
4223 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
4224 Пустое тело функции.
```

<a id="sym-1709966"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4228 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::identity_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 4228–4232

```
4229 Вызывает BOOST_UBLAS_CHECK (it_ < (*this) ().size_common_, bad_index ())
4230 Операция — ++it_
4231 Возвращает *this
```

<a id="sym-1709967"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4234 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::identity_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 4234–4238

```
4235 Вызывает BOOST_UBLAS_CHECK (it_ > 0, bad_index ())
4236 Операция — --it_
4237 Возвращает *this
```

<a id="sym-1709968"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4242 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::identity_matrix::const_iterator2::operator *() const
```

AST · строки 4242–4244

```
4243 Возвращает one_
```

<a id="sym-1709969"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4251 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::begin() const
```

AST · строки 4251–4253

```
4252 Возвращает const_iterator1 ((*this) (), it_)
```

<a id="sym-1709970"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4258 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::cbegin() const
```

AST · строки 4258–4260

```
4259 Возвращает begin ()
```

<a id="sym-1709971"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4265 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::end() const
```

AST · строки 4265–4267

```
4266 Возвращает const_iterator1 ((*this) (), it_ + 1)
```

<a id="sym-1709972"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4272 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::cend() const
```

AST · строки 4272–4274

```
4273 Возвращает end ()
```

<a id="sym-1709973"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4279 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::rbegin() const
```

AST · строки 4279–4281

```
4280 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1709974"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4286 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::crbegin() const
```

AST · строки 4286–4288

```
4287 Возвращает rbegin ()
```

<a id="sym-1709975"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4293 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::rend() const
```

AST · строки 4293–4295

```
4294 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1709976"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4300 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::identity_matrix::const_iterator2::crend() const
```

AST · строки 4300–4302

```
4301 Возвращает rend ()
```

<a id="sym-1709977"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4307 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::const_iterator2::index1() const
```

AST · строки 4307–4309

```
4308 Возвращает it_
```

<a id="sym-1709978"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4311 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::identity_matrix::const_iterator2::index2() const
```

AST · строки 4311–4313

```
4312 Возвращает it_
```

<a id="sym-1709979"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4317 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::identity_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 4317–4321

```
4318 Вызывает container_const_reference<self_type>::assign (&it ())
4319 Записывает в it_ значение it.it_
4320 Возвращает *this
```

<a id="sym-1709980"></a>

## boost::numeric::ublas::identity_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4325 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::identity_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 4325–4328

```
4326 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4327 Возвращает it_ == it.it_
```

<a id="sym-1709981"></a>

## boost::numeric::ublas::identity_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4337 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::identity_matrix::begin2() const
```

AST · строки 4337–4339

```
4338 Возвращает const_iterator2 (*this, 0)
```

<a id="sym-1709982"></a>

## boost::numeric::ublas::identity_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4341 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::identity_matrix::cbegin2() const
```

AST · строки 4341–4343

```
4342 Возвращает begin2 ()
```

<a id="sym-1709983"></a>

## boost::numeric::ublas::identity_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4345 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::identity_matrix::end2() const
```

AST · строки 4345–4347

```
4346 Возвращает const_iterator2 (*this, size_common_)
```

<a id="sym-1709984"></a>

## boost::numeric::ublas::identity_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4349 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::identity_matrix::cend2() const
```

AST · строки 4349–4351

```
4350 Возвращает end2 ()
```

<a id="sym-1709985"></a>

## boost::numeric::ublas::identity_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4356 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::identity_matrix::rbegin1() const
```

AST · строки 4356–4358

```
4357 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1709986"></a>

## boost::numeric::ublas::identity_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4360 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::identity_matrix::crbegin1() const
```

AST · строки 4360–4362

```
4361 Возвращает rbegin1 ()
```

<a id="sym-1709987"></a>

## boost::numeric::ublas::identity_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4364 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::identity_matrix::rend1() const
```

AST · строки 4364–4366

```
4365 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1709988"></a>

## boost::numeric::ublas::identity_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4368 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::identity_matrix::crend1() const
```

AST · строки 4368–4370

```
4369 Возвращает rend1 ()
```

<a id="sym-1709989"></a>

## boost::numeric::ublas::identity_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4373 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::identity_matrix::rbegin2() const
```

AST · строки 4373–4375

```
4374 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1709990"></a>

## boost::numeric::ublas::identity_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4377 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::identity_matrix::crbegin2() const
```

AST · строки 4377–4379

```
4378 Возвращает rbegin2 ()
```

<a id="sym-1709991"></a>

## boost::numeric::ublas::identity_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4381 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::identity_matrix::rend2() const
```

AST · строки 4381–4383

```
4382 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1709992"></a>

## boost::numeric::ublas::identity_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4385 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::identity_matrix::crend2() const
```

AST · строки 4385–4387

```
4386 Возвращает rend2 ()
```

<a id="sym-1709993"></a>

## boost::numeric::ublas::identity_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4391 · function

```
void boost::numeric::ublas::identity_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 4391–4408

```
4395 Объявляет — serialization::collection_size_type s1 (size1_);
4396 Объявляет — serialization::collection_size_type s2 (size2_);
4399 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
4403 Если (Archive::is_loading::value)
4404   Записывает в size1_ значение s1
4405   Записывает в size2_ значение s2
4406   Записывает в size_common_ значение ((std::min)(size1_, size2_))
```

<a id="sym-1709994"></a>

## boost::numeric::ublas::scalar_matrix::scalar_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4454 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::scalar_matrix()
```

AST · строки 4454–4456

```
4454 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), value_ ()
4456 Пустое тело функции.
```

<a id="sym-1709995"></a>

## boost::numeric::ublas::scalar_matrix::scalar_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4458 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::scalar_matrix(size_type size1,size_type size2,const value_type & value=value_type (1))
```

AST · строки 4458–4460

```
4458 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), value_ (value)
4460 Пустое тело функции.
```

<a id="sym-1709996"></a>

## boost::numeric::ublas::scalar_matrix::scalar_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4462 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::scalar_matrix(const scalar_matrix & m)
```

AST · строки 4462–4464

```
4462 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), value_ (m.value_)
4464 Пустое тело функции.
```

<a id="sym-1709997"></a>

## boost::numeric::ublas::scalar_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4468 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::size1() const
```

AST · строки 4468–4470

```
4469 Возвращает size1_
```

<a id="sym-1709998"></a>

## boost::numeric::ublas::scalar_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4472 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::size2() const
```

AST · строки 4472–4474

```
4473 Возвращает size2_
```

<a id="sym-1709999"></a>

## boost::numeric::ublas::scalar_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4478 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_matrix::resize(size_type size1,size_type size2,bool=true)
```

AST · строки 4478–4481

```
4479 Записывает в size1_ значение size1
4480 Записывает в size2_ значение size2
```

<a id="sym-1710000"></a>

## boost::numeric::ublas::scalar_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4485 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_matrix::operator () (size_type,size_type) const
```

AST · строки 4485–4487

```
4486 Возвращает value_
```

