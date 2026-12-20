# Записи 1701001–1702000

[По модулям](README.md) · [Предыдущий том](symbols-1701.md) · [Следующий том](symbols-1703.md)

<a id="sym-1701001"></a>

## boost::multiprecision::default_ops::eval_fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1476 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value>::type boost::multiprecision::default_ops::eval_fdim(T & result,const A & a,const T & b)
```

Границы Ctags · строки 1476–1508

```
1478 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1479 Операция — using arithmetic_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1480 Объявляет — const ui_type zero = 0u;
1481 Объявляет — arithmetic_type canonical_a = a;
1482 Выбор ветви — switch (eval_fpclassify(b))
1484   Ветка FP_NAN
1485   Ветка FP_INFINITE
1486     Записывает в result значение zero
1487     Завершает вызов без значения
1488   Ветка default
1489     Выходит из ближайшего цикла или switch — break;
1491 Выбор ветви — switch (BOOST_MP_FPCLASSIFY(a))
1493   Ветка FP_NAN
1494     Записывает в result значение zero
1495     Завершает вызов без значения
1496   Ветка FP_INFINITE
1497     Записывает в result значение std::numeric_limits<number<T> >::infinity().backend()
1498     Завершает вызов без значения
1499   Ветка default
1500     Выходит из ближайшего цикла или switch — break;
1502 Если (eval_gt(canonical_a, b))
1504   Вызывает eval_subtract(result, canonical_a, b)
1506 Иначе
1507   Записывает в result значение zero
```

<a id="sym-1701002"></a>

## boost::multiprecision::default_ops::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1511 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_trunc(T & result,const T & a)
```

AST · строки 1511–1530

```
1513 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The trunc function is only valid for floating point types.");
1514 Выбор ветви — switch (eval_fpclassify(a))
1516   Ветка FP_NAN
1517     Записывает в errno значение EDOM
1519   Ветка FP_ZERO
1520   Ветка FP_INFINITE
1521     Записывает в result значение a
1522     Завершает вызов без значения
1523   Ветка default
1524     Выходит из ближайшего цикла или switch — break;
1526 Если (eval_get_sign(a) < 0)
1527   Вызывает eval_ceil(result, a)
1528 Иначе
1529   Вызывает eval_floor(result, a)
```

<a id="sym-1701003"></a>

## boost::multiprecision::default_ops::eval_modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1533 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_modf(T & result,T const & arg,T * pipart)
```

AST · строки 1533–1562

```
1535 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1536 Объявляет — int c = eval_fpclassify(arg);
1537 Если (c == static_cast<int>(FP_NAN))
1539   Если (pipart)
1540     Записывает в *pipart значение arg
1541   Записывает в result значение arg
1542   Завершает вызов без значения
1544 Иначе
1544   Если (c == static_cast<int>(FP_INFINITE))
1546     Если (pipart)
1547       Записывает в *pipart значение arg
1548     Записывает в result значение ui_type(0u)
1549     Завершает вызов без значения
1551 Если (pipart)
1553   Вызывает eval_trunc(*pipart, arg)
1554   Вызывает eval_subtract(result, arg, *pipart)
1556 Иначе
1558   Объявляет — T ipart;
1559   Вызывает eval_trunc(ipart, arg)
1560   Вызывает eval_subtract(result, arg, ipart)
```

<a id="sym-1701004"></a>

## boost::multiprecision::default_ops::eval_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1565 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_round(T & result,const T & a)
```

AST · строки 1565–1590

```
1567 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The round function is only valid for floating point types.");
1568 Операция — using fp_type = typename boost::multiprecision::detail::canonical<float, T>::type;
1569 Объявляет — int c = eval_fpclassify(a);
1570 Если (c == static_cast<int>(FP_NAN))
1572   Записывает в result значение a
1573   Записывает в errno значение EDOM
1574   Завершает вызов без значения
1576 Если ((c == FP_ZERO) || (c == static_cast<int>(FP_INFINITE)))
1578   Записывает в result значение a
1580 Иначе
1580   Если (eval_get_sign(a) < 0)
1582     Вызывает eval_subtract(result, a, fp_type(0.5f))
1583     Вызывает eval_ceil(result, result)
1585   Иначе
1587     Вызывает eval_add(result, a, fp_type(0.5f))
1588     Вызывает eval_floor(result, result)
```

<a id="sym-1701005"></a>

## boost::multiprecision::default_ops::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1593 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_lcm(B & result,const B & a,const B & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701575)

<a id="sym-1701006"></a>

## boost::multiprecision::default_ops::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1595 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_gcd(B & result,const B & a,const B & b)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701574)

<a id="sym-1701007"></a>

## boost::multiprecision::default_ops::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1598 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Arithmetic>::value>::type boost::multiprecision::default_ops::eval_gcd(T & result,const T & a,const Arithmetic & b)
```

Границы Ctags · строки 1598–1605

```
1600 Операция — using si_type = typename boost::multiprecision::detail::canonical<Arithmetic, T>::type;
1601 Объявляет — using default_ops::eval_gcd;
1602 Объявляет — T t;
1603 Записывает в t значение static_cast<si_type>(b)
1604 Вызывает eval_gcd(result, a, t)
```

<a id="sym-1701008"></a>

## boost::multiprecision::default_ops::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1607 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Arithmetic>::value>::type boost::multiprecision::default_ops::eval_gcd(T & result,const Arithmetic & a,const T & b)
```

Передаёт управление eval_gcd с аргументами result, b, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1607–1610

```
1609 Вызывает eval_gcd(result, b, a)
```

<a id="sym-1701009"></a>

## boost::multiprecision::default_ops::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1612 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Arithmetic>::value>::type boost::multiprecision::default_ops::eval_lcm(T & result,const T & a,const Arithmetic & b)
```

Границы Ctags · строки 1612–1619

```
1614 Операция — using si_type = typename boost::multiprecision::detail::canonical<Arithmetic, T>::type;
1615 Объявляет — using default_ops::eval_lcm;
1616 Объявляет — T t;
1617 Записывает в t значение static_cast<si_type>(b)
1618 Вызывает eval_lcm(result, a, t)
```

<a id="sym-1701010"></a>

## boost::multiprecision::default_ops::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1621 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Arithmetic>::value>::type boost::multiprecision::default_ops::eval_lcm(T & result,const Arithmetic & a,const T & b)
```

Передаёт управление eval_lcm с аргументами result, b, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1621–1624

```
1623 Вызывает eval_lcm(result, b, a)
```

<a id="sym-1701011"></a>

## boost::multiprecision::default_ops::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1627 · function

```
BOOST_MP_CXX14_CONSTEXPR std::size_t boost::multiprecision::default_ops::eval_lsb(const T & val)
```

Границы Ctags · строки 1627–1650

```
1629 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1630 Объявляет — int c = eval_get_sign(val);
1631 Если (c == 0)
1633   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
1635 Если (c < 0)
1637   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
1639 Объявляет — std::size_t result = 0;
1640 Объявляет — T mask, t;
1641 Записывает в mask значение ui_type(1)
1642 Тело цикла — do
1644   Вызывает eval_bitwise_and(t, mask, val)
1645   Операция — ++result
1646   Вызывает eval_left_shift(mask, 1)
1642 Условие продолжения — (eval_is_zero(t))
1649 Возвращает --result
```

<a id="sym-1701012"></a>

## boost::multiprecision::default_ops::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1653 · function

```
BOOST_MP_CXX14_CONSTEXPR std::ptrdiff_t boost::multiprecision::default_ops::eval_msb(const T & val)
```

Границы Ctags · строки 1653–1682

```
1655 Объявляет — int c = eval_get_sign(val);
1656 Если (c == 0)
1658   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
1660 Если (c < 0)
1662   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
1672 Объявляет — std::size_t result = 0;
1673 Объявляет — T t(val);
1674 Цикл с условием — while (!eval_is_zero(t))
1676   Вызывает eval_right_shift(t, 1)
1677   Операция — ++result
1679 Операция — --result
1681 Возвращает static_cast<std::ptrdiff_t>(result)
```

<a id="sym-1701013"></a>

## boost::multiprecision::default_ops::eval_bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1685 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_bit_test(const T & val,std::size_t index)
```

AST · строки 1685–1693

```
1687 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1688 Объявляет — T mask, t;
1689 Записывает в mask значение ui_type(1)
1690 Вызывает eval_left_shift(mask, index)
1691 Вызывает eval_bitwise_and(t, mask, val)
1692 Возвращает !eval_is_zero(t)
```

<a id="sym-1701014"></a>

## boost::multiprecision::default_ops::eval_bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1696 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bit_set(T & val,std::size_t index)
```

AST · строки 1696–1703

```
1698 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1699 Объявляет — T mask;
1700 Записывает в mask значение ui_type(1)
1701 Вызывает eval_left_shift(mask, index)
1702 Вызывает eval_bitwise_or(val, mask)
```

<a id="sym-1701015"></a>

## boost::multiprecision::default_ops::eval_bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1706 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bit_flip(T & val,std::size_t index)
```

AST · строки 1706–1713

```
1708 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1709 Объявляет — T mask;
1710 Записывает в mask значение ui_type(1)
1711 Вызывает eval_left_shift(mask, index)
1712 Вызывает eval_bitwise_xor(val, mask)
```

<a id="sym-1701016"></a>

## boost::multiprecision::default_ops::eval_bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1716 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_bit_unset(T & val,std::size_t index)
```

AST · строки 1716–1725

```
1718 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
1719 Объявляет — T mask, t;
1720 Записывает в mask значение ui_type(1)
1721 Вызывает eval_left_shift(mask, index)
1722 Вызывает eval_bitwise_and(t, mask, val)
1723 Если (!eval_is_zero(t))
1724   Вызывает eval_bitwise_xor(val, mask)
```

<a id="sym-1701017"></a>

## boost::multiprecision::default_ops::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1728 · prototype

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_qr(const Backend & x,const Backend & y,Backend & q,Backend & r)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701572)

<a id="sym-1701018"></a>

## boost::multiprecision::default_ops::eval_karatsuba_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1731 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_karatsuba_sqrt(Backend & result,const Backend & x,Backend & r,Backend & t,size_t bits)
```

AST · строки 1731–1804

```
1733 Объявляет — using default_ops::eval_is_zero;
1734 Объявляет — using default_ops::eval_subtract;
1735 Объявляет — using default_ops::eval_right_shift;
1736 Объявляет — using default_ops::eval_left_shift;
1737 Объявляет — using default_ops::eval_bit_set;
1738 Объявляет — using default_ops::eval_decrement;
1739 Объявляет — using default_ops::eval_bitwise_and;
1740 Объявляет — using default_ops::eval_add;
1741 Объявляет — using default_ops::eval_qr;
1743 Операция — using small_uint = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
1745 Объявляет — constexpr small_uint zero = 0u;
1748 Ветка препроцессора — #ifdef BOOST_HAS_INT128
1749   Если (bits <= 128)
1751     Объявляет — uint128_type a{}, b{}, c{};
1752     Вызывает eval_convert_to(&a, x)
1753     Записывает в c значение boost::multiprecision::detail::karatsuba_sqrt(a, b, bits)
1754     Записывает в r значение number<Backend>::canonical_value(b)
1755     Записывает в result значение number<Backend>::canonical_value(c)
1756     Завершает вызов без значения
1758   Ветка препроцессора — #else
1759     Если (bits <= std::numeric_limits<std::uintmax_t>::digits)
1761       Объявляет — std::uintmax_t a{ 0 }, b{ 0 }, c{ 0 };
1762       Вызывает eval_convert_to(&a, x)
1763       Записывает в c значение boost::multiprecision::detail::karatsuba_sqrt(a, b, bits)
1764       Записывает в r значение number<Backend>::canonical_value(b)
1765       Записывает в result значение number<Backend>::canonical_value(c)
1766       Завершает вызов без значения
1770 Объявляет — std::size_t b = bits / 4;
1771 Объявляет — Backend q(x);
1772 Вызывает eval_right_shift(q, b * 2)
1773 Объявляет — Backend s;
1774 Вызывает eval_karatsuba_sqrt(s, q, r, t, bits - b * 2)
1775 Записывает в t значение zero
1776 Вызывает eval_bit_set(t, static_cast<unsigned>(b * 2))
1777 Вызывает eval_left_shift(r, b)
1778 Вызывает eval_decrement(t)
1779 Вызывает eval_bitwise_and(t, x)
1780 Вызывает eval_right_shift(t, b)
1781 Вызывает eval_add(t, r)
1782 Вызывает eval_left_shift(s, 1u)
1783 Вызывает eval_qr(t, s, q, r)
1784 Вызывает eval_left_shift(r, b)
1785 Записывает в t значение zero
1786 Вызывает eval_bit_set(t, static_cast<unsigned>(b))
1787 Вызывает eval_decrement(t)
1788 Вызывает eval_bitwise_and(t, x)
1789 Вызывает eval_add(r, t)
1790 Вызывает eval_left_shift(s, b - 1)
1791 Вызывает eval_add(s, q)
1792 Вызывает eval_multiply(q, q)
1794 Если (r.compare(q) < 0)
1796   Записывает в t значение s
1797   Вызывает eval_left_shift(t, 1u)
1798   Вызывает eval_decrement(t)
1799   Вызывает eval_add(r, t)
1800   Вызывает eval_decrement(s)
1802 Вызывает eval_subtract(r, q)
1803 Записывает в result значение s
```

<a id="sym-1701019"></a>

## boost::multiprecision::default_ops::eval_integer_sqrt_bitwise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1807 · function

```
void BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::eval_integer_sqrt_bitwise(B & s,B & r,const B & x)
```

AST · строки 1807–1862

```
1816 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned char, B>::type;
1818 Записывает в s значение ui_type(0u)
1819 Если (eval_get_sign(x) == 0)
1821   Записывает в r значение ui_type(0u)
1822   Завершает вызов без значения
1824 Объявляет — std::ptrdiff_t g = static_cast<std::ptrdiff_t>(eval_msb(x));
1825 Если (g <= 1)
1827   Записывает в s значение ui_type(1)
1828   Вызывает eval_subtract(r, x, s)
1829   Завершает вызов без значения
1832 Объявляет — B t;
1833 Записывает в r значение x
1834 Обновляет g операцией /= с 2
1835 Объявляет — std::ptrdiff_t org_g = g;
1836 Вызывает eval_bit_set(s, static_cast<std::size_t>(g))
1837 Вызывает eval_bit_set(t, static_cast<std::size_t>(2 * g))
1838 Вызывает eval_subtract(r, x, t)
1839 Операция — --g
1840 Если (eval_get_sign(r) == 0)
1841   Завершает вызов без значения
1842 Объявляет — std::ptrdiff_t msbr = static_cast<std::ptrdiff_t>(eval_msb(r));
1843 Тело цикла — do
1845   Если (msbr >= org_g + g + 1)
1847     Записывает в t значение s
1848     Вызывает eval_left_shift(t, static_cast<std::size_t>(g + 1))
1849     Вызывает eval_bit_set(t, static_cast<std::size_t>(2 * g))
1850     Если (t.compare(r) <= 0)
1852       Вызывает BOOST_MP_ASSERT(g >= 0)
1853       Вызывает eval_bit_set(s, static_cast<std::size_t>(g))
1854       Вызывает eval_subtract(r, t)
1855       Если (eval_get_sign(r) == 0)
1856         Завершает вызов без значения
1857       Записывает в msbr значение static_cast<std::ptrdiff_t>(eval_msb(r))
1860   Операция — --g
1843 Условие продолжения — (g >= 0)
```

<a id="sym-1701020"></a>

## boost::multiprecision::default_ops::eval_integer_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1865 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_integer_sqrt(Backend & result,Backend & r,const Backend & x)
```

AST · строки 1865–1884

```
1867 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
1869   Если (BOOST_MP_IS_CONST_EVALUATED(result.size()))
1870     Возвращает eval_integer_sqrt_bitwise(result, r, x)
1872 Операция — using small_uint = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
1874 Объявляет — constexpr small_uint zero = 0u;
1876 Если (eval_is_zero(x))
1878   Записывает в r значение zero
1879   Записывает в result значение zero
1880   Завершает вызов без значения
1882 Объявляет — Backend t;
1883 Вызывает eval_karatsuba_sqrt(result, x, r, t, eval_msb(x) + 1)
```

<a id="sym-1701021"></a>

## boost::multiprecision::default_ops::eval_conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1887 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_conj(B & result,const B & val)
```

Выполняет присваивание result из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1887–1890

```
1889 Записывает в result значение val
```

<a id="sym-1701022"></a>

## boost::multiprecision::default_ops::eval_proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1892 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_proj(B & result,const B & val)
```

Выполняет присваивание result из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1892–1895

```
1894 Записывает в result значение val
```

<a id="sym-1701023"></a>

## boost::multiprecision::default_ops::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1901 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_floor()
```

Комментарий исходника

```

These have to implemented by the backend, declared here so that our macro generated code compiles OK.
```

<a id="sym-1701024"></a>

## boost::multiprecision::default_ops::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1903 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_ceil()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1297](symbols-1701.md#sym-1700987) · [строка 1527](symbols-1702.md#sym-1701002) · [строка 1583](symbols-1702.md#sym-1701004)

<a id="sym-1701025"></a>

## boost::multiprecision::default_ops::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1905 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_trunc()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1553](symbols-1702.md#sym-1701003)

<a id="sym-1701026"></a>

## boost::multiprecision::default_ops::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1907 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_sqrt()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2093](symbols-1702.md#sym-1701042)

<a id="sym-1701027"></a>

## boost::multiprecision::default_ops::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1909 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_ldexp()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1978](symbols-1702.md#sym-1701034)

<a id="sym-1701028"></a>

## boost::multiprecision::default_ops::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1911 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_frexp()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1945](symbols-1702.md#sym-1701032)

<a id="sym-1701029"></a>

## boost::multiprecision::default_ops::eval_asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1914 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_asinh()
```

Комментарий исходника

```
TODO implement default versions of these:
```

<a id="sym-1701030"></a>

## boost::multiprecision::default_ops::eval_acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1916 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_acosh()
```

Реализация для этой записи пока не установлена.

<a id="sym-1701031"></a>

## boost::multiprecision::default_ops::eval_atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1918 · prototype

```
std::enable_if<sizeof (T)==0>::type boost::multiprecision::default_ops::eval_atanh()
```

Реализация для этой записи пока не установлена.

<a id="sym-1701032"></a>

## boost::multiprecision::default_ops::eval_ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1925 · function

```
BOOST_MP_CXX14_CONSTEXPR typename B::exponent_type boost::multiprecision::default_ops::eval_ilogb(const B & val)
```

Границы Ctags · строки 1925–1947

```
1927 Операция — static_assert(!std::numeric_limits<number<B> >::is_specialized || (std::numeric_limits<number<B> >::radix == 2), "The default implementation of ilogb requires a base 2 number type");
1928 Объявляет — typename B::exponent_type e(0);
1929 Выбор ветви — switch (eval_fpclassify(val))
1931   Ветка FP_NAN
1932   Ветка препроцессора — #ifdef FP_ILOGBNAN
1933     Возвращает FP_ILOGBNAN > 0 ? (std::numeric_limits<typename B::exponent_type>::max)() : (std::numeric_limits<typename B::exponent_type>::min)()
1934     Ветка препроцессора — #else
1935       Возвращает (std::numeric_limits<typename B::exponent_type>::max)()
1937   Ветка FP_INFINITE
1938     Возвращает (std::numeric_limits<typename B::exponent_type>::max)()
1939   Ветка FP_ZERO
1940     Возвращает (std::numeric_limits<typename B::exponent_type>::min)()
1941   Ветка default
1942     Выходит из ближайшего цикла или switch — break;
1944 Объявляет — B result;
1945 Вызывает eval_frexp(result, val, &e)
1946 Возвращает e - 1
```

<a id="sym-1701033"></a>

## boost::multiprecision::default_ops::eval_logb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1950 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_logb(B & result,const B & val)
```

AST · строки 1950–1973

```
1952 Выбор ветви — switch (eval_fpclassify(val))
1954   Ветка FP_NAN
1955     Записывает в result значение val
1956     Записывает в errno значение EDOM
1957     Завершает вызов без значения
1958   Ветка FP_ZERO
1959     Записывает в result значение std::numeric_limits<number<B> >::infinity().backend()
1960     Вызывает result.negate()
1961     Записывает в errno значение ERANGE
1962     Завершает вызов без значения
1963   Ветка FP_INFINITE
1964     Записывает в result значение val
1965     Если (eval_signbit(val))
1966       Вызывает result.negate()
1967     Завершает вызов без значения
1968   Ветка default
1969     Выходит из ближайшего цикла или switch — break;
1971 Операция — using max_t = typename std::conditional<std::is_same<std::intmax_t, long>::value, long long, std::intmax_t>::type;
1972 Записывает в result значение static_cast<max_t>(eval_ilogb(val))
```

<a id="sym-1701034"></a>

## boost::multiprecision::default_ops::eval_scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1975 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_scalbn(B & result,const B & val,A e)
```

AST · строки 1975–1979

```
1977 Операция — static_assert(!std::numeric_limits<number<B> >::is_specialized || (std::numeric_limits<number<B> >::radix == 2), "The default implementation of scalbn requires a base 2 number type");
1978 Вызывает eval_ldexp(result, val, static_cast<typename B::exponent_type>(e))
```

<a id="sym-1701035"></a>

## boost::multiprecision::default_ops::eval_scalbln

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1981 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_scalbln(B & result,const B & val,A e)
```

Передаёт управление eval_scalbn с аргументами result, val, e. Сам вызов записан как отдельная инструкция.

AST · строки 1981–1984

```
1983 Вызывает eval_scalbn(result, val, e)
```

<a id="sym-1701036"></a>

## boost::multiprecision::default_ops::is_arg_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1987 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::is_arg_nan(const T & val,std::integral_constant<bool,true> const &,const std::integral_constant<bool,false> &)
```

AST · строки 1987–1990

```
1989 Возвращает eval_fpclassify(val) == FP_NAN
```

<a id="sym-1701037"></a>

## boost::multiprecision::default_ops::is_arg_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1992 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::is_arg_nan(const T & val,std::integral_constant<bool,false> const &,const std::integral_constant<bool,true> &)
```

Возвращает результат BOOST_MP_ISNAN с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1992–1995

```
1994 Возвращает BOOST_MP_ISNAN(val)
```

<a id="sym-1701038"></a>

## boost::multiprecision::default_ops::is_arg_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 1997 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::is_arg_nan(const T &,std::integral_constant<bool,false> const &,const std::integral_constant<bool,false> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1997–2000

```
1999 Возвращает false
```

<a id="sym-1701039"></a>

## boost::multiprecision::default_ops::is_arg_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2003 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::is_arg_nan(const T & val)
```

AST · строки 2003–2006

```
2005 Возвращает is_arg_nan(val, std::integral_constant<bool, boost::multiprecision::detail::is_backend<T>::value>(), std::is_floating_point<T>())
```

<a id="sym-1701040"></a>

## boost::multiprecision::default_ops::eval_fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2009 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_fmax(T & result,const U & a,const V & b)
```

AST · строки 2009–2019

```
2011 Если (is_arg_nan(a))
2012   Записывает в result значение number<T>::canonical_value(b)
2013 Иначе
2013   Если (is_arg_nan(b))
2014     Записывает в result значение number<T>::canonical_value(a)
2015   Иначе
2015     Если (eval_lt(number<T>::canonical_value(a), number<T>::canonical_value(b)))
2016       Записывает в result значение number<T>::canonical_value(b)
2017     Иначе
2018       Записывает в result значение number<T>::canonical_value(a)
```

<a id="sym-1701041"></a>

## boost::multiprecision::default_ops::eval_fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2021 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_fmin(T & result,const U & a,const V & b)
```

AST · строки 2021–2031

```
2023 Если (is_arg_nan(a))
2024   Записывает в result значение number<T>::canonical_value(b)
2025 Иначе
2025   Если (is_arg_nan(b))
2026     Записывает в result значение number<T>::canonical_value(a)
2027   Иначе
2027     Если (eval_lt(number<T>::canonical_value(a), number<T>::canonical_value(b)))
2028       Записывает в result значение number<T>::canonical_value(a)
2029     Иначе
2030       Записывает в result значение number<T>::canonical_value(b)
```

<a id="sym-1701042"></a>

## boost::multiprecision::default_ops::eval_hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2034 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_hypot(R & result,const T & a,const U & b)
```

AST · строки 2034–2095

```
2039 Объявляет — R x, y;
2040 Записывает в x значение number<R>::canonical_value(a)
2041 Записывает в y значение number<R>::canonical_value(b)
2042 Если (eval_get_sign(x) < 0)
2043   Вызывает x.negate()
2044 Если (eval_get_sign(y) < 0)
2045   Вызывает y.negate()
2049 Объявляет — int c1 = eval_fpclassify(x);
2050 Объявляет — int c2 = eval_fpclassify(y);
2052 Если (c1 == FP_ZERO)
2054   Записывает в result значение y
2055   Завершает вызов без значения
2057 Если (c2 == FP_ZERO)
2059   Записывает в result значение x
2060   Завершает вызов без значения
2062 Если (c1 == FP_INFINITE)
2064   Записывает в result значение x
2065   Завершает вызов без значения
2067 Если ((c2 == FP_INFINITE) || (c2 == FP_NAN))
2069   Записывает в result значение y
2070   Завершает вызов без значения
2072 Если (c1 == FP_NAN)
2074   Записывает в result значение x
2075   Завершает вызов без значения
2078 Если (eval_gt(y, x))
2079   Вызывает x.swap(y)
2081 Вызывает eval_multiply(result, x, std::numeric_limits<number<R> >::epsilon().backend())
2083 Если (eval_gt(result, y))
2085   Записывает в result значение x
2086   Завершает вызов без значения
2089 Объявляет — R rat;
2090 Вызывает eval_divide(rat, y, x)
2091 Вызывает eval_multiply(result, rat, rat)
2092 Вызывает eval_increment(result)
2093 Вызывает eval_sqrt(rat, result)
2094 Вызывает eval_multiply(result, rat, x)
```

<a id="sym-1701043"></a>

## boost::multiprecision::default_ops::eval_nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2098 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_nearbyint(R & result,const T & a)
```

Передаёт управление eval_round с аргументами result, a. Сам вызов записан как отдельная инструкция.

AST · строки 2098–2101

```
2100 Вызывает eval_round(result, a)
```

<a id="sym-1701044"></a>

## boost::multiprecision::default_ops::eval_rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2103 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_rint(R & result,const T & a)
```

Передаёт управление eval_nearbyint с аргументами result, a. Сам вызов записан как отдельная инструкция.

AST · строки 2103–2106

```
2105 Вызывает eval_nearbyint(result, a)
```

<a id="sym-1701045"></a>

## boost::multiprecision::default_ops::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2109 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_backend<T>::value,int>::type boost::multiprecision::default_ops::eval_signbit(const T & val)
```

Границы Ctags · строки 2109–2112

```
2111 Возвращает eval_get_sign(val) < 0 ? 1 : 0
```

<a id="sym-1701046"></a>

## boost::multiprecision::default_ops::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2118 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_real(To & to,const From & from)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2118–2121

```
2120 Записывает в to значение from
```

<a id="sym-1701047"></a>

## boost::multiprecision::default_ops::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2123 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_imag(To & to,const From &)
```

AST · строки 2123–2127

```
2125 Операция — using ui_type = typename std::tuple_element<0, typename To::unsigned_types>::type;
2126 Записывает в to значение ui_type(0)
```

<a id="sym-1701048"></a>

## boost::multiprecision::default_ops_adl::eval_set_real_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2133 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops_adl::eval_set_real_imp(To & to,const From & from)
```

AST · строки 2133–2139

```
2135 Операция — using to_component_type = typename component_type<number<To> >::type;
2136 Объявляет — typename to_component_type::backend_type to_component;
2137 Записывает в to_component значение from
2138 Вызывает eval_set_real(to, to_component)
```

<a id="sym-1701049"></a>

## boost::multiprecision::default_ops_adl::eval_set_imag_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2141 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops_adl::eval_set_imag_imp(To & to,const From & from)
```

AST · строки 2141–2147

```
2143 Операция — using to_component_type = typename component_type<number<To> >::type;
2144 Объявляет — typename to_component_type::backend_type to_component;
2145 Записывает в to_component значение from
2146 Вызывает eval_set_imag(to, to_component)
```

<a id="sym-1701050"></a>

## boost::multiprecision::default_ops::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2153 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<To>::value==number_kind_complex>::type boost::multiprecision::default_ops::eval_set_real(To & to,const From & from)
```

Передаёт управление default_ops_adl::eval_set_real_imp с аргументами to, from. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2153–2156

```
2155 Вызывает default_ops_adl::eval_set_real_imp(to, from)
```

<a id="sym-1701051"></a>

## boost::multiprecision::default_ops::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2158 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<To>::value!=number_kind_complex>::type boost::multiprecision::default_ops::eval_set_real(To & to,const From & from)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2158–2161

```
2160 Записывает в to значение from
```

<a id="sym-1701052"></a>

## boost::multiprecision::default_ops::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2164 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_set_imag(To & to,const From & from)
```

Передаёт управление default_ops_adl::eval_set_imag_imp с аргументами to, from. Сам вызов записан как отдельная инструкция.

AST · строки 2164–2167

```
2166 Вызывает default_ops_adl::eval_set_imag_imp(to, from)
```

<a id="sym-1701053"></a>

## boost::multiprecision::default_ops::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2170 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_set_real(T & to,const T & from)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2170–2173

```
2172 Записывает в to значение from
```

<a id="sym-1701054"></a>

## boost::multiprecision::default_ops::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2175 · function

```
void BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::default_ops::eval_set_imag(T &,const T &)
```

AST · строки 2175–2178

```
2177 Операция — static_assert(sizeof(T) == INT_MAX, "eval_set_imag needs to be specialised for each specific backend");
```

<a id="sym-1701055"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2194 · function

```
BOOST_MP_CXX14_CONSTEXPR int fpclassify boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2194–2198

```
2196 Объявляет — using multiprecision::default_ops::eval_fpclassify;
2197 Возвращает eval_fpclassify(arg.backend())
```

<a id="sym-1701056"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2200 · function

```
BOOST_MP_CXX14_CONSTEXPR int fpclassify boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2200–2204

```
2202 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2203 Возвращает fpclassify BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701057"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2206 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isfinite boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST с фрагментами · строки 2206–2210

```
2208 Объявляет — int v = fpclassify BOOST_PREVENT_MACRO_SUBSTITUTION(arg);
2209 Возвращает (v != static_cast<int>(FP_INFINITE)) && (v != static_cast<int>(FP_NAN))
```

<a id="sym-1701058"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2212 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isfinite boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2212–2216

```
2214 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2215 Возвращает isfinite BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701059"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2218 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isnan boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST с фрагментами · строки 2218–2221

```
2220 Возвращает fpclassify BOOST_PREVENT_MACRO_SUBSTITUTION(arg) == static_cast<int>(FP_NAN)
```

<a id="sym-1701060"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2223 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isnan boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2223–2227

```
2225 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2226 Возвращает isnan BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701061"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2229 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isinf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST с фрагментами · строки 2229–2232

```
2231 Возвращает fpclassify BOOST_PREVENT_MACRO_SUBSTITUTION(arg) == static_cast<int>(FP_INFINITE)
```

<a id="sym-1701062"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2234 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isinf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2234–2238

```
2236 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2237 Возвращает isinf BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701063"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2240 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isnormal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST с фрагментами · строки 2240–2243

```
2242 Возвращает fpclassify BOOST_PREVENT_MACRO_SUBSTITUTION(arg) == static_cast<int>(FP_NORMAL)
```

<a id="sym-1701064"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2245 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isnormal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2245–2249

```
2247 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2248 Возвращает isnormal BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701065"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2255 · function

```
BOOST_MP_CXX14_CONSTEXPR int sign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

Возвращает результат arg.sign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2255–2258

```
2257 Возвращает arg.sign()
```

<a id="sym-1701066"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2260 · function

```
BOOST_MP_CXX14_CONSTEXPR int sign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2260–2264

```
2262 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2263 Возвращает sign BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701067"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2267 · function

```
BOOST_MP_CXX14_CONSTEXPR bool signbit boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2267–2271

```
2269 Объявляет — using default_ops::eval_signbit;
2270 Возвращает static_cast<bool>(eval_signbit(arg.backend()))
```

<a id="sym-1701068"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2273 · function

```
BOOST_MP_CXX14_CONSTEXPR bool signbit boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST с фрагментами · строки 2273–2277

```
2275 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2276 Возвращает static_cast<bool>(signbit BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg)))
```

<a id="sym-1701069"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2279 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> changesign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2279–2282

```
2281 Возвращает -arg
```

<a id="sym-1701070"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2284 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type changesign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags с фрагментами · строки 2284–2288

```
2286 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2287 Возвращает changesign BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(arg))
```

<a id="sym-1701071"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2290 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST · строки 2290–2293

```
2292 Возвращает (boost::multiprecision::signbit)(a) != (boost::multiprecision::signbit)(b) ? (boost::multiprecision::changesign)(a) : a
```

<a id="sym-1701072"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2295 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::detail::expression<tag,A1,A2,A3,A4> & b)
```

AST с фрагментами · строки 2295–2298

```
2297 Возвращает copysign BOOST_PREVENT_MACRO_SUBSTITUTION(a, multiprecision::number<Backend, ExpressionTemplates>(b))
```

<a id="sym-1701073"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2300 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST с фрагментами · строки 2300–2303

```
2302 Возвращает copysign BOOST_PREVENT_MACRO_SUBSTITUTION(multiprecision::number<Backend, ExpressionTemplates>(a), b)
```

<a id="sym-1701074"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2305 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::detail::expression<tagb,A1b,A2b,A3b,A4b> & b)
```

Границы Ctags с фрагментами · строки 2305–2309

```
2307 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2308 Возвращает copysign BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(a), value_type(b))
```

<a id="sym-1701075"></a>

## boost::multiprecision::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2315 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<multiprecision::number<Backend,ExpressionTemplates>>::type boost::multiprecision::real(const multiprecision::number<Backend,ExpressionTemplates> & a)
```

AST · строки 2315–2323

```
2317 Объявляет — using default_ops::eval_real;
2318 Операция — using result_type = typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type;
2319 Объявляет — boost::multiprecision::detail::scoped_default_precision<result_type> precision_guard(a);
2320 Объявляет — result_type result;
2321 Вызывает eval_real(result.backend(), a.backend())
2322 Возвращает result
```

<a id="sym-1701076"></a>

## boost::multiprecision::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2326 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<multiprecision::number<Backend,ExpressionTemplates>>::type boost::multiprecision::imag(const multiprecision::number<Backend,ExpressionTemplates> & a)
```

AST · строки 2326–2334

```
2328 Объявляет — using default_ops::eval_imag;
2329 Операция — using result_type = typename scalar_result_from_possible_complex<multiprecision::number<Backend, ExpressionTemplates> >::type;
2330 Объявляет — boost::multiprecision::detail::scoped_default_precision<result_type> precision_guard(a);
2331 Объявляет — result_type result;
2332 Вызывает eval_imag(result.backend(), a.backend())
2333 Возвращает result
```

<a id="sym-1701077"></a>

## boost::multiprecision::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2338 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type>::type boost::multiprecision::real(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 2338–2343

```
2340 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2341 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2342 Возвращает real(value_type(arg))
```

<a id="sym-1701078"></a>

## boost::multiprecision::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2347 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type>::type boost::multiprecision::imag(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 2347–2352

```
2349 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2350 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2351 Возвращает imag(value_type(arg))
```

<a id="sym-1701079"></a>

## boost::multiprecision::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2361 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_complex,component_type<number<T,ExpressionTemplates>>>::type::type boost::multiprecision::abs(const number<T,ExpressionTemplates> & v)
```

AST · строки 2361–2364

```
2363 Возвращает boost::math::hypot(real(v), imag(v))
```

<a id="sym-1701080"></a>

## boost::multiprecision::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2367 · function

```
boost::multiprecision::abs(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2367–2371

```
2369 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2370 Возвращает abs(static_cast<number_type>(v))
```

<a id="sym-1701081"></a>

## boost::multiprecision::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2375 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_complex,typename scalar_result_from_possible_complex<number<T,ExpressionTemplates>>::type>::type boost::multiprecision::arg(const number<T,ExpressionTemplates> & v)
```

AST · строки 2375–2378

```
2377 Возвращает atan2(imag(v), real(v))
```

<a id="sym-1701082"></a>

## boost::multiprecision::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2381 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,typename scalar_result_from_possible_complex<number<T,ExpressionTemplates>>::type>::type boost::multiprecision::arg(const number<T,ExpressionTemplates> &)
```

AST · строки 2381–2384

```
2383 Возвращает 0
```

<a id="sym-1701083"></a>

## boost::multiprecision::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2387 · function

```
boost::multiprecision::arg(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2387–2391

```
2389 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2390 Возвращает arg(static_cast<number_type>(v))
```

<a id="sym-1701084"></a>

## boost::multiprecision::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2396 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_complex,component_type<number<T,ExpressionTemplates>>>::type::type boost::multiprecision::norm(const number<T,ExpressionTemplates> & v)
```

AST · строки 2396–2400

```
2398 Объявляет — typename component_type<number<T, ExpressionTemplates> >::type a(real(v)), b(imag(v));
2399 Возвращает a * a + b * b
```

<a id="sym-1701085"></a>

## boost::multiprecision::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2403 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value!=number_kind_complex,typename scalar_result_from_possible_complex<number<T,ExpressionTemplates>>::type>::type boost::multiprecision::norm(const number<T,ExpressionTemplates> & v)
```

AST · строки 2403–2406

```
2405 Возвращает v * v
```

<a id="sym-1701086"></a>

## boost::multiprecision::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2409 · function

```
BOOST_MP_CXX14_CONSTEXPR typename scalar_result_from_possible_complex<typename detail::expression<tag,A1,A2,A3,A4>::result_type>::type boost::multiprecision::norm(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2409–2413

```
2411 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2412 Возвращает norm(static_cast<number_type>(v))
```

<a id="sym-1701087"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2416 · function

```
BOOST_MP_CXX14_CONSTEXPR typename complex_result_from_scalar<number<Backend,ExpressionTemplates>>::type boost::multiprecision::polar(number<Backend,ExpressionTemplates> const & r,number<Backend,ExpressionTemplates> const & theta)
```

AST с фрагментами · строки 2416–2419

```
2418 Возвращает typename complex_result_from_scalar<number<Backend, ExpressionTemplates> >::type(number<Backend, ExpressionTemplates>(r * cos(theta)), number<Backend, ExpressionTemplates>(r * sin(theta)))
```

<a id="sym-1701088"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2424 · function

```
boost::multiprecision::polar(detail::expression<tag,A1,A2,A3,A4> const & r,number<Backend,ExpressionTemplates> const & theta)
```

AST с фрагментами · строки 2424–2427

```
2426 Возвращает typename complex_result_from_scalar<number<Backend, ExpressionTemplates> >::type(number<Backend, ExpressionTemplates>(r * cos(theta)), number<Backend, ExpressionTemplates>(r * sin(theta)))
```

<a id="sym-1701089"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2432 · function

```
boost::multiprecision::polar(number<Backend,ExpressionTemplates> const & r,detail::expression<tag,A1,A2,A3,A4> const & theta)
```

AST с фрагментами · строки 2432–2435

```
2434 Возвращает typename complex_result_from_scalar<number<Backend, ExpressionTemplates> >::type(number<Backend, ExpressionTemplates>(r * cos(theta)), number<Backend, ExpressionTemplates>(r * sin(theta)))
```

<a id="sym-1701090"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2440 · function

```
boost::multiprecision::polar(detail::expression<tag,A1,A2,A3,A4> const & r,detail::expression<tagb,A1b,A2b,A3b,A4b> const & theta)
```

AST с фрагментами · строки 2440–2444

```
2442 Операция — using scalar_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2443 Возвращает typename complex_result_from_scalar<scalar_type>::type(scalar_type(r * cos(theta)), scalar_type(r * sin(theta)))
```

<a id="sym-1701091"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2450 · function

```
boost::multiprecision::polar(Scalar const & r,number<Backend,ExpressionTemplates> const & theta)
```

AST с фрагментами · строки 2450–2453

```
2452 Возвращает typename complex_result_from_scalar<number<Backend, ExpressionTemplates> >::type(number<Backend, ExpressionTemplates>(r * cos(theta)), number<Backend, ExpressionTemplates>(r * sin(theta)))
```

<a id="sym-1701092"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2458 · function

```
boost::multiprecision::polar(Scalar const & r,detail::expression<tag,A1,A2,A3,A4> const & theta)
```

AST с фрагментами · строки 2458–2462

```
2460 Операция — using scalar_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2461 Возвращает typename complex_result_from_scalar<scalar_type>::type(scalar_type(r * cos(theta)), scalar_type(r * sin(theta)))
```

<a id="sym-1701093"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2467 · function

```
BOOST_MP_CXX14_CONSTEXPR typename complex_result_from_scalar<number<Backend,ExpressionTemplates>>::type boost::multiprecision::polar(number<Backend,ExpressionTemplates> const & r)
```

AST с фрагментами · строки 2467–2470

```
2469 Возвращает typename complex_result_from_scalar<number<Backend, ExpressionTemplates> >::type(r)
```

<a id="sym-1701094"></a>

## boost::multiprecision::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2474 · function

```
BOOST_MP_CXX14_CONSTEXPR typename complex_result_from_scalar<typename detail::expression<tag,A1,A2,A3,A4>::result_type>::type boost::multiprecision::polar(detail::expression<tag,A1,A2,A3,A4> const & r)
```

AST с фрагментами · строки 2474–2477

```
2476 Возвращает typename complex_result_from_scalar<typename detail::expression<tag, A1, A2, A3, A4>::result_type>::type(r)
```

<a id="sym-1701095"></a>

## boost::math::policies::raise_rounding_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2503 · function

```
void boost::math::policies::raise_rounding_error(T1,T2,T3,T4,T5)
```

AST · строки 2503–2506

```
2505 Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Rounding error"))
```

<a id="sym-1701096"></a>

## boost::math::policies::raise_overflow_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2509 · function

```
void boost::math::policies::raise_overflow_error(T1,T2,T3,T4,T5)
```

AST · строки 2509–2512

```
2511 Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Overflow error"))
```

<a id="sym-1701097"></a>

## boost::math::policies::raise_evaluation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2515 · function

```
void boost::math::policies::raise_evaluation_error(T1,T2,T3,T4,T5)
```

AST · строки 2515–2518

```
2517 Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Evaluation error"))
```

<a id="sym-1701098"></a>

## boost::math::policies::raise_domain_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2521 · function

```
void boost::math::policies::raise_domain_error(T1,T2,T3,T4,T5)
```

AST · строки 2521–2524

```
2523 Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Domain error"))
```

<a id="sym-1701099"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2555 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value!=number_kind_complex,multiprecision::number<Backend,ExpressionTemplates>>::type asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2555–2559

```
2557 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2558 Возвращает boost::math::asinh(arg, c99_error_policy())
```

<a id="sym-1701100"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2563 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 2563–2568

```
2565 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2566 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2567 Возвращает asinh(value_type(arg))
```

<a id="sym-1701101"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2572 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value!=number_kind_complex,multiprecision::number<Backend,ExpressionTemplates>>::type acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2572–2576

```
2574 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2575 Возвращает boost::math::acosh(arg, c99_error_policy())
```

<a id="sym-1701102"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2580 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 2580–2585

```
2582 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2583 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2584 Возвращает acosh(value_type(arg))
```

<a id="sym-1701103"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2589 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value!=number_kind_complex,multiprecision::number<Backend,ExpressionTemplates>>::type atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2589–2593

```
2591 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2592 Возвращает boost::math::atanh(arg, c99_error_policy())
```

<a id="sym-1701104"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2597 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 2597–2602

```
2599 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2600 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2601 Возвращает atanh(value_type(arg))
```

<a id="sym-1701105"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2604 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2604–2608

```
2606 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2607 Возвращает boost::math::cbrt(arg, c99_error_policy())
```

<a id="sym-1701106"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2610 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2610–2615

```
2612 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2613 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2614 Возвращает cbrt(value_type(arg))
```

<a id="sym-1701107"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2617 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2617–2621

```
2619 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2620 Возвращает boost::math::erf(arg, c99_error_policy())
```

<a id="sym-1701108"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2623 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2623–2628

```
2625 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2626 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2627 Возвращает erf(value_type(arg))
```

<a id="sym-1701109"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2630 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2630–2634

```
2632 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2633 Возвращает boost::math::erfc(arg, c99_error_policy())
```

<a id="sym-1701110"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2636 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2636–2641

```
2638 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2639 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2640 Возвращает erfc(value_type(arg))
```

<a id="sym-1701111"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2643 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2643–2647

```
2645 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2646 Возвращает boost::math::expm1(arg, c99_error_policy())
```

<a id="sym-1701112"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2649 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2649–2654

```
2651 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2652 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2653 Возвращает expm1(value_type(arg))
```

<a id="sym-1701113"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2656 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2656–2667

```
2658 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2659 Объявляет — multiprecision::number<Backend, ExpressionTemplates> result;
2660 Записывает в result значение boost::math::lgamma(arg, c99_error_policy())
2661 Если ((boost::multiprecision::isnan)(result) && !(boost::multiprecision::isnan)(arg))
2663   Записывает в result значение std::numeric_limits<multiprecision::number<Backend, ExpressionTemplates> >::infinity()
2664   Записывает в errno значение ERANGE
2666 Возвращает result
```

<a id="sym-1701114"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2669 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2669–2674

```
2671 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2672 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2673 Возвращает lgamma(value_type(arg))
```

<a id="sym-1701115"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2676 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2676–2685

```
2678 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2679 Если ((arg == 0) && std::numeric_limits<multiprecision::number<Backend, ExpressionTemplates> >::has_infinity)
2681   Записывает в errno значение ERANGE
2682   Возвращает 1 / arg
2684 Возвращает boost::math::tgamma(arg, c99_error_policy())
```

<a id="sym-1701116"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2687 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2687–2692

```
2689 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2690 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2691 Возвращает tgamma(value_type(arg))
```

<a id="sym-1701117"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2695 · function

```
BOOST_MP_CXX14_CONSTEXPR long lrint boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

Возвращает результат lround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2695–2698

```
2697 Возвращает lround(arg)
```

<a id="sym-1701118"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2700 · function

```
BOOST_MP_CXX14_CONSTEXPR long lrint boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Возвращает результат lround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2700–2703

```
2702 Возвращает lround(arg)
```

<a id="sym-1701119"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2706 · function

```
BOOST_MP_CXX14_CONSTEXPR long long llrint boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

Возвращает результат llround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2706–2709

```
2708 Возвращает llround(arg)
```

<a id="sym-1701120"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2711 · function

```
BOOST_MP_CXX14_CONSTEXPR long long llrint boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Возвращает результат llround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2711–2714

```
2713 Возвращает llround(arg)
```

<a id="sym-1701121"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2717 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & arg)
```

AST · строки 2717–2721

```
2719 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(arg);
2720 Возвращает boost::math::log1p(arg, c99_error_policy())
```

<a id="sym-1701122"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2723 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & arg)
```

Границы Ctags · строки 2723–2728

```
2725 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2726 Объявляет — detail::scoped_default_precision<value_type> precision_guard(arg);
2727 Возвращает log1p(value_type(arg))
```

<a id="sym-1701123"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2731 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nextafter boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST · строки 2731–2735

```
2733 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2734 Возвращает boost::math::nextafter(a, b, c99_error_policy())
```

<a id="sym-1701124"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2737 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nextafter boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::detail::expression<tag,A1,A2,A3,A4> & b)
```

AST с фрагментами · строки 2737–2741

```
2739 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2740 Возвращает nextafter BOOST_PREVENT_MACRO_SUBSTITUTION(a, multiprecision::number<Backend, ExpressionTemplates>(b))
```

<a id="sym-1701125"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2743 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nextafter boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST с фрагментами · строки 2743–2747

```
2745 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2746 Возвращает nextafter BOOST_PREVENT_MACRO_SUBSTITUTION(multiprecision::number<Backend, ExpressionTemplates>(a), b)
```

<a id="sym-1701126"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2749 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type nextafter boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::detail::expression<tagb,A1b,A2b,A3b,A4b> & b)
```

Границы Ctags с фрагментами · строки 2749–2754

```
2751 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2752 Объявляет — detail::scoped_default_precision<value_type> precision_guard(a, b);
2753 Возвращает nextafter BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(a), value_type(b))
```

<a id="sym-1701127"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2756 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nexttoward boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST · строки 2756–2760

```
2758 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2759 Возвращает boost::math::nextafter(a, b, c99_error_policy())
```

<a id="sym-1701128"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2762 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nexttoward boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::number<Backend,ExpressionTemplates> & a,const multiprecision::detail::expression<tag,A1,A2,A3,A4> & b)
```

AST с фрагментами · строки 2762–2766

```
2764 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2765 Возвращает nexttoward BOOST_PREVENT_MACRO_SUBSTITUTION(a, multiprecision::number<Backend, ExpressionTemplates>(b))
```

<a id="sym-1701129"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2768 · function

```
BOOST_MP_CXX14_CONSTEXPR multiprecision::number<Backend,ExpressionTemplates> nexttoward boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST с фрагментами · строки 2768–2772

```
2770 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(a, b);
2771 Возвращает nexttoward BOOST_PREVENT_MACRO_SUBSTITUTION(multiprecision::number<Backend, ExpressionTemplates>(a), b)
```

<a id="sym-1701130"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2774 · function

```
BOOST_MP_CXX14_CONSTEXPR typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type nexttoward boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & a,const multiprecision::detail::expression<tagb,A1b,A2b,A3b,A4b> & b)
```

Границы Ctags с фрагментами · строки 2774–2779

```
2776 Операция — using value_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
2777 Объявляет — detail::scoped_default_precision<value_type> precision_guard(a, b);
2778 Возвращает nexttoward BOOST_PREVENT_MACRO_SUBSTITUTION(value_type(a), value_type(b))
```

<a id="sym-1701131"></a>

## boost::multiprecision::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2783 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B1,ET1> & boost::multiprecision::add(number<B1,ET1> & result,const number<B2,ET2> & a,const number<B3,ET3> & b)
```

Границы Ctags · строки 2783–2790

```
2785 Операция — static_assert((std::is_convertible<B2, B1>::value), "No conversion to the target of a mixed precision addition exists");
2786 Операция — static_assert((std::is_convertible<B3, B1>::value), "No conversion to the target of a mixed precision addition exists");
2787 Объявляет — using default_ops::eval_add;
2788 Вызывает eval_add(result.backend(), a.backend(), b.backend())
2789 Возвращает result
```

<a id="sym-1701132"></a>

## boost::multiprecision::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2793 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B1,ET1> & boost::multiprecision::subtract(number<B1,ET1> & result,const number<B2,ET2> & a,const number<B3,ET3> & b)
```

Границы Ctags · строки 2793–2800

```
2795 Операция — static_assert((std::is_convertible<B2, B1>::value), "No conversion to the target of a mixed precision addition exists");
2796 Операция — static_assert((std::is_convertible<B3, B1>::value), "No conversion to the target of a mixed precision addition exists");
2797 Объявляет — using default_ops::eval_subtract;
2798 Вызывает eval_subtract(result.backend(), a.backend(), b.backend())
2799 Возвращает result
```

<a id="sym-1701133"></a>

## boost::multiprecision::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2803 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B1,ET1> & boost::multiprecision::multiply(number<B1,ET1> & result,const number<B2,ET2> & a,const number<B3,ET3> & b)
```

Границы Ctags · строки 2803–2810

```
2805 Операция — static_assert((std::is_convertible<B2, B1>::value), "No conversion to the target of a mixed precision addition exists");
2806 Операция — static_assert((std::is_convertible<B3, B1>::value), "No conversion to the target of a mixed precision addition exists");
2807 Объявляет — using default_ops::eval_multiply;
2808 Вызывает eval_multiply(result.backend(), a.backend(), b.backend())
2809 Возвращает result
```

<a id="sym-1701134"></a>

## boost::multiprecision::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2814 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<I>::value,number<B,ET> &>::type boost::multiprecision::add(number<B,ET> & result,const I & a,const I & b)
```

AST · строки 2814–2820

```
2816 Объявляет — using default_ops::eval_add;
2817 Операция — using canonical_type = typename detail::canonical<I, B>::type;
2818 Вызывает eval_add(result.backend(), static_cast<canonical_type>(a), static_cast<canonical_type>(b))
2819 Возвращает result
```

<a id="sym-1701135"></a>

## boost::multiprecision::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2824 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<I>::value,number<B,ET> &>::type boost::multiprecision::subtract(number<B,ET> & result,const I & a,const I & b)
```

AST · строки 2824–2830

```
2826 Объявляет — using default_ops::eval_subtract;
2827 Операция — using canonical_type = typename detail::canonical<I, B>::type;
2828 Вызывает eval_subtract(result.backend(), static_cast<canonical_type>(a), static_cast<canonical_type>(b))
2829 Возвращает result
```

<a id="sym-1701136"></a>

## boost::multiprecision::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2834 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<I>::value,number<B,ET> &>::type boost::multiprecision::multiply(number<B,ET> & result,const I & a,const I & b)
```

AST · строки 2834–2840

```
2836 Объявляет — using default_ops::eval_multiply;
2837 Операция — using canonical_type = typename detail::canonical<I, B>::type;
2838 Вызывает eval_multiply(result.backend(), static_cast<canonical_type>(a), static_cast<canonical_type>(b))
2839 Возвращает result
```

<a id="sym-1701137"></a>

## boost::multiprecision::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2843 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<tag,A1,A2,A3,A4>::result_type boost::multiprecision::trunc(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

Границы Ctags · строки 2843–2847

```
2845 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2846 Возвращает std::move(trunc(number_type(v), pol))
```

<a id="sym-1701138"></a>

## boost::multiprecision::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2850 · function

```
BOOST_MP_CXX14_CONSTEXPR number<Backend,ExpressionTemplates> boost::multiprecision::trunc(const number<Backend,ExpressionTemplates> & v,const Policy &)
```

AST · строки 2850–2857

```
2852 Объявляет — using default_ops::eval_trunc;
2853 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(v);
2854 Объявляет — number<Backend, ExpressionTemplates> result;
2855 Вызывает eval_trunc(result.backend(), v.backend())
2856 Возвращает result
```

<a id="sym-1701139"></a>

## boost::multiprecision::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2860 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::itrunc(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 2860–2867

```
2862 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2863 Объявляет — number_type r(trunc(v, pol));
2864 Если ((r > (std::numeric_limits<int>::max)()) || r < (std::numeric_limits<int>::min)() || !BOOST_MP_ISFINITE(v))
2865   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::itrunc<%1%>(%1%)", nullptr, number_type(v), 0, pol)
2866 Возвращает r.template convert_to<int>()
```

<a id="sym-1701140"></a>

## boost::multiprecision::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2869 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::itrunc(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2869–2872

```
2871 Возвращает itrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701141"></a>

## boost::multiprecision::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2874 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::itrunc(const number<Backend,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 2874–2880

```
2876 Объявляет — number<Backend, ExpressionTemplates> r(trunc(v, pol));
2877 Если ((r > (std::numeric_limits<int>::max)()) || r < (std::numeric_limits<int>::min)() || !BOOST_MP_ISFINITE(v))
2878   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::itrunc<%1%>(%1%)", nullptr, v, 0, pol)
2879 Возвращает r.template convert_to<int>()
```

<a id="sym-1701142"></a>

## boost::multiprecision::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2882 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::itrunc(const number<Backend,ExpressionTemplates> & v)
```

AST · строки 2882–2885

```
2884 Возвращает itrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701143"></a>

## boost::multiprecision::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2887 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::ltrunc(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 2887–2894

```
2889 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2890 Объявляет — number_type r(trunc(v, pol));
2891 Если ((r > (std::numeric_limits<long>::max)()) || r < (std::numeric_limits<long>::min)() || !BOOST_MP_ISFINITE(v))
2892   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::ltrunc<%1%>(%1%)", nullptr, number_type(v), 0L, pol)
2893 Возвращает r.template convert_to<long>()
```

<a id="sym-1701144"></a>

## boost::multiprecision::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2896 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::ltrunc(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2896–2899

```
2898 Возвращает ltrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701145"></a>

## boost::multiprecision::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2901 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::ltrunc(const number<T,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 2901–2907

```
2903 Объявляет — number<T, ExpressionTemplates> r(trunc(v, pol));
2904 Если ((r > (std::numeric_limits<long>::max)()) || r < (std::numeric_limits<long>::min)() || !BOOST_MP_ISFINITE(v))
2905   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::ltrunc<%1%>(%1%)", nullptr, v, 0L, pol)
2906 Возвращает r.template convert_to<long>()
```

<a id="sym-1701146"></a>

## boost::multiprecision::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2909 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::ltrunc(const number<T,ExpressionTemplates> & v)
```

AST · строки 2909–2912

```
2911 Возвращает ltrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701147"></a>

## boost::multiprecision::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2915 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::lltrunc(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 2915–2922

```
2917 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2918 Объявляет — number_type r(trunc(v, pol));
2919 Если ((r > (std::numeric_limits<long long>::max)()) || r < (std::numeric_limits<long long>::min)() || !BOOST_MP_ISFINITE(v))
2920   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::lltrunc<%1%>(%1%)", nullptr, number_type(v), 0LL, pol)
2921 Возвращает r.template convert_to<long long>()
```

<a id="sym-1701148"></a>

## boost::multiprecision::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2924 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::lltrunc(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2924–2927

```
2926 Возвращает lltrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701149"></a>

## boost::multiprecision::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2929 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::lltrunc(const number<T,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 2929–2935

```
2931 Объявляет — number<T, ExpressionTemplates> r(trunc(v, pol));
2932 Если ((r > (std::numeric_limits<long long>::max)()) || r < (std::numeric_limits<long long>::min)() || !BOOST_MP_ISFINITE(v))
2933   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::lltrunc<%1%>(%1%)", nullptr, v, 0LL, pol)
2934 Возвращает r.template convert_to<long long>()
```

<a id="sym-1701150"></a>

## boost::multiprecision::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2937 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::lltrunc(const number<T,ExpressionTemplates> & v)
```

AST · строки 2937–2940

```
2939 Возвращает lltrunc(v, boost::math::policies::policy<>())
```

<a id="sym-1701151"></a>

## boost::multiprecision::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2943 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<tag,A1,A2,A3,A4>::result_type boost::multiprecision::round(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

Границы Ctags · строки 2943–2947

```
2945 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2946 Возвращает std::move(round(static_cast<number_type>(v), pol))
```

<a id="sym-1701152"></a>

## boost::multiprecision::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2949 · function

```
BOOST_MP_CXX14_CONSTEXPR number<T,ExpressionTemplates> boost::multiprecision::round(const number<T,ExpressionTemplates> & v,const Policy &)
```

AST · строки 2949–2956

```
2951 Объявляет — using default_ops::eval_round;
2952 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
2953 Объявляет — number<T, ExpressionTemplates> result;
2954 Вызывает eval_round(result.backend(), v.backend())
2955 Возвращает result
```

<a id="sym-1701153"></a>

## boost::multiprecision::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2959 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::iround(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 2959–2966

```
2961 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2962 Объявляет — number_type r(round(v, pol));
2963 Если ((r > (std::numeric_limits<int>::max)()) || r < (std::numeric_limits<int>::min)() || !BOOST_MP_ISFINITE(v))
2964   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::iround<%1%>(%1%)", nullptr, number_type(v), 0, pol)
2965 Возвращает r.template convert_to<int>()
```

<a id="sym-1701154"></a>

## boost::multiprecision::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2968 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::iround(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2968–2971

```
2970 Возвращает iround(v, boost::math::policies::policy<>())
```

<a id="sym-1701155"></a>

## boost::multiprecision::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2973 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::iround(const number<T,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 2973–2979

```
2975 Объявляет — number<T, ExpressionTemplates> r(round(v, pol));
2976 Если ((r > (std::numeric_limits<int>::max)()) || r < (std::numeric_limits<int>::min)() || !BOOST_MP_ISFINITE(v))
2977   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::iround<%1%>(%1%)", nullptr, v, 0, pol)
2978 Возвращает r.template convert_to<int>()
```

<a id="sym-1701156"></a>

## boost::multiprecision::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2981 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::iround(const number<T,ExpressionTemplates> & v)
```

AST · строки 2981–2984

```
2983 Возвращает iround(v, boost::math::policies::policy<>())
```

<a id="sym-1701157"></a>

## boost::multiprecision::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2986 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::lround(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 2986–2993

```
2988 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
2989 Объявляет — number_type r(round(v, pol));
2990 Если ((r > (std::numeric_limits<long>::max)()) || r < (std::numeric_limits<long>::min)() || !BOOST_MP_ISFINITE(v))
2991   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::lround<%1%>(%1%)", nullptr, number_type(v), 0L, pol)
2992 Возвращает r.template convert_to<long>()
```

<a id="sym-1701158"></a>

## boost::multiprecision::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 2995 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::lround(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 2995–2998

```
2997 Возвращает lround(v, boost::math::policies::policy<>())
```

<a id="sym-1701159"></a>

## boost::multiprecision::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3000 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::lround(const number<T,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 3000–3006

```
3002 Объявляет — number<T, ExpressionTemplates> r(round(v, pol));
3003 Если ((r > (std::numeric_limits<long>::max)()) || r < (std::numeric_limits<long>::min)() || !BOOST_MP_ISFINITE(v))
3004   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::lround<%1%>(%1%)", nullptr, v, 0L, pol)
3005 Возвращает r.template convert_to<long>()
```

<a id="sym-1701160"></a>

## boost::multiprecision::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3008 · function

```
BOOST_MP_CXX14_CONSTEXPR long boost::multiprecision::lround(const number<T,ExpressionTemplates> & v)
```

AST · строки 3008–3011

```
3010 Возвращает lround(v, boost::math::policies::policy<>())
```

<a id="sym-1701161"></a>

## boost::multiprecision::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3014 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::llround(const detail::expression<tag,A1,A2,A3,A4> & v,const Policy & pol)
```

AST · строки 3014–3021

```
3016 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3017 Объявляет — number_type r(round(v, pol));
3018 Если ((r > (std::numeric_limits<long long>::max)()) || r < (std::numeric_limits<long long>::min)() || !BOOST_MP_ISFINITE(v))
3019   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::iround<%1%>(%1%)", nullptr, number_type(v), 0LL, pol)
3020 Возвращает r.template convert_to<long long>()
```

<a id="sym-1701162"></a>

## boost::multiprecision::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3023 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::llround(const detail::expression<tag,A1,A2,A3,A4> & v)
```

AST · строки 3023–3026

```
3025 Возвращает llround(v, boost::math::policies::policy<>())
```

<a id="sym-1701163"></a>

## boost::multiprecision::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3028 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::llround(const number<T,ExpressionTemplates> & v,const Policy & pol)
```

AST · строки 3028–3034

```
3030 Объявляет — number<T, ExpressionTemplates> r(round(v, pol));
3031 Если ((r > (std::numeric_limits<long long>::max)()) || r < (std::numeric_limits<long long>::min)() || !BOOST_MP_ISFINITE(v))
3032   Возвращает boost::math::policies::raise_rounding_error("boost::multiprecision::iround<%1%>(%1%)", nullptr, v, 0LL, pol)
3033 Возвращает r.template convert_to<long long>()
```

<a id="sym-1701164"></a>

## boost::multiprecision::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3036 · function

```
BOOST_MP_CXX14_CONSTEXPR long long boost::multiprecision::llround(const number<T,ExpressionTemplates> & v)
```

AST · строки 3036–3039

```
3038 Возвращает llround(v, boost::math::policies::policy<>())
```

<a id="sym-1701165"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3047 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::frexp(const number<T,ExpressionTemplates> & v,short * pint)
```

Границы Ctags · строки 3047–3054

```
3049 Объявляет — using default_ops::eval_frexp;
3050 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3051 Объявляет — number<T, ExpressionTemplates> result;
3052 Вызывает eval_frexp(result.backend(), v.backend(), pint)
3053 Возвращает result
```

<a id="sym-1701166"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3057 · function

```
boost::multiprecision::frexp(const detail::expression<tag,A1,A2,A3,A4> & v,short * pint)
```

AST · строки 3057–3061

```
3059 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3060 Возвращает std::move(frexp(static_cast<number_type>(v), pint))
```

<a id="sym-1701167"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3063 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::frexp(const number<T,ExpressionTemplates> & v,int * pint)
```

Границы Ctags · строки 3063–3070

```
3065 Объявляет — using default_ops::eval_frexp;
3066 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3067 Объявляет — number<T, ExpressionTemplates> result;
3068 Вызывает eval_frexp(result.backend(), v.backend(), pint)
3069 Возвращает result
```

<a id="sym-1701168"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3073 · function

```
boost::multiprecision::frexp(const detail::expression<tag,A1,A2,A3,A4> & v,int * pint)
```

AST · строки 3073–3077

```
3075 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3076 Возвращает std::move(frexp(static_cast<number_type>(v), pint))
```

<a id="sym-1701169"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3079 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::frexp(const number<T,ExpressionTemplates> & v,long * pint)
```

Границы Ctags · строки 3079–3086

```
3081 Объявляет — using default_ops::eval_frexp;
3082 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3083 Объявляет — number<T, ExpressionTemplates> result;
3084 Вызывает eval_frexp(result.backend(), v.backend(), pint)
3085 Возвращает result
```

<a id="sym-1701170"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3089 · function

```
boost::multiprecision::frexp(const detail::expression<tag,A1,A2,A3,A4> & v,long * pint)
```

AST · строки 3089–3093

```
3091 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3092 Возвращает std::move(frexp(static_cast<number_type>(v), pint))
```

<a id="sym-1701171"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3095 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::frexp(const number<T,ExpressionTemplates> & v,long long * pint)
```

Границы Ctags · строки 3095–3102

```
3097 Объявляет — using default_ops::eval_frexp;
3098 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3099 Объявляет — number<T, ExpressionTemplates> result;
3100 Вызывает eval_frexp(result.backend(), v.backend(), pint)
3101 Возвращает result
```

<a id="sym-1701172"></a>

## boost::multiprecision::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3105 · function

```
boost::multiprecision::frexp(const detail::expression<tag,A1,A2,A3,A4> & v,long long * pint)
```

AST · строки 3105–3109

```
3107 Операция — using number_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3108 Возвращает std::move(frexp(static_cast<number_type>(v), pint))
```

<a id="sym-1701173"></a>

## boost::multiprecision::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3116 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::modf(const number<T,ExpressionTemplates> & v,number<T,ExpressionTemplates> * pipart)
```

Границы Ctags · строки 3116–3123

```
3118 Объявляет — using default_ops::eval_modf;
3119 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3120 Объявляет — number<T, ExpressionTemplates> result;
3121 Вызывает eval_modf(result.backend(), v.backend(), pipart ? &pipart->backend() : nullptr)
3122 Возвращает result
```

<a id="sym-1701174"></a>

## boost::multiprecision::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3125 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<T>::value==number_kind_floating_point,number<T,ExpressionTemplates>>::type boost::multiprecision::modf(const detail::expression<tag,A1,A2,A3,A4> & v,number<T,ExpressionTemplates> * pipart)
```

Границы Ctags · строки 3125–3132

```
3127 Объявляет — using default_ops::eval_modf;
3128 Объявляет — detail::scoped_default_precision<multiprecision::number<T, ExpressionTemplates> > precision_guard(v);
3129 Объявляет — number<T, ExpressionTemplates> result, arg(v);
3130 Вызывает eval_modf(result.backend(), arg.backend(), pipart ? &pipart->backend() : nullptr)
3131 Возвращает result
```

<a id="sym-1701175"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3139 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,ExpressionTemplates>>::type boost::multiprecision::sqrt(const number<B,ExpressionTemplates> & x)
```

AST · строки 3139–3145

```
3141 Объявляет — using default_ops::eval_integer_sqrt;
3142 Объявляет — number<B, ExpressionTemplates> s, r;
3143 Вызывает eval_integer_sqrt(s.backend(), r.backend(), x.backend())
3144 Возвращает s
```

<a id="sym-1701176"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3148 · function

```
boost::multiprecision::sqrt(const detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 3148–3156

```
3150 Объявляет — using default_ops::eval_integer_sqrt;
3151 Операция — using result_type = typename detail::expression<tag, A1, A2, A3, A4>::result_type;
3152 Объявляет — detail::scoped_default_precision<result_type> precision_guard(arg);
3153 Объявляет — result_type result, v(arg), r;
3154 Вызывает eval_integer_sqrt(result.backend(), r.backend(), v.backend())
3155 Возвращает result
```

<a id="sym-1701177"></a>

## boost::multiprecision::default_ops::fma_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3167 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::fma_func::operator ()(B & result,const T & a,const U & b,const V & c) const
```

Передаёт управление eval_multiply_add с аргументами result, a, b, c. Сам вызов записан как отдельная инструкция.

AST · строки 3167–3170

```
3169 Вызывает eval_multiply_add(result, a, b, c)
```

<a id="sym-1701178"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3181 · function

```
boost::multiprecision::fma(const number<Backend,et_on> & a,const U & b,const V & c)
```

AST · строки 3181–3185

```
3183 Возвращает detail::expression<detail::function, default_ops::fma_func, number<Backend, et_on>, U, V>( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701179"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3193 · function

```
boost::multiprecision::fma(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const U & b,const V & c)
```

AST · строки 3193–3197

```
3195 Возвращает detail::expression<detail::function, default_ops::fma_func, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, U, V>( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701180"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3205 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(number_category<number<Backend,et_off>>::value==number_kind_floating_point)&& (is_number<U>::value||is_number_expression<U>::value||boost::multiprecision::detail::is_arithmetic<U>::value)&& (is_number<V>::value||is_number_expression<V>::value||boost::multiprecision::detail::is_arithmetic<V>::value),number<Backend,et_off>>::type boost::multiprecision::fma(const number<Backend,et_off> & a,const U & b,const V & c)
```

AST · строки 3205–3212

```
3207 Объявляет — using default_ops::eval_multiply_add;
3208 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(a, b, c);
3209 Объявляет — number<Backend, et_off> result;
3210 Вызывает eval_multiply_add(result.backend(), number<Backend, et_off>::canonical_value(a), number<Backend, et_off>::canonical_value(b), number<Backend, et_off>::canonical_value(c))
3211 Возвращает result
```

<a id="sym-1701181"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3220 · function

```
boost::multiprecision::fma(const U & a,const number<Backend,et_on> & b,const V & c)
```

AST · строки 3220–3224

```
3222 Возвращает detail::expression<detail::function, default_ops::fma_func, U, number<Backend, et_on>, V>( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701182"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3232 · function

```
boost::multiprecision::fma(const U & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b,const V & c)
```

AST · строки 3232–3236

```
3234 Возвращает detail::expression<detail::function, default_ops::fma_func, U, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701183"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3244 · function

```
boost::multiprecision::fma(const U & a,const number<Backend,et_off> & b,const V & c)
```

AST · строки 3244–3251

```
3246 Объявляет — using default_ops::eval_multiply_add;
3247 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(a, b, c);
3248 Объявляет — number<Backend, et_off> result;
3249 Вызывает eval_multiply_add(result.backend(), number<Backend, et_off>::canonical_value(a), number<Backend, et_off>::canonical_value(b), number<Backend, et_off>::canonical_value(c))
3250 Возвращает result
```

<a id="sym-1701184"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3259 · function

```
boost::multiprecision::fma(const U & a,const V & b,const number<Backend,et_on> & c)
```

AST · строки 3259–3263

```
3261 Возвращает detail::expression<detail::function, default_ops::fma_func, U, V, number<Backend, et_on> >( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701185"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3271 · function

```
boost::multiprecision::fma(const U & a,const V & b,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & c)
```

AST · строки 3271–3275

```
3273 Возвращает detail::expression<detail::function, default_ops::fma_func, U, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >( default_ops::fma_func(), a, b, c)
```

<a id="sym-1701186"></a>

## boost::multiprecision::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3283 · function

```
boost::multiprecision::fma(const U & a,const V & b,const number<Backend,et_off> & c)
```

AST · строки 3283–3290

```
3285 Объявляет — using default_ops::eval_multiply_add;
3286 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(a, b, c);
3287 Объявляет — number<Backend, et_off> result;
3288 Вызывает eval_multiply_add(result.backend(), number<Backend, et_off>::canonical_value(a), number<Backend, et_off>::canonical_value(b), number<Backend, et_off>::canonical_value(c))
3289 Возвращает result
```

<a id="sym-1701187"></a>

## boost::multiprecision::default_ops::remquo_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3297 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::remquo_func::operator ()(B & result,const T & a,const U & b,int * pi) const
```

Передаёт управление eval_remquo с аргументами result, a, b, pi. Сам вызов записан как отдельная инструкция.

AST · строки 3297–3300

```
3299 Вызывает eval_remquo(result, a, b, pi)
```

<a id="sym-1701188"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3309 · function

```
boost::multiprecision::remquo(const number<Backend,et_on> & a,const U & b,int * pi)
```

AST · строки 3309–3313

```
3311 Возвращает detail::expression<detail::function, default_ops::remquo_func, number<Backend, et_on>, U, int*>( default_ops::remquo_func(), a, b, pi)
```

<a id="sym-1701189"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3319 · function

```
boost::multiprecision::remquo(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const U & b,int * pi)
```

AST · строки 3319–3323

```
3321 Возвращает detail::expression<detail::function, default_ops::remquo_func, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, U, int*>( default_ops::remquo_func(), a, b, pi)
```

<a id="sym-1701190"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3329 · function

```
boost::multiprecision::remquo(const U & a,const number<Backend,et_on> & b,int * pi)
```

AST · строки 3329–3333

```
3331 Возвращает detail::expression<detail::function, default_ops::remquo_func, U, number<Backend, et_on>, int*>( default_ops::remquo_func(), a, b, pi)
```

<a id="sym-1701191"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3339 · function

```
boost::multiprecision::remquo(const U & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b,int * pi)
```

AST · строки 3339–3343

```
3341 Возвращает detail::expression<detail::function, default_ops::remquo_func, U, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, int*>( default_ops::remquo_func(), a, b, pi)
```

<a id="sym-1701192"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3349 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<number<Backend,et_on>>::value==number_kind_floating_point,number<Backend,et_off>>::type boost::multiprecision::remquo(const number<Backend,et_off> & a,const U & b,int * pi)
```

AST · строки 3349–3356

```
3351 Объявляет — using default_ops::eval_remquo;
3352 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(a, b);
3353 Объявляет — number<Backend, et_off> result;
3354 Вызывает eval_remquo(result.backend(), a.backend(), number<Backend, et_off>::canonical_value(b), pi)
3355 Возвращает result
```

<a id="sym-1701193"></a>

## boost::multiprecision::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3361 · function

```
boost::multiprecision::remquo(const U & a,const number<Backend,et_off> & b,int * pi)
```

AST · строки 3361–3368

```
3363 Объявляет — using default_ops::eval_remquo;
3364 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(a, b);
3365 Объявляет — number<Backend, et_off> result;
3366 Вызывает eval_remquo(result.backend(), number<Backend, et_off>::canonical_value(a), b.backend(), pi)
3367 Возвращает result
```

<a id="sym-1701194"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3372 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,ExpressionTemplates>>::type boost::multiprecision::sqrt(const number<B,ExpressionTemplates> & x,number<B,ExpressionTemplates> & r)
```

AST · строки 3372–3379

```
3374 Объявляет — using default_ops::eval_integer_sqrt;
3375 Объявляет — detail::scoped_default_precision<multiprecision::number<B, ExpressionTemplates> > precision_guard(x, r);
3376 Объявляет — number<B, ExpressionTemplates> s;
3377 Вызывает eval_integer_sqrt(s.backend(), r.backend(), x.backend())
3378 Возвращает s
```

<a id="sym-1701195"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3382 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,ExpressionTemplates>>::type boost::multiprecision::sqrt(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & arg,number<B,ExpressionTemplates> & r)
```

AST · строки 3382–3390

```
3384 Объявляет — using default_ops::eval_integer_sqrt;
3385 Объявляет — detail::scoped_default_precision<multiprecision::number<B, ExpressionTemplates> > precision_guard(r);
3386 Объявляет — number<B, ExpressionTemplates> s;
3387 Объявляет — number<B, ExpressionTemplates> x(arg);
3388 Вызывает eval_integer_sqrt(s.backend(), r.backend(), x.backend())
3389 Возвращает s
```

<a id="sym-1701196"></a>

## boost::multiprecision::detail::abs_funct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3774 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::abs_funct::operator ()(Backend & result,const Backend & arg) const
```

AST · строки 3774–3778

```
3776 Объявляет — using default_ops::eval_abs;
3777 Вызывает eval_abs(result, arg)
```

<a id="sym-1701197"></a>

## boost::multiprecision::detail::conj_funct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3783 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::conj_funct::operator ()(Backend & result,const Backend & arg) const
```

AST · строки 3783–3787

```
3785 Объявляет — using default_ops::eval_conj;
3786 Вызывает eval_conj(result, arg)
```

<a id="sym-1701198"></a>

## boost::multiprecision::detail::conj_funct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3793 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<std::is_constructible<Other,Backend>::value>::type boost::multiprecision::detail::conj_funct::operator ()(Other & result,const Backend & arg) const
```

Границы Ctags · строки 3793–3798

```
3795 Объявляет — using default_ops::eval_conj;
3796 Объявляет — Other t(arg);
3797 Вызывает eval_conj(result, t)
```

<a id="sym-1701199"></a>

## boost::multiprecision::detail::proj_funct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3803 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::proj_funct::operator ()(Backend & result,const Backend & arg) const
```

AST · строки 3803–3807

```
3805 Объявляет — using default_ops::eval_proj;
3806 Вызывает eval_proj(result, arg)
```

<a id="sym-1701200"></a>

## boost::multiprecision::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3816 · function

```
boost::multiprecision::abs(const detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 3816–3821

```
3818 Возвращает detail::expression< detail::function, detail::abs_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>, detail::expression<tag, A1, A2, A3, A4> >( detail::abs_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>(), arg)
```

<a id="sym-1701201"></a>

## boost::multiprecision::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3826 · function

```
boost::multiprecision::abs(const number<Backend,et_on> & arg)
```

AST · строки 3826–3831

```
3828 Возвращает detail::expression< detail::function, detail::abs_funct<Backend>, number<Backend, et_on> >( detail::abs_funct<Backend>(), arg)
```

<a id="sym-1701202"></a>

## boost::multiprecision::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3834 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value!=number_kind_complex,number<Backend,et_off>>::type boost::multiprecision::abs(const number<Backend,et_off> & arg)
```

AST · строки 3834–3841

```
3836 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(arg);
3837 Объявляет — number<Backend, et_off> result;
3838 Объявляет — using default_ops::eval_abs;
3839 Вызывает eval_abs(result.backend(), arg.backend())
3840 Возвращает result
```

<a id="sym-1701203"></a>

## boost::multiprecision::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3846 · function

```
boost::multiprecision::conj(const detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 3846–3851

```
3848 Возвращает detail::expression< detail::function, detail::conj_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>, detail::expression<tag, A1, A2, A3, A4> >( detail::conj_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>(), arg)
```

<a id="sym-1701204"></a>

## boost::multiprecision::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3855 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::function,detail::conj_funct<Backend>,number<Backend,et_on>> boost::multiprecision::conj(const number<Backend,et_on> & arg)
```

AST · строки 3855–3860

```
3857 Возвращает detail::expression< detail::function, detail::conj_funct<Backend>, number<Backend, et_on> >( detail::conj_funct<Backend>(), arg)
```

<a id="sym-1701205"></a>

## boost::multiprecision::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3863 · function

```
BOOST_MP_CXX14_CONSTEXPR number<Backend,et_off> boost::multiprecision::conj(const number<Backend,et_off> & arg)
```

AST · строки 3863–3870

```
3865 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(arg);
3866 Объявляет — number<Backend, et_off> result;
3867 Объявляет — using default_ops::eval_conj;
3868 Вызывает eval_conj(result.backend(), arg.backend())
3869 Возвращает result
```

<a id="sym-1701206"></a>

## boost::multiprecision::proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3875 · function

```
boost::multiprecision::proj(const detail::expression<tag,A1,A2,A3,A4> & arg)
```

AST · строки 3875–3880

```
3877 Возвращает detail::expression< detail::function, detail::proj_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>, detail::expression<tag, A1, A2, A3, A4> >( detail::proj_funct<typename detail::backend_type<detail::expression<tag, A1, A2, A3, A4> >::type>(), arg)
```

<a id="sym-1701207"></a>

## boost::multiprecision::proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3884 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::function,detail::proj_funct<Backend>,number<Backend,et_on>> boost::multiprecision::proj(const number<Backend,et_on> & arg)
```

AST · строки 3884–3889

```
3886 Возвращает detail::expression< detail::function, detail::proj_funct<Backend>, number<Backend, et_on> >( detail::proj_funct<Backend>(), arg)
```

<a id="sym-1701208"></a>

## boost::multiprecision::proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3892 · function

```
BOOST_MP_CXX14_CONSTEXPR number<Backend,et_off> boost::multiprecision::proj(const number<Backend,et_off> & arg)
```

AST · строки 3892–3899

```
3894 Объявляет — detail::scoped_default_precision<multiprecision::number<Backend, et_off> > precision_guard(arg);
3895 Объявляет — number<Backend, et_off> result;
3896 Объявляет — using default_ops::eval_proj;
3897 Вызывает eval_proj(result.backend(), arg.backend())
3898 Возвращает result
```

<a id="sym-1701209"></a>

## boost::multiprecision::UNARY_OP_FUNCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3901 · function

```
boost::multiprecision::UNARY_OP_FUNCTOR(fabs,number_kind_floating_point)
```

Границы Ctags · строки 3901–3991

```
3989 Объявляет — using default_ops::eval_ilogb;
3990 Возвращает eval_ilogb(val.backend())
```

<a id="sym-1701210"></a>

## boost::multiprecision::ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 3995 · function

```
boost::multiprecision::ilogb(const detail::expression<tag,A1,A2,A3,A4> & val)
```

AST · строки 3995–4000

```
3997 Объявляет — using default_ops::eval_ilogb;
3998 Объявляет — typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type arg(val);
3999 Возвращает eval_ilogb(arg.backend())
```

<a id="sym-1701211"></a>

## boost::math::detail::sinc_pi_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4013 · prototype

```
T boost::math::detail::sinc_pi_imp(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701212"></a>

## boost::math::detail::sinhc_pi_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4015 · prototype

```
T boost::math::detail::sinhc_pi_imp(T,const Policy &)
```

[Разбор связанной реализации](symbols-1692.md#sym-1691113)

<a id="sym-1701213"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4020 · function

```
multiprecision::number<Backend,ExpressionTemplates> boost::math::sinc_pi(const multiprecision::number<Backend,ExpressionTemplates> & x)
```

AST · строки 4020–4024

```
4022 Объявляет — boost::multiprecision::detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(x);
4023 Возвращает detail::sinc_pi_imp(x)
```

<a id="sym-1701214"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4027 · function

```
multiprecision::number<Backend,ExpressionTemplates> boost::math::sinc_pi(const multiprecision::number<Backend,ExpressionTemplates> & x,const Policy &)
```

AST · строки 4027–4031

```
4029 Объявляет — boost::multiprecision::detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(x);
4030 Возвращает detail::sinc_pi_imp(x)
```

<a id="sym-1701215"></a>

## boost::math::sinhc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4034 · function

```
multiprecision::number<Backend,ExpressionTemplates> boost::math::sinhc_pi(const multiprecision::number<Backend,ExpressionTemplates> & x)
```

AST · строки 4034–4038

```
4036 Объявляет — boost::multiprecision::detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(x);
4037 Возвращает detail::sinhc_pi_imp(x, boost::math::policies::policy<>())
```

<a id="sym-1701216"></a>

## boost::math::sinhc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/default_ops.hpp, строка 4041 · function

```
multiprecision::number<Backend,ExpressionTemplates> boost::math::sinhc_pi(const multiprecision::number<Backend,ExpressionTemplates> & x,const Policy & pol)
```

AST · строки 4041–4045

```
4043 Объявляет — boost::multiprecision::detail::scoped_default_precision<multiprecision::number<Backend, ExpressionTemplates> > precision_guard(x, pol);
4044 Возвращает detail::sinhc_pi_imp(x, pol)
```

<a id="sym-1701217"></a>

## boost::multiprecision::detail::digits10_2_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 11 · function

```
unsigned long boost::multiprecision::detail::digits10_2_2(unsigned long d10)
```

AST · строки 11–14

```
13 Возвращает (d10 * 1000uL) / 301uL + ((d10 * 1000uL) % 301 ? 2u : 1u)
```

<a id="sym-1701218"></a>

## boost::multiprecision::detail::digits2_2_10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 16 · function

```
unsigned long boost::multiprecision::detail::digits2_2_10(unsigned long d2)
```

AST · строки 16–19

```
18 Возвращает (d2 * 301uL) / 1000uL
```

<a id="sym-1701219"></a>

## boost::multiprecision::detail::digits10_2_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 24 · function

```
std::size_t boost::multiprecision::detail::digits10_2_2(std::size_t d10)
```

AST · строки 24–27

```
26 Возвращает (d10 * 1000uL) / 301uL + ((d10 * 1000uL) % 301 ? 2u : 1u)
```

<a id="sym-1701220"></a>

## boost::multiprecision::detail::digits2_2_10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 29 · function

```
std::size_t boost::multiprecision::detail::digits2_2_10(std::size_t d2)
```

AST · строки 29–32

```
31 Возвращает (d2 * 301uL) / 1000uL
```

<a id="sym-1701221"></a>

## boost::multiprecision::detail::digits10_2_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 35 · function

```
std::enable_if<sizeof (I)<=sizeof (unsigned long),unsigned long>::type boost::multiprecision::detail::digits10_2_2(I d10)
```

AST · строки 35–38

```
37 Возвращает digits10_2_2(static_cast<unsigned long>(d10))
```

<a id="sym-1701222"></a>

## boost::multiprecision::detail::digits2_2_10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/digits.hpp, строка 41 · function

```
std::enable_if<sizeof (I)<=sizeof (unsigned long),unsigned long>::type boost::multiprecision::detail::digits2_2_10(I d10)
```

AST · строки 41–44

```
43 Возвращает digits2_2_10(static_cast<unsigned long>(d10))
```

<a id="sym-1701223"></a>

## boost::multiprecision::backends::detail::dynamic_array::dynamic_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/dynamic_array.hpp, строка 26 · function

```
boost::multiprecision::backends::detail::dynamic_array::dynamic_array()
```

AST · строки 26–28

```
27 Инициализирует — : base_class_type(static_cast<typename base_class_type::size_type>(ElemNumber), static_cast<typename base_class_type::value_type>(0u))
28 Пустое тело функции.
```

<a id="sym-1701224"></a>

## boost::multiprecision::backends::detail::dynamic_array::dynamic_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/dynamic_array.hpp, строка 30 · function

```
boost::multiprecision::backends::detail::dynamic_array::dynamic_array(std::initializer_list<std::uint32_t> lst)
```

AST · строки 30–37

```
31 Инициализирует — : base_class_type(static_cast<typename base_class_type::size_type>(ElemNumber), static_cast<typename base_class_type::value_type>(0u))
34 Вызывает std::copy(lst.begin(), lst.begin() + (std::min)(std::size_t(lst.size()), std::size_t(ElemNumber)), data())
```

<a id="sym-1701225"></a>

## boost::multiprecision::backends::detail::dynamic_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/dynamic_array.hpp, строка 39 · function

```
base_class_type::value_type * boost::multiprecision::backends::detail::dynamic_array::data()
```

AST · строки 39–39

```
39 Возвращает &(*(this->begin()))
```

<a id="sym-1701226"></a>

## boost::multiprecision::backends::detail::dynamic_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/dynamic_array.hpp, строка 40 · function

```
const typename base_class_type::value_type * boost::multiprecision::backends::detail::dynamic_array::data() const
```

AST · строки 40–40

```
40 Возвращает &(*(this->begin()))
```

<a id="sym-1701227"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 51 · prototype

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1701228"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 52 · function

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value(boost::multiprecision::detail::empty_init_t)
```

AST · строки 52–52

```
52 Инициализирует — : value_ {}
52 Пустое тело функции.
```

<a id="sym-1701229"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 55 · function

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value(boost::multiprecision::detail::empty_init_t,U && value,Args &&...args)
```

AST · строки 55–56

```
55 Инициализирует — : value_ {std::forward<U>(value), std::forward<Args>(args)...}
56 Пустое тело функции.
```

<a id="sym-1701230"></a>

## boost::multiprecision::detail::empty_impl::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 58 · function

```
const T & boost::multiprecision::detail::empty_impl::empty_value::get() const
```

Границы Ctags · строки 58–58

```
58 Возвращает value_
```

<a id="sym-1701231"></a>

## boost::multiprecision::detail::empty_impl::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 59 · function

```
T & boost::multiprecision::detail::empty_impl::empty_value::get()
```

Границы Ctags · строки 59–59

```
59 Возвращает value_
```

<a id="sym-1701232"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 68 · prototype

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1701233"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 69 · function

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value(boost::multiprecision::detail::empty_init_t)
```

AST · строки 69–69

```
69 Инициализирует — : T{}
69 Пустое тело функции.
```

<a id="sym-1701234"></a>

## boost::multiprecision::detail::empty_impl::empty_value::empty_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 72 · function

```
boost::multiprecision::detail::empty_impl::empty_value::empty_value(boost::multiprecision::detail::empty_init_t,U && value,Args &&...args)
```

AST · строки 72–73

```
72 Инициализирует — : T{std::forward<U>(value), std::forward<Args>(args)...}
73 Пустое тело функции.
```

<a id="sym-1701235"></a>

## boost::multiprecision::detail::empty_impl::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 75 · function

```
const T & boost::multiprecision::detail::empty_impl::empty_value::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 75–75

```
75 Возвращает *this
```

<a id="sym-1701236"></a>

## boost::multiprecision::detail::empty_impl::empty_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/empty_value.hpp, строка 76 · function

```
T & boost::multiprecision::detail::empty_impl::empty_value::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 76–76

```
76 Возвращает *this
```

<a id="sym-1701237"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 27 · function

```
const number<B,ExpressionTemplates> boost::multiprecision::operator +(const number<B,ExpressionTemplates> & v)
```

AST · строки 27–27

```
27 Возвращает v
```

<a id="sym-1701238"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 29 · function

```
const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & v)
```

AST · строки 29–29

```
29 Возвращает v
```

<a id="sym-1701239"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 31 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,number<B,et_on>> boost::multiprecision::operator -(const number<B,et_on> & v)
```

Границы Ctags · строки 31–35

```
33 Операция — static_assert(is_signed_number<B>::value, "Negating an unsigned type results in ill-defined behavior.");
34 Возвращает detail::expression<detail::negate, number<B, et_on> >(v)
```

<a id="sym-1701240"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 38 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator -(number<B,et_on> && v)
```

AST · строки 38–43

```
40 Операция — static_assert(is_signed_number<B>::value, "Negating an unsigned type results in ill-defined behavior.");
41 Вызывает v.backend().negate()
42 Возвращает std::move(v)
```

<a id="sym-1701241"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 46 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<tag,Arg1,Arg2,Arg3,Arg4>> boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & v)
```

Границы Ctags · строки 46–50

```
48 Операция — static_assert((is_signed_number<typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type>::value), "Negating an unsigned type results in ill-defined behavior.");
49 Возвращает detail::expression<detail::negate, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(v)
```

<a id="sym-1701242"></a>

## boost::multiprecision::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 54 · function

```
boost::multiprecision::operator ~(const number<B,et_on> & v)
```

AST · строки 54–54

```
54 Возвращает detail::expression<detail::complement_immediates, number<B, et_on> >(v)
```

<a id="sym-1701243"></a>

## boost::multiprecision::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 59 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator ~(number<B,et_on> && v)
```

AST · строки 59–64

```
61 Объявляет — using default_ops::eval_complement;
62 Вызывает eval_complement(v.backend(), v.backend())
63 Возвращает std::move(v)
```

<a id="sym-1701244"></a>

## boost::multiprecision::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 69 · function

```
boost::multiprecision::operator ~(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & v)
```

AST · строки 69–69

```
69 Возвращает detail::expression<detail::bitwise_complement, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(v)
```

<a id="sym-1701245"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 75 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::add_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator +(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 75–78

```
77 Возвращает detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701246"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 82 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator +(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 82–87

```
84 Объявляет — using default_ops::eval_add;
85 Вызывает eval_add(a.backend(), b.backend())
86 Возвращает std::move(a)
```

<a id="sym-1701247"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 90 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator +(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 90–95

```
92 Объявляет — using default_ops::eval_add;
93 Вызывает eval_add(b.backend(), a.backend())
94 Возвращает std::move(b)
```

<a id="sym-1701248"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 98 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator +(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 98–103

```
100 Объявляет — using default_ops::eval_add;
101 Вызывает eval_add(a.backend(), b.backend())
102 Возвращает std::move(a)
```

<a id="sym-1701249"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 107 · function

```
boost::multiprecision::operator +(const number<B,et_on> & a,const V & b)
```

AST · строки 107–110

```
109 Возвращает detail::expression<detail::add_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701250"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 114 · function

```
boost::multiprecision::operator +(number<B,et_on> && a,const V & b)
```

AST · строки 114–119

```
116 Объявляет — using default_ops::eval_add;
117 Вызывает eval_add(a.backend(), number<B, et_on>::canonical_value(b))
118 Возвращает std::move(a)
```

<a id="sym-1701251"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 123 · function

```
boost::multiprecision::operator +(const V & a,const number<B,et_on> & b)
```

AST · строки 123–126

```
125 Возвращает detail::expression<detail::add_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701252"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 130 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_on>>::value,number<B,et_on>>::type boost::multiprecision::operator +(const V & a,number<B,et_on> && b)
```

AST · строки 130–135

```
132 Объявляет — using default_ops::eval_add;
133 Вызывает eval_add(b.backend(), number<B, et_on>::canonical_value(a))
134 Возвращает std::move(b)
```

<a id="sym-1701253"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 139 · function

```
boost::multiprecision::operator +(const number<B,ET> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 139–142

```
141 Возвращает detail::expression<detail::plus, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701254"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 148 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 148–152

```
150 Обновляет a операцией += с b
151 Возвращает std::move(a)
```

<a id="sym-1701255"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 157 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 157–160

```
159 Возвращает detail::expression<detail::plus, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701256"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 164 · function

```
boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 164–167

```
166 Возвращает detail::expression<detail::plus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701257"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 173 · function

```
boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 173–177

```
175 Обновляет b операцией += с a
176 Возвращает std::move(b)
```

<a id="sym-1701258"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 182 · function

```
boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 182–185

```
184 Возвращает detail::expression<detail::plus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701259"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 189 · function

```
boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 189–192

```
191 Возвращает detail::expression<detail::plus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701260"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 195 · function

```
boost::multiprecision::operator +(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 195–198

```
197 Возвращает detail::expression<detail::plus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701261"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 201 · function

```
boost::multiprecision::operator +(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 201–204

```
203 Возвращает detail::expression<detail::plus, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701262"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 211 · function

```
boost::multiprecision::operator +(const V & a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 211–214

```
213 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, V>(b.left(), b.right(), a)
```

<a id="sym-1701263"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 218 · function

```
boost::multiprecision::operator +(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 218–221

```
220 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, V>(a.left(), a.right(), b)
```

<a id="sym-1701264"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 224 · function

```
boost::multiprecision::operator +(const number<B,ET> & a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 224–227

```
226 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(b.left(), b.right(), a)
```

<a id="sym-1701265"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 233 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 233–237

```
235 Обновляет a операцией += с b
236 Возвращает std::move(a)
```

<a id="sym-1701266"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 242 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 242–245

```
244 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(b.left(), b.right(), a)
```

<a id="sym-1701267"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 249 · function

```
boost::multiprecision::operator +(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 249–252

```
251 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(a.left(), a.right(), b)
```

<a id="sym-1701268"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 258 · function

```
boost::multiprecision::operator +(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 258–262

```
260 Обновляет b операцией += с a
261 Возвращает std::move(b)
```

<a id="sym-1701269"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 267 · function

```
boost::multiprecision::operator +(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 267–270

```
269 Возвращает detail::expression<detail::multiply_add, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(a.left(), a.right(), b)
```

<a id="sym-1701270"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 278 · function

```
boost::multiprecision::operator -(const V & a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 278–281

```
280 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, V> >(detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, V>(b.left(), b.right(), a))
```

<a id="sym-1701271"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 285 · function

```
boost::multiprecision::operator -(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 285–288

```
287 Возвращает detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, V>(a.left(), a.right(), b)
```

<a id="sym-1701272"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 291 · function

```
boost::multiprecision::operator -(const number<B,ET> & a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 291–294

```
293 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> > >(detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(b.left(), b.right(), a))
```

<a id="sym-1701273"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 300 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 300–304

```
302 Обновляет a операцией -= с b
303 Возвращает std::move(a)
```

<a id="sym-1701274"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 309 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 309–312

```
311 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> > >(detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(b.left(), b.right(), a))
```

<a id="sym-1701275"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 316 · function

```
boost::multiprecision::operator -(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 316–319

```
318 Возвращает detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(a.left(), a.right(), b)
```

<a id="sym-1701276"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 323 · function

```
boost::multiprecision::operator -(const detail::expression<detail::multiply_immediates,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 323–326

```
325 Возвращает detail::expression<detail::multiply_subtract, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::left_type, typename detail::expression<detail::multiply_immediates, Arg1, Arg2, Arg3, Arg4>::right_type, number<B, ET> >(a.left(), a.right(), b)
```

<a id="sym-1701277"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 333 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::minus,number<B,ET>,Arg1> boost::multiprecision::operator +(const number<B,ET> & a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 333–336

```
335 Возвращает detail::expression<detail::minus, number<B, ET>, Arg1>(a, b.left_ref())
```

<a id="sym-1701278"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 342 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 342–346

```
344 Обновляет a операцией -= с b.left_ref()
345 Возвращает std::move(a)
```

<a id="sym-1701279"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 351 · function

```
boost::multiprecision::operator +(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 351–354

```
353 Возвращает detail::expression<detail::minus, number<B, ET>, Arg1>(a, b.left_ref())
```

<a id="sym-1701280"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 358 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::minus,number<B,ET>,Arg1> boost::multiprecision::operator +(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 358–361

```
360 Возвращает detail::expression<detail::minus, number<B, ET>, Arg1>(b, a.left_ref())
```

<a id="sym-1701281"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 367 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 367–371

```
369 Обновляет b операцией -= с a.left_ref()
370 Возвращает std::move(b)
```

<a id="sym-1701282"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 376 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 376–379

```
378 Возвращает detail::expression<detail::minus, number<B, ET>, Arg1>(b, a.left_ref())
```

<a id="sym-1701283"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 383 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::subtract_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator +(const number<B,et_on> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 383–386

```
385 Возвращает detail::expression<detail::subtract_immediates, number<B, et_on>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701284"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 390 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::subtract_immediates,number<B,et_on>,number<B,et_on>>::result_type boost::multiprecision::operator +(number<B,et_on> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 390–395

```
392 Объявляет — using default_ops::eval_subtract;
393 Вызывает eval_subtract(a.backend(), b.left_ref().backend())
394 Возвращает std::move(a)
```

<a id="sym-1701285"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 399 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::subtract_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B,et_on> & b)
```

AST · строки 399–402

```
401 Возвращает detail::expression<detail::subtract_immediates, number<B, et_on>, number<B, et_on> >(b, a.left_ref())
```

<a id="sym-1701286"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 406 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::subtract_immediates,number<B,et_on>,number<B,et_on>>::result_type boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 406–411

```
408 Объявляет — using default_ops::eval_subtract;
409 Вызывает eval_subtract(b.backend(), a.left_ref().backend())
410 Возвращает std::move(b)
```

<a id="sym-1701287"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 415 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,const V & b)
```

AST · строки 415–418

```
417 Возвращает detail::expression<detail::subtract_immediates, V, number<B, et_on> >(b, a.left_ref())
```

<a id="sym-1701288"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 421 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B2,ET> & b)
```

AST · строки 421–424

```
423 Возвращает detail::expression<detail::subtract_immediates, number<B2, ET>, number<B, et_on> >(b, a.left_ref())
```

<a id="sym-1701289"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 428 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,number<B2,ET> && b)
```

AST · строки 428–431

```
430 Возвращает detail::expression<detail::subtract_immediates, number<B2, ET>, number<B, et_on> >(b, a.left_ref())
```

<a id="sym-1701290"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 435 · function

```
boost::multiprecision::operator +(const number<B2,ET> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 435–438

```
437 Возвращает detail::expression<detail::subtract_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701291"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 442 · function

```
boost::multiprecision::operator +(number<B2,ET> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 442–445

```
444 Возвращает detail::expression<detail::subtract_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701292"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 449 · function

```
boost::multiprecision::operator +(const detail::expression<detail::negate,number<B,et_on>> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 449–452

```
451 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> > >(detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> >(a.left_ref(), b.left_ref()))
```

<a id="sym-1701293"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 458 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::subtract_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator -(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 458–461

```
460 Возвращает detail::expression<detail::subtract_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701294"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 465 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator -(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 465–470

```
467 Объявляет — using default_ops::eval_subtract;
468 Вызывает eval_subtract(a.backend(), b.backend())
469 Возвращает std::move(a)
```

<a id="sym-1701295"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 473 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator -(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 473–479

```
475 Объявляет — using default_ops::eval_subtract;
476 Вызывает eval_subtract(b.backend(), a.backend())
477 Вызывает b.backend().negate()
478 Возвращает std::move(b)
```

<a id="sym-1701296"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 482 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator -(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 482–487

```
484 Объявляет — using default_ops::eval_subtract;
485 Вызывает eval_subtract(a.backend(), b.backend())
486 Возвращает std::move(a)
```

<a id="sym-1701297"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 491 · function

```
boost::multiprecision::operator -(const number<B,et_on> & a,const V & b)
```

AST · строки 491–494

```
493 Возвращает detail::expression<detail::subtract_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701298"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 498 · function

```
boost::multiprecision::operator -(number<B,et_on> && a,const V & b)
```

AST · строки 498–503

```
500 Объявляет — using default_ops::eval_subtract;
501 Вызывает eval_subtract(a.backend(), number<B, et_on>::canonical_value(b))
502 Возвращает std::move(a)
```

<a id="sym-1701299"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 507 · function

```
boost::multiprecision::operator -(const V & a,const number<B,et_on> & b)
```

AST · строки 507–510

```
509 Возвращает detail::expression<detail::subtract_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701300"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 514 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_on>>::value,number<B,et_on>>::type boost::multiprecision::operator -(const V & a,number<B,et_on> && b)
```

AST · строки 514–520

```
516 Объявляет — using default_ops::eval_subtract;
517 Вызывает eval_subtract(b.backend(), number<B, et_on>::canonical_value(a))
518 Вызывает b.backend().negate()
519 Возвращает std::move(b)
```

<a id="sym-1701301"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 524 · function

```
boost::multiprecision::operator -(const number<B,ET> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 524–527

```
526 Возвращает detail::expression<detail::minus, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701302"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 533 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 533–537

```
535 Обновляет a операцией -= с b
536 Возвращает std::move(a)
```

<a id="sym-1701303"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 542 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 542–545

```
544 Возвращает detail::expression<detail::minus, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701304"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 549 · function

```
boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 549–552

```
551 Возвращает detail::expression<detail::minus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701305"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 558 · function

```
boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 558–563

```
560 Обновляет b операцией -= с a
561 Вызывает b.backend().negate()
562 Возвращает std::move(b)
```

<a id="sym-1701306"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 568 · function

```
boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 568–571

```
570 Возвращает detail::expression<detail::minus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701307"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 575 · function

```
boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 575–578

```
577 Возвращает detail::expression<detail::minus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701308"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 581 · function

```
boost::multiprecision::operator -(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 581–584

```
583 Возвращает detail::expression<detail::minus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701309"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 587 · function

```
boost::multiprecision::operator -(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 587–590

```
589 Возвращает detail::expression<detail::minus, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701310"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 596 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::plus,number<B,ET>,Arg1> boost::multiprecision::operator -(const number<B,ET> & a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 596–599

```
598 Возвращает detail::expression<detail::plus, number<B, ET>, Arg1>(a, b.left_ref())
```

<a id="sym-1701311"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 605 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 605–609

```
607 Обновляет a операцией += с b.left_ref()
608 Возвращает std::move(a)
```

<a id="sym-1701312"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 614 · function

```
boost::multiprecision::operator -(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 614–617

```
616 Возвращает detail::expression<detail::plus, number<B, ET>, Arg1>(a, b.left_ref())
```

<a id="sym-1701313"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 621 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<detail::plus,number<B,ET>,Arg1>> boost::multiprecision::operator -(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 621–625

```
623 Возвращает detail::expression<detail::negate, detail::expression<detail::plus, number<B, ET>, Arg1> >( detail::expression<detail::plus, number<B, ET>, Arg1>(b, a.left_ref()))
```

<a id="sym-1701314"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 631 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 631–636

```
633 Обновляет b операцией += с a.left_ref()
634 Вызывает b.backend().negate()
635 Возвращает std::move(b)
```

<a id="sym-1701315"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 641 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 641–644

```
643 Возвращает detail::expression<detail::negate, detail::expression<detail::plus, number<B, ET>, Arg1> >(detail::expression<detail::plus, number<B, ET>, Arg1>(b, a.left_ref()))
```

<a id="sym-1701316"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 648 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::add_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator -(const number<B,et_on> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 648–651

```
650 Возвращает detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701317"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 655 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::add_immediates,number<B,et_on>,number<B,et_on>>::result_type boost::multiprecision::operator -(number<B,et_on> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 655–660

```
657 Объявляет — using default_ops::eval_add;
658 Вызывает eval_add(a.backend(), b.left_ref().backend())
659 Возвращает std::move(a)
```

<a id="sym-1701318"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 664 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B,et_on> & b)
```

AST · строки 664–668

```
666 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> >(b, a.left_ref()))
```

<a id="sym-1701319"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 674 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 674–680

```
676 Объявляет — using default_ops::eval_add;
677 Вызывает eval_add(b.backend(), a.left_ref().backend())
678 Вызывает b.backend().negate()
679 Возвращает std::move(b)
```

<a id="sym-1701320"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 685 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 685–689

```
687 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::add_immediates, number<B, et_on>, number<B, et_on> >(b, a.left_ref()))
```

<a id="sym-1701321"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 693 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,const V & b)
```

AST · строки 693–696

```
695 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, V> >(detail::expression<detail::add_immediates, number<B, et_on>, V>(a.left_ref(), b))
```

<a id="sym-1701322"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 699 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B2,ET> & b)
```

AST · строки 699–702

```
701 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, number<B2, ET> > >(detail::expression<detail::add_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701323"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 706 · function

```
boost::multiprecision::operator -(const detail::expression<detail::negate,number<B,et_on>> & a,number<B2,ET> && b)
```

AST · строки 706–709

```
708 Возвращает detail::expression<detail::negate, detail::expression<detail::add_immediates, number<B, et_on>, number<B2, ET> > >(detail::expression<detail::add_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701324"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 713 · function

```
boost::multiprecision::operator -(const V & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 713–716

```
715 Возвращает detail::expression<detail::add_immediates, V, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701325"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 719 · function

```
boost::multiprecision::operator -(const number<B2,ET> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 719–722

```
721 Возвращает detail::expression<detail::add_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701326"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 726 · function

```
boost::multiprecision::operator -(number<B2,ET> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 726–729

```
728 Возвращает detail::expression<detail::add_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref())
```

<a id="sym-1701327"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 736 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::multiply_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator *(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 736–739

```
738 Возвращает detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701328"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 743 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator *(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 743–748

```
745 Объявляет — using default_ops::eval_multiply;
746 Вызывает eval_multiply(a.backend(), b.backend())
747 Возвращает std::move(a)
```

<a id="sym-1701329"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 751 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator *(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 751–756

```
753 Объявляет — using default_ops::eval_multiply;
754 Вызывает eval_multiply(b.backend(), a.backend())
755 Возвращает std::move(b)
```

<a id="sym-1701330"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 759 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator *(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 759–764

```
761 Объявляет — using default_ops::eval_multiply;
762 Вызывает eval_multiply(a.backend(), b.backend())
763 Возвращает std::move(a)
```

<a id="sym-1701331"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 768 · function

```
boost::multiprecision::operator *(const number<B,et_on> & a,const V & b)
```

AST · строки 768–771

```
770 Возвращает detail::expression<detail::multiply_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701332"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 775 · function

```
boost::multiprecision::operator *(number<B,et_on> && a,const V & b)
```

AST · строки 775–780

```
777 Объявляет — using default_ops::eval_multiply;
778 Вызывает eval_multiply(a.backend(), number<B, et_on>::canonical_value(b))
779 Возвращает std::move(a)
```

<a id="sym-1701333"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 784 · function

```
boost::multiprecision::operator *(const V & a,const number<B,et_on> & b)
```

AST · строки 784–787

```
786 Возвращает detail::expression<detail::multiply_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701334"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 791 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_on>>::value,number<B,et_on>>::type boost::multiprecision::operator *(const V & a,number<B,et_on> && b)
```

AST · строки 791–796

```
793 Объявляет — using default_ops::eval_multiply;
794 Вызывает eval_multiply(b.backend(), number<B, et_on>::canonical_value(a))
795 Возвращает std::move(b)
```

<a id="sym-1701335"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 800 · function

```
boost::multiprecision::operator *(const number<B,ET> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 800–803

```
802 Возвращает detail::expression<detail::multiplies, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701336"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 809 · function

```
boost::multiprecision::operator *(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 809–813

```
811 Обновляет a операцией *= с b
812 Возвращает std::move(a)
```

<a id="sym-1701337"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 818 · function

```
boost::multiprecision::operator *(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 818–821

```
820 Возвращает detail::expression<detail::multiplies, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701338"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 825 · function

```
boost::multiprecision::operator *(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 825–828

```
827 Возвращает detail::expression<detail::multiplies, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701339"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 834 · function

```
boost::multiprecision::operator *(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 834–838

```
836 Обновляет b операцией *= с a
837 Возвращает std::move(b)
```

<a id="sym-1701340"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 843 · function

```
boost::multiprecision::operator *(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 843–846

```
845 Возвращает detail::expression<detail::multiplies, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701341"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 850 · function

```
boost::multiprecision::operator *(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 850–853

```
852 Возвращает detail::expression<detail::multiplies, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701342"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 856 · function

```
boost::multiprecision::operator *(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 856–859

```
858 Возвращает detail::expression<detail::multiplies, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701343"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 862 · function

```
boost::multiprecision::operator *(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 862–865

```
864 Возвращает detail::expression<detail::multiplies, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701344"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 871 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<detail::multiplies,number<B,ET>,Arg1>> boost::multiprecision::operator *(const number<B,ET> & a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 871–875

```
873 Возвращает detail::expression<detail::negate, detail::expression<detail::multiplies, number<B, ET>, Arg1> >( detail::expression<detail::multiplies, number<B, ET>, Arg1>(a, b.left_ref()))
```

<a id="sym-1701345"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 879 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::negate,detail::expression<detail::multiplies,number<B,ET>,Arg1>>::result_type boost::multiprecision::operator *(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 879–883

```
881 Возвращает detail::expression<detail::negate, detail::expression<detail::multiplies, number<B, ET>, Arg1> >( detail::expression<detail::multiplies, number<B, ET>, Arg1>(a, b.left_ref()))
```

<a id="sym-1701346"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 887 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<detail::multiplies,number<B,ET>,Arg1>> boost::multiprecision::operator *(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 887–891

```
889 Возвращает detail::expression<detail::negate, detail::expression<detail::multiplies, number<B, ET>, Arg1> >( detail::expression<detail::multiplies, number<B, ET>, Arg1>(b, a.left_ref()))
```

<a id="sym-1701347"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 895 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::negate,detail::expression<detail::multiplies,number<B,ET>,Arg1>>::result_type boost::multiprecision::operator *(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 895–899

```
897 Возвращает detail::expression<detail::negate, detail::expression<detail::multiplies, number<B, ET>, Arg1> >( detail::expression<detail::multiplies, number<B, ET>, Arg1>(b, a.left_ref()))
```

<a id="sym-1701348"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 903 · function

```
boost::multiprecision::operator *(const number<B,et_on> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 903–907

```
905 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701349"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 913 · function

```
boost::multiprecision::operator *(number<B,et_on> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 913–918

```
915 Обновляет a операцией *= с b.left_ref()
916 Вызывает a.backend().negate()
917 Возвращает std::move(a)
```

<a id="sym-1701350"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 923 · function

```
boost::multiprecision::operator *(number<B,et_on> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 923–927

```
925 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701351"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 931 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B,et_on> & b)
```

AST · строки 931–935

```
933 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> >(b, a.left_ref()))
```

<a id="sym-1701352"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 941 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 941–946

```
943 Обновляет b операцией *= с a.left_ref()
944 Вызывает b.backend().negate()
945 Возвращает std::move(b)
```

<a id="sym-1701353"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 951 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 951–955

```
953 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B, et_on> >(b, a.left_ref()))
```

<a id="sym-1701354"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 959 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,const V & b)
```

AST · строки 959–963

```
961 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, V> >( detail::expression<detail::multiply_immediates, number<B, et_on>, V>(a.left_ref(), b))
```

<a id="sym-1701355"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 966 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B2,ET> & b)
```

AST · строки 966–970

```
968 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701356"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 974 · function

```
boost::multiprecision::operator *(const detail::expression<detail::negate,number<B,et_on>> & a,number<B2,ET> && b)
```

AST · строки 974–978

```
976 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701357"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 982 · function

```
boost::multiprecision::operator *(const V & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 982–986

```
984 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, V> >( detail::expression<detail::multiply_immediates, number<B, et_on>, V>(b.left_ref(), a))
```

<a id="sym-1701358"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 989 · function

```
boost::multiprecision::operator *(const number<B2,ET> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 989–993

```
991 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> >(b.left_ref(), a))
```

<a id="sym-1701359"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 997 · function

```
boost::multiprecision::operator *(number<B2,ET> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 997–1001

```
999 Возвращает detail::expression<detail::negate, detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::multiply_immediates, number<B, et_on>, number<B2, ET> >(b.left_ref(), a))
```

<a id="sym-1701360"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1008 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::divide_immediates,number<B,et_on>,number<B,et_on>> boost::multiprecision::operator /(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 1008–1011

```
1010 Возвращает detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701361"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1014 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator /(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 1014–1019

```
1016 Объявляет — using default_ops::eval_divide;
1017 Вызывает eval_divide(a.backend(), b.backend())
1018 Возвращает std::move(a)
```

<a id="sym-1701362"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1022 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator /(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 1022–1025

```
1024 Возвращает detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701363"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1028 · function

```
BOOST_MP_CXX14_CONSTEXPR number<B,et_on> boost::multiprecision::operator /(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 1028–1033

```
1030 Объявляет — using default_ops::eval_divide;
1031 Вызывает eval_divide(a.backend(), b.backend())
1032 Возвращает std::move(a)
```

<a id="sym-1701364"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1036 · function

```
boost::multiprecision::operator /(const number<B,et_on> & a,const V & b)
```

AST · строки 1036–1039

```
1038 Возвращает detail::expression<detail::divide_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701365"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1042 · function

```
boost::multiprecision::operator /(number<B,et_on> && a,const V & b)
```

AST · строки 1042–1047

```
1044 Объявляет — using default_ops::eval_divide;
1045 Вызывает eval_divide(a.backend(), number<B, et_on>::canonical_value(b))
1046 Возвращает std::move(a)
```

<a id="sym-1701366"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1050 · function

```
boost::multiprecision::operator /(const V & a,const number<B,et_on> & b)
```

AST · строки 1050–1053

```
1052 Возвращает detail::expression<detail::divide_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701367"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1056 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_on>>::value,number<B,et_on>>::type boost::multiprecision::operator /(const V & a,number<B,et_on> && b)
```

AST · строки 1056–1059

```
1058 Возвращает detail::expression<detail::divide_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701368"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1062 · function

```
boost::multiprecision::operator /(const number<B,ET> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1062–1065

```
1064 Возвращает detail::expression<detail::divides, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701369"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1070 · function

```
boost::multiprecision::operator /(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1070–1074

```
1072 Обновляет a операцией /= с b
1073 Возвращает std::move(a)
```

<a id="sym-1701370"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1079 · function

```
boost::multiprecision::operator /(number<B,ET> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1079–1082

```
1081 Возвращает detail::expression<detail::divides, number<B, ET>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701371"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1085 · function

```
boost::multiprecision::operator /(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 1085–1088

```
1087 Возвращает detail::expression<detail::divides, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701372"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1091 · function

```
boost::multiprecision::operator /(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 1091–1094

```
1093 Возвращает detail::expression<detail::divides, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, ET> >(a, b)
```

<a id="sym-1701373"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1097 · function

```
boost::multiprecision::operator /(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 1097–1100

```
1099 Возвращает detail::expression<detail::divides, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701374"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1103 · function

```
boost::multiprecision::operator /(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 1103–1106

```
1105 Возвращает detail::expression<detail::divides, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701375"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1109 · function

```
boost::multiprecision::operator /(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1109–1112

```
1111 Возвращает detail::expression<detail::divides, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701376"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1118 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<detail::divides,number<B,ET>,Arg1>> boost::multiprecision::operator /(const number<B,ET> & a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1118–1122

```
1120 Возвращает detail::expression<detail::negate, detail::expression<detail::divides, number<B, ET>, Arg1> >( detail::expression<detail::divides, number<B, ET>, Arg1>(a, b.left_ref()))
```

<a id="sym-1701377"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1127 · function

```
boost::multiprecision::operator /(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1127–1132

```
1129 Обновляет a операцией /= с b.left_ref()
1130 Вызывает a.backend().negate()
1131 Возвращает std::move(a)
```

<a id="sym-1701378"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1137 · function

```
boost::multiprecision::operator /(number<B,ET> && a,const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1137–1141

```
1139 Возвращает detail::expression<detail::negate, detail::expression<detail::divides, number<B, ET>, Arg1> >( detail::expression<detail::divides, number<B, ET>, Arg1>(a, b.left_ref()))
```

<a id="sym-1701379"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1144 · function

```
BOOST_MP_CXX14_CONSTEXPR detail::expression<detail::negate,detail::expression<detail::divides,Arg1,number<B,ET>>> boost::multiprecision::operator /(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,const number<B,ET> & b)
```

AST · строки 1144–1148

```
1146 Возвращает detail::expression<detail::negate, detail::expression<detail::divides, Arg1, number<B, ET> > >( detail::expression<detail::divides, Arg1, number<B, ET> >(a.left_ref(), b))
```

<a id="sym-1701380"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1151 · function

```
BOOST_MP_CXX14_CONSTEXPR typename detail::expression<detail::negate,detail::expression<detail::divides,Arg1,number<B,ET>>>::result_type boost::multiprecision::operator /(const detail::expression<detail::negate,Arg1,Arg2,Arg3,Arg4> & a,number<B,ET> && b)
```

AST · строки 1151–1155

```
1153 Возвращает detail::expression<detail::negate, detail::expression<detail::divides, Arg1, number<B, ET> > >( detail::expression<detail::divides, Arg1, number<B, ET> >(a.left_ref(), b))
```

<a id="sym-1701381"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1158 · function

```
boost::multiprecision::operator /(const number<B,et_on> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 1158–1162

```
1160 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701382"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1165 · function

```
boost::multiprecision::operator /(number<B,et_on> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 1165–1170

```
1167 Обновляет a операцией /= с b.left_ref()
1168 Вызывает a.backend().negate()
1169 Возвращает std::move(a)
```

<a id="sym-1701383"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1173 · function

```
boost::multiprecision::operator /(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B,et_on> & b)
```

AST · строки 1173–1177

```
1175 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> >(a.left_ref(), b))
```

<a id="sym-1701384"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1180 · function

```
boost::multiprecision::operator /(const detail::expression<detail::negate,number<B,et_on>> & a,number<B,et_on> && b)
```

AST · строки 1180–1184

```
1182 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> > >( detail::expression<detail::divide_immediates, number<B, et_on>, number<B, et_on> >(a.left_ref(), b))
```

<a id="sym-1701385"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1187 · function

```
boost::multiprecision::operator /(const detail::expression<detail::negate,number<B,et_on>> & a,const V & b)
```

AST · строки 1187–1191

```
1189 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, V> >( detail::expression<detail::divide_immediates, number<B, et_on>, V>(a.left_ref(), b))
```

<a id="sym-1701386"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1194 · function

```
boost::multiprecision::operator /(const detail::expression<detail::negate,number<B,et_on>> & a,const number<B2,ET> & b)
```

AST · строки 1194–1198

```
1196 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::divide_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701387"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1201 · function

```
boost::multiprecision::operator /(const detail::expression<detail::negate,number<B,et_on>> & a,number<B2,ET> && b)
```

AST · строки 1201–1205

```
1203 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B, et_on>, number<B2, ET> > >( detail::expression<detail::divide_immediates, number<B, et_on>, number<B2, ET> >(a.left_ref(), b))
```

<a id="sym-1701388"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1208 · function

```
boost::multiprecision::operator /(const V & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 1208–1212

```
1210 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, V, number<B, et_on> > >( detail::expression<detail::divide_immediates, V, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701389"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1215 · function

```
boost::multiprecision::operator /(const number<B2,ET> & a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 1215–1219

```
1217 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B2, ET>, number<B, et_on> > >( detail::expression<detail::divide_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701390"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1222 · function

```
boost::multiprecision::operator /(number<B2,ET> && a,const detail::expression<detail::negate,number<B,et_on>> & b)
```

AST · строки 1222–1226

```
1224 Возвращает detail::expression<detail::negate, detail::expression<detail::divide_immediates, number<B2, ET>, number<B, et_on> > >( detail::expression<detail::divide_immediates, number<B2, ET>, number<B, et_on> >(a, b.left_ref()))
```

<a id="sym-1701391"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1233 · function

```
boost::multiprecision::operator %(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 1233–1236

```
1235 Возвращает detail::expression<detail::modulus_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701392"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1240 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator %(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 1240–1245

```
1242 Объявляет — using default_ops::eval_modulus;
1243 Вызывает eval_modulus(a.backend(), b.backend())
1244 Возвращает std::move(a)
```

<a id="sym-1701393"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1249 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator %(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 1249–1252

```
1251 Возвращает detail::expression<detail::modulus_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701394"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1256 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator %(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 1256–1261

```
1258 Объявляет — using default_ops::eval_modulus;
1259 Вызывает eval_modulus(a.backend(), b.backend())
1260 Возвращает std::move(a)
```

<a id="sym-1701395"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1265 · function

```
boost::multiprecision::operator %(const number<B,et_on> & a,const V & b)
```

AST · строки 1265–1268

```
1267 Возвращает detail::expression<detail::modulus_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701396"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1272 · function

```
boost::multiprecision::operator %(number<B,et_on> && a,const V & b)
```

AST · строки 1272–1277

```
1274 Объявляет — using default_ops::eval_modulus;
1275 Вызывает eval_modulus(a.backend(), number<B, et_on>::canonical_value(b))
1276 Возвращает std::move(a)
```

<a id="sym-1701397"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1281 · function

```
boost::multiprecision::operator %(const V & a,const number<B,et_on> & b)
```

AST · строки 1281–1284

```
1283 Возвращает detail::expression<detail::modulus_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701398"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1288 · function

```
boost::multiprecision::operator %(const V & a,number<B,et_on> && b)
```

AST · строки 1288–1291

```
1290 Возвращает detail::expression<detail::modulus_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701399"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1295 · function

```
boost::multiprecision::operator %(const number<B,et_on> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1295–1298

```
1297 Возвращает detail::expression<detail::modulus, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701400"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1304 · function

```
boost::multiprecision::operator %(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1304–1308

```
1306 Обновляет a операцией %= с b
1307 Возвращает std::move(a)
```

<a id="sym-1701401"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1314 · function

```
boost::multiprecision::operator %(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1314–1317

```
1316 Возвращает detail::expression<detail::modulus, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701402"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1321 · function

```
boost::multiprecision::operator %(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,et_on> & b)
```

AST · строки 1321–1324

```
1323 Возвращает detail::expression<detail::modulus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701403"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1328 · function

```
boost::multiprecision::operator %(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1328–1331

```
1330 Возвращает detail::expression<detail::modulus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701404"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1335 · function

```
boost::multiprecision::operator %(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 1335–1338

```
1337 Возвращает detail::expression<detail::modulus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701405"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1342 · function

```
boost::multiprecision::operator %(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 1342–1345

```
1344 Возвращает detail::expression<detail::modulus, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701406"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1349 · function

```
boost::multiprecision::operator %(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1349–1352

```
1351 Возвращает detail::expression<detail::modulus, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701407"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1358 · function

```
boost::multiprecision::operator <<(const number<B,et_on> & a,const I & b)
```

AST · строки 1358–1361

```
1360 Возвращает detail::expression<detail::shift_left, number<B, et_on>, I>(a, b)
```

<a id="sym-1701408"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1364 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<I>::value && (number_category<B>::value==number_kind_integer),number<B,et_on>>::type boost::multiprecision::operator <<(number<B,et_on> && a,const I & b)
```

AST · строки 1364–1369

```
1366 Объявляет — using default_ops::eval_left_shift;
1367 Вызывает eval_left_shift(a.backend(), b)
1368 Возвращает std::move(a)
```

<a id="sym-1701409"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1373 · function

```
boost::multiprecision::operator <<(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const I & b)
```

AST · строки 1373–1376

```
1375 Возвращает detail::expression<detail::shift_left, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, I>(a, b)
```

<a id="sym-1701410"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1383 · function

```
boost::multiprecision::operator >>(const number<B,et_on> & a,const I & b)
```

AST · строки 1383–1386

```
1385 Возвращает detail::expression<detail::shift_right, number<B, et_on>, I>(a, b)
```

<a id="sym-1701411"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1390 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<I>::value && (number_category<B>::value==number_kind_integer),number<B,et_on>>::type boost::multiprecision::operator >>(number<B,et_on> && a,const I & b)
```

AST · строки 1390–1395

```
1392 Объявляет — using default_ops::eval_right_shift;
1393 Вызывает eval_right_shift(a.backend(), b)
1394 Возвращает std::move(a)
```

<a id="sym-1701412"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1399 · function

```
boost::multiprecision::operator >>(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const I & b)
```

AST · строки 1399–1402

```
1401 Возвращает detail::expression<detail::shift_right, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, I>(a, b)
```

<a id="sym-1701413"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1409 · function

```
boost::multiprecision::operator &(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 1409–1412

```
1411 Возвращает detail::expression<detail::bitwise_and_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701414"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1416 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator &(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 1416–1421

```
1418 Объявляет — using default_ops::eval_bitwise_and;
1419 Вызывает eval_bitwise_and(a.backend(), b.backend())
1420 Возвращает std::move(a)
```

<a id="sym-1701415"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1425 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator &(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 1425–1430

```
1427 Объявляет — using default_ops::eval_bitwise_and;
1428 Вызывает eval_bitwise_and(b.backend(), a.backend())
1429 Возвращает std::move(b)
```

<a id="sym-1701416"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1434 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator &(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 1434–1439

```
1436 Объявляет — using default_ops::eval_bitwise_and;
1437 Вызывает eval_bitwise_and(a.backend(), b.backend())
1438 Возвращает std::move(a)
```

<a id="sym-1701417"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1443 · function

```
boost::multiprecision::operator &(const number<B,et_on> & a,const V & b)
```

AST · строки 1443–1446

```
1445 Возвращает detail::expression<detail::bitwise_and_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701418"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1450 · function

```
boost::multiprecision::operator &(number<B,et_on> && a,const V & b)
```

AST · строки 1450–1455

```
1452 Объявляет — using default_ops::eval_bitwise_and;
1453 Вызывает eval_bitwise_and(a.backend(), number<B, et_on>::canonical_value(b))
1454 Возвращает std::move(a)
```

<a id="sym-1701419"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1459 · function

```
boost::multiprecision::operator &(const V & a,const number<B,et_on> & b)
```

AST · строки 1459–1462

```
1461 Возвращает detail::expression<detail::bitwise_and_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701420"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1466 · function

```
boost::multiprecision::operator &(const V & a,number<B,et_on> && b)
```

AST · строки 1466–1471

```
1468 Объявляет — using default_ops::eval_bitwise_and;
1469 Вызывает eval_bitwise_and(b.backend(), number<B, et_on>::canonical_value(a))
1470 Возвращает std::move(b)
```

<a id="sym-1701421"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1475 · function

```
boost::multiprecision::operator &(const number<B,et_on> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1475–1478

```
1477 Возвращает detail::expression<detail::bitwise_and, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701422"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1484 · function

```
boost::multiprecision::operator &(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1484–1488

```
1486 Обновляет a операцией &= с b
1487 Возвращает std::move(a)
```

<a id="sym-1701423"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1494 · function

```
boost::multiprecision::operator &(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1494–1497

```
1496 Возвращает detail::expression<detail::bitwise_and, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701424"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1501 · function

```
boost::multiprecision::operator &(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,et_on> & b)
```

AST · строки 1501–1504

```
1503 Возвращает detail::expression<detail::bitwise_and, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701425"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1510 · function

```
boost::multiprecision::operator &(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1510–1514

```
1512 Обновляет b операцией &= с a
1513 Возвращает std::move(b)
```

<a id="sym-1701426"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1520 · function

```
boost::multiprecision::operator &(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1520–1523

```
1522 Возвращает detail::expression<detail::bitwise_and, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701427"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1527 · function

```
boost::multiprecision::operator &(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 1527–1530

```
1529 Возвращает detail::expression<detail::bitwise_and, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701428"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1534 · function

```
boost::multiprecision::operator &(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 1534–1537

```
1536 Возвращает detail::expression<detail::bitwise_and, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701429"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1541 · function

```
boost::multiprecision::operator &(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1541–1544

```
1543 Возвращает detail::expression<detail::bitwise_and, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701430"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1551 · function

```
boost::multiprecision::operator |(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 1551–1554

```
1553 Возвращает detail::expression<detail::bitwise_or_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701431"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1558 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator |(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 1558–1563

```
1560 Объявляет — using default_ops::eval_bitwise_or;
1561 Вызывает eval_bitwise_or(a.backend(), b.backend())
1562 Возвращает std::move(a)
```

<a id="sym-1701432"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1567 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator |(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 1567–1572

```
1569 Объявляет — using default_ops::eval_bitwise_or;
1570 Вызывает eval_bitwise_or(b.backend(), a.backend())
1571 Возвращает std::move(b)
```

<a id="sym-1701433"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1576 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator |(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 1576–1581

```
1578 Объявляет — using default_ops::eval_bitwise_or;
1579 Вызывает eval_bitwise_or(a.backend(), b.backend())
1580 Возвращает std::move(a)
```

<a id="sym-1701434"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1585 · function

```
boost::multiprecision::operator |(const number<B,et_on> & a,const V & b)
```

AST · строки 1585–1588

```
1587 Возвращает detail::expression<detail::bitwise_or_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701435"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1592 · function

```
boost::multiprecision::operator |(number<B,et_on> && a,const V & b)
```

AST · строки 1592–1597

```
1594 Объявляет — using default_ops::eval_bitwise_or;
1595 Вызывает eval_bitwise_or(a.backend(), number<B, et_on>::canonical_value(b))
1596 Возвращает std::move(a)
```

<a id="sym-1701436"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1601 · function

```
boost::multiprecision::operator |(const V & a,const number<B,et_on> & b)
```

AST · строки 1601–1604

```
1603 Возвращает detail::expression<detail::bitwise_or_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701437"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1608 · function

```
boost::multiprecision::operator |(const V & a,number<B,et_on> && b)
```

AST · строки 1608–1613

```
1610 Объявляет — using default_ops::eval_bitwise_or;
1611 Вызывает eval_bitwise_or(b.backend(), number<B, et_on>::canonical_value(a))
1612 Возвращает std::move(b)
```

<a id="sym-1701438"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1617 · function

```
boost::multiprecision::operator |(const number<B,et_on> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1617–1620

```
1619 Возвращает detail::expression<detail::bitwise_or, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701439"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1626 · function

```
boost::multiprecision::operator |(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1626–1630

```
1628 Обновляет a операцией |= с b
1629 Возвращает std::move(a)
```

<a id="sym-1701440"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1636 · function

```
boost::multiprecision::operator |(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1636–1639

```
1638 Возвращает detail::expression<detail::bitwise_or, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701441"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1643 · function

```
boost::multiprecision::operator |(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,et_on> & b)
```

AST · строки 1643–1646

```
1645 Возвращает detail::expression<detail::bitwise_or, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701442"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1652 · function

```
boost::multiprecision::operator |(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1652–1656

```
1654 Обновляет b операцией |= с a
1655 Возвращает std::move(b)
```

<a id="sym-1701443"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1662 · function

```
boost::multiprecision::operator |(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1662–1665

```
1664 Возвращает detail::expression<detail::bitwise_or, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701444"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1669 · function

```
boost::multiprecision::operator |(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 1669–1672

```
1671 Возвращает detail::expression<detail::bitwise_or, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701445"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1676 · function

```
boost::multiprecision::operator |(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 1676–1679

```
1678 Возвращает detail::expression<detail::bitwise_or, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701446"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1683 · function

```
boost::multiprecision::operator |(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1683–1686

```
1685 Возвращает detail::expression<detail::bitwise_or, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701447"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1693 · function

```
boost::multiprecision::operator ^(const number<B,et_on> & a,const number<B,et_on> & b)
```

AST · строки 1693–1696

```
1695 Возвращает detail::expression<detail::bitwise_xor_immediates, number<B, et_on>, number<B, et_on> >(a, b)
```

<a id="sym-1701448"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1700 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator ^(number<B,et_on> && a,const number<B,et_on> & b)
```

AST · строки 1700–1705

```
1702 Объявляет — using default_ops::eval_bitwise_xor;
1703 Вызывает eval_bitwise_xor(a.backend(), b.backend())
1704 Возвращает std::move(a)
```

<a id="sym-1701449"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1709 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator ^(const number<B,et_on> & a,number<B,et_on> && b)
```

AST · строки 1709–1714

```
1711 Объявляет — using default_ops::eval_bitwise_xor;
1712 Вызывает eval_bitwise_xor(b.backend(), a.backend())
1713 Возвращает std::move(b)
```

<a id="sym-1701450"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1718 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_on>>::type boost::multiprecision::operator ^(number<B,et_on> && a,number<B,et_on> && b)
```

AST · строки 1718–1723

```
1720 Объявляет — using default_ops::eval_bitwise_xor;
1721 Вызывает eval_bitwise_xor(a.backend(), b.backend())
1722 Возвращает std::move(a)
```

<a id="sym-1701451"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1727 · function

```
boost::multiprecision::operator ^(const number<B,et_on> & a,const V & b)
```

AST · строки 1727–1730

```
1729 Возвращает detail::expression<detail::bitwise_xor_immediates, number<B, et_on>, V>(a, b)
```

<a id="sym-1701452"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1734 · function

```
boost::multiprecision::operator ^(number<B,et_on> && a,const V & b)
```

AST · строки 1734–1739

```
1736 Объявляет — using default_ops::eval_bitwise_xor;
1737 Вызывает eval_bitwise_xor(a.backend(), number<B, et_on>::canonical_value(b))
1738 Возвращает std::move(a)
```

<a id="sym-1701453"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1743 · function

```
boost::multiprecision::operator ^(const V & a,const number<B,et_on> & b)
```

AST · строки 1743–1746

```
1745 Возвращает detail::expression<detail::bitwise_xor_immediates, V, number<B, et_on> >(a, b)
```

<a id="sym-1701454"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1750 · function

```
boost::multiprecision::operator ^(const V & a,number<B,et_on> && b)
```

AST · строки 1750–1755

```
1752 Объявляет — using default_ops::eval_bitwise_xor;
1753 Вызывает eval_bitwise_xor(b.backend(), number<B, et_on>::canonical_value(a))
1754 Возвращает std::move(b)
```

<a id="sym-1701455"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1759 · function

```
boost::multiprecision::operator ^(const number<B,et_on> & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1759–1762

```
1761 Возвращает detail::expression<detail::bitwise_xor, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701456"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1768 · function

```
boost::multiprecision::operator ^(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1768–1772

```
1770 Обновляет a операцией ^= с b
1771 Возвращает std::move(a)
```

<a id="sym-1701457"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1778 · function

```
boost::multiprecision::operator ^(number<B,et_on> && a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1778–1781

```
1780 Возвращает detail::expression<detail::bitwise_xor, number<B, et_on>, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701458"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1785 · function

```
boost::multiprecision::operator ^(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const number<B,et_on> & b)
```

AST · строки 1785–1788

```
1787 Возвращает detail::expression<detail::bitwise_xor, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701459"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1794 · function

```
boost::multiprecision::operator ^(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1794–1798

```
1796 Обновляет b операцией ^= с a
1797 Возвращает std::move(b)
```

<a id="sym-1701460"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1804 · function

```
boost::multiprecision::operator ^(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,number<B,et_on> && b)
```

AST · строки 1804–1807

```
1806 Возвращает detail::expression<detail::bitwise_xor, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, number<B, et_on> >(a, b)
```

<a id="sym-1701461"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1811 · function

```
boost::multiprecision::operator ^(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const detail::expression<tag2,Arg1b,Arg2b,Arg3b,Arg4b> & b)
```

AST · строки 1811–1814

```
1813 Возвращает detail::expression<detail::bitwise_xor, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, detail::expression<tag2, Arg1b, Arg2b, Arg3b, Arg4b> >(a, b)
```

<a id="sym-1701462"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1818 · function

```
boost::multiprecision::operator ^(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & a,const V & b)
```

AST · строки 1818–1821

```
1820 Возвращает detail::expression<detail::bitwise_xor, detail::expression<tag, Arg1, Arg2, Arg3, Arg4>, V>(a, b)
```

<a id="sym-1701463"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/et_ops.hpp, строка 1824 · function

```
boost::multiprecision::operator ^(const V & a,const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & b)
```

AST · строки 1824–1827

```
1826 Возвращает detail::expression<detail::bitwise_xor, V, detail::expression<tag, Arg1, Arg2, Arg3, Arg4> >(a, b)
```

<a id="sym-1701464"></a>

## boost::multiprecision::float128_procs::ldexpq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 29 · prototype

```
__float128 boost::multiprecision::float128_procs::ldexpq(__float128,int)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-1702.md#sym-1701471)

<a id="sym-1701465"></a>

## boost::multiprecision::float128_procs::frexpq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 30 · prototype

```
__float128 boost::multiprecision::float128_procs::frexpq(__float128,int *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1702.md#sym-1701472)

<a id="sym-1701466"></a>

## boost::multiprecision::float128_procs::floorq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 31 · prototype

```
__float128 boost::multiprecision::float128_procs::floorq(__float128)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-1702.md#sym-1701473)

<a id="sym-1701467"></a>

## boost::multiprecision::float128_procs::nextafterq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 32 · prototype

```
__float128 boost::multiprecision::float128_procs::nextafterq(__float128,__float128)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 46](symbols-1702.md#sym-1701474) · [строка 65](symbols-1702.md#sym-1701475)

<a id="sym-1701468"></a>

## boost::multiprecision::float128_procs::isinfq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 33 · prototype

```
int boost::multiprecision::float128_procs::isinfq(__float128)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701469"></a>

## boost::multiprecision::float128_procs::isnanq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 34 · prototype

```
int boost::multiprecision::float128_procs::isnanq(__float128)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701470"></a>

## boost::multiprecision::float128_procs::strtoflt128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 35 · prototype

```
__float128 boost::multiprecision::float128_procs::strtoflt128(const char *,char **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701471"></a>

## boost::multiprecision::float128_procs::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 43 · function

```
__float128 boost::multiprecision::float128_procs::ldexp(__float128 f,int i)
```

Возвращает результат ldexpq с аргументами f, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ldexpq(f, i)
```

<a id="sym-1701472"></a>

## boost::multiprecision::float128_procs::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 44 · function

```
__float128 boost::multiprecision::float128_procs::frexp(__float128 f,int * p)
```

Возвращает результат frexpq с аргументами f, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает frexpq(f, p)
```

<a id="sym-1701473"></a>

## boost::multiprecision::float128_procs::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 45 · function

```
__float128 boost::multiprecision::float128_procs::floor(__float128 f)
```

Возвращает результат floorq с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает floorq(f)
```

<a id="sym-1701474"></a>

## boost::multiprecision::float128_procs::nextafter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 46 · function

```
__float128 boost::multiprecision::float128_procs::nextafter(__float128 a,__float128 b)
```

Возвращает результат nextafterq с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает nextafterq(a, b)
```

<a id="sym-1701475"></a>

## boost::math::float_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float128_functions.hpp, строка 63 · function

```
__float128 boost::math::float_next(const __float128 & f)
```

Возвращает результат boost::multiprecision::float128_procs::nextafterq с аргументами f, 2 * f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает boost::multiprecision::float128_procs::nextafterq(f, 2 * f)
```

<a id="sym-1701476"></a>

## boost::multiprecision::detail::round_string_up_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float_string_cvt.hpp, строка 23 · function

```
void boost::multiprecision::detail::round_string_up_at(std::string & s,std::ptrdiff_t pos,I & expon)
```

AST · строки 23–45

```
28 Если (pos < 0)
30   Вызывает s.insert(static_cast<std::string::size_type>(0), 1, '1')
31   Вызывает s.erase(s.size() - 1)
32   Операция — ++expon
34 Иначе
34   Если (s[static_cast<std::size_t>(pos)] == '9')
36     Записывает в s[static_cast<std::size_t>(pos)] значение '0'
37     Вызывает round_string_up_at(s, pos - 1, expon)
39   Иначе
41     Если ((pos == 0) && (s[static_cast<std::size_t>(pos)] == '0') && (s.size() == 1))
42       Операция — ++expon
43     Операция — ++s[static_cast<std::size_t>(pos)]
```

<a id="sym-1701477"></a>

## boost::multiprecision::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float_string_cvt.hpp, строка 48 · function

```
std::string boost::multiprecision::detail::convert_to_string(Backend b,std::streamsize digits,std::ios_base::fmtflags f)
```

AST · строки 48–200

```
50 Объявляет — using default_ops::eval_convert_to;
51 Объявляет — using default_ops::eval_divide;
52 Объявляет — using default_ops::eval_floor;
53 Объявляет — using default_ops::eval_fpclassify;
54 Объявляет — using default_ops::eval_log10;
55 Объявляет — using default_ops::eval_multiply;
56 Объявляет — using default_ops::eval_pow;
57 Объявляет — using default_ops::eval_subtract;
59 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
60 Операция — using exponent_type = typename Backend::exponent_type ;
62 Объявляет — std::string result;
63 Объявляет — bool iszero = false;
64 Объявляет — bool isneg = false;
65 Объявляет — exponent_type expon = 0;
66 Объявляет — std::streamsize org_digits = digits;
67 Вызывает BOOST_MP_ASSERT(digits > 0)
69 Объявляет — int fpt = eval_fpclassify(b);
71 Если (fpt == static_cast<int>(FP_ZERO))
73   Записывает в result значение "0"
74   Записывает в iszero значение true
76 Иначе
76   Если (fpt == static_cast<int>(FP_INFINITE))
78     Если (b.compare(ui_type(0)) < 0)
79       Возвращает "-inf"
80     Иначе
81       Возвращает ((f & std::ios_base::showpos) == std::ios_base::showpos) ? "+inf" : "inf"
83   Иначе
83     Если (fpt == static_cast<int>(FP_NAN))
85       Возвращает "nan"
87     Иначе
92       Записывает в isneg значение b.compare(ui_type(0)) < 0
93       Если (isneg)
94         Вызывает b.negate()
95       Объявляет — Backend t;
96       Объявляет — Backend ten;
97       Записывает в ten значение ui_type(10)
99       Вызывает eval_log10(t, b)
100       Вызывает eval_floor(t, t)
101       Вызывает eval_convert_to(&expon, t)
102       Если (-expon > std::numeric_limits<number<Backend> >::max_exponent10 - 3)
104         Объявляет — int e = -expon / 2;
105         Объявляет — Backend t2;
106         Вызывает eval_pow(t2, ten, e)
107         Вызывает eval_multiply(t, t2, b)
108         Вызывает eval_multiply(t, t2)
109         Если (expon & 1)
110           Вызывает eval_multiply(t, ten)
112       Иначе
114         Вызывает eval_pow(t, ten, -expon)
115         Вызывает eval_multiply(t, b)
120       Если (t.compare(ui_type(1)) < 0)
122         Вызывает eval_multiply(t, ui_type(10))
123         Операция — --expon
125       Иначе
125         Если (t.compare(ui_type(10)) >= 0)
127           Вызывает eval_divide(t, ui_type(10))
128           Операция — ++expon
130       Объявляет — Backend digit;
131       Объявляет — ui_type cdigit;
135       Если (((f & std::ios_base::fixed) == std::ios_base::fixed) && (expon != -1))
136         Обновляет digits операцией += с expon + 1
137       Если ((f & std::ios_base::scientific) == std::ios_base::scientific)
138         Операция — ++digits
142       Цикл — for (unsigned i = 0; i < digits; ++i)
144         Вызывает eval_floor(digit, t)
145         Вызывает eval_convert_to(&cdigit, digit)
146         Обновляет result операцией += с static_cast<char>('0' + cdigit)
147         Вызывает eval_subtract(t, digit)
148         Вызывает eval_multiply(t, ten)
153       Если (digits >= 0)
155         Вызывает eval_floor(digit, t)
156         Вызывает eval_convert_to(&cdigit, digit)
157         Вызывает eval_subtract(t, digit)
158         Если ((cdigit == 5) && (t.compare(ui_type(0)) == 0))
161           Если ((*result.rbegin() - '0') & 1)
163             Вызывает round_string_up_at(result, static_cast<std::ptrdiff_t>(result.size() - 1u), expon)
166         Иначе
166           Если (cdigit >= 5)
168             Вызывает round_string_up_at(result, static_cast<std::ptrdiff_t>(result.size() - 1u), expon)
171       Вызывает eval_floor(t, b)
172       Если ((t.compare(b) == 0) && (static_cast<std::size_t>(expon + 1) < result.size()))
176         Вызывает round_string_up_at(result, expon + 1, expon)
177         Вызывает result.erase(static_cast<std::string::size_type>(expon + 1))
180 Цикл с условием — while ((static_cast<std::streamsize>(result.size()) > digits) && (result.size() != 0U))
183   Если (result.size() > 1)
184     Вызывает result.erase(result.size() - 1)
185   Иначе
187     Если (expon > 0)
188       Операция — --expon
189     Иначе
190       Операция — ++expon
191     Операция — ++digits
194 Вызывает BOOST_MP_ASSERT(org_digits >= 0)
195 Если (isneg)
196   Вызывает result.insert(static_cast<std::string::size_type>(0), 1, '-')
197 Вызывает format_float_string(result, expon, org_digits, f, iszero)
199 Возвращает result
```

<a id="sym-1701478"></a>

## boost::multiprecision::detail::convert_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/float_string_cvt.hpp, строка 203 · function

```
void boost::multiprecision::detail::convert_from_string(Backend & b,const char * p)
```

AST · строки 203–329

```
205 Объявляет — using default_ops::eval_add;
206 Объявляет — using default_ops::eval_divide;
207 Объявляет — using default_ops::eval_multiply;
208 Объявляет — using default_ops::eval_pow;
210 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
211 Записывает в b значение ui_type(0)
212 Если (!p || (*p == 0))
213   Завершает вызов без значения
215 Объявляет — bool is_neg = false;
216 Объявляет — bool is_neg_expon = false;
217 Объявляет — constexpr ui_type ten = ui_type(10);
218 Объявляет — typename Backend::exponent_type expon = 0;
219 Объявляет — int digits_seen = 0;
221 Операция — using limits = std::numeric_limits<number<Backend, et_off>>;
223 Объявляет — constexpr int max_digits = limits::is_specialized ? limits::max_digits10 + 1 : INT_MAX;
225 Если (*p == '+')
226   Операция — ++p
227 Иначе
227   Если (*p == '-')
229     Записывает в is_neg значение true
230     Операция — ++p
232 Если ((std::strcmp(p, "nan") == 0) || (std::strcmp(p, "NaN") == 0) || (std::strcmp(p, "NAN") == 0))
234   Вызывает eval_divide(b, ui_type(0))
235   Если (is_neg)
236     Вызывает b.negate()
237   Завершает вызов без значения
239 Если ((std::strcmp(p, "inf") == 0) || (std::strcmp(p, "Inf") == 0) || (std::strcmp(p, "INF") == 0))
241   Записывает в b значение ui_type(1)
242   Вызывает eval_divide(b, ui_type(0))
243   Если (is_neg)
244     Вызывает b.negate()
245   Завершает вызов без значения
250 Цикл с условием — while (std::isdigit(*p))
252   Вызывает eval_multiply(b, ten)
253   Вызывает eval_add(b, ui_type(*p - '0'))
254   Операция — ++p
255   Операция — ++digits_seen
257 Если (*p == '.')
263   Операция — ++p
264   Цикл с условием — while (std::isdigit(*p))
266     Вызывает eval_multiply(b, ten)
267     Вызывает eval_add(b, ui_type(*p - '0'))
268     Операция — ++p
269     Операция — --expon
270     Если (++digits_seen > max_digits)
271       Выходит из ближайшего цикла или switch — break;
273   Цикл с условием — while (std::isdigit(*p))
274     Операция — ++p
279 Если ((*p == 'e') || (*p == 'E'))
281   Операция — ++p
282   Если (*p == '+')
283     Операция — ++p
284   Иначе
284     Если (*p == '-')
286       Записывает в is_neg_expon значение true
287       Операция — ++p
289   Объявляет — typename Backend::exponent_type e2 = 0;
290   Цикл с условием — while (std::isdigit(*p))
292     Обновляет e2 операцией *= с 10
293     Обновляет e2 операцией += с (*p - '0')
294     Операция — ++p
296   Если (is_neg_expon)
297     Записывает в e2 значение -e2
298   Обновляет expon операцией += с e2
300 Если (expon)
306   Объявляет — Backend t;
307   Записывает в t значение ten
308   Если (expon > limits::min_exponent10 + 2)
310     Вызывает eval_pow(t, t, expon)
311     Вызывает eval_multiply(b, t)
313   Иначе
315     Вызывает eval_pow(t, t, expon + digits_seen + 1)
316     Вызывает eval_multiply(b, t)
317     Записывает в t значение ten
318     Вызывает eval_pow(t, t, -digits_seen - 1)
319     Вызывает eval_multiply(b, t)
322 Если (is_neg)
323   Вызывает b.negate()
324 Если (*p)
327   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unexpected characters in string being interpreted as a float128."))
```

<a id="sym-1701479"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 32 · function

```
bool isnan boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

AST · строки 32–37

```
34 Операция — BOOST_MP_FLOAT128_USING
35 Объявляет — using std::isnan;
36 Возвращает static_cast<bool>((isnan)(x))
```

<a id="sym-1701480"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 44 · function

```
bool isnan boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

Результат определяет оператор != для левого операнда x и правого операнда x.

AST · строки 44–47

```
46 Возвращает x != x
```

<a id="sym-1701481"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 54 · function

```
bool isinf boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

AST · строки 54–59

```
56 Операция — BOOST_MP_FLOAT128_USING
57 Объявляет — using std::isinf;
58 Возвращает static_cast<bool>((isinf)(x))
```

<a id="sym-1701482"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 66 · function

```
bool isinf boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

AST · строки 66–69

```
68 Возвращает x == std::numeric_limits<T>::infinity() || x == -std::numeric_limits<T>::infinity()
```

<a id="sym-1701483"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 72 · function

```
int fpclassify boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

AST · строки 72–76

```
74 Объявляет — using std::fpclassify;
75 Возвращает fpclassify(x)
```

<a id="sym-1701484"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/fpclassify.hpp, строка 79 · function

```
int fpclassify boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T x)
```

AST · строки 79–90

```
81 Операция — BOOST_MP_FLOAT128_USING
82 Объявляет — using std::isnan;
83 Объявляет — using std::isinf;
84 Объявляет — using std::abs;
86 Возвращает (isnan)(x) ? FP_NAN : (isinf)(x) ? FP_INFINITE : abs(x) == T(0) ? FP_ZERO : abs(x) > 0 && abs(x) < (std::numeric_limits<T>::min)() ? FP_SUBNORMAL : FP_NORMAL
```

<a id="sym-1701485"></a>

## calc_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 10 · function

```
void calc_log2(T & num,unsigned digits)
```

AST · строки 10–78

```
12 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
13 Операция — using si_type = typename std::tuple_element<0, typename T::signed_types>::type ;
18 Объявляет — static const char* string_val = "0." "6931471805599453094172321214581765680755001343602552541206800094933936219696947156058633269964186875" "4200148102057068573368552023575813055703267075163507596193072757082837143519030703862389167347112335" "0115364497955239120475172681574932065155524734139525882950453007095326366642654104239157814952043740" "4303855008019441706416715186447128399681717845469570262716310645461502572074024816377733896385506952" "6066834113727387372292895649354702576265209885969320196505855476470330679365443254763274495125040606" "9438147104689946506220167720424524529612687946546193165174681392672504103802546259656869144192871608" "2938031727143677826548775664850856740776484514644399404614226031930967354025744460703080960850474866" "3852313818167675143866747664789088143714198549423151997354880375165861275352916610007105355824987941" "4729509293113897155998205654392871700072180857610252368892132449713893203784393530887748259701715591" "0708823683627589842589185353024363421436706118923678919237231467232172053401649256872747782344535347" "6481149418642386776774406069562657379600867076257199184734022651462837904883062033061144630073719489";
33 Если (digits < 3640)
35   Записывает в num значение string_val
36   Завершает вызов без значения
50 Записывает в num значение static_cast<ui_type>(1180509120uL)
51 Объявляет — T denom, next_term, temp;
52 Записывает в denom значение static_cast<ui_type>(1277337600uL)
53 Записывает в next_term значение static_cast<ui_type>(120uL)
54 Объявляет — si_type sign = -1;
56 Объявляет — ui_type limit = digits / 3 + 1;
58 Цикл — for (ui_type n = 6; n < limit; ++n)
60   Записывает в temp значение static_cast<ui_type>(2)
61   Вызывает eval_multiply(temp, ui_type(2 * n))
62   Вызывает eval_multiply(temp, ui_type(2 * n + 1))
63   Вызывает eval_multiply(num, temp)
64   Вызывает eval_multiply(denom, temp)
65   Записывает в sign значение -sign
66   Вызывает eval_multiply(next_term, n)
67   Вызывает eval_multiply(temp, next_term, next_term)
68   Если (sign < 0)
69     Вызывает temp.negate()
70   Вызывает eval_add(num, temp)
72 Вызывает eval_multiply(denom, ui_type(4))
73 Вызывает eval_multiply(num, ui_type(3))
74 Вызывает INSTRUMENT_BACKEND(denom)
75 Вызывает INSTRUMENT_BACKEND(num)
76 Вызывает eval_divide(num, denom)
77 Вызывает INSTRUMENT_BACKEND(num)
```

<a id="sym-1701486"></a>

## calc_e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 81 · function

```
void calc_e(T & result,unsigned digits)
```

AST · строки 81–127

```
83 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
87 Объявляет — const char* string_val = "2." "7182818284590452353602874713526624977572470936999595749669676277240766303535475945713821785251664274" "2746639193200305992181741359662904357290033429526059563073813232862794349076323382988075319525101901" "1573834187930702154089149934884167509244761460668082264800168477411853742345442437107539077744992069" "5517027618386062613313845830007520449338265602976067371132007093287091274437470472306969772093101416" "9283681902551510865746377211125238978442505695369677078544996996794686445490598793163688923009879312" "7736178215424999229576351482208269895193668033182528869398496465105820939239829488793320362509443117" "3012381970684161403970198376793206832823764648042953118023287825098194558153017567173613320698112509" "9618188159304169035159888851934580727386673858942287922849989208680582574927961048419844436346324496" "8487560233624827041978623209002160990235304369941849146314093431738143640546253152096183690888707016" "7683964243781405927145635490613031072085103837505101157477041718986106873969655212671546889570350354" "0212340784981933432106817012100562788023519303322474501585390473041995777709350366041699732972508869";
102 Если (digits < 3640)
104   Записывает в result значение string_val
105   Завершает вызов без значения
108 Объявляет — T lim;
109 Записывает в lim значение ui_type(1)
110 Вызывает eval_ldexp(lim, lim, digits)
115 Записывает в result значение ui_type(2)
116 Объявляет — T denom;
117 Записывает в denom значение ui_type(1)
118 Объявляет — ui_type i = 2;
119 Тело цикла — do
121   Вызывает eval_multiply(denom, i)
122   Вызывает eval_multiply(result, i)
123   Вызывает eval_add(result, ui_type(1))
124   Операция — ++i
119 Условие продолжения — (denom.compare(lim) <= 0)
126 Вызывает eval_divide(result, denom)
```

<a id="sym-1701487"></a>

## calc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 130 · function

```
void calc_pi(T & result,unsigned digits)
```

AST · строки 130–217

```
132 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
133 Операция — using real_type = typename std::tuple_element<0, typename T::float_types>::type ;
137 Объявляет — const char* string_val = "3." "1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679" "8214808651328230664709384460955058223172535940812848111745028410270193852110555964462294895493038196" "4428810975665933446128475648233786783165271201909145648566923460348610454326648213393607260249141273" "7245870066063155881748815209209628292540917153643678925903600113305305488204665213841469519415116094" "3305727036575959195309218611738193261179310511854807446237996274956735188575272489122793818301194912" "9833673362440656643086021394946395224737190702179860943702770539217176293176752384674818467669405132" "0005681271452635608277857713427577896091736371787214684409012249534301465495853710507922796892589235" "4201995611212902196086403441815981362977477130996051870721134999999837297804995105973173281609631859" "5024459455346908302642522308253344685035261931188171010003137838752886587533208381420617177669147303" "5982534904287554687311595628638823537875937519577818577805321712268066130019278766111959092164201989" "3809525720106548586327886593615338182796823030195203530185296899577362259941389124972177528347913152";
152 Если (digits < 3640)
154   Записывает в result значение string_val
155   Завершает вызов без значения
158 Объявляет — T a;
159 Записывает в a значение ui_type(1)
160 Объявляет — T b;
161 Объявляет — T A(a);
162 Объявляет — T B;
163 Записывает в B значение real_type(0.5f)
164 Объявляет — T D;
165 Записывает в D значение real_type(0.25f)
167 Объявляет — T lim;
168 Записывает в lim значение ui_type(1)
169 Вызывает eval_ldexp(lim, lim, -static_cast<int>(digits))
190 Объявляет — unsigned k = 1;
192 Тело цикла — do
194   Вызывает eval_add(result, A, B)
195   Вызывает eval_ldexp(result, result, -2)
196   Вызывает eval_sqrt(b, B)
197   Вызывает eval_add(a, b)
198   Вызывает eval_ldexp(a, a, -1)
199   Вызывает eval_multiply(A, a, a)
200   Вызывает eval_subtract(B, A, result)
201   Вызывает eval_ldexp(B, B, 1)
202   Вызывает eval_subtract(result, A, B)
203   Объявляет — bool neg = eval_get_sign(result) < 0;
204   Если (neg)
205     Вызывает result.negate()
206   Если (result.compare(lim) <= 0)
207     Выходит из ближайшего цикла или switch — break;
208   Если (neg)
209     Вызывает result.negate()
210   Вызывает eval_ldexp(result, result, static_cast<int>(k - 1u))
211   Вызывает eval_subtract(D, result)
212   Операция — ++k
213   Вызывает eval_ldexp(lim, lim, 1)
192 Условие продолжения — (true)
216 Вызывает eval_divide(result, B, D)
```

<a id="sym-1701488"></a>

## get_constant_ln2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 220 · function

```
const T & get_constant_ln2()
```

Границы Ctags с фрагментами · строки 220–232

```
222 Объявляет — static BOOST_MP_THREAD_LOCAL T result;
223 Объявляет — static BOOST_MP_THREAD_LOCAL long digits = 0;
224 Если ((digits != boost::multiprecision::detail::digits2<number<T> >::value()))
226   Вызывает boost::multiprecision::detail::maybe_promote_precision(&result)
227   Вызывает calc_log2(result, boost::multiprecision::detail::digits2<number<T, et_on> >::value())
228   Записывает в digits значение boost::multiprecision::detail::digits2<number<T> >::value()
231 Возвращает result
```

<a id="sym-1701489"></a>

## get_constant_e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 235 · function

```
const T & get_constant_e()
```

Границы Ctags с фрагментами · строки 235–247

```
237 Объявляет — static BOOST_MP_THREAD_LOCAL T result;
238 Объявляет — static BOOST_MP_THREAD_LOCAL long digits = 0;
239 Если ((digits != boost::multiprecision::detail::digits2<number<T> >::value()))
241   Вызывает boost::multiprecision::detail::maybe_promote_precision(&result)
242   Вызывает calc_e(result, boost::multiprecision::detail::digits2<number<T, et_on> >::value())
243   Записывает в digits значение boost::multiprecision::detail::digits2<number<T> >::value()
246 Возвращает result
```

<a id="sym-1701490"></a>

## get_constant_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 250 · function

```
const T & get_constant_pi()
```

Границы Ctags с фрагментами · строки 250–262

```
252 Объявляет — static BOOST_MP_THREAD_LOCAL T result;
253 Объявляет — static BOOST_MP_THREAD_LOCAL long digits = 0;
254 Если ((digits != boost::multiprecision::detail::digits2<number<T> >::value()))
256   Вызывает boost::multiprecision::detail::maybe_promote_precision(&result)
257   Вызывает calc_pi(result, boost::multiprecision::detail::digits2<number<T, et_on> >::value())
258   Записывает в digits значение boost::multiprecision::detail::digits2<number<T> >::value()
261 Возвращает result
```

<a id="sym-1701491"></a>

## get_constant_one_over_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/constants.hpp, строка 268 · function

```
const T & get_constant_one_over_epsilon()
```

Границы Ctags с фрагментами · строки 268–285

```
270 Объявляет — static BOOST_MP_THREAD_LOCAL T result;
271 Объявляет — static BOOST_MP_THREAD_LOCAL long digits = 0;
272 Если ((digits != boost::multiprecision::detail::digits2<number<T> >::value()))
274   Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
275   Вызывает boost::multiprecision::detail::maybe_promote_precision(&result)
276   Записывает в result значение static_cast<ui_type>(1u)
277   Фрагмент с неоднозначным синтаксисом — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T> >::is_specialized)
278   Вызывает eval_divide(result, std::numeric_limits<number<T> >::epsilon().backend())
279   Объявляет — else eval_ldexp(result, result, boost::multiprecision::detail::digits2<number<T> >::value() - 1);
281   Записывает в digits значение boost::multiprecision::detail::digits2<number<T> >::value()
284 Возвращает result
```

<a id="sym-1701492"></a>

## detail::pow_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 28 · function

```
void detail::pow_imp(T & result,const T & t,const U & p,const std::integral_constant<bool,false> &)
```

AST · строки 28–95

```
36 Операция — using int_type = typename boost::multiprecision::detail::canonical<U, T>::type;
38 Если (&result == &t)
40   Объявляет — T temp;
41   Вызывает pow_imp(temp, t, p, std::integral_constant<bool, false>())
42   Записывает в result значение temp
43   Завершает вызов без значения
46 Выбор ветви — switch (p)
48   Ветка 0
49     Записывает в result значение int_type(1)
50     Завершает вызов без значения
51   Ветка 1
52     Записывает в result значение t
53     Завершает вызов без значения
54   Ветка 2
55     Вызывает eval_multiply(result, t, t)
56     Завершает вызов без значения
57   Ветка 3
58     Вызывает eval_multiply(result, t, t)
59     Вызывает eval_multiply(result, t)
60     Завершает вызов без значения
61   Ветка 4
62     Вызывает eval_multiply(result, t, t)
63     Вызывает eval_multiply(result, result)
64     Завершает вызов без значения
65   Ветка default
66     Выходит из ближайшего цикла или switch — break;
70 Если (U(p % U(2)) != U(0))
72   Записывает в result значение t
74 Иначе
75   Записывает в result значение int_type(1)
77 Объявляет — U p2(p);
80 Объявляет — T x(t);
82 Цикл с условием — while (U(p2 /= 2) != U(0))
85   Вызывает eval_multiply(x, x)
87   Объявляет — const bool has_binary_power = (U(p2 % U(2)) != U(0));
89   Если (has_binary_power)
92     Вызывает eval_multiply(result, x)
```

<a id="sym-1701493"></a>

## detail::pow_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 98 · function

```
void detail::pow_imp(T & result,const T & t,const U & p,const std::integral_constant<bool,true> &)
```

AST · строки 98–114

```
101 Операция — using int_type = typename boost::multiprecision::detail::canonical<U, T>::type;
102 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<U>::type ;
104 Если (p < 0)
106   Объявляет — T temp;
107   Записывает в temp значение static_cast<int_type>(1)
108   Объявляет — T denom;
109   Вызывает pow_imp(denom, t, static_cast<ui_type>(-p), std::integral_constant<bool, false>())
110   Вызывает eval_divide(result, temp, denom)
111   Завершает вызов без значения
113 Вызывает pow_imp(result, t, static_cast<ui_type>(p), std::integral_constant<bool, false>())
```

<a id="sym-1701494"></a>

## eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 119 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<U>::value>::type eval_pow(T & result,const T & t,const U & p)
```

AST · строки 119–122

```
121 Вызывает detail::pow_imp(result, t, p, boost::multiprecision::detail::is_signed<U>())
```

<a id="sym-1701495"></a>

## hyp0F0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 125 · function

```
void hyp0F0(T & H0F0,const T & x)
```

AST · строки 125–168

```
131 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
133 Вызывает BOOST_MP_ASSERT(&H0F0 != &x)
134 Объявляет — long tol = boost::multiprecision::detail::digits2<number<T, et_on> >::value();
135 Объявляет — T t;
137 Объявляет — T x_pow_n_div_n_fact(x);
139 Вызывает eval_add(H0F0, x_pow_n_div_n_fact, ui_type(1))
141 Объявляет — T lim;
142 Вызывает eval_ldexp(lim, H0F0, static_cast<int>(1L - tol))
143 Если (eval_get_sign(lim) < 0)
144   Вызывает lim.negate()
146 Объявляет — ui_type n;
148 Объявляет — const unsigned series_limit = boost::multiprecision::detail::digits2<number<T, et_on> >::value() < 100 ? 100 : boost::multiprecision::detail::digits2<number<T, et_on> >::value();
153 Цикл — for (n = 2; n < series_limit; ++n)
155   Вызывает eval_multiply(x_pow_n_div_n_fact, x)
156   Вызывает eval_divide(x_pow_n_div_n_fact, n)
157   Вызывает eval_add(H0F0, x_pow_n_div_n_fact)
158   Объявляет — bool neg = eval_get_sign(x_pow_n_div_n_fact) < 0;
159   Если (neg)
160     Вызывает x_pow_n_div_n_fact.negate()
161   Если (lim.compare(x_pow_n_div_n_fact) > 0)
162     Выходит из ближайшего цикла или switch — break;
163   Если (neg)
164     Вызывает x_pow_n_div_n_fact.negate()
166 Если (n >= series_limit)
167   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("H0F0 failed to converge"))
```

<a id="sym-1701496"></a>

## hyp1F0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 171 · function

```
void hyp1F0(T & H1F0,const T & a,const T & x)
```

AST · строки 171–217

```
178 Операция — using si_type = typename boost::multiprecision::detail::canonical<int, T>::type;
180 Вызывает BOOST_MP_ASSERT(&H1F0 != &x)
181 Вызывает BOOST_MP_ASSERT(&H1F0 != &a)
183 Объявляет — T x_pow_n_div_n_fact(x);
184 Объявляет — T pochham_a(a);
185 Объявляет — T ap(a);
187 Вызывает eval_multiply(H1F0, pochham_a, x_pow_n_div_n_fact)
188 Вызывает eval_add(H1F0, si_type(1))
189 Объявляет — T lim;
190 Вызывает eval_ldexp(lim, H1F0, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value())
191 Если (eval_get_sign(lim) < 0)
192   Вызывает lim.negate()
194 Объявляет — si_type n;
195 Объявляет — T term, part;
197 Объявляет — const si_type series_limit = boost::multiprecision::detail::digits2<number<T, et_on> >::value() < 100 ? 100 : boost::multiprecision::detail::digits2<number<T, et_on> >::value();
202 Цикл — for (n = 2; n < series_limit; n++)
204   Вызывает eval_multiply(x_pow_n_div_n_fact, x)
205   Вызывает eval_divide(x_pow_n_div_n_fact, n)
206   Вызывает eval_increment(ap)
207   Вызывает eval_multiply(pochham_a, ap)
208   Вызывает eval_multiply(term, pochham_a, x_pow_n_div_n_fact)
209   Вызывает eval_add(H1F0, term)
210   Если (eval_get_sign(term) < 0)
211     Вызывает term.negate()
212   Если (lim.compare(term) >= 0)
213     Выходит из ближайшего цикла или switch — break;
215 Если (n >= series_limit)
216   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("H1F0 failed to converge"))
```

<a id="sym-1701497"></a>

## eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 220 · function

```
void eval_exp(T & result,const T & x)
```

AST с фрагментами · строки 220–364

```
222 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The exp function is only valid for floating point types.");
223 Если (&x == &result)
225   Объявляет — T temp;
226   Вызывает eval_exp(temp, x)
227   Записывает в result значение temp
228   Завершает вызов без значения
230 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
231 Операция — using si_type = typename boost::multiprecision::detail::canonical<int, T>::type ;
232 Операция — using exp_type = typename T::exponent_type ;
233 Операция — using canonical_exp_type = typename boost::multiprecision::detail::canonical<exp_type, T>::type;
236 Объявляет — int type = eval_fpclassify(x);
237 Объявляет — bool isneg = eval_get_sign(x) < 0;
238 Если (type == static_cast<int>(FP_NAN))
240   Записывает в result значение x
241   Записывает в errno значение EDOM
242   Завершает вызов без значения
244 Иначе
244   Если (type == static_cast<int>(FP_INFINITE))
246     Если (isneg)
247       Записывает в result значение ui_type(0u)
248     Иначе
249       Записывает в result значение x
250     Завершает вызов без значения
252   Иначе
252     Если (type == static_cast<int>(FP_ZERO))
254       Записывает в result значение ui_type(1)
255       Завершает вызов без значения
259 Объявляет — T xx = x;
260 Объявляет — T exp_series;
261 Если (isneg)
262   Вызывает xx.negate()
265 Если (xx.compare(si_type(1)) <= 0)
270   Объявляет — T lim;
271   Фрагмент с неоднозначным синтаксисом — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::is_specialized)
272   Записывает в lim значение std::numeric_limits<number<T, et_on> >::epsilon().backend()
273   Операция — else { result = ui_type(1)
276   Вызывает eval_ldexp(lim, result, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value())
278 Объявляет — unsigned k = 2;
279 Записывает в exp_series значение xx
280 Записывает в result значение si_type(1)
281 Если (isneg)
282   Вызывает eval_subtract(result, exp_series)
283 Иначе
284   Вызывает eval_add(result, exp_series)
285 Вызывает eval_multiply(exp_series, xx)
286 Вызывает eval_divide(exp_series, ui_type(k))
287 Вызывает eval_add(result, exp_series)
288 Цикл с условием — while (exp_series.compare(lim) > 0)
290   Операция — ++k
291   Вызывает eval_multiply(exp_series, xx)
292   Вызывает eval_divide(exp_series, ui_type(k))
293   Если (isneg && (k & 1))
294     Вызывает eval_subtract(result, exp_series)
295   Иначе
296     Вызывает eval_add(result, exp_series)
298 Завершает вызов без значения
```

<a id="sym-1701498"></a>

## eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 367 · function

```
void eval_log(T & result,const T & arg)
```

AST с фрагментами · строки 367–454

```
369 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The log function is only valid for floating point types.");
376 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
377 Операция — using exp_type = typename T::exponent_type ;
378 Операция — using canonical_exp_type = typename boost::multiprecision::detail::canonical<exp_type, T>::type;
379 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
380 Объявляет — int s = eval_signbit(arg);
381 Выбор ветви — switch (eval_fpclassify(arg))
383   Ветка FP_NAN
384     Записывает в result значение arg
385     Записывает в errno значение EDOM
386     Завершает вызов без значения
387   Ветка FP_INFINITE
388     Если (s)
389       Выходит из ближайшего цикла или switch — break;
390     Записывает в result значение arg
391     Завершает вызов без значения
392   Ветка FP_ZERO
393     Записывает в result значение std::numeric_limits<number<T> >::has_infinity ? std::numeric_limits<number<T> >::infinity().backend() : (std::numeric_limits<number<T> >::max)().backend()
394     Вызывает result.negate()
395     Записывает в errno значение ERANGE
396     Завершает вызов без значения
397   Ветка default
398     Выходит из ближайшего цикла или switch — break;
400 Если (s)
402   Записывает в result значение std::numeric_limits<number<T> >::quiet_NaN().backend()
403   Записывает в errno значение EDOM
404   Завершает вызов без значения
407 Объявляет — exp_type e;
408 Объявляет — T t;
409 Вызывает eval_frexp(t, arg, &e)
410 Объявляет — bool alternate = false;
412 Если (t.compare(fp_type(2) / fp_type(3)) <= 0)
414   Записывает в alternate значение true
415   Вызывает eval_ldexp(t, t, 1)
416   Операция — --e
419 Вызывает eval_multiply(result, get_constant_ln2<T>(), canonical_exp_type(e))
420 Вызывает INSTRUMENT_BACKEND(result)
421 Вызывает eval_subtract(t, ui_type(1))
422 Если (!alternate)
423   Вызывает t.negate()
424 Объявляет — T pow = t;
425 Объявляет — T lim;
426 Объявляет — T t2;
428 Если (alternate)
429   Вызывает eval_add(result, t)
430 Иначе
431   Вызывает eval_subtract(result, t)
433 Фрагмент с неоднозначным синтаксисом — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::is_specialized)
434 Вызывает eval_multiply(lim, result, std::numeric_limits<number<T, et_on> >::epsilon().backend())
435 Объявляет — else eval_ldexp(lim, result, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value());
437 Если (eval_get_sign(lim) < 0)
438   Вызывает lim.negate()
439 Вызывает INSTRUMENT_BACKEND(lim)
441 Объявляет — ui_type k = 1;
442 Тело цикла — do
444   Операция — ++k
445   Вызывает eval_multiply(pow, t)
446   Вызывает eval_divide(t2, pow, k)
447   Вызывает INSTRUMENT_BACKEND(t2)
448   Если (alternate && ((k & 1) != 0))
449     Вызывает eval_add(result, t2)
450   Иначе
451     Вызывает eval_subtract(result, t2)
452   Вызывает INSTRUMENT_BACKEND(result)
442 Условие продолжения — (lim.compare(t2) < 0)
```

<a id="sym-1701499"></a>

## get_constant_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 457 · function

```
const T & get_constant_log10()
```

Границы Ctags с фрагментами · строки 457–471

```
459 Объявляет — static BOOST_MP_THREAD_LOCAL T result;
460 Объявляет — static BOOST_MP_THREAD_LOCAL long digits = 0;
461 Если ((digits != boost::multiprecision::detail::digits2<number<T> >::value()))
463   Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
464   Объявляет — T ten;
465   Записывает в ten значение ui_type(10u)
466   Вызывает eval_log(result, ten)
467   Записывает в digits значение boost::multiprecision::detail::digits2<number<T> >::value()
470 Возвращает result
```

<a id="sym-1701500"></a>

## eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 474 · function

```
void eval_log10(T & result,const T & arg)
```

AST · строки 474–479

```
476 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The log10 function is only valid for floating point types.");
477 Вызывает eval_log(result, arg)
478 Вызывает eval_divide(result, get_constant_log10<T>())
```

<a id="sym-1701501"></a>

## eval_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 482 · function

```
void eval_log2(R & result,const T & a)
```

AST · строки 482–486

```
484 Вызывает eval_log(result, a)
485 Вызывает eval_divide(result, get_constant_ln2<R>())
```

<a id="sym-1701502"></a>

## eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 489 · function

```
void eval_pow(T & result,const T & x,const T & a)
```

AST с фрагментами · строки 489–735

```
491 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The pow function is only valid for floating point types.");
492 Операция — using si_type = typename boost::multiprecision::detail::canonical<int, T>::type;
493 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
495 Если ((&result == &x) || (&result == &a))
497   Объявляет — T t;
498   Вызывает eval_pow(t, x, a)
499   Записывает в result значение t
500   Завершает вызов без значения
503 Если ((a.compare(si_type(1)) == 0) || (x.compare(si_type(1)) == 0))
505   Записывает в result значение x
506   Завершает вызов без значения
508 Если (a.compare(si_type(0)) == 0)
510   Записывает в result значение si_type(1)
511   Завершает вызов без значения
514 Объявляет — int type = eval_fpclassify(x);
516 Выбор ветви — switch (type)
518   Ветка FP_ZERO
519     Выбор ветви — switch (eval_fpclassify(a))
521       Ветка FP_ZERO
522         Записывает в result значение si_type(1)
523         Выходит из ближайшего цикла или switch — break;
524       Ветка FP_NAN
525         Записывает в result значение a
526         Выходит из ближайшего цикла или switch — break;
527       Ветка FP_NORMAL
529         Операция — BOOST_MP_TRY { typename boost::multiprecision::detail::canonical<std::intmax_t, T>::type i; eval_convert_to(&i, a)
533         Если (a.compare(i) == 0)
535           Если (eval_signbit(a))
537             Если (i & 1)
539               Записывает в result значение std::numeric_limits<number<T> >::infinity().backend()
540               Если (eval_signbit(x))
541                 Вызывает result.negate()
542               Записывает в errno значение ERANGE
544             Иначе
546               Записывает в result значение std::numeric_limits<number<T> >::infinity().backend()
547               Записывает в errno значение ERANGE
550           Иначе
550             Если (i & 1)
552               Записывает в result значение x
554             Иначе
555               Записывает в result значение si_type(0)
556           Завершает вызов без значения
559         Вызывает BOOST_MP_CATCH(const std::exception&) { // fallthrough.. } BOOST_MP_CATCH_END BOOST_FALLTHROUGH
566   Ветка default
567     Если (eval_signbit(a))
569       Записывает в result значение std::numeric_limits<number<T> >::infinity().backend()
570       Записывает в errno значение ERANGE
572     Иначе
573       Записывает в result значение x
574     Выходит из ближайшего цикла или switch — break;
576 Завершает вызов без значения
577 Ветка FP_NAN
578   Записывает в result значение x
579   Записывает в errno значение ERANGE
580   Завершает вызов без значения
581 Ветка default
581   Операция — ;
```

<a id="sym-1701503"></a>

## eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 743 · function

```
std::enable_if<!boost::multiprecision::detail::is_integral<A>::value,void>::type eval_pow(T & result,const T & x,const A & a)
```

AST · строки 743–752

```
747 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
748 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
749 Объявляет — cast_type c;
750 Записывает в c значение a
751 Вызывает eval_pow(result, x, c)
```

<a id="sym-1701504"></a>

## eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 760 · function

```
void eval_pow(T & result,const A & x,const T & a)
```

AST · строки 760–767

```
762 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
763 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
764 Объявляет — cast_type c;
765 Записывает в c значение x
766 Вызывает eval_pow(result, c, a)
```

<a id="sym-1701505"></a>

## eval_exp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 770 · function

```
void eval_exp2(T & result,const T & arg)
```

AST с фрагментами · строки 770–800

```
772 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The log function is only valid for floating point types.");
775 Объявляет — typename boost::multiprecision::detail::canonical<typename T::exponent_type, T>::type i;
776 Объявляет — T temp;
777 Операция — BOOST_MP_TRY { eval_trunc(temp, arg)
780 Вызывает eval_convert_to(&i, temp)
781 Если (arg.compare(i) == 0)
783   Записывает в temp значение static_cast<typename std::tuple_element<0, typename T::unsigned_types>::type>(1u)
784   Вызывает eval_ldexp(result, temp, i)
785   Завершает вызов без значения
```

<a id="sym-1701506"></a>

## detail::small_sinh_series

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 805 · function

```
void detail::small_sinh_series(T x,T & result)
```

AST · строки 805–829

```
807 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
808 Объявляет — bool neg = eval_get_sign(x) < 0;
809 Если (neg)
810   Вызывает x.negate()
811 Объявляет — T p(x);
812 Объявляет — T mult(x);
813 Вызывает eval_multiply(mult, x)
814 Записывает в result значение x
815 Объявляет — ui_type k = 1;
817 Объявляет — T lim(x);
818 Вызывает eval_ldexp(lim, lim, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value())
820 Тело цикла — do
822   Вызывает eval_multiply(p, mult)
823   Вызывает eval_divide(p, ++k)
824   Вызывает eval_divide(p, ++k)
825   Вызывает eval_add(result, p)
820 Условие продолжения — (p.compare(lim) >= 0)
827 Если (neg)
828   Вызывает result.negate()
```

<a id="sym-1701507"></a>

## detail::sinhcosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 832 · function

```
void detail::sinhcosh(const T & x,T * p_sinh,T * p_cosh)
```

AST · строки 832–893

```
834 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned, T>::type;
835 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
837 Выбор ветви — switch (eval_fpclassify(x))
839   Ветка FP_NAN
840     Записывает в errno значение EDOM
842   Ветка FP_INFINITE
843     Если (p_sinh)
844       Записывает в *p_sinh значение x
845     Если (p_cosh)
847       Записывает в *p_cosh значение x
848       Если (eval_get_sign(x) < 0)
849         Вызывает p_cosh->negate()
851     Завершает вызов без значения
852   Ветка FP_ZERO
853     Если (p_sinh)
854       Записывает в *p_sinh значение x
855     Если (p_cosh)
856       Записывает в *p_cosh значение ui_type(1)
857     Завершает вызов без значения
858   Ветка default
858     Операция — ;
861 Объявляет — bool small_sinh = eval_get_sign(x) < 0 ? x.compare(fp_type(-0.5)) > 0 : x.compare(fp_type(0.5)) < 0;
863 Если (p_cosh || !small_sinh)
865   Объявляет — T e_px, e_mx;
866   Вызывает eval_exp(e_px, x)
867   Вызывает eval_divide(e_mx, ui_type(1), e_px)
868   Если (eval_signbit(e_mx) != eval_signbit(e_px))
869     Вызывает e_mx.negate()
871   Если (p_sinh)
873     Если (small_sinh)
875       Вызывает small_sinh_series(x, *p_sinh)
877     Иначе
879       Вызывает eval_subtract(*p_sinh, e_px, e_mx)
880       Вызывает eval_ldexp(*p_sinh, *p_sinh, -1)
883   Если (p_cosh)
885     Вызывает eval_add(*p_cosh, e_px, e_mx)
886     Вызывает eval_ldexp(*p_cosh, *p_cosh, -1)
889 Иначе
891   Вызывает small_sinh_series(x, *p_sinh)
```

<a id="sym-1701508"></a>

## eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 898 · function

```
void eval_sinh(T & result,const T & x)
```

AST · строки 898–902

```
900 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The sinh function is only valid for floating point types.");
901 Вызывает detail::sinhcosh(x, &result, static_cast<T*>(0))
```

<a id="sym-1701509"></a>

## eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 905 · function

```
void eval_cosh(T & result,const T & x)
```

AST · строки 905–909

```
907 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The cosh function is only valid for floating point types.");
908 Вызывает detail::sinhcosh(x, static_cast<T*>(0), &result)
```

<a id="sym-1701510"></a>

## eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/pow.hpp, строка 912 · function

```
void eval_tanh(T & result,const T & x)
```

AST · строки 912–926

```
914 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The tanh function is only valid for floating point types.");
915 Объявляет — T c;
916 Вызывает detail::sinhcosh(x, &result, &c)
917 Если ((eval_fpclassify(result) == FP_INFINITE) && (eval_fpclassify(c) == FP_INFINITE))
919   Объявляет — bool s = eval_signbit(result) != eval_signbit(c);
920   Записывает в result значение static_cast<typename std::tuple_element<0, typename T::unsigned_types>::type>(1u)
921   Если (s)
922     Вызывает result.negate()
923   Завершает вызов без значения
925 Вызывает eval_divide(result, c)
```

<a id="sym-1701511"></a>

## hyp0F1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 26 · function

```
void hyp0F1(T & result,const T & b,const T & x)
```

AST · строки 26–76

```
28 Операция — using si_type = typename boost::multiprecision::detail::canonical<std::int32_t, T>::type ;
29 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
35 Объявляет — T x_pow_n_div_n_fact(x);
36 Объявляет — T pochham_b(b);
37 Объявляет — T bp(b);
39 Вызывает eval_divide(result, x_pow_n_div_n_fact, pochham_b)
40 Вызывает eval_add(result, ui_type(1))
42 Объявляет — si_type n;
44 Объявляет — T tol;
45 Записывает в tol значение ui_type(1)
46 Вызывает eval_ldexp(tol, tol, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value())
47 Вызывает eval_multiply(tol, result)
48 Если (eval_get_sign(tol) < 0)
49   Вызывает tol.negate()
50 Объявляет — T term;
52 Объявляет — const int series_limit = boost::multiprecision::detail::digits2<number<T, et_on> >::value() < 100 ? 100 : boost::multiprecision::detail::digits2<number<T, et_on> >::value();
57 Цикл — for (n = 2; n < series_limit; ++n)
59   Вызывает eval_multiply(x_pow_n_div_n_fact, x)
60   Вызывает eval_divide(x_pow_n_div_n_fact, n)
61   Вызывает eval_increment(bp)
62   Вызывает eval_multiply(pochham_b, bp)
64   Вызывает eval_divide(term, x_pow_n_div_n_fact, pochham_b)
65   Вызывает eval_add(result, term)
67   Объявляет — bool neg_term = eval_get_sign(term) < 0;
68   Если (neg_term)
69     Вызывает term.negate()
70   Если (term.compare(tol) <= 0)
71     Выходит из ближайшего цикла или switch — break;
74 Если (n >= series_limit)
75   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("H0F1 Failed to Converge"))
```

<a id="sym-1701512"></a>

## scoped_N_precision::scoped_N_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 82 · function

```
scoped_N_precision::scoped_N_precision(U const &)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1701513"></a>

## scoped_N_precision::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 84 · function

```
void scoped_N_precision::reduce(U &)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1701514"></a>

## scoped_N_precision::scoped_N_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 91 · function

```
scoped_N_precision::scoped_N_precision(T & arg)
```

AST · строки 91–97

```
93 Записывает в old_precision значение T::thread_default_precision()
94 Записывает в old_arg_precision значение arg.precision()
95 Вызывает T::thread_default_precision(old_arg_precision * N)
96 Вызывает arg.precision(old_arg_precision * N)
```

<a id="sym-1701515"></a>

## scoped_N_precision::~scoped_N_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 98 · function

```
scoped_N_precision::~scoped_N_precision()
```

Передаёт управление T::thread_default_precision с аргументами old_precision. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает T::thread_default_precision(old_precision)
```

<a id="sym-1701516"></a>

## scoped_N_precision::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 102 · function

```
void scoped_N_precision::reduce(T & arg)
```

Передаёт управление arg.precision с аргументами old_arg_precision. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает arg.precision(old_arg_precision)
```

<a id="sym-1701517"></a>

## reduce_n_half_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 109 · function

```
void reduce_n_half_pi(T & arg,const T & n,bool go_down)
```

AST · строки 109–156

```
124 Операция — using reduction_type = typename boost::multiprecision::detail::transcendental_reduction_type<T>::type;
128 Объявляет — reduction_type big_arg(arg);
133 Объявляет — scoped_N_precision<T, 3> scoped_precision(big_arg);
137 Объявляет — reduction_type reduction = get_constant_pi<reduction_type>();
138 Вызывает eval_ldexp(reduction, reduction, -1)
139 Вызывает eval_multiply(reduction, n)
141 Вызывает BOOST_MATH_INSTRUMENT_CODE(big_arg.str(10, std::ios_base::scientific))
142 Вызывает BOOST_MATH_INSTRUMENT_CODE(reduction.str(10, std::ios_base::scientific))
144 Если (go_down)
145   Вызывает eval_subtract(big_arg, reduction, big_arg)
146 Иначе
147   Вызывает eval_subtract(big_arg, reduction)
148 Записывает в arg значение T(big_arg)
153 Вызывает scoped_precision.reduce(arg)
154 Вызывает BOOST_MATH_INSTRUMENT_CODE(big_arg.str(10, std::ios_base::scientific))
155 Вызывает BOOST_MATH_INSTRUMENT_CODE(arg.str(10, std::ios_base::scientific))
```

<a id="sym-1701518"></a>

## eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 159 · function

```
void eval_sin(T & result,const T & x)
```

AST с фрагментами · строки 159–350

```
161 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The sin function is only valid for floating point types.");
162 Вызывает BOOST_MATH_INSTRUMENT_CODE(x.str(0, std::ios_base::scientific))
163 Если (&result == &x)
165   Объявляет — T temp;
166   Вызывает eval_sin(temp, x)
167   Записывает в result значение temp
168   Завершает вызов без значения
171 Операция — using si_type = typename boost::multiprecision::detail::canonical<std::int32_t, T>::type ;
172 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
173 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
175 Выбор ветви — switch (eval_fpclassify(x))
177   Ветка FP_INFINITE
178   Ветка FP_NAN
179     Объявляет — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::has_quiet_NaN) { result = std::numeric_limits<number<T, et_on> >::quiet_NaN().backend();
182     Записывает в errno значение EDOM
184 Объявляет — else BOOST_MP_THROW_EXCEPTION(std::domain_error("Result is undefined or complex and there is no NaN for this number type."));
186 Завершает вызов без значения
187 Ветка FP_ZERO
188   Записывает в result значение x
189   Завершает вызов без значения
190 Ветка default
190   Операция — ;
```

<a id="sym-1701519"></a>

## eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 353 · function

```
void eval_cos(T & result,const T & x)
```

AST с фрагментами · строки 353–486

```
355 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The cos function is only valid for floating point types.");
356 Если (&result == &x)
358   Объявляет — T temp;
359   Вызывает eval_cos(temp, x)
360   Записывает в result значение temp
361   Завершает вызов без значения
364 Операция — using si_type = typename boost::multiprecision::detail::canonical<std::int32_t, T>::type ;
365 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
367 Выбор ветви — switch (eval_fpclassify(x))
369   Ветка FP_INFINITE
370   Ветка FP_NAN
371     Объявляет — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::has_quiet_NaN) { result = std::numeric_limits<number<T, et_on> >::quiet_NaN().backend();
374     Записывает в errno значение EDOM
376 Объявляет — else BOOST_MP_THROW_EXCEPTION(std::domain_error("Result is undefined or complex and there is no NaN for this number type."));
378 Завершает вызов без значения
379 Ветка FP_ZERO
380   Записывает в result значение ui_type(1)
381   Завершает вызов без значения
382 Ветка default
382   Операция — ;
```

<a id="sym-1701520"></a>

## eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 489 · function

```
void eval_tan(T & result,const T & x)
```

AST · строки 489–503

```
491 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The tan function is only valid for floating point types.");
492 Если (&result == &x)
494   Объявляет — T temp;
495   Вызывает eval_tan(temp, x)
496   Записывает в result значение temp
497   Завершает вызов без значения
499 Объявляет — T t;
500 Вызывает eval_sin(result, x)
501 Вызывает eval_cos(t, x)
502 Вызывает eval_divide(result, t)
```

<a id="sym-1701521"></a>

## hyp2F1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 506 · function

```
void hyp2F1(T & result,const T & a,const T & b,const T & c,const T & x)
```

AST · строки 506–565

```
512 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
514 Объявляет — T x_pow_n_div_n_fact(x);
515 Объявляет — T pochham_a(a);
516 Объявляет — T pochham_b(b);
517 Объявляет — T pochham_c(c);
518 Объявляет — T ap(a);
519 Объявляет — T bp(b);
520 Объявляет — T cp(c);
522 Вызывает eval_multiply(result, pochham_a, pochham_b)
523 Вызывает eval_divide(result, pochham_c)
524 Вызывает eval_multiply(result, x_pow_n_div_n_fact)
525 Вызывает eval_add(result, ui_type(1))
527 Объявляет — T lim;
528 Вызывает eval_ldexp(lim, result, 1 - boost::multiprecision::detail::digits2<number<T, et_on> >::value())
530 Если (eval_get_sign(lim) < 0)
531   Вызывает lim.negate()
533 Объявляет — ui_type n;
534 Объявляет — T term;
536 Объявляет — const unsigned series_limit = boost::multiprecision::detail::digits2<number<T, et_on> >::value() < 100 ? 100 : boost::multiprecision::detail::digits2<number<T, et_on> >::value();
541 Цикл — for (n = 2; n < series_limit; ++n)
543   Вызывает eval_multiply(x_pow_n_div_n_fact, x)
544   Вызывает eval_divide(x_pow_n_div_n_fact, n)
546   Вызывает eval_increment(ap)
547   Вызывает eval_multiply(pochham_a, ap)
548   Вызывает eval_increment(bp)
549   Вызывает eval_multiply(pochham_b, bp)
550   Вызывает eval_increment(cp)
551   Вызывает eval_multiply(pochham_c, cp)
553   Вызывает eval_multiply(term, pochham_a, pochham_b)
554   Вызывает eval_divide(term, pochham_c)
555   Вызывает eval_multiply(term, x_pow_n_div_n_fact)
556   Вызывает eval_add(result, term)
558   Если (eval_get_sign(term) < 0)
559     Вызывает term.negate()
560   Если (lim.compare(term) >= 0)
561     Выходит из ближайшего цикла или switch — break;
563 Если (n > series_limit)
564   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("H2F1 failed to converge."))
```

<a id="sym-1701522"></a>

## eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 568 · function

```
void eval_asin(T & result,const T & x)
```

AST с фрагментами · строки 568–695

```
570 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The asin function is only valid for floating point types.");
571 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
572 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
574 Если (&result == &x)
576   Объявляет — T t(x);
577   Вызывает eval_asin(result, t)
578   Завершает вызов без значения
581 Выбор ветви — switch (eval_fpclassify(x))
583   Ветка FP_NAN
584   Ветка FP_INFINITE
585     Объявляет — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::has_quiet_NaN) { result = std::numeric_limits<number<T, et_on> >::quiet_NaN().backend();
588     Записывает в errno значение EDOM
590 Объявляет — else BOOST_MP_THROW_EXCEPTION(std::domain_error("Result is undefined or complex and there is no NaN for this number type."));
592 Завершает вызов без значения
593 Ветка FP_ZERO
594   Записывает в result значение x
595   Завершает вызов без значения
596 Ветка default
596   Операция — ;
```

<a id="sym-1701523"></a>

## eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 698 · function

```
void eval_acos(T & result,const T & x)
```

AST с фрагментами · строки 698–823

```
700 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The acos function is only valid for floating point types.");
701 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
703 Выбор ветви — switch (eval_fpclassify(x))
705   Ветка FP_NAN
706   Ветка FP_INFINITE
707     Объявляет — BOOST_IF_CONSTEXPR(std::numeric_limits<number<T, et_on> >::has_quiet_NaN) { result = std::numeric_limits<number<T, et_on> >::quiet_NaN().backend();
710     Записывает в errno значение EDOM
712 Объявляет — else BOOST_MP_THROW_EXCEPTION(std::domain_error("Result is undefined or complex and there is no NaN for this number type."));
714 Завершает вызов без значения
715 Ветка FP_ZERO
716   Записывает в result значение get_constant_pi<T>()
717   Вызывает eval_ldexp(result, result, -1)
718   Завершает вызов без значения
719 Ветка default
720   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1701524"></a>

## eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 826 · function

```
void eval_atan(T & result,const T & x)
```

AST · строки 826–922

```
828 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The atan function is only valid for floating point types.");
829 Операция — using si_type = typename boost::multiprecision::detail::canonical<std::int32_t, T>::type ;
830 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
831 Операция — using fp_type = typename std::tuple_element<0, typename T::float_types>::type ;
833 Выбор ветви — switch (eval_fpclassify(x))
835   Ветка FP_NAN
836     Записывает в result значение x
837     Записывает в errno значение EDOM
838     Завершает вызов без значения
839   Ветка FP_ZERO
840     Записывает в result значение x
841     Завершает вызов без значения
842   Ветка FP_INFINITE
843     Если (eval_get_sign(x) < 0)
845       Вызывает eval_ldexp(result, get_constant_pi<T>(), -1)
846       Вызывает result.negate()
848     Иначе
849       Вызывает eval_ldexp(result, get_constant_pi<T>(), -1)
850     Завершает вызов без значения
851   Ветка default
851     Операция — ;
854 Объявляет — const bool b_neg = eval_get_sign(x) < 0;
856 Объявляет — T xx(x);
857 Если (b_neg)
858   Вызывает xx.negate()
860 Если (xx.compare(fp_type(0.1)) < 0)
862   Объявляет — T t1, t2, t3;
863   Записывает в t1 значение ui_type(1)
864   Записывает в t2 значение fp_type(0.5f)
865   Записывает в t3 значение fp_type(1.5f)
866   Вызывает eval_multiply(xx, xx)
867   Вызывает xx.negate()
868   Вызывает hyp2F1(result, t1, t2, t3, xx)
869   Вызывает eval_multiply(result, x)
870   Завершает вызов без значения
873 Если (xx.compare(fp_type(10)) > 0)
875   Объявляет — T t1, t2, t3;
876   Записывает в t1 значение fp_type(0.5f)
877   Записывает в t2 значение ui_type(1u)
878   Записывает в t3 значение fp_type(1.5f)
879   Вызывает eval_multiply(xx, xx)
880   Вызывает eval_divide(xx, si_type(-1), xx)
881   Вызывает hyp2F1(result, t1, t2, t3, xx)
882   Вызывает eval_divide(result, x)
883   Если (!b_neg)
884     Вызывает result.negate()
885   Вызывает eval_ldexp(t1, get_constant_pi<T>(), -1)
886   Вызывает eval_add(result, t1)
887   Если (b_neg)
888     Вызывает result.negate()
889   Завершает вызов без значения
893 Объявляет — fp_type d;
894 Вызывает eval_convert_to(&d, xx)
895 Записывает в result значение fp_type(std::atan(d))
902 Объявляет — std::intmax_t current_precision = eval_ilogb(result);
903 Объявляет — std::intmax_t target_precision = std::numeric_limits<number<T> >::is_specialized ? current_precision - 1 - (std::numeric_limits<number<T> >::digits * 2) / 3 : current_precision - 1 - (boost::multiprecision::detail::digits2<number<T> >::value() * 2) / 3;
907 Объявляет — T s, c, t;
908 Цикл с условием — while (current_precision > target_precision)
910   Вызывает eval_sin(s, result)
911   Вызывает eval_cos(c, result)
912   Вызывает eval_multiply(t, xx, c)
913   Вызывает eval_subtract(t, s)
914   Вызывает eval_multiply(s, t, c)
915   Вызывает eval_add(result, s)
916   Записывает в current_precision значение eval_ilogb(s)
917   Если (current_precision <= (std::numeric_limits<typename T::exponent_type>::min)() + 1)
918     Выходит из ближайшего цикла или switch — break;
920 Если (b_neg)
921   Вызывает result.negate()
```

<a id="sym-1701525"></a>

## eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 925 · function

```
void eval_atan2(T & result,const T & y,const T & x)
```

AST · строки 925–1041

```
927 Операция — static_assert(number_category<T>::value == number_kind_floating_point, "The atan2 function is only valid for floating point types.");
928 Если (&result == &y)
930   Объявляет — T temp(y);
931   Вызывает eval_atan2(result, temp, x)
932   Завершает вызов без значения
934 Иначе
934   Если (&result == &x)
936     Объявляет — T temp(x);
937     Вызывает eval_atan2(result, y, temp)
938     Завершает вызов без значения
941 Операция — using ui_type = typename boost::multiprecision::detail::canonical<std::uint32_t, T>::type;
943 Выбор ветви — switch (eval_fpclassify(y))
945   Ветка FP_NAN
946     Записывает в result значение y
947     Записывает в errno значение EDOM
948     Завершает вызов без значения
949   Ветка FP_ZERO
951     Если (eval_signbit(x))
953       Записывает в result значение get_constant_pi<T>()
954       Если (eval_signbit(y))
955         Вызывает result.negate()
957     Иначе
959       Записывает в result значение y
961     Завершает вызов без значения
963   Ветка FP_INFINITE
965     Если (eval_fpclassify(x) == FP_INFINITE)
967       Если (eval_signbit(x))
970         Вызывает eval_ldexp(result, get_constant_pi<T>(), -2)
971         Вызывает eval_subtract(result, get_constant_pi<T>())
972         Если (eval_get_sign(y) >= 0)
973           Вызывает result.negate()
975       Иначе
978         Вызывает eval_ldexp(result, get_constant_pi<T>(), -2)
979         Если (eval_get_sign(y) < 0)
980           Вызывает result.negate()
983     Иначе
985       Вызывает eval_ldexp(result, get_constant_pi<T>(), -1)
986       Если (eval_get_sign(y) < 0)
987         Вызывает result.negate()
989     Завершает вызов без значения
991   Ветка default
992     Выходит из ближайшего цикла или switch — break;
995 Выбор ветви — switch (eval_fpclassify(x))
997   Ветка FP_NAN
998     Записывает в result значение x
999     Записывает в errno значение EDOM
1000     Завершает вызов без значения
1001   Ветка FP_ZERO
1003     Вызывает eval_ldexp(result, get_constant_pi<T>(), -1)
1004     Если (eval_get_sign(y) < 0)
1005       Вызывает result.negate()
1006     Завершает вызов без значения
1008   Ветка FP_INFINITE
1009     Если (eval_get_sign(x) > 0)
1010       Записывает в result значение ui_type(0)
1011     Иначе
1012       Записывает в result значение get_constant_pi<T>()
1013     Если (eval_get_sign(y) < 0)
1014       Вызывает result.negate()
1015     Завершает вызов без значения
1016   Ветка default
1017     Выходит из ближайшего цикла или switch — break;
1020 Объявляет — T xx;
1021 Вызывает eval_divide(xx, y, x)
1022 Если (eval_get_sign(xx) < 0)
1023   Вызывает xx.negate()
1025 Вызывает eval_atan(result, xx)
1028 Объявляет — const bool y_neg = eval_get_sign(y) < 0;
1029 Объявляет — const bool x_neg = eval_get_sign(x) < 0;
1031 Если (y_neg != x_neg)
1032   Вызывает result.negate()
1034 Если (x_neg)
1036   Если (y_neg)
1037     Вызывает eval_subtract(result, get_constant_pi<T>())
1038   Иначе
1039     Вызывает eval_add(result, get_constant_pi<T>())
```

<a id="sym-1701526"></a>

## eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 1043 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type eval_atan2(T & result,const T & x,const A & a)
```

AST · строки 1043–1050

```
1045 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1046 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1047 Объявляет — cast_type c;
1048 Записывает в c значение a
1049 Вызывает eval_atan2(result, x, c)
```

<a id="sym-1701527"></a>

## eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trig.hpp, строка 1053 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<A>::value,void>::type eval_atan2(T & result,const A & x,const T & a)
```

AST · строки 1053–1060

```
1055 Операция — using canonical_type = typename boost::multiprecision::detail::canonical<A, T>::type ;
1056 Операция — using cast_type = typename std::conditional<std::is_same<A, canonical_type>::value, T, canonical_type>::type;
1057 Объявляет — cast_type c;
1058 Записывает в c значение x
1059 Вызывает eval_atan2(result, c, a)
```

<a id="sym-1701528"></a>

## boost::multiprecision::detail::impl::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trunc.hpp, строка 24 · function

```
T trunc boost::multiprecision::detail::impl::BOOST_PREVENT_MACRO_SUBSTITUTION(const T arg)
```

AST · строки 24–35

```
26 Если (arg > 0)
28   Объявляет — using std::floor;
30   Возвращает floor(arg)
33 Объявляет — using std::ceil;
35 Возвращает ceil(arg)
```

<a id="sym-1701529"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trunc.hpp, строка 41 · function

```
long long lltrunc boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T arg)
```

Возвращает результат boost::math::lltrunc с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает boost::math::lltrunc(arg)
```

<a id="sym-1701530"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trunc.hpp, строка 47 · function

```
int itrunc boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T arg)
```

Возвращает результат boost::math::itrunc с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает boost::math::itrunc(arg)
```

<a id="sym-1701531"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trunc.hpp, строка 55 · function

```
long long lltrunc boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T arg)
```

AST · строки 55–64

```
57 Объявляет — T t = boost::multiprecision::detail::impl::trunc(arg);
58 Если (t > LLONG_MAX)
60   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("arg cannot be converted into a long long"))
63 Возвращает static_cast<long long>(t)
```

<a id="sym-1701532"></a>

## boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/functions/trunc.hpp, строка 67 · function

```
int itrunc boost::multiprecision::detail::BOOST_PREVENT_MACRO_SUBSTITUTION(const T arg)
```

AST · строки 67–76

```
69 Объявляет — T t = boost::multiprecision::detail::impl::trunc(arg);
70 Если (t > static_cast<T>(INT_MAX))
72   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("arg cannot be converted into an int"))
75 Возвращает static_cast<int>(t)
```

<a id="sym-1701533"></a>

## boost::multiprecision::detail::do_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 25 · function

```
To boost::multiprecision::detail::do_cast(const From & from)
```

AST · строки 25–28

```
27 Возвращает static_cast<To>(from)
```

<a id="sym-1701534"></a>

## boost::multiprecision::detail::do_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 30 · function

```
To boost::multiprecision::detail::do_cast(const number<B,et> & from)
```

AST · строки 30–33

```
32 Возвращает from.template convert_to<To>()
```

<a id="sym-1701535"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 36 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_integer> &)
```

AST · строки 36–81

```
38 Объявляет — using default_ops::eval_add;
39 Объявляет — using default_ops::eval_bitwise_and;
40 Объявляет — using default_ops::eval_convert_to;
41 Объявляет — using default_ops::eval_get_sign;
42 Объявляет — using default_ops::eval_is_zero;
43 Объявляет — using default_ops::eval_ldexp;
44 Объявляет — using default_ops::eval_right_shift;
46 Операция — using l_limb_type = typename canonical<unsigned char, From>::type;
48 Операция — using to_type = typename canonical<l_limb_type, To>::type;
49 Объявляет — From t(from);
50 Объявляет — bool is_neg = eval_get_sign(t) < 0;
51 Если (is_neg)
52   Вызывает t.negate()
54 Объявляет — l_limb_type limb;
55 Объявляет — l_limb_type mask = static_cast<l_limb_type>(~static_cast<l_limb_type>(0));
56 Объявляет — From fl;
57 Вызывает eval_bitwise_and(fl, t, mask)
58 Вызывает eval_convert_to(&limb, fl)
59 Записывает в to значение static_cast<to_type>(limb)
60 Вызывает eval_right_shift(t, std::numeric_limits<l_limb_type>::digits)
64 Объявляет — To l;
65 Объявляет — unsigned shift = std::numeric_limits<l_limb_type>::digits;
66 Цикл с условием — while (!eval_is_zero(t))
68   Вызывает eval_bitwise_and(fl, t, mask)
69   Вызывает eval_convert_to(&limb, fl)
70   Записывает в l значение static_cast<to_type>(limb)
71   Вызывает eval_right_shift(t, std::numeric_limits<l_limb_type>::digits)
72   Вызывает eval_ldexp(l, l, shift)
73   Вызывает eval_add(to, l)
74   Обновляет shift операцией += с std::numeric_limits<l_limb_type>::digits
79 Если (is_neg)
80   Вызывает to.negate()
```

<a id="sym-1701536"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 84 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_integer> &,const std::integral_constant<int,number_kind_integer> &)
```

AST · строки 84–129

```
86 Объявляет — using default_ops::eval_bitwise_and;
87 Объявляет — using default_ops::eval_bitwise_or;
88 Объявляет — using default_ops::eval_convert_to;
89 Объявляет — using default_ops::eval_get_sign;
90 Объявляет — using default_ops::eval_is_zero;
91 Объявляет — using default_ops::eval_left_shift;
92 Объявляет — using default_ops::eval_right_shift;
94 Операция — using limb_type = typename canonical<unsigned char, From>::type;
96 Операция — using to_type = typename canonical<limb_type, To>::type;
97 Объявляет — From t(from);
98 Объявляет — bool is_neg = eval_get_sign(t) < 0;
99 Если (is_neg)
100   Вызывает t.negate()
102 Объявляет — limb_type limb;
103 Объявляет — limb_type mask = static_cast<limb_type>(~static_cast<limb_type>(0));
104 Объявляет — From fl;
105 Вызывает eval_bitwise_and(fl, t, mask)
106 Вызывает eval_convert_to(&limb, fl)
107 Записывает в to значение static_cast<to_type>(limb)
108 Вызывает eval_right_shift(t, std::numeric_limits<limb_type>::digits)
112 Объявляет — To l;
113 Объявляет — unsigned shift = std::numeric_limits<limb_type>::digits;
114 Цикл с условием — while (!eval_is_zero(t))
116   Вызывает eval_bitwise_and(fl, t, mask)
117   Вызывает eval_convert_to(&limb, fl)
118   Записывает в l значение static_cast<to_type>(limb)
119   Вызывает eval_right_shift(t, std::numeric_limits<limb_type>::digits)
120   Вызывает eval_left_shift(l, shift)
121   Вызывает eval_bitwise_or(to, l)
122   Обновляет shift операцией += с std::numeric_limits<limb_type>::digits
127 Если (is_neg)
128   Вызывает to.negate()
```

<a id="sym-1701537"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 132 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_floating_point> &)
```

AST с фрагментами · строки 132–222

```
134 Ветка препроцессора — #ifdef BOOST_MSVC
135   Операция — #pragma warning(push)
143 Вызывает BOOST_IF_CONSTEXPR(std::numeric_limits<number<From> >::radix != 2)
145 Записывает в to значение from.str(0, std::ios_base::fmtflags()).c_str()
146 Завершает вызов без значения
148 Операция — else { using ui_type = typename canonical<unsigned char, To>::type
152 Объявляет — using default_ops::eval_add;
153 Объявляет — using default_ops::eval_convert_to;
154 Объявляет — using default_ops::eval_fpclassify;
155 Объявляет — using default_ops::eval_get_sign;
156 Объявляет — using default_ops::eval_is_zero;
157 Объявляет — using default_ops::eval_subtract;
162 Объявляет — int c = eval_fpclassify(from);
164 Если (c == static_cast<int>(FP_ZERO))
166   Записывает в to значение ui_type(0)
167   Завершает вызов без значения
169 Иначе
169   Если (c == static_cast<int>(FP_NAN))
171     Записывает в to значение static_cast<const char*>("nan")
172     Завершает вызов без значения
174   Иначе
174     Если (c == static_cast<int>(FP_INFINITE))
176       Записывает в to значение static_cast<const char*>("inf")
177       Если (eval_get_sign(from) < 0)
178         Вызывает to.negate()
179       Завершает вызов без значения
182 Объявляет — typename From::exponent_type e;
183 Объявляет — From f, term;
184 Записывает в to значение ui_type(0)
186 Вызывает eval_frexp(f, from, &e)
188 Объявляет — constexpr int shift = std::numeric_limits<std::intmax_t>::digits - 1;
190 Цикл с условием — while (!eval_is_zero(f))
193   Вызывает eval_ldexp(f, f, shift)
194   Вызывает eval_floor(term, f)
195   Обновляет e операцией -= с shift
196   Вызывает eval_ldexp(to, to, shift)
197   Объявляет — typename boost::multiprecision::detail::canonical<std::intmax_t, To>::type ll;
198   Вызывает eval_convert_to(&ll, term)
199   Вызывает eval_add(to, ll)
200   Вызывает eval_subtract(f, term)
202 Операция — using to_exponent = typename To::exponent_type;
203 Если (e > (std::numeric_limits<to_exponent>::max)())
205   Записывает в to значение static_cast<const char*>("inf")
206   Если (eval_get_sign(from) < 0)
207     Вызывает to.negate()
208   Завершает вызов без значения
210 Если (e < (std::numeric_limits<to_exponent>::min)())
212   Записывает в to значение ui_type(0)
213   Если (eval_get_sign(from) < 0)
214     Вызывает to.negate()
215   Завершает вызов без значения
217 Вызывает eval_ldexp(to, to, static_cast<to_exponent>(e))
```

<a id="sym-1701538"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 225 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_rational> &)
```

AST · строки 225–233

```
227 Операция — using to_component_type = typename component_type<number<To> >::type;
229 Объявляет — number<From> t(from);
230 Объявляет — to_component_type n(numerator(t)), d(denominator(t));
231 Объявляет — using default_ops::assign_components;
232 Вызывает assign_components(to, n.backend(), d.backend())
```

<a id="sym-1701539"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 236 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_integer> &)
```

AST · строки 236–244

```
238 Операция — using to_component_type = typename component_type<number<To> >::type;
240 Объявляет — number<From> t(from);
241 Объявляет — to_component_type n(t), d(1);
242 Объявляет — using default_ops::assign_components;
243 Вызывает assign_components(to, n.backend(), d.backend())
```

<a id="sym-1701540"></a>

## boost::multiprecision::detail::make_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 247 · function

```
std::enable_if<is_signed_number<LargeInteger>::value>::type boost::multiprecision::detail::make_positive(LargeInteger & val)
```

AST · строки 247–251

```
249 Если (val.sign() < 0)
250   Записывает в val значение -val
```

<a id="sym-1701541"></a>

## boost::multiprecision::detail::make_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 253 · function

```
std::enable_if<!is_signed_number<LargeInteger>::value>::type boost::multiprecision::detail::make_positive(LargeInteger &)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1701542"></a>

## boost::multiprecision::detail::safe_convert_to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 256 · function

```
R boost::multiprecision::detail::safe_convert_to_float(const LargeInteger & i)
```

AST с фрагментами · строки 256–289

```
258 Если (!i)
259   Возвращает R(0)
260 Вложенное определение — BOOST_IF_CONSTEXPR(std::numeric_limits<R>::is_specialized && std::numeric_limits<R>::max_exponent)
288 Возвращает i.template convert_to<R>()
```

<a id="sym-1701543"></a>

## boost::multiprecision::detail::generic_convert_rational_to_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 293 · function

```
std::enable_if<!(is_number<To>::value||std::is_floating_point<To>::value)>::type boost::multiprecision::detail::generic_convert_rational_to_float_imp(To & result,const Integer & n,const Integer & d,const std::integral_constant<bool,true> &)
```

AST · строки 293–303

```
300 Объявляет — using default_ops::eval_divide;
301 Объявляет — number<To> fn(safe_convert_to_float<number<To> >(n)), fd(safe_convert_to_float<number<To> >(d));
302 Вызывает eval_divide(result, fn.backend(), fd.backend())
```

<a id="sym-1701544"></a>

## boost::multiprecision::detail::generic_convert_rational_to_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 306 · function

```
std::enable_if<is_number<To>::value||std::is_floating_point<To>::value>::type boost::multiprecision::detail::generic_convert_rational_to_float_imp(To & result,const Integer & n,const Integer & d,const std::integral_constant<bool,true> &)
```

AST · строки 306–316

```
313 Объявляет — To fd(safe_convert_to_float<To>(d));
314 Записывает в result значение safe_convert_to_float<To>(n)
315 Обновляет result операцией /= с fd
```

<a id="sym-1701545"></a>

## boost::multiprecision::detail::generic_convert_rational_to_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 320 · function

```
std::enable_if<is_number<To>::value||std::is_floating_point<To>::value>::type boost::multiprecision::detail::generic_convert_rational_to_float_imp(To & result,Integer & num,Integer & denom,const std::integral_constant<bool,false> &)
```

AST · строки 320–378

```
327 Если (num == 0)
329   Записывает в result значение 0
330   Завершает вызов без значения
332 Объявляет — bool s = false;
333 Если (num < 0)
335   Записывает в s значение true
336   Записывает в num значение -num
338 Объявляет — std::ptrdiff_t denom_bits = msb(denom);
339 Объявляет — std::ptrdiff_t shift = std::numeric_limits<To>::digits + denom_bits - msb(num);
340 Если (shift > 0)
341   Обновляет num операцией <<= с shift
342 Иначе
342   Если (shift < 0)
343     Обновляет denom операцией <<= с boost::multiprecision::detail::unsigned_abs(shift)
344 Объявляет — Integer q, r;
345 Вызывает divide_qr(num, denom, q, r)
346 Объявляет — std::ptrdiff_t q_bits = msb(q);
347 Если (q_bits == std::numeric_limits<To>::digits - 1)
352   Обновляет r операцией <<= с 1
353   Объявляет — int c = r.compare(denom);
354   Если (c > 0)
355     Операция — ++q
356   Иначе
356     Если ((c == 0) && (q & 1u))
358       Операция — ++q
361 Иначе
363   Вызывает BOOST_MP_ASSERT(q_bits == std::numeric_limits<To>::digits)
367   Если (q & 1u)
369     Если (r || (q & 2u))
370       Операция — ++q
373 Объявляет — using std::ldexp;
374 Записывает в result значение do_cast<To>(q)
375 Записывает в result значение ldexp(result, static_cast<int>(-shift))
376 Если (s)
377   Записывает в result значение -result
```

<a id="sym-1701546"></a>

## boost::multiprecision::detail::generic_convert_rational_to_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 381 · function

```
std::enable_if<!(is_number<To>::value||std::is_floating_point<To>::value)>::type boost::multiprecision::detail::generic_convert_rational_to_float_imp(To & result,Integer & num,Integer & denom,const std::integral_constant<bool,false> & tag)
```

AST · строки 381–386

```
383 Объявляет — number<To> t;
384 Вызывает generic_convert_rational_to_float_imp(t, num, denom, tag)
385 Записывает в result значение t.backend()
```

<a id="sym-1701547"></a>

## boost::multiprecision::detail::generic_convert_rational_to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 389 · function

```
void boost::multiprecision::detail::generic_convert_rational_to_float(To & result,const From & f)
```

AST · строки 389–405

```
398 Операция — using actual_from_type = typename std::conditional<is_number<From>::value, From, number<From> >::type ;
399 Операция — using actual_to_type = typename std::conditional<is_number<To>::value || std::is_floating_point<To>::value, To, number<To> >::type ;
400 Операция — using integer_type = typename component_type<actual_from_type>::type ;
401 Операция — using dispatch_tag = std::integral_constant<bool, !std::numeric_limits<integer_type>::is_specialized || std::numeric_limits<integer_type>::is_bounded || !std::numeric_limits<actual_to_type>::is_specialized || !std::numeric_limits<actual_to_type>::is_bounded || (std::numeric_limits<actual_to_type>::radix != 2)>;
403 Объявляет — integer_type n(numerator(static_cast<actual_from_type>(f))), d(denominator(static_cast<actual_from_type>(f)));
404 Вызывает generic_convert_rational_to_float_imp(result, n, d, dispatch_tag())
```

<a id="sym-1701548"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 408 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_rational> &)
```

Передаёт управление generic_convert_rational_to_float с аргументами to, from. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает generic_convert_rational_to_float(to, from)
```

<a id="sym-1701549"></a>

## boost::multiprecision::detail::generic_interconvert_float2rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 414 · function

```
void boost::multiprecision::detail::generic_interconvert_float2rational(To & to,const From & from,const std::integral_constant<int,2> &)
```

AST · строки 414–439

```
416 Объявляет — using std::ldexp;
417 Объявляет — using std::frexp;
418 Операция — using ui_type = typename std::tuple_element<0, typename To::unsigned_types>::type;
419 Объявляет — constexpr int shift = std::numeric_limits<long long>::digits;
420 Объявляет — typename From::exponent_type e;
421 Объявляет — typename component_type<number<To>>::type num, denom;
422 Объявляет — number<From> val(from);
423 Записывает в val значение frexp(val, &e)
424 Цикл с условием — while (val)
426   Записывает в val значение ldexp(val, shift)
427   Обновляет e операцией -= с shift
428   Объявляет — long long ll = boost::multiprecision::detail::lltrunc(val);
429   Обновляет val операцией -= с ll
430   Обновляет num операцией <<= с shift
431   Обновляет num операцией += с ll
433 Записывает в denom значение ui_type(1u)
434 Если (e < 0)
435   Обновляет denom операцией <<= с -e
436 Иначе
436   Если (e > 0)
437     Обновляет num операцией <<= с e
438 Вызывает assign_components(to, num.backend(), denom.backend())
```

<a id="sym-1701550"></a>

## boost::multiprecision::detail::generic_interconvert_float2rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 442 · function

```
void boost::multiprecision::detail::generic_interconvert_float2rational(To & to,const From & from,const std::integral_constant<int,Radix> &)
```

AST · строки 442–484

```
444 Объявляет — using std::ilogb;
445 Объявляет — using std::scalbn;
446 Объявляет — using std::pow;
447 Объявляет — using std::abs;
453 Операция — using ui_type = typename std::tuple_element<0, typename To::unsigned_types>::type;
454 Объявляет — typename From::exponent_type e;
455 Объявляет — typename component_type<number<To>>::type num, denom;
456 Объявляет — number<From> val(from);
458 Если (!val)
460   Записывает в to значение ui_type(0u)
461   Завершает вызов без значения
464 Записывает в e значение ilogb(val)
465 Записывает в val значение scalbn(val, -e)
466 Цикл с условием — while (val)
468   Объявляет — long long ll = boost::multiprecision::detail::lltrunc(val);
469   Обновляет val операцией -= с ll
470   Записывает в val значение scalbn(val, 1)
471   Обновляет num операцией *= с Radix
472   Обновляет num операцией += с ll
473   Операция — --e
475 Операция — ++e
476 Записывает в denom значение ui_type(Radix)
477 Записывает в denom значение pow(denom, abs(e))
478 Если (e > 0)
480   Обновляет num операцией *= с denom
481   Записывает в denom значение 1
483 Вызывает assign_components(to, num.backend(), denom.backend())
```

<a id="sym-1701551"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 487 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_floating_point> &)
```

AST · строки 487–490

```
489 Вызывает generic_interconvert_float2rational(to, from, std::integral_constant<int, std::numeric_limits<number<From> >::is_specialized ? std::numeric_limits<number<From> >::radix : 2>())
```

<a id="sym-1701552"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 493 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_integer> &,const std::integral_constant<int,number_kind_rational> &)
```

AST · строки 493–498

```
495 Объявляет — number<From> t(from);
496 Объявляет — number<To> result(numerator(t) / denominator(t));
497 Записывает в to значение result.backend()
```

<a id="sym-1701553"></a>

## boost::multiprecision::detail::generic_interconvert_float2int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 501 · function

```
void boost::multiprecision::detail::generic_interconvert_float2int(To & to,const From & from,const std::integral_constant<int,2> &)
```

AST · строки 501–531

```
503 Объявляет — using std::frexp;
504 Объявляет — using std::ldexp;
506 Операция — using exponent_type = typename From::exponent_type;
507 Объявляет — constexpr exponent_type shift = std::numeric_limits<long long>::digits;
508 Объявляет — exponent_type e;
509 Объявляет — number<To> num(0u);
510 Объявляет — number<From> val(from);
511 Записывает в val значение frexp(val, &e)
512 Объявляет — bool neg = false;
513 Если (val.sign() < 0)
515   Вызывает val.backend().negate()
516   Записывает в neg значение true
518 Цикл с условием — while (e > 0)
520   Объявляет — exponent_type s = (std::min)(e, shift);
521   Записывает в val значение ldexp(val, s)
522   Обновляет e операцией -= с s
523   Объявляет — long long ll = boost::multiprecision::detail::lltrunc(val);
524   Обновляет val операцией -= с ll
525   Обновляет num операцией <<= с s
526   Обновляет num операцией += с ll
528 Записывает в to значение num.backend()
529 Если (neg)
530   Вызывает to.negate()
```

<a id="sym-1701554"></a>

## boost::multiprecision::detail::generic_interconvert_float2int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 534 · function

```
void boost::multiprecision::detail::generic_interconvert_float2int(To & to,const From & from,const std::integral_constant<int,Radix> &)
```

AST · строки 534–558

```
536 Объявляет — using std::ilogb;
537 Объявляет — using std::scalbn;
543 Объявляет — typename From::exponent_type e;
544 Объявляет — number<To> num(0u);
545 Объявляет — number<From> val(from);
546 Записывает в e значение ilogb(val)
547 Записывает в val значение scalbn(val, -e)
548 Цикл с условием — while (e >= 0)
550   Объявляет — long long ll = boost::multiprecision::detail::lltrunc(val);
551   Обновляет val операцией -= с ll
552   Записывает в val значение scalbn(val, 1)
553   Обновляет num операцией *= с Radix
554   Обновляет num операцией += с ll
555   Операция — --e
557 Записывает в to значение num.backend()
```

<a id="sym-1701555"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 561 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_integer> &,const std::integral_constant<int,number_kind_floating_point> &)
```

AST · строки 561–564

```
563 Вызывает generic_interconvert_float2int(to, from, std::integral_constant<int, (std::numeric_limits<number<From> >::is_specialized ? std::numeric_limits<number<From> >::radix : 2)>())
```

<a id="sym-1701556"></a>

## boost::multiprecision::detail::generic_interconvert_complex_to_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 567 · function

```
void boost::multiprecision::detail::generic_interconvert_complex_to_scalar(To & to,const From & from,const std::integral_constant<bool,true> &,const tag &)
```

AST · строки 567–576

```
570 Вызывает eval_real(to, from)
572 Объявляет — To im;
573 Вызывает eval_imag(im, from)
574 Если (!eval_is_zero(im))
575   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
```

<a id="sym-1701557"></a>

## boost::multiprecision::detail::generic_interconvert_complex_to_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 578 · function

```
void boost::multiprecision::detail::generic_interconvert_complex_to_scalar(To & to,const From & from,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &)
```

AST · строки 578–589

```
580 Операция — using component_number = typename component_type<number<From> >::type;
581 Операция — using component_backend = typename component_number::backend_type ;
585 Объявляет — scoped_precision_options<component_number> scope(from);
586 Объявляет — component_backend r;
587 Вызывает generic_interconvert_complex_to_scalar(r, from, std::integral_constant<bool, true>(), std::integral_constant<bool, true>())
588 Записывает в to значение r
```

<a id="sym-1701558"></a>

## boost::multiprecision::detail::generic_interconvert_complex_to_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 591 · function

```
void boost::multiprecision::detail::generic_interconvert_complex_to_scalar(To & to,const From & from,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &)
```

AST · строки 591–602

```
593 Операция — using component_number = typename component_type<number<From> >::type;
594 Операция — using component_backend = typename component_number::backend_type;
598 Объявляет — scoped_precision_options<component_number> scope(from);
599 Объявляет — component_backend r;
600 Вызывает generic_interconvert_complex_to_scalar(r, from, std::integral_constant<bool, true>(), std::integral_constant<bool, true>())
601 Вызывает generic_interconvert(to, r, std::integral_constant<int, number_category<To>::value>(), std::integral_constant<int, number_category<component_backend>::value>())
```

<a id="sym-1701559"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 605 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_floating_point> &,const std::integral_constant<int,number_kind_complex> &)
```

AST · строки 605–611

```
607 Операция — using component_number = typename component_type<number<From> >::type;
608 Операция — using component_backend = typename component_number::backend_type ;
610 Вызывает generic_interconvert_complex_to_scalar(to, from, std::integral_constant<bool, std::is_same<component_backend, To>::value>(), std::integral_constant<bool, std::is_constructible<To, const component_backend&>::value>())
```

<a id="sym-1701560"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 613 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_integer> &,const std::integral_constant<int,number_kind_complex> &)
```

AST · строки 613–619

```
615 Операция — using component_number = typename component_type<number<From> >::type;
616 Операция — using component_backend = typename component_number::backend_type ;
618 Вызывает generic_interconvert_complex_to_scalar(to, from, std::integral_constant<bool, std::is_same<component_backend, To>::value>(), std::integral_constant<bool, std::is_constructible<To, const component_backend&>::value>())
```

<a id="sym-1701561"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 621 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_rational> &,const std::integral_constant<int,number_kind_complex> &)
```

AST · строки 621–627

```
623 Операция — using component_number = typename component_type<number<From> >::type;
624 Операция — using component_backend = typename component_number::backend_type ;
626 Вызывает generic_interconvert_complex_to_scalar(to, from, std::integral_constant<bool, std::is_same<component_backend, To>::value>(), std::integral_constant<bool, std::is_constructible<To, const component_backend&>::value>())
```

<a id="sym-1701562"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 629 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_complex> &,const std::integral_constant<int,number_kind_integer> &)
```

AST · строки 629–642

```
631 Операция — using component_number = typename component_type<number<To> >::type;
633 Объявляет — scoped_source_precision<number<From> > scope1;
634 Объявляет — scoped_precision_options<component_number> scope2(number<To>::thread_default_precision(), number<To>::thread_default_variable_precision_options());
635 Операция — (void)scope1
636 Операция — (void)scope2
638 Объявляет — number<From> f(from);
639 Объявляет — component_number scalar(f);
640 Объявляет — number<To> result(scalar);
641 Записывает в to значение result.backend()
```

<a id="sym-1701563"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 644 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_complex> &,const std::integral_constant<int,number_kind_rational> &)
```

AST · строки 644–657

```
646 Операция — using component_number = typename component_type<number<To> >::type;
648 Объявляет — scoped_source_precision<number<From> > scope1;
649 Объявляет — scoped_precision_options<component_number> scope2(number<To>::thread_default_precision(), number<To>::thread_default_variable_precision_options());
650 Операция — (void)scope1
651 Операция — (void)scope2
653 Объявляет — number<From> f(from);
654 Объявляет — component_number scalar(f);
655 Объявляет — number<To> result(scalar);
656 Записывает в to значение result.backend()
```

<a id="sym-1701564"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 659 · function

```
void boost::multiprecision::detail::generic_interconvert(To & to,const From & from,const std::integral_constant<int,number_kind_complex> &,const std::integral_constant<int,number_kind_floating_point> &)
```

AST · строки 659–672

```
661 Операция — using component_number = typename component_type<number<To> >::type;
663 Объявляет — scoped_source_precision<number<From> > scope1;
664 Объявляет — scoped_precision_options<component_number> scope2(number<To>::thread_default_precision(), number<To>::thread_default_variable_precision_options());
665 Операция — (void)scope1
666 Операция — (void)scope2
668 Объявляет — number<From> f(from);
669 Объявляет — component_number scalar(f);
670 Объявляет — number<To> result(scalar);
671 Записывает в to значение result.backend()
```

<a id="sym-1701565"></a>

## boost::multiprecision::detail::generic_interconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/generic_interconvert.hpp, строка 674 · function

```
void boost::multiprecision::detail::generic_interconvert(To &,const From &,const std::integral_constant<int,Tag1> &,const std::integral_constant<int,Tag2> &)
```

AST · строки 674–677

```
676 Операция — static_assert(sizeof(To) == 0, "Sorry, you asked for a conversion bewteen types that hasn't been implemented yet!!");
```

<a id="sym-1701566"></a>

## boost::multiprecision::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 16 · function

```
std::size_t boost::multiprecision::detail::hash_value(const T & v)
```

AST · строки 16–20

```
18 Объявляет — std::hash<T> hasher;
19 Возвращает hasher(v)
```

<a id="sym-1701567"></a>

## boost::multiprecision::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 24 · prototype

```
std::size_t boost::multiprecision::detail::hash_value(const uint128_type & val)
```

[Разбор связанной реализации](symbols-1702.md#sym-1701571)

<a id="sym-1701568"></a>

## boost::multiprecision::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 26 · function

```
std::size_t boost::multiprecision::detail::hash_value(const int128_type & val)
```

AST · строки 26–29

```
28 Возвращает hash_value(static_cast<uint128_type>(val))
```

<a id="sym-1701569"></a>

## boost::multiprecision::detail::hash_combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 33 · function

```
void boost::multiprecision::detail::hash_combine(std::size_t &)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1701570"></a>

## boost::multiprecision::detail::hash_combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 36 · function

```
void boost::multiprecision::detail::hash_combine(std::size_t & seed,const T & v,Args...args)
```

AST · строки 36–41

```
38 Объявляет — constexpr std::size_t adder = 0x9e3779b9;
39 Записывает в seed значение seed ^ (hash_value(v) + adder + (seed<<6) + (seed>>2))
40 Вызывает hash_combine(seed, args...)
```

<a id="sym-1701571"></a>

## boost::multiprecision::detail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/hash.hpp, строка 45 · function

```
std::size_t boost::multiprecision::detail::hash_value(const uint128_type & val)
```

AST · строки 45–50

```
47 Объявляет — std::size_t result = static_cast<std::size_t>(val);
48 Вызывает hash_combine(result, static_cast<std::size_t>(val >> 64))
49 Возвращает result
```

<a id="sym-1701572"></a>

## boost::multiprecision::default_ops::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 17 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_qr(const Backend & x,const Backend & y,Backend & q,Backend & r)
```

AST · строки 17–21

```
19 Вызывает eval_divide(q, x, y)
20 Вызывает eval_modulus(r, x, y)
```

<a id="sym-1701573"></a>

## boost::multiprecision::default_ops::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 24 · function

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::default_ops::eval_integer_modulus(const Backend & x,Integer val)
```

AST с фрагментами · строки 24–35

```
26 Объявляет — BOOST_MP_USING_ABS using default_ops::eval_convert_to;
28 Объявляет — using default_ops::eval_modulus;
29 Операция — using int_type = typename boost::multiprecision::detail::canonical<Integer, Backend>::type;
30 Объявляет — Backend t;
31 Вызывает eval_modulus(t, x, static_cast<int_type>(val))
32 Объявляет — Integer result(0);
33 Вызывает eval_convert_to(&result, t)
34 Возвращает abs(result)
```

<a id="sym-1701574"></a>

## boost::multiprecision::default_ops::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 38 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_gcd(B & result,const B & a,const B & b)
```

AST · строки 38–96

```
40 Объявляет — using default_ops::eval_get_sign;
41 Объявляет — using default_ops::eval_is_zero;
42 Объявляет — using default_ops::eval_lsb;
44 Объявляет — std::ptrdiff_t shift(0);
46 Объявляет — B u(a), v(b);
48 Объявляет — int s = eval_get_sign(u);
51 Если (s < 0)
53   Вызывает u.negate()
55 Иначе
55   Если (s == 0)
57     Записывает в result значение v
58     Завершает вызов без значения
60 Записывает в s значение eval_get_sign(v)
61 Если (s < 0)
63   Вызывает v.negate()
65 Иначе
65   Если (s == 0)
67     Записывает в result значение u
68     Завершает вызов без значения
74 Объявляет — std::size_t us = eval_lsb(u);
75 Объявляет — std::size_t vs = eval_lsb(v);
76 Записывает в shift значение static_cast<std::ptrdiff_t>((std::min)(us, vs))
77 Вызывает eval_right_shift(u, us)
78 Вызывает eval_right_shift(v, vs)
80 Тело цикла — do
84   Записывает в s значение u.compare(v)
85   Если (s > 0)
86     Вызывает u.swap(v)
87   Если (s == 0)
88     Выходит из ближайшего цикла или switch — break;
89   Вызывает eval_subtract(v, u)
90   Записывает в vs значение eval_lsb(v)
91   Вызывает eval_right_shift(v, vs)
80 Условие продолжения — (true)
94 Записывает в result значение u
95 Вызывает eval_left_shift(result, shift)
```

<a id="sym-1701575"></a>

## boost::multiprecision::default_ops::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 99 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_lcm(B & result,const B & a,const B & b)
```

AST · строки 99–116

```
101 Операция — using ui_type = typename std::tuple_element<0, typename B::unsigned_types>::type;
102 Объявляет — B t;
103 Вызывает eval_gcd(t, a, b)
105 Если (eval_is_zero(t))
107   Записывает в result значение static_cast<ui_type>(0)
109 Иначе
111   Вызывает eval_divide(result, a, t)
112   Вызывает eval_multiply(result, b)
114 Если (eval_get_sign(result) < 0)
115   Вызывает result.negate()
```

<a id="sym-1701576"></a>

## boost::multiprecision::divide_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 122 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer>::type boost::multiprecision::divide_qr(const number<Backend,ExpressionTemplates> & x,const number<Backend,ExpressionTemplates> & y,number<Backend,ExpressionTemplates> & q,number<Backend,ExpressionTemplates> & r)
```

AST · строки 122–127

```
125 Объявляет — using default_ops::eval_qr;
126 Вызывает eval_qr(x.backend(), y.backend(), q.backend(), r.backend())
```

<a id="sym-1701577"></a>

## boost::multiprecision::divide_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 131 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer>::type boost::multiprecision::divide_qr(const number<Backend,ExpressionTemplates> & x,const multiprecision::detail::expression<tag,A1,A2,A3,A4> & y,number<Backend,ExpressionTemplates> & q,number<Backend,ExpressionTemplates> & r)
```

AST · строки 131–135

```
134 Вызывает divide_qr(x, number<Backend, ExpressionTemplates>(y), q, r)
```

<a id="sym-1701578"></a>

## boost::multiprecision::divide_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 139 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer>::type boost::multiprecision::divide_qr(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x,const number<Backend,ExpressionTemplates> & y,number<Backend,ExpressionTemplates> & q,number<Backend,ExpressionTemplates> & r)
```

AST · строки 139–143

```
142 Вызывает divide_qr(number<Backend, ExpressionTemplates>(x), y, q, r)
```

<a id="sym-1701579"></a>

## boost::multiprecision::divide_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 147 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer>::type boost::multiprecision::divide_qr(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x,const multiprecision::detail::expression<tagb,A1b,A2b,A3b,A4b> & y,number<Backend,ExpressionTemplates> & q,number<Backend,ExpressionTemplates> & r)
```

AST · строки 147–151

```
150 Вызывает divide_qr(number<Backend, ExpressionTemplates>(x), number<Backend, ExpressionTemplates>(y), q, r)
```

<a id="sym-1701580"></a>

## boost::multiprecision::integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 155 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value && (number_category<Backend>::value==number_kind_integer),Integer>::type boost::multiprecision::integer_modulus(const number<Backend,ExpressionTemplates> & x,Integer val)
```

AST · строки 155–159

```
157 Объявляет — using default_ops::eval_integer_modulus;
158 Возвращает eval_integer_modulus(x.backend(), val)
```

<a id="sym-1701581"></a>

## boost::multiprecision::integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 163 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value && (number_category<typename multiprecision::detail::expression<tag,A1,A2,A3,A4>::result_type>::value==number_kind_integer),Integer>::type boost::multiprecision::integer_modulus(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x,Integer val)
```

AST · строки 163–167

```
165 Операция — using result_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
166 Возвращает integer_modulus(result_type(x), val)
```

<a id="sym-1701582"></a>

## boost::multiprecision::lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 171 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,std::size_t>::type boost::multiprecision::lsb(const number<Backend,ExpressionTemplates> & x)
```

AST · строки 171–175

```
173 Объявляет — using default_ops::eval_lsb;
174 Возвращает eval_lsb(x.backend())
```

<a id="sym-1701583"></a>

## boost::multiprecision::lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 179 · function

```
boost::multiprecision::lsb(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x)
```

AST · строки 179–185

```
181 Операция — using number_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
182 Объявляет — number_type n(x);
183 Объявляет — using default_ops::eval_lsb;
184 Возвращает eval_lsb(n.backend())
```

<a id="sym-1701584"></a>

## boost::multiprecision::msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 189 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,std::size_t>::type boost::multiprecision::msb(const number<Backend,ExpressionTemplates> & x)
```

AST · строки 189–193

```
191 Объявляет — using default_ops::eval_msb;
192 Возвращает eval_msb(x.backend())
```

<a id="sym-1701585"></a>

## boost::multiprecision::msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 197 · function

```
boost::multiprecision::msb(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x)
```

AST · строки 197–203

```
199 Операция — using number_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
200 Объявляет — number_type n(x);
201 Объявляет — using default_ops::eval_msb;
202 Возвращает eval_msb(n.backend())
```

<a id="sym-1701586"></a>

## boost::multiprecision::bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 207 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,bool>::type boost::multiprecision::bit_test(const number<Backend,ExpressionTemplates> & x,std::size_t index)
```

AST · строки 207–211

```
209 Объявляет — using default_ops::eval_bit_test;
210 Возвращает eval_bit_test(x.backend(), index)
```

<a id="sym-1701587"></a>

## boost::multiprecision::bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 215 · function

```
boost::multiprecision::bit_test(const multiprecision::detail::expression<tag,A1,A2,A3,A4> & x,std::size_t index)
```

AST · строки 215–221

```
217 Операция — using number_type = typename multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
218 Объявляет — number_type n(x);
219 Объявляет — using default_ops::eval_bit_test;
220 Возвращает eval_bit_test(n.backend(), index)
```

<a id="sym-1701588"></a>

## boost::multiprecision::bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 225 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::bit_set(number<Backend,ExpressionTemplates> & x,std::size_t index)
```

AST · строки 225–230

```
227 Объявляет — using default_ops::eval_bit_set;
228 Вызывает eval_bit_set(x.backend(), index)
229 Возвращает x
```

<a id="sym-1701589"></a>

## boost::multiprecision::bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 234 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::bit_unset(number<Backend,ExpressionTemplates> & x,std::size_t index)
```

AST · строки 234–239

```
236 Объявляет — using default_ops::eval_bit_unset;
237 Вызывает eval_bit_unset(x.backend(), index)
238 Возвращает x
```

<a id="sym-1701590"></a>

## boost::multiprecision::bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 243 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Backend>::value==number_kind_integer,number<Backend,ExpressionTemplates> &>::type boost::multiprecision::bit_flip(number<Backend,ExpressionTemplates> & x,std::size_t index)
```

AST · строки 243–248

```
245 Объявляет — using default_ops::eval_bit_flip;
246 Вызывает eval_bit_flip(x.backend(), index)
247 Возвращает x
```

<a id="sym-1701591"></a>

## boost::multiprecision::default_ops::check_sign_of_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 267 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::check_sign_of_backend(const Backend & v,const std::integral_constant<bool,true>)
```

AST · строки 267–273

```
269 Если (eval_get_sign(v) < 0)
271   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
```

<a id="sym-1701592"></a>

## boost::multiprecision::default_ops::check_sign_of_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 275 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::check_sign_of_backend(const Backend &,const std::integral_constant<bool,false>)
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1701593"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 280 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,const Backend & p,const Backend & c)
```

AST · строки 280–309

```
282 Объявляет — using default_ops::eval_bit_test;
283 Объявляет — using default_ops::eval_get_sign;
284 Объявляет — using default_ops::eval_modulus;
285 Объявляет — using default_ops::eval_multiply;
286 Объявляет — using default_ops::eval_right_shift;
288 Операция — using double_type = typename double_precision_type<Backend>::type ;
289 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned char, double_type>::type;
291 Вызывает check_sign_of_backend(p, std::integral_constant<bool, std::numeric_limits<number<Backend> >::is_signed>())
293 Объявляет — double_type x, y(a), b(p), t;
294 Записывает в x значение ui_type(1u)
296 Цикл с условием — while (eval_get_sign(b) > 0)
298   Если (eval_bit_test(b, 0))
300     Вызывает eval_multiply(t, x, y)
301     Вызывает eval_modulus(x, t, c)
303   Вызывает eval_multiply(t, y, y)
304   Вызывает eval_modulus(y, t, c)
305   Вызывает eval_right_shift(b, ui_type(1))
307 Объявляет — Backend x2(x);
308 Вызывает eval_modulus(result, x2, c)
```

<a id="sym-1701594"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 312 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,const Backend & p,Integer c)
```

AST · строки 312–348

```
314 Операция — using double_type = typename double_precision_type<Backend>::type ;
315 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned char, double_type>::type;
316 Операция — using i1_type = typename boost::multiprecision::detail::canonical<Integer, double_type>::type ;
317 Операция — using i2_type = typename boost::multiprecision::detail::canonical<Integer, Backend>::type ;
319 Объявляет — using default_ops::eval_bit_test;
320 Объявляет — using default_ops::eval_get_sign;
321 Объявляет — using default_ops::eval_modulus;
322 Объявляет — using default_ops::eval_multiply;
323 Объявляет — using default_ops::eval_right_shift;
325 Вызывает check_sign_of_backend(p, std::integral_constant<bool, std::numeric_limits<number<Backend> >::is_signed>())
327 Если (eval_get_sign(p) < 0)
329   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
332 Объявляет — double_type x, y(a), b(p), t;
333 Записывает в x значение ui_type(1u)
335 Цикл с условием — while (eval_get_sign(b) > 0)
337   Если (eval_bit_test(b, 0))
339     Вызывает eval_multiply(t, x, y)
340     Вызывает eval_modulus(x, t, static_cast<i1_type>(c))
342   Вызывает eval_multiply(t, y, y)
343   Вызывает eval_modulus(y, t, static_cast<i1_type>(c))
344   Вызывает eval_right_shift(b, ui_type(1))
346 Объявляет — Backend x2(x);
347 Вызывает eval_modulus(result, x2, static_cast<i2_type>(c))
```

<a id="sym-1701595"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 351 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_unsigned<Integer>::value>::type boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,Integer b,const Backend & c)
```

Границы Ctags · строки 351–378

```
353 Операция — using double_type = typename double_precision_type<Backend>::type ;
354 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned char, double_type>::type;
356 Объявляет — using default_ops::eval_bit_test;
357 Объявляет — using default_ops::eval_get_sign;
358 Объявляет — using default_ops::eval_modulus;
359 Объявляет — using default_ops::eval_multiply;
360 Объявляет — using default_ops::eval_right_shift;
362 Объявляет — double_type x, y(a), t;
363 Записывает в x значение ui_type(1u)
365 Цикл с условием — while (b > 0)
367   Если (b & 1)
369     Вызывает eval_multiply(t, x, y)
370     Вызывает eval_modulus(x, t, c)
372   Вызывает eval_multiply(t, y, y)
373   Вызывает eval_modulus(y, t, c)
374   Обновляет b операцией >>= с 1
376 Объявляет — Backend x2(x);
377 Вызывает eval_modulus(result, x2, c)
```

<a id="sym-1701596"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 381 · function

```
boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,Integer b,const Backend & c)
```

Границы Ctags · строки 381–388

```
383 Если (b < 0)
385   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
387 Вызывает eval_powm(result, a, static_cast<typename boost::multiprecision::detail::make_unsigned<Integer>::type>(b), c)
```

<a id="sym-1701597"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 391 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_unsigned<Integer1>::value>::type boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,Integer1 b,Integer2 c)
```

Границы Ctags · строки 391–420

```
393 Операция — using double_type = typename double_precision_type<Backend>::type ;
394 Операция — using ui_type = typename boost::multiprecision::detail::canonical<unsigned char, double_type>::type;
395 Операция — using i1_type = typename boost::multiprecision::detail::canonical<Integer1, double_type>::type ;
396 Операция — using i2_type = typename boost::multiprecision::detail::canonical<Integer2, Backend>::type ;
398 Объявляет — using default_ops::eval_bit_test;
399 Объявляет — using default_ops::eval_get_sign;
400 Объявляет — using default_ops::eval_modulus;
401 Объявляет — using default_ops::eval_multiply;
402 Объявляет — using default_ops::eval_right_shift;
404 Объявляет — double_type x, y(a), t;
405 Записывает в x значение ui_type(1u)
407 Цикл с условием — while (b > 0)
409   Если (b & 1)
411     Вызывает eval_multiply(t, x, y)
412     Вызывает eval_modulus(x, t, static_cast<i1_type>(c))
414   Вызывает eval_multiply(t, y, y)
415   Вызывает eval_modulus(y, t, static_cast<i1_type>(c))
416   Обновляет b операцией >>= с 1
418 Объявляет — Backend x2(x);
419 Вызывает eval_modulus(result, x2, static_cast<i2_type>(c))
```

<a id="sym-1701598"></a>

## boost::multiprecision::default_ops::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 423 · function

```
boost::multiprecision::default_ops::eval_powm(Backend & result,const Backend & a,Integer1 b,Integer2 c)
```

Границы Ctags · строки 423–430

```
425 Если (b < 0)
427   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
429 Вызывает eval_powm(result, a, static_cast<typename boost::multiprecision::detail::make_unsigned<Integer1>::type>(b), c)
```

<a id="sym-1701599"></a>

## boost::multiprecision::default_ops::powm_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 435 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::powm_func::operator ()(T & result,const T & b,const U & p,const V & m) const
```

Передаёт управление eval_powm с аргументами result, b, p, m. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает eval_powm(result, b, p, m)
```

<a id="sym-1701600"></a>

## boost::multiprecision::default_ops::powm_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 440 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::default_ops::powm_func::operator ()(R & result,const T & b,const U & p,const V & m) const
```

AST · строки 440–445

```
442 Объявляет — T temp;
443 Вызывает eval_powm(temp, b, p, m)
444 Записывает в result значение std::move(temp)
```

<a id="sym-1701601"></a>

## boost::multiprecision::powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/integer_ops.hpp, строка 466 · function

```
boost::multiprecision::powm(const T & b,const U & p,const V & mod)
```

AST · строки 466–470

```
468 Возвращает detail::expression<detail::function, default_ops::powm_func, T, U, V>( default_ops::powm_func(), b, p, mod)
```

<a id="sym-1701602"></a>

## boost::multiprecision::detail::itos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/itos.hpp, строка 16 · function

```
std::string boost::multiprecision::detail::itos(Integer val)
```

AST · строки 16–34

```
18 Если (!val)
18   Возвращает "0"
19 Объявляет — std::string result;
20 Объявляет — bool isneg = false;
21 Если (val < 0)
23   Записывает в val значение -val
24   Записывает в isneg значение true
26 Цикл с условием — while (val)
28   Вызывает result.insert(result.begin(), char('0' + (val % 10)))
29   Обновляет val операцией /= с 10
31 Если (isneg)
32   Вызывает result.insert(result.begin(), '-')
33 Возвращает result
```

<a id="sym-1701603"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 29 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(min)
```

Границы Ctags · строки 29–32

```
31 Возвращает a < b ? a : b
```

<a id="sym-1701604"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 34 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(min)
```

Границы Ctags · строки 34–40

```
36 Объявляет — number<Backend, et_on> t(b);
37 Если (a < t)
38   Возвращает a
39 Возвращает t
```

<a id="sym-1701605"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 42 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(min)
```

Границы Ctags · строки 42–48

```
44 Объявляет — number<Backend, et_on> t(a);
45 Если (t < b)
46   Возвращает t
47 Возвращает b
```

<a id="sym-1701606"></a>

## boost::multiprecision::detail::expression::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 50 · function

```
meta:typename boost::multiprecision::detail::expression::result_type(min)
```

Границы Ctags · строки 50–56

```
52 Объявляет — typename detail::expression<tag, A1, A2, A3, A4>::result_type t1(a), t2(b);
53 Если (t1 < t2)
54   Возвращает t1
55 Возвращает t2
```

<a id="sym-1701607"></a>

## boost::multiprecision::detail::expression::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 58 · function

```
meta:typename boost::multiprecision::detail::expression::result_type(min)
```

Границы Ctags · строки 58–64

```
60 Объявляет — typename detail::expression<tag, A1, A2, A3, A4>::result_type t1(a), t2(b);
61 Если (t1 < t2)
62   Возвращает t1
63 Возвращает t2
```

<a id="sym-1701608"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 67 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(max)
```

Границы Ctags · строки 67–70

```
69 Возвращает a > b ? a : b
```

<a id="sym-1701609"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 72 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(max)
```

Границы Ctags · строки 72–78

```
74 Объявляет — number<Backend, et_on> t(b);
75 Если (a > t)
76   Возвращает a
77 Возвращает t
```

<a id="sym-1701610"></a>

## boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 80 · function

```
meta:typename boost::multiprecision::std::enable_if::multiprecision::detail::is_backend::value::type(max)
```

Границы Ctags · строки 80–86

```
82 Объявляет — number<Backend, et_on> t(a);
83 Если (t > b)
84   Возвращает t
85 Возвращает b
```

<a id="sym-1701611"></a>

## boost::multiprecision::detail::expression::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 88 · function

```
meta:typename boost::multiprecision::detail::expression::result_type(max)
```

Границы Ctags · строки 88–94

```
90 Объявляет — typename detail::expression<tag, A1, A2, A3, A4>::result_type t1(a), t2(b);
91 Если (t1 > t2)
92   Возвращает t1
93 Возвращает t2
```

<a id="sym-1701612"></a>

## boost::multiprecision::detail::expression::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/min_max.hpp, строка 96 · function

```
meta:typename boost::multiprecision::detail::expression::result_type(max)
```

Границы Ctags · строки 96–102

```
98 Объявляет — typename detail::expression<tag, A1, A2, A3, A4>::result_type t1(a), t2(b);
99 Если (t1 > t2)
100   Возвращает t1
101 Возвращает t2
```

<a id="sym-1701613"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 23 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator -(const number<B,et_off> & v)
```

AST · строки 23–30

```
25 Операция — static_assert(is_signed_number<B>::value, "Negating an unsigned type results in ill-defined behavior.");
26 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(v);
27 Объявляет — number<B, et_off> result(v);
28 Вызывает result.backend().negate()
29 Возвращает result
```

<a id="sym-1701614"></a>

## boost::multiprecision::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 32 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator ~(const number<B,et_off> & v)
```

AST · строки 32–38

```
34 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(v);
35 Объявляет — number<B, et_off> result;
36 Вызывает eval_complement(result.backend(), v.backend())
37 Возвращает result
```

<a id="sym-1701615"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 43 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator +(const number<B,et_off> & a,const number<B,et_off> & b)
```

AST · строки 43–50

```
45 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
46 Объявляет — number<B, et_off> result;
47 Объявляет — using default_ops::eval_add;
48 Вызывает eval_add(result.backend(), a.backend(), b.backend())
49 Возвращает result
```

<a id="sym-1701616"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 53 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator +(const number<B,et_off> & a,const V & b)
```

AST · строки 53–60

```
55 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
56 Объявляет — number<B, et_off> result;
57 Объявляет — using default_ops::eval_add;
58 Вызывает eval_add(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
59 Возвращает result
```

<a id="sym-1701617"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 63 · function

```
boost::multiprecision::operator +(const V & a,const number<B,et_off> & b)
```

AST · строки 63–70

```
65 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(b, a);
66 Объявляет — number<B, et_off> result;
67 Объявляет — using default_ops::eval_add;
68 Вызывает eval_add(result.backend(), b.backend(), number<B, et_off>::canonical_value(a))
69 Возвращает result
```

<a id="sym-1701618"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 75 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator -(const number<B,et_off> & a,const number<B,et_off> & b)
```

AST · строки 75–82

```
77 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
78 Объявляет — number<B, et_off> result;
79 Объявляет — using default_ops::eval_subtract;
80 Вызывает eval_subtract(result.backend(), a.backend(), b.backend())
81 Возвращает result
```

<a id="sym-1701619"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 85 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator -(const number<B,et_off> & a,const V & b)
```

AST · строки 85–92

```
87 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
88 Объявляет — number<B, et_off> result;
89 Объявляет — using default_ops::eval_subtract;
90 Вызывает eval_subtract(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
91 Возвращает result
```

<a id="sym-1701620"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 95 · function

```
boost::multiprecision::operator -(const V & a,const number<B,et_off> & b)
```

AST · строки 95–102

```
97 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(b, a);
98 Объявляет — number<B, et_off> result;
99 Объявляет — using default_ops::eval_subtract;
100 Вызывает eval_subtract(result.backend(), number<B, et_off>::canonical_value(a), b.backend())
101 Возвращает result
```

<a id="sym-1701621"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 107 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator *(const number<B,et_off> & a,const number<B,et_off> & b)
```

AST · строки 107–114

```
109 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
110 Объявляет — number<B, et_off> result;
111 Объявляет — using default_ops::eval_multiply;
112 Вызывает eval_multiply(result.backend(), a.backend(), b.backend())
113 Возвращает result
```

<a id="sym-1701622"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 117 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator *(const number<B,et_off> & a,const V & b)
```

AST · строки 117–124

```
119 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
120 Объявляет — number<B, et_off> result;
121 Объявляет — using default_ops::eval_multiply;
122 Вызывает eval_multiply(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
123 Возвращает result
```

<a id="sym-1701623"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 127 · function

```
boost::multiprecision::operator *(const V & a,const number<B,et_off> & b)
```

AST · строки 127–134

```
129 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(b, a);
130 Объявляет — number<B, et_off> result;
131 Объявляет — using default_ops::eval_multiply;
132 Вызывает eval_multiply(result.backend(), b.backend(), number<B, et_off>::canonical_value(a))
133 Возвращает result
```

<a id="sym-1701624"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 139 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator /(const number<B,et_off> & a,const number<B,et_off> & b)
```

AST · строки 139–146

```
141 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
142 Объявляет — number<B, et_off> result;
143 Объявляет — using default_ops::eval_divide;
144 Вызывает eval_divide(result.backend(), a.backend(), b.backend())
145 Возвращает result
```

<a id="sym-1701625"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 149 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator /(const number<B,et_off> & a,const V & b)
```

AST · строки 149–156

```
151 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
152 Объявляет — number<B, et_off> result;
153 Объявляет — using default_ops::eval_divide;
154 Вызывает eval_divide(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
155 Возвращает result
```

<a id="sym-1701626"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 159 · function

```
boost::multiprecision::operator /(const V & a,const number<B,et_off> & b)
```

AST · строки 159–166

```
161 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(b, a);
162 Объявляет — number<B, et_off> result;
163 Объявляет — using default_ops::eval_divide;
164 Вызывает eval_divide(result.backend(), number<B, et_off>::canonical_value(a), b.backend())
165 Возвращает result
```

<a id="sym-1701627"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 171 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator %(const number<B,et_off> & a,const number<B,et_off> & b)
```

Границы Ctags · строки 171–178

```
173 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
174 Объявляет — number<B, et_off> result;
175 Объявляет — using default_ops::eval_modulus;
176 Вызывает eval_modulus(result.backend(), a.backend(), b.backend())
177 Возвращает result
```

<a id="sym-1701628"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 181 · function

```
boost::multiprecision::operator %(const number<B,et_off> & a,const V & b)
```

AST · строки 181–188

```
183 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a);
184 Объявляет — number<B, et_off> result;
185 Объявляет — using default_ops::eval_modulus;
186 Вызывает eval_modulus(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
187 Возвращает result
```

<a id="sym-1701629"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 191 · function

```
boost::multiprecision::operator %(const V & a,const number<B,et_off> & b)
```

AST · строки 191–198

```
193 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(b);
194 Объявляет — number<B, et_off> result;
195 Объявляет — using default_ops::eval_modulus;
196 Вызывает eval_modulus(result.backend(), number<B, et_off>::canonical_value(a), b.backend())
197 Возвращает result
```

<a id="sym-1701630"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 203 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator |(const number<B,et_off> & a,const number<B,et_off> & b)
```

Границы Ctags · строки 203–209

```
205 Объявляет — number<B, et_off> result;
206 Объявляет — using default_ops::eval_bitwise_or;
207 Вызывает eval_bitwise_or(result.backend(), a.backend(), b.backend())
208 Возвращает result
```

<a id="sym-1701631"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 212 · function

```
boost::multiprecision::operator |(const number<B,et_off> & a,const V & b)
```

AST · строки 212–218

```
214 Объявляет — number<B, et_off> result;
215 Объявляет — using default_ops::eval_bitwise_or;
216 Вызывает eval_bitwise_or(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
217 Возвращает result
```

<a id="sym-1701632"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 221 · function

```
boost::multiprecision::operator |(const V & a,const number<B,et_off> & b)
```

AST · строки 221–227

```
223 Объявляет — number<B, et_off> result;
224 Объявляет — using default_ops::eval_bitwise_or;
225 Вызывает eval_bitwise_or(result.backend(), b.backend(), number<B, et_off>::canonical_value(a))
226 Возвращает result
```

<a id="sym-1701633"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 232 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator ^(const number<B,et_off> & a,const number<B,et_off> & b)
```

Границы Ctags · строки 232–238

```
234 Объявляет — number<B, et_off> result;
235 Объявляет — using default_ops::eval_bitwise_xor;
236 Вызывает eval_bitwise_xor(result.backend(), a.backend(), b.backend())
237 Возвращает result
```

<a id="sym-1701634"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 241 · function

```
boost::multiprecision::operator ^(const number<B,et_off> & a,const V & b)
```

AST · строки 241–247

```
243 Объявляет — number<B, et_off> result;
244 Объявляет — using default_ops::eval_bitwise_xor;
245 Вызывает eval_bitwise_xor(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
246 Возвращает result
```

<a id="sym-1701635"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 250 · function

```
boost::multiprecision::operator ^(const V & a,const number<B,et_off> & b)
```

AST · строки 250–256

```
252 Объявляет — number<B, et_off> result;
253 Объявляет — using default_ops::eval_bitwise_xor;
254 Вызывает eval_bitwise_xor(result.backend(), b.backend(), number<B, et_off>::canonical_value(a))
255 Возвращает result
```

<a id="sym-1701636"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 261 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator &(const number<B,et_off> & a,const number<B,et_off> & b)
```

Границы Ctags · строки 261–267

```
263 Объявляет — number<B, et_off> result;
264 Объявляет — using default_ops::eval_bitwise_and;
265 Вызывает eval_bitwise_and(result.backend(), a.backend(), b.backend())
266 Возвращает result
```

<a id="sym-1701637"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 270 · function

```
boost::multiprecision::operator &(const number<B,et_off> & a,const V & b)
```

AST · строки 270–276

```
272 Объявляет — number<B, et_off> result;
273 Объявляет — using default_ops::eval_bitwise_and;
274 Вызывает eval_bitwise_and(result.backend(), a.backend(), number<B, et_off>::canonical_value(b))
275 Возвращает result
```

<a id="sym-1701638"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 279 · function

```
boost::multiprecision::operator &(const V & a,const number<B,et_off> & b)
```

AST · строки 279–285

```
281 Объявляет — number<B, et_off> result;
282 Объявляет — using default_ops::eval_bitwise_and;
283 Вызывает eval_bitwise_and(result.backend(), b.backend(), number<B, et_off>::canonical_value(a))
284 Возвращает result
```

<a id="sym-1701639"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 291 · function

```
boost::multiprecision::operator <<(const number<B,et_off> & a,const I & b)
```

AST · строки 291–298

```
293 Объявляет — number<B, et_off> result(a);
294 Объявляет — using default_ops::eval_left_shift;
295 Вызывает detail::check_shift_range(b, std::integral_constant<bool, (sizeof(I) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<I>::value>())
296 Вызывает eval_left_shift(result.backend(), b)
297 Возвращает result
```

<a id="sym-1701640"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 301 · function

```
boost::multiprecision::operator >>(const number<B,et_off> & a,const I & b)
```

AST · строки 301–308

```
303 Объявляет — number<B, et_off> result(a);
304 Объявляет — using default_ops::eval_right_shift;
305 Вызывает detail::check_shift_range(b, std::integral_constant<bool, (sizeof(I) > sizeof(std::size_t))>(), std::integral_constant<bool, boost::multiprecision::detail::is_signed<I>::value>())
306 Вызывает eval_right_shift(result.backend(), b)
307 Возвращает result
```

<a id="sym-1701641"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 322 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator -(number<B,et_off> && v)
```

AST · строки 322–327

```
324 Операция — static_assert(is_signed_number<B>::value, "Negating an unsigned type results in ill-defined behavior.");
325 Вызывает v.backend().negate()
326 Возвращает std::move(v)
```

<a id="sym-1701642"></a>

## boost::multiprecision::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 329 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator ~(number<B,et_off> && v)
```

Границы Ctags · строки 329–333

```
331 Вызывает eval_complement(v.backend(), v.backend())
332 Возвращает std::move(v)
```

<a id="sym-1701643"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 338 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator +(number<B,et_off> && a,const number<B,et_off> & b)
```

AST · строки 338–344

```
340 Объявляет — using default_ops::eval_add;
341 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
342 Вызывает eval_add(a.backend(), b.backend())
343 Возвращает std::move(a)
```

<a id="sym-1701644"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 346 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator +(const number<B,et_off> & a,number<B,et_off> && b)
```

AST · строки 346–352

```
348 Объявляет — using default_ops::eval_add;
349 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
350 Вызывает eval_add(b.backend(), a.backend())
351 Возвращает std::move(b)
```

<a id="sym-1701645"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 354 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator +(number<B,et_off> && a,number<B,et_off> && b)
```

AST · строки 354–360

```
356 Объявляет — using default_ops::eval_add;
357 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
358 Вызывает eval_add(a.backend(), b.backend())
359 Возвращает std::move(a)
```

<a id="sym-1701646"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 363 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator +(number<B,et_off> && a,const V & b)
```

AST · строки 363–369

```
365 Объявляет — using default_ops::eval_add;
366 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
367 Вызывает eval_add(a.backend(), number<B, et_off>::canonical_value(b))
368 Возвращает std::move(a)
```

<a id="sym-1701647"></a>

## boost::multiprecision::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 372 · function

```
boost::multiprecision::operator +(const V & a,number<B,et_off> && b)
```

AST · строки 372–378

```
374 Объявляет — using default_ops::eval_add;
375 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
376 Вызывает eval_add(b.backend(), number<B, et_off>::canonical_value(a))
377 Возвращает std::move(b)
```

<a id="sym-1701648"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 383 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator -(number<B,et_off> && a,const number<B,et_off> & b)
```

AST · строки 383–389

```
385 Объявляет — using default_ops::eval_subtract;
386 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
387 Вызывает eval_subtract(a.backend(), b.backend())
388 Возвращает std::move(a)
```

<a id="sym-1701649"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 391 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_signed_number<B>::value,number<B,et_off>>::type boost::multiprecision::operator -(const number<B,et_off> & a,number<B,et_off> && b)
```

Границы Ctags · строки 391–398

```
393 Объявляет — using default_ops::eval_subtract;
394 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
395 Вызывает eval_subtract(b.backend(), a.backend())
396 Вызывает b.backend().negate()
397 Возвращает std::move(b)
```

<a id="sym-1701650"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 400 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator -(number<B,et_off> && a,number<B,et_off> && b)
```

AST · строки 400–406

```
402 Объявляет — using default_ops::eval_subtract;
403 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
404 Вызывает eval_subtract(a.backend(), b.backend())
405 Возвращает std::move(a)
```

<a id="sym-1701651"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 409 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator -(number<B,et_off> && a,const V & b)
```

AST · строки 409–415

```
411 Объявляет — using default_ops::eval_subtract;
412 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
413 Вызывает eval_subtract(a.backend(), number<B, et_off>::canonical_value(b))
414 Возвращает std::move(a)
```

<a id="sym-1701652"></a>

## boost::multiprecision::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 418 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(is_compatible_arithmetic_type<V,number<B,et_off>>::value && is_signed_number<B>::value)&&!is_equivalent_number_type<V,B>::value,number<B,et_off>>::type boost::multiprecision::operator -(const V & a,number<B,et_off> && b)
```

AST · строки 418–425

```
420 Объявляет — using default_ops::eval_subtract;
421 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
422 Вызывает eval_subtract(b.backend(), number<B, et_off>::canonical_value(a))
423 Вызывает b.backend().negate()
424 Возвращает std::move(b)
```

<a id="sym-1701653"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 430 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator *(number<B,et_off> && a,const number<B,et_off> & b)
```

AST · строки 430–436

```
432 Объявляет — using default_ops::eval_multiply;
433 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
434 Вызывает eval_multiply(a.backend(), b.backend())
435 Возвращает std::move(a)
```

<a id="sym-1701654"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 438 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator *(const number<B,et_off> & a,number<B,et_off> && b)
```

AST · строки 438–444

```
440 Объявляет — using default_ops::eval_multiply;
441 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
442 Вызывает eval_multiply(b.backend(), a.backend())
443 Возвращает std::move(b)
```

<a id="sym-1701655"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 446 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator *(number<B,et_off> && a,number<B,et_off> && b)
```

AST · строки 446–452

```
448 Объявляет — using default_ops::eval_multiply;
449 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
450 Вызывает eval_multiply(a.backend(), b.backend())
451 Возвращает std::move(a)
```

<a id="sym-1701656"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 455 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator *(number<B,et_off> && a,const V & b)
```

AST · строки 455–461

```
457 Объявляет — using default_ops::eval_multiply;
458 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
459 Вызывает eval_multiply(a.backend(), number<B, et_off>::canonical_value(b))
460 Возвращает std::move(a)
```

<a id="sym-1701657"></a>

## boost::multiprecision::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 464 · function

```
boost::multiprecision::operator *(const V & a,number<B,et_off> && b)
```

AST · строки 464–470

```
466 Объявляет — using default_ops::eval_multiply;
467 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
468 Вызывает eval_multiply(b.backend(), number<B, et_off>::canonical_value(a))
469 Возвращает std::move(b)
```

<a id="sym-1701658"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 475 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR number<B,et_off> boost::multiprecision::operator /(number<B,et_off> && a,const number<B,et_off> & b)
```

AST · строки 475–481

```
477 Объявляет — using default_ops::eval_divide;
478 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
479 Вызывает eval_divide(a.backend(), b.backend())
480 Возвращает std::move(a)
```

<a id="sym-1701659"></a>

## boost::multiprecision::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 484 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<is_compatible_arithmetic_type<V,number<B,et_off>>::value,number<B,et_off>>::type boost::multiprecision::operator /(number<B,et_off> && a,const V & b)
```

AST · строки 484–490

```
486 Объявляет — using default_ops::eval_divide;
487 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
488 Вызывает eval_divide(a.backend(), number<B, et_off>::canonical_value(b))
489 Возвращает std::move(a)
```

<a id="sym-1701660"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 495 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator %(number<B,et_off> && a,const number<B,et_off> & b)
```

Границы Ctags · строки 495–501

```
497 Объявляет — using default_ops::eval_modulus;
498 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
499 Вызывает eval_modulus(a.backend(), b.backend())
500 Возвращает std::move(a)
```

<a id="sym-1701661"></a>

## boost::multiprecision::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 504 · function

```
boost::multiprecision::operator %(number<B,et_off> && a,const V & b)
```

AST · строки 504–510

```
506 Объявляет — using default_ops::eval_modulus;
507 Объявляет — detail::scoped_default_precision<multiprecision::number<B, et_off> > precision_guard(a, b);
508 Вызывает eval_modulus(a.backend(), number<B, et_off>::canonical_value(b))
509 Возвращает std::move(a)
```

<a id="sym-1701662"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 515 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator |(number<B,et_off> && a,const number<B,et_off> & b)
```

Границы Ctags · строки 515–520

```
517 Объявляет — using default_ops::eval_bitwise_or;
518 Вызывает eval_bitwise_or(a.backend(), b.backend())
519 Возвращает std::move(a)
```

<a id="sym-1701663"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 522 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator |(const number<B,et_off> & a,number<B,et_off> && b)
```

Границы Ctags · строки 522–527

```
524 Объявляет — using default_ops::eval_bitwise_or;
525 Вызывает eval_bitwise_or(b.backend(), a.backend())
526 Возвращает std::move(b)
```

<a id="sym-1701664"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 529 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator |(number<B,et_off> && a,number<B,et_off> && b)
```

Границы Ctags · строки 529–534

```
531 Объявляет — using default_ops::eval_bitwise_or;
532 Вызывает eval_bitwise_or(a.backend(), b.backend())
533 Возвращает std::move(a)
```

<a id="sym-1701665"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 537 · function

```
boost::multiprecision::operator |(number<B,et_off> && a,const V & b)
```

AST · строки 537–542

```
539 Объявляет — using default_ops::eval_bitwise_or;
540 Вызывает eval_bitwise_or(a.backend(), number<B, et_off>::canonical_value(b))
541 Возвращает std::move(a)
```

<a id="sym-1701666"></a>

## boost::multiprecision::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 545 · function

```
boost::multiprecision::operator |(const V & a,number<B,et_off> && b)
```

AST · строки 545–550

```
547 Объявляет — using default_ops::eval_bitwise_or;
548 Вызывает eval_bitwise_or(b.backend(), number<B, et_off>::canonical_value(a))
549 Возвращает std::move(b)
```

<a id="sym-1701667"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 555 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator ^(number<B,et_off> && a,const number<B,et_off> & b)
```

Границы Ctags · строки 555–560

```
557 Объявляет — using default_ops::eval_bitwise_xor;
558 Вызывает eval_bitwise_xor(a.backend(), b.backend())
559 Возвращает std::move(a)
```

<a id="sym-1701668"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 562 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator ^(const number<B,et_off> & a,number<B,et_off> && b)
```

Границы Ctags · строки 562–567

```
564 Объявляет — using default_ops::eval_bitwise_xor;
565 Вызывает eval_bitwise_xor(b.backend(), a.backend())
566 Возвращает std::move(b)
```

<a id="sym-1701669"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 569 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator ^(number<B,et_off> && a,number<B,et_off> && b)
```

Границы Ctags · строки 569–574

```
571 Объявляет — using default_ops::eval_bitwise_xor;
572 Вызывает eval_bitwise_xor(a.backend(), b.backend())
573 Возвращает std::move(a)
```

<a id="sym-1701670"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 577 · function

```
boost::multiprecision::operator ^(number<B,et_off> && a,const V & b)
```

AST · строки 577–582

```
579 Объявляет — using default_ops::eval_bitwise_xor;
580 Вызывает eval_bitwise_xor(a.backend(), number<B, et_off>::canonical_value(b))
581 Возвращает std::move(a)
```

<a id="sym-1701671"></a>

## boost::multiprecision::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 585 · function

```
boost::multiprecision::operator ^(const V & a,number<B,et_off> && b)
```

AST · строки 585–590

```
587 Объявляет — using default_ops::eval_bitwise_xor;
588 Вызывает eval_bitwise_xor(b.backend(), number<B, et_off>::canonical_value(a))
589 Возвращает std::move(b)
```

<a id="sym-1701672"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 595 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator &(number<B,et_off> && a,const number<B,et_off> & b)
```

Границы Ctags · строки 595–600

```
597 Объявляет — using default_ops::eval_bitwise_and;
598 Вызывает eval_bitwise_and(a.backend(), b.backend())
599 Возвращает std::move(a)
```

<a id="sym-1701673"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 602 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator &(const number<B,et_off> & a,number<B,et_off> && b)
```

Границы Ctags · строки 602–607

```
604 Объявляет — using default_ops::eval_bitwise_and;
605 Вызывает eval_bitwise_and(b.backend(), a.backend())
606 Возвращает std::move(b)
```

<a id="sym-1701674"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 609 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<B>::value==number_kind_integer,number<B,et_off>>::type boost::multiprecision::operator &(number<B,et_off> && a,number<B,et_off> && b)
```

Границы Ctags · строки 609–614

```
611 Объявляет — using default_ops::eval_bitwise_and;
612 Вызывает eval_bitwise_and(a.backend(), b.backend())
613 Возвращает std::move(a)
```

<a id="sym-1701675"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 617 · function

```
boost::multiprecision::operator &(number<B,et_off> && a,const V & b)
```

AST · строки 617–622

```
619 Объявляет — using default_ops::eval_bitwise_and;
620 Вызывает eval_bitwise_and(a.backend(), number<B, et_off>::canonical_value(b))
621 Возвращает std::move(a)
```

<a id="sym-1701676"></a>

## boost::multiprecision::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 625 · function

```
boost::multiprecision::operator &(const V & a,number<B,et_off> && b)
```

AST · строки 625–630

```
627 Объявляет — using default_ops::eval_bitwise_and;
628 Вызывает eval_bitwise_and(b.backend(), number<B, et_off>::canonical_value(a))
629 Возвращает std::move(b)
```

<a id="sym-1701677"></a>

## boost::multiprecision::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 636 · function

```
boost::multiprecision::operator <<(number<B,et_off> && a,const I & b)
```

AST · строки 636–643

```
638 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<I>::type;
640 Объявляет — using default_ops::eval_left_shift;
641 Вызывает eval_left_shift(a.backend(), static_cast<ui_type>(b))
642 Возвращает std::move(a)
```

<a id="sym-1701678"></a>

## boost::multiprecision::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/no_et_ops.hpp, строка 646 · function

```
boost::multiprecision::operator >>(number<B,et_off> && a,const I & b)
```

AST · строки 646–653

```
648 Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<I>::type;
650 Объявляет — using default_ops::eval_right_shift;
651 Вызывает eval_right_shift(a.backend(), static_cast<ui_type>(b))
652 Возвращает std::move(a)
```

<a id="sym-1701679"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 124 · function

```
bool boost::multiprecision::operator ==(variable_precision_options a,variable_precision_options b)
```

AST · строки 124–127

```
126 Возвращает static_cast<unsigned>(a) == static_cast<unsigned>(b)
```

<a id="sym-1701680"></a>

## boost::multiprecision::detail::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 171 · function

```
std::enable_if<(boost::multiprecision::detail::is_signed<T>::value||std::is_floating_point<T>::value),T>::type boost::multiprecision::detail::abs(T t)
```

AST · строки 171–177

```
176 Возвращает t < 0 ? T(1u) + T(-(t + 1)) : t
```

<a id="sym-1701681"></a>

## boost::multiprecision::detail::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 179 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<T>::value,T>::type boost::multiprecision::detail::abs(T t)
```

AST · строки 179–182

```
181 Возвращает t
```

<a id="sym-1701682"></a>

## boost::multiprecision::detail::unsigned_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 187 · function

```
std::enable_if<(boost::multiprecision::detail::is_signed<T>::value||std::is_floating_point<T>::value),typename boost::multiprecision::detail::make_unsigned<T>::type>::type boost::multiprecision::detail::unsigned_abs(T t)
```

AST · строки 187–193

```
192 Возвращает t < 0 ? static_cast<typename boost::multiprecision::detail::make_unsigned<T>::type>(1u) + static_cast<typename boost::multiprecision::detail::make_unsigned<T>::type>(-(t + 1)) : static_cast<typename boost::multiprecision::detail::make_unsigned<T>::type>(t)
```

<a id="sym-1701683"></a>

## boost::multiprecision::detail::unsigned_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 195 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<T>::value,T>::type boost::multiprecision::detail::unsigned_abs(T t)
```

AST · строки 195–198

```
197 Возвращает t
```

<a id="sym-1701684"></a>

## boost::multiprecision::detail::unmentionable::proc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 442 · function

```
unmentionable * boost::multiprecision::detail::unmentionable::proc()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 442–442

```
442 Возвращает nullptr
```

<a id="sym-1701685"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 490 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const Arg1 & a)
```

AST · строки 490–490

```
490 Инициализирует — : arg(a)
490 Пустое тело функции.
```

<a id="sym-1701686"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 491 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const expression & e)
```

Границы Ctags · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-1701687"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 498 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator =(const Other &)
```

Границы Ctags · строки 498–503

```
501 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not assign to a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
502 Возвращает *this
```

<a id="sym-1701688"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 504 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++()
```

Границы Ctags · строки 504–509

```
507 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
508 Возвращает *this
```

<a id="sym-1701689"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 510 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++(int)
```

Границы Ctags · строки 510–515

```
513 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
514 Возвращает *this
```

<a id="sym-1701690"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 516 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --()
```

Границы Ctags · строки 516–521

```
519 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
520 Возвращает *this
```

<a id="sym-1701691"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 522 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --(int)
```

Границы Ctags · строки 522–527

```
525 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
526 Возвращает *this
```

<a id="sym-1701692"></a>

## boost::multiprecision::detail::expression::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 529 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator +=(const Other &)
```

Границы Ctags · строки 529–534

```
532 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator+= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
533 Возвращает *this
```

<a id="sym-1701693"></a>

## boost::multiprecision::detail::expression::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 536 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator -=(const Other &)
```

Границы Ctags · строки 536–541

```
539 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator-= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
540 Возвращает *this
```

<a id="sym-1701694"></a>

## boost::multiprecision::detail::expression::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 543 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator *=(const Other &)
```

Границы Ctags · строки 543–548

```
546 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator*= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
547 Возвращает *this
```

<a id="sym-1701695"></a>

## boost::multiprecision::detail::expression::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 550 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator /=(const Other &)
```

Границы Ctags · строки 550–555

```
553 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator/= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
554 Возвращает *this
```

<a id="sym-1701696"></a>

## boost::multiprecision::detail::expression::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 557 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator %=(const Other &)
```

Границы Ctags · строки 557–562

```
560 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator%= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
561 Возвращает *this
```

<a id="sym-1701697"></a>

## boost::multiprecision::detail::expression::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 564 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator |=(const Other &)
```

Границы Ctags · строки 564–569

```
567 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator|= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
568 Возвращает *this
```

<a id="sym-1701698"></a>

## boost::multiprecision::detail::expression::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 571 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator &=(const Other &)
```

Границы Ctags · строки 571–576

```
574 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator&= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
575 Возвращает *this
```

<a id="sym-1701699"></a>

## boost::multiprecision::detail::expression::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 578 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ^=(const Other &)
```

Границы Ctags · строки 578–583

```
581 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator^= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
582 Возвращает *this
```

<a id="sym-1701700"></a>

## boost::multiprecision::detail::expression::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 585 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator <<=(const Other &)
```

Границы Ctags · строки 585–590

```
588 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator<<= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
589 Возвращает *this
```

<a id="sym-1701701"></a>

## boost::multiprecision::detail::expression::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 592 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator >>=(const Other &)
```

Границы Ctags · строки 592–597

```
595 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator>>= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
596 Возвращает *this
```

<a id="sym-1701702"></a>

## boost::multiprecision::detail::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 599 · function

```
BOOST_MP_CXX14_CONSTEXPR left_type boost::multiprecision::detail::expression::left() const
```

Возвращает результат left_type с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает left_type(arg)
```

<a id="sym-1701703"></a>

## boost::multiprecision::detail::expression::left_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 604 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg1 & boost::multiprecision::detail::expression::left_ref() const
```

Границы Ctags · строки 604–604

```
604 Возвращает arg
```

<a id="sym-1701704"></a>

## boost::multiprecision::detail::expression::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 613 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator T() const
```

Границы Ctags · строки 613–616

```
615 Возвращает static_cast<T>(static_cast<result_type>(*this))
```

<a id="sym-1701705"></a>

## boost::multiprecision::detail::expression::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 617 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator bool() const
```

Границы Ctags · строки 617–621

```
619 Объявляет — result_type r(*this);
620 Возвращает static_cast<bool>(r)
```

<a id="sym-1701706"></a>

## boost::multiprecision::detail::expression::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 624 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::detail::expression::convert_to()
```

AST · строки 624–628

```
626 Объявляет — result_type r(*this);
627 Возвращает r.template convert_to<T>()
```

<a id="sym-1701707"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 632 · prototype

```
expression & boost::multiprecision::detail::expression::operator =(const expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701708"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 642 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const Arg1 & a)
```

AST · строки 642–642

```
642 Инициализирует — : arg(a)
642 Пустое тело функции.
```

<a id="sym-1701709"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 643 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const expression & e)
```

Границы Ctags · строки 643–643

```
643 Пустое тело функции.
```

<a id="sym-1701710"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 650 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator =(const Other &)
```

Границы Ctags · строки 650–655

```
653 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not assign to a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
654 Возвращает *this
```

<a id="sym-1701711"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 656 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++()
```

Границы Ctags · строки 656–661

```
659 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
660 Возвращает *this
```

<a id="sym-1701712"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 662 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++(int)
```

Границы Ctags · строки 662–667

```
665 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
666 Возвращает *this
```

<a id="sym-1701713"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 668 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --()
```

Границы Ctags · строки 668–673

```
671 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
672 Возвращает *this
```

<a id="sym-1701714"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 674 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --(int)
```

Границы Ctags · строки 674–679

```
677 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
678 Возвращает *this
```

<a id="sym-1701715"></a>

## boost::multiprecision::detail::expression::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 681 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator +=(const Other &)
```

Границы Ctags · строки 681–686

```
684 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator+= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
685 Возвращает *this
```

<a id="sym-1701716"></a>

## boost::multiprecision::detail::expression::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 688 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator -=(const Other &)
```

Границы Ctags · строки 688–693

```
691 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator-= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
692 Возвращает *this
```

<a id="sym-1701717"></a>

## boost::multiprecision::detail::expression::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 695 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator *=(const Other &)
```

Границы Ctags · строки 695–700

```
698 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator*= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
699 Возвращает *this
```

<a id="sym-1701718"></a>

## boost::multiprecision::detail::expression::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 702 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator /=(const Other &)
```

Границы Ctags · строки 702–707

```
705 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator/= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
706 Возвращает *this
```

<a id="sym-1701719"></a>

## boost::multiprecision::detail::expression::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 709 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator %=(const Other &)
```

Границы Ctags · строки 709–714

```
712 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator%= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
713 Возвращает *this
```

<a id="sym-1701720"></a>

## boost::multiprecision::detail::expression::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 716 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator |=(const Other &)
```

Границы Ctags · строки 716–721

```
719 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator|= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
720 Возвращает *this
```

<a id="sym-1701721"></a>

## boost::multiprecision::detail::expression::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 723 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator &=(const Other &)
```

Границы Ctags · строки 723–728

```
726 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator&= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
727 Возвращает *this
```

<a id="sym-1701722"></a>

## boost::multiprecision::detail::expression::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 730 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ^=(const Other &)
```

Границы Ctags · строки 730–735

```
733 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator^= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
734 Возвращает *this
```

<a id="sym-1701723"></a>

## boost::multiprecision::detail::expression::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 737 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator <<=(const Other &)
```

Границы Ctags · строки 737–742

```
740 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator<<= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
741 Возвращает *this
```

<a id="sym-1701724"></a>

## boost::multiprecision::detail::expression::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 744 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator >>=(const Other &)
```

Границы Ctags · строки 744–749

```
747 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator>>= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
748 Возвращает *this
```

<a id="sym-1701725"></a>

## boost::multiprecision::detail::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 751 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg1 & boost::multiprecision::detail::expression::value() const
```

Границы Ctags · строки 751–754

```
753 Возвращает arg
```

<a id="sym-1701726"></a>

## boost::multiprecision::detail::expression::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 764 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator T() const
```

Границы Ctags · строки 764–767

```
766 Возвращает static_cast<T>(static_cast<result_type>(*this))
```

<a id="sym-1701727"></a>

## boost::multiprecision::detail::expression::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 768 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator bool() const
```

Границы Ctags · строки 768–772

```
770 Объявляет — result_type r(*this);
771 Возвращает static_cast<bool>(r)
```

<a id="sym-1701728"></a>

## boost::multiprecision::detail::expression::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 775 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::detail::expression::convert_to()
```

AST · строки 775–779

```
777 Объявляет — result_type r(*this);
778 Возвращает r.template convert_to<T>()
```

<a id="sym-1701729"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 783 · prototype

```
expression & boost::multiprecision::detail::expression::operator =(const expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701730"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 797 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const Arg1 & a1,const Arg2 & a2)
```

Границы Ctags · строки 797–797

```
797 Пустое тело функции.
```

<a id="sym-1701731"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 798 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const expression & e)
```

Границы Ctags · строки 798–798

```
798 Пустое тело функции.
```

<a id="sym-1701732"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 805 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator =(const Other &)
```

Границы Ctags · строки 805–810

```
808 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not assign to a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
809 Возвращает *this
```

<a id="sym-1701733"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 811 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++()
```

Границы Ctags · строки 811–816

```
814 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
815 Возвращает *this
```

<a id="sym-1701734"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 817 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++(int)
```

Границы Ctags · строки 817–822

```
820 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
821 Возвращает *this
```

<a id="sym-1701735"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 823 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --()
```

Границы Ctags · строки 823–828

```
826 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
827 Возвращает *this
```

<a id="sym-1701736"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 829 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --(int)
```

Границы Ctags · строки 829–834

```
832 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
833 Возвращает *this
```

<a id="sym-1701737"></a>

## boost::multiprecision::detail::expression::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 836 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator +=(const Other &)
```

Границы Ctags · строки 836–841

```
839 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator+= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
840 Возвращает *this
```

<a id="sym-1701738"></a>

## boost::multiprecision::detail::expression::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 843 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator -=(const Other &)
```

Границы Ctags · строки 843–848

```
846 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator-= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
847 Возвращает *this
```

<a id="sym-1701739"></a>

## boost::multiprecision::detail::expression::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 850 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator *=(const Other &)
```

Границы Ctags · строки 850–855

```
853 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator*= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
854 Возвращает *this
```

<a id="sym-1701740"></a>

## boost::multiprecision::detail::expression::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 857 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator /=(const Other &)
```

Границы Ctags · строки 857–862

```
860 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator/= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
861 Возвращает *this
```

<a id="sym-1701741"></a>

## boost::multiprecision::detail::expression::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 864 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator %=(const Other &)
```

Границы Ctags · строки 864–869

```
867 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator%= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
868 Возвращает *this
```

<a id="sym-1701742"></a>

## boost::multiprecision::detail::expression::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 871 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator |=(const Other &)
```

Границы Ctags · строки 871–876

```
874 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator|= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
875 Возвращает *this
```

<a id="sym-1701743"></a>

## boost::multiprecision::detail::expression::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 878 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator &=(const Other &)
```

Границы Ctags · строки 878–883

```
881 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator&= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
882 Возвращает *this
```

<a id="sym-1701744"></a>

## boost::multiprecision::detail::expression::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 885 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ^=(const Other &)
```

Границы Ctags · строки 885–890

```
888 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator^= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
889 Возвращает *this
```

<a id="sym-1701745"></a>

## boost::multiprecision::detail::expression::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 892 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator <<=(const Other &)
```

Границы Ctags · строки 892–897

```
895 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator<<= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
896 Возвращает *this
```

<a id="sym-1701746"></a>

## boost::multiprecision::detail::expression::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 899 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator >>=(const Other &)
```

Границы Ctags · строки 899–904

```
902 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator>>= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
903 Возвращает *this
```

<a id="sym-1701747"></a>

## boost::multiprecision::detail::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 906 · function

```
BOOST_MP_CXX14_CONSTEXPR left_type boost::multiprecision::detail::expression::left() const
```

Возвращает результат left_type с аргументами arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–909

```
908 Возвращает left_type(arg1)
```

<a id="sym-1701748"></a>

## boost::multiprecision::detail::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 910 · function

```
BOOST_MP_CXX14_CONSTEXPR right_type boost::multiprecision::detail::expression::right() const
```

Возвращает результат right_type с аргументами arg2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–910

```
910 Возвращает right_type(arg2)
```

<a id="sym-1701749"></a>

## boost::multiprecision::detail::expression::left_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 911 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg1 & boost::multiprecision::detail::expression::left_ref() const
```

Границы Ctags · строки 911–911

```
911 Возвращает arg1
```

<a id="sym-1701750"></a>

## boost::multiprecision::detail::expression::right_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 912 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg2 & boost::multiprecision::detail::expression::right_ref() const
```

Границы Ctags · строки 912–912

```
912 Возвращает arg2
```

<a id="sym-1701751"></a>

## boost::multiprecision::detail::expression::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 920 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator T() const
```

Границы Ctags · строки 920–923

```
922 Возвращает static_cast<T>(static_cast<result_type>(*this))
```

<a id="sym-1701752"></a>

## boost::multiprecision::detail::expression::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 924 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator bool() const
```

Границы Ctags · строки 924–928

```
926 Объявляет — result_type r(*this);
927 Возвращает static_cast<bool>(r)
```

<a id="sym-1701753"></a>

## boost::multiprecision::detail::expression::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 930 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::detail::expression::convert_to()
```

AST · строки 930–934

```
932 Объявляет — result_type r(*this);
933 Возвращает r.template convert_to<T>()
```

<a id="sym-1701754"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 943 · prototype

```
expression & boost::multiprecision::detail::expression::operator =(const expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701755"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 961 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3)
```

Границы Ctags · строки 961–961

```
961 Пустое тело функции.
```

<a id="sym-1701756"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 962 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const expression & e)
```

Границы Ctags · строки 962–962

```
962 Пустое тело функции.
```

<a id="sym-1701757"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 969 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator =(const Other &)
```

Границы Ctags · строки 969–974

```
972 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not assign to a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
973 Возвращает *this
```

<a id="sym-1701758"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 975 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++()
```

Границы Ctags · строки 975–980

```
978 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
979 Возвращает *this
```

<a id="sym-1701759"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 981 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++(int)
```

Границы Ctags · строки 981–986

```
984 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
985 Возвращает *this
```

<a id="sym-1701760"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 987 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --()
```

Границы Ctags · строки 987–992

```
990 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
991 Возвращает *this
```

<a id="sym-1701761"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 993 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --(int)
```

Границы Ctags · строки 993–998

```
996 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
997 Возвращает *this
```

<a id="sym-1701762"></a>

## boost::multiprecision::detail::expression::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1000 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator +=(const Other &)
```

Границы Ctags · строки 1000–1005

```
1003 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator+= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1004 Возвращает *this
```

<a id="sym-1701763"></a>

## boost::multiprecision::detail::expression::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1007 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator -=(const Other &)
```

Границы Ctags · строки 1007–1012

```
1010 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator-= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1011 Возвращает *this
```

<a id="sym-1701764"></a>

## boost::multiprecision::detail::expression::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1014 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator *=(const Other &)
```

Границы Ctags · строки 1014–1019

```
1017 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator*= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1018 Возвращает *this
```

<a id="sym-1701765"></a>

## boost::multiprecision::detail::expression::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1021 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator /=(const Other &)
```

Границы Ctags · строки 1021–1026

```
1024 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator/= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1025 Возвращает *this
```

<a id="sym-1701766"></a>

## boost::multiprecision::detail::expression::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1028 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator %=(const Other &)
```

Границы Ctags · строки 1028–1033

```
1031 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator%= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1032 Возвращает *this
```

<a id="sym-1701767"></a>

## boost::multiprecision::detail::expression::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1035 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator |=(const Other &)
```

Границы Ctags · строки 1035–1040

```
1038 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator|= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1039 Возвращает *this
```

<a id="sym-1701768"></a>

## boost::multiprecision::detail::expression::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1042 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator &=(const Other &)
```

Границы Ctags · строки 1042–1047

```
1045 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator&= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1046 Возвращает *this
```

<a id="sym-1701769"></a>

## boost::multiprecision::detail::expression::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1049 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ^=(const Other &)
```

Границы Ctags · строки 1049–1054

```
1052 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator^= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1053 Возвращает *this
```

<a id="sym-1701770"></a>

## boost::multiprecision::detail::expression::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1056 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator <<=(const Other &)
```

Границы Ctags · строки 1056–1061

```
1059 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator<<= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1060 Возвращает *this
```

<a id="sym-1701771"></a>

## boost::multiprecision::detail::expression::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1063 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator >>=(const Other &)
```

Границы Ctags · строки 1063–1068

```
1066 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator>>= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1067 Возвращает *this
```

<a id="sym-1701772"></a>

## boost::multiprecision::detail::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1070 · function

```
BOOST_MP_CXX14_CONSTEXPR left_type boost::multiprecision::detail::expression::left() const
```

Возвращает результат left_type с аргументами arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает left_type(arg1)
```

<a id="sym-1701773"></a>

## boost::multiprecision::detail::expression::middle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1074 · function

```
BOOST_MP_CXX14_CONSTEXPR middle_type boost::multiprecision::detail::expression::middle() const
```

Возвращает результат middle_type с аргументами arg2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1074

```
1074 Возвращает middle_type(arg2)
```

<a id="sym-1701774"></a>

## boost::multiprecision::detail::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1075 · function

```
BOOST_MP_CXX14_CONSTEXPR right_type boost::multiprecision::detail::expression::right() const
```

Возвращает результат right_type с аргументами arg3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1075

```
1075 Возвращает right_type(arg3)
```

<a id="sym-1701775"></a>

## boost::multiprecision::detail::expression::left_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1076 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg1 & boost::multiprecision::detail::expression::left_ref() const
```

Границы Ctags · строки 1076–1076

```
1076 Возвращает arg1
```

<a id="sym-1701776"></a>

## boost::multiprecision::detail::expression::middle_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1077 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg2 & boost::multiprecision::detail::expression::middle_ref() const
```

Границы Ctags · строки 1077–1077

```
1077 Возвращает arg2
```

<a id="sym-1701777"></a>

## boost::multiprecision::detail::expression::right_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1078 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg3 & boost::multiprecision::detail::expression::right_ref() const
```

Границы Ctags · строки 1078–1078

```
1078 Возвращает arg3
```

<a id="sym-1701778"></a>

## boost::multiprecision::detail::expression::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1086 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator T() const
```

Границы Ctags · строки 1086–1089

```
1088 Возвращает static_cast<T>(static_cast<result_type>(*this))
```

<a id="sym-1701779"></a>

## boost::multiprecision::detail::expression::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1090 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator bool() const
```

Границы Ctags · строки 1090–1094

```
1092 Объявляет — result_type r(*this);
1093 Возвращает static_cast<bool>(r)
```

<a id="sym-1701780"></a>

## boost::multiprecision::detail::expression::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1096 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::detail::expression::convert_to()
```

AST · строки 1096–1100

```
1098 Объявляет — result_type r(*this);
1099 Возвращает r.template convert_to<T>()
```

<a id="sym-1701781"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1111 · prototype

```
expression & boost::multiprecision::detail::expression::operator =(const expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701782"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1133 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

Границы Ctags · строки 1133–1133

```
1133 Пустое тело функции.
```

<a id="sym-1701783"></a>

## boost::multiprecision::detail::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1134 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::expression(const expression & e)
```

Границы Ctags · строки 1134–1134

```
1134 Пустое тело функции.
```

<a id="sym-1701784"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1141 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator =(const Other &)
```

Границы Ctags · строки 1141–1146

```
1144 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not assign to a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1145 Возвращает *this
```

<a id="sym-1701785"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1147 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++()
```

Границы Ctags · строки 1147–1152

```
1150 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1151 Возвращает *this
```

<a id="sym-1701786"></a>

## boost::multiprecision::detail::expression::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1153 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ++(int)
```

Границы Ctags · строки 1153–1158

```
1156 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not increment a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1157 Возвращает *this
```

<a id="sym-1701787"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1159 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --()
```

Границы Ctags · строки 1159–1164

```
1162 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1163 Возвращает *this
```

<a id="sym-1701788"></a>

## boost::multiprecision::detail::expression::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1165 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator --(int)
```

Границы Ctags · строки 1165–1170

```
1168 Операция — static_assert(sizeof(*this) == INT_MAX, "You can not decrement a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1169 Возвращает *this
```

<a id="sym-1701789"></a>

## boost::multiprecision::detail::expression::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1172 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator +=(const Other &)
```

Границы Ctags · строки 1172–1177

```
1175 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator+= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1176 Возвращает *this
```

<a id="sym-1701790"></a>

## boost::multiprecision::detail::expression::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1179 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator -=(const Other &)
```

Границы Ctags · строки 1179–1184

```
1182 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator-= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1183 Возвращает *this
```

<a id="sym-1701791"></a>

## boost::multiprecision::detail::expression::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1186 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator *=(const Other &)
```

Границы Ctags · строки 1186–1191

```
1189 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator*= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1190 Возвращает *this
```

<a id="sym-1701792"></a>

## boost::multiprecision::detail::expression::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1193 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator /=(const Other &)
```

Границы Ctags · строки 1193–1198

```
1196 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator/= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1197 Возвращает *this
```

<a id="sym-1701793"></a>

## boost::multiprecision::detail::expression::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1200 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator %=(const Other &)
```

Границы Ctags · строки 1200–1205

```
1203 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator%= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1204 Возвращает *this
```

<a id="sym-1701794"></a>

## boost::multiprecision::detail::expression::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1207 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator |=(const Other &)
```

Границы Ctags · строки 1207–1212

```
1210 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator|= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1211 Возвращает *this
```

<a id="sym-1701795"></a>

## boost::multiprecision::detail::expression::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1214 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator &=(const Other &)
```

Границы Ctags · строки 1214–1219

```
1217 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator&= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1218 Возвращает *this
```

<a id="sym-1701796"></a>

## boost::multiprecision::detail::expression::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1221 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator ^=(const Other &)
```

Границы Ctags · строки 1221–1226

```
1224 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator^= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1225 Возвращает *this
```

<a id="sym-1701797"></a>

## boost::multiprecision::detail::expression::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1228 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator <<=(const Other &)
```

Границы Ctags · строки 1228–1233

```
1231 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator<<= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1232 Возвращает *this
```

<a id="sym-1701798"></a>

## boost::multiprecision::detail::expression::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1235 · function

```
BOOST_MP_CXX14_CONSTEXPR expression & boost::multiprecision::detail::expression::operator >>=(const Other &)
```

Границы Ctags · строки 1235–1240

```
1238 Операция — static_assert(sizeof(Other) == INT_MAX, "You can not use operator>>= on a Boost.Multiprecision expression template: did you inadvertantly store an expression template in a \"auto\" variable?  Or pass an expression to a template function with deduced temnplate arguments?");
1239 Возвращает *this
```

<a id="sym-1701799"></a>

## boost::multiprecision::detail::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1242 · function

```
BOOST_MP_CXX14_CONSTEXPR left_type boost::multiprecision::detail::expression::left() const
```

Возвращает результат left_type с аргументами arg1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1242–1245

```
1244 Возвращает left_type(arg1)
```

<a id="sym-1701800"></a>

## boost::multiprecision::detail::expression::left_middle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1246 · function

```
BOOST_MP_CXX14_CONSTEXPR left_middle_type boost::multiprecision::detail::expression::left_middle() const
```

Возвращает результат left_middle_type с аргументами arg2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1246

```
1246 Возвращает left_middle_type(arg2)
```

<a id="sym-1701801"></a>

## boost::multiprecision::detail::expression::right_middle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1247 · function

```
BOOST_MP_CXX14_CONSTEXPR right_middle_type boost::multiprecision::detail::expression::right_middle() const
```

Возвращает результат right_middle_type с аргументами arg3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1247

```
1247 Возвращает right_middle_type(arg3)
```

<a id="sym-1701802"></a>

## boost::multiprecision::detail::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1248 · function

```
BOOST_MP_CXX14_CONSTEXPR right_type boost::multiprecision::detail::expression::right() const
```

Возвращает результат right_type с аргументами arg4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1248

```
1248 Возвращает right_type(arg4)
```

<a id="sym-1701803"></a>

## boost::multiprecision::detail::expression::left_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1249 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg1 & boost::multiprecision::detail::expression::left_ref() const
```

Границы Ctags · строки 1249–1249

```
1249 Возвращает arg1
```

<a id="sym-1701804"></a>

## boost::multiprecision::detail::expression::left_middle_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1250 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg2 & boost::multiprecision::detail::expression::left_middle_ref() const
```

Границы Ctags · строки 1250–1250

```
1250 Возвращает arg2
```

<a id="sym-1701805"></a>

## boost::multiprecision::detail::expression::right_middle_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1251 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg3 & boost::multiprecision::detail::expression::right_middle_ref() const
```

Границы Ctags · строки 1251–1251

```
1251 Возвращает arg3
```

<a id="sym-1701806"></a>

## boost::multiprecision::detail::expression::right_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1252 · function

```
BOOST_MP_CXX14_CONSTEXPR const Arg4 & boost::multiprecision::detail::expression::right_ref() const
```

Границы Ctags · строки 1252–1252

```
1252 Возвращает arg4
```

<a id="sym-1701807"></a>

## boost::multiprecision::detail::expression::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1260 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator T() const
```

Границы Ctags · строки 1260–1263

```
1262 Возвращает static_cast<T>(static_cast<result_type>(*this))
```

<a id="sym-1701808"></a>

## boost::multiprecision::detail::expression::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1264 · function

```
BOOST_MP_FORCEINLINE BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::expression::operator bool() const
```

Границы Ctags · строки 1264–1268

```
1266 Объявляет — result_type r(*this);
1267 Возвращает static_cast<bool>(r)
```

<a id="sym-1701809"></a>

## boost::multiprecision::detail::expression::convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1270 · function

```
BOOST_MP_CXX14_CONSTEXPR T boost::multiprecision::detail::expression::convert_to()
```

AST · строки 1270–1274

```
1272 Объявляет — result_type r(*this);
1273 Возвращает r.template convert_to<T>()
```

<a id="sym-1701810"></a>

## boost::multiprecision::detail::expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1291 · prototype

```
expression & boost::multiprecision::detail::expression::operator =(const expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1701811"></a>

## boost::multiprecision::detail::digits2::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1302 · function

```
long boost::multiprecision::detail::digits2::value()
```

AST · строки 1302–1302

```
1302 Возвращает m_value
```

<a id="sym-1701812"></a>

## boost::multiprecision::detail::format_float_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1314 · function

```
void boost::multiprecision::detail::format_float_string(S & str,std::intmax_t my_exp,std::intmax_t digits,std::ios_base::fmtflags f,bool iszero)
```

AST с фрагментами · строки 1314–1467

```
1316 Операция — using size_type = typename S::size_type;
1318 Объявляет — bool scientific = (f & std::ios_base::scientific) == std::ios_base::scientific;
1319 Объявляет — bool fixed = (f & std::ios_base::fixed) == std::ios_base::fixed;
1320 Объявляет — bool showpoint = (f & std::ios_base::showpoint) == std::ios_base::showpoint;
1321 Объявляет — bool showpos = (f & std::ios_base::showpos) == std::ios_base::showpos;
1323 Объявляет — bool neg = str.size() && (str[0] == '-');
1325 Если (neg)
1326   Вызывает str.erase(0, 1)
1328 Если (digits == 0 && !fixed)
1330   Записывает в digits значение static_cast<std::intmax_t>((std::max)(str.size(), size_type(16)))
1333 Если (iszero || str.empty() || (str.find_first_not_of('0') == S::npos))
1337   Записывает в str значение "0"
1338   Если (scientific || fixed)
1340     Если (showpoint || digits > 0)
1341       Вызывает str.append(1, '.')
1342       Если (digits > 0)
1343         Вызывает str.append(size_type(digits), '0')
1345     Если (scientific)
1346       Вызывает str.append("e+00")
1348   Иначе
1350     Если (showpoint)
1352       Вызывает str.append(1, '.')
1353       Если (digits > 1)
1354         Вызывает str.append(size_type(digits - 1), '0')
1357   Если (neg)
1358     Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '-')
1359   Иначе
1359     Если (showpos)
1360       Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '+')
1361   Завершает вызов без значения
1364 Если (!fixed && !scientific && !showpoint)
1369   Объявляет — std::string::iterator pos = str.end();
1370   Цикл с условием — while (pos != str.begin() && *--pos == '0')
1373   Если (pos != str.end())
1374     Операция — ++pos
1375   Вызывает str.erase(pos, str.end())
1376   Если (str.empty())
1377     Записывает в str значение '0'
1379 Иначе
1379   Если (!fixed || (my_exp >= 0))
1384     Объявляет — std::intmax_t chars = static_cast<std::intmax_t>(str.size());
1385     Записывает в chars значение digits - chars
1386     Если (scientific)
1387       Операция — ++chars
1388     Если (chars > 0)
1390       Вызывает str.append(static_cast<std::string::size_type>(chars), '0')
1394 Если (fixed || (!scientific && (my_exp >= -4) && (my_exp < digits)))
1396   Если (1 + my_exp > static_cast<std::intmax_t>(str.size()))
1399     Вызывает str.append(static_cast<std::string::size_type>(1 + my_exp - static_cast<std::intmax_t>(str.size())), '0')
1400     Если (showpoint || (fixed && digits > 0))
1401       Вызывает str.append(".")
1403   Иначе
1403     Если (my_exp + 1 < static_cast<std::intmax_t>(str.size()))
1405       Если (my_exp < 0)
1407         Вызывает str.insert(static_cast<std::string::size_type>(0), static_cast<std::string::size_type>(-1 - my_exp), '0')
1408         Вызывает str.insert(static_cast<std::string::size_type>(0), "0.")
1410       Иначе
1413         Вызывает str.insert(static_cast<std::string::size_type>(my_exp + 1), 1, '.')
1416     Иначе
1416       Если (showpoint || (fixed && digits > 0))
1417         Обновляет str операцией += с "."
1419   Если (fixed)
1422     Объявляет — auto pos = str.find('.');
1423     Если (pos != str.npos)
1424       Объявляет — std::intmax_t l = static_cast<std::intmax_t>(pos + 1);
1425       Записывает в l значение static_cast<std::intmax_t>(digits - (static_cast<std::intmax_t>(str.size()) - l))
1426       Если (l > 0)
1427         Вызывает str.append(size_type(l), '0')
1431 Иначе
1433   Объявляет — BOOST_MP_USING_ABS // Scientific format: if (showpoint || (str.size() > 1))
1436   Вызывает str.insert(static_cast<std::string::size_type>(1u), 1, '.')
1437   Вызывает str.append(static_cast<std::string::size_type>(1u), 'e')
1439   Объявляет — S e;
1441   Ветка препроцессора — #ifndef BOOST_MP_STANDALONE
1442     Записывает в e значение boost::lexical_cast<S>(abs(my_exp))
1443     Ветка препроцессора — #else
1444       Вложенное определение — BOOST_IF_CONSTEXPR(std::is_same<S, std::string>::value)
1448       Операция — else { const std::string str_local_exp = std::to_string(abs(my_exp))
1451       Записывает в e значение S(str_local_exp.cbegin(), str_local_exp.cend())
1452     Фрагмент с неоднозначным синтаксисом — }
1455   Если (e.size() < BOOST_MP_MIN_EXPONENT_DIGITS)
1456     Вызывает e.insert(static_cast<std::string::size_type>(0), BOOST_MP_MIN_EXPONENT_DIGITS - e.size(), '0')
1457   Если (my_exp < 0)
1458     Вызывает e.insert(static_cast<std::string::size_type>(0), 1, '-')
1459   Иначе
1460     Вызывает e.insert(static_cast<std::string::size_type>(0), 1, '+')
1461   Вызывает str.append(e)
1463 Если (neg)
1464   Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '-')
1465 Иначе
1465   Если (showpos)
1466     Вызывает str.insert(static_cast<std::string::size_type>(0), 1, '+')
```

<a id="sym-1701813"></a>

## boost::multiprecision::detail::check_shift_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1470 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::check_shift_range(V val,const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &)
```

AST · строки 1470–1476

```
1472 Если (val > (std::numeric_limits<std::size_t>::max)())
1473   Вызывает BOOST_MP_THROW_EXCEPTION(std::out_of_range("Can not shift by a value greater than std::numeric_limits<std::size_t>::max()."))
1474 Если (val < 0)
1475   Вызывает BOOST_MP_THROW_EXCEPTION(std::out_of_range("Can not shift by a negative value."))
```

<a id="sym-1701814"></a>

## boost::multiprecision::detail::check_shift_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1478 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::check_shift_range(V val,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &)
```

AST · строки 1478–1482

```
1480 Если (val < 0)
1481   Вызывает BOOST_MP_THROW_EXCEPTION(std::out_of_range("Can not shift by a negative value."))
```

<a id="sym-1701815"></a>

## boost::multiprecision::detail::check_shift_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1484 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::check_shift_range(V val,const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &)
```

AST · строки 1484–1488

```
1486 Если (val > (std::numeric_limits<std::size_t>::max)())
1487   Вызывает BOOST_MP_THROW_EXCEPTION(std::out_of_range("Can not shift by a value greater than std::numeric_limits<std::size_t>::max()."))
```

<a id="sym-1701816"></a>

## boost::multiprecision::detail::check_shift_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1490 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::check_shift_range(V,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &)
```

AST · строки 1490–1490

```
1490 Пустое тело функции.
```

<a id="sym-1701817"></a>

## boost::multiprecision::detail::evaluate_if_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1493 · function

```
BOOST_MP_CXX14_CONSTEXPR const T & boost::multiprecision::detail::evaluate_if_expression(const T & val)
```

Границы Ctags · строки 1493–1493

```
1493 Возвращает val
```

<a id="sym-1701818"></a>

## boost::multiprecision::detail::evaluate_if_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1495 · function

```
BOOST_MP_CXX14_CONSTEXPR T && boost::multiprecision::detail::evaluate_if_expression(T && val)
```

Границы Ctags · строки 1495–1495

```
1495 Возвращает static_cast<T&&>(val)
```

<a id="sym-1701819"></a>

## boost::multiprecision::detail::evaluate_if_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1497 · function

```
BOOST_MP_CXX14_CONSTEXPR typename expression<tag,Arg1,Arg2,Arg3,Arg4>::result_type boost::multiprecision::detail::evaluate_if_expression(const expression<tag,Arg1,Arg2,Arg3,Arg4> & val)
```

AST · строки 1497–1497

```
1497 Возвращает val
```

<a id="sym-1701820"></a>

## boost::multiprecision::detail::evaluate_if_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1499 · function

```
BOOST_MP_CXX14_CONSTEXPR typename expression<tag,Arg1,Arg2,Arg3,Arg4>::result_type boost::multiprecision::detail::evaluate_if_expression(expression<tag,Arg1,Arg2,Arg3,Arg4> && val)
```

AST · строки 1499–1499

```
1499 Возвращает val
```

<a id="sym-1701821"></a>

## boost::multiprecision::detail::convertible_to::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1504 · prototype

```
boost::multiprecision::detail::convertible_to::operator T() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1701822"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1619 · function

```
R boost::math::tools::real_cast(const boost::multiprecision::number<B,ET> & val)
```

AST · строки 1619–1622

```
1621 Возвращает val.template convert_to<R>()
```

<a id="sym-1701823"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_base.hpp, строка 1625 · function

```
R boost::math::tools::real_cast(const boost::multiprecision::detail::expression<tag,A1,A2,A3,A4> & val)
```

AST · строки 1625–1629

```
1627 Операция — using val_type = typename boost::multiprecision::detail::expression<tag, A1, A2, A3, A4>::result_type;
1628 Возвращает val_type(val).template convert_to<R>()
```

<a id="sym-1701824"></a>

## boost::multiprecision::default_ops::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 26 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_eq(const B & a,const B & b)
```

AST · строки 26–29

```
28 Возвращает a.compare(b) == 0
```

<a id="sym-1701825"></a>

## boost::multiprecision::default_ops::eval_eq_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 31 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_eq_imp(const T & a,const U & b,const std::integral_constant<bool,true> &)
```

AST · строки 31–35

```
33 Объявляет — typename boost::multiprecision::detail::number_from_backend<T, U>::type t(b);
34 Возвращает eval_eq(a, t.backend())
```

<a id="sym-1701826"></a>

## boost::multiprecision::default_ops::eval_eq_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 37 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_eq_imp(const T & a,const U & b,const std::integral_constant<bool,false> &)
```

AST · строки 37–41

```
39 Объявляет — typename boost::multiprecision::detail::number_from_backend<U, T>::type t(a);
40 Возвращает eval_eq(t.backend(), b)
```

<a id="sym-1701827"></a>

## boost::multiprecision::default_ops::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 43 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_eq(const T & a,const U & b)
```

AST · строки 43–47

```
45 Операция — using tag_type = std::integral_constant<bool, boost::multiprecision::detail::is_first_backend<T, U>::value>;
46 Возвращает eval_eq_imp(a, b, tag_type())
```

<a id="sym-1701828"></a>

## boost::multiprecision::default_ops::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 50 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt(const B & a,const B & b)
```

AST · строки 50–53

```
52 Возвращает a.compare(b) < 0
```

<a id="sym-1701829"></a>

## boost::multiprecision::default_ops::eval_lt_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 55 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt_imp(const T & a,const U & b,const std::integral_constant<bool,true> &)
```

AST · строки 55–59

```
57 Объявляет — typename boost::multiprecision::detail::number_from_backend<T, U>::type t(b);
58 Возвращает eval_lt(a, t.backend())
```

<a id="sym-1701830"></a>

## boost::multiprecision::default_ops::eval_lt_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 61 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt_imp(const T & a,const U & b,const std::integral_constant<bool,false> &)
```

AST · строки 61–65

```
63 Объявляет — typename boost::multiprecision::detail::number_from_backend<U, T>::type t(a);
64 Возвращает eval_lt(t.backend(), b)
```

<a id="sym-1701831"></a>

## boost::multiprecision::default_ops::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 67 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_lt(const T & a,const U & b)
```

AST · строки 67–71

```
69 Операция — using tag_type = std::integral_constant<bool, boost::multiprecision::detail::is_first_backend<T, U>::value>;
70 Возвращает eval_lt_imp(a, b, tag_type())
```

<a id="sym-1701832"></a>

## boost::multiprecision::default_ops::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 74 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt(const B & a,const B & b)
```

AST · строки 74–77

```
76 Возвращает a.compare(b) > 0
```

<a id="sym-1701833"></a>

## boost::multiprecision::default_ops::eval_gt_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 79 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt_imp(const T & a,const U & b,const std::integral_constant<bool,true> &)
```

AST · строки 79–83

```
81 Объявляет — typename boost::multiprecision::detail::number_from_backend<T, U>::type t(b);
82 Возвращает eval_gt(a, t.backend())
```

<a id="sym-1701834"></a>

## boost::multiprecision::default_ops::eval_gt_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 85 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt_imp(const T & a,const U & b,const std::integral_constant<bool,false> &)
```

AST · строки 85–89

```
87 Объявляет — typename boost::multiprecision::detail::number_from_backend<U, T>::type t(a);
88 Возвращает eval_gt(t.backend(), b)
```

<a id="sym-1701835"></a>

## boost::multiprecision::default_ops::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 91 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::default_ops::eval_gt(const T & a,const U & b)
```

AST · строки 91–95

```
93 Операция — using tag_type = std::integral_constant<bool, boost::multiprecision::detail::is_first_backend<T, U>::value>;
94 Возвращает eval_gt_imp(a, b, tag_type())
```

<a id="sym-1701836"></a>

## boost::multiprecision::detail::is_unordered_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 124 · function

```
std::enable_if<number_category<Backend>::value!=number_kind_floating_point,bool>::type boost::multiprecision::detail::is_unordered_value(const number<Backend,ExpressionTemplates> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–127

```
126 Возвращает false
```

<a id="sym-1701837"></a>

## boost::multiprecision::detail::is_unordered_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 129 · function

```
std::enable_if<number_category<Backend>::value==number_kind_floating_point,bool>::type boost::multiprecision::detail::is_unordered_value(const number<Backend,ExpressionTemplates> & a)
```

AST · строки 129–133

```
131 Объявляет — using default_ops::eval_fpclassify;
132 Возвращает eval_fpclassify(a.backend()) == FP_NAN
```

<a id="sym-1701838"></a>

## boost::multiprecision::detail::is_unordered_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 136 · function

```
std::enable_if<number_category<Arithmetic>::value!=number_kind_floating_point,bool>::type boost::multiprecision::detail::is_unordered_value(const Arithmetic &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–139

```
138 Возвращает false
```

<a id="sym-1701839"></a>

## boost::multiprecision::detail::is_unordered_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 146 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<number_category<Arithmetic>::value==number_kind_floating_point,bool>::type boost::multiprecision::detail::is_unordered_value(const Arithmetic & a)
```

AST с фрагментами · строки 146–158

```
148 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
149   Если (BOOST_MP_IS_CONST_EVALUATED(a))
151     Возвращает a != a
153   Фрагмент с неоднозначным синтаксисом — else
156 Возвращает BOOST_MP_ISNAN(a)
```

<a id="sym-1701840"></a>

## boost::multiprecision::detail::is_unordered_comparison

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 161 · function

```
bool boost::multiprecision::detail::is_unordered_comparison(const T & a,const U & b)
```

AST · строки 161–164

```
163 Возвращает is_unordered_value(a) || is_unordered_value(b)
```

<a id="sym-1701841"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 169 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator ==(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 169–175

```
171 Объявляет — using default_ops::eval_eq;
172 Если (detail::is_unordered_comparison(a, b))
173   Возвращает false
174 Возвращает eval_eq(a.backend(), b.backend())
```

<a id="sym-1701842"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 178 · function

```
boost::multiprecision::operator ==(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 178–184

```
180 Объявляет — using default_ops::eval_eq;
181 Если (detail::is_unordered_comparison(a, b))
182   Возвращает false
183 Возвращает eval_eq(a.backend(), number<Backend, ExpressionTemplates>::canonical_value(b))
```

<a id="sym-1701843"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 187 · function

```
boost::multiprecision::operator ==(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 187–193

```
189 Объявляет — using default_ops::eval_eq;
190 Если (detail::is_unordered_comparison(a, b))
191   Возвращает false
192 Возвращает eval_eq(b.backend(), number<Backend, ExpressionTemplates>::canonical_value(a))
```

<a id="sym-1701844"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 196 · function

```
boost::multiprecision::operator ==(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 196–204

```
198 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
199 Объявляет — using default_ops::eval_eq;
200 Объявляет — result_type t(b);
201 Если (detail::is_unordered_comparison(a, t))
202   Возвращает false
203 Возвращает eval_eq(t.backend(), result_type::canonical_value(a))
```

<a id="sym-1701845"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 206 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator ==(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 206–214

```
208 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
209 Объявляет — using default_ops::eval_eq;
210 Объявляет — result_type t(b);
211 Если (detail::is_unordered_comparison(a, t))
212   Возвращает false
213 Возвращает eval_eq(t.backend(), a.backend())
```

<a id="sym-1701846"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 217 · function

```
boost::multiprecision::operator ==(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 217–225

```
219 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
220 Объявляет — using default_ops::eval_eq;
221 Объявляет — result_type t(a);
222 Если (detail::is_unordered_comparison(t, b))
223   Возвращает false
224 Возвращает eval_eq(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701847"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 227 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator ==(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 227–235

```
229 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
230 Объявляет — using default_ops::eval_eq;
231 Объявляет — result_type t(a);
232 Если (detail::is_unordered_comparison(t, b))
233   Возвращает false
234 Возвращает eval_eq(t.backend(), b.backend())
```

<a id="sym-1701848"></a>

## boost::multiprecision::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 238 · function

```
boost::multiprecision::operator ==(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 238–246

```
240 Объявляет — using default_ops::eval_eq;
241 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
242 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
243 Если (detail::is_unordered_comparison(t, t2))
244   Возвращает false
245 Возвращает eval_eq(t.backend(), t2.backend())
```

<a id="sym-1701849"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 249 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator !=(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 249–255

```
251 Объявляет — using default_ops::eval_eq;
252 Если (detail::is_unordered_comparison(a, b))
253   Возвращает true
254 Возвращает !eval_eq(a.backend(), b.backend())
```

<a id="sym-1701850"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 258 · function

```
boost::multiprecision::operator !=(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 258–264

```
260 Объявляет — using default_ops::eval_eq;
261 Если (detail::is_unordered_comparison(a, b))
262   Возвращает true
263 Возвращает !eval_eq(a.backend(), number<Backend, et_on>::canonical_value(b))
```

<a id="sym-1701851"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 267 · function

```
boost::multiprecision::operator !=(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 267–273

```
269 Объявляет — using default_ops::eval_eq;
270 Если (detail::is_unordered_comparison(a, b))
271   Возвращает true
272 Возвращает !eval_eq(b.backend(), number<Backend, et_on>::canonical_value(a))
```

<a id="sym-1701852"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 276 · function

```
boost::multiprecision::operator !=(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 276–284

```
278 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
279 Объявляет — using default_ops::eval_eq;
280 Объявляет — result_type t(b);
281 Если (detail::is_unordered_comparison(a, t))
282   Возвращает true
283 Возвращает !eval_eq(t.backend(), result_type::canonical_value(a))
```

<a id="sym-1701853"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 286 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator !=(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 286–294

```
288 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
289 Объявляет — using default_ops::eval_eq;
290 Объявляет — result_type t(b);
291 Если (detail::is_unordered_comparison(a, t))
292   Возвращает true
293 Возвращает !eval_eq(t.backend(), a.backend())
```

<a id="sym-1701854"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 297 · function

```
boost::multiprecision::operator !=(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 297–305

```
299 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
300 Объявляет — using default_ops::eval_eq;
301 Объявляет — result_type t(a);
302 Если (detail::is_unordered_comparison(t, b))
303   Возвращает true
304 Возвращает !eval_eq(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701855"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 307 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator !=(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 307–315

```
309 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
310 Объявляет — using default_ops::eval_eq;
311 Объявляет — result_type t(a);
312 Если (detail::is_unordered_comparison(t, b))
313   Возвращает true
314 Возвращает !eval_eq(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701856"></a>

## boost::multiprecision::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 318 · function

```
boost::multiprecision::operator !=(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 318–326

```
320 Объявляет — using default_ops::eval_eq;
321 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
322 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
323 Если (detail::is_unordered_comparison(t, t2))
324   Возвращает true
325 Возвращает !eval_eq(t.backend(), t2.backend())
```

<a id="sym-1701857"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 330 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(number_category<Backend>::value!=number_kind_complex)&& (number_category<Backend2>::value!=number_kind_complex),bool>::type boost::multiprecision::operator <(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 330–336

```
332 Объявляет — using default_ops::eval_lt;
333 Если (detail::is_unordered_comparison(a, b))
334   Возвращает false
335 Возвращает eval_lt(a.backend(), b.backend())
```

<a id="sym-1701858"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 339 · function

```
boost::multiprecision::operator <(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 339–345

```
341 Объявляет — using default_ops::eval_lt;
342 Если (detail::is_unordered_comparison(a, b))
343   Возвращает false
344 Возвращает eval_lt(a.backend(), number<Backend, ExpressionTemplates>::canonical_value(b))
```

<a id="sym-1701859"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 348 · function

```
boost::multiprecision::operator <(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 348–354

```
350 Объявляет — using default_ops::eval_gt;
351 Если (detail::is_unordered_comparison(a, b))
352   Возвращает false
353 Возвращает eval_gt(b.backend(), number<Backend, ExpressionTemplates>::canonical_value(a))
```

<a id="sym-1701860"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 357 · function

```
boost::multiprecision::operator <(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 357–365

```
359 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
360 Объявляет — using default_ops::eval_gt;
361 Объявляет — result_type t(b);
362 Если (detail::is_unordered_comparison(a, t))
363   Возвращает false
364 Возвращает eval_gt(t.backend(), result_type::canonical_value(a))
```

<a id="sym-1701861"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 367 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator <(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 367–373

```
369 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
370 Объявляет — using default_ops::eval_gt;
371 Объявляет — result_type t(b);
372 Возвращает a < t
```

<a id="sym-1701862"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 376 · function

```
boost::multiprecision::operator <(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 376–384

```
378 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
379 Объявляет — using default_ops::eval_lt;
380 Объявляет — result_type t(a);
381 Если (detail::is_unordered_comparison(t, b))
382   Возвращает false
383 Возвращает eval_lt(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701863"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 386 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator <(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 386–392

```
388 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
389 Объявляет — using default_ops::eval_lt;
390 Объявляет — result_type t(a);
391 Возвращает t < b
```

<a id="sym-1701864"></a>

## boost::multiprecision::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 395 · function

```
boost::multiprecision::operator <(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 395–403

```
397 Объявляет — using default_ops::eval_lt;
398 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
399 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
400 Если (detail::is_unordered_comparison(t, t2))
401   Возвращает false
402 Возвращает eval_lt(t.backend(), t2.backend())
```

<a id="sym-1701865"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 407 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(number_category<Backend>::value!=number_kind_complex)&& (number_category<Backend2>::value!=number_kind_complex),bool>::type boost::multiprecision::operator >(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 407–413

```
409 Объявляет — using default_ops::eval_gt;
410 Если (detail::is_unordered_comparison(a, b))
411   Возвращает false
412 Возвращает eval_gt(a.backend(), b.backend())
```

<a id="sym-1701866"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 416 · function

```
boost::multiprecision::operator >(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 416–422

```
418 Объявляет — using default_ops::eval_gt;
419 Если (detail::is_unordered_comparison(a, b))
420   Возвращает false
421 Возвращает eval_gt(a.backend(), number<Backend, ExpressionTemplates>::canonical_value(b))
```

<a id="sym-1701867"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 425 · function

```
boost::multiprecision::operator >(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 425–431

```
427 Объявляет — using default_ops::eval_lt;
428 Если (detail::is_unordered_comparison(a, b))
429   Возвращает false
430 Возвращает eval_lt(b.backend(), number<Backend, ExpressionTemplates>::canonical_value(a))
```

<a id="sym-1701868"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 434 · function

```
boost::multiprecision::operator >(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 434–440

```
436 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
437 Объявляет — using default_ops::eval_lt;
438 Объявляет — result_type t(b);
439 Возвращает a > t
```

<a id="sym-1701869"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 442 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator >(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 442–448

```
444 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
445 Объявляет — using default_ops::eval_lt;
446 Объявляет — result_type t(b);
447 Возвращает a > t
```

<a id="sym-1701870"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 451 · function

```
boost::multiprecision::operator >(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 451–457

```
453 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
454 Объявляет — using default_ops::eval_gt;
455 Объявляет — result_type t(a);
456 Возвращает t > b
```

<a id="sym-1701871"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 459 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator >(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 459–465

```
461 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
462 Объявляет — using default_ops::eval_gt;
463 Объявляет — result_type t(a);
464 Возвращает t > b
```

<a id="sym-1701872"></a>

## boost::multiprecision::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 468 · function

```
boost::multiprecision::operator >(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 468–474

```
470 Объявляет — using default_ops::eval_gt;
471 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
472 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
473 Возвращает t > t2
```

<a id="sym-1701873"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 478 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(number_category<Backend>::value!=number_kind_complex)&& (number_category<Backend2>::value!=number_kind_complex),bool>::type boost::multiprecision::operator <=(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 478–484

```
480 Объявляет — using default_ops::eval_gt;
481 Если (detail::is_unordered_comparison(a, b))
482   Возвращает false
483 Возвращает !eval_gt(a.backend(), b.backend())
```

<a id="sym-1701874"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 487 · function

```
boost::multiprecision::operator <=(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 487–493

```
489 Объявляет — using default_ops::eval_gt;
490 Если (detail::is_unordered_comparison(a, b))
491   Возвращает false
492 Возвращает !eval_gt(a.backend(), number<Backend, ExpressionTemplates>::canonical_value(b))
```

<a id="sym-1701875"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 496 · function

```
boost::multiprecision::operator <=(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 496–502

```
498 Объявляет — using default_ops::eval_lt;
499 Если (detail::is_unordered_comparison(a, b))
500   Возвращает false
501 Возвращает !eval_lt(b.backend(), number<Backend, ExpressionTemplates>::canonical_value(a))
```

<a id="sym-1701876"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 505 · function

```
boost::multiprecision::operator <=(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 505–515

```
507 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
508 Объявляет — using default_ops::eval_lt;
509 Если (detail::is_unordered_value(a) || detail::is_unordered_value(b))
510   Возвращает false
511 Объявляет — result_type t(b);
512 Если (detail::is_unordered_comparison(a, t))
513   Возвращает false
514 Возвращает !eval_lt(t.backend(), result_type::canonical_value(a))
```

<a id="sym-1701877"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 517 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator <=(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 517–525

```
519 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
520 Объявляет — using default_ops::eval_lt;
521 Если (detail::is_unordered_value(a) || detail::is_unordered_value(b))
522   Возвращает false
523 Объявляет — result_type t(b);
524 Возвращает a <= t
```

<a id="sym-1701878"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 528 · function

```
boost::multiprecision::operator <=(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 528–536

```
530 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
531 Объявляет — using default_ops::eval_gt;
532 Объявляет — result_type t(a);
533 Если (detail::is_unordered_comparison(t, b))
534   Возвращает false
535 Возвращает !eval_gt(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701879"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 538 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator <=(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 538–544

```
540 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
541 Объявляет — using default_ops::eval_gt;
542 Объявляет — result_type t(a);
543 Возвращает t <= b
```

<a id="sym-1701880"></a>

## boost::multiprecision::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 547 · function

```
boost::multiprecision::operator <=(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 547–555

```
549 Объявляет — using default_ops::eval_gt;
550 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
551 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
552 Если (detail::is_unordered_comparison(t, t2))
553   Возвращает false
554 Возвращает !eval_gt(t.backend(), t2.backend())
```

<a id="sym-1701881"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 559 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<(number_category<Backend>::value!=number_kind_complex)&& (number_category<Backend2>::value!=number_kind_complex),bool>::type boost::multiprecision::operator >=(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 559–565

```
561 Объявляет — using default_ops::eval_lt;
562 Если (detail::is_unordered_comparison(a, b))
563   Возвращает false
564 Возвращает !eval_lt(a.backend(), b.backend())
```

<a id="sym-1701882"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 568 · function

```
boost::multiprecision::operator >=(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 568–574

```
570 Объявляет — using default_ops::eval_lt;
571 Если (detail::is_unordered_comparison(a, b))
572   Возвращает false
573 Возвращает !eval_lt(a.backend(), number<Backend, ExpressionTemplates>::canonical_value(b))
```

<a id="sym-1701883"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 577 · function

```
boost::multiprecision::operator >=(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 577–583

```
579 Объявляет — using default_ops::eval_gt;
580 Если (detail::is_unordered_comparison(a, b))
581   Возвращает false
582 Возвращает !eval_gt(b.backend(), number<Backend, ExpressionTemplates>::canonical_value(a))
```

<a id="sym-1701884"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 586 · function

```
boost::multiprecision::operator >=(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 586–594

```
588 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
589 Объявляет — using default_ops::eval_gt;
590 Объявляет — result_type t(b);
591 Если (detail::is_unordered_comparison(a, t))
592   Возвращает false
593 Возвращает !eval_gt(t.backend(), result_type::canonical_value(a))
```

<a id="sym-1701885"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 596 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator >=(const number<Backend,ExpressionTemplates> & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

AST · строки 596–602

```
598 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
599 Объявляет — using default_ops::eval_gt;
600 Объявляет — result_type t(b);
601 Возвращает a >= t
```

<a id="sym-1701886"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 605 · function

```
boost::multiprecision::operator >=(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

AST · строки 605–613

```
607 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
608 Объявляет — using default_ops::eval_lt;
609 Объявляет — result_type t(a);
610 Если (detail::is_unordered_comparison(t, b))
611   Возвращает false
612 Возвращает !eval_lt(t.backend(), result_type::canonical_value(b))
```

<a id="sym-1701887"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 615 · function

```
BOOST_MP_CXX14_CONSTEXPR bool boost::multiprecision::operator >=(const detail::expression<Tag,A1,A2,A3,A4> & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 615–621

```
617 Операция — using result_type = typename detail::expression<Tag, A1, A2, A3, A4>::result_type;
618 Объявляет — using default_ops::eval_lt;
619 Объявляет — result_type t(a);
620 Возвращает t >= b
```

<a id="sym-1701888"></a>

## boost::multiprecision::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 624 · function

```
boost::multiprecision::operator >=(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

AST · строки 624–632

```
626 Объявляет — using default_ops::eval_lt;
627 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type t(a);
628 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type t2(b);
629 Если (detail::is_unordered_comparison(t, t2))
630   Возвращает false
631 Возвращает !eval_lt(t.backend(), t2.backend())
```

<a id="sym-1701889"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 638 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 638–638

```
638 Возвращает a > b
```

<a id="sym-1701890"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 643 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 643–643

```
643 Возвращает a > b
```

<a id="sym-1701891"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 648 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 648–648

```
648 Возвращает a > b
```

<a id="sym-1701892"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 653 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 653–653

```
653 Возвращает a > b
```

<a id="sym-1701893"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 658 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 658–658

```
658 Возвращает a > b
```

<a id="sym-1701894"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 663 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 663–663

```
663 Возвращает a > b
```

<a id="sym-1701895"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 666 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isgreaterequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 666–666

```
666 Возвращает a >= b
```

<a id="sym-1701896"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 671 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isgreaterequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 671–671

```
671 Возвращает a >= b
```

<a id="sym-1701897"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 676 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isgreaterequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 676–676

```
676 Возвращает a >= b
```

<a id="sym-1701898"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 681 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 681–681

```
681 Возвращает a >= b
```

<a id="sym-1701899"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 686 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 686–686

```
686 Возвращает a >= b
```

<a id="sym-1701900"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 691 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 691–691

```
691 Возвращает a >= b
```

<a id="sym-1701901"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 694 · function

```
BOOST_MP_CXX14_CONSTEXPR bool islessequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 694–694

```
694 Возвращает a <= b
```

<a id="sym-1701902"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 699 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type islessequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 699–699

```
699 Возвращает a <= b
```

<a id="sym-1701903"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 704 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type islessequal boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 704–704

```
704 Возвращает a <= b
```

<a id="sym-1701904"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 709 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 709–709

```
709 Возвращает a <= b
```

<a id="sym-1701905"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 714 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 714–714

```
714 Возвращает a <= b
```

<a id="sym-1701906"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 719 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 719–719

```
719 Возвращает a <= b
```

<a id="sym-1701907"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 722 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isless boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 722–722

```
722 Возвращает a < b
```

<a id="sym-1701908"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 727 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isless boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 727–727

```
727 Возвращает a < b
```

<a id="sym-1701909"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 732 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isless boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 732–732

```
732 Возвращает a < b
```

<a id="sym-1701910"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 737 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 737–737

```
737 Возвращает a < b
```

<a id="sym-1701911"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 742 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const Arithmetic & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 742–742

```
742 Возвращает a < b
```

<a id="sym-1701912"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 747 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & a,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 747–747

```
747 Возвращает a < b
```

<a id="sym-1701913"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 750 · function

```
BOOST_MP_CXX14_CONSTEXPR bool islessgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

AST · строки 750–755

```
752 Если (detail::is_unordered_comparison(a, b))
753   Возвращает false
754 Возвращает a != b
```

<a id="sym-1701914"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 760 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type islessgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

AST · строки 760–765

```
762 Если (detail::is_unordered_comparison(a, b))
763   Возвращает false
764 Возвращает a != b
```

<a id="sym-1701915"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 770 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type islessgreater boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

AST · строки 770–775

```
772 Если (detail::is_unordered_comparison(a, b))
773   Возвращает false
774 Возвращает a != b
```

<a id="sym-1701916"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 780 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & bb)
```

AST с фрагментами · строки 780–784

```
782 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type b(bb);
783 Возвращает islessgreater BOOST_PREVENT_MACRO_SUBSTITUTION(a, b)
```

<a id="sym-1701917"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 789 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & aa,const Arithmetic & b)
```

AST с фрагментами · строки 789–793

```
791 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type a(aa);
792 Возвращает islessgreater BOOST_PREVENT_MACRO_SUBSTITUTION(a, b)
```

<a id="sym-1701918"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 798 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & aa,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & bb)
```

AST с фрагментами · строки 798–803

```
800 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type a(aa);
801 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type b(bb);
802 Возвращает islessgreater BOOST_PREVENT_MACRO_SUBSTITUTION(a, b)
```

<a id="sym-1701919"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 806 · function

```
BOOST_MP_CXX14_CONSTEXPR bool isunordered boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const number<Backend2,ExpressionTemplates2> & b)
```

Возвращает результат detail::is_unordered_comparison с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701920"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 811 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isunordered boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const number<Backend,ExpressionTemplates> & a,const Arithmetic & b)
```

Возвращает результат detail::is_unordered_comparison с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701921"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 816 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<detail::is_valid_mixed_compare<number<Backend,ExpressionTemplates>,Arithmetic>::value,bool>::type isunordered boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const number<Backend,ExpressionTemplates> & b)
```

Возвращает результат detail::is_unordered_comparison с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701922"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 821 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const Arithmetic & a,const detail::expression<Tag,A1,A2,A3,A4> & bb)
```

AST · строки 821–825

```
823 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type b(bb);
824 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701923"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 830 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & aa,const Arithmetic & b)
```

AST · строки 830–834

```
832 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type a(aa);
833 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701924"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/number_compare.hpp, строка 839 · function

```
boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const detail::expression<Tag,A1,A2,A3,A4> & aa,const detail::expression<Tagb,A1b,A2b,A3b,A4b> & bb)
```

AST · строки 839–844

```
841 Объявляет — typename detail::expression<Tag, A1, A2, A3, A4>::result_type a(aa);
842 Объявляет — typename detail::expression<Tagb, A1b, A2b, A3b, A4b>::result_type b(bb);
843 Возвращает detail::is_unordered_comparison(a, b)
```

<a id="sym-1701925"></a>

## boost::multiprecision::detail::current_precision_of_last_chance_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 17 · function

```
unsigned boost::multiprecision::detail::current_precision_of_last_chance_imp(const boost::multiprecision::number<B,ET> &,const std::integral_constant<int,0> &)
```

AST · строки 17–20

```
19 Возвращает std::numeric_limits<boost::multiprecision::number<B, ET> >::digits10
```

<a id="sym-1701926"></a>

## boost::multiprecision::detail::current_precision_of_last_chance_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 22 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::detail::current_precision_of_last_chance_imp(const boost::multiprecision::number<B,ET> & val,const std::integral_constant<int,1> &)
```

AST · строки 22–31

```
30 Возвращает static_cast<unsigned>(val.is_zero() ? 1 : 1 + digits2_2_10(msb(abs(val)) - lsb(abs(val)) + 1))
```

<a id="sym-1701927"></a>

## boost::multiprecision::detail::current_precision_of_last_chance_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 33 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::detail::current_precision_of_last_chance_imp(const boost::multiprecision::number<B,ET> & val,const std::integral_constant<int,2> &)
```

AST · строки 33–40

```
39 Возвращает (std::max)(current_precision_of_last_chance_imp(numerator(val), std::integral_constant<int, 1>()), current_precision_of_last_chance_imp(denominator(val), std::integral_constant<int, 1>()))
```

<a id="sym-1701928"></a>

## boost::multiprecision::detail::current_precision_of_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 43 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::detail::current_precision_of_imp(const boost::multiprecision::number<B,ET> & n,const std::integral_constant<bool,true> &)
```

Возвращает результат n.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает n.precision()
```

<a id="sym-1701929"></a>

## boost::multiprecision::detail::current_precision_of_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 48 · function

```
unsigned boost::multiprecision::detail::current_precision_of_imp(const boost::multiprecision::number<B,ET> & val,const std::integral_constant<bool,false> &)
```

AST · строки 48–59

```
50 Операция — using tag = std::integral_constant<int, std::numeric_limits<boost::multiprecision::number<B, ET> >::is_specialized && std::numeric_limits<boost::multiprecision::number<B, ET> >::is_integer && std::numeric_limits<boost::multiprecision::number<B, ET> >::is_exact && !std::numeric_limits<boost::multiprecision::number<B, ET> >::is_modulo ? 1 : boost::multiprecision::number_category<boost::multiprecision::number<B, ET> >::value == boost::multiprecision::number_kind_rational ? 2 : 0>;
58 Возвращает current_precision_of_last_chance_imp(val, tag())
```

<a id="sym-1701930"></a>

## boost::multiprecision::detail::current_precision_of_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 62 · function

```
unsigned boost::multiprecision::detail::current_precision_of_terminal(const Terminal &)
```

AST · строки 62–66

```
64 Возвращает (R::thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision) ? (std::numeric_limits<Terminal>::min_exponent ? std::numeric_limits<Terminal>::digits10 : 1 + std::numeric_limits<Terminal>::digits10) : 0
```

<a id="sym-1701931"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 68 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const Terminal & r)
```

AST · строки 68–71

```
70 Возвращает current_precision_of_terminal<R>(R::canonical_value(r))
```

<a id="sym-1701932"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 73 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const float &)
```

AST · строки 73–79

```
75 Операция — using list = typename R::backend_type::float_types;
76 Операция — using first_float = typename std::tuple_element<0, list>::type;
78 Возвращает (R::thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision) ? std::numeric_limits<first_float>::digits10 : 0
```

<a id="sym-1701933"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 82 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const Terminal (&)[N])
```

AST · строки 82–85

```
84 Возвращает 0
```

<a id="sym-1701934"></a>

## boost::multiprecision::detail::current_precision_of_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 88 · function

```
unsigned boost::multiprecision::detail::current_precision_of_imp(const boost::multiprecision::number<B,ET> & n,const std::true_type &)
```

AST · строки 88–94

```
90 Возвращает std::is_same<R, boost::multiprecision::number<B, ET> >::value || (std::is_same<typename R::value_type, boost::multiprecision::number<B, ET> >::value && (R::thread_default_variable_precision_options() >= variable_precision_options::preserve_component_precision)) || (R::thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision) ? current_precision_of_imp(n, boost::multiprecision::detail::is_variable_precision<boost::multiprecision::number<B, ET> >()) : 0
```

<a id="sym-1701935"></a>

## boost::multiprecision::detail::current_precision_of_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 96 · function

```
unsigned boost::multiprecision::detail::current_precision_of_imp(const boost::multiprecision::number<B,ET> & n,const std::false_type &)
```

AST · строки 96–101

```
98 Возвращает std::is_same<R, boost::multiprecision::number<B, ET> >::value || std::is_same<typename R::value_type, boost::multiprecision::number<B, ET> >::value ? current_precision_of_imp(n, boost::multiprecision::detail::is_variable_precision<boost::multiprecision::number<B, ET> >()) : 0
```

<a id="sym-1701936"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 104 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const boost::multiprecision::number<B,ET> & n)
```

AST · строки 104–107

```
106 Возвращает current_precision_of_imp<R>(n, boost::multiprecision::detail::is_variable_precision<R>())
```

<a id="sym-1701937"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 110 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const expression<tag,Arg1,void,void,void> & expr)
```

AST · строки 110–113

```
112 Возвращает current_precision_of<R>(expr.left_ref())
```

<a id="sym-1701938"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 116 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const expression<terminal,Arg1,void,void,void> & expr)
```

AST · строки 116–119

```
118 Возвращает current_precision_of<R>(expr.value())
```

<a id="sym-1701939"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 122 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const expression<tag,Arg1,Arg2,void,void> & expr)
```

AST · строки 122–125

```
124 Возвращает (std::max)(current_precision_of<R>(expr.left_ref()), current_precision_of<R>(expr.right_ref()))
```

<a id="sym-1701940"></a>

## boost::multiprecision::detail::current_precision_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 128 · function

```
unsigned boost::multiprecision::detail::current_precision_of(const expression<tag,Arg1,Arg2,Arg3,void> & expr)
```

AST · строки 128–131

```
130 Возвращает (std::max)((std::max)(current_precision_of<R>(expr.left_ref()), current_precision_of<R>(expr.right_ref())), current_precision_of<R>(expr.middle_ref()))
```

<a id="sym-1701941"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 142 · function

```
boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T &)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1701942"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 144 · function

```
boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T &,const U &)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1701943"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 146 · function

```
boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T &,const U &,const V &)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1701944"></a>

## boost::multiprecision::detail::scoped_default_precision::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 151 · function

```
unsigned boost::multiprecision::detail::scoped_default_precision::precision() const
```

AST · строки 151–155

```
153 Вызывает BOOST_MP_ASSERT("This function should never be called!!" == nullptr)
154 Возвращает 0
```

<a id="sym-1701945"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 166 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T & a)
```

AST · строки 166–169

```
168 Вызывает init(has_uniform_precision() ? R::thread_default_precision() : (std::max)(R::thread_default_precision(), current_precision_of<R>(a)))
```

<a id="sym-1701946"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 171 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T & a,const U & b)
```

AST · строки 171–174

```
173 Вызывает init(has_uniform_precision() ? R::thread_default_precision() : (std::max)(R::thread_default_precision(), (std::max)(current_precision_of<R>(a), current_precision_of<R>(b))))
```

<a id="sym-1701947"></a>

## boost::multiprecision::detail::scoped_default_precision::scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 176 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::detail::scoped_default_precision::scoped_default_precision(const T & a,const U & b,const V & c)
```

AST · строки 176–179

```
178 Вызывает init(has_uniform_precision() ? R::thread_default_precision() : (std::max)((std::max)(current_precision_of<R>(a), current_precision_of<R>(b)), (std::max)(R::thread_default_precision(), current_precision_of<R>(c))))
```

<a id="sym-1701948"></a>

## boost::multiprecision::detail::scoped_default_precision::~scoped_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 180 · function

```
boost::multiprecision::detail::scoped_default_precision::~scoped_default_precision()
```

AST · строки 180–184

```
182 Если (m_new_prec != m_old_prec)
183   Вызывает R::thread_default_precision(m_old_prec)
```

<a id="sym-1701949"></a>

## boost::multiprecision::detail::scoped_default_precision::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 185 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::detail::scoped_default_precision::precision() const
```

AST · строки 185–188

```
187 Возвращает m_new_prec
```

<a id="sym-1701950"></a>

## boost::multiprecision::detail::scoped_default_precision::has_uniform_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 190 · function

```
bool boost::multiprecision::detail::scoped_default_precision::has_uniform_precision()
```

AST · строки 190–193

```
192 Возвращает R::thread_default_variable_precision_options() <= boost::multiprecision::variable_precision_options::assume_uniform_precision
```

<a id="sym-1701951"></a>

## boost::multiprecision::detail::scoped_default_precision::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 196 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::scoped_default_precision::init(unsigned p)
```

AST · строки 196–206

```
198 Записывает в m_old_prec значение R::thread_default_precision()
199 Если (p && (p != m_old_prec))
201   Вызывает R::thread_default_precision(p)
202   Записывает в m_new_prec значение p
204 Иначе
205   Записывает в m_new_prec значение m_old_prec
```

<a id="sym-1701952"></a>

## boost::multiprecision::detail::maybe_promote_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 211 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::maybe_promote_precision(T *,const std::integral_constant<bool,false> &)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1701953"></a>

## boost::multiprecision::detail::maybe_promote_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 214 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::maybe_promote_precision(T * obj,const std::integral_constant<bool,true> &)
```

AST · строки 214–220

```
216 Если (obj->precision() != T::thread_default_precision())
218   Вызывает obj->precision(T::thread_default_precision())
```

<a id="sym-1701954"></a>

## boost::multiprecision::detail::maybe_promote_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 223 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::detail::maybe_promote_precision(T * obj)
```

AST · строки 223–226

```
225 Вызывает maybe_promote_precision(obj, std::integral_constant<bool, boost::multiprecision::detail::is_variable_precision<T>::value>())
```

<a id="sym-1701955"></a>

## boost::multiprecision::detail::scoped_target_precision::scoped_target_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 240 · function

```
boost::multiprecision::detail::scoped_target_precision::scoped_target_precision()
```

AST · строки 240–243

```
240 Инициализирует — : opts(T::thread_default_variable_precision_options())
242 Вызывает T::thread_default_variable_precision_options(variable_precision_options::preserve_target_precision)
```

<a id="sym-1701956"></a>

## boost::multiprecision::detail::scoped_target_precision::~scoped_target_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 244 · function

```
boost::multiprecision::detail::scoped_target_precision::~scoped_target_precision()
```

Передаёт управление T::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает T::thread_default_variable_precision_options(opts)
```

<a id="sym-1701957"></a>

## boost::multiprecision::detail::scoped_source_precision::scoped_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 256 · function

```
boost::multiprecision::detail::scoped_source_precision::scoped_source_precision()
```

AST · строки 256–259

```
256 Инициализирует — : opts(T::thread_default_variable_precision_options())
258 Вызывает T::thread_default_variable_precision_options(variable_precision_options::preserve_source_precision)
```

<a id="sym-1701958"></a>

## boost::multiprecision::detail::scoped_source_precision::~scoped_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 260 · function

```
boost::multiprecision::detail::scoped_source_precision::~scoped_source_precision()
```

Передаёт управление T::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает T::thread_default_variable_precision_options(opts)
```

<a id="sym-1701959"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 274 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(unsigned digits)
```

AST · строки 274–278

```
275 Инициализирует — : saved_digits(T::thread_default_precision()), saved_options(T::thread_default_variable_precision_options())
277 Вызывает T::thread_default_precision(digits)
```

<a id="sym-1701960"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 279 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(unsigned digits,variable_precision_options opts)
```

AST · строки 279–284

```
280 Инициализирует — : saved_digits(T::thread_default_precision()), saved_options(T::thread_default_variable_precision_options())
282 Вызывает T::thread_default_precision(digits)
283 Вызывает T::thread_default_variable_precision_options(opts)
```

<a id="sym-1701961"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 286 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(const U & u)
```

AST · строки 286–291

```
287 Инициализирует — : saved_digits(T::thread_default_precision()), saved_options(T::thread_default_variable_precision_options())
289 Вызывает T::thread_default_precision(u.precision())
290 Вызывает T::thread_default_variable_precision_options(U::thread_default_variable_precision_options())
```

<a id="sym-1701962"></a>

## boost::multiprecision::detail::scoped_precision_options::~scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 292 · function

```
boost::multiprecision::detail::scoped_precision_options::~scoped_precision_options()
```

AST · строки 292–296

```
294 Вызывает T::thread_default_variable_precision_options(saved_options)
295 Вызывает T::thread_default_precision(saved_digits)
```

<a id="sym-1701963"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 302 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(unsigned)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1701964"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 303 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(unsigned,variable_precision_options)
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1701965"></a>

## boost::multiprecision::detail::scoped_precision_options::scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 305 · function

```
boost::multiprecision::detail::scoped_precision_options::scoped_precision_options(const U &)
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1701966"></a>

## boost::multiprecision::detail::scoped_precision_options::~scoped_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/precision.hpp, строка 306 · function

```
boost::multiprecision::detail::scoped_precision_options::~scoped_precision_options()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1701967"></a>

## boost::multiprecision::backends::detail::static_array::static_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/static_array.hpp, строка 24 · function

```
boost::multiprecision::backends::detail::static_array::static_array()
```

AST с фрагментами · строки 24–27

```
26 Фрагмент с неоднозначным синтаксисом — base_class_type::fill(typename base_class_type::value_type(0u))
26 Операция — ;
```

<a id="sym-1701968"></a>

## boost::multiprecision::backends::detail::static_array::static_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/static_array.hpp, строка 29 · function

```
boost::multiprecision::backends::detail::static_array::static_array(std::initializer_list<std::uint32_t> lst)
```

AST с фрагментами · строки 29–38

```
31 Вызывает std::copy(lst.begin(), lst.begin() + (std::min)(std::size_t(lst.size()), std::size_t(ElemNumber)), base_class_type::begin())
35 Вызывает std::fill(base_class_type::begin() + (std::min)(std::size_t(lst.size()), std::size_t(ElemNumber)), base_class_type::end(), typename base_class_type::value_type(0u))
```

<a id="sym-1701969"></a>

## boost::multiprecision::detail::is_in_string::is_in_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 20 · function

```
boost::multiprecision::detail::is_in_string::is_in_string(const char * p)
```

AST · строки 20–20

```
20 Инициализирует — : begin(p), end(p + std::strlen(p))
20 Пустое тело функции.
```

<a id="sym-1701970"></a>

## boost::multiprecision::detail::is_in_string::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 22 · function

```
bool boost::multiprecision::detail::is_in_string::operator ()(char s)
```

AST · строки 22–22

```
22 Возвращает std::find(begin, end, s) != end
```

<a id="sym-1701971"></a>

## boost::multiprecision::detail::is_not_in_string::is_not_in_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 29 · function

```
boost::multiprecision::detail::is_not_in_string::is_not_in_string(const char * p)
```

AST · строки 29–29

```
29 Инициализирует — : begin(p), end(p + std::strlen(p))
29 Пустое тело функции.
```

<a id="sym-1701972"></a>

## boost::multiprecision::detail::is_not_in_string::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 31 · function

```
bool boost::multiprecision::detail::is_not_in_string::operator ()(char s)
```

AST · строки 31–31

```
31 Возвращает std::find(begin, end, s) == end
```

<a id="sym-1701973"></a>

## boost::multiprecision::detail::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 35 · function

```
std::size_t boost::multiprecision::detail::find_first_of(Iterator begin,Iterator end,const char * what)
```

AST · строки 35–38

```
37 Возвращает static_cast<std::size_t>(std::find_if(begin, end, is_in_string(what)) - begin)
```

<a id="sym-1701974"></a>

## boost::multiprecision::detail::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/string_helpers.hpp, строка 40 · function

```
std::size_t boost::multiprecision::detail::find_first_not_of(Iterator begin,Iterator end,const char * what)
```

AST · строки 40–43

```
42 Возвращает static_cast<std::size_t>(std::find_if(begin, end, is_not_in_string(what)) - begin)
```

<a id="sym-1701975"></a>

## boost::multiprecision::backends::detail::a029750::a029750_as_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/tables.hpp, строка 18 · function

```
std::uint32_t boost::multiprecision::backends::detail::a029750::a029750_as_constexpr(const std::uint32_t value)
```

AST · строки 18–38

```
22 Возвращает ((value <= UINT32_C( 32)) ? UINT32_C( 32) : ((value <= UINT32_C( 40)) ? UINT32_C( 40) : ((value <= UINT32_C( 48)) ? UINT32_C( 48) : ((value <= UINT32_C( 56)) ? UINT32_C( 56) : ((value <= UINT32_C( 64)) ? UINT32_C( 64) : ((value <= UINT32_C( 80)) ? UINT32_C( 80) : ((value <= UINT32_C( 96)) ? UINT32_C( 96) : ((value <= UINT32_C( 112)) ? UINT32_C( 112) : ((value <= UINT32_C( 128)) ? UINT32_C( 128) : ((value <= UINT32_C( 160)) ? UINT32_C( 160) : ((value <= UINT32_C( 192)) ? UINT32_C( 192) : ((value <= UINT32_C( 224)) ? UINT32_C( 224) : ((value <= UINT32_C( 256)) ? UINT32_C( 256) : ((value <= UINT32_C( 320)) ? UINT32_C( 320) : ((value <= UINT32_C( 384)) ? UINT32_C( 384) : ((value <= UINT32_C( 448)) ? UINT32_C( 448) : ((value <= UINT32_C( 512)) ? UINT32_C( 512) : ((value <= UINT32_C( 640)) ? UINT32_C( 640) : ((value <= UINT32_C( 768)) ? UINT32_C( 768) : ((value <= UINT32_C( 896)) ? UINT32_C( 896) : ((value <= UINT32_C( 1024)) ? UINT32_C( 1024) : ((value <= UINT32_C( 1280)) ? UINT32_C( 1280) : ((value <= UINT32_C( 1536)) ? UINT32_C( 1536) : ((value <= UINT32_C( 1792)) ? UINT32_C( 1792) : ((value <= UINT32_C( 2048)) ? UINT32_C( 2048) : ((value <= UINT32_C( 2560)) ? UINT32_C( 2560) : ((value <= UINT32_C( 3072)) ? UINT32_C( 3072) : ((value <= UINT32_C( 3584)) ? UINT32_C( 3584) : ((value <= UINT32_C( 4096)) ? UINT32_C( 4096) : ((value <= UINT32_C( 5120)) ? UINT32_C( 5120) : ((value <= UINT32_C( 6144)) ? UINT32_C( 6144) : ((value <= UINT32_C( 7168)) ? UINT32_C( 7168) : ((value <= UINT32_C( 8192)) ? UINT32_C( 8192) : ((value <= UINT32_C( 10240)) ? UINT32_C( 10240) : ((value <= UINT32_C( 12288)) ? UINT32_C( 12288) : ((value <= UINT32_C( 14336)) ? UINT32_C( 14336) : ((value <= UINT32_C( 16384)) ? UINT32_C( 16384) : ((value <= UINT32_C( 20480)) ? UINT32_C( 20480) : ((value <= UINT32_C( 24576)) ? UINT32_C( 24576) : ((value <= UINT32_C( 28672)) ? UINT32_C( 28672) : ((value <= UINT32_C( 32768)) ? UINT32_C( 32768) : ((value <= UINT32_C( 40960)) ? UINT32_C( 40960) : ((value <= UINT32_C( 49152)) ? UINT32_C( 49152) : ((value <= UINT32_C( 57344)) ? UINT32_C( 57344) : ((value <= UINT32_C( 65536)) ? UINT32_C( 65536) : ((value <= UINT32_C( 81920)) ? UINT32_C( 81920) : ((value <= UINT32_C( 98304)) ? UINT32_C( 98304) : ((value <= UINT32_C( 114688)) ? UINT32_C( 114688) : ((value <= UINT32_C( 131072)) ? UINT32_C( 131072) : ((value <= UINT32_C( 163840)) ? UINT32_C( 163840) : ((value <= UINT32_C( 196608)) ? UINT32_C( 196608) : ((value <= UINT32_C( 229376)) ? UINT32_C( 229376) : ((value <= UINT32_C( 262144)) ? UINT32_C( 262144) : ((value <= UINT32_C( 327680)) ? UINT32_C( 327680) : ((value <= UINT32_C( 393216)) ? UINT32_C( 393216) : ((value <= UINT32_C( 458752)) ? UINT32_C( 458752) : ((value <= UINT32_C( 524288)) ? UINT32_C( 524288) : ((value <= UINT32_C( 655360)) ? UINT32_C( 655360) : ((value <= UINT32_C( 786432)) ? UINT32_C( 786432) : ((value <= UINT32_C( 917504)) ? UINT32_C( 917504) : ((value <= UINT32_C(1048576)) ? UINT32_C(1048576) : ((value <= UINT32_C(1310720)) ? UINT32_C(1310720) : ((value <= UINT32_C(1572864)) ? UINT32_C(1572864) : ((value <= UINT32_C(1835008)) ? UINT32_C(1835008) : UINT32_C(0x7FFFFFFF)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))
```

<a id="sym-1701976"></a>

## boost::multiprecision::backends::detail::a029750::a029750_as_runtime_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/tables.hpp, строка 40 · function

```
std::uint32_t boost::multiprecision::backends::detail::a029750::a029750_as_runtime_value(const std::uint32_t value)
```

AST · строки 40–69

```
44 Объявляет — constexpr std::array<std::uint32_t, 65U> a029750_data = {{ UINT32_C( 32), UINT32_C( 40), UINT32_C( 48), UINT32_C( 56), UINT32_C( 64), UINT32_C( 80), UINT32_C( 96), UINT32_C( 112), UINT32_C( 128), UINT32_C( 160), UINT32_C( 192), UINT32_C( 224), UINT32_C( 256), UINT32_C( 320), UINT32_C( 384), UINT32_C( 448), UINT32_C( 512), UINT32_C( 640), UINT32_C( 768), UINT32_C( 896), UINT32_C( 1024), UINT32_C( 1280), UINT32_C( 1536), UINT32_C( 1792), UINT32_C( 2048), UINT32_C( 2560), UINT32_C( 3072), UINT32_C( 3584), UINT32_C( 4096), UINT32_C( 5120), UINT32_C( 6144), UINT32_C( 7168), UINT32_C( 8192), UINT32_C( 10240), UINT32_C( 12288), UINT32_C( 14336), UINT32_C( 16384), UINT32_C( 20480), UINT32_C( 24576), UINT32_C( 28672), UINT32_C( 32768), UINT32_C( 40960), UINT32_C( 49152), UINT32_C( 57344), UINT32_C( 65536), UINT32_C( 81920), UINT32_C( 98304), UINT32_C( 114688), UINT32_C( 131072), UINT32_C( 163840), UINT32_C( 196608), UINT32_C( 229376), UINT32_C( 262144), UINT32_C( 327680), UINT32_C( 393216), UINT32_C( 458752), UINT32_C( 524288), UINT32_C( 655360), UINT32_C( 786432), UINT32_C( 917504), UINT32_C( 1048576), UINT32_C(1310720), UINT32_C(1572864), UINT32_C(1835008), UINT32_C(0x7FFFFFFF) }};
65 Объявляет — const std::array<std::uint32_t, 65U>::const_iterator it = std::lower_bound(a029750_data.cbegin(), a029750_data.cend(), value);
68 Возвращает ((it != a029750_data.cend()) ? *it : UINT32_C(0xFFFFFFFF))
```

<a id="sym-1701977"></a>

## boost::multiprecision::backends::detail::pow10_maker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/tables.hpp, строка 72 · function

```
std::uint32_t boost::multiprecision::backends::detail::pow10_maker(std::uint32_t n)
```

AST · строки 72–76

```
75 Возвращает ((n == UINT32_C(0)) ? UINT32_C(1) : pow10_maker(n - UINT32_C(1)) * UINT32_C(10))
```

<a id="sym-1701978"></a>

## boost::numeric::ublas::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/ublas_interop.hpp, строка 15 · function

```
bool boost::numeric::ublas::operator ==(const sparse_vector_element<V> & a,const::boost::multiprecision::number<Backend,ExpressionTemplates> & b)
```

AST · строки 15–19

```
17 Операция — using ref_type = typename sparse_vector_element<V>::const_reference;
18 Возвращает static_cast<ref_type>(a) == b
```

<a id="sym-1701979"></a>

## boost::multiprecision::detail::generate_uniform_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 46 · function

```
T boost::multiprecision::detail::generate_uniform_int(Engine & eng,T min_value,T max_value)
```

AST · строки 46–148

```
48 Операция — using range_type = typename boost::multiprecision::detail::make_unsigned_mp<T>::type;
49 Операция — using base_result = typename Engine::result_type;
50 Операция — using base_unsigned = typename boost::multiprecision::detail::make_unsigned_mp<base_result>::type;
52 Объявляет — const range_type range = max_value - min_value;
53 Объявляет — const base_result bmin = (eng.min)();
54 Объявляет — const base_unsigned brange = (eng.max)() - (eng.min)();
56 Если (range == 0)
58   Возвращает min_value
60 Иначе
60   Если (brange < range)
62     Цикл — for(;;)
64       Объявляет — range_type limit;
65       Если (range == (std::numeric_limits<range_type>::max)())
67         Записывает в limit значение range / (range_type(brange) + 1)
68         Если (range % (range_type(brange) + 1) == range_type(brange))
70           Операция — ++limit
73       Иначе
75         Записывает в limit значение (range + 1) / (range_type(brange) + 1)
78       Объявляет — range_type result = 0;
79       Объявляет — range_type mult = 1;
81       Цикл с условием — while (mult <= limit)
83         Обновляет result операцией += с static_cast<range_type>(static_cast<range_type>(eng() - bmin) * mult)
85         Если (mult * range_type(brange) == range - mult + 1)
87           Возвращает (result)
90         Обновляет mult операцией *= с range_type(brange)+range_type(1)
93       Объявляет — range_type result_increment = generate_uniform_int(eng, range_type(0), range_type(range/mult));
95       Если (std::numeric_limits<range_type>::is_bounded && ((std::numeric_limits<range_type>::max)() / mult < result_increment))
97         Переходит к следующей итерации — continue;
100       Обновляет result_increment операцией *= с mult
101       Обновляет result операцией += с result_increment
103       Если (result < result_increment)
105         Переходит к следующей итерации — continue;
107       Если (result > range)
109         Переходит к следующей итерации — continue;
112       Возвращает result + min_value
115   Иначе
117     Операция — using mixed_range_type = typename std::conditional<std::numeric_limits<range_type>::is_specialized && std::numeric_limits<base_unsigned>::is_specialized && (std::numeric_limits<range_type>::digits >= std::numeric_limits<base_unsigned>::digits), range_type, base_unsigned>::type;
122     Объявляет — mixed_range_type bucket_size;
124     Если (brange == (std::numeric_limits<base_unsigned>::max)())
126       Записывает в bucket_size значение static_cast<mixed_range_type>(brange) / (static_cast<mixed_range_type>(range)+1)
127       Если (static_cast<mixed_range_type>(brange) % (static_cast<mixed_range_type>(range)+1) == static_cast<mixed_range_type>(range))
129         Операция — ++bucket_size
132     Иначе
134       Записывает в bucket_size значение static_cast<mixed_range_type>(brange + 1) / (static_cast<mixed_range_type>(range)+1)
137     Цикл — for(;;)
139       Объявляет — mixed_range_type result = eng() - bmin;
140       Обновляет result операцией /= с bucket_size
142       Если (result <= static_cast<mixed_range_type>(range))
144         Возвращает result + min_value
```

<a id="sym-1701980"></a>

## boost::multiprecision::uniform_int_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 167 · function

```
boost::multiprecision::uniform_int_distribution::param_type::param_type(Integer min_val,Integer max_val)
```

AST · строки 167–170

```
167 Инициализирует — : min_ {min_val}, max_ {max_val}
169 Вызывает BOOST_MP_ASSERT(min_ <= max_)
```

<a id="sym-1701981"></a>

## boost::multiprecision::uniform_int_distribution::param_type::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 172 · function

```
Integer boost::multiprecision::uniform_int_distribution::param_type::a() const
```

AST · строки 172–172

```
172 Возвращает min_
```

<a id="sym-1701982"></a>

## boost::multiprecision::uniform_int_distribution::param_type::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 173 · function

```
Integer boost::multiprecision::uniform_int_distribution::param_type::b() const
```

AST · строки 173–173

```
173 Возвращает max_
```

<a id="sym-1701983"></a>

## boost::multiprecision::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 176 · function

```
boost::multiprecision::uniform_int_distribution::uniform_int_distribution(Integer min_arg,Integer max_arg)
```

AST · строки 176–179

```
176 Инициализирует — : min_ {min_arg}, max_ {max_arg}
178 Вызывает BOOST_MP_ASSERT(min_ <= max_)
```

<a id="sym-1701984"></a>

## boost::multiprecision::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 181 · function

```
boost::multiprecision::uniform_int_distribution::uniform_int_distribution(const param_type & param_arg)
```

AST · строки 181–181

```
181 Инициализирует — : min_ {param_arg.a()}, max_ {param_arg.b()}
181 Пустое тело функции.
```

<a id="sym-1701985"></a>

## boost::multiprecision::uniform_int_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 183 · function

```
Integer min boost::multiprecision::uniform_int_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 183–183

```
183 Возвращает min_
```

<a id="sym-1701986"></a>

## boost::multiprecision::uniform_int_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 184 · function

```
Integer max boost::multiprecision::uniform_int_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 184–184

```
184 Возвращает max_
```

<a id="sym-1701987"></a>

## boost::multiprecision::uniform_int_distribution::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 186 · function

```
Integer boost::multiprecision::uniform_int_distribution::a() const
```

AST · строки 186–186

```
186 Возвращает min_
```

<a id="sym-1701988"></a>

## boost::multiprecision::uniform_int_distribution::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 187 · function

```
Integer boost::multiprecision::uniform_int_distribution::b() const
```

AST · строки 187–187

```
187 Возвращает max_
```

<a id="sym-1701989"></a>

## boost::multiprecision::uniform_int_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 189 · function

```
param_type boost::multiprecision::uniform_int_distribution::param() const
```

Возвращает результат param_type с аргументами min_, max_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает param_type(min_, max_)
```

<a id="sym-1701990"></a>

## boost::multiprecision::uniform_int_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 191 · function

```
void boost::multiprecision::uniform_int_distribution::param(const param_type & param_arg)
```

AST · строки 191–195

```
193 Записывает в min_ значение param_arg.a()
194 Записывает в max_ значение param_arg.b()
```

<a id="sym-1701991"></a>

## boost::multiprecision::uniform_int_distribution::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 198 · function

```
Integer boost::multiprecision::uniform_int_distribution::operator () (Engine & eng) const
```

Возвращает результат detail::generate_uniform_int с аргументами eng, min_, max_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает detail::generate_uniform_int(eng, min_, max_)
```

<a id="sym-1701992"></a>

## boost::multiprecision::uniform_int_distribution::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/uniform_int_distribution.hpp, строка 204 · function

```
Integer boost::multiprecision::uniform_int_distribution::operator () (Engine & eng,const param_type & param_arg) const
```

AST · строки 204–207

```
206 Возвращает detail::generate_uniform_int(eng, param_arg.a(), param_arg.b())
```

<a id="sym-1701993"></a>

## boost::multiprecision::detail::utype_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/detail/utype_helper.hpp, строка 352 · function

```
int boost::multiprecision::detail::utype_prior(unsigned_type ui)
```

AST · строки 352–370

```
355 Объявляет — int priority_bit;
357 Объявляет — unsigned_type priority_mask = unsigned_type(unsigned_type(1U) << (std::numeric_limits<unsigned_type>::digits - 1));
359 Цикл — for (priority_bit = std::numeric_limits<unsigned_type>::digits - 1; priority_bit >= 0; --priority_bit)
361   Если (unsigned_type(priority_mask & ui) != unsigned_type(0U))
363     Выходит из ближайшего цикла или switch — break;
366   Обновляет priority_mask операцией >>= с 1
369 Возвращает priority_bit
```

<a id="sym-1701994"></a>

## Eigen::NumTraitsImp::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 38 · function

```
Real Eigen::NumTraitsImp::epsilon()
```

AST · строки 38–42

```
40 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
41 Возвращает std::numeric_limits<Real>::epsilon()
```

<a id="sym-1701995"></a>

## Eigen::NumTraitsImp::dummy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 43 · function

```
Real Eigen::NumTraitsImp::dummy_precision()
```

AST · строки 43–46

```
45 Возвращает 1000 * epsilon()
```

<a id="sym-1701996"></a>

## Eigen::NumTraitsImp::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 47 · function

```
Real Eigen::NumTraitsImp::highest()
```

AST · строки 47–51

```
49 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
50 Возвращает (std::numeric_limits<Real>::max)()
```

<a id="sym-1701997"></a>

## Eigen::NumTraitsImp::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 52 · function

```
Real Eigen::NumTraitsImp::lowest()
```

AST · строки 52–56

```
54 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
55 Возвращает (std::numeric_limits<Real>::min)()
```

<a id="sym-1701998"></a>

## Eigen::NumTraitsImp::digits10_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 57 · function

```
int Eigen::NumTraitsImp::digits10_imp(const std::integral_constant<bool,true> &)
```

AST · строки 57–61

```
59 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
60 Возвращает std::numeric_limits<Real>::digits10
```

<a id="sym-1701999"></a>

## Eigen::NumTraitsImp::digits10_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 63 · function

```
int Eigen::NumTraitsImp::digits10_imp(const std::integral_constant<bool,B> &)
```

Возвращает результат Real::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Real::thread_default_precision()
```

<a id="sym-1702000"></a>

## Eigen::NumTraitsImp::digits10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 67 · function

```
int Eigen::NumTraitsImp::digits10()
```

AST · строки 67–70

```
69 Возвращает digits10_imp(std::integral_constant < bool, std::numeric_limits<Real>::digits10 && (std::numeric_limits<Real>::digits10 != INT_MAX) ? true : false > ())
```

