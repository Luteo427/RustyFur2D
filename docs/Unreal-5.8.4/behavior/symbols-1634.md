# Записи 1633001–1634000

[По модулям](README.md) · [Предыдущий том](symbols-1633.md) · [Следующий том](symbols-1635.md)

<a id="sym-1633001"></a>

## boost::container::basic_string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1487 · function

```
void boost::container::basic_string::push_back(CharT c)
```

AST · строки 1487–1500

```
1489 Объявляет — const size_type old_size = this->priv_size();
1490 Если (old_size < this->capacity())
1491   Объявляет — const pointer addr = this->priv_addr();
1492   Вызывает this->priv_construct_null(addr + difference_type(old_size + 1u))
1493   Вызывает Traits::assign(addr[difference_type(old_size)], c)
1494   Вызывает this->priv_size(old_size+1u)
1496 Иначе
1498   Вызывает this->append(size_type(1), c)
```

<a id="sym-1633002"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1505 · function

```
basic_string & boost::container::basic_string::assign(const basic_string & s)
```

Границы Ctags с фрагментами · строки 1505–1506

```
1506 Возвращает this->operator=(s)
```

<a id="sym-1633003"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1512 · function

```
basic_string & boost::container::basic_string::assign(BasicStringView<CharT,Traits> sv)
```

Границы Ctags с фрагментами · строки 1512–1513

```
1513 Возвращает this->operator=(sv)
```

<a id="sym-1633004"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1522 · function

```
basic_string & boost::container::basic_string::assign(BOOST_RV_REF (basic_string)ms)
```

Границы Ctags · строки 1522–1523

```
1523 Возвращает this->swap_data(ms), *this
```

<a id="sym-1633005"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1533 · function

```
basic_string & boost::container::basic_string::assign(const basic_string & s,size_type pos,size_type n)
```

Границы Ctags · строки 1533–1539

```
1535 Если (pos > s.size())
1536   Вызывает throw_out_of_range("basic_string::assign out of range position")
1537 Возвращает this->assign(s.begin() + pos, s.begin() + pos + dtl::min_value(n, s.size() - pos))
```

<a id="sym-1633006"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1549 · function

```
basic_string & boost::container::basic_string::assign(const CharT * s,size_type n)
```

Границы Ctags · строки 1549–1550

```
1550 Возвращает this->assign(s, s + difference_type(n))
```

<a id="sym-1633007"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1557 · function

```
basic_string & boost::container::basic_string::assign(const CharT * s)
```

Границы Ctags · строки 1557–1558

```
1558 Возвращает this->assign(s, s + Traits::length(s))
```

<a id="sym-1633008"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1563 · function

```
basic_string & boost::container::basic_string::assign(size_type n,CharT c)
```

Границы Ctags · строки 1563–1564

```
1564 Возвращает this->assign(cvalue_iterator(c, n), cvalue_iterator())
```

<a id="sym-1633009"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1569 · function

```
basic_string & boost::container::basic_string::assign(const CharT * first,const CharT * last)
```

Границы Ctags · строки 1569–1578

```
1571 Объявляет — size_type n = static_cast<size_type>(last - first);
1572 Вызывает this->reserve(n)
1573 Объявляет — CharT* ptr = boost::movelib::to_raw_pointer(this->priv_addr());
1574 Вызывает Traits::copy(ptr, first, n)
1575 Вызывает this->priv_construct_null(ptr + difference_type(n))
1576 Вызывает this->priv_size(n)
1577 Возвращает *this
```

<a id="sym-1633010"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1584 · function

```
basic_string & boost::container::basic_string::assign(InputIter first,InputIter last,typename dtl::disable_if_convertible<InputIter,size_type>::type * =0)
```

Границы Ctags · строки 1584–1605

```
1590 Объявляет — size_type cur = 0;
1591 Объявляет — const pointer addr = this->priv_addr();
1592 Объявляет — CharT *ptr = boost::movelib::to_raw_pointer(addr);
1593 Объявляет — const size_type old_size = this->priv_size();
1594 Цикл с условием — while (first != last && cur != old_size)
1595   Вызывает Traits::assign(*ptr, *first)
1596   Операция — ++first
1597   Операция — ++cur
1598   Операция — ++ptr
1600 Если (first == last)
1601   Вызывает this->erase(addr + difference_type(cur), addr + difference_type(old_size))
1602 Иначе
1603   Вызывает this->append(first, last)
1604 Возвращает *this
```

<a id="sym-1633011"></a>

## boost::container::basic_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1610 · function

```
basic_string & boost::container::basic_string::assign(std::initializer_list<CharT> il)
```

Границы Ctags · строки 1610–1613

```
1612 Возвращает this->assign(il.begin(), il.size())
```

<a id="sym-1633012"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1623 · function

```
basic_string & boost::container::basic_string::insert(size_type pos,const basic_string & s)
```

Границы Ctags · строки 1623–1632

```
1625 Объявляет — const size_type sz = this->size();
1626 Если (pos > sz)
1627   Вызывает throw_out_of_range("basic_string::insert out of range position")
1628 Если (sz > this->max_size() - s.size())
1629   Вызывает throw_length_error("basic_string::insert max_size() exceeded")
1630 Вызывает this->insert(this->priv_addr() + pos, s.begin(), s.end())
1631 Возвращает *this
```

<a id="sym-1633013"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1642 · function

```
basic_string & boost::container::basic_string::insert(size_type pos1,const basic_string & s,size_type pos2,size_type n=npos)
```

Границы Ctags · строки 1642–1655

```
1644 Объявляет — const size_type sz = this->size();
1645 Объявляет — const size_type str_size = s.size();
1646 Если (pos1 > sz || pos2 > str_size)
1647   Вызывает throw_out_of_range("basic_string::insert out of range position")
1648 Объявляет — size_type len = dtl::min_value(n, str_size - pos2);
1649 Если (sz > this->max_size() - len)
1650   Вызывает throw_length_error("basic_string::insert max_size() exceeded")
1651 Объявляет — const CharT *beg_ptr = boost::movelib::to_raw_pointer(s.begin()) + pos2;
1652 Объявляет — const CharT *end_ptr = beg_ptr + len;
1653 Вызывает this->insert(this->priv_addr() + pos1, beg_ptr, end_ptr)
1654 Возвращает *this
```

<a id="sym-1633014"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1668 · function

```
basic_string & boost::container::basic_string::insert(size_type pos,const CharT * s,size_type n)
```

Границы Ctags · строки 1668–1676

```
1670 Если (pos > this->size())
1671   Вызывает throw_out_of_range("basic_string::insert out of range position")
1672 Если (this->size() > this->max_size() - n)
1673   Вызывает throw_length_error("basic_string::insert max_size() exceeded")
1674 Вызывает this->insert(this->priv_addr() + pos, s, s + difference_type(n))
1675 Возвращает *this
```

<a id="sym-1633015"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1686 · function

```
basic_string & boost::container::basic_string::insert(size_type pos,const CharT * s)
```

Границы Ctags · строки 1686–1695

```
1688 Если (pos > this->size())
1689   Вызывает throw_out_of_range("basic_string::insert out of range position")
1690 Объявляет — size_type len = Traits::length(s);
1691 Если (this->size() > this->max_size() - len)
1692   Вызывает throw_length_error("basic_string::insert max_size() exceeded")
1693 Вызывает this->insert(this->priv_addr() + pos, s, s + len)
1694 Возвращает *this
```

<a id="sym-1633016"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1703 · function

```
basic_string & boost::container::basic_string::insert(size_type pos,size_type n,CharT c)
```

Границы Ctags · строки 1703–1711

```
1705 Если (pos > this->size())
1706   Вызывает throw_out_of_range("basic_string::insert out of range position")
1707 Если (this->size() > this->max_size() - n)
1708   Вызывает throw_length_error("basic_string::insert max_size() exceeded")
1709 Вызывает this->insert(const_iterator(this->priv_addr() + pos), n, c)
1710 Возвращает *this
```

<a id="sym-1633017"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1716 · function

```
basic_string & boost::container::basic_string::insert(size_type pos,BasicStringView<CharT,Traits> sv)
```

Границы Ctags · строки 1716–1717

```
1717 Возвращает this->insert(pos, sv.data(), sv.size())
```

<a id="sym-1633018"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1724 · function

```
iterator boost::container::basic_string::insert(const_iterator p,CharT c)
```

AST · строки 1724–1729

```
1726 Объявляет — size_type new_offset = size_type(p - this->priv_addr());
1727 Вызывает this->insert(p, cvalue_iterator(c, 1), cvalue_iterator())
1728 Возвращает this->priv_addr() + new_offset
```

<a id="sym-1633019"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1736 · function

```
iterator boost::container::basic_string::insert(const_iterator p,size_type n,CharT c)
```

AST · строки 1736–1737

```
1737 Возвращает this->insert(p, cvalue_iterator(c, n), cvalue_iterator())
```

<a id="sym-1633020"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1745 · function

```
iterator boost::container::basic_string::insert(const_iterator p,InputIter first,InputIter last,typename dtl::disable_if_or<void,dtl::is_convertible<InputIter,size_type>,dtl::is_not_input_iterator<InputIter>>::type * =0)
```

Границы Ctags · строки 1745–1760

```
1755 Объявляет — const size_type n_pos = p - this->cbegin();
1756 Цикл — for ( ; first != last; ++first, ++p)
1757   Записывает в p значение this->insert(p, *first)
1759 Возвращает this->begin() + difference_type(n_pos)
```

<a id="sym-1633021"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1764 · function

```
iterator boost::container::basic_string::insert(const_iterator p,ForwardIter first,ForwardIter last,typename dtl::disable_if_or<void,dtl::is_convertible<ForwardIter,size_type>,dtl::is_input_iterator<ForwardIter>>::type * =0)
```

AST · строки 1764–1876

```
1772 Объявляет — const size_type n_pos = size_type(p - this->cbegin());
1773 Если (first != last)
1774   Объявляет — const size_type n = boost::container::iterator_udistance(first, last);
1775   Объявляет — const size_type old_size = this->priv_size();
1776   Объявляет — const size_type remaining = this->capacity() - old_size;
1777   Объявляет — const pointer old_start = this->priv_addr();
1778   Объявляет — bool enough_capacity = false;
1779   Объявляет — size_type new_cap = 0;
1782   Объявляет — pointer hint = pointer();
1783   Объявляет — pointer allocation_ret = pointer();
1784   Если (remaining >= n)
1785     Записывает в enough_capacity значение true
1787   Иначе
1789     Записывает в new_cap значение this->next_capacity(n)
1790     Записывает в hint значение old_start
1791     Записывает в allocation_ret значение this->allocation_command (allocate_new | expand_fwd | expand_bwd, old_size + n + 1u, new_cap, hint)
1795     Если (old_start == allocation_ret)
1796       Записывает в enough_capacity значение true
1797       Вызывает this->priv_storage(new_cap)
1802   Если (enough_capacity)
1803     Объявляет — const size_type elems_after = old_size - size_type(p - old_start);
1804     Объявляет — const size_type old_length = old_size;
1805     Объявляет — size_type new_size = 0;
1806     Если (elems_after >= n)
1807       Объявляет — const pointer pointer_past_last = old_start + difference_type(old_size + 1u);
1808       Вызывает priv_uninitialized_copy(old_start + difference_type(old_size - n + 1u), pointer_past_last, pointer_past_last)
1811       Вызывает Traits::move(const_cast<CharT*>(boost::movelib::to_raw_pointer(p + difference_type(n))), boost::movelib::to_raw_pointer(p), (elems_after - n) + 1u)
1814       Вызывает (priv_copy)(first, last, const_cast<CharT*>(boost::movelib::to_raw_pointer(p)))
1815       Записывает в new_size значение old_size + n
1817     Иначе
1818       Объявляет — ForwardIter mid = first;
1819       Вызывает boost::container::iterator_uadvance(mid, elems_after + 1u)
1821       Вызывает priv_uninitialized_copy(mid, last, old_start + difference_type(old_size + 1u))
1822       Объявляет — const size_type newer_size = old_size + (n - elems_after);
1823       Вызывает this->priv_size(newer_size)
1824       Вызывает priv_uninitialized_copy (p, const_iterator(old_start + difference_type(old_length + 1u)), old_start + difference_type(newer_size))
1827       Вызывает (priv_copy)(first, mid, const_cast<CharT*>(boost::movelib::to_raw_pointer(p)))
1828       Записывает в new_size значение newer_size + elems_after
1830     Вызывает this->priv_size(new_size)
1831     Вызывает this->priv_construct_null(old_start + difference_type(new_size))
1833   Иначе
1834     Объявляет — pointer new_start = allocation_ret;
1835     Если (!hint)
1837       Объявляет — size_type new_length = 0;
1839       Обновляет new_length операцией += с priv_uninitialized_copy (const_iterator(old_start), p, new_start)
1841       Обновляет new_length операцией += с priv_uninitialized_copy (first, last, new_start + difference_type(new_length))
1843       Обновляет new_length операцией += с priv_uninitialized_copy (p, const_iterator(old_start + difference_type(old_size)), new_start + difference_type(new_length))
1846       Вызывает this->priv_construct_null(new_start + difference_type(new_length))
1848       Вызывает this->deallocate_block()
1849       Вызывает this->assure_long()
1850       Вызывает this->priv_long_addr(new_start)
1851       Вызывает this->priv_long_size(new_length)
1852       Вызывает this->priv_long_storage(new_cap)
1854     Иначе
1857       Объявляет — value_type * const oldbuf = boost::movelib::to_raw_pointer(old_start);
1858       Объявляет — value_type * const newbuf = boost::movelib::to_raw_pointer(new_start);
1859       Объявляет — const value_type *const pos = boost::movelib::to_raw_pointer(p);
1860       Объявляет — const size_type before = size_type(pos - oldbuf);
1863       Вызывает Traits::move(newbuf, oldbuf, before)
1864       Вызывает Traits::move(newbuf + difference_type(before + n), pos, old_size - before)
1866       Вызывает priv_uninitialized_copy(first, last, new_start + difference_type(before))
1867       Вызывает this->priv_construct_null(new_start + difference_type(old_size + n))
1868       Вызывает this->assure_long()
1869       Вызывает this->priv_long_addr(new_start)
1870       Вызывает this->priv_long_size(old_size + n)
1871       Вызывает this->priv_long_storage(new_cap)
1875 Возвращает this->begin() + difference_type(n_pos)
```

<a id="sym-1633022"></a>

## boost::container::basic_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1884 · function

```
iterator boost::container::basic_string::insert(const_iterator p,std::initializer_list<CharT> il)
```

AST · строки 1884–1887

```
1886 Возвращает this->insert(p, il.begin(), il.end())
```

<a id="sym-1633023"></a>

## boost::container::basic_string::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1895 · function

```
void boost::container::basic_string::pop_back()
```

Границы Ctags · строки 1895–1900

```
1897 Вызывает BOOST_ASSERT(!this->empty())
1898 Объявляет — iterator p = this->end();
1899 Вызывает this->erase(--p)
```

<a id="sym-1633024"></a>

## boost::container::basic_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1913 · function

```
basic_string & boost::container::basic_string::erase(size_type pos=0,size_type n=npos)
```

Границы Ctags · строки 1913–1920

```
1915 Если (pos > this->size())
1916   Вызывает throw_out_of_range("basic_string::erase out of range position")
1917 Объявляет — const pointer addr = this->priv_addr();
1918 Вызывает erase(addr + difference_type(pos), addr + difference_type(pos) + dtl::min_value(n, this->size() - pos))
1919 Возвращает *this
```

<a id="sym-1633025"></a>

## boost::container::basic_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1928 · function

```
iterator boost::container::basic_string::erase(const_iterator p)
```

Границы Ctags · строки 1928–1938

```
1931 Объявляет — CharT * const ptr = const_cast<CharT*>(boost::movelib::to_raw_pointer(p));
1932 Объявляет — const size_type old_size = this->priv_size();
1933 Вызывает Traits::move(ptr, boost::movelib::to_raw_pointer(p + 1), old_size - size_type(p - this->priv_addr()))
1936 Вызывает this->priv_size(old_size-1u)
1937 Возвращает iterator(ptr)
```

<a id="sym-1633026"></a>

## boost::container::basic_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1948 · function

```
iterator boost::container::basic_string::erase(const_iterator first,const_iterator last)
```

AST · строки 1948–1961

```
1950 Объявляет — CharT * f = const_cast<CharT*>(boost::movelib::to_raw_pointer(first));
1951 Если (first != last)
1952   Объявляет — const size_type num_erased = size_type(last - first);
1953   Объявляет — const size_type old_size = this->priv_size();
1954   Вызывает Traits::move(f, boost::movelib::to_raw_pointer(last), old_size + 1u - size_type(last - this->priv_addr()))
1957   Объявляет — const size_type new_length = old_size - num_erased;
1958   Вызывает this->priv_size(new_length)
1960 Возвращает iterator(f)
```

<a id="sym-1633027"></a>

## boost::container::basic_string::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1968 · function

```
void boost::container::basic_string::clear()
```

Границы Ctags · строки 1968–1978

```
1970 Если (this->is_short())
1971   Вызывает Traits::assign(*this->priv_short_addr(), CharT(0))
1972   Вызывает this->priv_short_size(0)
1974 Иначе
1975   Вызывает Traits::assign(*this->priv_long_addr(), CharT(0))
1976   Вызывает this->priv_long_size(0)
```

<a id="sym-1633028"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 1987 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,const basic_string & str)
```

Границы Ctags · строки 1987–1998

```
1989 Если (pos1 > this->size())
1990   Вызывает throw_out_of_range("basic_string::replace out of range position")
1991 Объявляет — const size_type len = dtl::min_value(n1, this->size() - pos1);
1992 Если (this->size() - len >= this->max_size() - str.size())
1993   Вызывает throw_length_error("basic_string::replace max_size() exceeded")
1994 Объявляет — const pointer addr = this->priv_addr();
1995 Возвращает this->replace( const_iterator(addr + difference_type(pos1)) , const_iterator(addr + difference_type(pos1 + len)) , str.begin(), str.end())
```

<a id="sym-1633029"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2003 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,BasicStringView<CharT,Traits> sv)
```

Границы Ctags · строки 2003–2006

```
2005 Возвращает this->replace(pos1, n1, sv.data(), sv.size())
```

<a id="sym-1633030"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2017 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,const basic_string & str,size_type pos2,size_type n2=npos)
```

Границы Ctags · строки 2017–2023

```
2020 Если (pos2 > str.size())
2021   Вызывает throw_out_of_range("basic_string::replace out of range position")
2022 Возвращает this->replace(pos1, n1, str.data()+pos2, dtl::min_value(n2, str.size() - pos2))
```

<a id="sym-1633031"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2032 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,BasicStringView<CharT,Traits> sv,size_type pos2,size_type n2=npos)
```

Границы Ctags · строки 2032–2038

```
2035 Если (pos2 > sv.size())
2036   Вызывает throw_out_of_range("basic_string::replace out of range position")
2037 Возвращает this->replace(pos1, n1, sv.data()+pos2, dtl::min_value(n2, sv.size() - pos2))
```

<a id="sym-1633032"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2054 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,const CharT * s,size_type n2)
```

Границы Ctags · строки 2054–2064

```
2056 Если (pos1 > this->size())
2057   Вызывает throw_out_of_range("basic_string::replace out of range position")
2058 Объявляет — const size_type len = dtl::min_value(n1, this->size() - pos1);
2059 Объявляет — const size_type max_sz = this->max_size();
2060 Если (n2 > max_sz || (this->size() - len) >= (max_sz - n2))
2061   Вызывает throw_length_error("basic_string::replace max_size() exceeded")
2062 Объявляет — const pointer addr = this->priv_addr() + pos1;
2063 Возвращает this->replace(addr, addr + difference_type(len), s, s + difference_type(n2))
```

<a id="sym-1633033"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2080 · function

```
basic_string & boost::container::basic_string::replace(size_type pos,size_type n1,const CharT * s)
```

Границы Ctags · строки 2080–2083

```
2082 Возвращает this->replace(pos, n1, s, Traits::length(s))
```

<a id="sym-1633034"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2093 · function

```
basic_string & boost::container::basic_string::replace(size_type pos1,size_type n1,size_type n2,CharT c)
```

Границы Ctags · строки 2093–2102

```
2095 Если (pos1 > this->size())
2096   Вызывает throw_out_of_range("basic_string::replace out of range position")
2097 Объявляет — const size_type len = dtl::min_value(n1, this->size() - pos1);
2098 Если (n2 > this->max_size() || this->size() - len >= this->max_size() - n2)
2099   Вызывает throw_length_error("basic_string::replace max_size() exceeded")
2100 Объявляет — const pointer addr = this->priv_addr();
2101 Возвращает this->replace(addr + difference_type(pos1), addr + difference_type(pos1 + len), n2, c)
```

<a id="sym-1633035"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2111 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,const basic_string & str)
```

Границы Ctags · строки 2111–2112

```
2112 Возвращает this->replace(i1, i2, str.data(), str.data()+str.size())
```

<a id="sym-1633036"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2122 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,const CharT * s,size_type n)
```

Границы Ctags · строки 2122–2123

```
2123 Возвращает this->replace(i1, i2, s, s + difference_type(n))
```

<a id="sym-1633037"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2133 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,const CharT * s)
```

Границы Ctags · строки 2133–2134

```
2134 Возвращает this->replace(i1, i2, s, s + Traits::length(s))
```

<a id="sym-1633038"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2143 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,size_type n,CharT c)
```

Границы Ctags · строки 2143–2155

```
2145 Объявляет — const size_type len = static_cast<size_type>(i2 - i1);
2146 Если (len >= n)
2147   Вызывает Traits::assign(const_cast<CharT*>(boost::movelib::to_raw_pointer(i1)), n, c)
2148   Вызывает erase(i1 + difference_type(n), i2)
2150 Иначе
2151   Вызывает Traits::assign(const_cast<CharT*>(boost::movelib::to_raw_pointer(i1)), len, c)
2152   Вызывает insert(i2, n - len, c)
2154 Возвращает *this
```

<a id="sym-1633039"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2165 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,InputIter j1,InputIter j2,typename dtl::disable_if_or<void,dtl::is_convertible<InputIter,size_type>,dtl::is_input_iterator<InputIter>>::type * =0)
```

Границы Ctags · строки 2165–2184

```
2175 Цикл — for ( ; i1 != i2 && j1 != j2; ++i1, ++j1)
2176   Вызывает Traits::assign(*const_cast<CharT*>(boost::movelib::to_raw_pointer(i1)), *j1)
2179 Если (j1 == j2)
2180   Вызывает this->erase(i1, i2)
2181 Иначе
2182   Вызывает this->insert(i2, j1, j2)
2183 Возвращает *this
```

<a id="sym-1633040"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2188 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,ForwardIter j1,ForwardIter j2,typename dtl::disable_if_or<void,dtl::is_convertible<ForwardIter,size_type>,dtl::is_not_input_iterator<ForwardIter>>::type * =0)
```

Границы Ctags · строки 2188–2209

```
2196 Объявляет — difference_type n = boost::container::iterator_distance(j1, j2);
2197 Объявляет — const difference_type len = i2 - i1;
2198 Если (len >= n)
2199   Вызывает this->priv_copy(j1, j2, const_cast<CharT*>(boost::movelib::to_raw_pointer(i1)))
2200   Вызывает this->erase(i1 + difference_type(n), i2)
2202 Иначе
2203   Объявляет — ForwardIter m = j1;
2204   Вызывает boost::container::iterator_advance(m, len)
2205   Вызывает this->priv_copy(j1, m, const_cast<CharT*>(boost::movelib::to_raw_pointer(i1)))
2206   Вызывает this->insert(i2, m, j2)
2208 Возвращает *this
```

<a id="sym-1633041"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2218 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,BasicStringView<CharT,Traits> sv)
```

Границы Ctags · строки 2218–2222

```
2220 Возвращает this->replace( static_cast<size_type>(i1 - this->cbegin()) , static_cast<size_type>(i2 - i1), sv)
```

<a id="sym-1633042"></a>

## boost::container::basic_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2230 · function

```
basic_string & boost::container::basic_string::replace(const_iterator i1,const_iterator i2,std::initializer_list<CharT> il)
```

Границы Ctags · строки 2230–2235

```
2232 Возвращает this->replace( static_cast<size_type>(i1 - this->cbegin()) , static_cast<size_type>(i2 - i1) , il.begin(), il.size())
```

<a id="sym-1633043"></a>

## boost::container::basic_string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2249 · function

```
size_type boost::container::basic_string::copy(CharT * s,size_type n,size_type pos=0) const
```

AST · строки 2249–2256

```
2251 Если (pos > this->size())
2252   Вызывает throw_out_of_range("basic_string::copy out of range position")
2253 Объявляет — const size_type len = dtl::min_value(n, this->size() - pos);
2254 Вызывает Traits::copy(s, boost::movelib::to_raw_pointer(this->priv_addr() + pos), len)
2255 Возвращает len
```

<a id="sym-1633044"></a>

## boost::container::basic_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2262 · function

```
void boost::container::basic_string::swap(basic_string & x)
```

Границы Ctags · строки 2262–2269

```
2266 Вызывает this->base_t::swap_data(x)
2267 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_swap::value> flag;
2268 Вызывает dtl::swap_alloc(this->alloc(), x.alloc(), flag)
```

<a id="sym-1633045"></a>

## boost::container::basic_string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2283 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const CharT * boost::container::basic_string::c_str() const
```

Границы Ctags · строки 2283–2284

```
2284 Возвращает boost::movelib::to_raw_pointer(this->priv_addr())
```

<a id="sym-1633046"></a>

## boost::container::basic_string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2292 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const CharT * boost::container::basic_string::data() const
```

Границы Ctags · строки 2292–2293

```
2293 Возвращает boost::movelib::to_raw_pointer(this->priv_addr())
```

<a id="sym-1633047"></a>

## boost::container::basic_string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2299 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD CharT * boost::container::basic_string::data()
```

Границы Ctags · строки 2299–2300

```
2300 Возвращает boost::movelib::to_raw_pointer(this->priv_addr())
```

<a id="sym-1633048"></a>

## boost::container::basic_string::operator BasicStringView<CharT,Traits>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2307 · function

```
boost::container::basic_string::operator BasicStringView<CharT,Traits>() const
```

Границы Ctags · строки 2307–2308

```
2308 Возвращает this->to_view< BasicStringView<CharT, Traits> >()
```

<a id="sym-1633049"></a>

## boost::container::basic_string::to_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2319 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD BasicStringView boost::container::basic_string::to_view() const
```

Границы Ctags · строки 2319–2320

```
2320 Возвращает BasicStringView(this->data(), this->size())
```

<a id="sym-1633050"></a>

## boost::container::basic_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2337 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find(const basic_string & s,size_type pos=0) const
```

AST · строки 2337–2338

```
2338 Возвращает find(s.c_str(), pos, s.size())
```

<a id="sym-1633051"></a>

## boost::container::basic_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2350 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find(BasicStringView<CharT,Traits> sv,size_type pos=0) const
```

AST · строки 2350–2351

```
2351 Возвращает this->find(sv.data(), pos, sv.size())
```

<a id="sym-1633052"></a>

## boost::container::basic_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2359 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2359–2372

```
2361 Если (pos + n > this->size())
2362   Возвращает npos
2363 Иначе
2364   Объявляет — const pointer addr = this->priv_addr();
2365   Объявляет — pointer finish = addr + difference_type(this->priv_size());
2366   Объявляет — const const_iterator result = boost::container::search(boost::movelib::to_raw_pointer(addr + difference_type(pos)), boost::movelib::to_raw_pointer(finish), s, s + difference_type(n), Eq_traits<Traits>());
2370   Возвращает result != finish ? size_type(result - begin()) : npos
```

<a id="sym-1633053"></a>

## boost::container::basic_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2380 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find(const CharT * s,size_type pos=0) const
```

AST · строки 2380–2381

```
2381 Возвращает this->find(s, pos, Traits::length(s))
```

<a id="sym-1633054"></a>

## boost::container::basic_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2387 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find(CharT c,size_type pos=0) const
```

AST · строки 2387–2400

```
2389 Объявляет — const size_type sz = this->size();
2390 Если (pos >= sz)
2391   Возвращает npos
2392 Иначе
2393   Объявляет — const pointer addr = this->priv_addr();
2394   Объявляет — pointer finish = addr + difference_type(sz);
2395   Объявляет — const const_iterator result = boost::container::find_if(addr + difference_type(pos), finish, boost::container::bind2nd(Eq_traits<Traits>(), c));
2398   Возвращает result != finish ? size_type(result - begin()) : npos
```

<a id="sym-1633055"></a>

## boost::container::basic_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2411 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::rfind(const basic_string & str,size_type pos=npos) const
```

AST · строки 2411–2412

```
2412 Возвращает this->rfind(str.c_str(), pos, str.size())
```

<a id="sym-1633056"></a>

## boost::container::basic_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2424 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::rfind(BasicStringView<CharT,Traits> sv,size_type pos=npos) const
```

AST · строки 2424–2425

```
2425 Возвращает this->rfind(sv.data(), pos, sv.size())
```

<a id="sym-1633057"></a>

## boost::container::basic_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2433 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::rfind(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2433–2447

```
2435 Объявляет — const size_type len = this->size();
2437 Если (n > len)
2438   Возвращает npos
2439 Иначе
2439   Если (n == 0)
2440     Возвращает dtl::min_value(len, pos)
2441   Иначе
2442     Объявляет — const const_iterator last = begin() + difference_type(dtl::min_value(len - n, pos) + n);
2443     Объявляет — const const_iterator result = boost::container::find_end (begin(), last, s, s + difference_type(n), Eq_traits<Traits>());
2445     Возвращает result != last ? size_type(result - begin()) : npos
```

<a id="sym-1633058"></a>

## boost::container::basic_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2456 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::rfind(const CharT * s,size_type pos=npos) const
```

AST · строки 2456–2457

```
2457 Возвращает this->rfind(s, pos, Traits::length(s))
```

<a id="sym-1633059"></a>

## boost::container::basic_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2463 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::rfind(CharT c,size_type pos=npos) const
```

AST · строки 2463–2476

```
2465 Объявляет — const size_type len = this->size();
2467 Если (len < 1)
2468   Возвращает npos
2469 Иначе
2470   Объявляет — const const_iterator last = begin() + dtl::min_value(len - 1, pos) + 1;
2471   Объявляет — const_reverse_iterator rresult = boost::container::find_if(const_reverse_iterator(last), rend(), boost::container::bind2nd(Eq_traits<Traits>(), c));
2474   Возвращает rresult != rend() ? size_type((rresult.base() - 1) - begin()) : npos
```

<a id="sym-1633060"></a>

## boost::container::basic_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2486 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_of(const basic_string & str,size_type pos=0) const
```

AST · строки 2486–2487

```
2487 Возвращает this->find_first_of(str.c_str(), pos, str.size())
```

<a id="sym-1633061"></a>

## boost::container::basic_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2498 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_of(BasicStringView<CharT,Traits> sv,size_type pos=0) const
```

AST · строки 2498–2499

```
2499 Возвращает this->find_first_of(sv.data(), pos, sv.size())
```

<a id="sym-1633062"></a>

## boost::container::basic_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2507 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_of(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2507–2519

```
2509 Объявляет — const size_type sz = this->size();
2510 Если (pos >= sz)
2511   Возвращает npos
2512 Иначе
2513   Объявляет — const pointer addr = this->priv_addr();
2514   Объявляет — pointer finish = addr + difference_type(sz);
2515   Объявляет — const_iterator result = boost::container::find_first_of (addr + difference_type(pos), finish, s, s + difference_type(n), Eq_traits<Traits>());
2517   Возвращает result != finish ? size_type(result - this->begin()) : npos
```

<a id="sym-1633063"></a>

## boost::container::basic_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2527 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_of(const CharT * s,size_type pos=0) const
```

AST · строки 2527–2528

```
2528 Возвращает this->find_first_of(s, pos, Traits::length(s))
```

<a id="sym-1633064"></a>

## boost::container::basic_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2536 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_of(CharT c,size_type pos=0) const
```

Возвращает результат this->find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2536–2537

```
2537 Возвращает this->find(c, pos)
```

<a id="sym-1633065"></a>

## boost::container::basic_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2547 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_of(const basic_string & str,size_type pos=npos) const
```

AST · строки 2547–2548

```
2548 Возвращает this->find_last_of(str.c_str(), pos, str.size())
```

<a id="sym-1633066"></a>

## boost::container::basic_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2559 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_of(BasicStringView<CharT,Traits> sv,size_type pos=npos) const
```

AST · строки 2559–2560

```
2560 Возвращает this->find_last_of(sv.data(), pos, sv.size())
```

<a id="sym-1633067"></a>

## boost::container::basic_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2568 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_of(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2568–2582

```
2570 Объявляет — const size_type len = this->size();
2572 Если (len < 1)
2573   Возвращает npos
2574 Иначе
2575   Объявляет — const pointer addr = this->priv_addr();
2576   Объявляет — const const_iterator last = addr + difference_type(dtl::min_value(len - 1, pos) + 1);
2577   Объявляет — const const_reverse_iterator rresult = boost::container::find_first_of(const_reverse_iterator(last), rend(), s, s + difference_type(n), Eq_traits<Traits>());
2580   Возвращает rresult != rend() ? size_type((rresult.base() - 1) - addr) : npos
```

<a id="sym-1633068"></a>

## boost::container::basic_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2590 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_of(const CharT * s,size_type pos=npos) const
```

AST · строки 2590–2591

```
2591 Возвращает this->find_last_of(s, pos, Traits::length(s))
```

<a id="sym-1633069"></a>

## boost::container::basic_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2597 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_of(CharT c,size_type pos=npos) const
```

Возвращает результат this->rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2597–2598

```
2598 Возвращает this->rfind(c, pos)
```

<a id="sym-1633070"></a>

## boost::container::basic_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2609 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_not_of(const basic_string & str,size_type pos=0) const
```

AST · строки 2609–2610

```
2610 Возвращает this->find_first_not_of(str.c_str(), pos, str.size())
```

<a id="sym-1633071"></a>

## boost::container::basic_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2622 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_not_of(BasicStringView<CharT,Traits> sv,size_type pos=0) const
```

AST · строки 2622–2623

```
2623 Возвращает this->find_first_not_of(sv.data(), pos, sv.size())
```

<a id="sym-1633072"></a>

## boost::container::basic_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2631 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_not_of(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2631–2642

```
2633 Если (pos > this->size())
2634   Возвращает npos
2635 Иначе
2636   Объявляет — const pointer addr = this->priv_addr();
2637   Объявляет — const pointer finish = addr + difference_type(this->priv_size());
2638   Объявляет — const const_iterator result = boost::container::find_if (addr + difference_type(pos), finish, Not_within_traits<Traits>(s, s + difference_type(n)));
2640   Возвращает result != finish ? size_type(result - addr) : npos
```

<a id="sym-1633073"></a>

## boost::container::basic_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2650 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_not_of(const CharT * s,size_type pos=0) const
```

AST · строки 2650–2651

```
2651 Возвращает this->find_first_not_of(s, pos, Traits::length(s))
```

<a id="sym-1633074"></a>

## boost::container::basic_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2657 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_first_not_of(CharT c,size_type pos=0) const
```

AST · строки 2657–2669

```
2659 Если (pos > this->size())
2660   Возвращает npos
2661 Иначе
2662   Объявляет — const pointer addr = this->priv_addr();
2663   Объявляет — const pointer finish = addr + difference_type(this->priv_size());
2664   Объявляет — const const_iterator result = boost::container::find_if(addr + difference_type(pos), finish, boost::container::not1(boost::container::bind2nd(Eq_traits<Traits>(), c)));
2667   Возвращает result != finish ? size_type(result - begin()) : npos
```

<a id="sym-1633075"></a>

## boost::container::basic_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2679 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_not_of(const basic_string & str,size_type pos=npos) const
```

AST · строки 2679–2680

```
2680 Возвращает this->find_last_not_of(str.c_str(), pos, str.size())
```

<a id="sym-1633076"></a>

## boost::container::basic_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2691 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_not_of(BasicStringView<CharT,Traits> sv,size_type pos=npos) const
```

AST · строки 2691–2692

```
2692 Возвращает this->find_last_not_of(sv.data(), pos, sv.size())
```

<a id="sym-1633077"></a>

## boost::container::basic_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2700 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_not_of(const CharT * s,size_type pos,size_type n) const
```

AST · строки 2700–2713

```
2702 Объявляет — const size_type len = this->size();
2704 Если (len < 1)
2705   Возвращает npos
2706 Иначе
2707   Объявляет — const const_iterator last = begin() + dtl::min_value(len - 1, pos) + 1;
2708   Объявляет — const const_reverse_iterator rresult = boost::container::find_if(const_reverse_iterator(last), rend(), Not_within_traits<Traits>(s, s + difference_type(n)));
2711   Возвращает rresult != rend() ? size_type((rresult.base() - 1) - begin()) : npos
```

<a id="sym-1633078"></a>

## boost::container::basic_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2721 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_not_of(const CharT * s,size_type pos=npos) const
```

AST · строки 2721–2722

```
2722 Возвращает this->find_last_not_of(s, pos, Traits::length(s))
```

<a id="sym-1633079"></a>

## boost::container::basic_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2728 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::basic_string::find_last_not_of(CharT c,size_type pos=npos) const
```

AST · строки 2728–2741

```
2730 Объявляет — const size_type len = this->size();
2732 Если (len < 1)
2733   Возвращает npos
2734 Иначе
2735   Объявляет — const const_iterator last = begin() + dtl::min_value(len - 1, pos) + 1;
2736   Объявляет — const const_reverse_iterator rresult = boost::container::find_if(const_reverse_iterator(last), rend(), boost::container::not1(boost::container::bind2nd(Eq_traits<Traits>(), c)));
2739   Возвращает rresult != rend() ? size_type((rresult.base() - 1) - begin()) : npos
```

<a id="sym-1633080"></a>

## boost::container::basic_string::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2752 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD basic_string boost::container::basic_string::substr(size_type pos=0,size_type n=npos) const
```

AST · строки 2752–2759

```
2754 Если (pos > this->size())
2755   Вызывает throw_out_of_range("basic_string::substr out of range position")
2756 Объявляет — const pointer addr = this->priv_addr();
2757 Возвращает basic_string(addr + difference_type(pos), addr + difference_type(pos + dtl::min_value(n, size() - pos)), this->alloc())
```

<a id="sym-1633081"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2771 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(const basic_string & str) const
```

AST · строки 2771–2776

```
2773 Объявляет — const pointer addr = this->priv_addr();
2774 Объявляет — const pointer str_addr = str.priv_addr();
2775 Возвращает this->s_compare(addr, addr + difference_type(this->priv_size()), str_addr, str_addr + difference_type(str.priv_size()))
```

<a id="sym-1633082"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2783 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(BasicStringView<CharT,Traits> sv) const
```

AST · строки 2783–2787

```
2785 Объявляет — const pointer addr = this->priv_addr();
2786 Возвращает this->s_compare(addr, addr + difference_type(this->priv_size()), sv.data(), sv.data() + difference_type(sv.size()))
```

<a id="sym-1633083"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2799 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,const basic_string & str) const
```

AST · строки 2799–2808

```
2801 Если (pos1 > this->size())
2802   Вызывает throw_out_of_range("basic_string::compare out of range position")
2803 Объявляет — const pointer addr = this->priv_addr();
2804 Объявляет — const pointer str_addr = str.priv_addr();
2805 Возвращает this->s_compare(addr + difference_type(pos1), addr + difference_type(pos1 + dtl::min_value(n1, this->size() - pos1)), str_addr, str_addr + difference_type(str.priv_size()))
```

<a id="sym-1633084"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2817 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,BasicStringView<CharT,Traits> sv) const
```

AST · строки 2817–2825

```
2819 Если (pos1 > this->size())
2820   Вызывает throw_out_of_range("basic_string::compare out of range position")
2821 Объявляет — const pointer addr = this->priv_addr() + pos1;
2822 Объявляет — const CharT* str_addr = sv.data();
2823 Возвращает this->s_compare(addr, addr + difference_type(dtl::min_value(n1, this->size() - pos1)), str_addr, str_addr + sv.size())
```

<a id="sym-1633085"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2836 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,const basic_string & str,size_type pos2,size_type n2=npos) const
```

AST · строки 2836–2844

```
2838 Если (pos1 > this->size() || pos2 > str.size())
2839   Вызывает throw_out_of_range("basic_string::compare out of range position")
2840 Объявляет — const pointer addr = this->priv_addr() + pos1;
2841 Объявляет — const pointer str_addr = str.priv_addr() + pos2;
2842 Возвращает this->s_compare(addr, addr + difference_type(dtl::min_value(n1, this->size() - pos1)), str_addr, str_addr + difference_type(dtl::min_value(n2, str.size() - pos2)))
```

<a id="sym-1633086"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2856 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,BasicStringView<CharT,Traits> sv,size_type pos2,size_type n2) const
```

AST · строки 2856–2864

```
2858 Если (pos1 > this->size() || pos2 > sv.size())
2859   Вызывает throw_out_of_range("basic_string::compare out of range position")
2860 Объявляет — const pointer addr = this->priv_addr() + pos1;
2861 Объявляет — const CharT * str_addr = sv.data() + pos2;
2862 Возвращает this->s_compare(addr, addr + difference_type(dtl::min_value(n1, this->size() - pos1)), str_addr, str_addr + difference_type(dtl::min_value(n2, sv.size() - pos2)))
```

<a id="sym-1633087"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2870 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(const CharT * s) const
```

AST · строки 2870–2874

```
2872 Объявляет — const pointer addr = this->priv_addr();
2873 Возвращает this->s_compare(addr, addr + difference_type(this->priv_size()), s, s + Traits::length(s))
```

<a id="sym-1633088"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2882 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,const CharT * s,size_type n2) const
```

AST · строки 2882–2890

```
2884 Если (pos1 > this->size())
2885   Вызывает throw_out_of_range("basic_string::compare out of range position")
2886 Объявляет — const pointer addr = this->priv_addr();
2887 Возвращает this->s_compare( addr + difference_type(pos1), addr + difference_type(pos1 + dtl::min_value(n1, this->size() - pos1)), s, s + difference_type(n2))
```

<a id="sym-1633089"></a>

## boost::container::basic_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2898 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD int boost::container::basic_string::compare(size_type pos1,size_type n1,const CharT * s) const
```

AST · строки 2898–2899

```
2899 Возвращает this->compare(pos1, n1, s, Traits::length(s))
```

<a id="sym-1633090"></a>

## boost::container::basic_string::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2903 · function

```
void boost::container::basic_string::priv_move_assign(BOOST_RV_REF (basic_string)x,dtl::bool_<true>)
```

AST · строки 2903–2913

```
2906 Вызывает this->clear()
2908 Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_move_assignment::value> flag;
2910 Вызывает dtl::move_alloc(this->alloc(), x.alloc(), flag)
2912 Вызывает this->swap_data(x)
```

<a id="sym-1633091"></a>

## boost::container::basic_string::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2915 · function

```
void boost::container::basic_string::priv_move_assign(BOOST_RV_REF (basic_string)x,dtl::bool_<false>)
```

AST · строки 2915–2925

```
2919 Если (this->alloc() == x.alloc())
2920   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
2922 Иначе
2923   Вызывает this->assign(x.begin(), x.end())
```

<a id="sym-1633092"></a>

## boost::container::basic_string::priv_reserve_no_null_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2927 · function

```
bool boost::container::basic_string::priv_reserve_no_null_end(size_type res_arg)
```

AST · строки 2927–2951

```
2929 Если (res_arg > this->max_size())
2930   Вызывает throw_length_error("basic_string::reserve max_size() exceeded")
2933 Объявляет — const bool do_alloc = this->capacity() < res_arg;
2934 Если (do_alloc)
2936   Объявляет — size_type n = res_arg + 1;
2937   Объявляет — size_type new_cap = this->next_capacity(n);
2938   Объявляет — pointer reuse = 0;
2939   Объявляет — pointer new_start = this->allocation_command(allocate_new, n, new_cap, reuse);
2941   Объявляет — const pointer addr = this->priv_addr();
2942   Объявляет — size_type new_length = priv_uninitialized_copy (addr, addr + difference_type(this->priv_size()), new_start);
2944   Вызывает this->deallocate_block()
2945   Вызывает this->assure_long()
2946   Вызывает this->priv_long_addr(new_start)
2947   Вызывает this->priv_long_size(new_length)
2948   Вызывает this->priv_storage(new_cap)
2950 Возвращает do_alloc
```

<a id="sym-1633093"></a>

## boost::container::basic_string::priv_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2953 · function

```
void boost::container::basic_string::priv_reserve(size_type res_arg)
```

AST · строки 2953–2957

```
2955 Если (this->priv_reserve_no_null_end(res_arg))
2956   Вызывает this->priv_terminate_string()
```

<a id="sym-1633094"></a>

## boost::container::basic_string::s_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2960 · function

```
int boost::container::basic_string::s_compare(It1 f1,It1 l1,It2 f2,It2 l2)
```

AST · строки 2960–2968

```
2962 Объявляет — const std::size_t n1 = std::size_t(l1 - f1);
2963 Объявляет — const std::size_t n2 = std::size_t(l2 - f2);
2964 Объявляет — const int cmp = Traits::compare(boost::movelib::to_raw_pointer(f1), boost::movelib::to_raw_pointer(f2), dtl::min_value(n1, n2));
2967 Возвращает cmp != 0 ? cmp : (n1 < n2 ? -1 : (n1 > n2 ? 1 : 0))
```

<a id="sym-1633095"></a>

## boost::container::basic_string::priv_shrink_to_fit_dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 2971 · function

```
void boost::container::basic_string::priv_shrink_to_fit_dynamic_buffer(AllocVersion,typename dtl::enable_if<dtl::is_same<AllocVersion,version_1>>::type * =0)
```

AST с фрагментами · строки 2971–2998

```
2976 Объявляет — size_type real_cap = 0;
2977 Объявляет — const pointer long_addr = this->priv_long_addr();
2978 Объявляет — const size_type long_size = this->priv_long_size();
2979 Объявляет — const size_type long_storage = this->priv_long_storage();
2981 Операция — BOOST_CONTAINER_TRY{ pointer reuse = 0
2983 Записывает в real_cap значение long_size+1
2984 Объявляет — const pointer ret = this->allocation_command(allocate_new, long_size+1, real_cap, reuse);
2986 Вызывает Traits::copy( boost::movelib::to_raw_pointer(ret) , boost::movelib::to_raw_pointer(this->priv_long_addr()) , long_size+1)
2989 Вызывает this->priv_long_addr(ret)
2990 Вызывает this->priv_storage(real_cap)
2992 Вызывает this->alloc().deallocate(long_addr, long_storage)
```

<a id="sym-1633096"></a>

## boost::container::basic_string::priv_shrink_to_fit_dynamic_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3001 · function

```
void boost::container::basic_string::priv_shrink_to_fit_dynamic_buffer(AllocVersion,typename dtl::enable_if<dtl::is_same<AllocVersion,version_2>>::type * =0)
```

AST · строки 3001–3011

```
3005 Объявляет — size_type received_size = this->priv_long_size()+1;
3006 Объявляет — pointer hint = this->priv_long_addr();
3007 Если (this->alloc().allocation_command ( shrink_in_place | nothrow_allocation, this->priv_long_storage(), received_size, hint))
3009   Вызывает this->priv_storage(received_size)
```

<a id="sym-1633097"></a>

## boost::container::basic_string::priv_construct_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3013 · function

```
void boost::container::basic_string::priv_construct_null(pointer p)
```

AST · строки 3013–3014

```
3014 Вызывает traits_type::assign(*p, CharT())
```

<a id="sym-1633098"></a>

## boost::container::basic_string::priv_terminate_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3018 · function

```
void boost::container::basic_string::priv_terminate_string()
```

AST · строки 3018–3019

```
3019 Вызывает this->priv_construct_null(this->priv_end_addr())
```

<a id="sym-1633099"></a>

## boost::container::basic_string::priv_uninitialized_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3022 · function

```
size_type boost::container::basic_string::priv_uninitialized_copy(InpIt first,InpIt last,FwdIt dest)
```

AST · строки 3022–3031

```
3025 Объявляет — size_type constructed = 0;
3027 Цикл — for (; first != last; ++dest, ++first, ++constructed)
3028   Вызывает traits_type::assign(*dest, *first)
3030 Возвращает constructed
```

<a id="sym-1633100"></a>

## boost::container::basic_string::priv_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3034 · function

```
void boost::container::basic_string::priv_copy(InputIterator first,InputIterator last,OutIterator result)
```

AST · строки 3034–3038

```
3036 Цикл — for ( ; first != last; ++first, ++result)
3037   Вызывает Traits::assign(*result, *first)
```

<a id="sym-1633101"></a>

## boost::container::basic_string::priv_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3040 · function

```
void boost::container::basic_string::priv_copy(const CharT * first,const CharT * last,CharT * result)
```

AST · строки 3040–3041

```
3041 Вызывает Traits::copy(result, first, std::size_t(last - first))
```

<a id="sym-1633102"></a>

## boost::container::basic_string::priv_replace_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3044 · function

```
basic_string & boost::container::basic_string::priv_replace_dispatch(const_iterator first,const_iterator last,Integer n,Integer x,dtl::true_)
```

Границы Ctags · строки 3044–3047

```
3047 Возвращает this->replace(first, last, (size_type) n, (CharT) x)
```

<a id="sym-1633103"></a>

## boost::container::basic_string::priv_replace_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3050 · function

```
basic_string & boost::container::basic_string::priv_replace_dispatch(const_iterator first,const_iterator last,InputIter f,InputIter l,dtl::false_)
```

Границы Ctags · строки 3050–3056

```
3054 Операция — typedef typename boost::container::iterator_traits<InputIter>::iterator_category Category;
3055 Возвращает this->priv_replace(first, last, f, l, Category())
```

<a id="sym-1633104"></a>

## boost::container::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3064 · prototype

```
boost::container::basic_string(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633105"></a>

## boost::container::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3068 · prototype

```
boost::container::basic_string(InputIterator,InputIterator,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633106"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3114 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3114–3124

```
3117 Операция — typedef basic_string<CharT,Traits,Allocator> str_t;
3118 Операция — typedef typename str_t::reserve_t reserve_t;
3119 Объявляет — reserve_t reserve;
3120 Объявляет — str_t result(reserve, x.size() + y.size(), x.get_stored_allocator());
3121 Вызывает result.append(x)
3122 Вызывает result.append(y)
3123 Возвращает result
```

<a id="sym-1633107"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3127 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(BOOST_RV_REF_BEG basic_string<CharT,Traits,Allocator> BOOST_RV_REF_END x,BOOST_RV_REF_BEG basic_string<CharT,Traits,Allocator> BOOST_RV_REF_END y)
```

AST · строки 3127–3133

```
3131 Обновляет x операцией += с y
3132 Возвращает boost::move(x)
```

<a id="sym-1633108"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3136 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(BOOST_RV_REF_BEG basic_string<CharT,Traits,Allocator> BOOST_RV_REF_END x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3136–3142

```
3140 Обновляет x операцией += с y
3141 Возвращает boost::move(x)
```

<a id="sym-1633109"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3145 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(const basic_string<CharT,Traits,Allocator> & x,BOOST_RV_REF_BEG basic_string<CharT,Traits,Allocator> BOOST_RV_REF_END y)
```

AST · строки 3145–3151

```
3149 Вызывает y.insert(y.begin(), x.begin(), x.end())
3150 Возвращает boost::move(y)
```

<a id="sym-1633110"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3154 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(const CharT * s,basic_string<CharT,Traits,Allocator> y)
```

AST · строки 3154–3159

```
3157 Вызывает y.insert(y.begin(), s, s + Traits::length(s))
3158 Возвращает y
```

<a id="sym-1633111"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3162 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(basic_string<CharT,Traits,Allocator> x,const CharT * s)
```

AST · строки 3162–3167

```
3165 Обновляет x операцией += с s
3166 Возвращает x
```

<a id="sym-1633112"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3170 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(CharT c,basic_string<CharT,Traits,Allocator> y)
```

AST · строки 3170–3175

```
3173 Вызывает y.insert(y.begin(), c)
3174 Возвращает y
```

<a id="sym-1633113"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3178 · function

```
basic_string<CharT,Traits,Allocator> boost::container::operator +(basic_string<CharT,Traits,Allocator> x,const CharT c)
```

AST · строки 3178–3183

```
3181 Обновляет x операцией += с c
3182 Возвращает x
```

<a id="sym-1633114"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3189 · function

```
bool boost::container::operator ==(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3189–3193

```
3191 Возвращает x.size() == y.size() && Traits::compare(x.data(), y.data(), x.size()) == 0
```

<a id="sym-1633115"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3197 · function

```
bool boost::container::operator ==(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3197–3201

```
3199 Объявляет — typename basic_string<CharT,Traits,Allocator>::size_type n = Traits::length(s);
3200 Возвращает n == y.size() && Traits::compare(s, y.data(), n) == 0
```

<a id="sym-1633116"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3205 · function

```
bool boost::container::operator ==(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

AST · строки 3205–3209

```
3207 Объявляет — typename basic_string<CharT,Traits,Allocator>::size_type n = Traits::length(s);
3208 Возвращает x.size() == n && Traits::compare(x.data(), s, n) == 0
```

<a id="sym-1633117"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3235 · function

```
bool boost::container::operator !=(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3235–3236

```
3236 Возвращает !(x == y)
```

<a id="sym-1633118"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3240 · function

```
bool boost::container::operator !=(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3240–3241

```
3241 Возвращает !(s == y)
```

<a id="sym-1633119"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3245 · function

```
bool boost::container::operator !=(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

AST · строки 3245–3246

```
3246 Возвращает !(x == s)
```

<a id="sym-1633120"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3268 · function

```
bool boost::container::operator <(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3268–3271

```
3270 Возвращает x.compare(y) < 0
```

<a id="sym-1633121"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3275 · function

```
bool boost::container::operator <(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3275–3278

```
3277 Возвращает y.compare(s) > 0
```

<a id="sym-1633122"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3282 · function

```
bool boost::container::operator <(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

AST · строки 3282–3285

```
3284 Возвращает x.compare(s) < 0
```

<a id="sym-1633123"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3305 · function

```
bool boost::container::operator >(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 3305–3307

```
3306 Возвращает y < x
```

<a id="sym-1633124"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3311 · function

```
bool boost::container::operator >(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда s.

AST · строки 3311–3313

```
3312 Возвращает y < s
```

<a id="sym-1633125"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3317 · function

```
bool boost::container::operator >(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

Результат определяет оператор < для левого операнда s и правого операнда x.

AST · строки 3317–3320

```
3319 Возвращает s < x
```

<a id="sym-1633126"></a>

## boost::container::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3324 · function

```
boost::container::BOOST_CONTAINER_DOC1ST(bool,typename dtl::disable_if<is_string<BasicStringView<CharT BOOST_MOVE_I Traits>> BOOST_MOVE_I bool>::type)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

Границы Ctags · строки 3324–3328

```
3328 Возвращает y < x
```

<a id="sym-1633127"></a>

## boost::container::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3332 · function

```
boost::container::BOOST_CONTAINER_DOC1ST(bool,typename dtl::disable_if<is_string<BasicStringView<CharT BOOST_MOVE_I Traits>> BOOST_MOVE_I bool>::type)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

Границы Ctags · строки 3332–3336

```
3336 Возвращает y < x
```

<a id="sym-1633128"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3340 · function

```
bool boost::container::operator <=(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3340–3343

```
3342 Возвращает !(y < x)
```

<a id="sym-1633129"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3347 · function

```
bool boost::container::operator <=(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3347–3348

```
3348 Возвращает !(y < s)
```

<a id="sym-1633130"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3352 · function

```
bool boost::container::operator <=(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

AST · строки 3352–3353

```
3353 Возвращает !(s < x)
```

<a id="sym-1633131"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3374 · function

```
bool boost::container::operator >=(const basic_string<CharT,Traits,Allocator> & x,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3374–3376

```
3376 Возвращает !(x < y)
```

<a id="sym-1633132"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3380 · function

```
bool boost::container::operator >=(const CharT * s,const basic_string<CharT,Traits,Allocator> & y)
```

AST · строки 3380–3381

```
3381 Возвращает !(s < y)
```

<a id="sym-1633133"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3385 · function

```
bool boost::container::operator >=(const basic_string<CharT,Traits,Allocator> & x,const CharT * s)
```

AST · строки 3385–3386

```
3386 Возвращает !(x < s)
```

<a id="sym-1633134"></a>

## boost::container::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3390 · function

```
boost::container::BOOST_CONTAINER_DOC1ST(bool,typename dtl::disable_if<is_string<BasicStringView<CharT BOOST_MOVE_I Traits>> BOOST_MOVE_I bool>::type)
```

Границы Ctags · строки 3390–3394

```
3394 Возвращает !(x < y)
```

<a id="sym-1633135"></a>

## boost::container::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3398 · function

```
boost::container::BOOST_CONTAINER_DOC1ST(bool,typename dtl::disable_if<is_string<BasicStringView<CharT BOOST_MOVE_I Traits>> BOOST_MOVE_I bool>::type)
```

Границы Ctags · строки 3398–3402

```
3402 Возвращает !(x < y)
```

<a id="sym-1633136"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3406 · function

```
void boost::container::swap(basic_string<CharT,Traits,Allocator> & x,basic_string<CharT,Traits,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3406–3408

```
3408 Вызывает x.swap(y)
```

<a id="sym-1633137"></a>

## boost::container::dtl::string_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3416 · function

```
bool boost::container::dtl::string_fill(std::basic_ostream<CharT,Traits> & os,std::basic_streambuf<CharT,Traits> * buf,std::size_t n)
```

AST · строки 3416–3427

```
3420 Объявляет — CharT f = os.fill();
3421 Объявляет — std::size_t i;
3422 Объявляет — bool ok = true;
3424 Цикл — for (i = 0; i < n; i++)
3425   Записывает в ok значение ok && !Traits::eq_int_type(buf->sputc(f), Traits::eof())
3426 Возвращает ok
```

<a id="sym-1633138"></a>

## boost::container::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3434 · function

```
std::basic_ostream<CharT,Traits> & boost::container::operator <<(std::basic_ostream<CharT,Traits> & os,const basic_string<CharT,Traits,Allocator> & s)
```

AST · строки 3434–3464

```
3436 Объявляет — typename std::basic_ostream<CharT, Traits>::sentry sentry(os);
3437 Объявляет — bool ok = false;
3439 Если (sentry)
3440   Записывает в ok значение true
3441   Объявляет — typename basic_string<CharT,Traits,Allocator>::size_type n = s.size();
3442   Объявляет — typename basic_string<CharT,Traits,Allocator>::size_type pad_len = 0;
3443   Объявляет — const bool left = (os.flags() & std::ios::left) != 0;
3444   Объявляет — const std::size_t w = os.width(0);
3445   Объявляет — std::basic_streambuf<CharT, Traits>* buf = os.rdbuf();
3447   Если (w != 0 && n < w)
3448     Записывает в pad_len значение w - n
3450   Если (!left)
3451     Записывает в ok значение dtl::string_fill(os, buf, pad_len)
3453   Записывает в ok значение ok && buf->sputn(s.data(), std::streamsize(n)) == std::streamsize(n)
3456   Если (left)
3457     Записывает в ok значение ok && dtl::string_fill(os, buf, pad_len)
3460 Если (!ok)
3461   Вызывает os.setstate(std::ios_base::failbit)
3463 Возвращает os
```

<a id="sym-1633139"></a>

## boost::container::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3469 · function

```
std::basic_istream<CharT,Traits> & boost::container::operator >>(std::basic_istream<CharT,Traits> & is,basic_string<CharT,Traits,Allocator> & s)
```

AST · строки 3469–3512

```
3471 Объявляет — typename std::basic_istream<CharT, Traits>::sentry sentry(is);
3473 Если (sentry)
3474   Объявляет — std::basic_streambuf<CharT, Traits>* buf = is.rdbuf();
3475   Объявляет — const std::ctype<CharT>& ctype = std::use_facet<std::ctype<CharT> >(is.getloc());
3477   Вызывает s.clear()
3478   Объявляет — std::size_t n = is.width(0);
3479   Если (n == 0)
3480     Записывает в n значение static_cast<std::size_t>(-1)
3481   Иначе
3482     Вызывает s.reserve(n)
3484   Цикл с условием — while (n-- > 0)
3485     Объявляет — typename Traits::int_type c1 = buf->sbumpc();
3487     Если (Traits::eq_int_type(c1, Traits::eof()))
3488       Вызывает is.setstate(std::ios_base::eofbit)
3489       Выходит из ближайшего цикла или switch — break;
3491     Иначе
3492       Объявляет — CharT c = Traits::to_char_type(c1);
3494       Если (ctype.is(std::ctype<CharT>::space, c))
3495         Если (Traits::eq_int_type(buf->sputbackc(c), Traits::eof()))
3496           Вызывает is.setstate(std::ios_base::failbit)
3497         Выходит из ближайшего цикла или switch — break;
3499       Иначе
3500         Вызывает s.push_back(c)
3505   Если (s.size() == 0)
3506     Вызывает is.setstate(std::ios_base::failbit)
3508 Иначе
3509   Вызывает is.setstate(std::ios_base::failbit)
3511 Возвращает is
```

<a id="sym-1633140"></a>

## boost::container::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3516 · function

```
std::basic_istream<CharT,Traits> & boost::container::getline(std::istream & is,basic_string<CharT,Traits,Allocator> & s,CharT delim)
```

AST · строки 3516–3544

```
3518 Объявляет — typename basic_string<CharT,Traits,Allocator>::size_type nread = 0;
3519 Объявляет — typename std::basic_istream<CharT, Traits>::sentry sentry(is, true);
3520 Если (sentry)
3521   Объявляет — std::basic_streambuf<CharT, Traits>* buf = is.rdbuf();
3522   Вызывает s.clear()
3524   Цикл с условием — while (nread < s.max_size())
3525     Объявляет — int c1 = buf->sbumpc();
3526     Если (Traits::eq_int_type(c1, Traits::eof()))
3527       Вызывает is.setstate(std::ios_base::eofbit)
3528       Выходит из ближайшего цикла или switch — break;
3530     Иначе
3531       Операция — ++nread
3532       Объявляет — CharT c = Traits::to_char_type(c1);
3533       Если (!Traits::eq(c, delim))
3534         Вызывает s.push_back(c)
3535       Иначе
3536         Выходит из ближайшего цикла или switch — break;
3540 Если (nread == 0 || nread >= s.max_size())
3541   Вызывает is.setstate(std::ios_base::failbit)
3543 Возвращает is
```

<a id="sym-1633141"></a>

## boost::container::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/string.hpp, строка 3548 · function

```
std::basic_istream<CharT,Traits> & boost::container::getline(std::basic_istream<CharT,Traits> & is,basic_string<CharT,Traits,Allocator> & s)
```

Возвращает результат getline с аргументами is, s, '\n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3548–3551

```
3550 Возвращает getline(is, s, '\n')
```

<a id="sym-1633142"></a>

## boost::container::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 57 · function

```
boost::container::exception::exception(const char * msg)
```

AST · строки 57–59

```
58 Инициализирует — : std_exception_t(), m_msg(msg)
59 Пустое тело функции.
```

<a id="sym-1633143"></a>

## boost::container::exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 61 · function

```
const char * boost::container::exception::what() const
```

Границы Ctags · строки 61–62

```
62 Возвращает m_msg ? m_msg : "unknown boost::container exception"
```

<a id="sym-1633144"></a>

## boost::container::bad_alloc::bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 72 · function

```
boost::container::bad_alloc::bad_alloc()
```

AST · строки 72–74

```
73 Инициализирует — : exception("boost::container::bad_alloc thrown")
74 Пустое тело функции.
```

<a id="sym-1633145"></a>

## boost::container::out_of_range::out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 83 · function

```
boost::container::out_of_range::out_of_range(const char * msg)
```

AST · строки 83–85

```
84 Инициализирует — : exception(msg)
85 Пустое тело функции.
```

<a id="sym-1633146"></a>

## boost::container::length_error::length_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 94 · function

```
boost::container::length_error::length_error(const char * msg)
```

AST · строки 94–96

```
95 Инициализирует — : exception(msg)
96 Пустое тело функции.
```

<a id="sym-1633147"></a>

## boost::container::logic_error::logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 105 · function

```
boost::container::logic_error::logic_error(const char * msg)
```

AST · строки 105–107

```
106 Инициализирует — : exception(msg)
107 Пустое тело функции.
```

<a id="sym-1633148"></a>

## boost::container::runtime_error::runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 116 · function

```
boost::container::runtime_error::runtime_error(const char * msg)
```

AST · строки 116–118

```
117 Инициализирует — : exception(msg)
118 Пустое тело функции.
```

<a id="sym-1633149"></a>

## boost::container::throw_bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 138 · prototype

```
BOOST_NORETURN void boost::container::throw_bad_alloc()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 161](symbols-1630.md#sym-1629624) · [строка 197](symbols-1630.md#sym-1629626) · [строка 269](symbols-1630.md#sym-1629632) · [строка 290](symbols-1630.md#sym-1629633)

<a id="sym-1633150"></a>

## boost::container::throw_out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 140 · prototype

```
BOOST_NORETURN void boost::container::throw_out_of_range(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633151"></a>

## boost::container::throw_length_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 142 · prototype

```
BOOST_NORETURN void boost::container::throw_length_error(const char * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2407](symbols-1632.md#sym-1631229) · [строка 2918](symbols-1632.md#sym-1631249) · [строка 325](symbols-1634.md#sym-1633190) · [строка 339](symbols-1634.md#sym-1633191)

<a id="sym-1633152"></a>

## boost::container::throw_logic_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 144 · prototype

```
BOOST_NORETURN void boost::container::throw_logic_error(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633153"></a>

## boost::container::throw_runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/throw_exception.hpp, строка 146 · prototype

```
BOOST_NORETURN void boost::container::throw_runtime_error(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633154"></a>

## boost::container::dtl::uses_allocator_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/uses_allocator.hpp, строка 129 · prototype

```
yes_type boost::container::dtl::uses_allocator_imp::test(typename U::allocator_type)
```

Комментарий исходника

```
Match this function if T::allocator_type exists and is
implicitly convertible from Allocator
```

<a id="sym-1633155"></a>

## boost::container::dtl::uses_allocator_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/uses_allocator.hpp, строка 136 · prototype

```
dtl::enable_if<dtl::is_same<typename U::allocator_type,erased_type>,yes_type>::type boost::container::dtl::uses_allocator_imp::test(const V &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633156"></a>

## boost::container::dtl::uses_allocator_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/uses_allocator.hpp, строка 141 · prototype

```
no_type boost::container::dtl::uses_allocator_imp::test(...)
```

Комментарий исходника

```
Match this function if TypeT::allocator_type does not exist or is
not convertible from Allocator.
```

<a id="sym-1633157"></a>

## boost::container::vec_iterator::nat::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 116 · function

```
Pointer boost::container::vec_iterator::nat::get_ptr() const
```

Возвращает результат Pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–117

```
117 Возвращает Pointer()
```

<a id="sym-1633158"></a>

## boost::container::vec_iterator::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 125 · function

```
const Pointer & boost::container::vec_iterator::get_ptr() const
```

Границы Ctags · строки 125–126

```
126 Возвращает m_ptr
```

<a id="sym-1633159"></a>

## boost::container::vec_iterator::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 129 · function

```
Pointer & boost::container::vec_iterator::get_ptr()
```

Границы Ctags · строки 129–130

```
130 Возвращает m_ptr
```

<a id="sym-1633160"></a>

## boost::container::vec_iterator::vec_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 132 · function

```
boost::container::vec_iterator::vec_iterator(Pointer ptr)
```

AST · строки 132–134

```
133 Инициализирует — : m_ptr(ptr)
134 Пустое тело функции.
```

<a id="sym-1633161"></a>

## boost::container::vec_iterator::vec_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 140 · function

```
boost::container::vec_iterator::vec_iterator()
```

AST · строки 140–142

```
141 Инициализирует — : m_ptr()
142 Пустое тело функции.
```

<a id="sym-1633162"></a>

## boost::container::vec_iterator::vec_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 144 · function

```
boost::container::vec_iterator::vec_iterator(const vec_iterator & other)
```

AST · строки 144–146

```
145 Инициализирует — : m_ptr(other.get_ptr())
146 Пустое тело функции.
```

<a id="sym-1633163"></a>

## boost::container::vec_iterator::vec_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 148 · function

```
boost::container::vec_iterator::vec_iterator(const nonconst_iterator & other)
```

AST · строки 148–150

```
149 Инициализирует — : m_ptr(other.get_ptr())
150 Пустое тело функции.
```

<a id="sym-1633164"></a>

## boost::container::vec_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 152 · function

```
vec_iterator & boost::container::vec_iterator::operator =(const vec_iterator & other)
```

Границы Ctags · строки 152–153

```
153 Записывает в m_ptr значение other.get_ptr()
153 Возвращает *this
```

<a id="sym-1633165"></a>

## boost::container::vec_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 157 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vec_iterator::operator *() const
```

Границы Ctags · строки 157–158

```
158 Вызывает BOOST_ASSERT(!!m_ptr)
158 Возвращает *m_ptr
```

<a id="sym-1633166"></a>

## boost::container::vec_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 161 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD pointer boost::container::vec_iterator::operator ->() const
```

Границы Ctags · строки 161–162

```
162 Возвращает m_ptr
```

<a id="sym-1633167"></a>

## boost::container::vec_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 165 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vec_iterator::operator [](difference_type off) const
```

AST · строки 165–166

```
166 Вызывает BOOST_ASSERT(!!m_ptr)
166 Возвращает m_ptr[off]
```

<a id="sym-1633168"></a>

## boost::container::vec_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 169 · function

```
vec_iterator & boost::container::vec_iterator::operator ++()
```

Границы Ctags · строки 169–170

```
170 Вызывает BOOST_ASSERT(!!m_ptr)
170 Операция — ++m_ptr
170 Возвращает *this
```

<a id="sym-1633169"></a>

## boost::container::vec_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 172 · function

```
vec_iterator boost::container::vec_iterator::operator ++(int)
```

Границы Ctags · строки 172–173

```
173 Вызывает BOOST_ASSERT(!!m_ptr)
173 Возвращает vec_iterator(m_ptr++)
```

<a id="sym-1633170"></a>

## boost::container::vec_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 175 · function

```
vec_iterator & boost::container::vec_iterator::operator --()
```

Границы Ctags · строки 175–176

```
176 Вызывает BOOST_ASSERT(!!m_ptr)
176 Операция — --m_ptr
176 Возвращает *this
```

<a id="sym-1633171"></a>

## boost::container::vec_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 178 · function

```
vec_iterator boost::container::vec_iterator::operator --(int)
```

Границы Ctags · строки 178–179

```
179 Вызывает BOOST_ASSERT(!!m_ptr)
179 Возвращает vec_iterator(m_ptr--)
```

<a id="sym-1633172"></a>

## boost::container::vec_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 182 · function

```
vec_iterator & boost::container::vec_iterator::operator +=(difference_type off)
```

Границы Ctags · строки 182–183

```
183 Вызывает BOOST_ASSERT(m_ptr || !off)
183 Обновляет m_ptr операцией += с off
183 Возвращает *this
```

<a id="sym-1633173"></a>

## boost::container::vec_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 185 · function

```
vec_iterator & boost::container::vec_iterator::operator -=(difference_type off)
```

Границы Ctags · строки 185–186

```
186 Вызывает BOOST_ASSERT(m_ptr || !off)
186 Обновляет m_ptr операцией -= с off
186 Возвращает *this
```

<a id="sym-1633174"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 189 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD vec_iterator boost::container::operator +(const vec_iterator & x,difference_type off)
```

AST · строки 189–190

```
190 Вызывает BOOST_ASSERT(x.m_ptr || !off)
190 Возвращает vec_iterator(x.m_ptr+off)
```

<a id="sym-1633175"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 193 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD vec_iterator boost::container::operator +(difference_type off,vec_iterator right)
```

AST · строки 193–194

```
194 Вызывает BOOST_ASSERT(right.m_ptr || !off)
194 Обновляет right.m_ptr операцией += с off
194 Возвращает right
```

<a id="sym-1633176"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 197 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD vec_iterator boost::container::operator -(vec_iterator left,difference_type off)
```

AST · строки 197–198

```
198 Вызывает BOOST_ASSERT(left.m_ptr || !off)
198 Обновляет left.m_ptr операцией -= с off
198 Возвращает left
```

<a id="sym-1633177"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 202 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD difference_type boost::container::operator -(const vec_iterator & left,const vec_iterator & right)
```

AST · строки 202–203

```
203 Возвращает left.m_ptr - right.m_ptr
```

<a id="sym-1633178"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 207 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор == для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 207–208

```
208 Возвращает l.m_ptr == r.m_ptr
```

<a id="sym-1633179"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 211 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор != для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 211–212

```
212 Возвращает l.m_ptr != r.m_ptr
```

<a id="sym-1633180"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 215 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор < для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 215–216

```
216 Возвращает l.m_ptr < r.m_ptr
```

<a id="sym-1633181"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 219 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор <= для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 219–220

```
220 Возвращает l.m_ptr <= r.m_ptr
```

<a id="sym-1633182"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 223 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор > для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 223–224

```
224 Возвращает l.m_ptr > r.m_ptr
```

<a id="sym-1633183"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 227 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const vec_iterator & l,const vec_iterator & r)
```

Результат определяет оператор >= для левого операнда l.m_ptr и правого операнда r.m_ptr.

Границы Ctags · строки 227–228

```
228 Возвращает l.m_ptr >= r.m_ptr
```

<a id="sym-1633184"></a>

## boost::container::vector_insert_ordered_cursor::vector_insert_ordered_cursor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 237 · function

```
boost::container::vector_insert_ordered_cursor::vector_insert_ordered_cursor(BiDirPosConstIt posit,BiDirValueIt valueit)
```

AST · строки 237–239

```
238 Инициализирует — : last_position_it(posit), last_value_it(valueit)
239 Пустое тело функции.
```

<a id="sym-1633185"></a>

## boost::container::vector_insert_ordered_cursor::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 241 · function

```
void boost::container::vector_insert_ordered_cursor::operator --()
```

AST · строки 241–249

```
243 Операция — --last_value_it
244 Операция — --last_position_it
245 Цикл с условием — while(this->get_pos() == size_type(-1))
246   Операция — --last_value_it
247   Операция — --last_position_it
```

<a id="sym-1633186"></a>

## boost::container::vector_insert_ordered_cursor::get_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 251 · function

```
size_type boost::container::vector_insert_ordered_cursor::get_pos() const
```

AST · строки 251–252

```
252 Возвращает *last_position_it
```

<a id="sym-1633187"></a>

## boost::container::vector_insert_ordered_cursor::get_val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 254 · function

```
reference boost::container::vector_insert_ordered_cursor::get_val()
```

AST · строки 254–255

```
255 Возвращает *last_value_it
```

<a id="sym-1633188"></a>

## boost::container::vector_iterator_get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 262 · function

```
const Pointer & boost::container::vector_iterator_get_ptr(const vec_iterator<Pointer,IsConst> & it)
```

Возвращает результат it.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–263

```
263 Возвращает it.get_ptr()
```

<a id="sym-1633189"></a>

## boost::container::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 266 · function

```
Pointer & boost::container::get_ptr(vec_iterator<Pointer,IsConst> & it)
```

Возвращает результат it.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–267

```
267 Возвращает it.get_ptr()
```

<a id="sym-1633190"></a>

## boost::container::vector_alloc_holder::do_initial_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 322 · function

```
void boost::container::vector_alloc_holder::do_initial_capacity(SizeType initial_capacity)
```

AST · строки 322–333

```
324 Если (BOOST_UNLIKELY(initial_capacity > size_type(-1)))
325   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
327 Иначе
327   Если (initial_capacity)
328     Объявляет — pointer reuse = pointer();
329     Объявляет — size_type final_cap = static_cast<size_type>(initial_capacity);
330     Записывает в m_start значение this->allocation_command(allocate_new, final_cap, final_cap, reuse)
331     Вызывает this->set_stored_capacity(final_cap)
```

<a id="sym-1633191"></a>

## boost::container::vector_alloc_holder::do_maybe_initial_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 336 · function

```
void boost::container::vector_alloc_holder::do_maybe_initial_capacity(pointer p,SizeType initial_capacity)
```

AST · строки 336–351

```
338 Если (BOOST_UNLIKELY(initial_capacity > size_type(-1)))
339   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
341 Иначе
341   Если (p)
342     Записывает в m_start значение p
344   Иначе
345     Вызывает BOOST_ASSERT(initial_capacity > 0)
346     Объявляет — pointer reuse = pointer();
347     Объявляет — size_type final_cap = static_cast<size_type>(initial_capacity);
348     Записывает в m_start значение this->allocation_command(allocate_new, final_cap, final_cap, reuse)
349     Вызывает this->set_stored_capacity(final_cap)
```

<a id="sym-1633192"></a>

## boost::container::vector_alloc_holder::is_propagable_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 356 · function

```
bool boost::container::vector_alloc_holder::is_propagable_from(const allocator_type & from_alloc,pointer p,const allocator_type & to_alloc)
```

AST · строки 356–363

```
358 Операция — (void)p
358 Операция — (void)to_alloc
358 Операция — (void)from_alloc
359 Объявляет — const bool all_storage_propagable = !allocator_traits_type::is_partially_propagable::value || !allocator_traits_type::storage_is_unpropagable(from_alloc, p);
361 Возвращает all_storage_propagable && (PropagateAllocator || allocator_traits_type::is_always_equal::value || allocator_traits_type::equal(from_alloc, to_alloc))
```

<a id="sym-1633193"></a>

## boost::container::vector_alloc_holder::are_swap_propagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 366 · function

```
bool boost::container::vector_alloc_holder::are_swap_propagable(const allocator_type & l_a,pointer l_p,const allocator_type & r_a,pointer r_p)
```

AST · строки 366–372

```
368 Операция — (void)l_p
368 Операция — (void)r_p
368 Операция — (void)l_a
368 Операция — (void)r_a
369 Объявляет — const bool all_storage_propagable = !allocator_traits_type::is_partially_propagable::value || !(allocator_traits_type::storage_is_unpropagable(l_a, l_p) || allocator_traits_type::storage_is_unpropagable(r_a, r_p));
371 Возвращает all_storage_propagable && (PropagateAllocator || allocator_traits_type::is_always_equal::value || allocator_traits_type::equal(l_a, r_a))
```

<a id="sym-1633194"></a>

## boost::container::vector_alloc_holder::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 376 · function

```
vector_alloc_holder () boost::container::vector_alloc_holder::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 376–378

```
377 Инициализирует — : allocator_type(), m_start(), m_size(), m_capacity()
378 Пустое тело функции.
```

<a id="sym-1633195"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 382 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(BOOST_FWD_REF (AllocConvertible)a)
```

AST · строки 382–384

```
383 Инициализирует — : allocator_type(boost::forward<AllocConvertible>(a)), m_start(), m_size(), m_capacity()
384 Пустое тело функции.
```

<a id="sym-1633196"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 388 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(vector_uninitialized_size_t,BOOST_FWD_REF (AllocConvertible)a,SizeType initial_size)
```

Передаёт управление this->do_initial_capacity с аргументами initial_size. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 388–394

```
394 Вызывает this->do_initial_capacity(initial_size)
```

<a id="sym-1633197"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 397 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(vector_uninitialized_size_t,SizeType initial_size)
```

AST · строки 397–403

```
398 Инициализирует — : allocator_type() , m_start() //Size is initialized here so vector should only call uninitialized_xxx after this , m_size(static_cast<stored_size_type>(initial_size)) , m_capacity()
403 Вызывает this->do_initial_capacity(initial_size)
```

<a id="sym-1633198"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 405 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(initial_capacity_t,pointer p,size_type n)
```

Границы Ctags · строки 405–412

```
412 Пустое тело функции.
```

<a id="sym-1633199"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 415 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(initial_capacity_t,pointer p,size_type n,BOOST_FWD_REF (AllocFwd)a)
```

AST · строки 415–420

```
416 Инициализирует — : allocator_type(::boost::forward<AllocFwd>(a)) , m_start(p) , m_size() , m_capacity(n)
420 Пустое тело функции.
```

<a id="sym-1633200"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 423 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(maybe_initial_capacity_t,pointer p,SizeType initial_capacity,BOOST_FWD_REF (AllocConvertible)a)
```

AST · строки 423–429

```
424 Инициализирует — : allocator_type(boost::forward<AllocConvertible>(a)) //, m_start() //Size is initialized here so vector should only call uninitialized_xxx after this , m_size() , m_capacity(static_cast<stored_size_type>(initial_capacity))
429 Вызывает this->do_maybe_initial_capacity(p, initial_capacity)
```

<a id="sym-1633201"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 432 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(maybe_initial_capacity_t,pointer p,SizeType initial_capacity)
```

AST · строки 432–438

```
433 Инициализирует — : allocator_type() //, m_start() //Size is initialized here so vector should only call uninitialized_xxx after this , m_size() , m_capacity(static_cast<stored_size_type>(initial_capacity))
438 Вызывает this->do_maybe_initial_capacity(p, initial_capacity)
```

<a id="sym-1633202"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 440 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(BOOST_RV_REF (vector_alloc_holder)holder)
```

Границы Ctags · строки 440–448

```
446 Записывает в holder.m_start значение pointer()
447 Записывает в holder.m_size значение holder.m_capacity = 0
```

<a id="sym-1633203"></a>

## boost::container::vector_alloc_holder::~vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 450 · function

```
boost::container::vector_alloc_holder::~vector_alloc_holder()
```

AST · строки 450–455

```
452 Если (this->m_capacity)
453   Вызывает this->deallocate(this->m_start, this->m_capacity)
```

<a id="sym-1633204"></a>

## boost::container::vector_alloc_holder::set_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 457 · function

```
void boost::container::vector_alloc_holder::set_stored_size(size_type s)
```

AST · строки 457–458

```
458 Записывает в this->m_size значение static_cast<stored_size_type>(s)
```

<a id="sym-1633205"></a>

## boost::container::vector_alloc_holder::dec_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 460 · function

```
void boost::container::vector_alloc_holder::dec_stored_size(size_type s)
```

AST · строки 460–461

```
461 Записывает в this->m_size значение static_cast<stored_size_type>(this->m_size - s)
```

<a id="sym-1633206"></a>

## boost::container::vector_alloc_holder::inc_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 463 · function

```
void boost::container::vector_alloc_holder::inc_stored_size(size_type s)
```

AST · строки 463–464

```
464 Записывает в this->m_size значение static_cast<stored_size_type>(this->m_size + s)
```

<a id="sym-1633207"></a>

## boost::container::vector_alloc_holder::set_stored_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 466 · function

```
void boost::container::vector_alloc_holder::set_stored_capacity(size_type c)
```

AST · строки 466–467

```
467 Записывает в this->m_capacity значение static_cast<stored_size_type>(c)
```

<a id="sym-1633208"></a>

## boost::container::vector_alloc_holder::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 469 · function

```
pointer boost::container::vector_alloc_holder::allocation_command(boost::container::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 469–474

```
472 Операция — typedef typename dtl::version<allocator_type>::type alloc_version;
473 Возвращает this->priv_allocation_command(alloc_version(), command, limit_size, prefer_in_recvd_out_size, reuse)
```

<a id="sym-1633209"></a>

## boost::container::vector_alloc_holder::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 476 · function

```
pointer boost::container::vector_alloc_holder::allocate(size_type n)
```

AST · строки 476–484

```
478 Объявляет — const size_type max_alloc = allocator_traits_type::max_size(this->alloc());
479 Объявляет — const size_type max = max_alloc <= stored_size_type(-1) ? max_alloc : stored_size_type(-1);
480 Если (BOOST_UNLIKELY(max < n) )
481   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
483 Возвращает allocator_traits_type::allocate(this->alloc(), n)
```

<a id="sym-1633210"></a>

## boost::container::vector_alloc_holder::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 486 · function

```
void boost::container::vector_alloc_holder::deallocate(const pointer & p,size_type n)
```

AST · строки 486–489

```
488 Вызывает allocator_traits_type::deallocate(this->alloc(), p, n)
```

<a id="sym-1633211"></a>

## boost::container::vector_alloc_holder::try_expand_fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 491 · function

```
bool boost::container::vector_alloc_holder::try_expand_fwd(size_type at_least)
```

AST · строки 491–506

```
494 Объявляет — const size_type new_cap = size_type(this->capacity() + at_least);
495 Объявляет — size_type real_cap = new_cap;
496 Объявляет — pointer reuse = this->start();
497 Объявляет — bool const success = !!this->allocation_command(expand_fwd, new_cap, real_cap, reuse);
499 Если (success)
500   Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
501     Операция — ++this->num_expand_fwd
503   Вызывает this->capacity(real_cap)
505 Возвращает success
```

<a id="sym-1633212"></a>

## boost::container::vector_alloc_holder::next_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 509 · function

```
size_type boost::container::vector_alloc_holder::next_capacity(size_type additional_objects) const
```

AST · строки 509–521

```
511 Вызывает BOOST_ASSERT(additional_objects > size_type(this->m_capacity - this->m_size))
512 Объявляет — size_type max = allocator_traits_type::max_size(this->alloc());
513 Вызывает (clamp_by_stored_size_type<size_type>)(max, stored_size_type())
514 Объявляет — const size_type remaining_cap = size_type(max - size_type(this->m_capacity));
515 Объявляет — const size_type min_additional_cap = size_type(additional_objects - size_type(this->m_capacity - this->m_size));
517 Если ( remaining_cap < min_additional_cap )
518   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
520 Возвращает GrowthFactorType()( size_type(this->m_capacity), min_additional_cap, max)
```

<a id="sym-1633213"></a>

## boost::container::vector_alloc_holder::swap_resources

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 527 · function

```
void boost::container::vector_alloc_holder::swap_resources(vector_alloc_holder & x)
```

AST · строки 527–532

```
529 Вызывает boost::adl_move_swap(this->m_start, x.m_start)
530 Вызывает boost::adl_move_swap(this->m_size, x.m_size)
531 Вызывает boost::adl_move_swap(this->m_capacity, x.m_capacity)
```

<a id="sym-1633214"></a>

## boost::container::vector_alloc_holder::steal_resources

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 534 · function

```
void boost::container::vector_alloc_holder::steal_resources(vector_alloc_holder & x)
```

AST · строки 534–541

```
536 Записывает в this->m_start значение x.m_start
537 Записывает в this->m_size значение x.m_size
538 Записывает в this->m_capacity значение x.m_capacity
539 Записывает в x.m_start значение pointer()
540 Записывает в x.m_size значение x.m_capacity = 0
```

<a id="sym-1633215"></a>

## boost::container::vector_alloc_holder::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 543 · function

```
allocator_type & boost::container::vector_alloc_holder::alloc()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 543–544

```
544 Возвращает *this
```

<a id="sym-1633216"></a>

## boost::container::vector_alloc_holder::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 546 · function

```
const allocator_type & boost::container::vector_alloc_holder::alloc() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 546–547

```
547 Возвращает *this
```

<a id="sym-1633217"></a>

## boost::container::vector_alloc_holder::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 549 · function

```
pointer boost::container::vector_alloc_holder::start() const
```

Границы Ctags · строки 549–550

```
550 Возвращает m_start
```

<a id="sym-1633218"></a>

## boost::container::vector_alloc_holder::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 551 · function

```
size_type boost::container::vector_alloc_holder::capacity() const
```

Границы Ctags · строки 551–552

```
552 Возвращает m_capacity
```

<a id="sym-1633219"></a>

## boost::container::vector_alloc_holder::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 553 · function

```
void boost::container::vector_alloc_holder::start(const pointer & p)
```

Выполняет присваивание m_start из p. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 553–554

```
554 Записывает в m_start значение p
```

<a id="sym-1633220"></a>

## boost::container::vector_alloc_holder::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 555 · function

```
void boost::container::vector_alloc_holder::capacity(const size_type & c)
```

AST · строки 555–556

```
556 Вызывает BOOST_ASSERT( c <= stored_size_type(-1))
556 Вызывает this->set_stored_capacity(c)
```

<a id="sym-1633221"></a>

## boost::container::vector_alloc_holder::on_capacity_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 558 · function

```
void boost::container::vector_alloc_holder::on_capacity_overflow()
```

AST · строки 558–559

```
559 Пустое тело функции.
```

<a id="sym-1633222"></a>

## boost::container::vector_alloc_holder::priv_first_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 562 · function

```
void boost::container::vector_alloc_holder::priv_first_allocation(size_type cap)
```

AST · строки 562–572

```
564 Если (cap)
565   Объявляет — pointer reuse = pointer();
566   Записывает в m_start значение this->allocation_command(allocate_new, cap, cap, reuse)
567   Записывает в m_capacity значение cap
568   Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
569     Операция — ++this->num_alloc
```

<a id="sym-1633223"></a>

## boost::container::vector_alloc_holder::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 574 · function

```
pointer boost::container::vector_alloc_holder::priv_allocation_command(version_1,boost::container::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 574–590

```
579 Операция — (void)command
580 Вызывает BOOST_ASSERT( (command & allocate_new))
581 Вызывает BOOST_ASSERT(!(command & nothrow_allocation))
583 Если (BOOST_UNLIKELY(limit_size > stored_size_type(-1)))
584   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
586 Вызывает (clamp_by_stored_size_type<size_type>)(prefer_in_recvd_out_size, stored_size_type())
587 Объявляет — pointer const p = this->allocate(prefer_in_recvd_out_size);
588 Записывает в reuse значение pointer()
589 Возвращает p
```

<a id="sym-1633224"></a>

## boost::container::vector_alloc_holder::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 592 · function

```
pointer boost::container::vector_alloc_holder::priv_allocation_command(version_2,boost::container::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 592–607

```
598 Если (BOOST_UNLIKELY(limit_size > stored_size_type(-1)))
599   Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
601 Вызывает (clamp_by_stored_size_type<size_type>)(prefer_in_recvd_out_size, stored_size_type())
603 Объявляет — pointer p = this->alloc().allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse);
605 Вызывает (clamp_by_stored_size_type<size_type>)(prefer_in_recvd_out_size, stored_size_type())
606 Возвращает p
```

<a id="sym-1633225"></a>

## boost::container::vector_alloc_holder::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 632 · function

```
vector_alloc_holder () boost::container::vector_alloc_holder::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 632–634

```
633 Инициализирует — : allocator_type(), m_size()
634 Пустое тело функции.
```

<a id="sym-1633226"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 638 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(BOOST_FWD_REF (AllocConvertible)a)
```

AST · строки 638–640

```
639 Инициализирует — : allocator_type(boost::forward<AllocConvertible>(a)), m_size()
640 Пустое тело функции.
```

<a id="sym-1633227"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 644 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(vector_uninitialized_size_t,BOOST_FWD_REF (AllocConvertible)a,size_type initial_size)
```

Передаёт управление this->priv_first_allocation с аргументами initial_size. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 644–650

```
649 Вызывает this->priv_first_allocation(initial_size)
```

<a id="sym-1633228"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 653 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(vector_uninitialized_size_t,size_type initial_size)
```

AST · строки 653–659

```
654 Инициализирует — : allocator_type() , m_size(static_cast<stored_size_type>(initial_size))
658 Вызывает this->priv_first_allocation(initial_size)
```

<a id="sym-1633229"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 661 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(BOOST_RV_REF (vector_alloc_holder)holder)
```

Границы Ctags · строки 661–670

```
665 Вызывает ::boost::container::uninitialized_move_alloc_n (this->alloc(), boost::movelib::to_raw_pointer(holder.start()), m_size, boost::movelib::to_raw_pointer(this->start()))
667 Вызывает ::boost::container::destroy_alloc_n (this->alloc(), boost::movelib::to_raw_pointer(holder.start()), m_size)
669 Записывает в holder.m_size значение 0
```

<a id="sym-1633230"></a>

## boost::container::vector_alloc_holder::vector_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 673 · function

```
boost::container::vector_alloc_holder::vector_alloc_holder(BOOST_RV_REF_BEG vector_alloc_holder<OtherAllocator,OtherStoredSizeType,OtherAllocatorVersion> BOOST_RV_REF_END holder)
```

AST · строки 673–682

```
674 Инициализирует — : allocator_type() , m_size(holder.m_size)
678 Объявляет — const size_type n = holder.m_size;
679 Вызывает this->priv_first_allocation(n)
680 Вызывает ::boost::container::uninitialized_move_alloc_n (this->alloc(), boost::movelib::to_raw_pointer(holder.start()), n, boost::movelib::to_raw_pointer(this->start()))
```

<a id="sym-1633231"></a>

## boost::container::vector_alloc_holder::on_capacity_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 684 · function

```
void boost::container::vector_alloc_holder::on_capacity_overflow()
```

Передаёт управление allocator_type::on_capacity_overflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 684–685

```
685 Вызывает allocator_type::on_capacity_overflow()
```

<a id="sym-1633232"></a>

## boost::container::vector_alloc_holder::set_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 687 · function

```
void boost::container::vector_alloc_holder::set_stored_size(size_type s)
```

AST · строки 687–688

```
688 Записывает в this->m_size значение static_cast<stored_size_type>(s)
```

<a id="sym-1633233"></a>

## boost::container::vector_alloc_holder::dec_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 690 · function

```
void boost::container::vector_alloc_holder::dec_stored_size(size_type s)
```

AST · строки 690–691

```
691 Записывает в this->m_size значение static_cast<stored_size_type>(this->m_size - s)
```

<a id="sym-1633234"></a>

## boost::container::vector_alloc_holder::inc_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 693 · function

```
void boost::container::vector_alloc_holder::inc_stored_size(size_type s)
```

AST · строки 693–694

```
694 Записывает в this->m_size значение static_cast<stored_size_type>(this->m_size + s)
```

<a id="sym-1633235"></a>

## boost::container::vector_alloc_holder::priv_first_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 696 · function

```
void boost::container::vector_alloc_holder::priv_first_allocation(size_type cap)
```

AST · строки 696–701

```
698 Если (cap > allocator_type::internal_capacity)
699   Вызывает on_capacity_overflow()
```

<a id="sym-1633236"></a>

## boost::container::vector_alloc_holder::deep_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 703 · function

```
void boost::container::vector_alloc_holder::deep_swap(vector_alloc_holder & x)
```

Передаёт управление this->priv_deep_swap с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 703–704

```
704 Вызывает this->priv_deep_swap(x)
```

<a id="sym-1633237"></a>

## boost::container::vector_alloc_holder::deep_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 707 · function

```
void boost::container::vector_alloc_holder::deep_swap(vector_alloc_holder<OtherAllocator,OtherStoredSizeType,OtherAllocatorVersion> & x)
```

AST · строки 707–714

```
709 Операция — typedef typename real_allocator<value_type, OtherAllocator>::type other_allocator_type;
710 Если (this->m_size > other_allocator_type::internal_capacity || x.m_size > allocator_type::internal_capacity)
711   Вызывает on_capacity_overflow()
713 Вызывает this->priv_deep_swap(x)
```

<a id="sym-1633238"></a>

## boost::container::vector_alloc_holder::swap_resources

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 716 · function

```
void boost::container::vector_alloc_holder::swap_resources(vector_alloc_holder &)
```

Передаёт управление on_capacity_overflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 716–719

```
718 Вызывает on_capacity_overflow()
```

<a id="sym-1633239"></a>

## boost::container::vector_alloc_holder::steal_resources

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 721 · function

```
void boost::container::vector_alloc_holder::steal_resources(vector_alloc_holder &)
```

Передаёт управление on_capacity_overflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 721–724

```
723 Вызывает on_capacity_overflow()
```

<a id="sym-1633240"></a>

## boost::container::vector_alloc_holder::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 726 · function

```
allocator_type & boost::container::vector_alloc_holder::alloc()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 726–727

```
727 Возвращает *this
```

<a id="sym-1633241"></a>

## boost::container::vector_alloc_holder::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 729 · function

```
const allocator_type & boost::container::vector_alloc_holder::alloc() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 729–730

```
730 Возвращает *this
```

<a id="sym-1633242"></a>

## boost::container::vector_alloc_holder::try_expand_fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 732 · function

```
bool boost::container::vector_alloc_holder::try_expand_fwd(size_type at_least)
```

Возвращает результат применения оператора ! к at_least.

AST · строки 732–733

```
733 Возвращает !at_least
```

<a id="sym-1633243"></a>

## boost::container::vector_alloc_holder::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 735 · function

```
pointer boost::container::vector_alloc_holder::start() const
```

Возвращает результат allocator_type::internal_storage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 735–736

```
736 Возвращает allocator_type::internal_storage()
```

<a id="sym-1633244"></a>

## boost::container::vector_alloc_holder::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 738 · function

```
size_type boost::container::vector_alloc_holder::capacity() const
```

Границы Ctags · строки 738–739

```
739 Возвращает allocator_type::internal_capacity
```

<a id="sym-1633245"></a>

## boost::container::vector_alloc_holder::priv_deep_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 746 · function

```
void boost::container::vector_alloc_holder::priv_deep_swap(vector_alloc_holder<OtherAllocator,OtherStoredSizeType,OtherAllocatorVersion> & x)
```

AST · строки 746–759

```
748 Объявляет — const size_type MaxTmpStorage = sizeof(value_type)*allocator_type::internal_capacity;
749 Объявляет — value_type *const first_this = boost::movelib::to_raw_pointer(this->start());
750 Объявляет — value_type *const first_x = boost::movelib::to_raw_pointer(x.start());
752 Если (this->m_size < x.m_size)
753   Вызывает boost::container::deep_swap_alloc_n<MaxTmpStorage>(this->alloc(), first_this, this->m_size, first_x, x.m_size)
755 Иначе
756   Вызывает boost::container::deep_swap_alloc_n<MaxTmpStorage>(this->alloc(), first_x, x.m_size, first_this, this->m_size)
758 Вызывает boost::adl_move_swap(this->m_size, x.m_size)
```

<a id="sym-1633246"></a>

## boost::container::vector::is_propagable_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 845 · function

```
bool boost::container::vector::is_propagable_from(const allocator_type & from_alloc,pointer p,const allocator_type & to_alloc)
```

AST · строки 845–846

```
846 Возвращает alloc_holder_t::template is_propagable_from<PropagateAllocator>(from_alloc, p, to_alloc)
```

<a id="sym-1633247"></a>

## boost::container::vector::are_swap_propagable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 849 · function

```
bool boost::container::vector::are_swap_propagable(const allocator_type & l_a,pointer l_p,const allocator_type & r_a,pointer r_p)
```

AST · строки 849–851

```
851 Возвращает alloc_holder_t::template are_swap_propagable<PropagateAllocator>(l_a, l_p, r_a, r_p)
```

<a id="sym-1633248"></a>

## boost::container::vector::steal_resources

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 862 · function

```
void boost::container::vector::steal_resources(vector & x)
```

Возвращает результат this->m_holder.steal_resources с аргументами x.m_holder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–863

```
863 Возвращает this->m_holder.steal_resources(x.m_holder)
```

<a id="sym-1633249"></a>

## boost::container::vector::protected_set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 865 · function

```
void boost::container::vector::protected_set_size(size_type n)
```

AST · строки 865–866

```
866 Записывает в this->m_holder.m_size значение static_cast<stored_size_type>(n)
```

<a id="sym-1633250"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 869 · function

```
boost::container::vector::vector(initial_capacity_t,pointer initial_memory,size_type cap,BOOST_FWD_REF (AllocFwd)a)
```

AST · строки 869–871

```
870 Инициализирует — : m_holder(initial_capacity_t(), initial_memory, cap, ::boost::forward<AllocFwd>(a))
871 Пустое тело функции.
```

<a id="sym-1633251"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 874 · function

```
boost::container::vector::vector(initial_capacity_t,pointer initial_memory,size_type cap,BOOST_FWD_REF (AllocFwd)a,vector & x)
```

AST · строки 874–890

```
875 Инициализирует — : m_holder(initial_capacity_t(), initial_memory, cap, ::boost::forward<AllocFwd>(a))
877 Объявляет — allocator_type &this_al = this->get_stored_allocator();
878 Если (this->template is_propagable_from<true>(x.get_stored_allocator(), x.data(), this_al))
879   Вызывает this->steal_resources(x)
881 Иначе
882   Объявляет — const size_type sz = x.size();
883   Вызывает ::boost::container::uninitialized_move_alloc_n_source ( this_al, x.priv_raw_begin(), sz //Use launder to stop false positives from -Warray-bounds , boost::move_detail::launder(this->priv_raw_begin()))
887   Вызывает this->protected_set_size(sz)
888   Вызывает x.clear()
```

<a id="sym-1633252"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 892 · function

```
boost::container::vector::vector(initial_capacity_t,pointer initial_memory,size_type cap)
```

AST · строки 892–894

```
893 Инициализирует — : m_holder(initial_capacity_t(), initial_memory, cap)
894 Пустое тело функции.
```

<a id="sym-1633253"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 897 · function

```
boost::container::vector::vector(maybe_initial_capacity_t,pointer p,SizeType initial_capacity,BOOST_FWD_REF (AllocFwd)a)
```

AST · строки 897–903

```
898 Инициализирует — : m_holder(maybe_initial_capacity_t(), p, initial_capacity, ::boost::forward<AllocFwd>(a))
900 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
901   Обновляет this->num_alloc операцией += с size_type(p != pointer())
```

<a id="sym-1633254"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 906 · function

```
boost::container::vector::vector(maybe_initial_capacity_t,pointer p,SizeType initial_capacity)
```

AST · строки 906–912

```
907 Инициализирует — : m_holder(maybe_initial_capacity_t(), p, initial_capacity)
909 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
910   Обновляет this->num_alloc операцией += с size_type(p != pointer())
```

<a id="sym-1633255"></a>

## boost::container::vector::protected_init_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 915 · function

```
void boost::container::vector::protected_init_n(const size_type new_size,const U & u)
```

AST · строки 915–920

```
917 Вызывает BOOST_ASSERT(this->empty())
918 Вызывает this->priv_resize_proxy(u).uninitialized_copy_n_and_update(this->m_holder.alloc(), this->priv_raw_begin(), new_size)
919 Вызывает this->m_holder.set_stored_size(new_size)
```

<a id="sym-1633256"></a>

## boost::container::vector::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 936 · function

```
vector () boost::container::vector::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value)
```

AST · строки 936–938

```
937 Инициализирует — : m_holder()
938 Пустое тело функции.
```

<a id="sym-1633257"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 945 · function

```
boost::container::vector::vector(const allocator_type & a)
```

AST · строки 945–947

```
946 Инициализирует — : m_holder(a)
947 Пустое тело функции.
```

<a id="sym-1633258"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 955 · function

```
boost::container::vector::vector(size_type n)
```

AST · строки 955–963

```
956 Инициализирует — : m_holder(vector_uninitialized_size, n)
958 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
959   Обновляет this->num_alloc операцией += с n != 0
961 Вызывает boost::container::uninitialized_value_init_alloc_n (this->m_holder.alloc(), n, this->priv_raw_begin())
```

<a id="sym-1633259"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 972 · function

```
boost::container::vector::vector(size_type n,const allocator_type & a)
```

AST · строки 972–980

```
973 Инициализирует — : m_holder(vector_uninitialized_size, a, n)
975 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
976   Обновляет this->num_alloc операцией += с n != 0
978 Вызывает boost::container::uninitialized_value_init_alloc_n (this->m_holder.alloc(), n, this->priv_raw_begin())
```

<a id="sym-1633260"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 991 · function

```
boost::container::vector::vector(size_type n,default_init_t)
```

AST · строки 991–999

```
992 Инициализирует — : m_holder(vector_uninitialized_size, n)
994 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
995   Обновляет this->num_alloc операцией += с n != 0
997 Вызывает boost::container::uninitialized_default_init_alloc_n (this->m_holder.alloc(), n, this->priv_raw_begin())
```

<a id="sym-1633261"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1010 · function

```
boost::container::vector::vector(size_type n,default_init_t,const allocator_type & a)
```

AST · строки 1010–1018

```
1011 Инициализирует — : m_holder(vector_uninitialized_size, a, n)
1013 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1014   Обновляет this->num_alloc операцией += с n != 0
1016 Вызывает boost::container::uninitialized_default_init_alloc_n (this->m_holder.alloc(), n, this->priv_raw_begin())
```

<a id="sym-1633262"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1027 · function

```
boost::container::vector::vector(size_type n,const T & value)
```

AST · строки 1027–1035

```
1028 Инициализирует — : m_holder(vector_uninitialized_size, n)
1030 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1031   Обновляет this->num_alloc операцией += с n != 0
1033 Вызывает boost::container::uninitialized_fill_alloc_n (this->m_holder.alloc(), value, n, this->priv_raw_begin())
```

<a id="sym-1633263"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1044 · function

```
boost::container::vector::vector(size_type n,const T & value,const allocator_type & a)
```

AST · строки 1044–1052

```
1045 Инициализирует — : m_holder(vector_uninitialized_size, a, n)
1047 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1048   Обновляет this->num_alloc операцией += с n != 0
1050 Вызывает boost::container::uninitialized_fill_alloc_n (this->m_holder.alloc(), value, n, this->priv_raw_begin())
```

<a id="sym-1633264"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1100 · function

```
boost::container::vector::vector(const vector & x)
```

AST · строки 1100–1111

```
1101 Инициализирует — : m_holder( vector_uninitialized_size , allocator_traits_type::select_on_container_copy_construction(x.m_holder.alloc()) , x.size())
1105 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1106   Обновляет this->num_alloc операцией += с x.size() != 0
1108 Вызывает ::boost::container::uninitialized_copy_alloc_n ( this->m_holder.alloc(), x.priv_raw_begin() , x.size(), this->priv_raw_begin())
```

<a id="sym-1633265"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1118 · function

```
boost::container::vector::vector(BOOST_RV_REF (vector)x)
```

Границы Ctags · строки 1118–1120

```
1120 Вызывает BOOST_CONTAINER_STATIC_ASSERT((!allocator_traits_type::is_partially_propagable::value))
```

<a id="sym-1633266"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1129 · function

```
boost::container::vector::vector(std::initializer_list<value_type> il,const allocator_type & a=allocator_type ())
```

AST · строки 1129–1138

```
1130 Инициализирует — : m_holder(vector_uninitialized_size, a, il.size())
1132 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1133   Обновляет this->num_alloc операцией += с il.size() != 0
1135 Вызывает ::boost::container::uninitialized_copy_alloc_n_source ( this->m_holder.alloc(), il.begin() , static_cast<size_type>(il.size()), this->priv_raw_begin())
```

<a id="sym-1633267"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1151 · function

```
boost::container::vector::vector(BOOST_RV_REF_BEG vector<T,OtherA,Options> BOOST_RV_REF_END x,typename dtl::enable_if_c<dtl::is_version<typename real_allocator<T,OtherA>::type,0>::value>::type * =0)
```

AST · строки 1151–1156

```
1155 Инициализирует — : m_holder(boost::move(x.m_holder))
1156 Пустое тело функции.
```

<a id="sym-1633268"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1168 · function

```
boost::container::vector::vector(const vector & x,const allocator_type & a)
```

AST · строки 1168–1177

```
1169 Инициализирует — : m_holder(vector_uninitialized_size, a, x.size())
1171 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1172   Обновляет this->num_alloc операцией += с x.size() != 0
1174 Вызывает ::boost::container::uninitialized_copy_alloc_n_source ( this->m_holder.alloc(), x.priv_raw_begin() , x.size(), this->priv_raw_begin())
```

<a id="sym-1633269"></a>

## boost::container::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1186 · function

```
boost::container::vector::vector(BOOST_RV_REF (vector)x,const allocator_type & a)
```

Границы Ctags · строки 1186–1205

```
1193 Если (is_propagable_from<false>(x.get_stored_allocator(), x.m_holder.start(), a))
1194   Вызывает this->m_holder.steal_resources(x.m_holder)
1196 Иначе
1197   Объявляет — const size_type n = x.size();
1198   Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
1199     Обновляет this->num_alloc операцией += с n != 0
1201   Вызывает ::boost::container::uninitialized_move_alloc_n_source ( this->m_holder.alloc(), x.priv_raw_begin() , n, this->priv_raw_begin())
```

<a id="sym-1633270"></a>

## boost::container::vector::~vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1213 · function

```
boost::container::vector::~vector()
```

AST · строки 1213–1218

```
1215 Вызывает boost::container::destroy_alloc_n (this->get_stored_allocator(), this->priv_raw_begin(), this->m_holder.m_size)
```

<a id="sym-1633271"></a>

## boost::container::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1228 · function

```
vector & boost::container::vector::operator =(BOOST_COPY_ASSIGN_REF (vector)x)
```

Границы Ctags · строки 1228–1234

```
1230 Если (BOOST_LIKELY(&x != this))
1231   Вызывает this->priv_copy_assign(x)
1233 Возвращает *this
```

<a id="sym-1633272"></a>

## boost::container::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1240 · function

```
vector & boost::container::vector::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 1240–1244

```
1242 Вызывает this->assign(il.begin(), il.end())
1243 Возвращает *this
```

<a id="sym-1633273"></a>

## boost::container::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1258 · function

```
vector & boost::container::vector::operator =(BOOST_RV_REF (vector)x)
```

Границы Ctags · строки 1258–1266

```
1262 Если (BOOST_LIKELY(&x != this))
1263   Вызывает this->priv_move_assign(boost::move(x))
1265 Возвращает *this
```

<a id="sym-1633274"></a>

## boost::container::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1286 · function

```
boost::container::vector::operator =(BOOST_RV_REF_BEG vector<value_type,OtherA,Options> BOOST_RV_REF_END x)
```

AST · строки 1286–1290

```
1288 Вызывает this->priv_move_assign(boost::move(x))
1289 Возвращает *this
```

<a id="sym-1633275"></a>

## boost::container::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1308 · function

```
boost::container::vector::operator =(const vector<value_type,OtherA,Options> & x)
```

AST · строки 1308–1312

```
1310 Вызывает this->priv_copy_assign(x)
1311 Возвращает *this
```

<a id="sym-1633276"></a>

## boost::container::vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1360 · function

```
void boost::container::vector::assign(std::initializer_list<T> il)
```

AST · строки 1360–1363

```
1362 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1633277"></a>

## boost::container::vector::set_stored_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1422 · prototype

```
m_holder. boost::container::vector::set_stored_size(input_sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633278"></a>

## boost::container::vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1431 · function

```
void boost::container::vector::assign(size_type n,const value_type & val)
```

AST · строки 1431–1432

```
1432 Вызывает this->assign(cvalue_iterator(val, n), cvalue_iterator())
```

<a id="sym-1633279"></a>

## boost::container::vector::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1439 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::vector::get_allocator() const
```

Возвращает результат this->m_holder.alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1439–1440

```
1440 Возвращает this->m_holder.alloc()
```

<a id="sym-1633280"></a>

## boost::container::vector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1450 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::vector::get_stored_allocator()
```

Возвращает результат this->m_holder.alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1450–1451

```
1451 Возвращает this->m_holder.alloc()
```

<a id="sym-1633281"></a>

## boost::container::vector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1461 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::vector::get_stored_allocator() const
```

Возвращает результат this->m_holder.alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1461–1462

```
1462 Возвращает this->m_holder.alloc()
```

<a id="sym-1633282"></a>

## boost::container::vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1475 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::vector::begin()
```

Границы Ctags · строки 1475–1476

```
1476 Возвращает iterator(this->m_holder.start())
```

<a id="sym-1633283"></a>

## boost::container::vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1483 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::vector::begin() const
```

AST · строки 1483–1484

```
1484 Возвращает const_iterator(this->m_holder.start())
```

<a id="sym-1633284"></a>

## boost::container::vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1491 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::vector::end()
```

Границы Ctags · строки 1491–1496

```
1493 Объявляет — iterator it (this->m_holder.start());
1494 Обновляет it операцией += с difference_type(this->m_holder.m_size)
1495 Возвращает it
```

<a id="sym-1633285"></a>

## boost::container::vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1503 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::vector::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1503–1504

```
1504 Возвращает this->cend()
```

<a id="sym-1633286"></a>

## boost::container::vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1512 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::vector::rbegin()
```

AST · строки 1512–1513

```
1513 Возвращает reverse_iterator(this->end())
```

<a id="sym-1633287"></a>

## boost::container::vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1521 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::vector::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1521–1522

```
1522 Возвращает this->crbegin()
```

<a id="sym-1633288"></a>

## boost::container::vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1530 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::vector::rend()
```

Границы Ctags · строки 1530–1531

```
1531 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1633289"></a>

## boost::container::vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1539 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::vector::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1540

```
1540 Возвращает this->crend()
```

<a id="sym-1633290"></a>

## boost::container::vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1547 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::vector::cbegin() const
```

AST · строки 1547–1548

```
1548 Возвращает const_iterator(this->m_holder.start())
```

<a id="sym-1633291"></a>

## boost::container::vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1555 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::vector::cend() const
```

AST · строки 1555–1560

```
1557 Объявляет — const_iterator it (this->m_holder.start());
1558 Обновляет it операцией += с difference_type(this->m_holder.m_size)
1559 Возвращает it
```

<a id="sym-1633292"></a>

## boost::container::vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1568 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::vector::crbegin() const
```

AST · строки 1568–1569

```
1569 Возвращает const_reverse_iterator(this->end())
```

<a id="sym-1633293"></a>

## boost::container::vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1577 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::vector::crend() const
```

AST · строки 1577–1578

```
1578 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1633294"></a>

## boost::container::vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1591 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::vector::empty() const
```

Возвращает результат применения оператора ! к this->m_holder.m_size.

Границы Ctags · строки 1591–1592

```
1592 Возвращает !this->m_holder.m_size
```

<a id="sym-1633295"></a>

## boost::container::vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1599 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::vector::size() const
```

Границы Ctags · строки 1599–1600

```
1600 Возвращает this->m_holder.m_size
```

<a id="sym-1633296"></a>

## boost::container::vector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1607 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::vector::max_size() const
```

Границы Ctags · строки 1607–1608

```
1608 Возвращает allocator_traits_type::max_size(this->m_holder.alloc())
```

<a id="sym-1633297"></a>

## boost::container::vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1616 · function

```
void boost::container::vector::resize(size_type new_size)
```

AST · строки 1616–1617

```
1617 Вызывает this->priv_resize(new_size, value_init, alloc_version())
```

<a id="sym-1633298"></a>

## boost::container::vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1627 · function

```
void boost::container::vector::resize(size_type new_size,default_init_t)
```

AST · строки 1627–1628

```
1628 Вызывает this->priv_resize(new_size, default_init, alloc_version())
```

<a id="sym-1633299"></a>

## boost::container::vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1636 · function

```
void boost::container::vector::resize(size_type new_size,const T & x)
```

AST · строки 1636–1637

```
1637 Вызывает this->priv_resize(new_size, x, alloc_version())
```

<a id="sym-1633300"></a>

## boost::container::vector::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1645 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::vector::capacity() const
```

Возвращает результат this->m_holder.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1645–1646

```
1646 Возвращает this->m_holder.capacity()
```

<a id="sym-1633301"></a>

## boost::container::vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1654 · function

```
void boost::container::vector::reserve(size_type new_cap)
```

AST · строки 1654–1659

```
1656 Если (this->capacity() < new_cap)
1657   Вызывает this->priv_move_to_new_buffer(new_cap, alloc_version())
```

<a id="sym-1633302"></a>

## boost::container::vector::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1667 · function

```
void boost::container::vector::shrink_to_fit()
```

AST · строки 1667–1668

```
1668 Вызывает this->priv_shrink_to_fit(alloc_version())
```

<a id="sym-1633303"></a>

## boost::container::vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1684 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vector::front()
```

Границы Ctags · строки 1684–1688

```
1686 Вызывает BOOST_ASSERT(!this->empty())
1687 Возвращает *this->m_holder.start()
```

<a id="sym-1633304"></a>

## boost::container::vector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1698 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::vector::front() const
```

AST · строки 1698–1702

```
1700 Вызывает BOOST_ASSERT(!this->empty())
1701 Возвращает *this->m_holder.start()
```

<a id="sym-1633305"></a>

## boost::container::vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1712 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vector::back()
```

Границы Ctags · строки 1712–1716

```
1714 Вызывает BOOST_ASSERT(!this->empty())
1715 Возвращает this->m_holder.start()[difference_type(this->m_holder.m_size - 1u)]
```

<a id="sym-1633306"></a>

## boost::container::vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1726 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::vector::back() const
```

AST · строки 1726–1730

```
1728 Вызывает BOOST_ASSERT(!this->empty())
1729 Возвращает this->m_holder.start()[this->m_holder.m_size - 1]
```

<a id="sym-1633307"></a>

## boost::container::vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1740 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vector::operator [](size_type n)
```

Границы Ctags · строки 1740–1744

```
1742 Вызывает BOOST_ASSERT(this->m_holder.m_size > n)
1743 Возвращает this->m_holder.start()[difference_type(n)]
```

<a id="sym-1633308"></a>

## boost::container::vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1755 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::vector::operator [](size_type n) const
```

AST · строки 1755–1759

```
1757 Вызывает BOOST_ASSERT(this->m_holder.m_size > n)
1758 Возвращает this->m_holder.start()[n]
```

<a id="sym-1633309"></a>

## boost::container::vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1773 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::vector::nth(size_type n)
```

Границы Ctags · строки 1773–1777

```
1775 Вызывает BOOST_ASSERT(this->m_holder.m_size >= n)
1776 Возвращает iterator(this->m_holder.start()+difference_type(n))
```

<a id="sym-1633310"></a>

## boost::container::vector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1791 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::vector::nth(size_type n) const
```

Границы Ctags · строки 1791–1795

```
1793 Вызывает BOOST_ASSERT(this->m_holder.m_size >= n)
1794 Возвращает const_iterator(this->m_holder.start()+difference_type(n))
```

<a id="sym-1633311"></a>

## boost::container::vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1808 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::vector::index_of(iterator p)
```

Границы Ctags · строки 1808–1812

```
1811 Возвращает this->priv_index_of(vector_iterator_get_ptr(p))
```

<a id="sym-1633312"></a>

## boost::container::vector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1825 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::vector::index_of(const_iterator p) const
```

AST · строки 1825–1829

```
1828 Возвращает this->priv_index_of(vector_iterator_get_ptr(p))
```

<a id="sym-1633313"></a>

## boost::container::vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1839 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::vector::at(size_type n)
```

AST · строки 1839–1843

```
1841 Вызывает this->priv_throw_if_out_of_range(n)
1842 Возвращает this->m_holder.start()[difference_type(n)]
```

<a id="sym-1633314"></a>

## boost::container::vector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1853 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::vector::at(size_type n) const
```

AST · строки 1853–1857

```
1855 Вызывает this->priv_throw_if_out_of_range(n)
1856 Возвращает this->m_holder.start()[n]
```

<a id="sym-1633315"></a>

## boost::container::vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1871 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD T * boost::container::vector::data()
```

Возвращает результат this->priv_raw_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1871–1872

```
1872 Возвращает this->priv_raw_begin()
```

<a id="sym-1633316"></a>

## boost::container::vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1880 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const T * boost::container::vector::data() const
```

Возвращает результат this->priv_raw_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1880–1881

```
1881 Возвращает this->priv_raw_begin()
```

<a id="sym-1633317"></a>

## boost::container::vector::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1900 · function

```
reference boost::container::vector::emplace_back(BOOST_FWD_REF (Args)...args)
```

AST · строки 1900–1914

```
1902 Объявляет — T* const p = this->priv_raw_end();
1903 Если (BOOST_LIKELY(this->room_enough()))
1905   Вызывает allocator_traits_type::construct(this->m_holder.alloc(), p, ::boost::forward<Args>(args)...)
1906   Операция — ++this->m_holder.m_size
1907   Возвращает *p
1909 Иначе
1910   Операция — typedef dtl::insert_emplace_proxy<allocator_type, Args...> proxy_t;
1911   Возвращает *this->priv_insert_forward_range_no_capacity (p, 1, proxy_t(::boost::forward<Args>(args)...), alloc_version())
```

<a id="sym-1633318"></a>

## boost::container::vector::stable_emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1925 · function

```
bool boost::container::vector::stable_emplace_back(BOOST_FWD_REF (Args)...args)
```

AST · строки 1925–1934

```
1927 Объявляет — const bool is_room_enough = this->room_enough() || (alloc_version::value == 2 && this->m_holder.try_expand_fwd(1u));
1928 Если (BOOST_LIKELY(is_room_enough))
1930   Вызывает allocator_traits_type::construct(this->m_holder.alloc(), this->priv_raw_end(), ::boost::forward<Args>(args)...)
1931   Операция — ++this->m_holder.m_size
1933 Возвращает is_room_enough
```

<a id="sym-1633319"></a>

## boost::container::vector::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1947 · function

```
iterator boost::container::vector::emplace(const_iterator position,BOOST_FWD_REF (Args)...args)
```

AST · строки 1947–1954

```
1949 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(position))
1951 Операция — typedef dtl::insert_emplace_proxy<allocator_type, Args...> proxy_t;
1952 Возвращает this->priv_insert_forward_range( vector_iterator_get_ptr(position), 1 , proxy_t(::boost::forward<Args>(args)...))
```

<a id="sym-1633320"></a>

## boost::container::vector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 1996 · prototype

```
boost::container::vector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_VECTOR_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1633321"></a>

## boost::container::vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2017 · prototype

```
void boost::container::vector::push_back(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the end of the vector
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws or
!   T's copy/move constructor throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1633322"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2031 · prototype

```
iterator boost::container::vector::insert(const_iterator position,const T & x)
```

Комментарий исходника

```
! <b>Requires</b>: position must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a copy of x before position.
!
! <b>Throws</b>: If memory allocation throws or T's copy/move constructor/assignment throws.
!
! <b>Complexity</b>: If position is end(), amortized constant time
!   Linear time otherwise.
```

<a id="sym-1633323"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2041 · prototype

```
iterator boost::container::vector::insert(const_iterator position,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: position must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a new element before position with x's resources.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: If position is end(), amortized constant time
!   Linear time otherwise.
```

<a id="sym-1633324"></a>

## boost::container::vector::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2043 · function

```
boost::container::vector::BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG(insert,T,iterator,priv_insert,const_iterator,const_iterator)
```

Границы Ctags · строки 2043–2060

```
2057 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(p))
2058 Объявляет — dtl::insert_n_copies_proxy<allocator_type> proxy(x);
2059 Возвращает this->priv_insert_forward_range(vector_iterator_get_ptr(p), n, proxy)
```

<a id="sym-1633325"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2073 · function

```
iterator boost::container::vector::insert(const_iterator pos,InIt first,InIt last,typename dtl::disable_if_or<void,dtl::is_convertible<InIt,size_type>,dtl::is_not_input_iterator<InIt>>::type * =0)
```

Границы Ctags · строки 2073–2091

```
2083 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(pos))
2084 Объявляет — const size_type n_pos = size_type(pos - this->cbegin());
2085 Объявляет — iterator it(vector_iterator_get_ptr(pos));
2086 Цикл — for(;first != last; ++first)
2087   Записывает в it значение this->emplace(it, *first)
2088   Операция — ++it
2090 Возвращает iterator(this->m_holder.start() + difference_type(n_pos))
```

<a id="sym-1633326"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2095 · function

```
iterator boost::container::vector::insert(const_iterator pos,FwdIt first,FwdIt last,typename dtl::disable_if_or<void,dtl::is_convertible<FwdIt,size_type>,dtl::is_input_iterator<FwdIt>>::type * =0)
```

AST · строки 2095–2112

```
2103 Операция — typedef typename iter_size<FwdIt>::type it_size_type;
2104 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(pos))
2105 Объявляет — const it_size_type sz = boost::container::iterator_udistance(first, last);
2106 Если (BOOST_UNLIKELY(sz > size_type(-1)))
2107   Вызывает boost::container::throw_length_error("vector::insert, FwdIt's max length reached")
2110 Объявляет — dtl::insert_range_proxy<allocator_type, FwdIt> proxy(first);
2111 Возвращает this->priv_insert_forward_range(vector_iterator_get_ptr(pos), static_cast<size_type>(sz), proxy)
```

<a id="sym-1633327"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2132 · function

```
iterator boost::container::vector::insert(const_iterator pos,size_type num,InIt first,InIt last)
```

AST · строки 2132–2140

```
2134 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(pos))
2135 Вызывает BOOST_ASSERT(dtl::is_input_iterator<InIt>::value || num == boost::container::iterator_udistance(first, last))
2137 Операция — (void)last
2138 Объявляет — dtl::insert_range_proxy<allocator_type, InIt> proxy(first);
2139 Возвращает this->priv_insert_forward_range(vector_iterator_get_ptr(pos), num, proxy)
```

<a id="sym-1633328"></a>

## boost::container::vector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2151 · function

```
iterator boost::container::vector::insert(const_iterator position,std::initializer_list<value_type> il)
```

AST · строки 2151–2155

```
2154 Возвращает this->insert(position, il.begin(), il.end())
```

<a id="sym-1633329"></a>

## boost::container::vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2163 · function

```
void boost::container::vector::pop_back()
```

Границы Ctags · строки 2163–2169

```
2165 Вызывает BOOST_ASSERT(!this->empty())
2167 Вызывает allocator_traits_type::destroy(this->get_stored_allocator(), this->priv_raw_end() - 1)
2168 Операция — --this->m_holder.m_size
```

<a id="sym-1633330"></a>

## boost::container::vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2177 · function

```
iterator boost::container::vector::erase(const_iterator position)
```

AST · строки 2177–2193

```
2179 Вызывает BOOST_ASSERT(this->priv_in_range(position))
2180 Объявляет — const pointer p = vector_iterator_get_ptr(position);
2181 Объявляет — T *const pos_ptr = boost::movelib::to_raw_pointer(p);
2182 Объявляет — T *const end_ptr = this->priv_raw_end();
2185 Операция — (void)::boost::container::move(pos_ptr + 1, end_ptr, pos_ptr)
2187 Объявляет — T *const last_ptr = end_ptr-1;
2188 Если (!value_traits::trivial_dctr_after_move || pos_ptr == last_ptr)
2189   Вызывает allocator_traits_type::destroy(this->get_stored_allocator(), last_ptr)
2191 Операция — --this->m_holder.m_size
2192 Возвращает iterator(p)
```

<a id="sym-1633331"></a>

## boost::container::vector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2201 · function

```
iterator boost::container::vector::erase(const_iterator first,const_iterator last)
```

AST · строки 2201–2218

```
2203 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(first))
2204 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(last))
2205 Вызывает BOOST_ASSERT(first <= last)
2206 Если (first != last)
2207   Объявляет — T* const old_end_ptr = this->priv_raw_end();
2208   Объявляет — T* const first_ptr = boost::movelib::to_raw_pointer(vector_iterator_get_ptr(first));
2209   Объявляет — T* const last_ptr = boost::movelib::to_raw_pointer(vector_iterator_get_ptr(last));
2210   Объявляет — T* const new_last_ptr = boost::movelib::to_raw_pointer(boost::container::move(last_ptr, old_end_ptr, first_ptr));
2211   Объявляет — const size_type n = static_cast<size_type>(old_end_ptr - new_last_ptr);
2212   Если (!value_traits::trivial_dctr_after_move || old_end_ptr == last_ptr)
2213     Вызывает boost::container::destroy_alloc_n(this->get_stored_allocator(), new_last_ptr, n)
2215   Вызывает this->m_holder.dec_stored_size(n)
2217 Возвращает iterator(vector_iterator_get_ptr(first))
```

<a id="sym-1633332"></a>

## boost::container::vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2225 · function

```
void boost::container::vector::swap(vector & x)
```

Границы Ctags · строки 2225–2231

```
2230 Вызывает this->priv_swap(x, dtl::bool_<dtl::is_version<allocator_type, 0>::value>())
```

<a id="sym-1633333"></a>

## boost::container::vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2243 · function

```
void boost::container::vector::swap(vector<T,OtherA,Options> & x,typename dtl::enable_if_and<void,dtl::is_version<typename real_allocator<T,OtherA>::type,0>,dtl::is_different<typename real_allocator<T,OtherA>::type,allocator_type>>::type * =0)
```

Передаёт управление this->m_holder.deep_swap с аргументами x.m_holder. Сам вызов записан как отдельная инструкция.

AST · строки 2243–2250

```
2250 Вызывает this->m_holder.deep_swap(x.m_holder)
```

<a id="sym-1633334"></a>

## boost::container::vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2259 · function

```
void boost::container::vector::clear()
```

Передаёт управление this->priv_destroy_all без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2259–2260

```
2260 Вызывает this->priv_destroy_all()
```

<a id="sym-1633335"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2265 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const vector & x,const vector & y)
```

AST · строки 2265–2266

```
2266 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1633336"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2271 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const vector & x,const vector & y)
```

AST · строки 2271–2272

```
2272 Возвращает !(x == y)
```

<a id="sym-1633337"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2277 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const vector & x,const vector & y)
```

AST · строки 2277–2278

```
2278 Возвращает boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1633338"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2283 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const vector & x,const vector & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 2283–2284

```
2284 Возвращает y < x
```

<a id="sym-1633339"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2289 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const vector & x,const vector & y)
```

AST · строки 2289–2290

```
2290 Возвращает !(y < x)
```

<a id="sym-1633340"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2295 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const vector & x,const vector & y)
```

AST · строки 2295–2296

```
2296 Возвращает !(x < y)
```

<a id="sym-1633341"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2301 · function

```
void boost::container::swap(vector & x,vector & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2301–2303

```
2303 Вызывает x.swap(y)
```

<a id="sym-1633342"></a>

## boost::container::vector::stable_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2315 · function

```
bool boost::container::vector::stable_reserve(size_type new_cap)
```

AST · строки 2315–2319

```
2317 Объявляет — const size_type cp = this->capacity();
2318 Возвращает cp >= new_cap || (alloc_version::value == 2 && this->m_holder.try_expand_fwd(size_type(new_cap - cp)))
```

<a id="sym-1633343"></a>

## boost::container::vector::insert_ordered_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2324 · function

```
void boost::container::vector::insert_ordered_at(const size_type element_count,BiDirPosConstIt last_position_it,BiDirValueIt last_value_it)
```

AST · строки 2324–2328

```
2326 Операция — typedef vector_insert_ordered_cursor<BiDirPosConstIt, BiDirValueIt> inserter_t;
2327 Возвращает this->priv_insert_ordered_at(element_count, inserter_t(last_position_it, last_value_it))
```

<a id="sym-1633344"></a>

## boost::container::vector::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2331 · function

```
void boost::container::vector::merge(InputIt first,InputIt last)
```

AST · строки 2331–2332

```
2332 Вызывает this->merge(first, last, value_less_t())
```

<a id="sym-1633345"></a>

## boost::container::vector::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2340 · function

```
boost::container::vector::merge(InputIt first,InputIt last,Compare comp)
```

AST · строки 2340–2353

```
2342 Объявляет — size_type const s = this->size();
2343 Объявляет — size_type const c = this->capacity();
2344 Объявляет — size_type n = 0;
2345 Объявляет — size_type const free_cap = c - s;
2347 Если (free_cap < (n = boost::container::iterator_udistance(first, last)))
2348   Вызывает this->priv_merge_in_new_buffer(first, n, comp, alloc_version())
2350 Иначе
2351   Вызывает this->priv_merge_generic(first, last, comp)
```

<a id="sym-1633346"></a>

## boost::container::vector::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2361 · function

```
boost::container::vector::merge(InputIt first,InputIt last,Compare comp)
```

Передаёт управление this->priv_merge_generic с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 2361–2364

```
2363 Вызывает this->priv_merge_generic(first, last, comp)
```

<a id="sym-1633347"></a>

## boost::container::vector::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2367 · function

```
void boost::container::vector::merge_unique(InputIt first,InputIt last)
```

AST · строки 2367–2368

```
2368 Вызывает this->merge_unique(first, last, value_less_t())
```

<a id="sym-1633348"></a>

## boost::container::vector::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2376 · function

```
boost::container::vector::merge_unique(InputIt first,InputIt last,Compare comp)
```

AST · строки 2376–2384

```
2378 Объявляет — size_type const old_size = this->size();
2379 Вызывает this->priv_set_difference_back(first, last, comp)
2380 Объявляет — T *const raw_beg = this->priv_raw_begin();
2381 Объявляет — T *const raw_end = this->priv_raw_end();
2382 Объявляет — T *raw_pos = raw_beg + old_size;
2383 Вызывает boost::movelib::adaptive_merge(raw_beg, raw_pos, raw_end, comp, raw_end, this->capacity() - this->size())
```

<a id="sym-1633349"></a>

## boost::container::vector::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2392 · function

```
boost::container::vector::merge_unique(InputIt first,InputIt last,Compare comp)
```

AST · строки 2392–2399

```
2394 Объявляет — iterator pos = this->insert(this->end(), first, last);
2395 Объявляет — const iterator e = boost::movelib::inplace_set_unique_difference(pos, this->end(), this->begin(), pos, comp);
2396 Вызывает this->erase(e, this->end())
2397 Вызывает boost::movelib::adaptive_merge( this->begin(), pos, e, comp , this->priv_raw_end(), this->capacity() - this->size())
```

<a id="sym-1633350"></a>

## boost::container::vector::unused_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2402 · function

```
T * boost::container::vector::unused_storage(size_type & sz)
```

AST · строки 2402–2406

```
2404 Записывает в sz значение static_cast<size_type>(this->capacity() - this->size())
2405 Возвращает this->priv_raw_end()
```

<a id="sym-1633351"></a>

## boost::container::vector::priv_merge_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2412 · function

```
void boost::container::vector::priv_merge_generic(InputIt first,InputIt last,Compare comp)
```

AST · строки 2412–2420

```
2414 Объявляет — size_type const old_s = this->size();
2415 Вызывает this->insert(this->cend(), first, last)
2416 Объявляет — T* const raw_beg = this->priv_raw_begin();
2417 Объявляет — T* const raw_end = this->priv_raw_end();
2418 Объявляет — T* const raw_pos = raw_beg + old_s;
2419 Вызывает boost::movelib::adaptive_merge(raw_beg, raw_pos, raw_end, comp, raw_end, this->capacity() - this->size())
```

<a id="sym-1633352"></a>

## boost::container::vector::priv_insert_ordered_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2423 · function

```
void boost::container::vector::priv_insert_ordered_at(const size_type element_count,PositionValue position_value)
```

AST · строки 2423–2477

```
2425 Объявляет — const size_type old_size_pos = this->size();
2426 Вызывает this->reserve(old_size_pos + element_count)
2427 Объявляет — T* const begin_ptr = this->priv_raw_begin();
2428 Объявляет — size_type insertions_left = element_count;
2429 Объявляет — size_type prev_pos = old_size_pos;
2430 Объявляет — size_type old_hole_size = element_count;
2434 Объявляет — typename value_traits::ArrayDestructor past_hole_values_destroyer (begin_ptr + old_size_pos + element_count, this->m_holder.alloc(), size_type(0u));
2438 Цикл с условием — while(insertions_left)
2439   Операция — --position_value
2440   Объявляет — size_type const pos = position_value.get_pos();
2441   Вызывает BOOST_ASSERT(pos != size_type(-1) && pos <= old_size_pos && pos <= prev_pos)
2445   Объявляет — size_type new_hole_size = (pos != prev_pos) ? priv_insert_ordered_at_shift_range(pos, prev_pos, this->size(), insertions_left) : old_hole_size ;
2449   Если (new_hole_size)
2451     Вызывает past_hole_values_destroyer.increment_size_backwards(prev_pos - pos)
2453     Вызывает allocator_traits_type::construct(this->m_holder.alloc(), begin_ptr + pos + insertions_left - 1, position_value.get_val())
2454     Если (--new_hole_size)
2456       Вызывает past_hole_values_destroyer.increment_size_backwards(size_type(1u))
2458     Иначе
2460       Вызывает past_hole_values_destroyer.release()
2461       Вызывает this->m_holder.inc_stored_size(element_count)
2464   Иначе
2465     Если (old_hole_size)
2467       Вызывает past_hole_values_destroyer.release()
2468       Вызывает this->m_holder.inc_stored_size(element_count)
2471     Записывает в begin_ptr[pos + insertions_left - 1] значение position_value.get_val()
2473   Операция — --insertions_left
2474   Записывает в old_hole_size значение new_hole_size
2475   Записывает в prev_pos значение pos
```

<a id="sym-1633353"></a>

## boost::container::vector::priv_set_difference_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2480 · function

```
void boost::container::vector::priv_set_difference_back(InputIt first1,InputIt last1,Compare comp)
```

AST · строки 2480–2511

```
2482 Объявляет — T * old_first2 = this->priv_raw_begin();
2483 Объявляет — T * first2 = old_first2;
2484 Объявляет — T * last2 = this->priv_raw_end();
2486 Цикл с условием — while (first1 != last1)
2487   Если (first2 == last2)
2488     Вызывает this->insert(this->cend(), first1, last1)
2489     Завершает вызов без значения
2492   Если (comp(*first1, *first2))
2493     Вызывает this->emplace_back(*first1)
2494     Объявляет — T * const raw_begin = this->priv_raw_begin();
2495     Если (old_first2 != raw_begin)
2498       Записывает в first2 значение raw_begin + (first2 - old_first2)
2499       Записывает в last2 значение raw_begin + (last2 - old_first2)
2500       Записывает в old_first2 значение raw_begin
2502     Операция — ++first1
2504   Иначе
2505     Если (!comp(*first2, *first1))
2506       Операция — ++first1
2508     Операция — ++first2
```

<a id="sym-1633354"></a>

## boost::container::vector::priv_merge_in_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2514 · function

```
void boost::container::vector::priv_merge_in_new_buffer(FwdIt,size_type,Compare,version_0)
```

Передаёт управление alloc_holder_t::on_capacity_overflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2514–2517

```
2516 Вызывает alloc_holder_t::on_capacity_overflow()
```

<a id="sym-1633355"></a>

## boost::container::vector::priv_merge_in_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2520 · function

```
void boost::container::vector::priv_merge_in_new_buffer(FwdIt first,size_type n,Compare comp,Version)
```

AST · строки 2520–2574

```
2522 Объявляет — size_type const new_size = this->size() + n;
2523 Объявляет — size_type new_cap = new_size;
2524 Объявляет — pointer p = pointer();
2525 Объявляет — pointer const new_storage = this->m_holder.allocation_command(allocate_new, new_size, new_cap, p);
2527 Вызывает BOOST_ASSERT((new_cap >= this->size() ) && (new_cap - this->size()) >= n)
2528 Объявляет — allocator_type &a = this->m_holder.alloc();
2529 Объявляет — typename value_traits::ArrayDeallocator new_buffer_deallocator(new_storage, a, new_cap);
2530 Объявляет — typename value_traits::ArrayDestructor new_values_destroyer(new_storage, a, 0u);
2531 Объявляет — T* pbeg = this->priv_raw_begin();
2532 Объявляет — size_type const old_size = this->size();
2533 Объявляет — T* const pend = pbeg + old_size;
2534 Объявляет — T* d_first = boost::movelib::to_raw_pointer(new_storage);
2535 Объявляет — size_type added = n;
2537 Цикл с условием — while(1)
2538   Если (!n)
2539     Вызывает ::boost::container::uninitialized_move_alloc(this->m_holder.alloc(), pbeg, pend, d_first)
2540     Выходит из ближайшего цикла или switch — break;
2542   Иначе
2542     Если (pbeg == pend)
2543       Вызывает ::boost::container::uninitialized_move_alloc_n(this->m_holder.alloc(), first, n, d_first)
2544       Выходит из ближайшего цикла или switch — break;
2547     Иначе
2547       Если (comp(*first, *pbeg))
2548         Вызывает allocator_traits_type::construct( this->m_holder.alloc(), d_first, *first )
2549         Вызывает new_values_destroyer.increment_size(1u)
2550         Операция — ++first
2551         Операция — --n
2552         Операция — ++d_first
2554       Иначе
2555         Вызывает allocator_traits_type::construct( this->m_holder.alloc(), d_first, boost::move(*pbeg) )
2556         Вызывает new_values_destroyer.increment_size(1u)
2557         Операция — ++pbeg
2558         Операция — ++d_first
2563 Объявляет — pointer const old_p = this->m_holder.start();
2564 Объявляет — size_type const old_cap = this->m_holder.capacity();
2565 Вызывает boost::container::destroy_alloc_n(a, boost::movelib::to_raw_pointer(old_p), old_size)
2566 Если (old_cap > 0)
2567   Вызывает this->m_holder.deallocate(old_p, old_cap)
2569 Вызывает m_holder.set_stored_size(old_size + added)
2570 Вызывает this->m_holder.start(new_storage)
2571 Вызывает this->m_holder.capacity(new_cap)
2572 Вызывает new_buffer_deallocator.release()
2573 Вызывает new_values_destroyer.release()
```

<a id="sym-1633356"></a>

## boost::container::vector::room_enough

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2576 · function

```
bool boost::container::vector::room_enough() const
```

AST · строки 2576–2577

```
2577 Возвращает this->m_holder.m_size != this->m_holder.capacity()
```

<a id="sym-1633357"></a>

## boost::container::vector::back_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2579 · function

```
pointer boost::container::vector::back_ptr() const
```

AST · строки 2579–2580

```
2580 Возвращает this->m_holder.start() + difference_type(this->m_holder.m_size)
```

<a id="sym-1633358"></a>

## boost::container::vector::priv_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2582 · function

```
size_type boost::container::vector::priv_index_of(pointer p) const
```

AST · строки 2582–2587

```
2584 Вызывает BOOST_ASSERT(this->m_holder.start() <= p)
2585 Вызывает BOOST_ASSERT(p <= (this->m_holder.start()+difference_type(this->size())))
2586 Возвращает static_cast<size_type>(p - this->m_holder.start())
```

<a id="sym-1633359"></a>

## boost::container::vector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2590 · function

```
void boost::container::vector::priv_move_assign(BOOST_RV_REF_BEG vector<T,OtherA,Options> BOOST_RV_REF_END x,typename dtl::enable_if_c<dtl::is_version<typename real_allocator<T,OtherA>::type,0>::value>::type * =0)
```

AST · строки 2590–2607

```
2594 Если (!dtl::is_same<typename real_allocator<T, OtherA>::type, allocator_type>::value && this->capacity() < x.size())
2596   Вызывает alloc_holder_t::on_capacity_overflow()
2598 Объявляет — T* const this_start = this->priv_raw_begin();
2599 Объявляет — T* const other_start = x.priv_raw_begin();
2600 Объявляет — const size_type this_sz = m_holder.m_size;
2601 Объявляет — const size_type other_sz = static_cast<size_type>(x.m_holder.m_size);
2602 Вызывает boost::container::move_assign_range_alloc_n(this->m_holder.alloc(), other_start, other_sz, this_start, this_sz)
2603 Вызывает m_holder.set_stored_size(other_sz)
2606 Вызывает x.clear()
```

<a id="sym-1633360"></a>

## boost::container::vector::priv_move_assign_steal_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2610 · function

```
void boost::container::vector::priv_move_assign_steal_or_assign(BOOST_RV_REF_BEG vector<T,OtherA,Options> BOOST_RV_REF_END x,dtl::true_type)
```

AST · строки 2610–2616

```
2612 Вызывает this->clear()
2613 Если (BOOST_LIKELY(!!this->m_holder.m_start))
2614   Вызывает this->m_holder.deallocate(this->m_holder.m_start, this->m_holder.m_capacity)
2615 Вызывает this->m_holder.steal_resources(x.m_holder)
```

<a id="sym-1633361"></a>

## boost::container::vector::priv_move_assign_steal_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2619 · function

```
void boost::container::vector::priv_move_assign_steal_or_assign(BOOST_RV_REF_BEG vector<T,OtherA,Options> BOOST_RV_REF_END x,dtl::false_type)
```

AST · строки 2619–2639

```
2621 Объявляет — const bool propagate_alloc = allocator_traits_type::propagate_on_container_move_assignment::value;
2622 Объявляет — allocator_type& this_alloc = this->m_holder.alloc();
2623 Объявляет — allocator_type& x_alloc = x.m_holder.alloc();
2627 Объявляет — const bool is_buffer_propagable_from_x = is_propagable_from<propagate_alloc>(x_alloc, x.m_holder.start(), this_alloc);
2629 Если (is_buffer_propagable_from_x)
2630   Вызывает this->priv_move_assign_steal_or_assign(boost::move(x), dtl::true_type())
2634 Иначе
2635   Вызывает this->assign( boost::make_move_iterator(boost::movelib::iterator_to_raw_pointer(x.begin())) , boost::make_move_iterator(boost::movelib::iterator_to_raw_pointer(x.end())) )
2637   Вызывает x.clear()
```

<a id="sym-1633362"></a>

## boost::container::vector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2642 · function

```
void boost::container::vector::priv_move_assign(BOOST_RV_REF_BEG vector<T,OtherA,Options> BOOST_RV_REF_END x,typename dtl::disable_if_or<void,dtl::is_version<typename real_allocator<T,OtherA>::type,0>,dtl::is_different<typename real_allocator<T,OtherA>::type,allocator_type>>::type * =0)
```

AST · строки 2642–2663

```
2651 Вызывает BOOST_ASSERT(this != &x || x.size() == 0)
2652 Объявляет — const bool alloc_is_always_equal = allocator_traits_type::is_always_equal::value;
2653 Объявляет — const bool propagate_alloc = allocator_traits_type::propagate_on_container_move_assignment::value;
2654 Объявляет — const bool partially_propagable_alloc = allocator_traits_type::is_partially_propagable::value;
2655 Объявляет — const bool data_can_be_always_be_stolen = alloc_is_always_equal || (propagate_alloc && !partially_propagable_alloc);
2657 Вызывает this->priv_move_assign_steal_or_assign(boost::move(x), dtl::bool_<data_can_be_always_be_stolen>())
2660 Объявляет — allocator_type& this_alloc = this->m_holder.alloc();
2661 Объявляет — allocator_type& x_alloc = x.m_holder.alloc();
2662 Вызывает dtl::move_alloc(this_alloc, x_alloc, dtl::bool_<propagate_alloc>())
```

<a id="sym-1633363"></a>

## boost::container::vector::priv_copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2666 · function

```
void boost::container::vector::priv_copy_assign(const vector<T,OtherA,Options> & x,typename dtl::enable_if_c<dtl::is_version<typename real_allocator<T,OtherA>::type,0>::value>::type * =0)
```

AST · строки 2666–2680

```
2670 Если (!dtl::is_same<typename real_allocator<T, OtherA>::type, allocator_type>::value && this->capacity() < x.size())
2672   Вызывает alloc_holder_t::on_capacity_overflow()
2674 Объявляет — T* const this_start = this->priv_raw_begin();
2675 Объявляет — T* const other_start = x.priv_raw_begin();
2676 Объявляет — const size_type this_sz = m_holder.m_size;
2677 Объявляет — const size_type other_sz = static_cast<size_type>(x.m_holder.m_size);
2678 Вызывает boost::container::copy_assign_range_alloc_n(this->m_holder.alloc(), other_start, other_sz, this_start, this_sz)
2679 Вызывает m_holder.set_stored_size(other_sz)
```

<a id="sym-1633364"></a>

## boost::container::vector::priv_copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2688 · function

```
boost::container::vector::priv_copy_assign(const vector<T,OtherA,Options> & x)
```

AST · строки 2688–2700

```
2690 Объявляет — allocator_type &this_alloc = this->m_holder.alloc();
2691 Объявляет — const allocator_type &x_alloc = x.m_holder.alloc();
2692 Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
2694 Если (flag && this_alloc != x_alloc)
2695   Вызывает this->clear()
2696   Вызывает this->shrink_to_fit()
2698 Вызывает dtl::assign_alloc(this_alloc, x_alloc, flag)
2699 Вызывает this->assign( x.priv_raw_begin(), x.priv_raw_end() )
```

<a id="sym-1633365"></a>

## boost::container::vector::priv_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2703 · function

```
void boost::container::vector::priv_swap(Vector & x,dtl::true_type)
```

Передаёт управление this->m_holder.deep_swap с аргументами x.m_holder. Сам вызов записан как отдельная инструкция.

AST · строки 2703–2704

```
2704 Вызывает this->m_holder.deep_swap(x.m_holder)
```

<a id="sym-1633366"></a>

## boost::container::vector::priv_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2707 · function

```
void boost::container::vector::priv_swap(Vector & x,dtl::false_type)
```

AST · строки 2707–2722

```
2709 Вызывает BOOST_ASSERT(allocator_traits_type::propagate_on_container_swap::value || allocator_traits_type::is_always_equal::value || this->get_stored_allocator() == x.get_stored_allocator())
2713 Если (BOOST_UNLIKELY(&x == this))
2714   Завершает вызов без значения
2718 Вызывает this->m_holder.swap_resources(x.m_holder)
2720 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_swap::value> flag;
2721 Вызывает dtl::swap_alloc(this->m_holder.alloc(), x.m_holder.alloc(), flag)
```

<a id="sym-1633367"></a>

## boost::container::vector::prot_swap_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2726 · function

```
void boost::container::vector::prot_swap_small(Vector & x,std::size_t internal_capacity)
```

AST · строки 2726–2816

```
2728 Если (BOOST_UNLIKELY(&x == this))
2729   Завершает вызов без значения
2732 Объявляет — const bool propagate_alloc = allocator_traits_type::propagate_on_container_swap::value;
2733 Если (are_swap_propagable<propagate_alloc> ( this->get_stored_allocator(), this->m_holder.start(), x.get_stored_allocator(), x.m_holder.start()))
2735   Вызывает this->priv_swap(x, dtl::false_())
2736   Завершает вызов без значения
2739 Объявляет — allocator_type &th_al = this->get_stored_allocator();
2740 Объявляет — allocator_type &ot_al = x.get_stored_allocator();
2742 Объявляет — const bool is_this_data_propagable = is_propagable_from<propagate_alloc>(th_al, this->data(), ot_al);
2743 Объявляет — const bool is_that_data_propagable = is_propagable_from<propagate_alloc>(ot_al, x.data(), th_al);
2745 Если (internal_capacity && (is_this_data_propagable || is_that_data_propagable))
2747   Объявляет — vector& extmem = is_this_data_propagable ? *this : x;
2748   Объявляет — vector& intmem = is_this_data_propagable ? x : *this;
2751   Объявляет — pointer const orig_extdata = extmem.data();
2752   Объявляет — const size_type orig_extmem_size = extmem.size();
2753   Объявляет — const size_type orig_extmem_cap = extmem.capacity();
2756   Записывает в extmem.m_holder.m_start значение extmem.get_stored_allocator().internal_storage()
2757   Вызывает extmem.m_holder.set_stored_size(0u)
2758   Вызывает extmem.m_holder.set_stored_capacity(internal_capacity)
2762   Объявляет — typename value_traits::ArrayDeallocator new_buffer_deallocator(orig_extdata, extmem.get_stored_allocator(), orig_extmem_cap);
2763   Объявляет — typename value_traits::ArrayDestructor new_values_destroyer(orig_extdata, extmem.get_stored_allocator(), orig_extmem_size);
2766   Вызывает BOOST_ASSERT(extmem.capacity() >= intmem.size())
2767   Вызывает ::boost::container::uninitialized_move_alloc_n (intmem.get_stored_allocator(), intmem.priv_raw_begin(), intmem.size(), extmem.priv_raw_begin())
2771   Вызывает extmem.m_holder.set_stored_size(intmem.size())
2773   Вызывает new_buffer_deallocator.release()
2774   Вызывает new_values_destroyer.release()
2778   Вызывает boost::container::destroy_alloc_n ( intmem.get_stored_allocator(), intmem.priv_raw_begin() , intmem.size())
2783   Записывает в intmem.m_holder.m_start значение orig_extdata
2784   Вызывает intmem.m_holder.set_stored_size(orig_extmem_size)
2785   Вызывает intmem.m_holder.set_stored_capacity(orig_extmem_cap)
2788   Вызывает dtl::swap_alloc(this->m_holder.alloc(), x.m_holder.alloc(), dtl::bool_<propagate_alloc>())
2790 Иначе
2791   Объявляет — bool const t_smaller = this->size() < x.size();
2792   Объявляет — vector &sml = t_smaller ? *this : x;
2793   Объявляет — vector &big = t_smaller ? x : *this;
2796   Объявляет — size_type const common_elements = sml.size();
2797   Цикл — for(size_type i = 0; i != common_elements; ++i)
2798     Вызывает boost::adl_move_swap(sml[i], big[i])
2802   Вызывает dtl::swap_alloc(this->m_holder.alloc(), x.m_holder.alloc(), dtl::bool_<propagate_alloc>())
2805   Объявляет — T *const raw_big_nth = boost::movelib::iterator_to_raw_pointer(big.nth(common_elements));
2806   Вызывает sml.insert(sml.cend() , boost::make_move_iterator(raw_big_nth) , boost::make_move_iterator(boost::movelib::iterator_to_raw_pointer(big.end())))
2811   Вызывает boost::container::destroy_alloc_n ( sml.get_stored_allocator(), raw_big_nth , std::size_t(big.m_holder.m_size - common_elements))
2814   Вызывает big.m_holder.set_stored_size(common_elements)
```

<a id="sym-1633368"></a>

## boost::container::vector::priv_move_to_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2818 · function

```
void boost::container::vector::priv_move_to_new_buffer(size_type,version_0)
```

Передаёт управление alloc_holder_t::on_capacity_overflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2818–2819

```
2819 Вызывает alloc_holder_t::on_capacity_overflow()
```

<a id="sym-1633369"></a>

## boost::container::vector::priv_dummy_empty_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2821 · function

```
dtl::insert_range_proxy<allocator_type,boost::move_iterator<T * >> boost::container::vector::priv_dummy_empty_proxy()
```

AST · строки 2821–2825

```
2823 Возвращает dtl::insert_range_proxy<allocator_type, boost::move_iterator<T*> > (::boost::make_move_iterator((T *)0))
```

<a id="sym-1633370"></a>

## boost::container::vector::priv_move_to_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2827 · function

```
void boost::container::vector::priv_move_to_new_buffer(size_type new_cap,version_1)
```

AST · строки 2827–2838

```
2831 Объявляет — pointer const p = this->m_holder.allocate(new_cap);
2832 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
2833   Операция — ++this->num_alloc
2836 Вызывает this->priv_insert_forward_range_new_allocation ( boost::movelib::to_raw_pointer(p), new_cap, this->priv_raw_end(), 0, this->priv_dummy_empty_proxy())
```

<a id="sym-1633371"></a>

## boost::container::vector::priv_move_to_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2840 · function

```
void boost::container::vector::priv_move_to_new_buffer(size_type new_cap,version_2)
```

AST · строки 2840–2875

```
2844 Объявляет — bool same_buffer_start;
2845 Объявляет — size_type real_cap = 0;
2846 Объявляет — pointer reuse(this->m_holder.start());
2847 Объявляет — pointer const ret(this->m_holder.allocation_command(allocate_new | expand_fwd | expand_bwd, new_cap, real_cap = new_cap, reuse));
2850 Записывает в same_buffer_start значение reuse && this->m_holder.start() == ret
2851 Если (same_buffer_start)
2852   Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
2853     Операция — ++this->num_expand_fwd
2855   Вызывает this->m_holder.capacity(real_cap)
2857 Иначе
2858   Объявляет — T * const new_mem = boost::movelib::to_raw_pointer(ret);
2859   Объявляет — T * const ins_pos = this->priv_raw_end();
2860   Если (reuse)
2861     Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
2862       Операция — ++this->num_expand_bwd
2864     Вызывает this->priv_insert_forward_range_expand_backwards ( new_mem, real_cap, ins_pos, 0, this->priv_dummy_empty_proxy())
2867   Иначе
2868     Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
2869       Операция — ++this->num_alloc
2871     Вызывает this->priv_insert_forward_range_new_allocation ( new_mem, real_cap, ins_pos, 0, this->priv_dummy_empty_proxy())
```

<a id="sym-1633372"></a>

## boost::container::vector::priv_destroy_last_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2877 · function

```
void boost::container::vector::priv_destroy_last_n(const size_type n)
```

AST · строки 2877–2882

```
2879 Вызывает BOOST_ASSERT(n <= this->m_holder.m_size)
2880 Вызывает boost::container::destroy_alloc_n(this->get_stored_allocator(), this->priv_raw_end() - n, n)
2881 Вызывает this->m_holder.dec_stored_size(n)
```

<a id="sym-1633373"></a>

## boost::container::vector::priv_uninitialized_construct_at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2885 · function

```
void boost::container::vector::priv_uninitialized_construct_at_end(InpIt first,InpIt last)
```

AST · строки 2885–2890

```
2887 Объявляет — T* const old_end_pos = this->priv_raw_end();
2888 Объявляет — T* const new_end_pos = boost::container::uninitialized_copy_alloc(this->m_holder.alloc(), first, last, old_end_pos);
2889 Вызывает this->m_holder.inc_stored_size(static_cast<size_type>(new_end_pos - old_end_pos))
```

<a id="sym-1633374"></a>

## boost::container::vector::priv_destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2892 · function

```
void boost::container::vector::priv_destroy_all()
```

Границы Ctags · строки 2892–2897

```
2894 Вызывает boost::container::destroy_alloc_n (this->get_stored_allocator(), this->priv_raw_begin(), this->m_holder.m_size)
2896 Записывает в this->m_holder.m_size значение 0
```

<a id="sym-1633375"></a>

## boost::container::vector::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2900 · function

```
iterator boost::container::vector::priv_insert(const const_iterator & p,BOOST_FWD_REF (U)u)
```

AST · строки 2900–2903

```
2902 Возвращает this->emplace(p, ::boost::forward<U>(u))
```

<a id="sym-1633376"></a>

## boost::container::vector::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2906 · function

```
void boost::container::vector::priv_push_back(BOOST_FWD_REF (U)u)
```

AST · строки 2906–2909

```
2908 Вызывает this->emplace_back(::boost::forward<U>(u))
```

<a id="sym-1633377"></a>

## boost::container::vector::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2912 · function

```
void boost::container::vector::priv_push_back(::boost::move_detail::nat)
```

AST · строки 2912–2913

```
2913 Пустое тело функции.
```

<a id="sym-1633378"></a>

## boost::container::vector::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2915 · function

```
iterator boost::container::vector::priv_insert(const_iterator,::boost::move_detail::nat)
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2915–2916

```
2916 Возвращает iterator()
```

<a id="sym-1633379"></a>

## boost::container::vector::priv_resize_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2918 · function

```
dtl::insert_n_copies_proxy<allocator_type> boost::container::vector::priv_resize_proxy(const T & x)
```

AST · строки 2918–2919

```
2919 Возвращает dtl::insert_n_copies_proxy<allocator_type>(x)
```

<a id="sym-1633380"></a>

## boost::container::vector::priv_resize_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2921 · function

```
dtl::insert_default_initialized_n_proxy<allocator_type> boost::container::vector::priv_resize_proxy(default_init_t)
```

AST · строки 2921–2922

```
2922 Возвращает dtl::insert_default_initialized_n_proxy<allocator_type>()
```

<a id="sym-1633381"></a>

## boost::container::vector::priv_resize_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2924 · function

```
dtl::insert_value_initialized_n_proxy<allocator_type> boost::container::vector::priv_resize_proxy(value_init_t)
```

AST · строки 2924–2925

```
2925 Возвращает dtl::insert_value_initialized_n_proxy<allocator_type>()
```

<a id="sym-1633382"></a>

## boost::container::vector::prot_shrink_to_fit_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2928 · function

```
void boost::container::vector::prot_shrink_to_fit_small(pointer const small_buffer,const size_type small_capacity)
```

AST · строки 2928–2959

```
2930 Объявляет — const size_type cp = this->m_holder.capacity();
2931 Если (cp && this->m_holder.m_start != small_buffer)
2932   Объявляет — const size_type sz = this->size();
2933   Если (!sz)
2934     Если (BOOST_LIKELY(!!this->m_holder.m_start))
2935       Вызывает this->m_holder.deallocate(this->m_holder.m_start, cp)
2936     Записывает в this->m_holder.m_start значение small_buffer
2937     Вызывает this->m_holder.set_stored_capacity(small_capacity)
2939   Иначе
2939     Если (sz <= small_capacity)
2940       Объявляет — T *const oldbuf = boost::movelib::to_raw_pointer(this->m_holder.m_start);
2941       Вызывает ::boost::container::uninitialized_move_alloc_n ( this->get_stored_allocator() , oldbuf , sz , boost::movelib::to_raw_pointer(small_buffer) )
2947       Вызывает boost::container::destroy_alloc_n(this->get_stored_allocator(), oldbuf, sz)
2949       Если (BOOST_LIKELY(!!this->m_holder.m_start))
2950         Вызывает this->m_holder.deallocate(this->m_holder.m_start, cp)
2952       Записывает в this->m_holder.m_start значение small_buffer
2953       Вызывает this->m_holder.set_stored_capacity(small_capacity)
2955     Иначе
2955       Если (sz < cp)
2956         Вызывает this->priv_move_to_new_buffer(sz, alloc_version())
```

<a id="sym-1633383"></a>

## boost::container::vector::priv_shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2962 · function

```
void boost::container::vector::priv_shrink_to_fit(version_0)
```

Границы Ctags · строки 2962–2963

```
2963 Пустое тело функции.
```

<a id="sym-1633384"></a>

## boost::container::vector::priv_shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2965 · function

```
void boost::container::vector::priv_shrink_to_fit(version_1)
```

AST · строки 2965–2980

```
2967 Объявляет — const size_type cp = this->m_holder.capacity();
2968 Если (cp)
2969   Объявляет — const size_type sz = this->size();
2970   Если (!sz)
2971     Если (BOOST_LIKELY(!!this->m_holder.m_start))
2972       Вызывает this->m_holder.deallocate(this->m_holder.m_start, cp)
2973     Записывает в this->m_holder.m_start значение pointer()
2974     Записывает в this->m_holder.m_capacity значение 0
2976   Иначе
2976     Если (sz < cp)
2977       Вызывает this->priv_move_to_new_buffer(sz, alloc_version())
```

<a id="sym-1633385"></a>

## boost::container::vector::priv_shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 2982 · function

```
void boost::container::vector::priv_shrink_to_fit(version_2)
```

Границы Ctags · строки 2982–3005

```
2984 Объявляет — const size_type cp = this->m_holder.capacity();
2985 Если (cp)
2986   Объявляет — const size_type sz = this->size();
2987   Если (!sz)
2988     Если (BOOST_LIKELY(!!this->m_holder.m_start))
2989       Вызывает this->m_holder.deallocate(this->m_holder.m_start, cp)
2990     Записывает в this->m_holder.m_start значение pointer()
2991     Записывает в this->m_holder.m_capacity значение 0
2993   Иначе
2994     Объявляет — size_type received_size = sz;
2995     Объявляет — pointer reuse(this->m_holder.start());
2996     Если (this->m_holder.allocation_command (shrink_in_place | nothrow_allocation, cp, received_size, reuse))
2998       Вызывает this->m_holder.capacity(received_size)
2999       Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
3000         Операция — ++this->num_shrink
```

<a id="sym-1633386"></a>

## boost::container::vector::priv_insert_forward_range_no_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3012 · function

```
iterator boost::container::vector::priv_insert_forward_range_no_capacity(T * const,const size_type,const InsertionProxy,version_0)
```

AST · строки 3012–3016

```
3015 Возвращает alloc_holder_t::on_capacity_overflow(), iterator()
```

<a id="sym-1633387"></a>

## boost::container::vector::priv_insert_forward_range_no_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3022 · function

```
BOOST_CONTAINER_NOINLINE iterator boost::container::vector::priv_insert_forward_range_no_capacity(T * const raw_pos,const size_type n,const InsertionProxy insert_range_proxy,version_1)
```

AST · строки 3022–3036

```
3026 Объявляет — const size_type n_pos = static_cast<size_type>(raw_pos - this->priv_raw_begin());
3028 Объявляет — const size_type new_cap = this->m_holder.template next_capacity<growth_factor_type>(n);
3030 Объявляет — T * const new_buf = boost::movelib::to_raw_pointer(this->m_holder.allocate(new_cap));
3031 Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
3032   Операция — ++this->num_alloc
3034 Вызывает this->priv_insert_forward_range_new_allocation(new_buf, new_cap, raw_pos, n, insert_range_proxy)
3035 Возвращает iterator(this->m_holder.start() + difference_type(n_pos))
```

<a id="sym-1633388"></a>

## boost::container::vector::priv_insert_forward_range_no_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3039 · function

```
BOOST_CONTAINER_NOINLINE iterator boost::container::vector::priv_insert_forward_range_no_capacity(T * const raw_pos,const size_type n,const InsertionProxy insert_range_proxy,version_2)
```

AST · строки 3039–3083

```
3043 Объявляет — const size_type n_pos = size_type(raw_pos - this->priv_raw_begin());
3047 Объявляет — size_type real_cap = this->m_holder.template next_capacity<growth_factor_type>(n);
3048 Объявляет — pointer reuse(this->m_holder.start());
3049 Объявляет — pointer const ret (this->m_holder.allocation_command (allocate_new | expand_fwd | expand_bwd, size_type(this->m_holder.m_size + n), real_cap, reuse));
3053 Если (reuse)
3055   Если (this->m_holder.start() == ret)
3056     Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
3057       Операция — ++this->num_expand_fwd
3059     Вызывает this->m_holder.capacity(real_cap)
3061     Вызывает this->priv_insert_forward_range_expand_forward (raw_pos, n, insert_range_proxy, dtl::bool_<dtl::is_single_value_proxy<InsertionProxy>::value>())
3065   Иначе
3066     Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
3067       Операция — ++this->num_expand_bwd
3069     Вызывает this->priv_insert_forward_range_expand_backwards (boost::movelib::to_raw_pointer(ret), real_cap, raw_pos, n, insert_range_proxy)
3074 Иначе
3075   Ветка препроцессора — #ifdef BOOST_CONTAINER_VECTOR_ALLOC_STATS
3076     Операция — ++this->num_alloc
3078   Вызывает this->priv_insert_forward_range_new_allocation ( boost::movelib::to_raw_pointer(ret), real_cap, raw_pos, n, insert_range_proxy)
3082 Возвращает iterator(this->m_holder.start() + (difference_type)(n_pos))
```

<a id="sym-1633389"></a>

## boost::container::vector::priv_insert_forward_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3086 · function

```
iterator boost::container::vector::priv_insert_forward_range(const pointer & pos,const size_type n,const InsertionProxy insert_range_proxy)
```

AST · строки 3086–3101

```
3089 Вызывает BOOST_ASSERT(this->m_holder.capacity() >= this->m_holder.m_size)
3090 Объявляет — T *const p = boost::movelib::to_raw_pointer(pos);
3092 Если (BOOST_LIKELY(n <= (this->m_holder.capacity() - this->m_holder.m_size)))
3094   Вызывает this->priv_insert_forward_range_expand_forward (p, n, insert_range_proxy, dtl::bool_<dtl::is_single_value_proxy<InsertionProxy>::value>())
3096   Возвращает iterator(pos)
3098 Иначе
3099   Возвращает this->priv_insert_forward_range_no_capacity(p, n, insert_range_proxy, alloc_version())
```

<a id="sym-1633390"></a>

## boost::container::vector::priv_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3104 · function

```
void boost::container::vector::priv_resize(const size_type new_size,const U & u,version_0)
```

AST · строки 3104–3120

```
3106 Объявляет — const size_type sz = this->m_holder.m_size;
3107 Если (new_size > this->capacity())
3109   Вызывает alloc_holder_t::on_capacity_overflow()
3111 Иначе
3111   Если (new_size < sz)
3113     Вызывает this->priv_destroy_last_n(sz - new_size)
3115   Иначе
3116     Объявляет — T* const old_finish = this->priv_raw_end();
3117     Вызывает this->priv_resize_proxy(u).uninitialized_copy_n_and_update(this->m_holder.alloc(), old_finish, new_size - sz)
3118     Вызывает this->m_holder.set_stored_size(new_size)
```

<a id="sym-1633391"></a>

## boost::container::vector::priv_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3123 · function

```
void boost::container::vector::priv_resize(const size_type new_size,const U & u,AllocVersion)
```

AST · строки 3123–3133

```
3125 Объявляет — const size_type sz = this->m_holder.m_size;
3126 Если (new_size < sz)
3128   Вызывает this->priv_destroy_last_n(size_type(sz - new_size))
3130 Иначе
3131   Вызывает this->priv_insert_forward_range(this->back_ptr(), size_type(new_size - sz), this->priv_resize_proxy(u))
```

<a id="sym-1633392"></a>

## boost::container::vector::priv_insert_ordered_at_shift_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3186 · function

```
size_type boost::container::vector::priv_insert_ordered_at_shift_range(size_type first_pos,size_type last_pos,size_type limit_pos,size_type shift_count)
```

AST · строки 3186–3221

```
3189 Вызывает BOOST_ASSERT(first_pos <= last_pos)
3190 Вызывает BOOST_ASSERT(last_pos <= limit_pos)
3192 Объявляет — T* const begin_ptr = this->priv_raw_begin();
3193 Объявляет — T* const first_ptr = begin_ptr + first_pos;
3194 Объявляет — T* const last_ptr = begin_ptr + last_pos;
3196 Объявляет — size_type hole_size = 0;
3198 Если ((last_pos + shift_count) <= limit_pos)
3200   Вызывает boost::container::move_backward(first_ptr, last_ptr, last_ptr + shift_count)
3203 Иначе
3203   Если ((first_pos + shift_count) >= limit_pos)
3205     Вызывает ::boost::container::uninitialized_move_alloc (this->m_holder.alloc(), first_ptr, last_ptr, first_ptr + shift_count)
3209     Записывает в hole_size значение static_cast<size_type>(first_pos + shift_count - limit_pos)
3212   Иначе
3214     Объявляет — T* const limit_ptr = begin_ptr + limit_pos;
3215     Объявляет — T* const boundary_ptr = limit_ptr - shift_count;
3216     Вызывает ::boost::container::uninitialized_move_alloc(this->m_holder.alloc(), boundary_ptr, last_ptr, limit_ptr)
3218     Вызывает boost::container::move_backward(first_ptr, boundary_ptr, limit_ptr)
3220 Возвращает hole_size
```

<a id="sym-1633393"></a>

## boost::container::vector::priv_raw_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3224 · function

```
T * boost::container::vector::priv_raw_begin() const
```

AST · строки 3224–3225

```
3225 Возвращает boost::movelib::to_raw_pointer(m_holder.start())
```

<a id="sym-1633394"></a>

## boost::container::vector::priv_raw_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3227 · function

```
T * boost::container::vector::priv_raw_end() const
```

AST · строки 3227–3228

```
3228 Возвращает this->priv_raw_begin() + this->m_holder.m_size
```

<a id="sym-1633395"></a>

## boost::container::vector::priv_insert_forward_range_expand_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3231 · function

```
void boost::container::vector::priv_insert_forward_range_expand_forward(T * const raw_pos,const size_type,InsertionProxy insert_range_proxy,dtl::true_type)
```

AST · строки 3231–3255

```
3234 Вызывает BOOST_ASSERT(this->room_enough())
3236 Объявляет — T* const old_finish = this->priv_raw_end();
3237 Объявляет — allocator_type & a = this->m_holder.alloc();
3239 Если (old_finish == raw_pos)
3240   Вызывает insert_range_proxy.uninitialized_copy_n_and_update(a, old_finish, 1)
3241   Операция — ++this->m_holder.m_size
3243 Иначе
3246   Объявляет — T * const before_old_finish = old_finish-1;
3248   Вызывает allocator_traits_type::construct(a, old_finish, ::boost::move(*before_old_finish))
3249   Операция — ++this->m_holder.m_size
3251   Вызывает boost::container::move_backward(raw_pos, before_old_finish, old_finish)
3253   Вызывает insert_range_proxy.copy_n_and_update(a, raw_pos, 1)
```

<a id="sym-1633396"></a>

## boost::container::vector::priv_insert_forward_range_expand_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3258 · function

```
void boost::container::vector::priv_insert_forward_range_expand_forward(T * const raw_pos,const size_type n,InsertionProxy insert_range_proxy,dtl::false_type)
```

AST · строки 3258–3265

```
3262 Вызывает boost::container::expand_forward_and_insert_alloc ( this->m_holder.alloc(), raw_pos, this->priv_raw_end(), n, insert_range_proxy)
3264 Вызывает this->m_holder.inc_stored_size(n)
```

<a id="sym-1633397"></a>

## boost::container::vector::priv_insert_forward_range_new_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3268 · function

```
void boost::container::vector::priv_insert_forward_range_new_allocation(T * const new_start,size_type new_cap,T * const pos,const size_type n,InsertionProxy insert_range_proxy)
```

AST с фрагментами · строки 3268–3290

```
3272 Объявляет — allocator_type &a = this->m_holder.alloc();
3273 Объявляет — T * const raw_old_buffer = this->priv_raw_begin();
3275 Объявляет — typename value_traits::ArrayDeallocator new_buffer_deallocator(new_start, a, new_cap);
3276 Вызывает boost::container::uninitialized_move_and_insert_alloc (a, raw_old_buffer, pos, this->priv_raw_end(), new_start, n, insert_range_proxy)
3278 Вызывает new_buffer_deallocator.release()
3281 Если (raw_old_buffer)
3282   Вызывает BOOST_IF_CONSTEXPR(!has_trivial_destructor_after_move<value_type>::value)
3283   Вызывает boost::container::destroy_alloc_n(a, raw_old_buffer, this->m_holder.m_size)
3284   Вызывает this->m_holder.deallocate(this->m_holder.start(), this->m_holder.capacity())
3287 Вызывает this->m_holder.start(new_start)
3288 Вызывает this->m_holder.inc_stored_size(n)
3289 Вызывает this->m_holder.capacity(new_cap)
```

<a id="sym-1633398"></a>

## boost::container::vector::priv_insert_forward_range_expand_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3293 · function

```
void boost::container::vector::priv_insert_forward_range_expand_backwards(T * const new_start,const size_type new_capacity,T * const pos,const size_type n,InsertionProxy insert_range_proxy)
```

AST · строки 3293–3310

```
3297 Объявляет — T* const old_start = this->priv_raw_begin();
3298 Объявляет — const size_type old_size = this->m_holder.m_size;
3299 Объявляет — allocator_type& a = this->m_holder.alloc();
3302 Вызывает this->m_holder.start(new_start)
3303 Вызывает this->m_holder.capacity(new_capacity)
3304 Записывает в this->m_holder.m_size значение 0
3306 Вызывает expand_backward_forward_and_insert_alloc(old_start, old_size, new_start, pos, n, insert_range_proxy, a)
3309 Записывает в this->m_holder.m_size значение stored_size_type(old_size + n)
```

<a id="sym-1633399"></a>

## boost::container::vector::priv_throw_if_out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3312 · function

```
void boost::container::vector::priv_throw_if_out_of_range(size_type n) const
```

AST · строки 3312–3318

```
3315 Если (n >= this->size())
3316   Вызывает throw_out_of_range("vector::at out of range")
```

<a id="sym-1633400"></a>

## boost::container::vector::priv_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3320 · function

```
bool boost::container::vector::priv_in_range(const_iterator pos) const
```

AST · строки 3320–3323

```
3322 Возвращает (this->begin() <= pos) && (pos < this->end())
```

<a id="sym-1633401"></a>

## boost::container::vector::priv_in_range_or_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3325 · function

```
bool boost::container::vector::priv_in_range_or_end(const_iterator pos) const
```

AST · строки 3325–3328

```
3327 Возвращает (this->begin() <= pos) && (pos <= this->end())
```

<a id="sym-1633402"></a>

## boost::container::vector::reset_alloc_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3336 · function

```
void boost::container::vector::reset_alloc_stats()
```

AST · строки 3336–3337

```
3337 Операция — num_expand_fwd = num_expand_bwd = num_alloc = 0, num_shrink = 0
```

<a id="sym-1633403"></a>

## boost::container::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3345 · prototype

```
boost::container::vector(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633404"></a>

## boost::container::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/vector.hpp, строка 3349 · prototype

```
boost::container::vector(InputIterator,InputIterator,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633405"></a>

## boost::hash_detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 71 · function

```
std::size_t boost::hash_detail::hash_integral_impl::fn(T v)
```

AST · строки 71–74

```
73 Возвращает static_cast<std::size_t>( v )
```

<a id="sym-1633406"></a>

## boost::hash_detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 79 · function

```
std::size_t boost::hash_detail::hash_integral_impl::fn(T v)
```

AST · строки 79–91

```
81 Операция — typedef typename make_unsigned<T>::type U;
83 Если ( v >= 0 )
85   Возвращает hash_integral_impl<U>::fn( static_cast<U>( v ) )
87 Иначе
89   Возвращает ~hash_integral_impl<U>::fn( static_cast<U>( ~static_cast<U>( v ) ) )
```

<a id="sym-1633407"></a>

## boost::hash_detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 96 · function

```
std::size_t boost::hash_detail::hash_integral_impl::fn(T v)
```

AST · строки 96–104

```
98 Объявляет — std::size_t seed = 0;
100 Записывает в seed значение static_cast<std::size_t>( v >> 32 ) + hash_detail::hash_mix( seed )
101 Записывает в seed значение static_cast<std::size_t>( v & 0xFFFFFFFF ) + hash_detail::hash_mix( seed )
103 Возвращает seed
```

<a id="sym-1633408"></a>

## boost::hash_detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 109 · function

```
std::size_t boost::hash_detail::hash_integral_impl::fn(T v)
```

AST · строки 109–119

```
111 Объявляет — std::size_t seed = 0;
113 Записывает в seed значение static_cast<std::size_t>( v >> 96 ) + hash_detail::hash_mix( seed )
114 Записывает в seed значение static_cast<std::size_t>( v >> 64 ) + hash_detail::hash_mix( seed )
115 Записывает в seed значение static_cast<std::size_t>( v >> 32 ) + hash_detail::hash_mix( seed )
116 Записывает в seed значение static_cast<std::size_t>( v ) + hash_detail::hash_mix( seed )
118 Возвращает seed
```

<a id="sym-1633409"></a>

## boost::hash_detail::hash_integral_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 124 · function

```
std::size_t boost::hash_detail::hash_integral_impl::fn(T v)
```

AST · строки 124–132

```
126 Объявляет — std::size_t seed = 0;
128 Записывает в seed значение static_cast<std::size_t>( v >> 64 ) + hash_detail::hash_mix( seed )
129 Записывает в seed значение static_cast<std::size_t>( v ) + hash_detail::hash_mix( seed )
131 Возвращает seed
```

<a id="sym-1633410"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_integral.hpp, строка 139 · function

```
std::enable_if<hash_detail::is_integral<T>::value,std::size_t>::type boost::hash_value(T v)
```

AST · строки 139–142

```
141 Возвращает hash_detail::hash_integral_impl<T>::fn( v )
```

<a id="sym-1633411"></a>

## boost::hash_detail::hash_mix_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_mix.hpp, строка 69 · function

```
std::uint64_t boost::hash_detail::hash_mix_impl::fn(std::uint64_t x)
```

AST · строки 69–80

```
71 Объявляет — std::uint64_t const m = 0xe9846af9b1a615d;
73 Обновляет x операцией ^= с x >> 32
74 Обновляет x операцией *= с m
75 Обновляет x операцией ^= с x >> 32
76 Обновляет x операцией *= с m
77 Обновляет x операцией ^= с x >> 28
79 Возвращает x
```

<a id="sym-1633412"></a>

## boost::hash_detail::hash_mix_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_mix.hpp, строка 90 · function

```
std::uint32_t boost::hash_detail::hash_mix_impl::fn(std::uint32_t x)
```

AST · строки 90–102

```
92 Объявляет — std::uint32_t const m1 = 0x21f0aaad;
93 Объявляет — std::uint32_t const m2 = 0x735a2d97;
95 Обновляет x операцией ^= с x >> 16
96 Обновляет x операцией *= с m1
97 Обновляет x операцией ^= с x >> 15
98 Обновляет x операцией *= с m2
99 Обновляет x операцией ^= с x >> 15
101 Возвращает x
```

<a id="sym-1633413"></a>

## boost::hash_detail::hash_mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_mix.hpp, строка 105 · function

```
std::size_t boost::hash_detail::hash_mix(std::size_t v)
```

AST · строки 105–108

```
107 Возвращает hash_mix_impl<sizeof(std::size_t) * CHAR_BIT>::fn( v )
```

<a id="sym-1633414"></a>

## boost::hash_detail::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 47 · function

```
std::enable_if<!is_char_type<typename std::iterator_traits<It>::value_type>::value,std::size_t>::type boost::hash_detail::hash_range(std::size_t seed,It first,It last)
```

AST · строки 47–55

```
49 Цикл — for( ; first != last; ++first )
51   Вызывает hash_combine<typename std::iterator_traits<It>::value_type>( seed, *first )
54 Возвращает seed
```

<a id="sym-1633415"></a>

## boost::hash_detail::read32le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 59 · function

```
std::uint32_t boost::hash_detail::read32le(It p)
```

AST · строки 59–71

```
64 Объявляет — std::uint32_t w = static_cast<std::uint32_t>( static_cast<unsigned char>( p[0] ) ) | static_cast<std::uint32_t>( static_cast<unsigned char>( p[1] ) ) << 8 | static_cast<std::uint32_t>( static_cast<unsigned char>( p[2] ) ) << 16 | static_cast<std::uint32_t>( static_cast<unsigned char>( p[3] ) ) << 24;
70 Возвращает w
```

<a id="sym-1633416"></a>

## boost::hash_detail::read32le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 75 · function

```
std::uint32_t boost::hash_detail::read32le(T * p)
```

AST · строки 75–81

```
77 Объявляет — std::uint32_t w;
79 Вызывает std::memcpy( &w, p, 4 )
80 Возвращает w
```

<a id="sym-1633417"></a>

## boost::hash_detail::mul32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 85 · function

```
std::uint64_t boost::hash_detail::mul32(std::uint32_t x,std::uint32_t y)
```

AST · строки 85–88

```
87 Возвращает static_cast<std::uint64_t>( x ) * y
```

<a id="sym-1633418"></a>

## boost::hash_detail::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 96 · function

```
boost::hash_detail::hash_range(std::size_t seed,It first,It last)
```

AST · строки 96–142

```
98 Объявляет — It p = first;
99 Объявляет — std::size_t n = static_cast<std::size_t>( last - first );
101 Объявляет — std::uint32_t const q = 0x9e3779b9U;
102 Объявляет — std::uint32_t const k = 0xe35e67b1U;
104 Объявляет — std::uint64_t h = mul32( static_cast<std::uint32_t>( seed ) + q, k );
105 Объявляет — std::uint32_t w = static_cast<std::uint32_t>( h & 0xFFFFFFFF );
107 Обновляет h операцией ^= с n
109 Цикл с условием — while( n >= 4 )
111   Объявляет — std::uint32_t v1 = read32le( p );
113   Обновляет w операцией += с q
114   Обновляет h операцией ^= с mul32( v1 + w, k )
116   Обновляет p операцией += с 4
117   Обновляет n операцией -= с 4
121 Объявляет — std::uint32_t v1 = 0;
123 Если ( n >= 1 )
125   Объявляет — std::size_t const x1 = ( n - 1 ) & 2;
126   Объявляет — std::size_t const x2 = n >> 1;
128   Записывает в v1 значение static_cast<std::uint32_t>( static_cast<unsigned char>( p[ static_cast<std::ptrdiff_t>( x1 ) ] ) ) << x1 * 8 | static_cast<std::uint32_t>( static_cast<unsigned char>( p[ static_cast<std::ptrdiff_t>( x2 ) ] ) ) << x2 * 8 | static_cast<std::uint32_t>( static_cast<unsigned char>( p[ 0 ] ) )
134 Обновляет w операцией += с q
135 Обновляет h операцией ^= с mul32( v1 + w, k )
138 Обновляет w операцией += с q
139 Обновляет h операцией ^= с mul32( static_cast<std::uint32_t>( h & 0xFFFFFFFF ) + w, static_cast<std::uint32_t>( h >> 32 ) + w + k )
141 Возвращает static_cast<std::uint32_t>( h & 0xFFFFFFFF ) ^ static_cast<std::uint32_t>( h >> 32 )
```

<a id="sym-1633419"></a>

## boost::hash_detail::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 150 · function

```
boost::hash_detail::hash_range(std::size_t seed,It first,It last)
```

AST · строки 150–215

```
152 Объявляет — std::size_t n = 0;
154 Объявляет — std::uint32_t const q = 0x9e3779b9U;
155 Объявляет — std::uint32_t const k = 0xe35e67b1U;
157 Объявляет — std::uint64_t h = mul32( static_cast<std::uint32_t>( seed ) + q, k );
158 Объявляет — std::uint32_t w = static_cast<std::uint32_t>( h & 0xFFFFFFFF );
160 Объявляет — std::uint32_t v1 = 0;
162 Цикл — for( ;; )
164   Записывает в v1 значение 0
166   Если ( first == last )
168     Выходит из ближайшего цикла или switch — break;
171   Обновляет v1 операцией |= с static_cast<std::uint32_t>( static_cast<unsigned char>( *first ) )
172   Операция — ++first
173   Операция — ++n
175   Если ( first == last )
177     Выходит из ближайшего цикла или switch — break;
180   Обновляет v1 операцией |= с static_cast<std::uint32_t>( static_cast<unsigned char>( *first ) ) << 8
181   Операция — ++first
182   Операция — ++n
184   Если ( first == last )
186     Выходит из ближайшего цикла или switch — break;
189   Обновляет v1 операцией |= с static_cast<std::uint32_t>( static_cast<unsigned char>( *first ) ) << 16
190   Операция — ++first
191   Операция — ++n
193   Если ( first == last )
195     Выходит из ближайшего цикла или switch — break;
198   Обновляет v1 операцией |= с static_cast<std::uint32_t>( static_cast<unsigned char>( *first ) ) << 24
199   Операция — ++first
200   Операция — ++n
202   Обновляет w операцией += с q
203   Обновляет h операцией ^= с mul32( v1 + w, k )
206 Обновляет h операцией ^= с n
208 Обновляет w операцией += с q
209 Обновляет h операцией ^= с mul32( v1 + w, k )
211 Обновляет w операцией += с q
212 Обновляет h операцией ^= с mul32( static_cast<std::uint32_t>( h & 0xFFFFFFFF ) + w, static_cast<std::uint32_t>( h >> 32 ) + w + k )
214 Возвращает static_cast<std::uint32_t>( h & 0xFFFFFFFF ) ^ static_cast<std::uint32_t>( h >> 32 )
```

<a id="sym-1633420"></a>

## boost::hash_detail::read64le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 219 · function

```
std::uint64_t boost::hash_detail::read64le(It p)
```

AST · строки 219–232

```
221 Объявляет — std::uint64_t w = static_cast<std::uint64_t>( static_cast<unsigned char>( p[0] ) ) | static_cast<std::uint64_t>( static_cast<unsigned char>( p[1] ) ) << 8 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[2] ) ) << 16 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[3] ) ) << 24 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[4] ) ) << 32 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[5] ) ) << 40 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[6] ) ) << 48 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[7] ) ) << 56;
231 Возвращает w
```

<a id="sym-1633421"></a>

## boost::hash_detail::read64le

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 236 · function

```
std::uint64_t boost::hash_detail::read64le(T * p)
```

AST · строки 236–242

```
238 Объявляет — std::uint64_t w;
240 Вызывает std::memcpy( &w, p, 8 )
241 Возвращает w
```

<a id="sym-1633422"></a>

## boost::hash_detail::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 252 · function

```
boost::hash_detail::hash_range(std::size_t seed,It first,It last)
```

AST · строки 252–297

```
254 Объявляет — It p = first;
255 Объявляет — std::size_t n = static_cast<std::size_t>( last - first );
257 Объявляет — std::uint64_t const q = 0x9e3779b97f4a7c15;
258 Объявляет — std::uint64_t const k = 0xdf442d22ce4859b9;
260 Объявляет — std::uint64_t w = mulx( seed + q, k );
261 Объявляет — std::uint64_t h = w ^ n;
263 Цикл с условием — while( n >= 8 )
265   Объявляет — std::uint64_t v1 = read64le( p );
267   Обновляет w операцией += с q
268   Обновляет h операцией ^= с mulx( v1 + w, k )
270   Обновляет p операцией += с 8
271   Обновляет n операцией -= с 8
275 Объявляет — std::uint64_t v1 = 0;
277 Если ( n >= 4 )
279   Записывает в v1 значение static_cast<std::uint64_t>( read32le( p + static_cast<std::ptrdiff_t>( n - 4 ) ) ) << ( n - 4 ) * 8 | read32le( p )
281 Иначе
281   Если ( n >= 1 )
283     Объявляет — std::size_t const x1 = ( n - 1 ) & 2;
284     Объявляет — std::size_t const x2 = n >> 1;
286     Записывает в v1 значение static_cast<std::uint64_t>( static_cast<unsigned char>( p[ static_cast<std::ptrdiff_t>( x1 ) ] ) ) << x1 * 8 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[ static_cast<std::ptrdiff_t>( x2 ) ] ) ) << x2 * 8 | static_cast<std::uint64_t>( static_cast<unsigned char>( p[ 0 ] ) )
292 Обновляет w операцией += с q
293 Обновляет h операцией ^= с mulx( v1 + w, k )
296 Возвращает mulx( h + w, k )
```

<a id="sym-1633423"></a>

## boost::hash_detail::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_range.hpp, строка 305 · function

```
boost::hash_detail::hash_range(std::size_t seed,It first,It last)
```

AST · строки 305–403

```
307 Объявляет — std::size_t n = 0;
309 Объявляет — std::uint64_t const q = 0x9e3779b97f4a7c15;
310 Объявляет — std::uint64_t const k = 0xdf442d22ce4859b9;
312 Объявляет — std::uint64_t w = mulx( seed + q, k );
313 Объявляет — std::uint64_t h = w;
315 Объявляет — std::uint64_t v1 = 0;
317 Цикл — for( ;; )
319   Записывает в v1 значение 0
321   Если ( first == last )
323     Выходит из ближайшего цикла или switch — break;
326   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) )
327   Операция — ++first
328   Операция — ++n
330   Если ( first == last )
332     Выходит из ближайшего цикла или switch — break;
335   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 8
336   Операция — ++first
337   Операция — ++n
339   Если ( first == last )
341     Выходит из ближайшего цикла или switch — break;
344   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 16
345   Операция — ++first
346   Операция — ++n
348   Если ( first == last )
350     Выходит из ближайшего цикла или switch — break;
353   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 24
354   Операция — ++first
355   Операция — ++n
357   Если ( first == last )
359     Выходит из ближайшего цикла или switch — break;
362   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 32
363   Операция — ++first
364   Операция — ++n
366   Если ( first == last )
368     Выходит из ближайшего цикла или switch — break;
371   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 40
372   Операция — ++first
373   Операция — ++n
375   Если ( first == last )
377     Выходит из ближайшего цикла или switch — break;
380   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 48
381   Операция — ++first
382   Операция — ++n
384   Если ( first == last )
386     Выходит из ближайшего цикла или switch — break;
389   Обновляет v1 операцией |= с static_cast<std::uint64_t>( static_cast<unsigned char>( *first ) ) << 56
390   Операция — ++first
391   Операция — ++n
393   Обновляет w операцией += с q
394   Обновляет h операцией ^= с mulx( v1 + w, k )
397 Обновляет h операцией ^= с n
399 Обновляет w операцией += с q
400 Обновляет h операцией ^= с mulx( v1 + w, k )
402 Возвращает mulx( h + w, k )
```

<a id="sym-1633424"></a>

## boost::hash_detail::hash_combine_tuple_like

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_tuple_like.hpp, строка 23 · function

```
std::enable_if<(I==std::tuple_size<T>::value),void>::type boost::hash_detail::hash_combine_tuple_like(std::size_t &,T const &)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1633425"></a>

## boost::hash_detail::hash_combine_tuple_like

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_tuple_like.hpp, строка 30 · function

```
std::enable_if<(I<std::tuple_size<T>::value),void>::type boost::hash_detail::hash_combine_tuple_like(std::size_t & seed,T const & v)
```

AST · строки 30–36

```
32 Объявляет — using std::get;
33 Вызывает boost::hash_combine( seed, get<I>( v ) )
35 Вызывает boost::hash_detail::hash_combine_tuple_like<I + 1>( seed, v )
```

<a id="sym-1633426"></a>

## boost::hash_detail::hash_tuple_like

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_tuple_like.hpp, строка 39 · function

```
std::size_t boost::hash_detail::hash_tuple_like(T const & v)
```

AST · строки 39–46

```
41 Объявляет — std::size_t seed = 0;
43 Вызывает boost::hash_detail::hash_combine_tuple_like<0>( seed, v )
45 Возвращает seed
```

<a id="sym-1633427"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/hash_tuple_like.hpp, строка 55 · function

```
std::enable_if<container_hash::is_tuple_like<T>::value &&!container_hash::is_range<T>::value,std::size_t>::type boost::hash_value(T const & v)
```

Возвращает результат boost::hash_detail::hash_tuple_like с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает boost::hash_detail::hash_tuple_like( v )
```

<a id="sym-1633428"></a>

## boost::hash_detail::mulx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/detail/mulx.hpp, строка 20 · function

```
std::uint64_t boost::hash_detail::mulx(std::uint64_t x,std::uint64_t y)
```

AST · строки 20–25

```
22 Объявляет — std::uint64_t r2;
23 Объявляет — std::uint64_t r = _umul128( x, y, &r2 );
24 Возвращает r ^ r2
```

<a id="sym-1633429"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 77 · function

```
std::enable_if<std::is_enum<T>::value,std::size_t>::type boost::hash_value(T v)
```

AST · строки 77–94

```
93 Возвращает static_cast<std::size_t>( v )
```

<a id="sym-1633430"></a>

## boost::hash_detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 108 · function

```
std::size_t boost::hash_detail::hash_float_impl::fn(T v)
```

AST · строки 108–114

```
110 Объявляет — std::uint32_t w;
111 Вызывает std::memcpy( &w, &v, sizeof( v ) )
113 Возвращает w
```

<a id="sym-1633431"></a>

## boost::hash_detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 120 · function

```
std::size_t boost::hash_detail::hash_float_impl::fn(T v)
```

AST · строки 120–126

```
122 Объявляет — std::uint64_t w;
123 Вызывает std::memcpy( &w, &v, sizeof( v ) )
125 Возвращает hash_value( w )
```

<a id="sym-1633432"></a>

## boost::hash_detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 132 · function

```
std::size_t boost::hash_detail::hash_float_impl::fn(T v)
```

AST · строки 132–143

```
134 Объявляет — std::uint64_t w[ 2 ] = {};
135 Вызывает std::memcpy( &w, &v, 80 / CHAR_BIT )
137 Объявляет — std::size_t seed = 0;
139 Записывает в seed значение hash_value( w[0] ) + hash_detail::hash_mix( seed )
140 Записывает в seed значение hash_value( w[1] ) + hash_detail::hash_mix( seed )
142 Возвращает seed
```

<a id="sym-1633433"></a>

## boost::hash_detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 149 · function

```
std::size_t boost::hash_detail::hash_float_impl::fn(T v)
```

AST · строки 149–160

```
151 Объявляет — std::uint64_t w[ 2 ] = {};
152 Вызывает std::memcpy( &w, &v, 80 / CHAR_BIT )
154 Объявляет — std::size_t seed = 0;
156 Записывает в seed значение hash_value( w[0] ) + hash_detail::hash_mix( seed )
157 Записывает в seed значение hash_value( w[1] ) + hash_detail::hash_mix( seed )
159 Возвращает seed
```

<a id="sym-1633434"></a>

## boost::hash_detail::hash_float_impl::fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 166 · function

```
std::size_t boost::hash_detail::hash_float_impl::fn(T v)
```

AST · строки 166–185

```
168 Объявляет — std::uint64_t w[ 2 ];
169 Вызывает std::memcpy( &w, &v, sizeof( v ) )
171 Объявляет — std::size_t seed = 0;
173 Ветка препроцессора — #if defined(__FLOAT_WORD_ORDER__) && defined(__ORDER_BIG_ENDIAN__) && __FLOAT_WORD_ORDER__ == __ORDER_BIG_ENDIAN__
175   Записывает в seed значение hash_value( w[1] ) + hash_detail::hash_mix( seed )
176   Записывает в seed значение hash_value( w[0] ) + hash_detail::hash_mix( seed )
178   Ветка препроцессора — #else
180     Записывает в seed значение hash_value( w[0] ) + hash_detail::hash_mix( seed )
181     Записывает в seed значение hash_value( w[1] ) + hash_detail::hash_mix( seed )
184 Возвращает seed
```

<a id="sym-1633435"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 192 · function

```
std::enable_if<std::is_floating_point<T>::value,std::size_t>::type boost::hash_value(T v)
```

AST · строки 192–195

```
194 Возвращает boost::hash_detail::hash_float_impl<T>::fn( v + 0 )
```

<a id="sym-1633436"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 200 · function

```
std::size_t boost::hash_value(T * const & v)
```

AST · строки 200–204

```
202 Объявляет — std::uintptr_t x = reinterpret_cast<std::uintptr_t>( v );
203 Возвращает boost::hash_value( x + (x >> 3) )
```

<a id="sym-1633437"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 209 · function

```
std::size_t boost::hash_value(T const (& x)[N])
```

Возвращает результат boost::hash_range с аргументами  x, x + N . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает boost::hash_range( x, x + N )
```

<a id="sym-1633438"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 215 · function

```
std::size_t boost::hash_value(T (& x)[N])
```

Возвращает результат boost::hash_range с аргументами  x, x + N . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает boost::hash_range( x, x + N )
```

<a id="sym-1633439"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 223 · function

```
std::size_t boost::hash_value(std::complex<T> const & v)
```

AST · строки 223–229

```
225 Объявляет — std::size_t re = boost::hash<T>()( v.real() );
226 Объявляет — std::size_t im = boost::hash<T>()( v.imag() );
228 Возвращает re + hash_detail::hash_mix( im )
```

<a id="sym-1633440"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 234 · function

```
std::size_t boost::hash_value(std::pair<A,B> const & v)
```

AST · строки 234–242

```
236 Объявляет — std::size_t seed = 0;
238 Вызывает boost::hash_combine( seed, v.first )
239 Вызывает boost::hash_combine( seed, v.second )
241 Возвращает seed
```

<a id="sym-1633441"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 248 · function

```
boost::hash_value(T const & v)
```

AST · строки 248–251

```
250 Возвращает boost::hash_range( v.begin(), v.end() )
```

<a id="sym-1633442"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 257 · function

```
std::enable_if<container_hash::is_contiguous_range<T>::value,std::size_t>::type boost::hash_value(T const & v)
```

AST · строки 257–260

```
259 Возвращает boost::hash_range( v.data(), v.data() + v.size() )
```

<a id="sym-1633443"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 266 · function

```
std::enable_if<container_hash::is_unordered_range<T>::value,std::size_t>::type boost::hash_value(T const & v)
```

AST · строки 266–269

```
268 Возвращает boost::hash_unordered_range( v.begin(), v.end() )
```

<a id="sym-1633444"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 279 · function

```
boost::hash_value(L<T...> const & v)
```

AST · строки 279–282

```
281 Возвращает boost::hash_range( v.begin(), v.end() )
```

<a id="sym-1633445"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 288 · function

```
std::enable_if<container_hash::is_contiguous_range<L<T...>>::value,std::size_t>::type boost::hash_value(L<T...> const & v)
```

AST · строки 288–291

```
290 Возвращает boost::hash_range( v.data(), v.data() + v.size() )
```

<a id="sym-1633446"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 295 · function

```
std::enable_if<container_hash::is_contiguous_range<L<T,N>>::value,std::size_t>::type boost::hash_value(L<T,N> const & v)
```

AST · строки 295–298

```
297 Возвращает boost::hash_range( v.data(), v.data() + v.size() )
```

<a id="sym-1633447"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 304 · function

```
std::enable_if<container_hash::is_unordered_range<L<T...>>::value,std::size_t>::type boost::hash_value(L<T...> const & v)
```

AST · строки 304–307

```
306 Возвращает boost::hash_unordered_range( v.begin(), v.end() )
```

<a id="sym-1633448"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 322 · function

```
std::enable_if<container_hash::is_described_class<T>::value,std::size_t>::type boost::hash_value(T const & v)
```

AST · строки 322–346

```
324 Операция — static_assert( !std::is_union<T>::value, "described unions are not supported" );
326 Объявляет — std::size_t r = 0;
328 Операция — using Bd = describe::describe_bases<T, describe::mod_any_access>;
330 Вызывает mp11::mp_for_each<Bd>([&](auto D){ using B = typename decltype(D)::type; boost::hash_combine( r, (B const&)v ); })
337 Операция — using Md = describe::describe_members<T, describe::mod_any_access>;
339 Вызывает mp11::mp_for_each<Md>([&](auto D){ boost::hash_combine( r, v.*D.pointer ); })
345 Возвращает r
```

<a id="sym-1633449"></a>

## boost::hash_value::__anon70cfd5d90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 330 · function

```
boost::hash_value::__anon70cfd5d90102(auto D)
```

Лямбда AST · строки 330–335

```
330 Захват лямбды — [&]
332 Операция — using B = typename decltype(D)::type;
333 Вызывает boost::hash_combine( r, (B const&)v )
```

<a id="sym-1633450"></a>

## boost::hash_value::__anon70cfd5d90202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 339 · function

```
boost::hash_value::__anon70cfd5d90202(auto D)
```

Лямбда AST · строки 339–343

```
339 Захват лямбды — [&]
341 Вызывает boost::hash_combine( r, v.*D.pointer )
```

<a id="sym-1633451"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 359 · function

```
std::size_t boost::hash_value(std::shared_ptr<T> const & x)
```

AST · строки 359–362

```
361 Возвращает boost::hash_value( x.get() )
```

<a id="sym-1633452"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 365 · function

```
std::size_t boost::hash_value(std::unique_ptr<T,Deleter> const & x)
```

AST · строки 365–368

```
367 Возвращает boost::hash_value( x.get() )
```

<a id="sym-1633453"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 376 · function

```
std::size_t boost::hash_value(std::type_index const & v)
```

Возвращает результат v.hash_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает v.hash_code()
```

<a id="sym-1633454"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 387 · function

```
std::size_t boost::hash_value(std::error_code const & v)
```

AST · строки 387–395

```
389 Объявляет — std::size_t seed = 0;
391 Вызывает boost::hash_combine( seed, v.value() )
392 Вызывает boost::hash_combine( seed, &v.category() )
394 Возвращает seed
```

<a id="sym-1633455"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 397 · function

```
std::size_t boost::hash_value(std::error_condition const & v)
```

AST · строки 397–405

```
399 Объявляет — std::size_t seed = 0;
401 Вызывает boost::hash_combine( seed, v.value() )
402 Вызывает boost::hash_combine( seed, &v.category() )
404 Возвращает seed
```

<a id="sym-1633456"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 415 · function

```
std::enable_if<std::is_same<T,std::nullptr_t>::value,std::size_t>::type boost::hash_value(T const &)
```

AST · строки 415–418

```
417 Возвращает boost::hash_value( static_cast<void*>( nullptr ) )
```

<a id="sym-1633457"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 427 · function

```
std::size_t boost::hash_value(std::optional<T> const & v)
```

AST · строки 427–438

```
429 Если ( !v )
432   Возвращает 0x12345678
434 Иначе
436   Возвращает boost::hash<T>()(*v)
```

<a id="sym-1633458"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 446 · function

```
std::size_t boost::hash_value(std::monostate)
```

AST · строки 446–449

```
448 Возвращает 0x87654321
```

<a id="sym-1633459"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 452 · function

```
std::size_t boost::hash_value(std::variant<Types...> const & v)
```

AST · строки 452–460

```
454 Объявляет — std::size_t seed = 0;
456 Вызывает hash_combine( seed, v.index() )
457 Вызывает std::visit( [&seed](auto&& x) { hash_combine(seed, x); }, v )
459 Возвращает seed
```

<a id="sym-1633460"></a>

## boost::hash_value::__anon70cfd5d90302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 457 · function

```
boost::hash_value::__anon70cfd5d90302(auto&& x)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [&seed]
457 Вызывает hash_combine(seed, x)
```

<a id="sym-1633461"></a>

## boost::hash_combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 469 · function

```
void boost::hash_combine(std::size_t & seed,T const & v)
```

AST · строки 469–472

```
471 Записывает в seed значение boost::hash_detail::hash_mix( seed + 0x9e3779b9 + boost::hash<T>()( v ) )
```

<a id="sym-1633462"></a>

## boost::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 479 · function

```
void boost::hash_range(std::size_t & seed,It first,It last)
```

AST · строки 479–482

```
481 Записывает в seed значение hash_detail::hash_range( seed, first, last )
```

<a id="sym-1633463"></a>

## boost::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 485 · function

```
std::size_t boost::hash_range(It first,It last)
```

AST · строки 485–492

```
487 Объявляет — std::size_t seed = 0;
489 Вызывает hash_range( seed, first, last )
491 Возвращает seed
```

<a id="sym-1633464"></a>

## boost::hash_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 499 · function

```
void boost::hash_unordered_range(std::size_t & seed,It first,It last)
```

AST · строки 499–514

```
501 Объявляет — std::size_t r = 0;
502 Объявляет — std::size_t const s2( seed );
504 Цикл — for( ; first != last; ++first )
506   Объявляет — std::size_t s3( s2 );
508   Вызывает hash_combine<typename std::iterator_traits<It>::value_type>( s3, *first )
510   Обновляет r операцией += с s3
513 Обновляет seed операцией += с r
```

<a id="sym-1633465"></a>

## boost::hash_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 517 · function

```
std::size_t boost::hash_unordered_range(It first,It last)
```

AST · строки 517–524

```
519 Объявляет — std::size_t seed = 0;
521 Вызывает hash_unordered_range( seed, first, last )
523 Возвращает seed
```

<a id="sym-1633466"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 535 · function

```
std::size_t boost::hash::operator ()(T const & val) const
```

Возвращает результат hash_value с аргументами  val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает hash_value( val )
```

<a id="sym-1633467"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash.hpp, строка 552 · function

```
std::size_t boost::hash::operator ()(std::basic_string<E,T,A> const & val) const
```

Возвращает результат boost::hash_value с аргументами  val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает boost::hash_value( val )
```

<a id="sym-1633468"></a>

## boost::hash_combine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash_fwd.hpp, строка 27 · prototype

```
void boost::hash_combine(std::size_t & seed,T const & v)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633461)

<a id="sym-1633469"></a>

## boost::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash_fwd.hpp, строка 29 · prototype

```
void boost::hash_range(std::size_t &,It,It)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633462)

<a id="sym-1633470"></a>

## boost::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash_fwd.hpp, строка 30 · prototype

```
std::size_t boost::hash_range(It,It)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633463)

<a id="sym-1633471"></a>

## boost::hash_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash_fwd.hpp, строка 32 · prototype

```
void boost::hash_unordered_range(std::size_t &,It,It)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633464)

<a id="sym-1633472"></a>

## boost::hash_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/hash_fwd.hpp, строка 33 · prototype

```
std::size_t boost::hash_unordered_range(It,It)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633465)

<a id="sym-1633473"></a>

## boost::hash_detail::is_contiguous_range_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_contiguous_range.hpp, строка 24 · prototype

```
boost::hash_detail::is_contiguous_range_check(It first,It last,T const *,T const *,S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633474"></a>

## boost::hash_detail::is_contiguous_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_contiguous_range.hpp, строка 26 · prototype

```
decltype(is_contiguous_range_check (std::declval<T const &> ().begin (),std::declval<T const &> ().end (),std::declval<T const &> ().data (),std::declval<T const &> ().data ()+std::declval<T const &> ().size (),std::declval<T const &> ().size ())) boost::hash_detail::is_contiguous_range_(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633475"></a>

## boost::hash_detail::is_contiguous_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_contiguous_range.hpp, строка 27 · prototype

```
std::false_type boost::hash_detail::is_contiguous_range_(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633476"></a>

## boost::hash_detail::is_range_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_range.hpp, строка 23 · prototype

```
boost::hash_detail::is_range_check(It first,It last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633477"></a>

## boost::hash_detail::is_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_range.hpp, строка 25 · prototype

```
decltype(is_range_check<T> (std::declval<T const &> ().begin (),std::declval<T const &> ().end ())) boost::hash_detail::is_range_(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633478"></a>

## boost::hash_detail::is_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container_hash/is_range.hpp, строка 26 · prototype

```
std::false_type boost::hash_detail::is_range_(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633479"></a>

## boost::context::detail::context_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 68 · function

```
transfer_t boost::context::detail::context_unwind(transfer_t t)
```

AST · строки 68–71

```
69 Выбрасывает исключение — throw forced_unwind( t.fctx);
70 Возвращает { nullptr, nullptr }
```

<a id="sym-1633480"></a>

## boost::context::detail::context_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 74 · function

```
transfer_t boost::context::detail::context_exit(transfer_t t)
```

AST · строки 74–85

```
75 Объявляет — Rec * rec = static_cast< Rec * >( t.data);
76 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
78   Объявляет — std::size_t ss_size = *((unsigned long*)(reinterpret_cast< uintptr_t >( rec)- 16));
79   Объявляет — long unsigned int ss_base = *((unsigned long*)(reinterpret_cast< uintptr_t >( rec)- 8));
80   Вызывает munmap((void *)ss_base, ss_size)
83 Вызывает rec->deallocate()
84 Возвращает { nullptr, nullptr }
```

<a id="sym-1633481"></a>

## boost::context::detail::context_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 88 · function

```
void boost::context::detail::context_entry(transfer_t t)
```

AST · строки 88–105

```
90 Объявляет — Rec * rec = static_cast< Rec * >( t.data);
91 Вызывает BOOST_ASSERT( nullptr != t.fctx)
92 Вызывает BOOST_ASSERT( nullptr != rec)
93 Защищённый блок — try
95   Записывает в t значение jump_fcontext( t.fctx, nullptr)
97   Записывает в t.fctx значение rec->run( t.fctx)
98   Обработчик исключения — catch ( forced_unwind const& ex)
99     Записывает в t значение { ex.fctx, nullptr }
101 Вызывает BOOST_ASSERT( nullptr != t.fctx)
103 Вызывает ontop_fcontext( t.fctx, rec, context_exit< Rec >)
104 Вызывает BOOST_ASSERT_MSG( false, "context already terminated")
```

<a id="sym-1633482"></a>

## boost::context::detail::context_ontop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 108 · function

```
transfer_t boost::context::detail::context_ontop(transfer_t t)
```

AST · строки 108–121

```
109 Объявляет — auto p = static_cast< std::tuple< Fn > * >( t.data);
110 Вызывает BOOST_ASSERT( nullptr != p)
111 Объявляет — typename std::decay< Fn >::type fn = std::get< 0 >( * p);
112 Записывает в t.data значение nullptr
113 Объявляет — Ctx c{ t.fctx };
115 Записывает в c значение fn( std::move( c) )
116 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
117   Возвращает { exchange( c.fctx_, nullptr), nullptr }
118   Ветка препроцессора — #else
119     Возвращает { std::exchange( c.fctx_, nullptr), nullptr }
```

<a id="sym-1633483"></a>

## boost::context::detail::record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 130 · function

```
void boost::context::detail::record::destroy(record * p)
```

AST · строки 130–137

```
131 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
132 Объявляет — stack_context sctx = p->sctx_;
134 Вызывает p->~record()
136 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633484"></a>

## boost::context::detail::record::record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 140 · function

```
boost::context::detail::record::record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 140–145

```
141 Инициализирует — : sctx_( sctx), salloc_( std::forward< StackAlloc >( salloc)), fn_( std::forward< Fn >( fn) )
144 Пустое тело функции.
```

<a id="sym-1633485"></a>

## boost::context::detail::record::record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 147 · prototype

```
boost::context::detail::record::record(record const &)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633486"></a>

## boost::context::detail::record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 148 · prototype

```
record & boost::context::detail::record::operator =(record const &)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633487"></a>

## boost::context::detail::record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 150 · function

```
void boost::context::detail::record::deallocate()
```

Передаёт управление destroy с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 150–152

```
151 Вызывает destroy( this)
```

<a id="sym-1633488"></a>

## boost::context::detail::record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 154 · function

```
fcontext_t boost::context::detail::record::run(fcontext_t fctx)
```

AST · строки 154–167

```
155 Объявляет — Ctx c{ fctx };
157 Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
158   Записывает в c значение boost::context::detail::invoke( fn_, std::move( c) )
159   Ветка препроцессора — #else
160     Записывает в c значение std::invoke( fn_, std::move( c) )
162 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
163   Возвращает exchange( c.fctx_, nullptr)
164   Ветка препроцессора — #else
165     Возвращает std::exchange( c.fctx_, nullptr)
```

<a id="sym-1633489"></a>

## boost::context::detail::create_context1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 171 · function

```
fcontext_t boost::context::detail::create_context1(StackAlloc && salloc,Fn && fn)
```

AST · строки 171–211

```
172 Объявляет — auto sctx = salloc.allocate();
174 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( Record) ) ) & ~static_cast< uintptr_t >( 0xff) );
178 Объявляет — Record * record = new ( storage) Record{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
182 Объявляет — void * stack_top = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( storage) - static_cast< uintptr_t >( 64) );
184 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sctx.size) );
187 Объявляет — const std::size_t size = reinterpret_cast< uintptr_t >( stack_top) - reinterpret_cast< uintptr_t >( stack_bottom);
189 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
190   Объявляет — std::size_t ss_size = size >> 5;
192   Записывает в ss_size значение (ss_size + 7) & ~7
194   Записывает в ss_size значение (ss_size > 4096) ? size : 4096
196   Объявляет — void *ss_base = (void *)syscall(__NR_map_shadow_stack, 0, ss_size, SHADOW_STACK_SET_TOKEN);
197   Вызывает BOOST_ASSERT(ss_base != -1)
198   Объявляет — unsigned long ss_sp = (unsigned long)ss_base + ss_size;
202   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( stack_top)- 8)) значение ss_sp
204   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 8)) значение (unsigned long) ss_base
205   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 16)) значение ss_size
207 Объявляет — const fcontext_t fctx = make_fcontext( stack_top, size, & context_entry< Record >);
208 Вызывает BOOST_ASSERT( nullptr != fctx)
210 Возвращает jump_fcontext( fctx, record).fctx
```

<a id="sym-1633490"></a>

## boost::context::detail::create_context2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 214 · function

```
fcontext_t boost::context::detail::create_context2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 214–252

```
216 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( Record) ) ) & ~ static_cast< uintptr_t >( 0xff) );
220 Объявляет — Record * record = new ( storage) Record{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
223 Объявляет — void * stack_top = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( storage) - static_cast< uintptr_t >( 64) );
225 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( palloc.sctx.sp) - static_cast< uintptr_t >( palloc.sctx.size) );
228 Объявляет — const std::size_t size = reinterpret_cast< uintptr_t >( stack_top) - reinterpret_cast< uintptr_t >( stack_bottom);
230 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
231   Объявляет — std::size_t ss_size = size >> 5;
233   Записывает в ss_size значение (ss_size + 7) & ~7
235   Записывает в ss_size значение (ss_size > 4096) ? size : 4096
237   Объявляет — void *ss_base = (void *)syscall(__NR_map_shadow_stack, 0, ss_size, SHADOW_STACK_SET_TOKEN);
238   Вызывает BOOST_ASSERT(ss_base != -1)
239   Объявляет — unsigned long ss_sp = (unsigned long)ss_base + ss_size;
243   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( stack_top)- 8)) значение ss_sp
245   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 8)) значение (unsigned long) ss_base
246   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 16)) значение ss_size
248 Объявляет — const fcontext_t fctx = make_fcontext( stack_top, size, & context_entry< Record >);
249 Вызывает BOOST_ASSERT( nullptr != fctx)
251 Возвращает jump_fcontext( fctx, record).fctx
```

<a id="sym-1633491"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 275 · function

```
boost::context::continuation::continuation(detail::fcontext_t fctx)
```

AST · строки 275–277

```
275 Инициализирует — : fctx_{ fctx }
276 Пустое тело функции.
```

<a id="sym-1633492"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 280 · prototype

```
boost::context::continuation::continuation()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633493"></a>

## boost::context::continuation::~continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 282 · function

```
boost::context::continuation::~continuation()
```

AST с фрагментами · строки 282–293

```
283 Если ( BOOST_UNLIKELY( nullptr != fctx_) )
284   Фрагмент с неоднозначным синтаксисом — detail::ontop_fcontext(
285   Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
286     Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif nullptr, detail::context_unwind
```

<a id="sym-1633494"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 295 · function

```
boost::context::continuation::continuation(continuation && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 295–297

```
296 Вызывает swap( other)
```

<a id="sym-1633495"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 299 · function

```
continuation & boost::context::continuation::operator =(continuation && other)
```

Границы Ctags · строки 299–305

```
300 Если ( BOOST_LIKELY( this != & other) )
301   Объявляет — continuation tmp = std::move( other);
302   Вызывает swap( tmp)
304 Возвращает * this
```

<a id="sym-1633496"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 307 · prototype

```
boost::context::continuation::continuation(continuation const & other)
```

Явное объявление · строки 307–307

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633497"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 308 · prototype

```
continuation & boost::context::continuation::operator =(continuation const & other)
```

Явное объявление · строки 308–308

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633498"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 310 · function

```
continuation boost::context::continuation::resume()
```

AST · строки 310–312

```
311 Возвращает std::move( * this).resume()
```

<a id="sym-1633499"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 314 · function

```
continuation boost::context::continuation::resume()
```

AST с фрагментами · строки 314–323

```
315 Вызывает BOOST_ASSERT( nullptr != fctx_)
316 Фрагмент с неоднозначным синтаксисом — return { detail::jump_fcontext(
317 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
318   Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif nullptr
```

<a id="sym-1633500"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 326 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST · строки 326–328

```
327 Возвращает std::move( * this).resume_with( std::forward< Fn >( fn) )
```

<a id="sym-1633501"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 331 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST с фрагментами · строки 331–342

```
332 Вызывает BOOST_ASSERT( nullptr != fctx_)
333 Объявляет — auto p = std::make_tuple( std::forward< Fn >( fn) );
334 Фрагмент с неоднозначным синтаксисом — return { detail::ontop_fcontext(
335 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
336   Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif & p, detail::context_ontop< continuation, Fn >
```

<a id="sym-1633502"></a>

## boost::context::continuation::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 344 · function

```
boost::context::continuation::operator bool() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда fctx_.

Границы Ctags · строки 344–346

```
345 Возвращает nullptr != fctx_
```

<a id="sym-1633503"></a>

## boost::context::continuation::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 348 · function

```
bool boost::context::continuation::operator !() const
```

Результат определяет оператор == для левого операнда nullptr и правого операнда fctx_.

AST · строки 348–350

```
349 Возвращает nullptr == fctx_
```

<a id="sym-1633504"></a>

## boost::context::continuation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 352 · function

```
bool boost::context::continuation::operator <(continuation const & other) const
```

Результат определяет оператор < для левого операнда fctx_ и правого операнда other.fctx_.

AST · строки 352–354

```
353 Возвращает fctx_ < other.fctx_
```

<a id="sym-1633505"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 358 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,continuation const & other)
```

AST · строки 358–364

```
359 Если ( nullptr != other.fctx_)
360   Возвращает os << other.fctx_
361 Иначе
362   Возвращает os << "{not-a-context}"
```

<a id="sym-1633506"></a>

## boost::context::continuation::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 366 · function

```
void boost::context::continuation::swap(continuation & other)
```

Передаёт управление std::swap с аргументами  fctx_, other.fctx_. Сам вызов записан как отдельная инструкция.

AST · строки 366–368

```
367 Вызывает std::swap( fctx_, other.fctx_)
```

<a id="sym-1633507"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 376 · function

```
continuation boost::context::callcc(Fn && fn)
```

AST · строки 376–380

```
377 Возвращает callcc( std::allocator_arg, fixedsize_stack(), std::forward< Fn >( fn) )
```

<a id="sym-1633508"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 384 · function

```
continuation boost::context::callcc(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 384–389

```
385 Операция — using Record = detail::record< continuation, StackAlloc, Fn >;
386 Возвращает continuation{ detail::create_context1< Record >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633509"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 393 · function

```
continuation boost::context::callcc(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 393–398

```
394 Операция — using Record = detail::record< continuation, StackAlloc, Fn >;
395 Возвращает continuation{ detail::create_context2< Record >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633510"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 403 · prototype

```
continuation boost::context::callcc(std::allocator_arg_t,segmented_stack,Fn &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633511"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 407 · prototype

```
continuation boost::context::callcc(std::allocator_arg_t,preallocated,segmented_stack,Fn &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633512"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_fcontext.hpp, строка 411 · function

```
void boost::context::swap(continuation & l,continuation & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 411–413

```
412 Вызывает l.swap( r)
```

<a id="sym-1633513"></a>

## boost::context::detail::entry_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 66 · function

```
void boost::context::detail::entry_func(std::uint32_t data_high,std::uint32_t data_low)
```

AST с фрагментами · строки 66–77

```
68 Объявляет — auto data = reinterpret_cast<void *>(std::uint64_t(data_high) << 32 | data_low);
70 Операция — #else
71 Вложенное определение — static void entry_func(void *data) noexcept {
```

<a id="sym-1633514"></a>

## boost::context::detail::activation_record::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 93 · prototype

```
activation_record * & boost::context::detail::activation_record::current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633515"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 97 · function

```
boost::context::detail::activation_record::activation_record()
```

AST · строки 97–103

```
98 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & uctx) ) )
99   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
```

<a id="sym-1633516"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 105 · function

```
boost::context::detail::activation_record::activation_record(stack_context sctx_)
```

AST · строки 105–108

```
105 Инициализирует — : sctx( sctx_ ), main_ctx( false )
107 Пустое тело функции.
```

<a id="sym-1633517"></a>

## boost::context::detail::activation_record::~activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 110 · function

```
boost::context::detail::activation_record::~activation_record()
```

AST · строки 110–111

```
110 Пустое тело функции.
```

<a id="sym-1633518"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 113 · prototype

```
boost::context::detail::activation_record::activation_record(activation_record const &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633519"></a>

## boost::context::detail::activation_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 114 · prototype

```
activation_record & boost::context::detail::activation_record::operator =(activation_record const &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633520"></a>

## boost::context::detail::activation_record::is_main_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 116 · function

```
bool boost::context::detail::activation_record::is_main_context() const
```

AST · строки 116–118

```
117 Возвращает main_ctx
```

<a id="sym-1633521"></a>

## boost::context::detail::activation_record::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 120 · function

```
activation_record * boost::context::detail::activation_record::resume()
```

AST · строки 120–149

```
121 Записывает в from значение current()
124 Записывает в current() значение this
125 Ветка препроцессора — #if defined(BOOST_USE_SEGMENTED_STACKS)
127   Вызывает __splitstack_getcontext( from->sctx.segments_ctx)
128   Вызывает __splitstack_setcontext( sctx.segments_ctx)
130 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
131   Если ( terminated)
132     Вызывает __sanitizer_start_switch_fiber( nullptr, stack_bottom, stack_size)
133   Иначе
134     Вызывает __sanitizer_start_switch_fiber( & from->fake_stack, stack_bottom, stack_size)
138 Вызывает ::swapcontext( & from->uctx, & uctx)
139 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
140   Вызывает __sanitizer_finish_switch_fiber( current()->fake_stack, (const void **) & current()->from->stack_bottom, & current()->from->stack_size)
144 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
145   Возвращает exchange( current()->from, nullptr)
146   Ветка препроцессора — #else
147     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633522"></a>

## boost::context::detail::activation_record::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 152 · function

```
activation_record * boost::context::detail::activation_record::resume_with(Fn && fn)
```

AST · строки 152–208

```
153 Записывает в from значение current()
157 Записывает в current() значение this
158 Ветка препроцессора — #if defined(BOOST_NO_CXX14_GENERIC_LAMBDAS)
159   Записывает в current()->ontop значение std::bind( [](typename std::decay< Fn >::type & fn, activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }, std::forward< Fn >( fn), std::placeholders::_1)
174   Ветка препроцессора — #else
175     Записывает в current()->ontop значение [fn=std::forward<Fn>(fn)](activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }
188 Ветка препроцессора — #if defined(BOOST_USE_SEGMENTED_STACKS)
190   Вызывает __splitstack_getcontext( from->sctx.segments_ctx)
191   Вызывает __splitstack_setcontext( sctx.segments_ctx)
193 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
194   Вызывает __sanitizer_start_switch_fiber( & from->fake_stack, stack_bottom, stack_size)
197 Вызывает ::swapcontext( & from->uctx, & uctx)
198 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
199   Вызывает __sanitizer_finish_switch_fiber( current()->fake_stack, (const void **) & current()->from->stack_bottom, & current()->from->stack_size)
203 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
204   Возвращает exchange( current()->from, nullptr)
205   Ветка препроцессора — #else
206     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633523"></a>

## boost::context::detail::activation_record::resume_with::__anona86c57480102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 160 · function

```
boost::context::detail::activation_record::resume_with::__anona86c57480102(typename std::decay< Fn >::type & fn, activation_record *& ptr)
```

Лямбда AST · строки 160–171

```
160 Захват лямбды — []
161 Объявляет — Ctx c{ ptr };
162 Записывает в c значение fn( std::move( c) )
163 Если ( ! c)
164   Записывает в ptr значение nullptr
166 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
167   Возвращает exchange( c.ptr_, nullptr)
168   Ветка препроцессора — #else
169     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633524"></a>

## boost::context::detail::activation_record::resume_with::__anona86c57480202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 175 · function

```
boost::context::detail::activation_record::resume_with::__anona86c57480202(activation_record *& ptr)
```

Лямбда AST · строки 175–186

```
175 Захват лямбды — [fn=std::forward<Fn>(fn)]
176 Объявляет — Ctx c{ ptr };
177 Записывает в c значение fn( std::move( c) )
178 Если ( ! c)
179   Записывает в ptr значение nullptr
181 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
182   Возвращает exchange( c.ptr_, nullptr)
183   Ветка препроцессора — #else
184     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633525"></a>

## boost::context::detail::activation_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 210 · function

```
void boost::context::detail::activation_record::deallocate()
```

AST · строки 210–211

```
210 Пустое тело функции.
```

<a id="sym-1633526"></a>

## boost::context::detail::activation_record_initializer::activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 215 · prototype

```
boost::context::detail::activation_record_initializer::activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633527"></a>

## boost::context::detail::activation_record_initializer::~activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 216 · prototype

```
boost::context::detail::activation_record_initializer::~activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633528"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 222 · function

```
boost::context::detail::forced_unwind::forced_unwind(activation_record * from_)
```

AST · строки 222–224

```
222 Инициализирует — : from{ from_ }
223 Пустое тело функции.
```

<a id="sym-1633529"></a>

## boost::context::detail::capture_record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 233 · function

```
void boost::context::detail::capture_record::destroy(capture_record * p)
```

AST · строки 233–240

```
234 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
235 Объявляет — stack_context sctx = p->sctx;
237 Вызывает p->~capture_record()
239 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633530"></a>

## boost::context::detail::capture_record::capture_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 243 · function

```
boost::context::detail::capture_record::capture_record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 243–247

```
243 Инициализирует — : activation_record{ sctx }, salloc_{ std::forward< StackAlloc >( salloc) }, fn_( std::forward< Fn >( fn) )
246 Пустое тело функции.
```

<a id="sym-1633531"></a>

## boost::context::detail::capture_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 249 · function

```
void boost::context::detail::capture_record::deallocate()
```

AST · строки 249–252

```
250 Вызывает BOOST_ASSERT( main_ctx || ( ! main_ctx && terminated) )
251 Вызывает destroy( this)
```

<a id="sym-1633532"></a>

## boost::context::detail::capture_record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 254 · function

```
void boost::context::detail::capture_record::run()
```

AST · строки 254–278

```
255 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
256   Вызывает __sanitizer_finish_switch_fiber( fake_stack, (const void **) & from->stack_bottom, & from->stack_size)
260 Объявляет — Ctx c{ from };
261 Защищённый блок — try
263   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
264     Записывает в c значение boost::context::detail::invoke( fn_, std::move( c) )
265     Ветка препроцессора — #else
266       Записывает в c значение std::invoke( fn_, std::move( c) )
268   Обработчик исключения — catch ( forced_unwind const& ex)
269     Записывает в c значение Ctx{ ex.from }
272 Записывает в from значение nullptr
273 Записывает в ontop значение nullptr
274 Записывает в terminated значение true
275 Записывает в force_unwind значение false
276 Вызывает c.resume()
277 Вызывает BOOST_ASSERT_MSG( false, "continuation already terminated")
```

<a id="sym-1633533"></a>

## boost::context::detail::create_context1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 282 · function

```
activation_record * boost::context::detail::create_context1(StackAlloc && salloc,Fn && fn)
```

AST · строки 282–323

```
283 Операция — typedef capture_record< Ctx, StackAlloc, Fn > capture_t;
285 Объявляет — auto sctx = salloc.allocate();
287 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
291 Объявляет — capture_t * record = new ( storage) capture_t{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
294 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sctx.size) );
297 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & record->uctx) ) )
298   Вызывает record->~capture_t()
299   Вызывает salloc.deallocate( sctx)
300   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
304 Записывает в record->uctx.uc_stack.ss_sp значение stack_bottom
306 Записывает в record->uctx.uc_stack.ss_size значение reinterpret_cast< uintptr_t >( storage) - reinterpret_cast< uintptr_t >( stack_bottom) - static_cast< uintptr_t >( 64)
308 Записывает в record->uctx.uc_link значение nullptr
309 Ветка препроцессора — #if BOOST_OS_MACOS
310   Объявляет — const auto integer = std::uint64_t(record);
311   Вызывает ::makecontext(&record->uctx, (void (*)()) & entry_func<capture_t>, 2, std::uint32_t((integer >> 32) & 0xFFFFFFFF), std::uint32_t(integer))
314   Ветка препроцессора — #else
315     Вызывает ::makecontext(&record->uctx, (void (*)()) & entry_func<capture_t>, 1, record)
318 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
319   Записывает в record->stack_bottom значение record->uctx.uc_stack.ss_sp
320   Записывает в record->stack_size значение record->uctx.uc_stack.ss_size
322 Возвращает record
```

<a id="sym-1633534"></a>

## boost::context::detail::create_context2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 326 · function

```
activation_record * boost::context::detail::create_context2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 326–366

```
327 Операция — typedef capture_record< Ctx, StackAlloc, Fn > capture_t;
330 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
334 Объявляет — capture_t * record = new ( storage) capture_t{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
337 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( palloc.sctx.sp) - static_cast< uintptr_t >( palloc.sctx.size) );
340 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & record->uctx) ) )
341   Вызывает record->~capture_t()
342   Вызывает salloc.deallocate( palloc.sctx)
343   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
347 Записывает в record->uctx.uc_stack.ss_sp значение stack_bottom
349 Записывает в record->uctx.uc_stack.ss_size значение reinterpret_cast< uintptr_t >( storage) - reinterpret_cast< uintptr_t >( stack_bottom) - static_cast< uintptr_t >( 64)
351 Записывает в record->uctx.uc_link значение nullptr
352 Ветка препроцессора — #if BOOST_OS_MACOS
353   Объявляет — const auto integer = std::uint64_t(record);
354   Вызывает ::makecontext(&record->uctx, (void (*)()) & entry_func<capture_t>, 2, std::uint32_t((integer >> 32) & 0xFFFFFFFF), std::uint32_t(integer))
357   Ветка препроцессора — #else
358     Вызывает ::makecontext(&record->uctx, (void (*)()) & entry_func<capture_t>, 1, record)
361 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
362   Записывает в record->stack_bottom значение record->uctx.uc_stack.ss_sp
363   Записывает в record->stack_size значение record->uctx.uc_stack.ss_size
365 Возвращает record
```

<a id="sym-1633535"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 393 · function

```
boost::context::continuation::continuation(detail::activation_record * ptr)
```

AST · строки 393–395

```
393 Инициализирует — : ptr_{ ptr }
394 Пустое тело функции.
```

<a id="sym-1633536"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 398 · prototype

```
boost::context::continuation::continuation()
```

Явное объявление · строки 398–398

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633537"></a>

## boost::context::continuation::~continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 400 · function

```
boost::context::continuation::~continuation()
```

AST · строки 400–409

```
401 Если ( BOOST_UNLIKELY( nullptr != ptr_) && ! ptr_->main_ctx)
402   Если ( BOOST_LIKELY( ! ptr_->terminated) )
403     Записывает в ptr_->force_unwind значение true
404     Вызывает ptr_->resume()
405     Вызывает BOOST_ASSERT( ptr_->terminated)
407   Вызывает ptr_->deallocate()
```

<a id="sym-1633538"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 411 · prototype

```
boost::context::continuation::continuation(continuation const &)
```

Явное объявление · строки 411–411

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633539"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 412 · prototype

```
continuation & boost::context::continuation::operator =(continuation const &)
```

Явное объявление · строки 412–412

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633540"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 414 · function

```
boost::context::continuation::continuation(continuation && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 414–416

```
415 Вызывает swap( other)
```

<a id="sym-1633541"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 418 · function

```
continuation & boost::context::continuation::operator =(continuation && other)
```

Границы Ctags · строки 418–424

```
419 Если ( BOOST_LIKELY( this != & other) )
420   Объявляет — continuation tmp = std::move( other);
421   Вызывает swap( tmp)
423 Возвращает * this
```

<a id="sym-1633542"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 426 · function

```
continuation boost::context::continuation::resume()
```

AST · строки 426–428

```
427 Возвращает std::move( * this).resume()
```

<a id="sym-1633543"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 430 · function

```
continuation boost::context::continuation::resume()
```

AST · строки 430–443

```
431 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
432   Объявляет — detail::activation_record * ptr = detail::exchange( ptr_, nullptr)->resume();
433   Ветка препроцессора — #else
434     Объявляет — detail::activation_record * ptr = std::exchange( ptr_, nullptr)->resume();
436 Если ( BOOST_UNLIKELY( detail::activation_record::current()->force_unwind) )
437   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
438 Иначе
438   Если ( BOOST_UNLIKELY( nullptr != detail::activation_record::current()->ontop) )
439     Записывает в ptr значение detail::activation_record::current()->ontop( ptr)
440     Записывает в detail::activation_record::current()->ontop значение nullptr
442 Возвращает { ptr }
```

<a id="sym-1633544"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 446 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST · строки 446–448

```
447 Возвращает std::move( * this).resume_with( std::forward< Fn >( fn) )
```

<a id="sym-1633545"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 451 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST · строки 451–466

```
452 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
453   Объявляет — detail::activation_record * ptr = detail::exchange( ptr_, nullptr)->resume_with< continuation >( std::forward< Fn >( fn) );
455   Ветка препроцессора — #else
456     Объявляет — detail::activation_record * ptr = std::exchange( ptr_, nullptr)->resume_with< continuation >( std::forward< Fn >( fn) );
459 Если ( BOOST_UNLIKELY( detail::activation_record::current()->force_unwind) )
460   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
461 Иначе
461   Если ( BOOST_UNLIKELY( nullptr != detail::activation_record::current()->ontop) )
462     Записывает в ptr значение detail::activation_record::current()->ontop( ptr)
463     Записывает в detail::activation_record::current()->ontop значение nullptr
465 Возвращает { ptr }
```

<a id="sym-1633546"></a>

## boost::context::continuation::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 468 · function

```
boost::context::continuation::operator bool() const
```

Границы Ctags · строки 468–470

```
469 Возвращает nullptr != ptr_ && ! ptr_->terminated
```

<a id="sym-1633547"></a>

## boost::context::continuation::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 472 · function

```
bool boost::context::continuation::operator !() const
```

AST · строки 472–474

```
473 Возвращает nullptr == ptr_ || ptr_->terminated
```

<a id="sym-1633548"></a>

## boost::context::continuation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 476 · function

```
bool boost::context::continuation::operator <(continuation const & other) const
```

Результат определяет оператор < для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 476–478

```
477 Возвращает ptr_ < other.ptr_
```

<a id="sym-1633549"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 484 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,continuation const & other)
```

AST · строки 484–490

```
485 Если ( nullptr != other.ptr_)
486   Возвращает os << other.ptr_
487 Иначе
488   Возвращает os << "{not-a-context}"
```

<a id="sym-1633550"></a>

## boost::context::continuation::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 500 · function

```
void boost::context::continuation::swap(continuation & other)
```

Передаёт управление std::swap с аргументами  ptr_, other.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 500–502

```
501 Вызывает std::swap( ptr_, other.ptr_)
```

<a id="sym-1633551"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 509 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,continuation const & other)
```

AST · строки 509–515

```
510 Если ( nullptr != other.ptr_)
511   Возвращает os << other.ptr_
512 Иначе
513   Возвращает os << "{not-a-context}"
```

<a id="sym-1633552"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 524 · function

```
continuation boost::context::callcc(Fn && fn)
```

AST с фрагментами · строки 524–533

```
525 Фрагмент с неоднозначным синтаксисом — return callcc( std::allocator_arg,
527 Ветка препроцессора — #if defined(BOOST_USE_SEGMENTED_STACKS)
528   Операция — segmented_stack(), #else fixedsize_stack(), #endif std::forward< Fn >( fn)
```

<a id="sym-1633553"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 537 · function

```
continuation boost::context::callcc(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 537–541

```
538 Возвращает continuation{ detail::create_context1< continuation >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633554"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 545 · function

```
continuation boost::context::callcc(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 545–549

```
546 Возвращает continuation{ detail::create_context2< continuation >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633555"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_ucontext.hpp, строка 552 · function

```
void boost::context::swap(continuation & l,continuation & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 552–554

```
553 Вызывает l.swap( r)
```

<a id="sym-1633556"></a>

## boost::context::detail::entry_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 58 · function

```
VOID WINAPI boost::context::detail::entry_func(LPVOID data)
```

AST · строки 58–63

```
59 Объявляет — Record * record = static_cast< Record * >( data);
60 Вызывает BOOST_ASSERT( nullptr != record)
62 Вызывает record->run()
```

<a id="sym-1633557"></a>

## boost::context::detail::activation_record::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 74 · prototype

```
activation_record * & boost::context::detail::activation_record::current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633558"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 78 · function

```
boost::context::detail::activation_record::activation_record()
```

AST · строки 78–95

```
79 Ветка препроцессора — #if ( _WIN32_WINNT > 0x0600)
80   Если ( ::IsThreadAFiber() )
81     Записывает в fiber значение ::GetCurrentFiber()
82   Иначе
83     Записывает в fiber значение ::ConvertThreadToFiber( nullptr)
85   Ветка препроцессора — #else
86     Записывает в fiber значение ::ConvertThreadToFiber( nullptr)
87     Если ( BOOST_UNLIKELY( nullptr == fiber) )
88       Объявляет — DWORD err = ::GetLastError();
89       Вызывает BOOST_ASSERT( ERROR_ALREADY_FIBER == err)
90       Записывает в fiber значение ::GetCurrentFiber()
91       Вызывает BOOST_ASSERT( nullptr != fiber)
92       Вызывает BOOST_ASSERT( reinterpret_cast< LPVOID >( 0x1E00) != fiber)
```

<a id="sym-1633559"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 97 · function

```
boost::context::detail::activation_record::activation_record(stack_context sctx_)
```

AST · строки 97–100

```
97 Инициализирует — : sctx{ sctx_ }, main_ctx{ false }
99 Пустое тело функции.
```

<a id="sym-1633560"></a>

## boost::context::detail::activation_record::~activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 102 · function

```
boost::context::detail::activation_record::~activation_record()
```

AST · строки 102–108

```
103 Если ( BOOST_UNLIKELY( main_ctx) )
104   Вызывает ::ConvertFiberToThread()
105 Иначе
106   Вызывает ::DeleteFiber( fiber)
```

<a id="sym-1633561"></a>

## boost::context::detail::activation_record::activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 110 · prototype

```
boost::context::detail::activation_record::activation_record(activation_record const &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633562"></a>

## boost::context::detail::activation_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 111 · prototype

```
activation_record & boost::context::detail::activation_record::operator =(activation_record const &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633563"></a>

## boost::context::detail::activation_record::is_main_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 113 · function

```
bool boost::context::detail::activation_record::is_main_context() const
```

AST · строки 113–115

```
114 Возвращает main_ctx
```

<a id="sym-1633564"></a>

## boost::context::detail::activation_record::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 117 · function

```
activation_record * boost::context::detail::activation_record::resume()
```

AST · строки 117–130

```
118 Записывает в from значение current()
121 Записывает в current() значение this
124 Вызывает ::SwitchToFiber( fiber)
125 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
126   Возвращает detail::exchange( current()->from, nullptr)
127   Ветка препроцессора — #else
128     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633565"></a>

## boost::context::detail::activation_record::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 133 · function

```
activation_record * boost::context::detail::activation_record::resume_with(Fn && fn)
```

AST · строки 133–176

```
134 Записывает в from значение current()
138 Записывает в current() значение this
139 Ветка препроцессора — #if defined(BOOST_NO_CXX14_GENERIC_LAMBDAS)
140   Записывает в current()->ontop значение std::bind( [](typename std::decay< Fn >::type & fn, activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }, std::forward< Fn >( fn), std::placeholders::_1)
155   Ветка препроцессора — #else
156     Записывает в current()->ontop значение [fn=std::forward<Fn>(fn)](activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }
170 Вызывает ::SwitchToFiber( fiber)
171 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
172   Возвращает detail::exchange( current()->from, nullptr)
173   Ветка препроцессора — #else
174     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633566"></a>

## boost::context::detail::activation_record::resume_with::__anon255354cd0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 141 · function

```
boost::context::detail::activation_record::resume_with::__anon255354cd0102(typename std::decay< Fn >::type & fn, activation_record *& ptr)
```

Лямбда AST · строки 141–152

```
141 Захват лямбды — []
142 Объявляет — Ctx c{ ptr };
143 Записывает в c значение fn( std::move( c) )
144 Если ( ! c)
145   Записывает в ptr значение nullptr
147 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
148   Возвращает exchange( c.ptr_, nullptr)
149   Ветка препроцессора — #else
150     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633567"></a>

## boost::context::detail::activation_record::resume_with::__anon255354cd0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 156 · function

```
boost::context::detail::activation_record::resume_with::__anon255354cd0202(activation_record *& ptr)
```

Лямбда AST · строки 156–167

```
156 Захват лямбды — [fn=std::forward<Fn>(fn)]
157 Объявляет — Ctx c{ ptr };
158 Записывает в c значение fn( std::move( c) )
159 Если ( ! c)
160   Записывает в ptr значение nullptr
162 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
163   Возвращает exchange( c.ptr_, nullptr)
164   Ветка препроцессора — #else
165     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633568"></a>

## boost::context::detail::activation_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 178 · function

```
void boost::context::detail::activation_record::deallocate()
```

AST · строки 178–179

```
178 Пустое тело функции.
```

<a id="sym-1633569"></a>

## boost::context::detail::activation_record_initializer::activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 183 · prototype

```
boost::context::detail::activation_record_initializer::activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633570"></a>

## boost::context::detail::activation_record_initializer::~activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 184 · prototype

```
boost::context::detail::activation_record_initializer::~activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633571"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 190 · function

```
boost::context::detail::forced_unwind::forced_unwind(activation_record * from_)
```

AST · строки 190–192

```
190 Инициализирует — : from{ from_ }
191 Пустое тело функции.
```

<a id="sym-1633572"></a>

## boost::context::detail::capture_record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 201 · function

```
void boost::context::detail::capture_record::destroy(capture_record * p)
```

AST · строки 201–208

```
202 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
203 Объявляет — stack_context sctx = p->sctx;
205 Вызывает p->~capture_record()
207 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633573"></a>

## boost::context::detail::capture_record::capture_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 211 · function

```
boost::context::detail::capture_record::capture_record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 211–215

```
211 Инициализирует — : activation_record( sctx), salloc_( std::forward< StackAlloc >( salloc)), fn_( std::forward< Fn >( fn) )
214 Пустое тело функции.
```

<a id="sym-1633574"></a>

## boost::context::detail::capture_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 217 · function

```
void boost::context::detail::capture_record::deallocate()
```

AST · строки 217–220

```
218 Вызывает BOOST_ASSERT( main_ctx || ( ! main_ctx && terminated) )
219 Вызывает destroy( this)
```

<a id="sym-1633575"></a>

## boost::context::detail::capture_record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 222 · function

```
void boost::context::detail::capture_record::run()
```

AST · строки 222–241

```
223 Объявляет — Ctx c{ from };
224 Защищённый блок — try
226   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
227     Записывает в c значение boost::context::detail::invoke( fn_, std::move( c) )
228     Ветка препроцессора — #else
229       Записывает в c значение std::invoke( fn_, std::move( c) )
231   Обработчик исключения — catch ( forced_unwind const& ex)
232     Записывает в c значение Ctx{ ex.from }
235 Записывает в from значение nullptr
236 Записывает в ontop значение nullptr
237 Записывает в terminated значение true
238 Записывает в force_unwind значение false
239 Вызывает c.resume()
240 Вызывает BOOST_ASSERT_MSG( false, "continuation already terminated")
```

<a id="sym-1633576"></a>

## boost::context::detail::create_context1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 245 · function

```
activation_record * boost::context::detail::create_context1(StackAlloc && salloc,Fn && fn)
```

AST · строки 245–260

```
246 Операция — typedef capture_record< Ctx, StackAlloc, Fn > capture_t;
248 Объявляет — auto sctx = salloc.allocate();
249 Вызывает BOOST_ASSERT( ( sizeof( capture_t) ) < sctx.size)
251 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
255 Объявляет — capture_t * record = new ( storage) capture_t{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
258 Записывает в record->fiber значение ::CreateFiber( sctx.size, & detail::entry_func< capture_t >, record)
259 Возвращает record
```

<a id="sym-1633577"></a>

## boost::context::detail::create_context2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 263 · function

```
activation_record * boost::context::detail::create_context2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 263–277

```
264 Операция — typedef capture_record< Ctx, StackAlloc, Fn > capture_t;
266 Вызывает BOOST_ASSERT( ( sizeof( capture_t) ) < palloc.size)
268 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
272 Объявляет — capture_t * record = new ( storage) capture_t{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
275 Записывает в record->fiber значение ::CreateFiber( palloc.sctx.size, & detail::entry_func< capture_t >, record)
276 Возвращает record
```

<a id="sym-1633578"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 304 · function

```
boost::context::continuation::continuation(detail::activation_record * ptr)
```

AST · строки 304–306

```
304 Инициализирует — : ptr_{ ptr }
305 Пустое тело функции.
```

<a id="sym-1633579"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 309 · prototype

```
boost::context::continuation::continuation()
```

Явное объявление · строки 309–309

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633580"></a>

## boost::context::continuation::~continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 311 · function

```
boost::context::continuation::~continuation()
```

AST · строки 311–320

```
312 Если ( BOOST_UNLIKELY( nullptr != ptr_) && ! ptr_->main_ctx)
313   Если ( BOOST_LIKELY( ! ptr_->terminated) )
314     Записывает в ptr_->force_unwind значение true
315     Вызывает ptr_->resume()
316     Вызывает BOOST_ASSERT( ptr_->terminated)
318   Вызывает ptr_->deallocate()
```

<a id="sym-1633581"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 322 · prototype

```
boost::context::continuation::continuation(continuation const &)
```

Явное объявление · строки 322–322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633582"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 323 · prototype

```
continuation & boost::context::continuation::operator =(continuation const &)
```

Явное объявление · строки 323–323

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633583"></a>

## boost::context::continuation::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 325 · function

```
boost::context::continuation::continuation(continuation && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 325–327

```
326 Вызывает swap( other)
```

<a id="sym-1633584"></a>

## boost::context::continuation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 329 · function

```
continuation & boost::context::continuation::operator =(continuation && other)
```

Границы Ctags · строки 329–335

```
330 Если ( BOOST_LIKELY( this != & other) )
331   Объявляет — continuation tmp = std::move( other);
332   Вызывает swap( tmp)
334 Возвращает * this
```

<a id="sym-1633585"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 337 · function

```
continuation boost::context::continuation::resume()
```

AST · строки 337–339

```
338 Возвращает std::move( * this).resume()
```

<a id="sym-1633586"></a>

## boost::context::continuation::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 341 · function

```
continuation boost::context::continuation::resume()
```

AST · строки 341–354

```
342 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
343   Объявляет — detail::activation_record * ptr = detail::exchange( ptr_, nullptr)->resume();
344   Ветка препроцессора — #else
345     Объявляет — detail::activation_record * ptr = std::exchange( ptr_, nullptr)->resume();
347 Если ( BOOST_UNLIKELY( detail::activation_record::current()->force_unwind) )
348   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
349 Иначе
349   Если ( BOOST_UNLIKELY( nullptr != detail::activation_record::current()->ontop) )
350     Записывает в ptr значение detail::activation_record::current()->ontop( ptr)
351     Записывает в detail::activation_record::current()->ontop значение nullptr
353 Возвращает { ptr }
```

<a id="sym-1633587"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 357 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST · строки 357–359

```
358 Возвращает std::move( * this).resume_with( std::forward< Fn >( fn) )
```

<a id="sym-1633588"></a>

## boost::context::continuation::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 362 · function

```
continuation boost::context::continuation::resume_with(Fn && fn)
```

AST · строки 362–377

```
363 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
364   Объявляет — detail::activation_record * ptr = detail::exchange( ptr_, nullptr)->resume_with< continuation >( std::forward< Fn >( fn) );
366   Ветка препроцессора — #else
367     Объявляет — detail::activation_record * ptr = std::exchange( ptr_, nullptr)->resume_with< continuation >( std::forward< Fn >( fn) );
370 Если ( BOOST_UNLIKELY( detail::activation_record::current()->force_unwind) )
371   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
372 Иначе
372   Если ( BOOST_UNLIKELY( nullptr != detail::activation_record::current()->ontop) )
373     Записывает в ptr значение detail::activation_record::current()->ontop( ptr)
374     Записывает в detail::activation_record::current()->ontop значение nullptr
376 Возвращает { ptr }
```

<a id="sym-1633589"></a>

## boost::context::continuation::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 379 · function

```
boost::context::continuation::operator bool() const
```

Границы Ctags · строки 379–381

```
380 Возвращает nullptr != ptr_ && ! ptr_->terminated
```

<a id="sym-1633590"></a>

## boost::context::continuation::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 383 · function

```
bool boost::context::continuation::operator !() const
```

AST · строки 383–385

```
384 Возвращает nullptr == ptr_ || ptr_->terminated
```

<a id="sym-1633591"></a>

## boost::context::continuation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 387 · function

```
bool boost::context::continuation::operator <(continuation const & other) const
```

Результат определяет оператор < для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 387–389

```
388 Возвращает ptr_ < other.ptr_
```

<a id="sym-1633592"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 395 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,continuation const & other)
```

AST · строки 395–401

```
396 Если ( nullptr != other.ptr_)
397   Возвращает os << other.ptr_
398 Иначе
399   Возвращает os << "{not-a-context}"
```

<a id="sym-1633593"></a>

## boost::context::continuation::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 411 · function

```
void boost::context::continuation::swap(continuation & other)
```

Передаёт управление std::swap с аргументами  ptr_, other.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 411–413

```
412 Вызывает std::swap( ptr_, other.ptr_)
```

<a id="sym-1633594"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 420 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,continuation const & other)
```

AST · строки 420–426

```
421 Если ( nullptr != other.ptr_)
422   Возвращает os << other.ptr_
423 Иначе
424   Возвращает os << "{not-a-context}"
```

<a id="sym-1633595"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 435 · function

```
continuation boost::context::callcc(Fn && fn)
```

AST · строки 435–440

```
436 Возвращает callcc( std::allocator_arg, fixedsize_stack(), std::forward< Fn >( fn) )
```

<a id="sym-1633596"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 444 · function

```
continuation boost::context::callcc(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 444–448

```
445 Возвращает continuation{ detail::create_context1< continuation >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633597"></a>

## boost::context::callcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 452 · function

```
continuation boost::context::callcc(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 452–456

```
453 Возвращает continuation{ detail::create_context2< continuation >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }.resume()
```

<a id="sym-1633598"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/continuation_winfib.hpp, строка 459 · function

```
void boost::context::swap(continuation & l,continuation & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 459–461

```
460 Вызывает l.swap( r)
```

<a id="sym-1633599"></a>

## boost::context::detail::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/apply.hpp, строка 38 · function

```
decltype(boost::context::detail::invoke (std::forward<Fn> (fn),std::get<I> (std::forward<Tpl> (tpl))...)) boost::context::detail::apply_impl(Fn && fn,Tpl && tpl,index_sequence<I...>)
```

Границы Ctags · строки 38–50

```
45 Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
46   Возвращает boost::context::detail::invoke( std::forward< Fn >( fn), std::get< I >( std::forward< Tpl >( tpl) ) ... )
47   Ветка препроцессора — #else
48     Возвращает std::invoke( std::forward< Fn >( fn), std::get< I >( std::forward< Tpl >( tpl) ) ... )
```

<a id="sym-1633600"></a>

## boost::context::detail::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/apply.hpp, строка 54 · function

```
decltype(apply_impl (std::forward<Fn> (fn),std::forward<Tpl> (tpl),make_index_sequence<std::tuple_size<typename std::decay<Tpl>::type>::value>{})) boost::context::detail::apply(Fn && fn,Tpl && tpl)
```

AST · строки 54–62

```
59 Возвращает apply_impl( std::forward< Fn >( fn), std::forward< Tpl >( tpl), make_index_sequence< std::tuple_size< typename std::decay< Tpl >::type >::value >{})
```

<a id="sym-1633601"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/exception.hpp, строка 26 · prototype

```
boost::context::detail::forced_unwind::forced_unwind()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633602"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/exception.hpp, строка 28 · function

```
boost::context::detail::forced_unwind::forced_unwind(fcontext_t fctx_)
```

AST · строки 28–30

```
28 Инициализирует — : fctx( fctx_)
29 Пустое тело функции.
```

<a id="sym-1633603"></a>

## boost::context::detail::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/exchange.hpp, строка 24 · function

```
T boost::context::detail::exchange(T & t,U && nv)
```

AST · строки 24–28

```
25 Объявляет — T ov = std::move( t);
26 Записывает в t значение std::forward< U >( nv)
27 Возвращает ov
```

<a id="sym-1633604"></a>

## __sanitizer_start_switch_fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/externc.hpp, строка 13 · prototype

```
void __sanitizer_start_switch_fiber(void **,const void *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633605"></a>

## __sanitizer_finish_switch_fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/externc.hpp, строка 14 · prototype

```
void __sanitizer_finish_switch_fiber(void *,const void **,size_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633606"></a>

## __splitstack_getcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/externc.hpp, строка 20 · prototype

```
void __splitstack_getcontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1633607"></a>

## __splitstack_setcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/externc.hpp, строка 21 · prototype

```
void __splitstack_setcontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1633608"></a>

## boost::context::detail::jump_fcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/fcontext.hpp, строка 30 · prototype

```
BOOST_CONTEXT_DECL transfer_t boost::context::detail::jump_fcontext(fcontext_t const to,void * vp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 210](symbols-1634.md#sym-1633489) · [строка 251](symbols-1634.md#sym-1633490) · [строка 256](symbols-1634.md#sym-1633639) · [строка 297](symbols-1634.md#sym-1633640)

<a id="sym-1633609"></a>

## boost::context::detail::make_fcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/fcontext.hpp, строка 31 · prototype

```
BOOST_CONTEXT_DECL fcontext_t boost::context::detail::make_fcontext(void * sp,std::size_t size,void (* fn)(transfer_t))
```

Реализация для этой записи пока не установлена.

<a id="sym-1633610"></a>

## boost::context::detail::ontop_fcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/fcontext.hpp, строка 34 · prototype

```
BOOST_CONTEXT_DECL transfer_t boost::context::detail::ontop_fcontext(fcontext_t const to,void * vp,transfer_t (* fn)(transfer_t))
```

Комментарий исходника

```
based on an idea of Giovanni Derreta
```

<a id="sym-1633611"></a>

## boost::context::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/invoke.hpp, строка 31 · function

```
boost::context::detail::invoke(Fn && fn,Args &&...args)
```

AST · строки 31–33

```
32 Возвращает std::mem_fn( fn)( std::forward< Args >( args) ... )
```

<a id="sym-1633612"></a>

## boost::context::detail::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/invoke.hpp, строка 40 · function

```
boost::context::detail::invoke(Fn && fn,Args &&...args)
```

AST · строки 40–42

```
41 Возвращает std::forward< Fn >( fn)( std::forward< Args >( args) ... )
```

<a id="sym-1633613"></a>

## boost::context::detail::prefetch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/prefetch.hpp, строка 36 · function

```
BOOST_FORCEINLINE void boost::context::detail::prefetch(void * addr)
```

Передаёт управление __builtin_prefetch с аргументами  addr, 1, 1. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает __builtin_prefetch( addr, 1, 1)
```

<a id="sym-1633614"></a>

## boost::context::detail::prefetch_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/prefetch.hpp, строка 57 · function

```
void boost::context::detail::prefetch_range(void * addr,std::size_t len)
```

AST · строки 57–68

```
58 Ветка препроцессора — #if defined(BOOST_HAS_PREFETCH)
59   Объявляет — void * vp = addr;
60   Объявляет — void * end = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( addr) + static_cast< uintptr_t >( len) );
62   Цикл с условием — while ( vp < end)
63     Вызывает prefetch( vp)
64     Записывает в vp значение reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( vp) + static_cast< uintptr_t >( prefetch_stride) )
```

<a id="sym-1633615"></a>

## boost::context::detail::head_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 28 · function

```
void boost::context::detail::head_impl(std::tuple<S...> & s,std::tuple<T...> & t,index_sequence<I...>)
```

AST · строки 28–31

```
30 Записывает в t значение std::tuple< T ... >{ std::get< I >( s) ... }
```

<a id="sym-1633616"></a>

## boost::context::detail::head_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 35 · function

```
void boost::context::detail::head_impl(std::tuple<S...> && s,std::tuple<T...> & t,index_sequence<I...>)
```

AST · строки 35–38

```
37 Записывает в t значение std::tuple< T ... >{ std::get< I >( std::move( s) ) ... }
```

<a id="sym-1633617"></a>

## boost::context::detail::tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 42 · function

```
void boost::context::detail::tail_impl(std::tuple<S...> & s,index_sequence<I1...>,std::tuple<T...> & t,index_sequence<I2...>)
```

AST · строки 42–46

```
44 Объявляет — constexpr std::size_t Idx = (sizeof...(I1)) - (sizeof...(I2));
45 Записывает в t значение std::tuple< T ... >{ std::get< (Idx + I2) >( s) ... }
```

<a id="sym-1633618"></a>

## boost::context::detail::tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 50 · function

```
void boost::context::detail::tail_impl(std::tuple<S...> && s,index_sequence<I1...>,std::tuple<T...> & t,index_sequence<I2...>)
```

AST · строки 50–54

```
52 Объявляет — constexpr std::size_t Idx = (sizeof...(I1)) - (sizeof...(I2));
53 Записывает в t значение std::tuple< T ... >{ std::get< (Idx + I2) >( std::move( s) ) ... }
```

<a id="sym-1633619"></a>

## boost::context::detail::tuple_head::tuple_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 65 · function

```
boost::context::detail::tuple_head::tuple_head(std::tuple<T...> & t)
```

AST · строки 65–67

```
65 Инициализирует — : t_( t)
66 Пустое тело функции.
```

<a id="sym-1633620"></a>

## boost::context::detail::tuple_head::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 70 · function

```
void boost::context::detail::tuple_head::operator =(std::tuple<S...> & s)
```

AST · строки 70–74

```
71 Операция — static_assert((sizeof...(T)) <= (sizeof...(S)), "invalid tuple size");
72 Вызывает head_impl( s, t_, index_sequence_for< T ... >{} )
```

<a id="sym-1633621"></a>

## boost::context::detail::tuple_head::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 76 · function

```
void boost::context::detail::tuple_head::operator =(std::tuple<S...> && s)
```

AST · строки 76–80

```
77 Операция — static_assert((sizeof...(T)) <= (sizeof...(S)), "invalid tuple size");
78 Вызывает head_impl( std::move( s), t_, index_sequence_for< T ... >{} )
```

<a id="sym-1633622"></a>

## boost::context::detail::tuple_tail::tuple_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 92 · function

```
boost::context::detail::tuple_tail::tuple_tail(std::tuple<T...> & t)
```

AST · строки 92–94

```
92 Инициализирует — : t_( t)
93 Пустое тело функции.
```

<a id="sym-1633623"></a>

## boost::context::detail::tuple_tail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 97 · function

```
void boost::context::detail::tuple_tail::operator =(std::tuple<S...> & s)
```

AST · строки 97–101

```
98 Операция — static_assert((sizeof...(T)) <= (sizeof...(S)), "invalid tuple size");
99 Вызывает tail_impl( s, index_sequence_for< S ... >{}, t_, index_sequence_for< T ... >{} )
```

<a id="sym-1633624"></a>

## boost::context::detail::tuple_tail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 104 · function

```
void boost::context::detail::tuple_tail::operator =(std::tuple<S...> && s)
```

AST · строки 104–108

```
105 Операция — static_assert((sizeof...(T)) <= (sizeof...(S)), "invalid tuple size");
106 Вызывает tail_impl( std::move( s), index_sequence_for< S ... >{}, t_, index_sequence_for< T ... >{} )
```

<a id="sym-1633625"></a>

## boost::context::detail::head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 113 · function

```
detail::tuple_head<std::tuple<T...>> boost::context::detail::head(std::tuple<T...> & tpl)
```

AST · строки 113–115

```
114 Возвращает tuple_head< std::tuple< T ... > >{ tpl }
```

<a id="sym-1633626"></a>

## boost::context::detail::tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/detail/tuple.hpp, строка 119 · function

```
detail::tuple_tail<std::tuple<T...>> boost::context::detail::tail(std::tuple<T...> & tpl)
```

AST · строки 119–121

```
120 Возвращает tuple_tail< std::tuple< T ... > >{ tpl }
```

<a id="sym-1633627"></a>

## __cxxabiv1::manage_exception_state::manage_exception_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 90 · function

```
__cxxabiv1::manage_exception_state::manage_exception_state()
```

AST · строки 90–92

```
91 Записывает в exception_state_ значение *__cxa_get_globals()
```

<a id="sym-1633628"></a>

## __cxxabiv1::manage_exception_state::~manage_exception_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 93 · function

```
__cxxabiv1::manage_exception_state::~manage_exception_state()
```

AST · строки 93–95

```
94 Записывает в *__cxa_get_globals() значение exception_state_
```

<a id="sym-1633629"></a>

## boost::context::detail::fiber_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 117 · function

```
transfer_t boost::context::detail::fiber_unwind(transfer_t t)
```

AST · строки 117–120

```
118 Выбрасывает исключение — throw forced_unwind( t.fctx);
119 Возвращает { nullptr, nullptr }
```

<a id="sym-1633630"></a>

## boost::context::detail::fiber_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 123 · function

```
transfer_t boost::context::detail::fiber_exit(transfer_t t)
```

AST · строки 123–134

```
124 Объявляет — Rec * rec = static_cast< Rec * >( t.data);
125 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
127   Объявляет — std::size_t ss_size = *((unsigned long*)(reinterpret_cast< uintptr_t >( rec)- 16));
128   Объявляет — long unsigned int ss_base = *((unsigned long*)(reinterpret_cast< uintptr_t >( rec)- 8));
129   Вызывает munmap((void *)ss_base, ss_size)
132 Вызывает rec->deallocate()
133 Возвращает { nullptr, nullptr }
```

<a id="sym-1633631"></a>

## boost::context::detail::fiber_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 137 · function

```
void boost::context::detail::fiber_entry(transfer_t t)
```

AST · строки 137–154

```
139 Объявляет — Rec * rec = static_cast< Rec * >( t.data);
140 Вызывает BOOST_ASSERT( nullptr != t.fctx)
141 Вызывает BOOST_ASSERT( nullptr != rec)
142 Защищённый блок — try
144   Записывает в t значение jump_fcontext( t.fctx, nullptr)
146   Записывает в t.fctx значение rec->run( t.fctx)
147   Обработчик исключения — catch ( forced_unwind const& ex)
148     Записывает в t значение { ex.fctx, nullptr }
150 Вызывает BOOST_ASSERT( nullptr != t.fctx)
152 Вызывает ontop_fcontext( t.fctx, rec, fiber_exit< Rec >)
153 Вызывает BOOST_ASSERT_MSG( false, "context already terminated")
```

<a id="sym-1633632"></a>

## boost::context::detail::fiber_ontop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 157 · function

```
transfer_t boost::context::detail::fiber_ontop(transfer_t t)
```

AST · строки 157–168

```
158 Вызывает BOOST_ASSERT( nullptr != t.data)
159 Объявляет — auto p = *static_cast< Fn * >( t.data);
160 Записывает в t.data значение nullptr
162 Объявляет — Ctx c = p( Ctx{ t.fctx } );
163 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
164   Возвращает { exchange( c.fctx_, nullptr), nullptr }
165   Ветка препроцессора — #else
166     Возвращает { std::exchange( c.fctx_, nullptr), nullptr }
```

<a id="sym-1633633"></a>

## boost::context::detail::fiber_record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 177 · function

```
void boost::context::detail::fiber_record::destroy(fiber_record * p)
```

AST · строки 177–184

```
178 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
179 Объявляет — stack_context sctx = p->sctx_;
181 Вызывает p->~fiber_record()
183 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633634"></a>

## boost::context::detail::fiber_record::fiber_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 187 · function

```
boost::context::detail::fiber_record::fiber_record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 187–192

```
188 Инициализирует — : sctx_( sctx), salloc_( std::forward< StackAlloc >( salloc)), fn_( std::forward< Fn >( fn) )
191 Пустое тело функции.
```

<a id="sym-1633635"></a>

## boost::context::detail::fiber_record::fiber_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 194 · prototype

```
boost::context::detail::fiber_record::fiber_record(fiber_record const &)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633636"></a>

## boost::context::detail::fiber_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 195 · prototype

```
fiber_record & boost::context::detail::fiber_record::operator =(fiber_record const &)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633637"></a>

## boost::context::detail::fiber_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 197 · function

```
void boost::context::detail::fiber_record::deallocate()
```

Передаёт управление destroy с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 197–199

```
198 Вызывает destroy( this)
```

<a id="sym-1633638"></a>

## boost::context::detail::fiber_record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 201 · function

```
fcontext_t boost::context::detail::fiber_record::run(fcontext_t fctx)
```

AST · строки 201–213

```
203 Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
204   Объявляет — Ctx c = boost::context::detail::invoke( fn_, Ctx{ fctx } );
205   Ветка препроцессора — #else
206     Объявляет — Ctx c = std::invoke( fn_, Ctx{ fctx } );
208 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
209   Возвращает exchange( c.fctx_, nullptr)
210   Ветка препроцессора — #else
211     Возвращает std::exchange( c.fctx_, nullptr)
```

<a id="sym-1633639"></a>

## boost::context::detail::create_fiber1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 217 · function

```
fcontext_t boost::context::detail::create_fiber1(StackAlloc && salloc,Fn && fn)
```

AST · строки 217–257

```
218 Объявляет — auto sctx = salloc.allocate();
220 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( Record) ) ) & ~static_cast< uintptr_t >( 0xff) );
224 Объявляет — Record * record = new ( storage) Record{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
228 Объявляет — void * stack_top = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( storage) - static_cast< uintptr_t >( 64) );
230 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sctx.size) );
233 Объявляет — const std::size_t size = reinterpret_cast< uintptr_t >( stack_top) - reinterpret_cast< uintptr_t >( stack_bottom);
235 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
236   Объявляет — std::size_t ss_size = size >> 5;
238   Записывает в ss_size значение (ss_size + 7) & ~7
240   Записывает в ss_size значение (ss_size > 4096) ? size : 4096
242   Объявляет — void *ss_base = (void *)syscall(__NR_map_shadow_stack, 0, ss_size, SHADOW_STACK_SET_TOKEN);
243   Вызывает BOOST_ASSERT(ss_base != -1)
244   Объявляет — unsigned long ss_sp = (unsigned long)ss_base + ss_size;
248   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( stack_top)- 8)) значение ss_sp
250   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 8)) значение (unsigned long) ss_base
251   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 16)) значение ss_size
253 Объявляет — const fcontext_t fctx = make_fcontext( stack_top, size, & fiber_entry< Record >);
254 Вызывает BOOST_ASSERT( nullptr != fctx)
256 Возвращает jump_fcontext( fctx, record).fctx
```

<a id="sym-1633640"></a>

## boost::context::detail::create_fiber2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 260 · function

```
fcontext_t boost::context::detail::create_fiber2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 260–298

```
262 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( Record) ) ) & ~ static_cast< uintptr_t >( 0xff) );
266 Объявляет — Record * record = new ( storage) Record{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
269 Объявляет — void * stack_top = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( storage) - static_cast< uintptr_t >( 64) );
271 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( palloc.sctx.sp) - static_cast< uintptr_t >( palloc.sctx.size) );
274 Объявляет — const std::size_t size = reinterpret_cast< uintptr_t >( stack_top) - reinterpret_cast< uintptr_t >( stack_bottom);
276 Ветка препроцессора — #if BOOST_CONTEXT_SHADOW_STACK
277   Объявляет — std::size_t ss_size = size >> 5;
279   Записывает в ss_size значение (ss_size + 7) & ~7
281   Записывает в ss_size значение (ss_size > 4096) ? size : 4096
283   Объявляет — void *ss_base = (void *)syscall(__NR_map_shadow_stack, 0, ss_size, SHADOW_STACK_SET_TOKEN);
284   Вызывает BOOST_ASSERT(ss_base != -1)
285   Объявляет — unsigned long ss_sp = (unsigned long)ss_base + ss_size;
289   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( stack_top)- 8)) значение ss_sp
291   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 8)) значение (unsigned long) ss_base
292   Записывает в *((unsigned long*)(reinterpret_cast< uintptr_t >( storage)- 16)) значение ss_size
294 Объявляет — const fcontext_t fctx = make_fcontext( stack_top, size, & fiber_entry< Record >);
295 Вызывает BOOST_ASSERT( nullptr != fctx)
297 Возвращает jump_fcontext( fctx, record).fctx
```

<a id="sym-1633641"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 313 · function

```
boost::context::fiber::fiber(detail::fcontext_t fctx)
```

AST · строки 313–315

```
313 Инициализирует — : fctx_{ fctx }
314 Пустое тело функции.
```

<a id="sym-1633642"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 318 · prototype

```
boost::context::fiber::fiber()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633643"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 321 · function

```
boost::context::fiber::fiber(Fn && fn)
```

AST · строки 321–323

```
321 Инициализирует — : fiber{ std::allocator_arg, fixedsize_stack(), std::forward< Fn >( fn) }
322 Пустое тело функции.
```

<a id="sym-1633644"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 326 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 326–329

```
326 Инициализирует — : fctx_{ detail::create_fiber1< detail::fiber_record< fiber, StackAlloc, Fn > >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
328 Пустое тело функции.
```

<a id="sym-1633645"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 332 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 332–335

```
332 Инициализирует — : fctx_{ detail::create_fiber2< detail::fiber_record< fiber, StackAlloc, Fn > >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
334 Пустое тело функции.
```

<a id="sym-1633646"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 339 · prototype

```
boost::context::fiber::fiber(std::allocator_arg_t,segmented_stack,Fn &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633647"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 342 · prototype

```
boost::context::fiber::fiber(std::allocator_arg_t,preallocated,segmented_stack,Fn &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633648"></a>

## boost::context::fiber::~fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 345 · function

```
boost::context::fiber::~fiber()
```

AST с фрагментами · строки 345–356

```
346 Если ( BOOST_UNLIKELY( nullptr != fctx_) )
347   Фрагмент с неоднозначным синтаксисом — detail::ontop_fcontext(
348   Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
349     Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif nullptr, detail::fiber_unwind
```

<a id="sym-1633649"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 358 · function

```
boost::context::fiber::fiber(fiber && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает swap( other)
```

<a id="sym-1633650"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 362 · function

```
fiber & boost::context::fiber::operator =(fiber && other)
```

Границы Ctags · строки 362–368

```
363 Если ( BOOST_LIKELY( this != & other) )
364   Объявляет — fiber tmp = std::move( other);
365   Вызывает swap( tmp)
367 Возвращает * this
```

<a id="sym-1633651"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 370 · prototype

```
boost::context::fiber::fiber(fiber const & other)
```

Явное объявление · строки 370–370

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633652"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 371 · prototype

```
fiber & boost::context::fiber::operator =(fiber const & other)
```

Явное объявление · строки 371–371

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633653"></a>

## boost::context::fiber::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 373 · function

```
fiber boost::context::fiber::resume()
```

AST с фрагментами · строки 373–384

```
374 Вызывает BOOST_ASSERT( nullptr != fctx_)
375 Объявляет — detail::manage_exception_state exstate;
376 Вызывает boost::ignore_unused(exstate)
377 Фрагмент с неоднозначным синтаксисом — return { detail::jump_fcontext(
378 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
379   Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif nullptr
```

<a id="sym-1633654"></a>

## boost::context::fiber::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 387 · function

```
fiber boost::context::fiber::resume_with(Fn && fn)
```

AST с фрагментами · строки 387–400

```
388 Вызывает BOOST_ASSERT( nullptr != fctx_)
389 Объявляет — detail::manage_exception_state exstate;
390 Вызывает boost::ignore_unused(exstate)
391 Объявляет — auto p = std::forward< Fn >( fn);
392 Фрагмент с неоднозначным синтаксисом — return { detail::ontop_fcontext(
393 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
394   Операция — detail::exchange( fctx_, nullptr), #else std::exchange( fctx_, nullptr), #endif & p, detail::fiber_ontop< fiber, decltype(p) >
```

<a id="sym-1633655"></a>

## boost::context::fiber::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 402 · function

```
boost::context::fiber::operator bool() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда fctx_.

Границы Ctags · строки 402–404

```
403 Возвращает nullptr != fctx_
```

<a id="sym-1633656"></a>

## boost::context::fiber::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 406 · function

```
bool boost::context::fiber::operator !() const
```

Результат определяет оператор == для левого операнда nullptr и правого операнда fctx_.

AST · строки 406–408

```
407 Возвращает nullptr == fctx_
```

<a id="sym-1633657"></a>

## boost::context::fiber::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 410 · function

```
bool boost::context::fiber::operator <(fiber const & other) const
```

Результат определяет оператор < для левого операнда fctx_ и правого операнда other.fctx_.

AST · строки 410–412

```
411 Возвращает fctx_ < other.fctx_
```

<a id="sym-1633658"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 418 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 418–424

```
419 Если ( nullptr != other.fctx_)
420   Возвращает os << other.fctx_
421 Иначе
422   Возвращает os << "{not-a-context}"
```

<a id="sym-1633659"></a>

## boost::context::fiber::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 434 · function

```
void boost::context::fiber::swap(fiber & other)
```

Передаёт управление std::swap с аргументами  fctx_, other.fctx_. Сам вызов записан как отдельная инструкция.

AST · строки 434–436

```
435 Вызывает std::swap( fctx_, other.fctx_)
```

<a id="sym-1633660"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 443 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 443–449

```
444 Если ( nullptr != other.fctx_)
445   Возвращает os << other.fctx_
446 Иначе
447   Возвращает os << "{not-a-context}"
```

<a id="sym-1633661"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_fcontext.hpp, строка 454 · function

```
void boost::context::swap(fiber & l,fiber & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 454–456

```
455 Вызывает l.swap( r)
```

<a id="sym-1633662"></a>

## boost::context::detail::fiber_entry_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 71 · function

```
void boost::context::detail::fiber_entry_func(std::uint32_t data_high,std::uint32_t data_low)
```

AST с фрагментами · строки 71–82

```
73 Объявляет — auto data = reinterpret_cast<void *>(std::uint64_t(data_high) << 32 | data_low);
75 Операция — #else
76 Вложенное определение — static void fiber_entry_func(void *data) noexcept {
```

<a id="sym-1633663"></a>

## boost::context::detail::fiber_activation_record::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 103 · prototype

```
fiber_activation_record * & boost::context::detail::fiber_activation_record::current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633664"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 107 · function

```
boost::context::detail::fiber_activation_record::fiber_activation_record()
```

AST · строки 107–118

```
108 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & uctx) ) )
109   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
114 Ветка препроцессора — #if defined(BOOST_USE_TSAN)
115   Записывает в tsan_fiber значение __tsan_get_current_fiber()
116   Записывает в destroy_tsan_fiber значение false
```

<a id="sym-1633665"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 120 · function

```
boost::context::detail::fiber_activation_record::fiber_activation_record(stack_context sctx_)
```

AST · строки 120–123

```
120 Инициализирует — : sctx( sctx_ ), main_ctx( false )
122 Пустое тело функции.
```

<a id="sym-1633666"></a>

## boost::context::detail::fiber_activation_record::~fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 125 · function

```
boost::context::detail::fiber_activation_record::~fiber_activation_record()
```

AST · строки 125–130

```
126 Ветка препроцессора — #if defined(BOOST_USE_TSAN)
127   Если (destroy_tsan_fiber)
128     Вызывает __tsan_destroy_fiber(tsan_fiber)
```

<a id="sym-1633667"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 132 · prototype

```
boost::context::detail::fiber_activation_record::fiber_activation_record(fiber_activation_record const &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633668"></a>

## boost::context::detail::fiber_activation_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 133 · prototype

```
fiber_activation_record & boost::context::detail::fiber_activation_record::operator =(fiber_activation_record const &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633669"></a>

## boost::context::detail::fiber_activation_record::is_main_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 135 · function

```
bool boost::context::detail::fiber_activation_record::is_main_context() const
```

AST · строки 135–137

```
136 Возвращает main_ctx
```

<a id="sym-1633670"></a>

## boost::context::detail::fiber_activation_record::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 139 · function

```
fiber_activation_record * boost::context::detail::fiber_activation_record::resume()
```

AST · строки 139–171

```
140 Записывает в from значение current()
143 Записывает в current() значение this
144 Ветка препроцессора — #if defined(BOOST_USE_SEGMENTED_STACKS)
146   Вызывает __splitstack_getcontext( from->sctx.segments_ctx)
147   Вызывает __splitstack_setcontext( sctx.segments_ctx)
149 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
150   Если ( terminated)
151     Вызывает __sanitizer_start_switch_fiber( nullptr, stack_bottom, stack_size)
152   Иначе
153     Вызывает __sanitizer_start_switch_fiber( & from->fake_stack, stack_bottom, stack_size)
156 Ветка препроцессора — #if defined (BOOST_USE_TSAN)
157   Вызывает __tsan_switch_to_fiber(tsan_fiber, 0)
160 Вызывает ::swapcontext( & from->uctx, & uctx)
161 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
162   Вызывает __sanitizer_finish_switch_fiber( current()->fake_stack, (const void **) & current()->from->stack_bottom, & current()->from->stack_size)
166 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
167   Возвращает exchange( current()->from, nullptr)
168   Ветка препроцессора — #else
169     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633671"></a>

## boost::context::detail::fiber_activation_record::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 174 · function

```
fiber_activation_record * boost::context::detail::fiber_activation_record::resume_with(Fn && fn)
```

AST · строки 174–233

```
175 Записывает в from значение current()
179 Записывает в current() значение this
180 Ветка препроцессора — #if defined(BOOST_NO_CXX14_GENERIC_LAMBDAS)
181   Записывает в current()->ontop значение std::bind( [](typename std::decay< Fn >::type & fn, fiber_activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }, std::forward< Fn >( fn), std::placeholders::_1)
196   Ветка препроцессора — #else
197     Записывает в current()->ontop значение [fn=std::forward<Fn>(fn)](fiber_activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }
210 Ветка препроцессора — #if defined(BOOST_USE_SEGMENTED_STACKS)
212   Вызывает __splitstack_getcontext( from->sctx.segments_ctx)
213   Вызывает __splitstack_setcontext( sctx.segments_ctx)
215 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
216   Вызывает __sanitizer_start_switch_fiber( & from->fake_stack, stack_bottom, stack_size)
218 Ветка препроцессора — #if defined (BOOST_USE_TSAN)
219   Вызывает __tsan_switch_to_fiber(tsan_fiber, 0)
222 Вызывает ::swapcontext( & from->uctx, & uctx)
223 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
224   Вызывает __sanitizer_finish_switch_fiber( current()->fake_stack, (const void **) & current()->from->stack_bottom, & current()->from->stack_size)
228 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
229   Возвращает exchange( current()->from, nullptr)
230   Ветка препроцессора — #else
231     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633672"></a>

## boost::context::detail::fiber_activation_record::resume_with::__anonbaf3d4550102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 182 · function

```
boost::context::detail::fiber_activation_record::resume_with::__anonbaf3d4550102(typename std::decay< Fn >::type & fn, fiber_activation_record *& ptr)
```

Лямбда AST · строки 182–193

```
182 Захват лямбды — []
183 Объявляет — Ctx c{ ptr };
184 Записывает в c значение fn( std::move( c) )
185 Если ( ! c)
186   Записывает в ptr значение nullptr
188 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
189   Возвращает exchange( c.ptr_, nullptr)
190   Ветка препроцессора — #else
191     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633673"></a>

## boost::context::detail::fiber_activation_record::resume_with::__anonbaf3d4550202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 197 · function

```
boost::context::detail::fiber_activation_record::resume_with::__anonbaf3d4550202(fiber_activation_record *& ptr)
```

Лямбда AST · строки 197–208

```
197 Захват лямбды — [fn=std::forward<Fn>(fn)]
198 Объявляет — Ctx c{ ptr };
199 Записывает в c значение fn( std::move( c) )
200 Если ( ! c)
201   Записывает в ptr значение nullptr
203 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
204   Возвращает exchange( c.ptr_, nullptr)
205   Ветка препроцессора — #else
206     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633674"></a>

## boost::context::detail::fiber_activation_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 235 · function

```
void boost::context::detail::fiber_activation_record::deallocate()
```

AST · строки 235–236

```
235 Пустое тело функции.
```

<a id="sym-1633675"></a>

## boost::context::detail::fiber_activation_record_initializer::fiber_activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 240 · prototype

```
boost::context::detail::fiber_activation_record_initializer::fiber_activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633676"></a>

## boost::context::detail::fiber_activation_record_initializer::~fiber_activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 241 · prototype

```
boost::context::detail::fiber_activation_record_initializer::~fiber_activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633677"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 247 · function

```
boost::context::detail::forced_unwind::forced_unwind(fiber_activation_record * from_)
```

AST · строки 247–249

```
247 Инициализирует — : from{ from_ }
248 Пустое тело функции.
```

<a id="sym-1633678"></a>

## boost::context::detail::fiber_capture_record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 258 · function

```
void boost::context::detail::fiber_capture_record::destroy(fiber_capture_record * p)
```

AST · строки 258–265

```
259 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
260 Объявляет — stack_context sctx = p->sctx;
262 Вызывает p->~fiber_capture_record()
264 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633679"></a>

## boost::context::detail::fiber_capture_record::fiber_capture_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 268 · function

```
boost::context::detail::fiber_capture_record::fiber_capture_record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 268–272

```
268 Инициализирует — : fiber_activation_record{ sctx }, salloc_{ std::forward< StackAlloc >( salloc) }, fn_( std::forward< Fn >( fn) )
271 Пустое тело функции.
```

<a id="sym-1633680"></a>

## boost::context::detail::fiber_capture_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 274 · function

```
void boost::context::detail::fiber_capture_record::deallocate()
```

AST · строки 274–277

```
275 Вызывает BOOST_ASSERT( main_ctx || ( ! main_ctx && terminated) )
276 Вызывает destroy( this)
```

<a id="sym-1633681"></a>

## boost::context::detail::fiber_capture_record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 279 · function

```
void boost::context::detail::fiber_capture_record::run()
```

AST · строки 279–303

```
280 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
281   Вызывает __sanitizer_finish_switch_fiber( fake_stack, (const void **) & from->stack_bottom, & from->stack_size)
285 Объявляет — Ctx c{ from };
286 Защищённый блок — try
288   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
289     Записывает в c значение boost::context::detail::invoke( fn_, std::move( c) )
290     Ветка препроцессора — #else
291       Записывает в c значение std::invoke( fn_, std::move( c) )
293   Обработчик исключения — catch ( forced_unwind const& ex)
294     Записывает в c значение Ctx{ ex.from }
297 Записывает в from значение nullptr
298 Записывает в ontop значение nullptr
299 Записывает в terminated значение true
300 Записывает в force_unwind значение false
301 Вызывает std::move( c).resume()
302 Вызывает BOOST_ASSERT_MSG( false, "fiber already terminated")
```

<a id="sym-1633682"></a>

## boost::context::detail::create_fiber1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 307 · function

```
fiber_activation_record * boost::context::detail::create_fiber1(StackAlloc && salloc,Fn && fn)
```

AST · строки 307–356

```
308 Операция — typedef fiber_capture_record< Ctx, StackAlloc, Fn > capture_t;
310 Объявляет — auto sctx = salloc.allocate();
312 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
316 Объявляет — capture_t * record = new ( storage) capture_t{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
319 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sctx.size) );
322 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & record->uctx) ) )
323   Вызывает record->~capture_t()
324   Вызывает salloc.deallocate( sctx)
325   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
329 Ветка препроцессора — #if BOOST_OS_BSD_FREE
331   Записывает в record->uctx.uc_stack.ss_sp значение static_cast< char * >( stack_bottom)
332   Ветка препроцессора — #else
333     Записывает в record->uctx.uc_stack.ss_sp значение stack_bottom
336 Записывает в record->uctx.uc_stack.ss_size значение reinterpret_cast< uintptr_t >( storage) - reinterpret_cast< uintptr_t >( stack_bottom) - static_cast< uintptr_t >( 64)
338 Записывает в record->uctx.uc_link значение nullptr
339 Ветка препроцессора — #if BOOST_OS_MACOS
340   Объявляет — const auto integer = std::uint64_t(record);
341   Вызывает ::makecontext(&record->uctx, (void (*)()) & fiber_entry_func<capture_t>, 2, std::uint32_t((integer >> 32) & 0xFFFFFFFF), std::uint32_t(integer))
344   Ветка препроцессора — #else
345     Вызывает ::makecontext(&record->uctx, (void (*)()) & fiber_entry_func<capture_t>, 1, record)
348 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
349   Записывает в record->stack_bottom значение record->uctx.uc_stack.ss_sp
350   Записывает в record->stack_size значение record->uctx.uc_stack.ss_size
352 Ветка препроцессора — #if defined (BOOST_USE_TSAN)
353   Записывает в record->tsan_fiber значение __tsan_create_fiber(0)
355 Возвращает record
```

<a id="sym-1633683"></a>

## boost::context::detail::create_fiber2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 359 · function

```
fiber_activation_record * boost::context::detail::create_fiber2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 359–407

```
360 Операция — typedef fiber_capture_record< Ctx, StackAlloc, Fn > capture_t;
363 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
367 Объявляет — capture_t * record = new ( storage) capture_t{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
370 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( palloc.sctx.sp) - static_cast< uintptr_t >( palloc.sctx.size) );
373 Если ( BOOST_UNLIKELY( 0 != ::getcontext( & record->uctx) ) )
374   Вызывает record->~capture_t()
375   Вызывает salloc.deallocate( palloc.sctx)
376   Выбрасывает исключение — throw std::system_error( std::error_code( errno, std::system_category() ), "getcontext() failed");
380 Ветка препроцессора — #if BOOST_OS_BSD_FREE
382   Записывает в record->uctx.uc_stack.ss_sp значение static_cast< char * >( stack_bottom)
383   Ветка препроцессора — #else
384     Записывает в record->uctx.uc_stack.ss_sp значение stack_bottom
387 Записывает в record->uctx.uc_stack.ss_size значение reinterpret_cast< uintptr_t >( storage) - reinterpret_cast< uintptr_t >( stack_bottom) - static_cast< uintptr_t >( 64)
389 Записывает в record->uctx.uc_link значение nullptr
390 Ветка препроцессора — #if BOOST_OS_MACOS
391   Объявляет — const auto integer = std::uint64_t(record);
392   Вызывает ::makecontext(&record->uctx, (void (*)()) & fiber_entry_func<capture_t>, 2, std::uint32_t((integer >> 32) & 0xFFFFFFFF), std::uint32_t(integer))
395   Ветка препроцессора — #else
396     Вызывает ::makecontext(&record->uctx, (void (*)()) & fiber_entry_func<capture_t>, 1, record)
399 Ветка препроцессора — #if defined(BOOST_USE_ASAN)
400   Записывает в record->stack_bottom значение record->uctx.uc_stack.ss_sp
401   Записывает в record->stack_size значение record->uctx.uc_stack.ss_size
403 Ветка препроцессора — #if defined (BOOST_USE_TSAN)
404   Записывает в record->tsan_fiber значение __tsan_create_fiber(0)
406 Возвращает record
```

<a id="sym-1633684"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 426 · function

```
boost::context::fiber::fiber(detail::fiber_activation_record * ptr)
```

AST · строки 426–428

```
426 Инициализирует — : ptr_{ ptr }
427 Пустое тело функции.
```

<a id="sym-1633685"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 431 · prototype

```
boost::context::fiber::fiber()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633686"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 434 · function

```
boost::context::fiber::fiber(Fn && fn)
```

AST · строки 434–443

```
434 Инициализирует — : fiber{ std::allocator_arg, #if defined(BOOST_USE_SEGMENTED_STACKS) segmented_stack(), #else fixedsize_stack(), #endif std::forward< Fn >( fn) }
442 Пустое тело функции.
```

<a id="sym-1633687"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 446 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 446–449

```
446 Инициализирует — : ptr_{ detail::create_fiber1< fiber >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
448 Пустое тело функции.
```

<a id="sym-1633688"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 452 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 452–455

```
452 Инициализирует — : ptr_{ detail::create_fiber2< fiber >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
454 Пустое тело функции.
```

<a id="sym-1633689"></a>

## boost::context::fiber::~fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 457 · function

```
boost::context::fiber::~fiber()
```

AST · строки 457–466

```
458 Если ( BOOST_UNLIKELY( nullptr != ptr_) && ! ptr_->main_ctx)
459   Если ( BOOST_LIKELY( ! ptr_->terminated) )
460     Записывает в ptr_->force_unwind значение true
461     Вызывает ptr_->resume()
462     Вызывает BOOST_ASSERT( ptr_->terminated)
464   Вызывает ptr_->deallocate()
```

<a id="sym-1633690"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 468 · prototype

```
boost::context::fiber::fiber(fiber const &)
```

Явное объявление · строки 468–468

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633691"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 469 · prototype

```
fiber & boost::context::fiber::operator =(fiber const &)
```

Явное объявление · строки 469–469

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633692"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 471 · function

```
boost::context::fiber::fiber(fiber && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 471–473

```
472 Вызывает swap( other)
```

<a id="sym-1633693"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 475 · function

```
fiber & boost::context::fiber::operator =(fiber && other)
```

Границы Ctags · строки 475–481

```
476 Если ( BOOST_LIKELY( this != & other) )
477   Объявляет — fiber tmp = std::move( other);
478   Вызывает swap( tmp)
480 Возвращает * this
```

<a id="sym-1633694"></a>

## boost::context::fiber::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 483 · function

```
fiber boost::context::fiber::resume()
```

AST · строки 483–497

```
484 Вызывает BOOST_ASSERT( nullptr != ptr_)
485 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
486   Объявляет — detail::fiber_activation_record * ptr = detail::exchange( ptr_, nullptr)->resume();
487   Ветка препроцессора — #else
488     Объявляет — detail::fiber_activation_record * ptr = std::exchange( ptr_, nullptr)->resume();
490 Если ( BOOST_UNLIKELY( detail::fiber_activation_record::current()->force_unwind) )
491   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
492 Иначе
492   Если ( BOOST_UNLIKELY( nullptr != detail::fiber_activation_record::current()->ontop) )
493     Записывает в ptr значение detail::fiber_activation_record::current()->ontop( ptr)
494     Записывает в detail::fiber_activation_record::current()->ontop значение nullptr
496 Возвращает { ptr }
```

<a id="sym-1633695"></a>

## boost::context::fiber::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 500 · function

```
fiber boost::context::fiber::resume_with(Fn && fn)
```

AST · строки 500–516

```
501 Вызывает BOOST_ASSERT( nullptr != ptr_)
502 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
503   Объявляет — detail::fiber_activation_record * ptr = detail::exchange( ptr_, nullptr)->resume_with< fiber >( std::forward< Fn >( fn) );
505   Ветка препроцессора — #else
506     Объявляет — detail::fiber_activation_record * ptr = std::exchange( ptr_, nullptr)->resume_with< fiber >( std::forward< Fn >( fn) );
509 Если ( BOOST_UNLIKELY( detail::fiber_activation_record::current()->force_unwind) )
510   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
511 Иначе
511   Если ( BOOST_UNLIKELY( nullptr != detail::fiber_activation_record::current()->ontop) )
512     Записывает в ptr значение detail::fiber_activation_record::current()->ontop( ptr)
513     Записывает в detail::fiber_activation_record::current()->ontop значение nullptr
515 Возвращает { ptr }
```

<a id="sym-1633696"></a>

## boost::context::fiber::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 518 · function

```
boost::context::fiber::operator bool() const
```

Границы Ctags · строки 518–520

```
519 Возвращает nullptr != ptr_ && ! ptr_->terminated
```

<a id="sym-1633697"></a>

## boost::context::fiber::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 522 · function

```
bool boost::context::fiber::operator !() const
```

AST · строки 522–524

```
523 Возвращает nullptr == ptr_ || ptr_->terminated
```

<a id="sym-1633698"></a>

## boost::context::fiber::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 526 · function

```
bool boost::context::fiber::operator <(fiber const & other) const
```

Результат определяет оператор < для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 526–528

```
527 Возвращает ptr_ < other.ptr_
```

<a id="sym-1633699"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 534 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 534–540

```
535 Если ( nullptr != other.ptr_)
536   Возвращает os << other.ptr_
537 Иначе
538   Возвращает os << "{not-a-context}"
```

<a id="sym-1633700"></a>

## boost::context::fiber::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 550 · function

```
void boost::context::fiber::swap(fiber & other)
```

Передаёт управление std::swap с аргументами  ptr_, other.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 550–552

```
551 Вызывает std::swap( ptr_, other.ptr_)
```

<a id="sym-1633701"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 559 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 559–565

```
560 Если ( nullptr != other.ptr_)
561   Возвращает os << other.ptr_
562 Иначе
563   Возвращает os << "{not-a-context}"
```

<a id="sym-1633702"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_ucontext.hpp, строка 570 · function

```
void boost::context::swap(fiber & l,fiber & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 570–572

```
571 Вызывает l.swap( r)
```

<a id="sym-1633703"></a>

## boost::context::detail::fiber_entry_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 58 · function

```
VOID WINAPI boost::context::detail::fiber_entry_func(LPVOID data)
```

AST · строки 58–63

```
59 Объявляет — Record * record = static_cast< Record * >( data);
60 Вызывает BOOST_ASSERT( nullptr != record)
62 Вызывает record->run()
```

<a id="sym-1633704"></a>

## boost::context::detail::fiber_activation_record::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 74 · prototype

```
fiber_activation_record * & boost::context::detail::fiber_activation_record::current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633705"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 78 · function

```
boost::context::detail::fiber_activation_record::fiber_activation_record()
```

AST · строки 78–94

```
79 Ветка препроцессора — #if ( _WIN32_WINNT > 0x0600)
80   Если ( ::IsThreadAFiber() )
81     Записывает в fiber значение ::GetCurrentFiber()
82   Иначе
83     Записывает в fiber значение ::ConvertThreadToFiber( nullptr)
85   Ветка препроцессора — #else
86     Записывает в fiber значение ::ConvertThreadToFiber( nullptr)
87     Если ( BOOST_UNLIKELY( nullptr == fiber) )
88       Вызывает BOOST_ASSERT( ERROR_ALREADY_FIBER == ::GetLastError())
89       Записывает в fiber значение ::GetCurrentFiber()
90       Вызывает BOOST_ASSERT( nullptr != fiber)
91       Вызывает BOOST_ASSERT( reinterpret_cast< LPVOID >( 0x1E00) != fiber)
```

<a id="sym-1633706"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 96 · function

```
boost::context::detail::fiber_activation_record::fiber_activation_record(stack_context sctx_)
```

AST · строки 96–99

```
96 Инициализирует — : sctx{ sctx_ }, main_ctx{ false }
98 Пустое тело функции.
```

<a id="sym-1633707"></a>

## boost::context::detail::fiber_activation_record::~fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 101 · function

```
boost::context::detail::fiber_activation_record::~fiber_activation_record()
```

AST · строки 101–107

```
102 Если ( BOOST_UNLIKELY( main_ctx) )
103   Вызывает ::ConvertFiberToThread()
104 Иначе
105   Вызывает ::DeleteFiber( fiber)
```

<a id="sym-1633708"></a>

## boost::context::detail::fiber_activation_record::fiber_activation_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 109 · prototype

```
boost::context::detail::fiber_activation_record::fiber_activation_record(fiber_activation_record const &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633709"></a>

## boost::context::detail::fiber_activation_record::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 110 · prototype

```
fiber_activation_record & boost::context::detail::fiber_activation_record::operator =(fiber_activation_record const &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633710"></a>

## boost::context::detail::fiber_activation_record::is_main_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 112 · function

```
bool boost::context::detail::fiber_activation_record::is_main_context() const
```

AST · строки 112–114

```
113 Возвращает main_ctx
```

<a id="sym-1633711"></a>

## boost::context::detail::fiber_activation_record::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 116 · function

```
fiber_activation_record * boost::context::detail::fiber_activation_record::resume()
```

AST · строки 116–129

```
117 Записывает в from значение current()
120 Записывает в current() значение this
123 Вызывает ::SwitchToFiber( fiber)
124 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
125   Возвращает detail::exchange( current()->from, nullptr)
126   Ветка препроцессора — #else
127     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633712"></a>

## boost::context::detail::fiber_activation_record::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 132 · function

```
fiber_activation_record * boost::context::detail::fiber_activation_record::resume_with(Fn && fn)
```

AST · строки 132–175

```
133 Записывает в from значение current()
137 Записывает в current() значение this
138 Ветка препроцессора — #if defined(BOOST_NO_CXX14_GENERIC_LAMBDAS)
139   Записывает в current()->ontop значение std::bind( [](typename std::decay< Fn >::type & fn, fiber_activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }, std::forward< Fn >( fn), std::placeholders::_1)
154   Ветка препроцессора — #else
155     Записывает в current()->ontop значение [fn=std::forward<Fn>(fn)](fiber_activation_record *& ptr){ Ctx c{ ptr }; c = fn( std::move( c) ); if ( ! c) { ptr = nullptr; } #if defined(BOOST_NO_CXX14_STD_EXCHANGE) return exchange( c.ptr_, nullptr); #else return std::exchange( c.ptr_, nullptr); #endif }
169 Вызывает ::SwitchToFiber( fiber)
170 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
171   Возвращает detail::exchange( current()->from, nullptr)
172   Ветка препроцессора — #else
173     Возвращает std::exchange( current()->from, nullptr)
```

<a id="sym-1633713"></a>

## boost::context::detail::fiber_activation_record::resume_with::__anon2dce2a9a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 140 · function

```
boost::context::detail::fiber_activation_record::resume_with::__anon2dce2a9a0102(typename std::decay< Fn >::type & fn, fiber_activation_record *& ptr)
```

Лямбда AST · строки 140–151

```
140 Захват лямбды — []
141 Объявляет — Ctx c{ ptr };
142 Записывает в c значение fn( std::move( c) )
143 Если ( ! c)
144   Записывает в ptr значение nullptr
146 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
147   Возвращает exchange( c.ptr_, nullptr)
148   Ветка препроцессора — #else
149     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633714"></a>

## boost::context::detail::fiber_activation_record::resume_with::__anon2dce2a9a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 155 · function

```
boost::context::detail::fiber_activation_record::resume_with::__anon2dce2a9a0202(fiber_activation_record *& ptr)
```

Лямбда AST · строки 155–166

```
155 Захват лямбды — [fn=std::forward<Fn>(fn)]
156 Объявляет — Ctx c{ ptr };
157 Записывает в c значение fn( std::move( c) )
158 Если ( ! c)
159   Записывает в ptr значение nullptr
161 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
162   Возвращает exchange( c.ptr_, nullptr)
163   Ветка препроцессора — #else
164     Возвращает std::exchange( c.ptr_, nullptr)
```

<a id="sym-1633715"></a>

## boost::context::detail::fiber_activation_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 177 · function

```
void boost::context::detail::fiber_activation_record::deallocate()
```

AST · строки 177–178

```
177 Пустое тело функции.
```

<a id="sym-1633716"></a>

## boost::context::detail::fiber_activation_record_initializer::fiber_activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 182 · prototype

```
boost::context::detail::fiber_activation_record_initializer::fiber_activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633717"></a>

## boost::context::detail::fiber_activation_record_initializer::~fiber_activation_record_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 183 · prototype

```
boost::context::detail::fiber_activation_record_initializer::~fiber_activation_record_initializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633718"></a>

## boost::context::detail::forced_unwind::forced_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 189 · function

```
boost::context::detail::forced_unwind::forced_unwind(fiber_activation_record * from_)
```

AST · строки 189–191

```
189 Инициализирует — : from{ from_ }
190 Пустое тело функции.
```

<a id="sym-1633719"></a>

## boost::context::detail::fiber_capture_record::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 200 · function

```
void boost::context::detail::fiber_capture_record::destroy(fiber_capture_record * p)
```

AST · строки 200–207

```
201 Объявляет — typename std::decay< StackAlloc >::type salloc = std::move( p->salloc_);
202 Объявляет — stack_context sctx = p->sctx;
204 Вызывает p->~fiber_capture_record()
206 Вызывает salloc.deallocate( sctx)
```

<a id="sym-1633720"></a>

## boost::context::detail::fiber_capture_record::fiber_capture_record

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 210 · function

```
boost::context::detail::fiber_capture_record::fiber_capture_record(stack_context sctx,StackAlloc && salloc,Fn && fn)
```

AST · строки 210–214

```
210 Инициализирует — : fiber_activation_record( sctx), salloc_( std::forward< StackAlloc >( salloc)), fn_( std::forward< Fn >( fn) )
213 Пустое тело функции.
```

<a id="sym-1633721"></a>

## boost::context::detail::fiber_capture_record::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 216 · function

```
void boost::context::detail::fiber_capture_record::deallocate()
```

AST · строки 216–219

```
217 Вызывает BOOST_ASSERT( main_ctx || ( ! main_ctx && terminated) )
218 Вызывает destroy( this)
```

<a id="sym-1633722"></a>

## boost::context::detail::fiber_capture_record::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 221 · function

```
void boost::context::detail::fiber_capture_record::run()
```

AST · строки 221–240

```
222 Объявляет — Ctx c{ from };
223 Защищённый блок — try
225   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
226     Записывает в c значение boost::context::detail::invoke( fn_, std::move( c) )
227     Ветка препроцессора — #else
228       Записывает в c значение std::invoke( fn_, std::move( c) )
230   Обработчик исключения — catch ( forced_unwind const& ex)
231     Записывает в c значение Ctx{ ex.from }
234 Записывает в from значение nullptr
235 Записывает в ontop значение nullptr
236 Записывает в terminated значение true
237 Записывает в force_unwind значение false
238 Вызывает std::move( c).resume()
239 Вызывает BOOST_ASSERT_MSG( false, "fiber already terminated")
```

<a id="sym-1633723"></a>

## boost::context::detail::create_fiber1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 244 · function

```
fiber_activation_record * boost::context::detail::create_fiber1(StackAlloc && salloc,Fn && fn)
```

AST · строки 244–259

```
245 Операция — typedef fiber_capture_record< Ctx, StackAlloc, Fn > capture_t;
247 Объявляет — auto sctx = salloc.allocate();
248 Вызывает BOOST_ASSERT( ( sizeof( capture_t) ) < sctx.size)
250 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
254 Объявляет — capture_t * record = new ( storage) capture_t{ sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
257 Записывает в record->fiber значение ::CreateFiber( sctx.size, & detail::fiber_entry_func< capture_t >, record)
258 Возвращает record
```

<a id="sym-1633724"></a>

## boost::context::detail::create_fiber2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 262 · function

```
fiber_activation_record * boost::context::detail::create_fiber2(preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 262–276

```
263 Операция — typedef fiber_capture_record< Ctx, StackAlloc, Fn > capture_t;
265 Вызывает BOOST_ASSERT( ( sizeof( capture_t) ) < palloc.size)
267 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( palloc.sp) - static_cast< uintptr_t >( sizeof( capture_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
271 Объявляет — capture_t * record = new ( storage) capture_t{ palloc.sctx, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) };
274 Записывает в record->fiber значение ::CreateFiber( palloc.sctx.size, & detail::fiber_entry_func< capture_t >, record)
275 Возвращает record
```

<a id="sym-1633725"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 295 · function

```
boost::context::fiber::fiber(detail::fiber_activation_record * ptr)
```

AST · строки 295–297

```
295 Инициализирует — : ptr_{ ptr }
296 Пустое тело функции.
```

<a id="sym-1633726"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 300 · prototype

```
boost::context::fiber::fiber()
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1633727"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 303 · function

```
boost::context::fiber::fiber(Fn && fn)
```

AST · строки 303–307

```
303 Инициализирует — : fiber{ std::allocator_arg, fixedsize_stack(), std::forward< Fn >( fn) }
306 Пустое тело функции.
```

<a id="sym-1633728"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 310 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,StackAlloc && salloc,Fn && fn)
```

AST · строки 310–313

```
310 Инициализирует — : ptr_{ detail::create_fiber1< fiber >( std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
312 Операция — ;
```

<a id="sym-1633729"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 316 · function

```
boost::context::fiber::fiber(std::allocator_arg_t,preallocated palloc,StackAlloc && salloc,Fn && fn)
```

AST · строки 316–319

```
316 Инициализирует — : ptr_{ detail::create_fiber2< fiber >( palloc, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn) ) }
318 Пустое тело функции.
```

<a id="sym-1633730"></a>

## boost::context::fiber::~fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 321 · function

```
boost::context::fiber::~fiber()
```

AST · строки 321–330

```
322 Если ( BOOST_UNLIKELY( nullptr != ptr_) && ! ptr_->main_ctx)
323   Если ( BOOST_LIKELY( ! ptr_->terminated) )
324     Записывает в ptr_->force_unwind значение true
325     Вызывает ptr_->resume()
326     Вызывает BOOST_ASSERT( ptr_->terminated)
328   Вызывает ptr_->deallocate()
```

<a id="sym-1633731"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 332 · prototype

```
boost::context::fiber::fiber(fiber const &)
```

Явное объявление · строки 332–332

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1633732"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 333 · prototype

```
fiber & boost::context::fiber::operator =(fiber const &)
```

Явное объявление · строки 333–333

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1633733"></a>

## boost::context::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 335 · function

```
boost::context::fiber::fiber(fiber && other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 335–337

```
336 Вызывает swap( other)
```

<a id="sym-1633734"></a>

## boost::context::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 339 · function

```
fiber & boost::context::fiber::operator =(fiber && other)
```

Границы Ctags · строки 339–345

```
340 Если ( BOOST_LIKELY( this != & other) )
341   Объявляет — fiber tmp = std::move( other);
342   Вызывает swap( tmp)
344 Возвращает * this
```

<a id="sym-1633735"></a>

## boost::context::fiber::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 347 · function

```
fiber boost::context::fiber::resume()
```

AST · строки 347–361

```
348 Вызывает BOOST_ASSERT( nullptr != ptr_)
349 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
350   Объявляет — detail::fiber_activation_record * ptr = detail::exchange( ptr_, nullptr)->resume();
351   Ветка препроцессора — #else
352     Объявляет — detail::fiber_activation_record * ptr = std::exchange( ptr_, nullptr)->resume();
354 Если ( BOOST_UNLIKELY( detail::fiber_activation_record::current()->force_unwind) )
355   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
356 Иначе
356   Если ( BOOST_UNLIKELY( nullptr != detail::fiber_activation_record::current()->ontop) )
357     Записывает в ptr значение detail::fiber_activation_record::current()->ontop( ptr)
358     Записывает в detail::fiber_activation_record::current()->ontop значение nullptr
360 Возвращает { ptr }
```

<a id="sym-1633736"></a>

## boost::context::fiber::resume_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 364 · function

```
fiber boost::context::fiber::resume_with(Fn && fn)
```

AST · строки 364–380

```
365 Вызывает BOOST_ASSERT( nullptr != ptr_)
366 Ветка препроцессора — #if defined(BOOST_NO_CXX14_STD_EXCHANGE)
367   Объявляет — detail::fiber_activation_record * ptr = detail::exchange( ptr_, nullptr)->resume_with< fiber >( std::forward< Fn >( fn) );
369   Ветка препроцессора — #else
370     Объявляет — detail::fiber_activation_record * ptr = std::exchange( ptr_, nullptr)->resume_with< fiber >( std::forward< Fn >( fn) );
373 Если ( BOOST_UNLIKELY( detail::fiber_activation_record::current()->force_unwind) )
374   Выбрасывает исключение — throw detail::forced_unwind{ ptr};
375 Иначе
375   Если ( BOOST_UNLIKELY( nullptr != detail::fiber_activation_record::current()->ontop) )
376     Записывает в ptr значение detail::fiber_activation_record::current()->ontop( ptr)
377     Записывает в detail::fiber_activation_record::current()->ontop значение nullptr
379 Возвращает { ptr }
```

<a id="sym-1633737"></a>

## boost::context::fiber::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 382 · function

```
boost::context::fiber::operator bool() const
```

Границы Ctags · строки 382–384

```
383 Возвращает nullptr != ptr_ && ! ptr_->terminated
```

<a id="sym-1633738"></a>

## boost::context::fiber::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 386 · function

```
bool boost::context::fiber::operator !() const
```

AST · строки 386–388

```
387 Возвращает nullptr == ptr_ || ptr_->terminated
```

<a id="sym-1633739"></a>

## boost::context::fiber::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 390 · function

```
bool boost::context::fiber::operator <(fiber const & other) const
```

Результат определяет оператор < для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 390–392

```
391 Возвращает ptr_ < other.ptr_
```

<a id="sym-1633740"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 398 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 398–404

```
399 Если ( nullptr != other.ptr_)
400   Возвращает os << other.ptr_
401 Иначе
402   Возвращает os << "{not-a-context}"
```

<a id="sym-1633741"></a>

## boost::context::fiber::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 414 · function

```
void boost::context::fiber::swap(fiber & other)
```

Передаёт управление std::swap с аргументами  ptr_, other.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 414–416

```
415 Вызывает std::swap( ptr_, other.ptr_)
```

<a id="sym-1633742"></a>

## boost::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 423 · function

```
std::basic_ostream<charT,traitsT> & boost::context::operator <<(std::basic_ostream<charT,traitsT> & os,fiber const & other)
```

AST · строки 423–429

```
424 Если ( nullptr != other.ptr_)
425   Возвращает os << other.ptr_
426 Иначе
427   Возвращает os << "{not-a-context}"
```

<a id="sym-1633743"></a>

## boost::context::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fiber_winfib.hpp, строка 434 · function

```
void boost::context::swap(fiber & l,fiber & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 434–436

```
435 Вызывает l.swap( r)
```

<a id="sym-1633744"></a>

## boost::context::basic_fixedsize_stack::basic_fixedsize_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fixedsize_stack.hpp, строка 46 · function

```
boost::context::basic_fixedsize_stack::basic_fixedsize_stack(std::size_t size=traits_type::default_size ())
```

AST · строки 46–48

```
46 Инициализирует — : size_( size)
47 Пустое тело функции.
```

<a id="sym-1633745"></a>

## boost::context::basic_fixedsize_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fixedsize_stack.hpp, строка 50 · function

```
stack_context boost::context::basic_fixedsize_stack::allocate()
```

AST · строки 50–69

```
51 Ветка препроцессора — #if defined(BOOST_CONTEXT_USE_MAP_STACK)
52   Объявляет — void * vp = ::mmap( 0, size_, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_STACK, -1, 0);
53   Если ( vp == MAP_FAILED)
54     Выбрасывает исключение — throw std::bad_alloc();
56   Ветка препроцессора — #else
57     Объявляет — void * vp = std::malloc( size_);
58     Если ( ! vp)
59       Выбрасывает исключение — throw std::bad_alloc();
62 Объявляет — stack_context sctx;
63 Записывает в sctx.size значение size_
64 Записывает в sctx.sp значение static_cast< char * >( vp) + sctx.size
65 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
66   Записывает в sctx.valgrind_stack_id значение VALGRIND_STACK_REGISTER( sctx.sp, vp)
68 Возвращает sctx
```

<a id="sym-1633746"></a>

## boost::context::basic_fixedsize_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/fixedsize_stack.hpp, строка 71 · function

```
void boost::context::basic_fixedsize_stack::deallocate(stack_context & sctx)
```

AST · строки 71–83

```
72 Вызывает BOOST_ASSERT( sctx.sp)
74 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
75   Вызывает VALGRIND_STACK_DEREGISTER( sctx.valgrind_stack_id)
77 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
78 Ветка препроцессора — #if defined(BOOST_CONTEXT_USE_MAP_STACK)
79   Вызывает ::munmap( vp, sctx.size)
80   Ветка препроцессора — #else
81     Вызывает std::free( vp)
```

<a id="sym-1633747"></a>

## boost::context::detail::map_stack_allocator::malloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 49 · function

```
char * boost::context::detail::map_stack_allocator::malloc(const size_type bytes)
```

AST · строки 49–59

```
50 Объявляет — void * block;
51 Если ( ::posix_memalign( &block, traitsT::page_size(), bytes) != 0)
52   Возвращает 0
54 Если ( mmap( block, bytes, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_FIXED | MAP_STACK, -1, 0) == MAP_FAILED)
55   Вызывает std::free( block)
56   Возвращает 0
58 Возвращает reinterpret_cast< char * >( block)
```

<a id="sym-1633748"></a>

## boost::context::detail::map_stack_allocator::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 60 · function

```
void boost::context::detail::map_stack_allocator::free(char * const block)
```

Передаёт управление std::free с аргументами  block. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает std::free( block)
```

<a id="sym-1633749"></a>

## boost::context::basic_pooled_fixedsize_stack::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 81 · function

```
boost::context::basic_pooled_fixedsize_stack::storage::storage(std::size_t stack_size,std::size_t next_size,std::size_t max_size)
```

AST · строки 81–86

```
81 Инициализирует — : use_count_( 0), stack_size_( stack_size), storage_( stack_size, next_size, max_size)
85 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= stack_size_) )
```

<a id="sym-1633750"></a>

## boost::context::basic_pooled_fixedsize_stack::storage::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 88 · function

```
stack_context boost::context::basic_pooled_fixedsize_stack::storage::allocate()
```

AST · строки 88–100

```
89 Объявляет — void * vp = storage_.malloc();
90 Если ( ! vp)
91   Выбрасывает исключение — throw std::bad_alloc();
93 Объявляет — stack_context sctx;
94 Записывает в sctx.size значение stack_size_
95 Записывает в sctx.sp значение static_cast< char * >( vp) + sctx.size
96 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
97   Записывает в sctx.valgrind_stack_id значение VALGRIND_STACK_REGISTER( sctx.sp, vp)
99 Возвращает sctx
```

<a id="sym-1633751"></a>

## boost::context::basic_pooled_fixedsize_stack::storage::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 102 · function

```
void boost::context::basic_pooled_fixedsize_stack::storage::deallocate(stack_context & sctx)
```

AST · строки 102–111

```
103 Вызывает BOOST_ASSERT( sctx.sp)
104 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= sctx.size) )
106 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
107   Вызывает VALGRIND_STACK_DEREGISTER( sctx.valgrind_stack_id)
109 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
110 Вызывает storage_.free( vp)
```

<a id="sym-1633752"></a>

## boost::context::basic_pooled_fixedsize_stack::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 113 · function

```
void boost::context::basic_pooled_fixedsize_stack::intrusive_ptr_add_ref(storage * s)
```

AST · строки 113–115

```
114 Операция — ++s->use_count_
```

<a id="sym-1633753"></a>

## boost::context::basic_pooled_fixedsize_stack::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 117 · function

```
void boost::context::basic_pooled_fixedsize_stack::intrusive_ptr_release(storage * s)
```

AST · строки 117–121

```
118 Если ( 0 == --s->use_count_)
119   Операция — delete s
```

<a id="sym-1633754"></a>

## boost::context::basic_pooled_fixedsize_stack::basic_pooled_fixedsize_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 129 · function

```
boost::context::basic_pooled_fixedsize_stack::basic_pooled_fixedsize_stack(std::size_t stack_size=traits_type::default_size (),std::size_t next_size=32,std::size_t max_size=0)
```

AST · строки 129–133

```
131 Инициализирует — : storage_( new storage( stack_size, next_size, max_size) )
132 Пустое тело функции.
```

<a id="sym-1633755"></a>

## boost::context::basic_pooled_fixedsize_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 135 · function

```
stack_context boost::context::basic_pooled_fixedsize_stack::allocate()
```

Возвращает результат storage_->allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает storage_->allocate()
```

<a id="sym-1633756"></a>

## boost::context::basic_pooled_fixedsize_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/pooled_fixedsize_stack.hpp, строка 139 · function

```
void boost::context::basic_pooled_fixedsize_stack::deallocate(stack_context & sctx)
```

Передаёт управление storage_->deallocate с аргументами  sctx. Сам вызов записан как отдельная инструкция.

AST · строки 139–141

```
140 Вызывает storage_->deallocate( sctx)
```

<a id="sym-1633757"></a>

## boost::context::basic_protected_fixedsize_stack::basic_protected_fixedsize_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/protected_fixedsize_stack.hpp, строка 48 · function

```
boost::context::basic_protected_fixedsize_stack::basic_protected_fixedsize_stack(std::size_t size=traits_type::default_size ())
```

AST · строки 48–50

```
48 Инициализирует — : size_( size)
49 Пустое тело функции.
```

<a id="sym-1633758"></a>

## boost::context::basic_protected_fixedsize_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/protected_fixedsize_stack.hpp, строка 52 · function

```
stack_context boost::context::basic_protected_fixedsize_stack::allocate()
```

AST · строки 52–79

```
54 Объявляет — const std::size_t pages = (size_ + traits_type::page_size() - 1) / traits_type::page_size();
56 Объявляет — const std::size_t size__ = ( pages + 1) * traits_type::page_size();
58 Ветка препроцессора — #if defined(BOOST_CONTEXT_USE_MAP_STACK)
59   Объявляет — void * vp = ::mmap( 0, size__, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_STACK, -1, 0);
60   Ветка препроцессора — #elif defined(MAP_ANON)
61     Объявляет — void * vp = ::mmap( 0, size__, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
62     Ветка препроцессора — #else
63       Объявляет — void * vp = ::mmap( 0, size__, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
65 Если ( MAP_FAILED == vp)
65   Выбрасывает исключение — throw std::bad_alloc();
68 Объявляет — const int result( ::mprotect( vp, traits_type::page_size(), PROT_NONE) );
69 Вызывает boost::ignore_unused(result)
70 Вызывает BOOST_ASSERT( 0 == result)
72 Объявляет — stack_context sctx;
73 Записывает в sctx.size значение size__
74 Записывает в sctx.sp значение static_cast< char * >( vp) + sctx.size
75 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
76   Записывает в sctx.valgrind_stack_id значение VALGRIND_STACK_REGISTER( sctx.sp, vp)
78 Возвращает sctx
```

<a id="sym-1633759"></a>

## boost::context::basic_protected_fixedsize_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/protected_fixedsize_stack.hpp, строка 81 · function

```
void boost::context::basic_protected_fixedsize_stack::deallocate(stack_context & sctx)
```

AST · строки 81–91

```
82 Вызывает BOOST_ASSERT( sctx.sp)
84 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
85   Вызывает VALGRIND_STACK_DEREGISTER( sctx.valgrind_stack_id)
88 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
90 Вызывает ::munmap( vp, sctx.size)
```

<a id="sym-1633760"></a>

## __splitstack_makecontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 25 · prototype

```
void * __splitstack_makecontext(std::size_t,void * [BOOST_CONTEXT_SEGMENTS],std::size_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633761"></a>

## __splitstack_releasecontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 29 · prototype

```
void __splitstack_releasecontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1633762"></a>

## __splitstack_resetcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 31 · prototype

```
void __splitstack_resetcontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1633763"></a>

## __splitstack_block_signals_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 33 · prototype

```
void __splitstack_block_signals_context(void * [BOOST_CONTEXT_SEGMENTS],int * new_value,int * old_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633764"></a>

## boost::context::basic_segmented_stack::basic_segmented_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 48 · function

```
boost::context::basic_segmented_stack::basic_segmented_stack(std::size_t size=traits_type::default_size ())
```

AST · строки 48–50

```
48 Инициализирует — : size_( size)
49 Пустое тело функции.
```

<a id="sym-1633765"></a>

## boost::context::basic_segmented_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 52 · function

```
stack_context boost::context::basic_segmented_stack::allocate()
```

AST · строки 52–64

```
53 Объявляет — stack_context sctx;
54 Объявляет — void * vp = __splitstack_makecontext( size_, sctx.segments_ctx, & sctx.size);
55 Если ( ! vp)
55   Выбрасывает исключение — throw std::bad_alloc();
58 Записывает в sctx.sp значение static_cast< char * >( vp) + sctx.size
60 Объявляет — int off = 0;
61 Вызывает __splitstack_block_signals_context( sctx.segments_ctx, & off, 0)
63 Возвращает sctx
```

<a id="sym-1633766"></a>

## boost::context::basic_segmented_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/posix/segmented_stack.hpp, строка 66 · function

```
void boost::context::basic_segmented_stack::deallocate(stack_context & sctx)
```

Передаёт управление __splitstack_releasecontext с аргументами  sctx.segments_ctx. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает __splitstack_releasecontext( sctx.segments_ctx)
```

<a id="sym-1633767"></a>

## boost::context::preallocated::preallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/preallocated.hpp, строка 28 · function

```
boost::context::preallocated::preallocated(void * sp_,std::size_t size_,stack_context sctx_)
```

AST · строки 28–30

```
28 Инициализирует — : sp( sp_), size( size_), sctx( sctx_)
29 Пустое тело функции.
```

<a id="sym-1633768"></a>

## boost::context::stack_traits::is_unbounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/stack_traits.hpp, строка 25 · prototype

```
bool boost::context::stack_traits::is_unbounded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633769"></a>

## boost::context::stack_traits::page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/stack_traits.hpp, строка 27 · prototype

```
std::size_t boost::context::stack_traits::page_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633770"></a>

## boost::context::stack_traits::default_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/stack_traits.hpp, строка 29 · prototype

```
std::size_t boost::context::stack_traits::default_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633771"></a>

## boost::context::stack_traits::minimum_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/stack_traits.hpp, строка 31 · prototype

```
std::size_t boost::context::stack_traits::minimum_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633772"></a>

## boost::context::stack_traits::maximum_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/stack_traits.hpp, строка 33 · prototype

```
std::size_t boost::context::stack_traits::maximum_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633773"></a>

## boost::context::basic_protected_fixedsize_stack::basic_protected_fixedsize_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/windows/protected_fixedsize_stack.hpp, строка 41 · function

```
boost::context::basic_protected_fixedsize_stack::basic_protected_fixedsize_stack(std::size_t size=traits_type::default_size ())
```

AST · строки 41–43

```
41 Инициализирует — : size_( size)
42 Пустое тело функции.
```

<a id="sym-1633774"></a>

## boost::context::basic_protected_fixedsize_stack::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/windows/protected_fixedsize_stack.hpp, строка 45 · function

```
stack_context boost::context::basic_protected_fixedsize_stack::allocate()
```

AST · строки 45–64

```
47 Объявляет — const std::size_t pages = (size_ + traits_type::page_size() - 1) / traits_type::page_size();
49 Объявляет — const std::size_t size__ = ( pages + 1) * traits_type::page_size();
51 Объявляет — void * vp = ::VirtualAlloc( 0, size__, MEM_COMMIT, PAGE_READWRITE);
52 Если ( ! vp)
52   Выбрасывает исключение — throw std::bad_alloc();
54 Объявляет — DWORD old_options;
55 Объявляет — const BOOL result = ::VirtualProtect( vp, traits_type::page_size(), PAGE_READWRITE | PAGE_GUARD /*PAGE_NOACCESS*/, & old_options);
57 Вызывает boost::ignore_unused(result)
58 Вызывает BOOST_ASSERT( FALSE != result)
60 Объявляет — stack_context sctx;
61 Записывает в sctx.size значение size__
62 Записывает в sctx.sp значение static_cast< char * >( vp) + sctx.size
63 Возвращает sctx
```

<a id="sym-1633775"></a>

## boost::context::basic_protected_fixedsize_stack::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/context/windows/protected_fixedsize_stack.hpp, строка 66 · function

```
void boost::context::basic_protected_fixedsize_stack::deallocate(stack_context & sctx)
```

AST · строки 66–71

```
67 Вызывает BOOST_ASSERT( sctx.sp)
69 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
70 Вызывает ::VirtualFree( vp, 0, MEM_RELEASE)
```

<a id="sym-1633776"></a>

## boost::contract::call_if_statement::call_if_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 128 · function

```
boost::contract::call_if_statement::call_if_statement(Then f)
```

AST · строки 128–129

```
128 Инициализирует — : call_if_statement<true, Then, BOOST_CONTRACT_CALL_IF_RESULT_OF_(Then)>(f)
129 Пустое тело функции.
```

<a id="sym-1633777"></a>

## boost::contract::call_if_statement::call_if_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 161 · function

```
boost::contract::call_if_statement::call_if_statement(Then f)
```

AST · строки 161–162

```
161 Инициализирует — : r_(boost::make_shared<ThenResult>(f()))
162 Пустое тело функции.
```

<a id="sym-1633778"></a>

## boost::contract::call_if_statement::operator ThenResult

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 168 · function

```
boost::contract::call_if_statement::operator ThenResult() const
```

Границы Ctags · строки 168–168

```
168 Возвращает *r_
```

<a id="sym-1633779"></a>

## boost::contract::call_if_statement::else_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 185 · function

```
ThenResult boost::contract::call_if_statement::else_(Else const & f) const
```

Границы Ctags · строки 185–189

```
189 Возвращает *r_
```

<a id="sym-1633780"></a>

## boost::contract::call_if_statement::else_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 212 · function

```
call_if_statement<true,Then,ThenResult> boost::contract::call_if_statement::else_if_c(ElseIfThen const & f) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 212–217

```
217 Возвращает *this
```

<a id="sym-1633781"></a>

## boost::contract::call_if_statement::else_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 240 · function

```
call_if_statement<true,Then,ThenResult> boost::contract::call_if_statement::else_if(ElseIfThen const & f) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 240–245

```
245 Возвращает *this
```

<a id="sym-1633782"></a>

## boost::contract::call_if_statement::call_if_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 279 · function

```
boost::contract::call_if_statement::call_if_statement(Then f)
```

Передаёт управление f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–279

```
279 Вызывает f()
```

<a id="sym-1633783"></a>

## boost::contract::call_if_statement::else_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 295 · function

```
void boost::contract::call_if_statement::else_(Else const & f) const
```

Границы Ctags · строки 295–299

```
299 Пустое тело функции.
```

<a id="sym-1633784"></a>

## boost::contract::call_if_statement::else_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 322 · function

```
call_if_statement<true,Then,void> boost::contract::call_if_statement::else_if_c(ElseIfThen const & f) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 322–327

```
327 Возвращает *this
```

<a id="sym-1633785"></a>

## boost::contract::call_if_statement::else_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 350 · function

```
call_if_statement<true,Then,void> boost::contract::call_if_statement::else_if(ElseIfThen const & f) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 350–355

```
355 Возвращает *this
```

<a id="sym-1633786"></a>

## boost::contract::call_if_statement::call_if_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 392 · function

```
boost::contract::call_if_statement::call_if_statement(Then const & f)
```

Границы Ctags · строки 392–396

```
396 Пустое тело функции.
```

<a id="sym-1633787"></a>

## boost::contract::call_if_statement::else_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 426 · function

```
Else boost::contract::call_if_statement::else_(Else f) const
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает f()
```

<a id="sym-1633788"></a>

## boost::contract::call_if_statement::else_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 450 · function

```
call_if_statement<ElseIfPred,ElseIfThen> boost::contract::call_if_statement::else_if_c(ElseIfThen f) const
```

AST · строки 450–452

```
451 Возвращает call_if_statement<ElseIfPred, ElseIfThen>(f)
```

<a id="sym-1633789"></a>

## boost::contract::call_if_statement::else_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 476 · function

```
call_if_statement<ElseIfPred::value,ElseIfThen> boost::contract::call_if_statement::else_if(ElseIfThen f) const
```

AST · строки 476–479

```
478 Возвращает call_if_statement<ElseIfPred::value, ElseIfThen>(f)
```

<a id="sym-1633790"></a>

## boost::contract::call_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 525 · function

```
call_if_statement<Pred,Then> boost::contract::call_if_c(Then f)
```

AST · строки 525–527

```
526 Возвращает call_if_statement<Pred, Then>(f)
```

<a id="sym-1633791"></a>

## boost::contract::call_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 573 · function

```
call_if_statement<Pred::value,Then> boost::contract::call_if(Then f)
```

AST · строки 573–575

```
574 Возвращает call_if_statement<Pred::value, Then>(f)
```

<a id="sym-1633792"></a>

## boost::contract::condition_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 608 · prototype

```
bool boost::contract::condition_if_c(Then f,bool else_=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633793"></a>

## boost::contract::condition_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 615 · function

```
boost::enable_if_c<Pred,bool>::type boost::contract::condition_if_c(Then f,bool=true)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает f()
```

<a id="sym-1633794"></a>

## boost::contract::condition_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 619 · function

```
boost::disable_if_c<Pred,bool>::type boost::contract::condition_if_c(Then,bool else_=true)
```

AST · строки 619–619

```
619 Возвращает else_
```

<a id="sym-1633795"></a>

## boost::contract::condition_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/call_if.hpp, строка 649 · function

```
bool boost::contract::condition_if(Then f,bool else_=true)
```

AST · строки 649–651

```
650 Возвращает condition_if_c<Pred::value>(f, else_)
```

<a id="sym-1633796"></a>

## boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/check.hpp, строка 108 · function

```
check boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION(F const & f)
```

AST с фрагментами · строки 108–111

```
110 Вызывает BOOST_CONTRACT_DETAIL_CHECK({ f(); })
```

<a id="sym-1633797"></a>

## boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/check.hpp, строка 122 · function

```
check boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION(check const & other)
```

Границы Ctags · строки 122–129

```
129 Пустое тело функции.
```

<a id="sym-1633798"></a>

## boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/check.hpp, строка 159 · function

```
check boost::contract::check::BOOST_PREVENT_MACRO_SUBSTITUTION(specify_precondition_old_postcondition_except<VirtualResult> const & contract)
```

Границы Ctags · строки 159–346

```
346 Пустое тело функции.
```

<a id="sym-1633799"></a>

## boost::contract::check::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/check.hpp, строка 350 · prototype

```
check & boost::contract::check::operator =(check const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633800"></a>

## boost::contract::constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/constructor.hpp, строка 94 · function

```
specify_old_postcondition_except<> boost::contract::constructor(Class * obj)
```

AST · строки 94–104

```
96 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_CONSTRUCTORS) || \
99   Возвращает specify_old_postcondition_except<>( new boost::contract::detail::constructor<Class>(obj))
101   Ветка препроцессора — #else
102     Возвращает specify_old_postcondition_except<>()
```

<a id="sym-1633801"></a>

## boost::contract::access::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 93 · prototype

```
boost::contract::access::access()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633802"></a>

## boost::contract::access::~access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 94 · prototype

```
boost::contract::access::~access()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633803"></a>

## boost::contract::access::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 97 · prototype

```
boost::contract::access::access(access &)
```

Комментарий исходника

```
No boost::noncopyable to avoid its overhead when contracts disabled.
```

<a id="sym-1633804"></a>

## boost::contract::access::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 98 · prototype

```
access & boost::contract::access::operator =(access &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633805"></a>

## boost::contract::access::static_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 123 · function

```
void boost::contract::access::static_invariant()
```

Передаёт управление C::BOOST_CONTRACT_STATIC_INVARIANT_FUNC без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает C::BOOST_CONTRACT_STATIC_INVARIANT_FUNC()
```

<a id="sym-1633806"></a>

## boost::contract::access::static_invariant_addr::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 131 · function

```
func_ptr boost::contract::access::static_invariant_addr::apply()
```

Применяет унарный оператор & к C::BOOST_CONTRACT_STATIC_INVARIANT_FUNC и возвращает результат.

AST · строки 131–133

```
132 Возвращает &C::BOOST_CONTRACT_STATIC_INVARIANT_FUNC
```

<a id="sym-1633807"></a>

## boost::contract::access::cv_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 151 · function

```
void boost::contract::access::cv_invariant(C const volatile * obj)
```

AST · строки 151–154

```
152 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(obj)
153 Вызывает obj->BOOST_CONTRACT_INVARIANT_FUNC()
```

<a id="sym-1633808"></a>

## boost::contract::access::const_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/access.hpp, строка 157 · function

```
void boost::contract::access::const_invariant(C const * obj)
```

AST · строки 157–160

```
158 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(obj)
159 Вызывает obj->BOOST_CONTRACT_INVARIANT_FUNC()
```

<a id="sym-1633809"></a>

## boost::contract::constructor_precondition::constructor_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/constructor_precondition.hpp, строка 90 · function

```
boost::contract::constructor_precondition::constructor_precondition()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1633810"></a>

## boost::contract::constructor_precondition::constructor_precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/constructor_precondition.hpp, строка 106 · function

```
boost::contract::constructor_precondition::constructor_precondition(F const & f)
```

AST · строки 106–118

```
107 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_PRECONDITIONS
108   Защищённый блок — try
109     Ветка препроцессора — #ifndef BOOST_CONTRACT_ALL_DISABLE_NO_ASSERTION
110       Если (boost::contract::detail::checking::already())
110         Завершает вызов без значения
111       Ветка препроцессора — #ifndef BOOST_CONTRACT_PRECONDITIONS_DISABLE_NO_ASSERTION
112         Объявляет — boost::contract::detail::checking k;
115     Вызывает f()
116     Обработчик исключения — catch(...)
116       Вызывает precondition_failure(from_constructor)
```

<a id="sym-1633811"></a>

## boost::contract::bad_virtual_result_cast::bad_virtual_result_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 91 · prototype

```
boost::contract::bad_virtual_result_cast::bad_virtual_result_cast(char const * from_type_name,char const * to_type_name)
```

Комментарий исходника

```
Construct this object with the name of the from- and to- result types.

@param from_type_name Name of the from-type (source of the cast).
@param to_type_name Name of the to-type (destination of the cast).
```

<a id="sym-1633812"></a>

## boost::contract::bad_virtual_result_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 107 · prototype

```
char const * boost::contract::bad_virtual_result_cast::what() const
```

Комментарий исходника

```
Description for this error (containing both from- and to- type names).

@b Throws: This is declared @c noexcept (or @c throw() before C++11).
```

<a id="sym-1633813"></a>

## boost::contract::assertion_failure::assertion_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 154 · prototype

```
boost::contract::assertion_failure::assertion_failure(char const * file="",unsigned long line=0,char const * code="")
```

Комментарий исходника

```
Construct this object with file name, line number, and source code text of
an assertion condition (all optional).

This constructor can also be used to specify no information (default
constructor), or to specify only file name and line number but not source
code text (because of the parameter default values).

@param file Name of the file containing the assertion (usually set using
<c>__FILE__</c>).
@param line Number of the line containing the assertion (usually set using
<c>__LINE__</c>).
@param code Text listing the source code of the assertion condition.
```

<a id="sym-1633814"></a>

## boost::contract::assertion_failure::assertion_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 162 · prototype

```
boost::contract::assertion_failure::assertion_failure(char const * code)
```

Комментарий исходника

```
Construct this object only with the source code text of the assertion
condition.
@param code Text listing the source code of the assertion condition.
```

<a id="sym-1633815"></a>

## boost::contract::assertion_failure::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 183 · prototype

```
char const * boost::contract::assertion_failure::what() const
```

Комментарий исходника

```
String describing the failed assertion.

@b Throws: This is declared @c noexcept (or @c throw() before C++11).

@return A string formatted similarly to the following:
<c>assertion "`code()`" failed: file "`file()`", line \`line()\`</c>
(where `` indicate execution quotes).
File, line, and code will be omitted from this string if they were
not specified when constructing this object.
```

<a id="sym-1633816"></a>

## boost::contract::assertion_failure::file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 192 · prototype

```
char const * boost::contract::assertion_failure::file() const
```

Комментарий исходника

```
Name of the file containing the assertion.

@return File name as specified at construction (or @c "" if no file was
specified).
```

<a id="sym-1633817"></a>

## boost::contract::assertion_failure::line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 200 · prototype

```
unsigned long boost::contract::assertion_failure::line() const
```

Комментарий исходника

```
Number of the line containing the assertion.

@return Line number as specified at construction (or @c 0 if no line number
was specified).
```

<a id="sym-1633818"></a>

## boost::contract::assertion_failure::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 208 · prototype

```
char const * boost::contract::assertion_failure::code() const
```

Комментарий исходника

```
Text listing the source code of the assertion condition.

@return Assertion condition source code as specified at construction (or
@c "" if no source code text was specified).
```

<a id="sym-1633819"></a>

## boost::contract::assertion_failure::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 212 · prototype

```
void boost::contract::assertion_failure::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 54](symbols-1634.md#sym-1633958) · [строка 59](symbols-1634.md#sym-1633959)

<a id="sym-1633820"></a>

## boost::contract::exception_::set_check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 280 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC failure_handler const & boost::contract::exception_::set_check_failure_unlocked(failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 154](symbols-1634.md#sym-1633969)

<a id="sym-1633821"></a>

## boost::contract::exception_::set_check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 283 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC failure_handler const & boost::contract::exception_::set_check_failure_locked(failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633822"></a>

## boost::contract::exception_::get_check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 287 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC failure_handler boost::contract::exception_::get_check_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1634.md#sym-1633971)

<a id="sym-1633823"></a>

## boost::contract::exception_::get_check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 289 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC failure_handler boost::contract::exception_::get_check_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633824"></a>

## boost::contract::exception_::check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 292 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::check_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 176](symbols-1634.md#sym-1633973)

<a id="sym-1633825"></a>

## boost::contract::exception_::check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 294 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::check_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633826"></a>

## boost::contract::exception_::set_pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 299 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_pre_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 204](symbols-1634.md#sym-1633975)

<a id="sym-1633827"></a>

## boost::contract::exception_::set_pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 302 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_pre_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633828"></a>

## boost::contract::exception_::get_pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 306 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_pre_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 215](symbols-1634.md#sym-1633977)

<a id="sym-1633829"></a>

## boost::contract::exception_::get_pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 308 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_pre_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633830"></a>

## boost::contract::exception_::pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 311 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::pre_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 226](symbols-1634.md#sym-1633979)

<a id="sym-1633831"></a>

## boost::contract::exception_::pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 313 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::pre_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633832"></a>

## boost::contract::exception_::set_post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 318 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_post_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1634.md#sym-1633981)

<a id="sym-1633833"></a>

## boost::contract::exception_::set_post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 321 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_post_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633834"></a>

## boost::contract::exception_::get_post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 325 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_post_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 265](symbols-1634.md#sym-1633983)

<a id="sym-1633835"></a>

## boost::contract::exception_::get_post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 327 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_post_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633836"></a>

## boost::contract::exception_::post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 330 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::post_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 276](symbols-1634.md#sym-1633985)

<a id="sym-1633837"></a>

## boost::contract::exception_::post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 332 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::post_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633838"></a>

## boost::contract::exception_::set_except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 337 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_except_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 304](symbols-1634.md#sym-1633987)

<a id="sym-1633839"></a>

## boost::contract::exception_::set_except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 340 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_except_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633840"></a>

## boost::contract::exception_::get_except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 344 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_except_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 316](symbols-1634.md#sym-1633989)

<a id="sym-1633841"></a>

## boost::contract::exception_::get_except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 347 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_except_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633842"></a>

## boost::contract::exception_::except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 350 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::except_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 327](symbols-1634.md#sym-1633991)

<a id="sym-1633843"></a>

## boost::contract::exception_::except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 352 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::except_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633844"></a>

## boost::contract::exception_::set_old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 357 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_old_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 355](symbols-1634.md#sym-1633993)

<a id="sym-1633845"></a>

## boost::contract::exception_::set_old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 360 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_old_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633846"></a>

## boost::contract::exception_::get_old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 364 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_old_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 366](symbols-1634.md#sym-1633995)

<a id="sym-1633847"></a>

## boost::contract::exception_::get_old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 366 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_old_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633848"></a>

## boost::contract::exception_::old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 369 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::old_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 377](symbols-1634.md#sym-1633997)

<a id="sym-1633849"></a>

## boost::contract::exception_::old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 371 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::old_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633850"></a>

## boost::contract::exception_::set_entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 376 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_entry_inv_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 405](symbols-1634.md#sym-1633999)

<a id="sym-1633851"></a>

## boost::contract::exception_::set_entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 379 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_entry_inv_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633852"></a>

## boost::contract::exception_::get_entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 383 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_entry_inv_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 418](symbols-1635.md#sym-1634001)

<a id="sym-1633853"></a>

## boost::contract::exception_::get_entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 386 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_entry_inv_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633854"></a>

## boost::contract::exception_::entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 390 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::entry_inv_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-1635.md#sym-1634003)

<a id="sym-1633855"></a>

## boost::contract::exception_::entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 392 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::entry_inv_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633856"></a>

## boost::contract::exception_::set_exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 397 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_exit_inv_failure_unlocked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 457](symbols-1635.md#sym-1634005)

<a id="sym-1633857"></a>

## boost::contract::exception_::set_exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 400 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::exception_::set_exit_inv_failure_locked(from_failure_handler const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633858"></a>

## boost::contract::exception_::get_exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 404 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_exit_inv_failure_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 470](symbols-1635.md#sym-1634007)

<a id="sym-1633859"></a>

## boost::contract::exception_::get_exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 407 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler boost::contract::exception_::get_exit_inv_failure_locked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1633860"></a>

## boost::contract::exception_::exit_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 411 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::exit_inv_failure_unlocked(from where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 481](symbols-1635.md#sym-1634009)

<a id="sym-1633861"></a>

## boost::contract::exception_::exit_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 413 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC void boost::contract::exception_::exit_inv_failure_locked(from where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633862"></a>

## boost::contract::set_check_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 449 · function

```
failure_handler const & boost::contract::set_check_failure(failure_handler const & f)
```

Границы Ctags · строки 449–456

```
451 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
452   Возвращает exception_::set_check_failure_locked(f)
453   Ветка препроцессора — #else
454     Возвращает exception_::set_check_failure_unlocked(f)
```

<a id="sym-1633863"></a>

## boost::contract::get_check_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 470 · function

```
failure_handler boost::contract::get_check_failure()
```

Границы Ctags · строки 470–477

```
472 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
473   Возвращает exception_::get_check_failure_locked()
474   Ветка препроцессора — #else
475     Возвращает exception_::get_check_failure_unlocked()
```

<a id="sym-1633864"></a>

## boost::contract::check_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 491 · function

```
void boost::contract::check_failure()
```

AST · строки 491–497

```
492 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
493   Вызывает exception_::check_failure_locked()
494   Ветка препроцессора — #else
495     Вызывает exception_::check_failure_unlocked()
```

<a id="sym-1633865"></a>

## boost::contract::set_precondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 514 · function

```
from_failure_handler const & boost::contract::set_precondition_failure(from_failure_handler const & f)
```

Границы Ctags · строки 514–521

```
516 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
517   Возвращает exception_::set_pre_failure_locked(f)
518   Ветка препроцессора — #else
519     Возвращает exception_::set_pre_failure_unlocked(f)
```

<a id="sym-1633866"></a>

## boost::contract::get_precondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 535 · function

```
from_failure_handler boost::contract::get_precondition_failure()
```

Границы Ctags · строки 535–542

```
537 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
538   Возвращает exception_::get_pre_failure_locked()
539   Ветка препроцессора — #else
540     Возвращает exception_::get_pre_failure_unlocked()
```

<a id="sym-1633867"></a>

## boost::contract::precondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 560 · function

```
void boost::contract::precondition_failure(from where)
```

AST · строки 560–566

```
561 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
562   Вызывает exception_::pre_failure_locked(where)
563   Ветка препроцессора — #else
564     Вызывает exception_::pre_failure_unlocked(where)
```

<a id="sym-1633868"></a>

## boost::contract::set_postcondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 583 · function

```
from_failure_handler const & boost::contract::set_postcondition_failure(from_failure_handler const & f)
```

Границы Ctags · строки 583–591

```
586 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
587   Возвращает exception_::set_post_failure_locked(f)
588   Ветка препроцессора — #else
589     Возвращает exception_::set_post_failure_unlocked(f)
```

<a id="sym-1633869"></a>

## boost::contract::get_postcondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 605 · function

```
from_failure_handler boost::contract::get_postcondition_failure()
```

Границы Ctags · строки 605–612

```
607 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
608   Возвращает exception_::get_post_failure_locked()
609   Ветка препроцессора — #else
610     Возвращает exception_::get_post_failure_unlocked()
```

<a id="sym-1633870"></a>

## boost::contract::postcondition_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 630 · function

```
void boost::contract::postcondition_failure(from where)
```

AST · строки 630–636

```
631 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
632   Вызывает exception_::post_failure_locked(where)
633   Ветка препроцессора — #else
634     Вызывает exception_::post_failure_unlocked(where)
```

<a id="sym-1633871"></a>

## boost::contract::set_except_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 653 · function

```
from_failure_handler const & boost::contract::set_except_failure(from_failure_handler const & f)
```

Границы Ctags · строки 653–660

```
655 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
656   Возвращает exception_::set_except_failure_locked(f)
657   Ветка препроцессора — #else
658     Возвращает exception_::set_except_failure_unlocked(f)
```

<a id="sym-1633872"></a>

## boost::contract::get_except_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 674 · function

```
from_failure_handler boost::contract::get_except_failure()
```

Границы Ctags · строки 674–681

```
676 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
677   Возвращает exception_::get_except_failure_locked()
678   Ветка препроцессора — #else
679     Возвращает exception_::get_except_failure_unlocked()
```

<a id="sym-1633873"></a>

## boost::contract::except_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 703 · function

```
void boost::contract::except_failure(from where)
```

AST · строки 703–709

```
704 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
705   Вызывает exception_::except_failure_locked(where)
706   Ветка препроцессора — #else
707     Вызывает exception_::except_failure_unlocked(where)
```

<a id="sym-1633874"></a>

## boost::contract::set_old_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 726 · function

```
from_failure_handler const & boost::contract::set_old_failure(from_failure_handler const & f)
```

Границы Ctags · строки 726–733

```
728 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
729   Возвращает exception_::set_old_failure_locked(f)
730   Ветка препроцессора — #else
731     Возвращает exception_::set_old_failure_unlocked(f)
```

<a id="sym-1633875"></a>

## boost::contract::get_old_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 747 · function

```
from_failure_handler boost::contract::get_old_failure()
```

Границы Ctags · строки 747–754

```
749 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
750   Возвращает exception_::get_old_failure_locked()
751   Ветка препроцессора — #else
752     Возвращает exception_::get_old_failure_unlocked()
```

<a id="sym-1633876"></a>

## boost::contract::old_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 772 · function

```
void boost::contract::old_failure(from where)
```

AST · строки 772–778

```
773 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
774   Вызывает exception_::old_failure_locked(where)
775   Ветка препроцессора — #else
776     Вызывает exception_::old_failure_unlocked(where)
```

<a id="sym-1633877"></a>

## boost::contract::set_entry_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 797 · function

```
from_failure_handler const & boost::contract::set_entry_invariant_failure(from_failure_handler const & f)
```

Границы Ctags · строки 797–805

```
800 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
801   Возвращает exception_::set_entry_inv_failure_locked(f)
802   Ветка препроцессора — #else
803     Возвращает exception_::set_entry_inv_failure_unlocked(f)
```

<a id="sym-1633878"></a>

## boost::contract::get_entry_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 821 · function

```
from_failure_handler boost::contract::get_entry_invariant_failure()
```

Границы Ctags · строки 821–828

```
823 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
824   Возвращает exception_::get_entry_inv_failure_locked()
825   Ветка препроцессора — #else
826     Возвращает exception_::get_entry_inv_failure_unlocked()
```

<a id="sym-1633879"></a>

## boost::contract::entry_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 848 · function

```
void boost::contract::entry_invariant_failure(from where)
```

AST · строки 848–854

```
849 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
850   Возвращает exception_::entry_inv_failure_locked(where)
851   Ветка препроцессора — #else
852     Возвращает exception_::entry_inv_failure_unlocked(where)
```

<a id="sym-1633880"></a>

## boost::contract::set_exit_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 873 · function

```
from_failure_handler const & boost::contract::set_exit_invariant_failure(from_failure_handler const & f)
```

Границы Ctags · строки 873–881

```
876 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
877   Возвращает exception_::set_exit_inv_failure_locked(f)
878   Ветка препроцессора — #else
879     Возвращает exception_::set_exit_inv_failure_unlocked(f)
```

<a id="sym-1633881"></a>

## boost::contract::get_exit_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 897 · function

```
from_failure_handler boost::contract::get_exit_invariant_failure()
```

Границы Ctags · строки 897–904

```
899 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
900   Возвращает exception_::get_exit_inv_failure_locked()
901   Ветка препроцессора — #else
902     Возвращает exception_::get_exit_inv_failure_unlocked()
```

<a id="sym-1633882"></a>

## boost::contract::exit_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 924 · function

```
void boost::contract::exit_invariant_failure(from where)
```

AST · строки 924–930

```
925 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
926   Вызывает exception_::exit_inv_failure_locked(where)
927   Ветка препроцессора — #else
928     Вызывает exception_::exit_inv_failure_unlocked(where)
```

<a id="sym-1633883"></a>

## boost::contract::set_invariant_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/exception.hpp, строка 953 · prototype

```
BOOST_CONTRACT_DETAIL_DECLSPEC from_failure_handler const & boost::contract::set_invariant_failure(from_failure_handler const & f)
```

Комментарий исходника

```
@cond */ BOOST_CONTRACT_DETAIL_DECLSPEC /** @endcond
```

<a id="sym-1633884"></a>

## boost::contract::specify_nothing::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 160 · function

```
~specify_nothing () boost::contract::specify_nothing::BOOST_NOEXCEPT_IF(false)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1633885"></a>

## boost::contract::specify_except::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 208 · function

```
~specify_except () boost::contract::specify_except::BOOST_NOEXCEPT_IF(false)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1633886"></a>

## boost::contract::specify_except::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 227 · function

```
specify_nothing boost::contract::specify_except::except(F const & f)
```

Текст тела в диапазоне Ctags · строки 227–233

```
233 Строка реализации — BOOST_CONTRACT_SPECIFY_EXCEPT_IMPL_
```

<a id="sym-1633887"></a>

## boost::contract::specify_postcondition_except::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 287 · function

```
~specify_postcondition_except () boost::contract::specify_postcondition_except::BOOST_NOEXCEPT_IF(false)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1633888"></a>

## boost::contract::specify_postcondition_except::postcondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 313 · function

```
specify_except boost::contract::specify_postcondition_except::postcondition(F const & f)
```

Текст тела в диапазоне Ctags · строки 313–321

```
320 Строка реализации — BOOST_CONTRACT_SPECIFY_POSTCONDITION_IMPL_
```

<a id="sym-1633889"></a>

## boost::contract::specify_postcondition_except::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 340 · function

```
specify_nothing boost::contract::specify_postcondition_except::except(F const & f)
```

Текст тела в диапазоне Ctags · строки 340–346

```
346 Строка реализации — BOOST_CONTRACT_SPECIFY_EXCEPT_IMPL_
```

<a id="sym-1633890"></a>

## boost::contract::specify_old_postcondition_except::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 398 · function

```
~specify_old_postcondition_except () boost::contract::specify_old_postcondition_except::BOOST_NOEXCEPT_IF(false)
```

AST · строки 398–398

```
398 Пустое тело функции.
```

<a id="sym-1633891"></a>

## boost::contract::specify_old_postcondition_except::old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 426 · function

```
specify_postcondition_except<VirtualResult> boost::contract::specify_old_postcondition_except::old(F const & f)
```

Текст тела в диапазоне Ctags · строки 426–434

```
433 Строка реализации — BOOST_CONTRACT_SPECIFY_OLD_IMPL_
```

<a id="sym-1633892"></a>

## boost::contract::specify_old_postcondition_except::postcondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 460 · function

```
specify_except boost::contract::specify_old_postcondition_except::postcondition(F const & f)
```

Текст тела в диапазоне Ctags · строки 460–468

```
467 Строка реализации — BOOST_CONTRACT_SPECIFY_POSTCONDITION_IMPL_
```

<a id="sym-1633893"></a>

## boost::contract::specify_old_postcondition_except::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 487 · function

```
specify_nothing boost::contract::specify_old_postcondition_except::except(F const & f)
```

Текст тела в диапазоне Ctags · строки 487–493

```
493 Строка реализации — BOOST_CONTRACT_SPECIFY_EXCEPT_IMPL_
```

<a id="sym-1633894"></a>

## boost::contract::specify_precondition_old_postcondition_except::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 556 · function

```
~specify_precondition_old_postcondition_except () boost::contract::specify_precondition_old_postcondition_except::BOOST_NOEXCEPT_IF(false)
```

AST · строки 556–556

```
556 Пустое тело функции.
```

<a id="sym-1633895"></a>

## boost::contract::specify_precondition_old_postcondition_except::precondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 576 · function

```
specify_old_postcondition_except<VirtualResult> boost::contract::specify_precondition_old_postcondition_except::precondition(F const & f)
```

Текст тела в диапазоне Ctags · строки 576–584

```
583 Строка реализации — BOOST_CONTRACT_SPECIFY_PRECONDITION_IMPL_
```

<a id="sym-1633896"></a>

## boost::contract::specify_precondition_old_postcondition_except::old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 612 · function

```
specify_postcondition_except<VirtualResult> boost::contract::specify_precondition_old_postcondition_except::old(F const & f)
```

Текст тела в диапазоне Ctags · строки 612–620

```
619 Строка реализации — BOOST_CONTRACT_SPECIFY_OLD_IMPL_
```

<a id="sym-1633897"></a>

## boost::contract::specify_precondition_old_postcondition_except::postcondition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 646 · function

```
specify_except boost::contract::specify_precondition_old_postcondition_except::postcondition(F const & f)
```

Текст тела в диапазоне Ctags · строки 646–654

```
653 Строка реализации — BOOST_CONTRACT_SPECIFY_POSTCONDITION_IMPL_
```

<a id="sym-1633898"></a>

## boost::contract::specify_precondition_old_postcondition_except::except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/specify.hpp, строка 673 · function

```
specify_nothing boost::contract::specify_precondition_old_postcondition_except::except(F const & f)
```

Текст тела в диапазоне Ctags · строки 673–679

```
679 Строка реализации — BOOST_CONTRACT_SPECIFY_EXCEPT_IMPL_
```

<a id="sym-1633899"></a>

## boost::contract::virtual_::virtual_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/virtual.hpp, строка 79 · prototype

```
boost::contract::virtual_::virtual_(virtual_ &)
```

Комментарий исходника

```
No boost::noncopyable to avoid its overhead when contracts disabled.
```

<a id="sym-1633900"></a>

## boost::contract::virtual_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/virtual.hpp, строка 80 · prototype

```
virtual_ & boost::contract::virtual_::operator =(virtual_ &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1633901"></a>

## boost::contract::virtual_::pop_old_init_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/virtual.hpp, строка 115 · function

```
bool boost::contract::virtual_::pop_old_init_copy(action_enum a)
```

AST с фрагментами · строки 115–128

```
116 Фрагмент с неоднозначным синтаксисом — return
117 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS
118   Операция — a == check_post
120 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_POSTCONDITIONS) && \
122   Фрагмент с неоднозначным синтаксисом — ||
124 Ветка препроцессора — #ifndef BOOST_CONTRACT_NO_EXCEPTS
125   Операция — a == check_except
127 Операция — ;
```

<a id="sym-1633902"></a>

## boost::contract::virtual_::virtual_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/core/virtual.hpp, строка 132 · function

```
boost::contract::virtual_::virtual_(action_enum a)
```

AST · строки 132–139

```
132 Инициализирует — : action_(a) , failed_(false) #ifndef BOOST_CONTRACT_NO_POSTCONDITIONS , result_type_name_() , result_optional_()
139 Пустое тело функции.
```

<a id="sym-1633903"></a>

## boost::contract::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/destructor.hpp, строка 93 · function

```
specify_old_postcondition_except<> boost::contract::destructor(Class * obj)
```

AST · строки 93–103

```
95 Ветка препроцессора — #if !defined(BOOST_CONTRACT_NO_DESTRUCTORS) || \
98   Возвращает specify_old_postcondition_except<>( new boost::contract::detail::destructor<Class>(obj))
100   Ветка препроцессора — #else
101     Возвращает specify_old_postcondition_except<>()
```

<a id="sym-1633904"></a>

## boost::contract::detail::auto_ptr::auto_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 21 · function

```
boost::contract::detail::auto_ptr::auto_ptr(T * ptr=0)
```

AST · строки 21–21

```
21 Инициализирует — : ptr_(ptr)
21 Пустое тело функции.
```

<a id="sym-1633905"></a>

## boost::contract::detail::auto_ptr::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 23 · function

```
~auto_ptr () boost::contract::detail::auto_ptr::BOOST_NOEXCEPT_IF(false)
```

AST · строки 23–23

```
23 Операция — delete ptr_
```

<a id="sym-1633906"></a>

## boost::contract::detail::auto_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 25 · function

```
T * boost::contract::detail::auto_ptr::release()
```

AST · строки 25–29

```
26 Объявляет — T* ptr = ptr_;
27 Записывает в ptr_ значение 0
28 Возвращает ptr
```

<a id="sym-1633907"></a>

## boost::contract::detail::auto_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 31 · function

```
T & boost::contract::detail::auto_ptr::operator *()
```

Границы Ctags · строки 31–34

```
32 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(ptr_)
33 Возвращает *ptr_
```

<a id="sym-1633908"></a>

## boost::contract::detail::auto_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 36 · function

```
T const & boost::contract::detail::auto_ptr::operator *() const
```

Границы Ctags · строки 36–39

```
37 Вызывает BOOST_CONTRACT_DETAIL_DEBUG(ptr_)
38 Возвращает *ptr_
```

<a id="sym-1633909"></a>

## boost::contract::detail::auto_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 41 · function

```
T * boost::contract::detail::auto_ptr::operator ->()
```

AST · строки 41–41

```
41 Возвращает ptr_
```

<a id="sym-1633910"></a>

## boost::contract::detail::auto_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/auto_ptr.hpp, строка 42 · function

```
T const * boost::contract::detail::auto_ptr::operator ->() const
```

AST · строки 42–42

```
42 Возвращает ptr_
```

<a id="sym-1633911"></a>

## boost::contract::detail::checking::checking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 30 · function

```
boost::contract::detail::checking::checking()
```

AST · строки 30–36

```
31 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
32   Вызывает init_locked()
33   Ветка препроцессора — #else
34     Вызывает init_unlocked()
```

<a id="sym-1633912"></a>

## boost::contract::detail::checking::~checking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 38 · function

```
boost::contract::detail::checking::~checking()
```

AST · строки 38–44

```
39 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
40   Вызывает done_locked()
41   Ветка препроцессора — #else
42     Вызывает done_unlocked()
```

<a id="sym-1633913"></a>

## boost::contract::detail::checking::already

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 46 · function

```
bool boost::contract::detail::checking::already()
```

AST · строки 46–52

```
47 Ветка препроцессора — #ifndef BOOST_CONTRACT_DISABLE_THREADS
48   Возвращает already_locked()
49   Ветка препроцессора — #else
50     Возвращает already_unlocked()
```

<a id="sym-1633914"></a>

## boost::contract::detail::checking::init_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 55 · prototype

```
void boost::contract::detail::checking::init_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 34](symbols-1634.md#sym-1633911) · [строка 25](symbols-1635.md#sym-1634014)

<a id="sym-1633915"></a>

## boost::contract::detail::checking::init_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 56 · prototype

```
void boost::contract::detail::checking::init_locked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 32](symbols-1634.md#sym-1633911)

<a id="sym-1633916"></a>

## boost::contract::detail::checking::done_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 58 · prototype

```
void boost::contract::detail::checking::done_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1634.md#sym-1633912) · [строка 34](symbols-1635.md#sym-1634016)

<a id="sym-1633917"></a>

## boost::contract::detail::checking::done_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 59 · prototype

```
void boost::contract::detail::checking::done_locked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-1634.md#sym-1633912)

<a id="sym-1633918"></a>

## boost::contract::detail::checking::already_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 61 · prototype

```
bool boost::contract::detail::checking::already_unlocked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 50](symbols-1634.md#sym-1633913) · [строка 43](symbols-1635.md#sym-1634018)

<a id="sym-1633919"></a>

## boost::contract::detail::checking::already_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/checking.hpp, строка 62 · prototype

```
bool boost::contract::detail::checking::already_locked()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 48](symbols-1634.md#sym-1633913)

<a id="sym-1633920"></a>

## boost::contract::detail::cond_base::cond_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 38 · function

```
boost::contract::detail::cond_base::cond_base(boost::contract::from from)
```

AST · строки 38–45

```
38 Инициализирует — : BOOST_CONTRACT_ERROR_missing_check_object_declaration(false) , init_asserted_(false) #ifndef BOOST_CONTRACT_NO_CONDITIONS , from_(from) , failed_(false)
45 Пустое тело функции.
```

<a id="sym-1633921"></a>

## boost::contract::detail::cond_base::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 48 · function

```
~cond_base () boost::contract::detail::cond_base::BOOST_NOEXCEPT_IF(false)
```

AST · строки 48–51

```
50 Если (!init_asserted_)
50   Вызывает assert_initialized()
```

<a id="sym-1633922"></a>

## boost::contract::detail::cond_base::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 53 · function

```
void boost::contract::detail::cond_base::initialize()
```

AST · строки 53–56

```
54 Записывает в BOOST_CONTRACT_ERROR_missing_check_object_declaration значение true
55 Вызывает this->init()
```

<a id="sym-1633923"></a>

## boost::contract::detail::cond_base::set_pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 60 · function

```
void boost::contract::detail::cond_base::set_pre(F const & f)
```

Выполняет присваивание pre_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в pre_ значение f
```

<a id="sym-1633924"></a>

## boost::contract::detail::cond_base::set_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 65 · function

```
void boost::contract::detail::cond_base::set_old(F const & f)
```

Выполняет присваивание old_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в old_ значение f
```

<a id="sym-1633925"></a>

## boost::contract::detail::cond_base::set_except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 70 · function

```
void boost::contract::detail::cond_base::set_except(F const & f)
```

Выполняет присваивание except_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в except_ значение f
```

<a id="sym-1633926"></a>

## boost::contract::detail::cond_base::assert_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 74 · function

```
void boost::contract::detail::cond_base::assert_initialized()
```

AST · строки 74–85

```
75 Записывает в init_asserted_ значение true
76 Ветка препроцессора — #ifdef BOOST_CONTRACT_ON_MISSING_CHECK_DECL
77   Если (!BOOST_CONTRACT_ERROR_missing_check_object_declaration)
78     Операция — BOOST_CONTRACT_ON_MISSING_CHECK_DECL
80   Ветка препроцессора — #else
83     Вызывает BOOST_ASSERT(BOOST_CONTRACT_ERROR_missing_check_object_declaration)
```

<a id="sym-1633927"></a>

## boost::contract::detail::cond_base::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 87 · function

```
void boost::contract::detail::cond_base::init()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1633928"></a>

## boost::contract::detail::cond_base::check_pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 91 · function

```
bool boost::contract::detail::cond_base::check_pre(bool throw_on_failure=false)
```

AST · строки 91–101

```
92 Если (failed())
92   Возвращает true
93 Защищённый блок — try
93   Если (pre_)
93     Вызывает pre_()
93   Иначе
93     Возвращает false
94   Обработчик исключения — catch(...)
97     Если (throw_on_failure)
97       Выбрасывает исключение — throw;
98     Вызывает fail(&boost::contract::precondition_failure)
100 Возвращает true
```

<a id="sym-1633929"></a>

## boost::contract::detail::cond_base::copy_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 105 · function

```
void boost::contract::detail::cond_base::copy_old()
```

AST · строки 105–109

```
106 Если (failed())
106   Завершает вызов без значения
107 Защищённый блок — try
107   Если (old_)
107     Вызывает old_()
108   Обработчик исключения — catch(...)
108     Вызывает fail(&boost::contract::old_failure)
```

<a id="sym-1633930"></a>

## boost::contract::detail::cond_base::check_except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 113 · function

```
void boost::contract::detail::cond_base::check_except()
```

AST · строки 113–117

```
114 Если (failed())
114   Завершает вызов без значения
115 Защищённый блок — try
115   Если (except_)
115     Вызывает except_()
116   Обработчик исключения — catch(...)
116     Вызывает fail(&boost::contract::except_failure)
```

<a id="sym-1633931"></a>

## boost::contract::detail::cond_base::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 121 · function

```
void boost::contract::detail::cond_base::fail(void (* h)(boost::contract::from))
```

AST · строки 121–124

```
122 Вызывает failed(true)
123 Если (h)
123   Вызывает h(from_)
```

<a id="sym-1633932"></a>

## boost::contract::detail::cond_base::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 127 · function

```
bool boost::contract::detail::cond_base::failed() const
```

AST · строки 127–127

```
127 Возвращает failed_
```

<a id="sym-1633933"></a>

## boost::contract::detail::cond_base::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_base.hpp, строка 128 · function

```
void boost::contract::detail::cond_base::failed(bool value)
```

Выполняет присваивание failed_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в failed_ значение value
```

<a id="sym-1633934"></a>

## boost::contract::detail::cond_inv::cond_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 97 · function

```
boost::contract::detail::cond_inv::cond_inv(boost::contract::from from,C * obj)
```

AST · строки 97–102

```
97 Инициализирует — : cond_post<VR>(from) #ifndef BOOST_CONTRACT_NO_CONDITIONS , obj_(obj)
102 Пустое тело функции.
```

<a id="sym-1633935"></a>

## boost::contract::detail::cond_inv::check_entry_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 106 · function

```
void boost::contract::detail::cond_inv::check_entry_inv()
```

Передаёт управление check_inv с аргументами true, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает check_inv(true, false, false)
```

<a id="sym-1633936"></a>

## boost::contract::detail::cond_inv::check_entry_static_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 107 · function

```
void boost::contract::detail::cond_inv::check_entry_static_inv()
```

Передаёт управление check_inv с аргументами true, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает check_inv(true, true, false)
```

<a id="sym-1633937"></a>

## boost::contract::detail::cond_inv::check_entry_all_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 108 · function

```
void boost::contract::detail::cond_inv::check_entry_all_inv()
```

Передаёт управление check_inv с аргументами true, false, true. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает check_inv(true, false, true)
```

<a id="sym-1633938"></a>

## boost::contract::detail::cond_inv::check_exit_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 112 · function

```
void boost::contract::detail::cond_inv::check_exit_inv()
```

Передаёт управление check_inv с аргументами false, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает check_inv(false, false, false)
```

<a id="sym-1633939"></a>

## boost::contract::detail::cond_inv::check_exit_static_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 113 · function

```
void boost::contract::detail::cond_inv::check_exit_static_inv()
```

Передаёт управление check_inv с аргументами false, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает check_inv(false, true, false)
```

<a id="sym-1633940"></a>

## boost::contract::detail::cond_inv::check_exit_all_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 114 · function

```
void boost::contract::detail::cond_inv::check_exit_all_inv()
```

Передаёт управление check_inv с аргументами false, false, true. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает check_inv(false, false, true)
```

<a id="sym-1633941"></a>

## boost::contract::detail::cond_inv::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 118 · function

```
C * boost::contract::detail::cond_inv::object()
```

AST · строки 118–118

```
118 Возвращает obj_
```

<a id="sym-1633942"></a>

## boost::contract::detail::cond_inv::check_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 124 · function

```
void boost::contract::detail::cond_inv::check_inv(bool on_entry,bool static_only,bool const_and_cv)
```

AST · строки 124–144

```
125 Если (this->failed())
125   Завершает вызов без значения
126 Защищённый блок — try
128   Вызывает check_static_inv<C>()
129   Если (!static_only)
130     Если (const_and_cv)
131       Вызывает check_cv_inv<C>()
132       Вызывает check_const_inv<C>()
133     Иначе
133       Если (boost::is_volatile<C>::value)
134         Вызывает check_cv_inv<C>()
135       Иначе
136         Вызывает check_const_inv<C>()
139   Обработчик исключения — catch(...)
140     Если (on_entry)
141       Вызывает this->fail(&boost::contract::entry_invariant_failure)
142     Иначе
142       Вызывает this->fail(&boost::contract::exit_invariant_failure)
```

<a id="sym-1633943"></a>

## boost::contract::detail::cond_inv::check_const_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 149 · function

```
boost::disable_if<boost::contract::access::has_const_invariant<C_>>::type boost::contract::detail::cond_inv::check_const_inv()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1633944"></a>

## boost::contract::detail::cond_inv::check_const_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 154 · function

```
boost::enable_if<boost::contract::access::has_const_invariant<C_>>::type boost::contract::detail::cond_inv::check_const_inv()
```

Передаёт управление boost::contract::access::const_invariant с аргументами obj_. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает boost::contract::access::const_invariant(obj_)
```

<a id="sym-1633945"></a>

## boost::contract::detail::cond_inv::check_cv_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 159 · function

```
boost::disable_if<boost::contract::access::has_cv_invariant<C_>>::type boost::contract::detail::cond_inv::check_cv_inv()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1633946"></a>

## boost::contract::detail::cond_inv::check_cv_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 164 · function

```
boost::enable_if<boost::contract::access::has_cv_invariant<C_>>::type boost::contract::detail::cond_inv::check_cv_inv()
```

Передаёт управление boost::contract::access::cv_invariant с аргументами obj_. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает boost::contract::access::cv_invariant(obj_)
```

<a id="sym-1633947"></a>

## boost::contract::detail::cond_inv::check_static_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 169 · function

```
boost::disable_if<boost::contract::access::has_static_invariant<C_>>::type boost::contract::detail::cond_inv::check_static_inv()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1633948"></a>

## boost::contract::detail::cond_inv::check_static_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 174 · function

```
boost::enable_if<boost::contract::access::has_static_invariant<C_>>::type boost::contract::detail::cond_inv::check_static_inv()
```

AST · строки 174–181

```
177 Если (!inherited<boost::contract::access::has_static_invariant, boost::contract::access::static_invariant_addr>::apply())
179   Вызывает boost::contract::access::static_invariant<C_>()
```

<a id="sym-1633949"></a>

## boost::contract::detail::cond_inv::inherited::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 186 · function

```
bool boost::contract::detail::cond_inv::inherited::apply()
```

AST · строки 186–207

```
187 Защищённый блок — try
188   Вызывает boost::mpl::for_each< // For now, no reason to deeply search inheritance tree // (SFINAE HAS_STATIC_... already fails in that case). typename boost::mpl::transform< typename boost::mpl::copy_if< typename boost::mpl::eval_if<boost::contract:: access::has_base_types<C>, typename boost::contract::access:: base_types_of<C> , boost::mpl::vector<> >::type, HasFunc<boost::mpl::_1> >::type, boost::add_pointer<boost::mpl::_1> >::type >(compare_func_addr())
205   Обработчик исключения — catch(signal_equal const&)
205     Возвращает true
206 Возвращает false
```

<a id="sym-1633950"></a>

## boost::contract::detail::cond_inv::inherited::compare_func_addr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_inv.hpp, строка 214 · function

```
void boost::contract::detail::cond_inv::inherited::compare_func_addr::operator ()(B *)
```

AST · строки 214–219

```
216 Если (FuncAddr<C>::apply() == FuncAddr<B>::apply())
217   Выбрасывает исключение — throw signal_equal();
```

<a id="sym-1633951"></a>

## boost::contract::detail::cond_post::cond_post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_post.hpp, строка 48 · function

```
boost::contract::detail::cond_post::cond_post(boost::contract::from from)
```

AST · строки 48–48

```
48 Инициализирует — : cond_base(from)
48 Пустое тело функции.
```

<a id="sym-1633952"></a>

## boost::contract::detail::cond_post::cond_post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/condition/cond_post.hpp, строка 72 · function

```
boost::contract::detail::cond_post::cond_post(boost::contract::from from)
```

AST · строки 72–72

```
72 Инициализирует — : cond_base(from)
72 Пустое тело функции.
```

<a id="sym-1633953"></a>

## boost::contract::detail::uncaught_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/exception.hpp, строка 17 · function

```
bool boost::contract::detail::uncaught_exception()
```

AST · строки 17–26

```
21 Ветка препроцессора — #ifdef __cpp_lib_uncaught_exceptions
22   Возвращает std::uncaught_exceptions() > 0
23   Ветка препроцессора — #else
24     Возвращает std::uncaught_exception()
```

<a id="sym-1633954"></a>

## boost::contract::exception::~exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 28 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::exception::~exception()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1633955"></a>

## boost::contract::bad_virtual_result_cast::bad_virtual_result_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 31 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::bad_virtual_result_cast::bad_virtual_result_cast(char const * from_type_name,char const * to_type_name)
```

AST · строки 31–40

```
33 Объявляет — std::ostringstream text;
34 Операция — text << "incompatible contracted virtual function result type " << "conversion from '" << from_type_name << "' to '" << to_type_name << "'"
39 Записывает в what_ значение text.str()
```

<a id="sym-1633956"></a>

## boost::contract::bad_virtual_result_cast::~bad_virtual_result_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 43 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::bad_virtual_result_cast::~bad_virtual_result_cast()
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1633957"></a>

## boost::contract::bad_virtual_result_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 46 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE char const * boost::contract::bad_virtual_result_cast::what() const
```

Возвращает результат what_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает what_.c_str()
```

<a id="sym-1633958"></a>

## boost::contract::assertion_failure::assertion_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 51 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::assertion_failure::assertion_failure(char const * const file,unsigned long const line,char const * const code)
```

AST · строки 51–54

```
52 Инициализирует — : file_(file), line_(line), code_(code)
54 Вызывает init()
```

<a id="sym-1633959"></a>

## boost::contract::assertion_failure::assertion_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 57 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::assertion_failure::assertion_failure(char const * const code)
```

AST · строки 57–59

```
57 Инициализирует — : file_(""), line_(0), code_(code)
59 Вызывает init()
```

<a id="sym-1633960"></a>

## boost::contract::assertion_failure::~assertion_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 62 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE boost::contract::assertion_failure::~assertion_failure()
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1633961"></a>

## boost::contract::assertion_failure::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 65 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE char const * boost::contract::assertion_failure::what() const
```

Возвращает результат what_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает what_.c_str()
```

<a id="sym-1633962"></a>

## boost::contract::assertion_failure::file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 70 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE char const * boost::contract::assertion_failure::file() const
```

AST · строки 70–70

```
70 Возвращает file_
```

<a id="sym-1633963"></a>

## boost::contract::assertion_failure::line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 73 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE unsigned long boost::contract::assertion_failure::line() const
```

AST · строки 73–73

```
73 Возвращает line_
```

<a id="sym-1633964"></a>

## boost::contract::assertion_failure::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 76 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE char const * boost::contract::assertion_failure::code() const
```

AST · строки 76–76

```
76 Возвращает code_
```

<a id="sym-1633965"></a>

## boost::contract::assertion_failure::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 79 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::assertion_failure::init()
```

AST · строки 79–89

```
80 Объявляет — std::ostringstream text;
81 Операция — text << "assertion"
82 Если (std::string(code_) != "")
82   Операция — text << " \"" << code_ << "\""
83 Операция — text << " failed"
84 Если (std::string(file_) != "")
85   Операция — text << ": file \"" << file_ << "\""
86   Если (line_ != 0)
86     Операция — text << ", line " << line_
88 Записывает в what_ значение text.str()
```

<a id="sym-1633966"></a>

## boost::contract::exception_::default_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 103 · function

```
void boost::contract::exception_::default_handler()
```

AST · строки 103–124

```
104 Объявляет — std::string k = "";
105 Выбор ветви — switch(Key)
106   Ветка check_failure_key
106     Записывает в k значение "check "
106     Выходит из ближайшего цикла или switch — break;
107   Ветка pre_failure_key
107     Записывает в k значение "precondition "
107     Выходит из ближайшего цикла или switch — break;
108   Ветка post_failure_key
108     Записывает в k значение "postcondition "
108     Выходит из ближайшего цикла или switch — break;
109   Ветка except_failure_key
109     Записывает в k значение "except "
109     Выходит из ближайшего цикла или switch — break;
110   Ветка old_failure_key
110     Записывает в k значение "old copy "
110     Выходит из ближайшего цикла или switch — break;
111   Ветка entry_inv_failure_key
111     Записывает в k значение "entry invariant "
111     Выходит из ближайшего цикла или switch — break;
112   Ветка exit_inv_failure_key
112     Записывает в k значение "exit invariant "
112     Выходит из ближайшего цикла или switch — break;
115 Защищённый блок — try
115   Выбрасывает исключение — throw;
116   Обработчик исключения — catch(boost::contract::assertion_failure const& error)
118     Операция — std::cerr << k << error.what() << std::endl
119   Обработчик исключения — catch(...)
120     Операция — std::cerr << k << "threw following exception:" << std::endl << boost::current_exception_diagnostic_information()
123 Вызывает std::terminate()
```

<a id="sym-1633967"></a>

## boost::contract::exception_::default_from_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 127 · function

```
void boost::contract::exception_::default_from_handler(from)
```

AST · строки 127–127

```
127 Вызывает default_handler<Key>()
```

<a id="sym-1633968"></a>

## boost::contract::exception_::set_check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 144 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE failure_handler const & boost::contract::exception_::set_check_failure_unlocked(failure_handler const & f)
```

Границы Ctags · строки 144–148

```
146 Записывает в check_failure_handler::ref() значение f
147 Возвращает f
```

<a id="sym-1633969"></a>

## boost::contract::exception_::set_check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 151 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE failure_handler const & boost::contract::exception_::set_check_failure_locked(failure_handler const & f)
```

Границы Ctags · строки 151–155

```
153 Объявляет — boost::lock_guard<boost::mutex> lock(check_failure_mutex::ref());
154 Возвращает set_check_failure_unlocked(f)
```

<a id="sym-1633970"></a>

## boost::contract::exception_::get_check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 158 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE failure_handler boost::contract::exception_::get_check_failure_unlocked()
```

Возвращает результат check_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает check_failure_handler::ref()
```

<a id="sym-1633971"></a>

## boost::contract::exception_::get_check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 163 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE failure_handler boost::contract::exception_::get_check_failure_locked()
```

AST · строки 163–166

```
164 Объявляет — boost::lock_guard<boost::mutex> lock(check_failure_mutex::ref());
165 Возвращает get_check_failure_unlocked()
```

<a id="sym-1633972"></a>

## boost::contract::exception_::check_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 169 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::check_failure_unlocked()
```

AST · строки 169–171

```
170 Вызывает check_failure_handler::ref()()
```

<a id="sym-1633973"></a>

## boost::contract::exception_::check_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 174 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::check_failure_locked()
```

AST · строки 174–177

```
175 Объявляет — boost::lock_guard<boost::mutex> lock(check_failure_mutex::ref());
176 Вызывает check_failure_unlocked()
```

<a id="sym-1633974"></a>

## boost::contract::exception_::set_pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 194 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_pre_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 194–198

```
196 Записывает в pre_failure_handler::ref() значение f
197 Возвращает f
```

<a id="sym-1633975"></a>

## boost::contract::exception_::set_pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 201 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_pre_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 201–205

```
203 Объявляет — boost::lock_guard<boost::mutex> lock(pre_failure_mutex::ref());
204 Возвращает set_pre_failure_unlocked(f)
```

<a id="sym-1633976"></a>

## boost::contract::exception_::get_pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 208 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_pre_failure_unlocked()
```

Возвращает результат pre_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает pre_failure_handler::ref()
```

<a id="sym-1633977"></a>

## boost::contract::exception_::get_pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 213 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_pre_failure_locked()
```

Границы Ctags · строки 213–216

```
214 Объявляет — boost::lock_guard<boost::mutex> lock(pre_failure_mutex::ref());
215 Возвращает get_pre_failure_unlocked()
```

<a id="sym-1633978"></a>

## boost::contract::exception_::pre_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 219 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::pre_failure_unlocked(from where)
```

AST · строки 219–221

```
220 Вызывает pre_failure_handler::ref()(where)
```

<a id="sym-1633979"></a>

## boost::contract::exception_::pre_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 224 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::pre_failure_locked(from where)
```

AST · строки 224–227

```
225 Объявляет — boost::lock_guard<boost::mutex> lock(pre_failure_mutex::ref());
226 Вызывает pre_failure_unlocked(where)
```

<a id="sym-1633980"></a>

## boost::contract::exception_::set_post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 244 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_post_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 244–248

```
246 Записывает в post_failure_handler::ref() значение f
247 Возвращает f
```

<a id="sym-1633981"></a>

## boost::contract::exception_::set_post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 251 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_post_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 251–255

```
253 Объявляет — boost::lock_guard<boost::mutex> lock(post_failure_mutex::ref());
254 Возвращает set_post_failure_unlocked(f)
```

<a id="sym-1633982"></a>

## boost::contract::exception_::get_post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 258 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_post_failure_unlocked()
```

Возвращает результат post_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает post_failure_handler::ref()
```

<a id="sym-1633983"></a>

## boost::contract::exception_::get_post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 263 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_post_failure_locked()
```

AST · строки 263–266

```
264 Объявляет — boost::lock_guard<boost::mutex> lock(post_failure_mutex::ref());
265 Возвращает get_post_failure_unlocked()
```

<a id="sym-1633984"></a>

## boost::contract::exception_::post_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 269 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::post_failure_unlocked(from where)
```

AST · строки 269–271

```
270 Вызывает post_failure_handler::ref()(where)
```

<a id="sym-1633985"></a>

## boost::contract::exception_::post_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 274 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::post_failure_locked(from where)
```

AST · строки 274–277

```
275 Объявляет — boost::lock_guard<boost::mutex> lock(post_failure_mutex::ref());
276 Вызывает post_failure_unlocked(where)
```

<a id="sym-1633986"></a>

## boost::contract::exception_::set_except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 294 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_except_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 294–298

```
296 Записывает в except_failure_handler::ref() значение f
297 Возвращает f
```

<a id="sym-1633987"></a>

## boost::contract::exception_::set_except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 301 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_except_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 301–305

```
303 Объявляет — boost::lock_guard<boost::mutex> lock(except_failure_mutex::ref());
304 Возвращает set_except_failure_unlocked(f)
```

<a id="sym-1633988"></a>

## boost::contract::exception_::get_except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 308 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_except_failure_unlocked()
```

Возвращает результат except_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает except_failure_handler::ref()
```

<a id="sym-1633989"></a>

## boost::contract::exception_::get_except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 314 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_except_failure_locked()
```

AST · строки 314–317

```
315 Объявляет — boost::lock_guard<boost::mutex> lock(except_failure_mutex::ref());
316 Возвращает get_except_failure_unlocked()
```

<a id="sym-1633990"></a>

## boost::contract::exception_::except_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 320 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::except_failure_unlocked(from where)
```

AST · строки 320–322

```
321 Вызывает except_failure_handler::ref()(where)
```

<a id="sym-1633991"></a>

## boost::contract::exception_::except_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 325 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::except_failure_locked(from where)
```

AST · строки 325–328

```
326 Объявляет — boost::lock_guard<boost::mutex> lock(except_failure_mutex::ref());
327 Вызывает except_failure_unlocked(where)
```

<a id="sym-1633992"></a>

## boost::contract::exception_::set_old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 345 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_old_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 345–349

```
347 Записывает в old_failure_handler::ref() значение f
348 Возвращает f
```

<a id="sym-1633993"></a>

## boost::contract::exception_::set_old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 352 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_old_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 352–356

```
354 Объявляет — boost::lock_guard<boost::mutex> lock(old_failure_mutex::ref());
355 Возвращает set_old_failure_unlocked(f)
```

<a id="sym-1633994"></a>

## boost::contract::exception_::get_old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 359 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_old_failure_unlocked()
```

Возвращает результат old_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–361

```
360 Возвращает old_failure_handler::ref()
```

<a id="sym-1633995"></a>

## boost::contract::exception_::get_old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 364 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_old_failure_locked()
```

Границы Ctags · строки 364–367

```
365 Объявляет — boost::lock_guard<boost::mutex> lock(old_failure_mutex::ref());
366 Возвращает get_old_failure_unlocked()
```

<a id="sym-1633996"></a>

## boost::contract::exception_::old_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 370 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::old_failure_unlocked(from where)
```

AST · строки 370–372

```
371 Вызывает old_failure_handler::ref()(where)
```

<a id="sym-1633997"></a>

## boost::contract::exception_::old_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 375 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE void boost::contract::exception_::old_failure_locked(from where)
```

AST · строки 375–378

```
376 Объявляет — boost::lock_guard<boost::mutex> lock(old_failure_mutex::ref());
377 Вызывает old_failure_unlocked(where)
```

<a id="sym-1633998"></a>

## boost::contract::exception_::set_entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 395 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_entry_inv_failure_unlocked(from_failure_handler const & f)
```

Границы Ctags · строки 395–399

```
397 Записывает в entry_inv_failure_handler::ref() значение f
398 Возвращает f
```

<a id="sym-1633999"></a>

## boost::contract::exception_::set_entry_inv_failure_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 402 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler const & boost::contract::exception_::set_entry_inv_failure_locked(from_failure_handler const & f)
```

Границы Ctags · строки 402–406

```
404 Объявляет — boost::lock_guard<boost::mutex> lock(entry_inv_failure_mutex::ref());
405 Возвращает set_entry_inv_failure_unlocked(f)
```

<a id="sym-1634000"></a>

## boost::contract::exception_::get_entry_inv_failure_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/contract/detail/inlined/core/exception.hpp, строка 409 · function

```
BOOST_CONTRACT_DETAIL_DECLINLINE from_failure_handler boost::contract::exception_::get_entry_inv_failure_unlocked()
```

Возвращает результат entry_inv_failure_handler::ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает entry_inv_failure_handler::ref()
```

