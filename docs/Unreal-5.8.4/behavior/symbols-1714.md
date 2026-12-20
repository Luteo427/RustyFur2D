# Записи 1713001–1714000

[По модулям](README.md) · [Предыдущий том](symbols-1713.md) · [Следующий том](symbols-1715.md)

<a id="sym-1713001"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1649 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_adaptor::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1649–1652

```
1650 Обновляет it1_ операцией += с n
1651 Возвращает *this
```

<a id="sym-1713002"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1654 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_adaptor::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1654–1657

```
1655 Обновляет it1_ операцией -= с n
1656 Возвращает *this
```

<a id="sym-1713003"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1659 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_adaptor::iterator1::operator -(const iterator1 & it) const
```

AST · строки 1659–1662

```
1660 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1661 Возвращает it1_ - it.it1_
```

<a id="sym-1713004"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1666 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::iterator1::operator *() const
```

AST · строки 1666–1668

```
1667 Возвращает *it1_
```

<a id="sym-1713005"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1670 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::iterator1::operator [] (difference_type n) const
```

AST · строки 1670–1672

```
1671 Возвращает *(*this + n)
```

<a id="sym-1713006"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1679 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::symmetric_adaptor::iterator1::begin() const
```

AST · строки 1679–1681

```
1680 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1713007"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::symmetric_adaptor::iterator1::end() const
```

AST · строки 1686–1688

```
1687 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1713008"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1693 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::iterator1::rbegin() const
```

AST · строки 1693–1695

```
1694 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1713009"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1700 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::iterator1::rend() const
```

AST · строки 1700–1702

```
1701 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1713010"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1707 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::iterator1::index1() const
```

AST · строки 1707–1709

```
1708 Возвращает it1_.index1 ()
```

<a id="sym-1713011"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1711 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::iterator1::index2() const
```

AST · строки 1711–1713

```
1712 Возвращает it1_.index2 ()
```

<a id="sym-1713012"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1717 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_adaptor::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 1717–1721

```
1718 Вызывает container_reference<self_type>::assign (&it ())
1719 Записывает в it1_ значение it.it1_
1720 Возвращает *this
```

<a id="sym-1713013"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1725 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 1725–1728

```
1726 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1727 Возвращает it1_ == it.it1_
```

<a id="sym-1713014"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1730 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::iterator1::operator <(const iterator1 & it) const
```

AST · строки 1730–1733

```
1731 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1732 Возвращает it1_ < it.it1_
```

<a id="sym-1713015"></a>

## boost::numeric::ublas::symmetric_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1743 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_adaptor::begin1()
```

AST · строки 1743–1745

```
1744 Возвращает find1 (0, 0, 0)
```

<a id="sym-1713016"></a>

## boost::numeric::ublas::symmetric_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1747 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_adaptor::end1()
```

AST · строки 1747–1749

```
1748 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1713017"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1768 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2()
```

AST · строки 1768–1772

```
1768 Инициализирует — : container_const_reference<self_type> (), begin_ (-1), end_ (-1), current_ (-1), it1_begin_ (), it1_end_ (), it1_ (), it2_begin_ (), it2_end_ (), it2_ ()
1772 Пустое тело функции.
```

<a id="sym-1713018"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1774 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2(const self_type & m,int begin,int end,const const_subiterator1_type & it1_begin,const const_subiterator1_type & it1_end,const const_subiterator2_type & it2_begin,const const_subiterator2_type & it2_end)
```

AST · строки 1774–1791

```
1776 Инициализирует — : container_const_reference<self_type> (m), begin_ (begin), end_ (end), current_ (begin), it1_begin_ (it1_begin), it1_end_ (it1_end), it1_ (it1_begin_), it2_begin_ (it2_begin), it2_end_ (it2_end), it2_ (it2_begin_)
1781 Если (current_ == 0 && it1_ == it1_end_)
1782   Записывает в current_ значение 1
1783 Если (current_ == 1 && it2_ == it2_end_)
1784   Записывает в current_ значение 0
1785 Если ((current_ == 0 && it1_ == it1_end_) || (current_ == 1 && it2_ == it2_end_))
1787   Записывает в current_ значение end_
1788 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1713019"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1795 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 1795–1803

```
1795 Инициализирует — : container_const_reference<self_type> (it ()), begin_ (it.begin_), end_ (it.end_), current_ (it.current_), it1_begin_ (it.it1_begin_), it1_end_ (it.it1_end_), it1_ (it.it1_), it2_begin_ (it.it2_begin_), it2_end_ (it.it2_end_), it2_ (it.it2_)
1800 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1713020"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1807 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator ++()
```

Границы Ctags · строки 1807–1825

```
1808 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1809 Если (current_ == 0)
1810   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1811   Операция — ++ it1_
1812   Если (it1_ == it1_end_ && end_ == 1)
1813     Записывает в it2_ значение it2_begin_
1814     Записывает в current_ значение 1
1816 Иначе
1817   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1818   Операция — ++ it2_
1819   Если (it2_ == it2_end_ && end_ == 0)
1820     Записывает в it1_ значение it1_begin_
1821     Записывает в current_ значение 0
1824 Возвращает *this
```

<a id="sym-1713021"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1827 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator --()
```

Границы Ctags · строки 1827–1849

```
1828 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1829 Если (current_ == 0)
1830   Если (it1_ == it1_begin_ && begin_ == 1)
1831     Записывает в it2_ значение it2_end_
1832     Вызывает BOOST_UBLAS_CHECK (it2_ != it2_begin_, internal_logic ())
1833     Операция — -- it2_
1834     Записывает в current_ значение 1
1835   Иначе
1836     Операция — -- it1_
1838 Иначе
1839   Если (it2_ == it2_begin_ && begin_ == 0)
1840     Записывает в it1_ значение it1_end_
1841     Вызывает BOOST_UBLAS_CHECK (it1_ != it1_begin_, internal_logic ())
1842     Операция — -- it1_
1843     Записывает в current_ значение 0
1844   Иначе
1845     Операция — -- it2_
1848 Возвращает *this
```

<a id="sym-1713022"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1851 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1851–1878

```
1852 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1853 Если (current_ == 0)
1854   Объявляет — size_type d = (std::min) (n, it1_end_ - it1_);
1855   Обновляет it1_ операцией += с d
1856   Обновляет n операцией -= с d
1857   Если (n > 0 || (end_ == 1 && it1_ == it1_end_))
1858     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1859     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1860     Записывает в it2_ значение it2_begin_ + d
1861     Обновляет n операцией -= с d
1862     Записывает в current_ значение 1
1864 Иначе
1865   Объявляет — size_type d = (std::min) (n, it2_end_ - it2_);
1866   Обновляет it2_ операцией += с d
1867   Обновляет n операцией -= с d
1868   Если (n > 0 || (end_ == 0 && it2_ == it2_end_))
1869     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1870     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1871     Записывает в it1_ значение it1_begin_ + d
1872     Обновляет n операцией -= с d
1873     Записывает в current_ значение 0
1876 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1877 Возвращает *this
```

<a id="sym-1713023"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1880 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1880–1907

```
1881 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1882 Если (current_ == 0)
1883   Объявляет — size_type d = (std::min) (n, it1_ - it1_begin_);
1884   Обновляет it1_ операцией -= с d
1885   Обновляет n операцией -= с d
1886   Если (n > 0)
1887     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1888     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1889     Записывает в it2_ значение it2_end_ - d
1890     Обновляет n операцией -= с d
1891     Записывает в current_ значение 1
1893 Иначе
1894   Объявляет — size_type d = (std::min) (n, it2_ - it2_begin_);
1895   Обновляет it2_ операцией -= с d
1896   Обновляет n операцией -= с d
1897   Если (n > 0)
1898     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1899     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1900     Записывает в it1_ значение it1_end_ - d
1901     Обновляет n операцией -= с d
1902     Записывает в current_ значение 0
1905 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1906 Возвращает *this
```

<a id="sym-1713024"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1909 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1909–1933

```
1910 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1911 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1912 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
1913 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
1914 Если (current_ == 0 && it.current_ == 0)
1915   Возвращает it1_ - it.it1_
1916 Иначе
1916   Если (current_ == 0 && it.current_ == 1)
1917     Если (end_ == 1 && it.end_ == 1)
1918       Возвращает (it1_ - it.it1_end_) + (it.it2_begin_ - it.it2_)
1919     Иначе
1920       Возвращает (it1_ - it.it1_begin_) + (it.it2_end_ - it.it2_)
1923   Иначе
1923     Если (current_ == 1 && it.current_ == 0)
1924       Если (end_ == 1 && it.end_ == 1)
1925         Возвращает (it2_ - it.it2_begin_) + (it.it1_end_ - it.it1_)
1926       Иначе
1927         Возвращает (it2_ - it.it2_end_) + (it.it1_begin_ - it.it1_)
1931 Возвращает it2_ - it.it2_
```

<a id="sym-1713025"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1937 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator *() const
```

AST · строки 1937–1946

```
1938 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1939 Если (current_ == 0)
1940   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1941   Возвращает *it1_
1942 Иначе
1943   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1944   Возвращает *it2_
```

<a id="sym-1713026"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1948 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1948–1950

```
1949 Возвращает *(*this + n)
```

<a id="sym-1713027"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1957 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::begin() const
```

AST · строки 1957–1959

```
1958 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1713028"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1964 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::cbegin() const
```

AST · строки 1964–1966

```
1965 Возвращает begin ()
```

<a id="sym-1713029"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1971 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::end() const
```

AST · строки 1971–1973

```
1972 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1713030"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1978 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::cend() const
```

AST · строки 1978–1980

```
1979 Возвращает end ()
```

<a id="sym-1713031"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1985 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::rbegin() const
```

AST · строки 1985–1987

```
1986 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1713032"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1992 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::crbegin() const
```

AST · строки 1992–1994

```
1993 Возвращает rbegin ()
```

<a id="sym-1713033"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1999 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::rend() const
```

AST · строки 1999–2001

```
2000 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1713034"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2006 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::const_iterator2::crend() const
```

AST · строки 2006–2008

```
2007 Возвращает rend ()
```

<a id="sym-1713035"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2013 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::const_iterator2::index1() const
```

AST · строки 2013–2022

```
2014 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2015 Если (current_ == 0)
2016   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2017   Возвращает it1_.index2 ()
2018 Иначе
2019   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2020   Возвращает it2_.index1 ()
```

<a id="sym-1713036"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2024 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::const_iterator2::index2() const
```

AST · строки 2024–2033

```
2025 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2026 Если (current_ == 0)
2027   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
2028   Возвращает it1_.index1 ()
2029 Иначе
2030   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
2031   Возвращает it2_.index2 ()
```

<a id="sym-1713037"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2037 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2037–2049

```
2038 Вызывает container_const_reference<self_type>::assign (&it ())
2039 Записывает в begin_ значение it.begin_
2040 Записывает в end_ значение it.end_
2041 Записывает в current_ значение it.current_
2042 Записывает в it1_begin_ значение it.it1_begin_
2043 Записывает в it1_end_ значение it.it1_end_
2044 Записывает в it1_ значение it.it1_
2045 Записывает в it2_begin_ значение it.it2_begin_
2046 Записывает в it2_end_ значение it.it2_end_
2047 Записывает в it2_ значение it.it2_
2048 Возвращает *this
```

<a id="sym-1713038"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2053 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2053–2060

```
2054 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2055 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
2056 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
2057 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
2058 Возвращает (current_ == 0 && it.current_ == 0 && it1_ == it.it1_) || (current_ == 1 && it.current_ == 1 && it2_ == it.it2_)
```

<a id="sym-1713039"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2062 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 2062–2065

```
2063 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2064 Возвращает it - *this > 0
```

<a id="sym-1713040"></a>

## boost::numeric::ublas::symmetric_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2081 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_adaptor::begin2() const
```

AST · строки 2081–2083

```
2082 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713041"></a>

## boost::numeric::ublas::symmetric_adaptor::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2085 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_adaptor::cbegin2() const
```

AST · строки 2085–2087

```
2086 Возвращает begin2 ()
```

<a id="sym-1713042"></a>

## boost::numeric::ublas::symmetric_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2089 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_adaptor::end2() const
```

AST · строки 2089–2091

```
2090 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1713043"></a>

## boost::numeric::ublas::symmetric_adaptor::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2093 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_adaptor::cend2() const
```

AST · строки 2093–2095

```
2094 Возвращает end2 ()
```

<a id="sym-1713044"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2114 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::iterator2::iterator2()
```

AST · строки 2114–2115

```
2114 Инициализирует — : container_reference<self_type> (), it2_ ()
2115 Пустое тело функции.
```

<a id="sym-1713045"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2117 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::iterator2::iterator2(self_type & m,const subiterator2_type & it2)
```

AST · строки 2117–2118

```
2117 Инициализирует — : container_reference<self_type> (m), it2_ (it2)
2118 Пустое тело функции.
```

<a id="sym-1713046"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2122 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_adaptor::iterator2::operator ++()
```

Границы Ctags · строки 2122–2125

```
2123 Операция — ++ it2_
2124 Возвращает *this
```

<a id="sym-1713047"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2127 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_adaptor::iterator2::operator --()
```

Границы Ctags · строки 2127–2130

```
2128 Операция — -- it2_
2129 Возвращает *this
```

<a id="sym-1713048"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2132 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_adaptor::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2132–2135

```
2133 Обновляет it2_ операцией += с n
2134 Возвращает *this
```

<a id="sym-1713049"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2137 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_adaptor::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2137–2140

```
2138 Обновляет it2_ операцией -= с n
2139 Возвращает *this
```

<a id="sym-1713050"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2142 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_adaptor::iterator2::operator -(const iterator2 & it) const
```

AST · строки 2142–2145

```
2143 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2144 Возвращает it2_ - it.it2_
```

<a id="sym-1713051"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2149 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::iterator2::operator *() const
```

AST · строки 2149–2151

```
2150 Возвращает *it2_
```

<a id="sym-1713052"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2153 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::iterator2::operator [] (difference_type n) const
```

AST · строки 2153–2155

```
2154 Возвращает *(*this + n)
```

<a id="sym-1713053"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2162 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::symmetric_adaptor::iterator2::begin() const
```

AST · строки 2162–2164

```
2163 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1713054"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2169 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::symmetric_adaptor::iterator2::end() const
```

AST · строки 2169–2171

```
2170 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1713055"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2176 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::iterator2::rbegin() const
```

AST · строки 2176–2178

```
2177 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1713056"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2183 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::iterator2::rend() const
```

AST · строки 2183–2185

```
2184 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1713057"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2190 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::iterator2::index1() const
```

AST · строки 2190–2192

```
2191 Возвращает it2_.index1 ()
```

<a id="sym-1713058"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2194 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::iterator2::index2() const
```

AST · строки 2194–2196

```
2195 Возвращает it2_.index2 ()
```

<a id="sym-1713059"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2200 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_adaptor::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 2200–2204

```
2201 Вызывает container_reference<self_type>::assign (&it ())
2202 Записывает в it2_ значение it.it2_
2203 Возвращает *this
```

<a id="sym-1713060"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2208 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 2208–2211

```
2209 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2210 Возвращает it2_ == it.it2_
```

<a id="sym-1713061"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2213 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::iterator2::operator <(const iterator2 & it) const
```

AST · строки 2213–2216

```
2214 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2215 Возвращает it2_ < it.it2_
```

<a id="sym-1713062"></a>

## boost::numeric::ublas::symmetric_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2226 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_adaptor::begin2()
```

AST · строки 2226–2228

```
2227 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713063"></a>

## boost::numeric::ublas::symmetric_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2230 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_adaptor::end2()
```

AST · строки 2230–2232

```
2231 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1713064"></a>

## boost::numeric::ublas::symmetric_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2237 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::rbegin1() const
```

AST · строки 2237–2239

```
2238 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1713065"></a>

## boost::numeric::ublas::symmetric_adaptor::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2241 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::crbegin1() const
```

AST · строки 2241–2243

```
2242 Возвращает rbegin1 ()
```

<a id="sym-1713066"></a>

## boost::numeric::ublas::symmetric_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2245 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::rend1() const
```

AST · строки 2245–2247

```
2246 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1713067"></a>

## boost::numeric::ublas::symmetric_adaptor::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2249 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::crend1() const
```

AST · строки 2249–2251

```
2250 Возвращает rend1 ()
```

<a id="sym-1713068"></a>

## boost::numeric::ublas::symmetric_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2254 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::rbegin1()
```

AST · строки 2254–2256

```
2255 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1713069"></a>

## boost::numeric::ublas::symmetric_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2258 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::symmetric_adaptor::rend1()
```

AST · строки 2258–2260

```
2259 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1713070"></a>

## boost::numeric::ublas::symmetric_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2263 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::rbegin2() const
```

AST · строки 2263–2265

```
2264 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1713071"></a>

## boost::numeric::ublas::symmetric_adaptor::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2267 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::crbegin2() const
```

AST · строки 2267–2269

```
2268 Возвращает rbegin2 ()
```

<a id="sym-1713072"></a>

## boost::numeric::ublas::symmetric_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2271 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::rend2() const
```

AST · строки 2271–2273

```
2272 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1713073"></a>

## boost::numeric::ublas::symmetric_adaptor::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2275 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::crend2() const
```

AST · строки 2275–2277

```
2276 Возвращает rend2 ()
```

<a id="sym-1713074"></a>

## boost::numeric::ublas::symmetric_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2280 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::rbegin2()
```

AST · строки 2280–2282

```
2281 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1713075"></a>

## boost::numeric::ublas::symmetric_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 2284 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::rend2()
```

AST · строки 2284–2286

```
2285 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1713076"></a>

## boost::numeric::ublas::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 40 · function

```
void boost::numeric::ublas::copy(const SizeType p,SizeType const * const n,PointerOut c,SizeType const * const wc,PointerIn a,SizeType const * const wa)
```

AST · строки 40–72

```
44 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn>::value, "Static error in boost::numeric::ublas::copy: Argument types for pointers are not pointer types.");
46 Если ( p == 0 )
47   Завершает вызов без значения
49 Если (c == nullptr || a == nullptr)
50   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::copy: Pointers shall not be null pointers.");
52 Если (wc == nullptr || wa == nullptr)
53   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::copy: Pointers shall not be null pointers.");
55 Если (n == nullptr)
56   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::copy: Pointers shall not be null pointers.");
59 Объявляет — std::function<void(SizeType r, PointerOut c, PointerIn a)> lambda;
61 Записывает в lambda значение [&lambda, n, wc, wa](SizeType r, PointerOut c, PointerIn a) { if(r > 0) for(auto d = 0u; d < n[r]; c += wc[r], a += wa[r], ++d) lambda(r-1, c, a ); else for(auto d = 0u; d < n[0]; c += wc[0], a += wa[0], ++d) *c = *a; }
71 Вызывает lambda( p-1, c, a )
```

<a id="sym-1713077"></a>

## boost::numeric::ublas::copy::__anon5147040c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 62 · function

```
boost::numeric::ublas::copy::__anon5147040c0102(SizeType r, PointerOut c, PointerIn a)
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — [&lambda, n, wc, wa]
63 Если (r > 0)
64   Цикл — for(auto d = 0u; d < n[r]; c += wc[r], a += wa[r], ++d)
65     Вызывает lambda(r-1, c, a )
66 Иначе
67   Цикл — for(auto d = 0u; d < n[0]; c += wc[0], a += wa[0], ++d)
68     Записывает в *c значение *a
```

<a id="sym-1713078"></a>

## boost::numeric::ublas::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 90 · function

```
void boost::numeric::ublas::transform(const SizeType p,SizeType const * const n,PointerOut c,SizeType const * const wc,PointerIn a,SizeType const * const wa,UnaryOp op)
```

AST · строки 90–125

```
96 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn>::value, "Static error in boost::numeric::ublas::transform: Argument types for pointers are not pointer types.");
98 Если ( p == 0 )
99   Завершает вызов без значения
101 Если (c == nullptr || a == nullptr)
102   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
104 Если (wc == nullptr || wa == nullptr)
105   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
107 Если (n == nullptr)
108   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
111 Объявляет — std::function<void(SizeType r, PointerOut c, PointerIn a)> lambda;
113 Записывает в lambda значение [&lambda, n, wc, wa, op](SizeType r, PointerOut c, PointerIn a) { if(r > 0) for(auto d = 0u; d < n[r]; c += wc[r], a += wa[r], ++d) lambda(r-1, c, a); else for(auto d = 0u; d < n[0]; c += wc[0], a += wa[0], ++d) *c = op(*a); }
123 Вызывает lambda( p-1, c, a )
```

<a id="sym-1713079"></a>

## boost::numeric::ublas::transform::__anon5147040c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 114 · function

```
boost::numeric::ublas::transform::__anon5147040c0202(SizeType r, PointerOut c, PointerIn a)
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — [&lambda, n, wc, wa, op]
115 Если (r > 0)
116   Цикл — for(auto d = 0u; d < n[r]; c += wc[r], a += wa[r], ++d)
117     Вызывает lambda(r-1, c, a)
118 Иначе
119   Цикл — for(auto d = 0u; d < n[0]; c += wc[0], a += wa[0], ++d)
120     Записывает в *c значение op(*a)
```

<a id="sym-1713080"></a>

## boost::numeric::ublas::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 139 · function

```
ValueType boost::numeric::ublas::accumulate(SizeType const p,SizeType const * const n,PointerIn a,SizeType const * const w,ValueType k)
```

AST · строки 139–173

```
143 Операция — static_assert(std::is_pointer<PointerIn>::value, "Static error in boost::numeric::ublas::transform: Argument types for pointers are not pointer types.");
146 Если ( p == 0 )
147   Возвращает k
149 Если (a == nullptr)
150   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
152 Если (w == nullptr)
153   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
155 Если (n == nullptr)
156   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
159 Объявляет — std::function<ValueType(SizeType r, PointerIn a, ValueType k)> lambda;
161 Записывает в lambda значение [&lambda, n, w](SizeType r, PointerIn a, ValueType k) { if(r > 0u) for(auto d = 0u; d < n[r]; a += w[r], ++d) k = lambda(r-1, a, k); else for(auto d = 0u; d < n[0]; a += w[0], ++d) k += *a; return k; }
172 Возвращает lambda( p-1, a, k )
```

<a id="sym-1713081"></a>

## boost::numeric::ublas::accumulate::__anon5147040c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 162 · function

```
boost::numeric::ublas::accumulate::__anon5147040c0302(SizeType r, PointerIn a, ValueType k)
```

Лямбда AST · строки 162–170

```
161 Захват лямбды — [&lambda, n, w]
163 Если (r > 0u)
164   Цикл — for(auto d = 0u; d < n[r]; a += w[r], ++d)
165     Записывает в k значение lambda(r-1, a, k)
166 Иначе
167   Цикл — for(auto d = 0u; d < n[0]; a += w[0], ++d)
168     Обновляет k операцией += с *a
169 Возвращает k
```

<a id="sym-1713082"></a>

## boost::numeric::ublas::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 188 · function

```
ValueType boost::numeric::ublas::accumulate(SizeType const p,SizeType const * const n,PointerIn a,SizeType const * const w,ValueType k,BinaryOp op)
```

AST · строки 188–223

```
192 Операция — static_assert(std::is_pointer<PointerIn>::value, "Static error in boost::numeric::ublas::transform: Argument types for pointers are not pointer types.");
196 Если ( p == 0 )
197   Возвращает k
199 Если (a == nullptr)
200   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
202 Если (w == nullptr)
203   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
205 Если (n == nullptr)
206   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::transform: Pointers shall not be null pointers.");
209 Объявляет — std::function<ValueType(SizeType r, PointerIn a, ValueType k)> lambda;
211 Записывает в lambda значение [&lambda, n, w, op](SizeType r, PointerIn a, ValueType k) { if(r > 0u) for(auto d = 0u; d < n[r]; a += w[r], ++d) k = lambda(r-1, a, k); else for(auto d = 0u; d < n[0]; a += w[0], ++d) k = op ( k, *a ); return k; }
222 Возвращает lambda( p-1, a, k )
```

<a id="sym-1713083"></a>

## boost::numeric::ublas::accumulate::__anon5147040c0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 212 · function

```
boost::numeric::ublas::accumulate::__anon5147040c0402(SizeType r, PointerIn a, ValueType k)
```

Лямбда AST · строки 212–220

```
211 Захват лямбды — [&lambda, n, w, op]
213 Если (r > 0u)
214   Цикл — for(auto d = 0u; d < n[r]; a += w[r], ++d)
215     Записывает в k значение lambda(r-1, a, k)
216 Иначе
217   Цикл — for(auto d = 0u; d < n[0]; a += w[0], ++d)
218     Записывает в k значение op ( k, *a )
219 Возвращает k
```

<a id="sym-1713084"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 241 · function

```
void boost::numeric::ublas::trans(SizeType const p,SizeType const * const na,SizeType const * const pi,PointerOut c,SizeType const * const wc,PointerIn a,SizeType const * const wa)
```

AST · строки 241–281

```
246 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn>::value, "Static error in boost::numeric::ublas::trans: Argument types for pointers are not pointer types.");
249 Если ( p < 2)
250   Завершает вызов без значения
252 Если (c == nullptr || a == nullptr)
253   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
255 Если (na == nullptr)
256   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::trans: Pointers shall not be null.");
258 Если (wc == nullptr || wa == nullptr)
259   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
261 Если (na == nullptr)
262   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
264 Если (pi == nullptr)
265   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
268 Объявляет — std::function<void(SizeType r, PointerOut c, PointerIn a)> lambda;
270 Записывает в lambda значение [&lambda, na, wc, wa, pi](SizeType r, PointerOut c, PointerIn a) { if(r > 0) for(auto d = 0u; d < na[r]; c += wc[pi[r]-1], a += wa[r], ++d) lambda(r-1, c, a); else for(auto d = 0u; d < na[0]; c += wc[pi[0]-1], a += wa[0], ++d) *c = *a; }
280 Вызывает lambda( p-1, c, a )
```

<a id="sym-1713085"></a>

## boost::numeric::ublas::trans::__anon5147040c0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 271 · function

```
boost::numeric::ublas::trans::__anon5147040c0502(SizeType r, PointerOut c, PointerIn a)
```

Лямбда AST · строки 271–278

```
270 Захват лямбды — [&lambda, na, wc, wa, pi]
272 Если (r > 0)
273   Цикл — for(auto d = 0u; d < na[r]; c += wc[pi[r]-1], a += wa[r], ++d)
274     Вызывает lambda(r-1, c, a)
275 Иначе
276   Цикл — for(auto d = 0u; d < na[0]; c += wc[pi[0]-1], a += wa[0], ++d)
277     Записывает в *c значение *a
```

<a id="sym-1713086"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 300 · function

```
void boost::numeric::ublas::trans(SizeType const p,SizeType const * const na,SizeType const * const pi,std::complex<ValueType> * c,SizeType const * const wc,std::complex<ValueType> * a,SizeType const * const wa)
```

AST · строки 300–336

```
306 Если ( p < 2)
307   Завершает вызов без значения
309 Если (c == nullptr || a == nullptr)
310   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
312 Если (wc == nullptr || wa == nullptr)
313   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
315 Если (na == nullptr)
316   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
318 Если (pi == nullptr)
319   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::trans: Pointers shall not be null pointers.");
322 Объявляет — std::function<void(SizeType r, std::complex<ValueType>* c, std::complex<ValueType>* a)> lambda;
324 Записывает в lambda значение [&lambda, na, wc, wa, pi](SizeType r, std::complex<ValueType>* c, std::complex<ValueType>* a) { if(r > 0) for(auto d = 0u; d < na[r]; c += wc[pi[r]-1], a += wa[r], ++d) lambda(r-1, c, a); else for(auto d = 0u; d < na[0]; c += wc[pi[0]-1], a += wa[0], ++d) *c = std::conj(*a); }
334 Вызывает lambda( p-1, c, a )
```

<a id="sym-1713087"></a>

## boost::numeric::ublas::trans::__anon5147040c0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/algorithms.hpp, строка 325 · function

```
boost::numeric::ublas::trans::__anon5147040c0602(SizeType r, std::complex<ValueType>* c, std::complex<ValueType>* a)
```

Лямбда AST · строки 325–332

```
324 Захват лямбды — [&lambda, na, wc, wa, pi]
326 Если (r > 0)
327   Цикл — for(auto d = 0u; d < na[r]; c += wc[pi[r]-1], a += wa[r], ++d)
328     Вызывает lambda(r-1, c, a)
329 Иначе
330   Цикл — for(auto d = 0u; d < na[0]; c += wc[pi[0]-1], a += wa[0], ++d)
331     Записывает в *c значение std::conj(*a)
```

<a id="sym-1713088"></a>

## boost::numeric::ublas::detail::tensor_expression::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 61 · function

```
BOOST_UBLAS_INLINE auto const & boost::numeric::ublas::detail::tensor_expression::operator ()() const
```

Границы Ctags · строки 61–61

```
61 Возвращает *static_cast<const expression_type*> (this)
```

<a id="sym-1713089"></a>

## boost::numeric::ublas::detail::tensor_expression::tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 64 · prototype

```
boost::numeric::ublas::detail::tensor_expression::tensor_expression()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1713090"></a>

## boost::numeric::ublas::detail::tensor_expression::tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 65 · prototype

```
boost::numeric::ublas::detail::tensor_expression::tensor_expression(const tensor_expression &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713091"></a>

## boost::numeric::ublas::detail::tensor_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 66 · prototype

```
tensor_expression & boost::numeric::ublas::detail::tensor_expression::operator =(const tensor_expression &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1713092"></a>

## boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 83 · function

```
boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression(expression_type_left const & l,expression_type_right const & r,binary_operation o)
```

AST · строки 83–84

```
84 Инициализирует — : el(l) , er(r) , op(o)
84 Пустое тело функции.
```

<a id="sym-1713093"></a>

## boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 85 · prototype

```
boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression()
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713094"></a>

## boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 86 · prototype

```
boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression(const binary_tensor_expression & l)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713095"></a>

## boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 87 · function

```
boost::numeric::ublas::detail::binary_tensor_expression::binary_tensor_expression(binary_tensor_expression && l)
```

AST · строки 87–88

```
88 Инициализирует — : el(l.el), er(l.er), op(l.op)
88 Пустое тело функции.
```

<a id="sym-1713096"></a>

## boost::numeric::ublas::detail::binary_tensor_expression::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 91 · function

```
BOOST_UBLAS_INLINE decltype(auto) boost::numeric::ublas::detail::binary_tensor_expression::operator ()(size_type i) const
```

AST · строки 91–91

```
91 Возвращает op(el(i), er(i))
```

<a id="sym-1713097"></a>

## boost::numeric::ublas::detail::make_binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 100 · function

```
auto boost::numeric::ublas::detail::make_binary_tensor_expression(tensor_expression<T,EL> const & el,tensor_expression<T,ER> const & er,OP op)
```

AST · строки 100–103

```
102 Возвращает binary_tensor_expression<T,EL,ER,OP>( el(), er(), op)
```

<a id="sym-1713098"></a>

## boost::numeric::ublas::detail::make_binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 106 · function

```
auto boost::numeric::ublas::detail::make_binary_tensor_expression(matrix_expression<EL> const & el,tensor_expression<T,ER> const & er,OP op)
```

AST · строки 106–109

```
108 Возвращает binary_tensor_expression<T,EL,ER,OP>( el(), er(), op)
```

<a id="sym-1713099"></a>

## boost::numeric::ublas::detail::make_binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 112 · function

```
auto boost::numeric::ublas::detail::make_binary_tensor_expression(tensor_expression<T,EL> const & el,matrix_expression<ER> const & er,OP op)
```

AST · строки 112–115

```
114 Возвращает binary_tensor_expression<T,EL,ER,OP>( el(), er(), op)
```

<a id="sym-1713100"></a>

## boost::numeric::ublas::detail::make_binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 118 · function

```
auto boost::numeric::ublas::detail::make_binary_tensor_expression(vector_expression<EL> const & el,tensor_expression<T,ER> const & er,OP op)
```

AST · строки 118–121

```
120 Возвращает binary_tensor_expression<T,EL,ER,OP>( el(), er(), op)
```

<a id="sym-1713101"></a>

## boost::numeric::ublas::detail::make_binary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 124 · function

```
auto boost::numeric::ublas::detail::make_binary_tensor_expression(tensor_expression<T,EL> const & el,vector_expression<ER> const & er,OP op)
```

AST · строки 124–127

```
126 Возвращает binary_tensor_expression<T,EL,ER,OP>( el(), er(), op)
```

<a id="sym-1713102"></a>

## boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 144 · function

```
boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression(E const & ee,OP o)
```

AST · строки 144–144

```
144 Инициализирует — : e(ee) , op(o)
144 Пустое тело функции.
```

<a id="sym-1713103"></a>

## boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 145 · prototype

```
boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression()
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713104"></a>

## boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 146 · prototype

```
boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression(const unary_tensor_expression & l)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713105"></a>

## boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 147 · function

```
boost::numeric::ublas::detail::unary_tensor_expression::unary_tensor_expression(unary_tensor_expression && l)
```

AST · строки 147–148

```
148 Инициализирует — : e(l.e), op(op.l)
148 Пустое тело функции.
```

<a id="sym-1713106"></a>

## boost::numeric::ublas::detail::unary_tensor_expression::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 151 · function

```
BOOST_UBLAS_INLINE decltype(auto) boost::numeric::ublas::detail::unary_tensor_expression::operator ()(size_type i) const
```

AST · строки 151–151

```
151 Возвращает op(e(i))
```

<a id="sym-1713107"></a>

## boost::numeric::ublas::detail::make_unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 159 · function

```
auto boost::numeric::ublas::detail::make_unary_tensor_expression(tensor_expression<T,E> const & e,OP op)
```

AST · строки 159–162

```
161 Возвращает unary_tensor_expression<T,E,OP>( e() , op)
```

<a id="sym-1713108"></a>

## boost::numeric::ublas::detail::make_unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 165 · function

```
auto boost::numeric::ublas::detail::make_unary_tensor_expression(matrix_expression<E> const & e,OP op)
```

AST · строки 165–168

```
167 Возвращает unary_tensor_expression<T,E,OP>( e() , op)
```

<a id="sym-1713109"></a>

## boost::numeric::ublas::detail::make_unary_tensor_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression.hpp, строка 171 · function

```
auto boost::numeric::ublas::detail::make_unary_tensor_expression(vector_expression<E> const & e,OP op)
```

AST · строки 171–174

```
173 Возвращает unary_tensor_expression<T,E,OP>( e() , op)
```

<a id="sym-1713110"></a>

## boost::numeric::ublas::detail::retrieve_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 78 · function

```
auto boost::numeric::ublas::detail::retrieve_extents(tensor<T,F,A> const & t)
```

Возвращает результат t.extents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает t.extents()
```

<a id="sym-1713111"></a>

## boost::numeric::ublas::detail::retrieve_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 90 · function

```
auto boost::numeric::ublas::detail::retrieve_extents(tensor_expression<T,D> const & expr)
```

AST · строки 90–101

```
92 Операция — static_assert(detail::has_tensor_types<T,tensor_expression<T,D>>::value, "Error in boost::numeric::ublas::detail::retrieve_extents: Expression to evaluate should contain tensors.");
95 Объявляет — auto const& cast_expr = static_cast<D const&>(expr);
97 Если ( std::is_same<T,D>::value )
98   Возвращает cast_expr.extents()
99 Иначе
100   Возвращает retrieve_extents(cast_expr)
```

<a id="sym-1713112"></a>

## boost::numeric::ublas::detail::retrieve_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 110 · function

```
auto boost::numeric::ublas::detail::retrieve_extents(binary_tensor_expression<T,EL,ER,OP> const & expr)
```

AST · строки 110–126

```
112 Операция — static_assert(detail::has_tensor_types<T,binary_tensor_expression<T,EL,ER,OP>>::value, "Error in boost::numeric::ublas::detail::retrieve_extents: Expression to evaluate should contain tensors.");
115 Если ( std::is_same<T,EL>::value )
116   Возвращает expr.el.extents()
118 Если ( std::is_same<T,ER>::value )
119   Возвращает expr.er.extents()
121 Иначе
121   Если ( detail::has_tensor_types<T,EL>::value )
122     Возвращает retrieve_extents(expr.el)
124   Иначе
124     Если ( detail::has_tensor_types<T,ER>::value )
125       Возвращает retrieve_extents(expr.er)
```

<a id="sym-1713113"></a>

## boost::numeric::ublas::detail::retrieve_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 135 · function

```
auto boost::numeric::ublas::detail::retrieve_extents(unary_tensor_expression<T,E,OP> const & expr)
```

AST · строки 135–146

```
138 Операция — static_assert(detail::has_tensor_types<T,unary_tensor_expression<T,E,OP>>::value, "Error in boost::numeric::ublas::detail::retrieve_extents: Expression to evaluate should contain tensors.");
141 Если ( std::is_same<T,E>::value )
142   Возвращает expr.e.extents()
144 Иначе
144   Если ( detail::has_tensor_types<T,E>::value )
145     Возвращает retrieve_extents(expr.e)
```

<a id="sym-1713114"></a>

## boost::numeric::ublas::detail::all_extents_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 156 · function

```
auto boost::numeric::ublas::detail::all_extents_equal(tensor<T,F,A> const & t,basic_extents<S> const & extents)
```

AST · строки 156–159

```
158 Возвращает extents == t.extents()
```

<a id="sym-1713115"></a>

## boost::numeric::ublas::detail::all_extents_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 162 · function

```
auto boost::numeric::ublas::detail::all_extents_equal(tensor_expression<T,D> const & expr,basic_extents<S> const & extents)
```

AST · строки 162–179

```
164 Операция — static_assert(detail::has_tensor_types<T,tensor_expression<T,D>>::value, "Error in boost::numeric::ublas::detail::all_extents_equal: Expression to evaluate should contain tensors.");
166 Объявляет — auto const& cast_expr = static_cast<D const&>(expr);
169 Если ( std::is_same<T,D>::value )
170   Если ( extents != cast_expr.extents() )
171     Возвращает false
173 Если ( detail::has_tensor_types<T,D>::value )
174   Если ( !all_extents_equal(cast_expr, extents))
175     Возвращает false
177 Возвращает true
```

<a id="sym-1713116"></a>

## boost::numeric::ublas::detail::all_extents_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 182 · function

```
auto boost::numeric::ublas::detail::all_extents_equal(binary_tensor_expression<T,EL,ER,OP> const & expr,basic_extents<S> const & extents)
```

AST · строки 182–204

```
184 Операция — static_assert(detail::has_tensor_types<T,binary_tensor_expression<T,EL,ER,OP>>::value, "Error in boost::numeric::ublas::detail::all_extents_equal: Expression to evaluate should contain tensors.");
187 Если ( std::is_same<T,EL>::value )
188   Если (extents != expr.el.extents())
189     Возвращает false
191 Если ( std::is_same<T,ER>::value )
192   Если (extents != expr.er.extents())
193     Возвращает false
195 Если ( detail::has_tensor_types<T,EL>::value )
196   Если (!all_extents_equal(expr.el, extents))
197     Возвращает false
199 Если ( detail::has_tensor_types<T,ER>::value )
200   Если (!all_extents_equal(expr.er, extents))
201     Возвращает false
203 Возвращает true
```

<a id="sym-1713117"></a>

## boost::numeric::ublas::detail::all_extents_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 208 · function

```
auto boost::numeric::ublas::detail::all_extents_equal(unary_tensor_expression<T,E,OP> const & expr,basic_extents<S> const & extents)
```

AST · строки 208–223

```
211 Операция — static_assert(detail::has_tensor_types<T,unary_tensor_expression<T,E,OP>>::value, "Error in boost::numeric::ublas::detail::all_extents_equal: Expression to evaluate should contain tensors.");
214 Если ( std::is_same<T,E>::value )
215   Если (extents != expr.e.extents())
216     Возвращает false
218 Если ( detail::has_tensor_types<T,E>::value )
219   Если (!all_extents_equal(expr.e, extents))
220     Возвращает false
222 Возвращает true
```

<a id="sym-1713118"></a>

## boost::numeric::ublas::detail::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 238 · function

```
void boost::numeric::ublas::detail::eval(tensor_type & lhs,tensor_expression<tensor_type,derived_type> const & expr)
```

AST · строки 238–247

```
240 Если (detail::has_tensor_types<tensor_type, tensor_expression<tensor_type,derived_type> >::value )
241   Если (!detail::all_extents_equal(expr, lhs.extents() ))
242     Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::tensor: expression contains tensors with different shapes.");
244 Операция — #pragma omp parallel for
245 Цикл — for(auto i = 0u; i < lhs.size(); ++i)
246   Записывает в lhs(i) значение expr()(i)
```

<a id="sym-1713119"></a>

## boost::numeric::ublas::detail::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 257 · function

```
void boost::numeric::ublas::detail::eval(tensor_type & lhs,tensor_expression<tensor_type,derived_type> const & expr,unary_fn const fn)
```

AST · строки 257–267

```
260 Если (detail::has_tensor_types< tensor_type, tensor_expression<tensor_type,derived_type> >::value )
261   Если (!detail::all_extents_equal( expr, lhs.extents() ))
262     Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::tensor: expression contains tensors with different shapes.");
264 Операция — #pragma omp parallel for
265 Цикл — for(auto i = 0u; i < lhs.size(); ++i)
266   Вызывает fn(lhs(i), expr()(i))
```

<a id="sym-1713120"></a>

## boost::numeric::ublas::detail::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/expression_evaluation.hpp, строка 279 · function

```
void boost::numeric::ublas::detail::eval(tensor_type & lhs,unary_fn const fn)
```

AST · строки 279–284

```
281 Операция — #pragma omp parallel for
282 Цикл — for(auto i = 0u; i < lhs.size(); ++i)
283   Вызывает fn(lhs(i))
```

<a id="sym-1713121"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 55 · function

```
boost::numeric::ublas::basic_extents::basic_extents()
```

AST · строки 55–58

```
56 Инициализирует — : _base{}
57 Пустое тело функции.
```

<a id="sym-1713122"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 68 · function

```
boost::numeric::ublas::basic_extents::basic_extents(base_type const & b)
```

AST · строки 68–74

```
69 Инициализирует — : _base(b)
71 Если (!this->valid())
72   Выбрасывает исключение — throw std::length_error("Error in basic_extents::basic_extents() : shape tuple is not a valid permutation: has zero elements.");
```

<a id="sym-1713123"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 84 · function

```
boost::numeric::ublas::basic_extents::basic_extents(base_type && b)
```

AST · строки 84–90

```
85 Инициализирует — : _base(std::move(b))
87 Если (!this->valid())
88   Выбрасывает исключение — throw std::length_error("Error in basic_extents::basic_extents() : shape tuple is not a valid permutation: has zero elements.");
```

<a id="sym-1713124"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 100 · function

```
boost::numeric::ublas::basic_extents::basic_extents(std::initializer_list<value_type> l)
```

AST · строки 100–103

```
101 Инициализирует — : basic_extents( base_type(std::move(l)) )
102 Пустое тело функции.
```

<a id="sym-1713125"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 114 · function

```
boost::numeric::ublas::basic_extents::basic_extents(const_iterator first,const_iterator last)
```

AST · строки 114–117

```
115 Инициализирует — : basic_extents ( base_type( first,last ) )
116 Пустое тело функции.
```

<a id="sym-1713126"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 120 · function

```
boost::numeric::ublas::basic_extents::basic_extents(basic_extents const & l)
```

AST · строки 120–123

```
121 Инициализирует — : _base(l._base)
122 Пустое тело функции.
```

<a id="sym-1713127"></a>

## boost::numeric::ublas::basic_extents::basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 126 · function

```
boost::numeric::ublas::basic_extents::basic_extents(basic_extents && l)
```

AST · строки 126–129

```
127 Инициализирует — : _base(std::move(l._base))
128 Пустое тело функции.
```

<a id="sym-1713128"></a>

## boost::numeric::ublas::basic_extents::~basic_extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 131 · prototype

```
boost::numeric::ublas::basic_extents::~basic_extents()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1713129"></a>

## boost::numeric::ublas::basic_extents::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 133 · function

```
basic_extents & boost::numeric::ublas::basic_extents::operator =(basic_extents other)
```

Границы Ctags · строки 133–137

```
135 Вызывает swap (*this, other)
136 Возвращает *this
```

<a id="sym-1713130"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 139 · function

```
void boost::numeric::ublas::swap(basic_extents & lhs,basic_extents & rhs)
```

Передаёт управление std::swap с аргументами lhs._base , rhs._base . Сам вызов записан как отдельная инструкция.

AST · строки 139–141

```
140 Вызывает std::swap(lhs._base , rhs._base )
```

<a id="sym-1713131"></a>

## boost::numeric::ublas::basic_extents::is_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 149 · function

```
bool boost::numeric::ublas::basic_extents::is_scalar() const
```

AST · строки 149–155

```
151 Возвращает _base.size() != 0 && std::all_of(_base.begin(), _base.end(), [](const_reference a){ return a == 1;})
```

<a id="sym-1713132"></a>

## boost::numeric::ublas::basic_extents::is_scalar::__anonf9fc701d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 154 · function

```
boost::numeric::ublas::basic_extents::is_scalar::__anonf9fc701d0102(const_reference a)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает a == 1
```

<a id="sym-1713133"></a>

## boost::numeric::ublas::basic_extents::is_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 161 · function

```
bool boost::numeric::ublas::basic_extents::is_vector() const
```

AST · строки 161–178

```
163 Если (_base.size() == 0)
164   Возвращает false
167 Если (_base.size() == 1)
168   Возвращает _base.at(0) > 1
171 Объявляет — auto greater_one = [](const_reference a){ return a > 1;};
172 Объявляет — auto equal_one = [](const_reference a){ return a == 1;};
174 Возвращает std::any_of(_base.begin(), _base.begin()+2, greater_one) && std::any_of(_base.begin(), _base.begin()+2, equal_one ) && std::all_of(_base.begin()+2, _base.end(), equal_one)
```

<a id="sym-1713134"></a>

## boost::numeric::ublas::basic_extents::is_vector::__anonf9fc701d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 171 · function

```
boost::numeric::ublas::basic_extents::is_vector::__anonf9fc701d0202(const_reference a)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает a > 1
```

<a id="sym-1713135"></a>

## boost::numeric::ublas::basic_extents::is_vector::__anonf9fc701d0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 172 · function

```
boost::numeric::ublas::basic_extents::is_vector::__anonf9fc701d0302(const_reference a)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Возвращает a == 1
```

<a id="sym-1713136"></a>

## boost::numeric::ublas::basic_extents::is_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 184 · function

```
bool boost::numeric::ublas::basic_extents::is_matrix() const
```

AST · строки 184–196

```
186 Если (_base.size() < 2)
187   Возвращает false
190 Объявляет — auto greater_one = [](const_reference a){ return a > 1;};
191 Объявляет — auto equal_one = [](const_reference a){ return a == 1;};
193 Возвращает std::all_of(_base.begin(), _base.begin()+2, greater_one) && std::all_of(_base.begin()+2, _base.end(), equal_one )
```

<a id="sym-1713137"></a>

## boost::numeric::ublas::basic_extents::is_matrix::__anonf9fc701d0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 190 · function

```
boost::numeric::ublas::basic_extents::is_matrix::__anonf9fc701d0402(const_reference a)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает a > 1
```

<a id="sym-1713138"></a>

## boost::numeric::ublas::basic_extents::is_matrix::__anonf9fc701d0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 191 · function

```
boost::numeric::ublas::basic_extents::is_matrix::__anonf9fc701d0502(const_reference a)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает a == 1
```

<a id="sym-1713139"></a>

## boost::numeric::ublas::basic_extents::is_tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 202 · function

```
bool boost::numeric::ublas::basic_extents::is_tensor() const
```

AST · строки 202–211

```
204 Если (_base.size() < 3)
205   Возвращает false
208 Объявляет — auto greater_one = [](const_reference a){ return a > 1;};
210 Возвращает std::any_of(_base.begin()+2, _base.end(), greater_one)
```

<a id="sym-1713140"></a>

## boost::numeric::ublas::basic_extents::is_tensor::__anonf9fc701d0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 208 · function

```
boost::numeric::ublas::basic_extents::is_tensor::__anonf9fc701d0602(const_reference a)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — []
208 Возвращает a > 1
```

<a id="sym-1713141"></a>

## boost::numeric::ublas::basic_extents::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 213 · function

```
const_pointer boost::numeric::ublas::basic_extents::data() const
```

Возвращает результат this->_base.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает this->_base.data()
```

<a id="sym-1713142"></a>

## boost::numeric::ublas::basic_extents::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 218 · function

```
const_reference boost::numeric::ublas::basic_extents::operator [] (size_type p) const
```

Возвращает результат индексирования this->_base значением p. Проверка допустимости индекса внутри оператора [] зависит от типа this->_base.

AST · строки 218–221

```
220 Возвращает this->_base[p]
```

<a id="sym-1713143"></a>

## boost::numeric::ublas::basic_extents::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 223 · function

```
const_reference boost::numeric::ublas::basic_extents::at(size_type p) const
```

Возвращает результат this->_base.at с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает this->_base.at(p)
```

<a id="sym-1713144"></a>

## boost::numeric::ublas::basic_extents::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 228 · function

```
reference boost::numeric::ublas::basic_extents::operator [] (size_type p)
```

Возвращает результат индексирования this->_base значением p. Проверка допустимости индекса внутри оператора [] зависит от типа this->_base.

AST · строки 228–231

```
230 Возвращает this->_base[p]
```

<a id="sym-1713145"></a>

## boost::numeric::ublas::basic_extents::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 233 · function

```
reference boost::numeric::ublas::basic_extents::at(size_type p)
```

Возвращает результат this->_base.at с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает this->_base.at(p)
```

<a id="sym-1713146"></a>

## boost::numeric::ublas::basic_extents::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 239 · function

```
bool boost::numeric::ublas::basic_extents::empty() const
```

Возвращает результат this->_base.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает this->_base.empty()
```

<a id="sym-1713147"></a>

## boost::numeric::ublas::basic_extents::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 244 · function

```
size_type boost::numeric::ublas::basic_extents::size() const
```

Возвращает результат this->_base.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает this->_base.size()
```

<a id="sym-1713148"></a>

## boost::numeric::ublas::basic_extents::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 250 · function

```
bool boost::numeric::ublas::basic_extents::valid() const
```

AST · строки 250–256

```
252 Возвращает this->size() > 1 && std::none_of(_base.begin(), _base.end(), [](const_reference a){ return a == value_type(0); })
```

<a id="sym-1713149"></a>

## boost::numeric::ublas::basic_extents::valid::__anonf9fc701d0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 255 · function

```
boost::numeric::ublas::basic_extents::valid::__anonf9fc701d0702(const_reference a)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает a == value_type(0)
```

<a id="sym-1713150"></a>

## boost::numeric::ublas::basic_extents::product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 259 · function

```
size_type boost::numeric::ublas::basic_extents::product() const
```

AST · строки 259–267

```
261 Если (_base.empty())
262   Возвращает 0
265 Возвращает std::accumulate(_base.begin(), _base.end(), 1ul, std::multiplies<>())
```

<a id="sym-1713151"></a>

## boost::numeric::ublas::basic_extents::squeeze

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 281 · function

```
basic_extents boost::numeric::ublas::basic_extents::squeeze() const
```

AST · строки 281–292

```
283 Если (this->size() <= 2)
284   Возвращает *this
287 Объявляет — auto new_extent = basic_extents{};
288 Объявляет — auto insert_iter = std::back_insert_iterator<typename basic_extents::base_type>(new_extent._base);
289 Вызывает std::remove_copy(this->_base.begin(), this->_base.end(), insert_iter ,value_type{1})
290 Возвращает new_extent
```

<a id="sym-1713152"></a>

## boost::numeric::ublas::basic_extents::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 294 · function

```
void boost::numeric::ublas::basic_extents::clear()
```

Передаёт управление this->_base.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает this->_base.clear()
```

<a id="sym-1713153"></a>

## boost::numeric::ublas::basic_extents::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 299 · function

```
bool boost::numeric::ublas::basic_extents::operator ==(basic_extents const & b) const
```

Результат определяет оператор == для левого операнда _base и правого операнда b._base.

AST · строки 299–302

```
301 Возвращает _base == b._base
```

<a id="sym-1713154"></a>

## boost::numeric::ublas::basic_extents::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 304 · function

```
bool boost::numeric::ublas::basic_extents::operator !=(basic_extents const & b) const
```

AST · строки 304–307

```
306 Возвращает !( _base == b._base )
```

<a id="sym-1713155"></a>

## boost::numeric::ublas::basic_extents::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 310 · function

```
const_iterator boost::numeric::ublas::basic_extents::begin() const
```

Возвращает результат _base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает _base.begin()
```

<a id="sym-1713156"></a>

## boost::numeric::ublas::basic_extents::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 316 · function

```
const_iterator boost::numeric::ublas::basic_extents::end() const
```

Возвращает результат _base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает _base.end()
```

<a id="sym-1713157"></a>

## boost::numeric::ublas::basic_extents::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/extents.hpp, строка 321 · function

```
base_type const & boost::numeric::ublas::basic_extents::base() const
```

Границы Ctags · строки 321–321

```
321 Возвращает _base
```

<a id="sym-1713158"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 58 · function

```
auto boost::numeric::ublas::prod(tensor<V,F,A1> const & a,vector<V,A2> const & b,const std::size_t m)
```

AST · строки 58–104

```
61 Операция — using tensor_type = tensor<V,F,A1>;
62 Операция — using extents_type = typename tensor_type::extents_type;
63 Операция — using ebase_type = typename extents_type::base_type;
64 Операция — using value_type = typename tensor_type::value_type;
65 Операция — using size_type = typename extents_type::value_type;
67 Объявляет — auto const p = std::size_t(a.rank());
69 Если ( m == 0)
70   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttv): contraction mode must be greater than zero.");
72 Если ( p < m )
73   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttv): rank of tensor must be greater than or equal to the modus.");
75 Если ( p == 0)
76   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttv): rank of tensor must be greater than zero.");
78 Если ( a.empty() )
79   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttv): first argument tensor should not be empty.");
81 Если ( b.size() == 0)
82   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttv): second argument vector should not be empty.");
85 Объявляет — auto nc = ebase_type(std::max(p-1, size_type(2)) , size_type(1));
86 Объявляет — auto nb = ebase_type{b.size(),1};
89 Цикл — for(auto i = 0u, j = 0u; i < p; ++i)
90   Если (i != m-1)
91     Записывает в nc[j++] значение a.extents().at(i)
93 Объявляет — auto c = tensor_type(extents_type(nc),value_type{});
95 Объявляет — auto bb = &(b(0));
97 Вызывает ttv(m, p, c.data(), c.extents().data(), c.strides().data(), a.data(), a.extents().data(), a.strides().data(), bb, nb.data(), nb.data())
103 Возвращает c
```

<a id="sym-1713159"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 121 · function

```
auto boost::numeric::ublas::prod(tensor<V,F,A1> const & a,matrix<V,F,A2> const & b,const std::size_t m)
```

AST · строки 121–165

```
124 Операция — using tensor_type = tensor<V,F,A1>;
125 Операция — using extents_type = typename tensor_type::extents_type;
126 Операция — using strides_type = typename tensor_type::strides_type;
127 Операция — using value_type = typename tensor_type::value_type;
130 Объявляет — auto const p = a.rank();
132 Если ( m == 0)
133   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttm): contraction mode must be greater than zero.");
135 Если ( p < m || m > a.extents().size())
136   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttm): rank of the tensor must be greater equal the modus.");
138 Если ( p == 0)
139   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttm): rank of the tensor must be greater than zero.");
141 Если ( a.empty() )
142   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttm): first argument tensor should not be empty.");
144 Если ( b.size1()*b.size2() == 0)
145   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::prod(ttm): second argument matrix should not be empty.");
148 Объявляет — auto nc = a.extents().base();
149 Объявляет — auto nb = extents_type {b.size1(),b.size2()};
150 Объявляет — auto wb = strides_type (nb);
152 Записывает в nc[m-1] значение nb[0]
154 Объявляет — auto c = tensor_type(extents_type(nc),value_type{});
156 Объявляет — auto bb = &(b(0,0));
158 Вызывает ttm(m, p, c.data(), c.extents().data(), c.strides().data(), a.data(), a.extents().data(), a.strides().data(), bb, nb.data(), wb.data())
164 Возвращает c
```

<a id="sym-1713160"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 185 · function

```
auto boost::numeric::ublas::prod(tensor<V,F,A1> const & a,tensor<V,F,A2> const & b,std::vector<std::size_t> const & phia,std::vector<std::size_t> const & phib)
```

AST · строки 185–267

```
189 Операция — using tensor_type = tensor<V,F,A1>;
190 Операция — using extents_type = typename tensor_type::extents_type;
191 Операция — using value_type = typename tensor_type::value_type;
192 Операция — using size_type = typename extents_type::value_type;
194 Объявляет — auto const pa = a.rank();
195 Объявляет — auto const pb = b.rank();
197 Объявляет — auto const q = size_type(phia.size());
199 Если (pa == 0ul)
200   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: order of left-hand side tensor must be greater than 0.");
201 Если (pb == 0ul)
202   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: order of right-hand side tensor must be greater than 0.");
203 Если (pa < q)
204   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: number of contraction dimensions cannot be greater than the order of the left-hand side tensor.");
205 Если (pb < q)
206   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: number of contraction dimensions cannot be greater than the order of the right-hand side tensor.");
208 Если (q != phib.size())
209   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: permutation tuples must have the same length.");
211 Если (pa < phia.size())
212   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: permutation tuple for the left-hand side tensor cannot be greater than the corresponding order.");
213 Если (pb < phib.size())
214   Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: permutation tuple for the right-hand side tensor cannot be greater than the corresponding order.");
217 Объявляет — auto const& na = a.extents();
218 Объявляет — auto const& nb = b.extents();
220 Цикл — for(auto i = 0ul; i < q; ++i)
221   Если ( na.at(phia.at(i)-1) != nb.at(phib.at(i)-1))
222     Выбрасывает исключение — throw std::runtime_error("error in ublas::prod: permutations of the extents are not correct.");
224 Объявляет — auto const r = pa - q;
225 Объявляет — auto const s = pb - q;
228 Объявляет — std::vector<std::size_t> phia1(pa), phib1(pb);
229 Вызывает std::iota(phia1.begin(), phia1.end(), 1ul)
230 Вызывает std::iota(phib1.begin(), phib1.end(), 1ul)
232 Объявляет — std::vector<std::size_t> nc( std::max ( r+s , size_type(2) ), size_type(1) );
234 Цикл — for(auto i = 0ul; i < phia.size(); ++i)
235   Записывает в * std::remove(phia1.begin(), phia1.end(), phia.at(i)) значение phia.at(i)
239 Вызывает assert(phia1.size() == pa)
241 Цикл — for(auto i = 0ul; i < r; ++i)
242   Записывает в nc[ i ] значение na[ phia1[ i ] - 1 ]
244 Цикл — for(auto i = 0ul; i < phib.size(); ++i)
245   Записывает в * std::remove(phib1.begin(), phib1.end(), phib.at(i)) значение phib.at(i)
248 Вызывает assert(phib1.size() == pb)
250 Цикл — for(auto i = 0ul; i < s; ++i)
251   Записывает в nc[ r + i ] значение nb[ phib1[ i ] - 1 ]
255 Вызывает assert( phia1.size() == pa )
256 Вызывает assert( phib1.size() == pb )
258 Объявляет — auto c = tensor_type(extents_type(nc), value_type{});
260 Вызывает ttt(pa, pb, q, phia1.data(), phib1.data(), c.data(), c.extents().data(), c.strides().data(), a.data(), a.extents().data(), a.strides().data(), b.data(), b.extents().data(), b.strides().data())
266 Возвращает c
```

<a id="sym-1713161"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 289 · function

```
auto boost::numeric::ublas::prod(tensor<V,F,A1> const & a,tensor<V,F,A2> const & b,std::vector<std::size_t> const & phi)
```

Возвращает результат prod с аргументами a, b, phi, phi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–293

```
292 Возвращает prod(a, b, phi, phi)
```

<a id="sym-1713162"></a>

## boost::numeric::ublas::inner_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 308 · function

```
auto boost::numeric::ublas::inner_prod(tensor<V,F,A1> const & a,tensor<V,F,A2> const & b)
```

AST · строки 308–324

```
310 Операция — using value_type = typename tensor<V,F,A1>::value_type;
312 Если ( a.rank() != b.rank() )
313   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::inner_prod: Rank of both tensors must be the same.");
315 Если ( a.empty() || b.empty())
316   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::inner_prod: Tensors should not be empty.");
318 Если ( a.extents() != b.extents())
319   Выбрасывает исключение — throw std::length_error("error in boost::numeric::ublas::inner_prod: Tensor extents should be the same.");
321 Возвращает inner(a.rank(), a.extents().data(), a.data(), a.strides().data(), b.data(), b.strides().data(), value_type{0})
```

<a id="sym-1713163"></a>

## boost::numeric::ublas::outer_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 338 · function

```
auto boost::numeric::ublas::outer_prod(tensor<V,F,A1> const & a,tensor<V,F,A2> const & b)
```

AST с фрагментами · строки 338–360

```
340 Операция — using tensor_type = tensor<V,F,A1>;
341 Операция — using extents_type = typename tensor_type::extents_type;
343 Если ( a.empty() || b.empty() )
344   Выбрасывает исключение — throw std::runtime_error("error in boost::numeric::ublas::outer_prod: tensors should not be empty.");
346 Объявляет — auto nc = typename extents_type::base_type(a.rank() + b.rank());
347 Цикл — for(auto i = 0u; i < a.rank(); ++i)
348   Записывает в nc.at(i) значение a.extents().at(i)
350 Цикл — for(auto i = 0u; i < b.rank(); ++i)
351   Записывает в nc.at(a.rank()+i) значение b.extents().at(i)
353 Объявляет — auto c = tensor_type(extents_type(nc));
355 Вызывает outer(c.data(), c.rank(), c.extents().data(), c.strides().data(), a.data(), a.rank(), a.extents().data(), a.strides().data(), b.data(), b.rank(), b.extents().data(), b.strides().data())
359 Возвращает c
```

<a id="sym-1713164"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 375 · function

```
auto boost::numeric::ublas::trans(tensor<V,F,A> const & a,std::vector<std::size_t> const & tau)
```

AST с фрагментами · строки 375–411

```
377 Операция — using tensor_type = tensor<V,F,A>;
378 Операция — using extents_type = typename tensor_type::extents_type;
381 Если ( a.empty() )
382   Возвращает tensor<V,F,A>{}
384 Объявляет — auto const p = a.rank();
385 Объявляет — auto const& na = a.extents();
387 Объявляет — auto nc = typename extents_type::base_type (p);
388 Цикл — for(auto i = 0u; i < p; ++i)
389   Записывает в nc.at(tau.at(i)-1) значение na.at(i)
393 Объявляет — auto c = tensor_type(extents_type(nc));
396 Вызывает trans( a.rank(), a.extents().data(), tau.data(), c.data(), c.strides().data(), a.data(), a.strides().data())
410 Возвращает c
```

<a id="sym-1713165"></a>

## boost::numeric::ublas::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 427 · function

```
auto boost::numeric::ublas::norm(detail::tensor_expression<T,D> const & expr)
```

AST · строки 427–440

```
430 Операция — using tensor_type = typename detail::tensor_expression<T,D>::tensor_type;
431 Операция — using value_type = typename tensor_type::value_type;
433 Объявляет — auto a = tensor_type( expr );
435 Если ( a.empty() )
436   Выбрасывает исключение — throw std::runtime_error("error in boost::numeric::ublas::norm: tensors should not be empty.");
438 Возвращает std::sqrt( accumulate( a.order(), a.extents().data(), a.data(), a.strides().data(), value_type{}, [](auto const& l, auto const& r){ return l + r*r; } ) )
```

<a id="sym-1713166"></a>

## boost::numeric::ublas::norm::__anonf536f9eb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 439 · function

```
boost::numeric::ublas::norm::__anonf536f9eb0102(auto const& l, auto const& r)
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — []
439 Возвращает l + r*r
```

<a id="sym-1713167"></a>

## boost::numeric::ublas::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 450 · function

```
auto boost::numeric::ublas::real(detail::tensor_expression<T,D> const & expr)
```

AST · строки 450–452

```
451 Возвращает detail::make_unary_tensor_expression<T> (expr(), [] (auto const& l) { return std::real( l ); } )
```

<a id="sym-1713168"></a>

## boost::numeric::ublas::real::__anonf536f9eb0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 451 · function

```
boost::numeric::ublas::real::__anonf536f9eb0202(auto const& l)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — []
451 Возвращает std::real( l )
```

<a id="sym-1713169"></a>

## boost::numeric::ublas::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 460 · function

```
auto boost::numeric::ublas::real(detail::tensor_expression<tensor<std::complex<V>,F,A>,D> const & expr)
```

AST · строки 460–474

```
462 Операция — using tensor_complex_type = tensor<std::complex<V>,F,A>;
463 Операция — using tensor_type = tensor<V,F,typename storage_traits<A>::template rebind<V>>;
465 Если ( detail::retrieve_extents( expr ).empty() )
466   Выбрасывает исключение — throw std::runtime_error("error in boost::numeric::ublas::real: tensors should not be empty.");
468 Объявляет — auto a = tensor_complex_type( expr );
469 Объявляет — auto c = tensor_type( a.extents() );
471 Вызывает std::transform( a.begin(), a.end(), c.begin(), [](auto const& l){ return std::real(l) ; } )
473 Возвращает c
```

<a id="sym-1713170"></a>

## boost::numeric::ublas::real::__anonf536f9eb0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 471 · function

```
boost::numeric::ublas::real::__anonf536f9eb0302(auto const& l)
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — []
471 Возвращает std::real(l)
```

<a id="sym-1713171"></a>

## boost::numeric::ublas::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 483 · function

```
auto boost::numeric::ublas::imag(detail::tensor_expression<T,D> const & lhs)
```

AST · строки 483–485

```
484 Возвращает detail::make_unary_tensor_expression<T> (lhs(), [] (auto const& l) { return std::imag( l ); } )
```

<a id="sym-1713172"></a>

## boost::numeric::ublas::imag::__anonf536f9eb0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 484 · function

```
boost::numeric::ublas::imag::__anonf536f9eb0402(auto const& l)
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — []
484 Возвращает std::imag( l )
```

<a id="sym-1713173"></a>

## boost::numeric::ublas::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 494 · function

```
auto boost::numeric::ublas::imag(detail::tensor_expression<tensor<std::complex<V>,F,A>,D> const & expr)
```

AST · строки 494–508

```
496 Операция — using tensor_complex_type = tensor<std::complex<V>,F,A>;
497 Операция — using tensor_type = tensor<V,F,typename storage_traits<A>::template rebind<V>>;
499 Если ( detail::retrieve_extents( expr ).empty() )
500   Выбрасывает исключение — throw std::runtime_error("error in boost::numeric::ublas::real: tensors should not be empty.");
502 Объявляет — auto a = tensor_complex_type( expr );
503 Объявляет — auto c = tensor_type( a.extents() );
505 Вызывает std::transform( a.begin(), a.end(), c.begin(), [](auto const& l){ return std::imag(l) ; } )
507 Возвращает c
```

<a id="sym-1713174"></a>

## boost::numeric::ublas::imag::__anonf536f9eb0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 505 · function

```
boost::numeric::ublas::imag::__anonf536f9eb0502(auto const& l)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — []
505 Возвращает std::imag(l)
```

<a id="sym-1713175"></a>

## boost::numeric::ublas::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 516 · function

```
auto boost::numeric::ublas::conj(detail::tensor_expression<T,D> const & expr)
```

AST · строки 516–537

```
518 Операция — using tensor_type = T;
519 Операция — using value_type = typename tensor_type::value_type;
520 Операция — using layout_type = typename tensor_type::layout_type;
521 Операция — using array_type = typename tensor_type::array_type;
523 Операция — using new_value_type = std::complex<value_type>;
524 Операция — using new_array_type = typename storage_traits<array_type>::template rebind<new_value_type>;
526 Операция — using tensor_complex_type = tensor<new_value_type,layout_type, new_array_type>;
528 Если ( detail::retrieve_extents( expr ).empty() )
529   Выбрасывает исключение — throw std::runtime_error("error in boost::numeric::ublas::conj: tensors should not be empty.");
531 Объявляет — auto a = tensor_type( expr );
532 Объявляет — auto c = tensor_complex_type( a.extents() );
534 Вызывает std::transform( a.begin(), a.end(), c.begin(), [](auto const& l){ return std::conj(l) ; } )
536 Возвращает c
```

<a id="sym-1713176"></a>

## boost::numeric::ublas::conj::__anonf536f9eb0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 534 · function

```
boost::numeric::ublas::conj::__anonf536f9eb0602(auto const& l)
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — []
534 Возвращает std::conj(l)
```

<a id="sym-1713177"></a>

## boost::numeric::ublas::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 546 · function

```
auto boost::numeric::ublas::conj(detail::tensor_expression<tensor<std::complex<V>,F,A>,D> const & expr)
```

AST · строки 546–549

```
548 Возвращает detail::make_unary_tensor_expression<tensor<std::complex<V>,F,A>> (expr(), [] (auto const& l) { return std::conj( l ); } )
```

<a id="sym-1713178"></a>

## boost::numeric::ublas::conj::__anonf536f9eb0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/functions.hpp, строка 548 · function

```
boost::numeric::ublas::conj::__anonf536f9eb0702(auto const& l)
```

Лямбда AST · строки 548–548

```
548 Захват лямбды — []
548 Возвращает std::conj( l )
```

<a id="sym-1713179"></a>

## boost::numeric::ublas::index::index_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 36 · function

```
bool boost::numeric::ublas::index::index_type::operator ==(std::size_t other) const
```

Результат определяет оператор == для левого операнда value и правого операнда other.

AST · строки 36–36

```
36 Возвращает value == other
```

<a id="sym-1713180"></a>

## boost::numeric::ublas::index::index_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 37 · function

```
bool boost::numeric::ublas::index::index_type::operator !=(std::size_t other) const
```

Результат определяет оператор != для левого операнда value и правого операнда other.

AST · строки 37–37

```
37 Возвращает value != other
```

<a id="sym-1713181"></a>

## boost::numeric::ublas::index::index_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 40 · function

```
bool boost::numeric::ublas::index::index_type::operator ==(index_type<K>) const
```

Результат определяет оператор == для левого операнда I и правого операнда K.

AST · строки 40–40

```
40 Возвращает I==K
```

<a id="sym-1713182"></a>

## boost::numeric::ublas::index::index_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 42 · function

```
bool boost::numeric::ublas::index::index_type::operator !=(index_type<K>) const
```

Результат определяет оператор != для левого операнда I и правого операнда K.

AST · строки 42–42

```
42 Возвращает I!=K
```

<a id="sym-1713183"></a>

## boost::numeric::ublas::index::index_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 44 · function

```
bool boost::numeric::ublas::index::index_type::operator ==(index_type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1713184"></a>

## boost::numeric::ublas::index::index_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 45 · function

```
bool boost::numeric::ublas::index::index_type::operator !=(index_type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1713185"></a>

## boost::numeric::ublas::index::index_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/index.hpp, строка 47 · function

```
std::size_t boost::numeric::ublas::index::index_type::operator ()() const
```

AST · строки 47–47

```
47 Возвращает I
```

<a id="sym-1713186"></a>

## boost::numeric::ublas::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 48 · prototype

```
boost::numeric::ublas::multi_index::multi_index()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1713187"></a>

## boost::numeric::ublas::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 51 · function

```
boost::numeric::ublas::multi_index::multi_index(index::index_type<I> const & i,indexes...is)
```

AST · строки 51–59

```
52 Инициализирует — : _base{i(), is()... }
54 Операция — static_assert( sizeof...(is)+1 == N, "Static assert in boost::numeric::ublas::multi_index: number of constructor arguments is not equal to the template parameter." );
57 Операция — static_assert( valid_multi_index<std::tuple<index::index_type<I>, indexes ...> >::value, "Static assert in boost::numeric::ublas::multi_index: indexes occur twice in multi-index." );
```

<a id="sym-1713188"></a>

## boost::numeric::ublas::multi_index::multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 61 · function

```
boost::numeric::ublas::multi_index::multi_index(multi_index const & other)
```

AST · строки 61–64

```
62 Инициализирует — : _base(other._base)
63 Пустое тело функции.
```

<a id="sym-1713189"></a>

## boost::numeric::ublas::multi_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 66 · function

```
multi_index & boost::numeric::ublas::multi_index::operator =(multi_index const & other)
```

Границы Ctags · строки 66–70

```
68 Записывает в this->_base значение other._base
69 Возвращает *this
```

<a id="sym-1713190"></a>

## boost::numeric::ublas::multi_index::~multi_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 72 · prototype

```
boost::numeric::ublas::multi_index::~multi_index()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1713191"></a>

## boost::numeric::ublas::multi_index::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 74 · function

```
auto const & boost::numeric::ublas::multi_index::base() const
```

Границы Ctags · строки 74–74

```
74 Возвращает _base
```

<a id="sym-1713192"></a>

## boost::numeric::ublas::multi_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 75 · function

```
auto boost::numeric::ublas::multi_index::size() const
```

Возвращает результат _base.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает _base.size()
```

<a id="sym-1713193"></a>

## boost::numeric::ublas::multi_index::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 76 · function

```
auto boost::numeric::ublas::multi_index::at(std::size_t i) const
```

Возвращает результат _base.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает _base.at(i)
```

<a id="sym-1713194"></a>

## boost::numeric::ublas::multi_index::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 77 · function

```
auto boost::numeric::ublas::multi_index::operator [](std::size_t i) const
```

Возвращает результат _base.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает _base.at(i)
```

<a id="sym-1713195"></a>

## boost::numeric::ublas::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 84 · function

```
auto boost::numeric::ublas::get(multi_index<N> const & m)
```

AST · строки 84–84

```
84 Возвращает std::get<K>(m.base())
```

<a id="sym-1713196"></a>

## boost::numeric::ublas::array_to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index.hpp, строка 87 · function

```
auto boost::numeric::ublas::array_to_vector(multi_index<M> const & lhs,multi_index<N> const & rhs)
```

AST · строки 87–100

```
89 Операция — using vtype = std::vector<std::size_t>;
91 Объявляет — auto pair_of_vector = std::make_pair( vtype {}, vtype{} );
93 Цикл — for(auto i = 0u; i < N; ++i)
94   Цикл — for(auto j = 0u; j < M; ++j)
95     Если ( lhs.at(i) == rhs.at(j) && lhs.at(i) != boost::numeric::ublas::index::_())
96       Операция — pair_of_vector.first .push_back( i+1 ), pair_of_vector.second.push_back( j+1 )
99 Возвращает pair_of_vector
```

<a id="sym-1713197"></a>

## boost::numeric::ublas::detail::index_position_pairs_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 255 · function

```
void boost::numeric::ublas::detail::index_position_pairs_impl::run(array_type & out,tuple_left const & lhs,tuple_right const & rhs,std::size_t p)
```

AST · строки 255–264

```
257 Операция — using index_type = std::tuple_element_t<r-1,tuple_left>;
258 Операция — using has_index_type = has_index<index_type, tuple_right>;
259 Операция — using get_index_type = index_position<index_type,tuple_right>;
260 Операция — using next_type = index_position_pairs_impl<r+1,m>;
261 Если ( has_index_type::value && index_type::value != 0)
262   Записывает в out[p++] значение std::make_pair(r-1,get_index_type::value)
263 Вызывает next_type::run( out, lhs, rhs, p )
```

<a id="sym-1713198"></a>

## boost::numeric::ublas::detail::index_position_pairs_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 271 · function

```
void boost::numeric::ublas::detail::index_position_pairs_impl::run(array_type & out,tuple_left const &,tuple_right const &,std::size_t p)
```

AST · строки 271–278

```
273 Операция — using index_type = std::tuple_element_t<m-1,tuple_left>;
274 Операция — using has_index_type = has_index<index_type, tuple_right>;
275 Операция — using get_index_type = index_position<index_type, tuple_right>;
276 Если ( has_index_type::value && index_type::value != 0 )
277   Записывает в out[p] значение std::make_pair(m-1,get_index_type::value)
```

<a id="sym-1713199"></a>

## boost::numeric::ublas::detail::index_position_pairs_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 285 · function

```
void boost::numeric::ublas::detail::index_position_pairs_impl::run(array_type &,tuple_left const &,tuple_right const &,std::size_t)
```

AST · строки 285–286

```
286 Пустое тело функции.
```

<a id="sym-1713200"></a>

## boost::numeric::ublas::index_position_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 306 · function

```
auto boost::numeric::ublas::index_position_pairs(tuple_left const & lhs,tuple_right const & rhs)
```

AST · строки 306–314

```
308 Операция — using pair_type = std::pair<std::size_t,std::size_t>;
309 Объявляет — constexpr auto m = std::tuple_size<tuple_left >::value;
310 Объявляет — constexpr auto p = number_equal_indexes<tuple_left, tuple_right>::value;
311 Объявляет — auto array = std::array<pair_type,p>{};
312 Вызывает detail::index_position_pairs_impl<1,m>::run(array, lhs, rhs,0)
313 Возвращает array
```

<a id="sym-1713201"></a>

## boost::numeric::ublas::detail::array_to_vector_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 332 · function

```
auto boost::numeric::ublas::detail::array_to_vector_impl(array_type const & array,std::index_sequence<R...>)
```

AST · строки 332–337

```
334 Возвращает std::make_pair( std::vector<std::size_t>{std::get<0>( std::get<R>(array) )+1 ...} , std::vector<std::size_t>{std::get<1>( std::get<R>(array) )+1 ...} )
```

<a id="sym-1713202"></a>

## boost::numeric::ublas::array_to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multi_index_utility.hpp, строка 352 · function

```
auto boost::numeric::ublas::array_to_vector(std::array<pair_type,N> const & array)
```

AST · строки 352–356

```
354 Объявляет — constexpr auto sequence = std::make_index_sequence<N>{};
355 Возвращает detail::array_to_vector_impl( array, sequence )
```

<a id="sym-1713203"></a>

## boost::numeric::ublas::detail::recursive::ttt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 53 · function

```
void boost::numeric::ublas::detail::recursive::ttt(SizeType const k,SizeType const r,SizeType const s,SizeType const q,SizeType const * const phia,SizeType const * const phib,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 53–84

```
60 Если (k < r)
62   Вызывает assert(nc[k] == na[phia[k]-1])
63   Цикл — for(size_t ic = 0u; ic < nc[k]; a += wa[phia[k]-1], c += wc[k], ++ic)
64     Вызывает ttt(k+1, r, s, q, phia,phib, c, nc, wc, a, na, wa, b, nb, wb)
66 Иначе
66   Если (k < r+s)
68     Вызывает assert(nc[k] == nb[phib[k-r]-1])
69     Цикл — for(size_t ic = 0u; ic < nc[k]; b += wb[phib[k-r]-1], c += wc[k], ++ic)
70       Вызывает ttt(k+1, r, s, q, phia, phib, c, nc, wc, a, na, wa, b, nb, wb)
72   Иначе
72     Если (k < r+s+q-1)
74       Вызывает assert(na[phia[k-s]-1] == nb[phib[k-r]-1])
75       Цикл — for(size_t ia = 0u; ia < na[phia[k-s]-1]; a += wa[phia[k-s]-1], b += wb[phib[k-r]-1], ++ia)
76         Вызывает ttt(k+1, r, s, q, phia, phib, c, nc, wc, a, na, wa, b, nb, wb)
78     Иначе
80       Вызывает assert(na[phia[k-s]-1] == nb[phib[k-r]-1])
81       Цикл — for(size_t ia = 0u; ia < na[phia[k-s]-1]; a += wa[phia[k-s]-1], b += wb[phib[k-r]-1], ++ia)
82         Обновляет *c операцией += с *a * *b
```

<a id="sym-1713204"></a>

## boost::numeric::ublas::detail::recursive::ttt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 117 · function

```
void boost::numeric::ublas::detail::recursive::ttt(SizeType const k,SizeType const r,SizeType const s,SizeType const q,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 117–147

```
123 Если (k < r)
125   Вызывает assert(nc[k] == na[k])
126   Цикл — for(size_t ic = 0u; ic < nc[k]; a += wa[k], c += wc[k], ++ic)
127     Вызывает ttt(k+1, r, s, q, c, nc, wc, a, na, wa, b, nb, wb)
129 Иначе
129   Если (k < r+s)
131     Вызывает assert(nc[k] == nb[k-r])
132     Цикл — for(size_t ic = 0u; ic < nc[k]; b += wb[k-r], c += wc[k], ++ic)
133       Вызывает ttt(k+1, r, s, q, c, nc, wc, a, na, wa, b, nb, wb)
135   Иначе
135     Если (k < r+s+q-1)
137       Вызывает assert(na[k-s] == nb[k-r])
138       Цикл — for(size_t ia = 0u; ia < na[k-s]; a += wa[k-s], b += wb[k-r], ++ia)
139         Вызывает ttt(k+1, r, s, q, c, nc, wc, a, na, wa, b, nb, wb)
141     Иначе
143       Вызывает assert(na[k-s] == nb[k-r])
144       Цикл — for(size_t ia = 0u; ia < na[k-s]; a += wa[k-s], b += wb[k-r], ++ia)
145         Обновляет *c операцией += с *a * *b
```

<a id="sym-1713205"></a>

## boost::numeric::ublas::detail::recursive::ttm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 170 · function

```
void boost::numeric::ublas::detail::recursive::ttm(SizeType const m,SizeType const r,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 170–196

```
176 Если (r == m)
177   Вызывает ttm(m, r-1, c, nc, wc, a, na, wa, b, nb, wb)
179 Иначе
179   Если (r == 0)
180     Цикл — for(auto i0 = 0ul; i0 < nc[0]; c += wc[0], a += wa[0], ++i0)
181       Объявляет — auto cm = c;
182       Объявляет — auto b0 = b;
183       Цикл — for(auto i0 = 0ul; i0 < nc[m]; cm += wc[m], b0 += wb[0], ++i0)
184         Объявляет — auto am = a;
185         Объявляет — auto b1 = b0;
186         Цикл — for(auto i1 = 0ul; i1 < nb[1]; am += wa[m], b1 += wb[1], ++i1)
187           Обновляет *cm операцией += с *am * *b1
192   Иначе
193     Цикл — for(auto i = 0ul; i < na[r]; c += wc[r], a += wa[r], ++i)
194       Вызывает ttm(m, r-1, c, nc, wc, a, na, wa, b, nb, wb)
```

<a id="sym-1713206"></a>

## boost::numeric::ublas::detail::recursive::ttm0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 217 · function

```
void boost::numeric::ublas::detail::recursive::ttm0(SizeType const r,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 217–243

```
223 Если (r > 1)
224   Цикл — for(auto i = 0ul; i < na[r]; c += wc[r], a += wa[r], ++i)
225     Вызывает ttm0(r-1, c, nc, wc, a, na, wa, b, nb, wb)
227 Иначе
228   Цикл — for(auto i1 = 0ul; i1 < nc[1]; c += wc[1], a += wa[1], ++i1)
229     Объявляет — auto cm = c;
230     Объявляет — auto b0 = b;
232     Цикл — for(auto i0 = 0ul; i0 < nc[0]; cm += wc[0], b0 += wb[0], ++i0)
234       Объявляет — auto am = a;
235       Объявляет — auto b1 = b0;
236       Цикл — for(auto i1 = 0u; i1 < nb[1]; am += wa[0], b1 += wb[1], ++i1)
238         Обновляет *cm операцией += с *am * *b1
```

<a id="sym-1713207"></a>

## boost::numeric::ublas::detail::recursive::ttv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 271 · function

```
void boost::numeric::ublas::detail::recursive::ttv(SizeType const m,SizeType const r,SizeType const q,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b)
```

AST · строки 271–291

```
277 Если (r == m)
278   Вызывает ttv(m, r-1, q, c, nc, wc, a, na, wa, b)
280 Иначе
280   Если (r == 0)
281     Цикл — for(auto i0 = 0u; i0 < na[0]; c += wc[0], a += wa[0], ++i0)
282       Объявляет — auto c1 = c;
282       Объявляет — auto a1 = a;
282       Объявляет — auto b1 = b;
283       Цикл — for(auto im = 0u; im < na[m]; a1 += wa[m], ++b1, ++im)
284         Обновляет *c1 операцией += с *a1 * *b1
287   Иначе
288     Цикл — for(auto i = 0u; i < na[r]; c += wc[q], a += wa[r], ++i)
289       Вызывает ttv(m, r-1, q-1, c, nc, wc, a, na, wa, b)
```

<a id="sym-1713208"></a>

## boost::numeric::ublas::detail::recursive::ttv0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 311 · function

```
void boost::numeric::ublas::detail::recursive::ttv0(SizeType const r,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b)
```

AST · строки 311–329

```
317 Если (r > 1)
318   Цикл — for(auto i = 0u; i < na[r]; c += wc[r-1], a += wa[r], ++i)
319     Вызывает ttv0(r-1, c, nc, wc, a, na, wa, b)
321 Иначе
322   Цикл — for(auto i1 = 0u; i1 < na[1]; c += wc[0], a += wa[1], ++i1)
324     Объявляет — auto c1 = c;
324     Объявляет — auto a1 = a;
324     Объявляет — auto b1 = b;
325     Цикл — for(auto i0 = 0u; i0 < na[0]; a1 += wa[0], ++b1, ++i0)
326       Обновляет *c1 операцией += с *a1 * *b1
```

<a id="sym-1713209"></a>

## boost::numeric::ublas::detail::recursive::mtv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 348 · function

```
void boost::numeric::ublas::detail::recursive::mtv(SizeType const m,PointerOut c,SizeType const * const,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b)
```

AST · строки 348–361

```
354 Объявляет — const auto o = (m == 0) ? 1 : 0;
356 Цикл — for(auto io = 0u; io < na[o]; c += wc[o], a += wa[o], ++io)
357   Объявляет — auto c1 = c;
357   Объявляет — auto a1 = a;
357   Объявляет — auto b1 = b;
358   Цикл — for(auto im = 0u; im < na[m]; a1 += wa[m], ++b1, ++im)
359     Обновляет *c1 операцией += с *a1 * *b1
```

<a id="sym-1713210"></a>

## boost::numeric::ublas::detail::recursive::mtm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 381 · function

```
void boost::numeric::ublas::detail::recursive::mtm(PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 381–406

```
388 Вызывает assert(nc[0] == na[0])
389 Вызывает assert(nc[1] == nb[1])
390 Вызывает assert(na[1] == nb[0])
392 Объявляет — auto cj = c;
392 Объявляет — auto bj = b;
393 Цикл — for(auto j = 0u; j < nc[1]; cj += wc[1], bj += wb[1], ++j)
395   Объявляет — auto bk = bj;
395   Объявляет — auto ak = a;
396   Цикл — for(auto k = 0u; k < na[1]; ak += wa[1], bk += wb[0], ++k)
398     Объявляет — auto ci = cj;
398     Объявляет — auto ai = ak;
399     Цикл — for(auto i = 0u; i < na[0]; ai += wa[0], ci += wc[0], ++i)
400       Обновляет *ci операцией += с *ai * *bk
```

<a id="sym-1713211"></a>

## boost::numeric::ublas::detail::recursive::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 426 · function

```
value_t boost::numeric::ublas::detail::recursive::inner(SizeType const r,SizeType const * const n,PointerIn1 a,SizeType const * const wa,PointerIn2 b,SizeType const * const wb,value_t v)
```

AST · строки 426–438

```
431 Если (r == 0)
432   Цикл — for(auto i0 = 0u; i0 < n[0]; a += wa[0], b += wb[0], ++i0)
433     Обновляет v операцией += с *a * *b
434 Иначе
435   Цикл — for(auto ir = 0u; ir < n[r]; a += wa[r], b += wb[r], ++ir)
436     Записывает в v значение inner(r-1, n, a, wa, b, wb, v)
437 Возвращает v
```

<a id="sym-1713212"></a>

## boost::numeric::ublas::detail::recursive::outer_2x2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 442 · function

```
void boost::numeric::ublas::detail::recursive::outer_2x2(SizeType const pa,PointerOut c,SizeType const * const,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 442–466

```
451 Цикл — for(auto ib1 = 0u; ib1 < nb[1]; b += wb[1], c += wc[pa+1], ++ib1)
452   Объявляет — auto c2 = c;
453   Объявляет — auto b0 = b;
454   Цикл — for(auto ib0 = 0u; ib0 < nb[0]; b0 += wb[0], c2 += wc[pa], ++ib0)
455     Объявляет — const auto b = *b0;
456     Объявляет — auto c1 = c2;
457     Объявляет — auto a1 = a;
458     Цикл — for(auto ia1 = 0u; ia1 < na[1]; a1 += wa[1], c1 += wc[1], ++ia1)
459       Объявляет — auto a0 = a1;
460       Объявляет — auto c0 = c1;
461       Цикл — for(SizeType ia0 = 0u; ia0 < na[0]; a0 += wa[0], c0 += wc[0], ++ia0)
462         Записывает в *c0 значение *a0 * b
```

<a id="sym-1713213"></a>

## boost::numeric::ublas::detail::recursive::outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 493 · function

```
void boost::numeric::ublas::detail::recursive::outer(SizeType const pa,SizeType const rc,PointerOut c,SizeType const * const nc,SizeType const * const wc,SizeType const ra,PointerIn1 a,SizeType const * const na,SizeType const * const wa,SizeType const rb,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 493–506

```
498 Если (rb > 1)
499   Цикл — for(auto ib = 0u; ib < nb[rb]; b += wb[rb], c += wc[rc], ++ib)
500     Вызывает outer(pa, rc-1, c, nc, wc, ra, a, na, wa, rb-1, b, nb, wb)
501 Иначе
501   Если (ra > 1)
502     Цикл — for(auto ia = 0u; ia < na[ra]; a += wa[ra], c += wc[ra], ++ia)
503       Вызывает outer(pa, rc-1, c, nc, wc, ra-1, a, na, wa, rb, b, nb, wb)
504   Иначе
505     Вызывает outer_2x2(pa, c, nc, wc, a, na, wa, b, nb, wb)
```

<a id="sym-1713214"></a>

## boost::numeric::ublas::detail::recursive::outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 537 · function

```
void boost::numeric::ublas::detail::recursive::outer(SizeType const k,SizeType const r,SizeType const s,SizeType const * const phia,SizeType const * const phib,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 537–562

```
544 Если (k < r)
546   Вызывает assert(nc[k] == na[phia[k]-1])
547   Цикл — for(size_t ic = 0u; ic < nc[k]; a += wa[phia[k]-1], c += wc[k], ++ic)
548     Вызывает outer(k+1, r, s, phia,phib, c, nc, wc, a, na, wa, b, nb, wb)
550 Иначе
550   Если (k < r+s-1)
552     Вызывает assert(nc[k] == nb[phib[k-r]-1])
553     Цикл — for(size_t ic = 0u; ic < nc[k]; b += wb[phib[k-r]-1], c += wc[k], ++ic)
554       Вызывает outer(k+1, r, s, phia, phib, c, nc, wc, a, na, wa, b, nb, wb)
556   Иначе
558     Вызывает assert(nc[k] == nb[phib[k-r]-1])
559     Цикл — for(size_t ic = 0u; ic < nc[k]; b += wb[phib[k-r]-1], c += wc[k], ++ic)
560       Записывает в *c значение *a * *b
```

<a id="sym-1713215"></a>

## boost::numeric::ublas::ttv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 612 · function

```
void boost::numeric::ublas::ttv(SizeType const m,SizeType const p,PointerOut c,SizeType const * const nc,SizeType const * const wc,const PointerIn1 a,SizeType const * const na,SizeType const * const wa,const PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 612–656

```
617 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn1>::value & std::is_pointer<PointerIn2>::value, "Static error in boost::numeric::ublas::ttv: Argument types for pointers are not pointer types.");
620 Если ( m == 0)
621   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Contraction mode must be greater than zero.");
623 Если ( p < m )
624   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Rank must be greater equal the modus.");
626 Если ( p == 0)
627   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Rank must be greater than zero.");
629 Если (c == nullptr || a == nullptr || b == nullptr)
630   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Pointers shall not be null pointers.");
632 Цикл — for(auto i = 0u; i < m-1; ++i)
633   Если (na[i] != nc[i])
634     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Extents (except of dimension mode) of A and C must be equal.");
636 Цикл — for(auto i = m; i < p; ++i)
637   Если (na[i] != nc[i-1])
638     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Extents (except of dimension mode) of A and C must be equal.");
640 Объявляет — const auto max = std::max(nb[0], nb[1]);
641 Если ( na[m-1] != max)
642   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttv: Extent of dimension mode of A and b must be equal.");
645 Если ((m != 1) && (p > 2))
646   Вызывает detail::recursive::ttv(m-1, p-1, p-2, c, nc, wc, a, na, wa, b)
647 Иначе
647   Если ((m == 1) && (p > 2))
648     Вызывает detail::recursive::ttv0(p-1, c, nc, wc, a, na, wa, b)
649   Иначе
649     Если ( p == 2 )
650       Вызывает detail::recursive::mtv(m-1, c, nc, wc, a, na, wa, b)
651     Иначе
652       Объявляет — auto v = std::remove_pointer_t<std::remove_cv_t<PointerOut>>{};
653       Записывает в *c значение detail::recursive::inner(SizeType(0), na, a, wa, b, wb, v)
```

<a id="sym-1713216"></a>

## boost::numeric::ublas::ttm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 682 · function

```
void boost::numeric::ublas::ttm(SizeType const m,SizeType const p,PointerOut c,SizeType const * const nc,SizeType const * const wc,const PointerIn1 a,SizeType const * const na,SizeType const * const wa,const PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 682–722

```
688 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn1>::value & std::is_pointer<PointerIn2>::value, "Static error in boost::numeric::ublas::ttm: Argument types for pointers are not pointer types.");
691 Если ( m == 0 )
692   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Contraction mode must be greater than zero.");
694 Если ( p < m )
695   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Rank must be greater equal than the specified mode.");
697 Если ( p == 0)
698   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm:Rank must be greater than zero.");
700 Если (c == nullptr || a == nullptr || b == nullptr)
701   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Pointers shall not be null pointers.");
703 Цикл — for(auto i = 0u; i < m-1; ++i)
704   Если (na[i] != nc[i])
705     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Extents (except of dimension mode) of A and C must be equal.");
707 Цикл — for(auto i = m; i < p; ++i)
708   Если (na[i] != nc[i])
709     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Extents (except of dimension mode) of A and C must be equal.");
711 Если (na[m-1] != nb[1])
712   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: 2nd Extent of B and M-th Extent of A must be the equal.");
714 Если (nc[m-1] != nb[0])
715   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: 1nd Extent of B and M-th Extent of C must be the equal.");
717 Если ( m != 1 )
718   Вызывает detail::recursive::ttm (m-1, p-1, c, nc, wc, a, na, wa, b, nb, wb)
719 Иначе
720   Вызывает detail::recursive::ttm0( p-1, c, nc, wc, a, na, wa, b, nb, wb)
```

<a id="sym-1713217"></a>

## boost::numeric::ublas::ttt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 752 · function

```
void boost::numeric::ublas::ttt(SizeType const pa,SizeType const pb,SizeType const q,SizeType const * const phia,SizeType const * const phib,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 752–791

```
758 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn1>::value & std::is_pointer<PointerIn2>::value, "Static error in boost::numeric::ublas::ttm: Argument types for pointers are not pointer types.");
761 Если ( pa == 0 || pb == 0)
762   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: tensor order must be greater zero.");
764 Если ( q > pa && q > pb)
765   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: number of contraction must be smaller than or equal to the tensor order.");
768 Объявляет — SizeType const r = pa - q;
769 Объявляет — SizeType const s = pb - q;
771 Если (c == nullptr || a == nullptr || b == nullptr)
772   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Pointers shall not be null pointers.");
774 Цикл — for(auto i = 0ul; i < r; ++i)
775   Если ( na[phia[i]-1] != nc[i] )
776     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of lhs and res tensor not correct.");
778 Цикл — for(auto i = 0ul; i < s; ++i)
779   Если ( nb[phib[i]-1] != nc[r+i] )
780     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of rhs and res not correct.");
782 Цикл — for(auto i = 0ul; i < q; ++i)
783   Если ( nb[phib[s+i]-1] != na[phia[r+i]-1] )
784     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of lhs and rhs not correct.");
787 Если (q == 0ul)
788   Вызывает detail::recursive::outer(SizeType{0},r,s, phia,phib, c,nc,wc, a,na,wa, b,nb,wb)
789 Иначе
790   Вызывает detail::recursive::ttt(SizeType{0},r,s,q, phia,phib, c,nc,wc, a,na,wa, b,nb,wb)
```

<a id="sym-1713218"></a>

## boost::numeric::ublas::ttt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 820 · function

```
void boost::numeric::ublas::ttt(SizeType const pa,SizeType const pb,SizeType const q,PointerOut c,SizeType const * const nc,SizeType const * const wc,PointerIn1 a,SizeType const * const na,SizeType const * const wa,PointerIn2 b,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 820–864

```
825 Операция — static_assert( std::is_pointer<PointerOut>::value & std::is_pointer<PointerIn1>::value & std::is_pointer<PointerIn2>::value, "Static error in boost::numeric::ublas::ttm: Argument types for pointers are not pointer types.");
828 Если ( pa == 0 || pb == 0)
829   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: tensor order must be greater zero.");
831 Если ( q > pa && q > pb)
832   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: number of contraction must be smaller than or equal to the tensor order.");
835 Объявляет — SizeType const r = pa - q;
836 Объявляет — SizeType const s = pb - q;
837 Объявляет — SizeType const pc = r+s;
839 Если (c == nullptr || a == nullptr || b == nullptr)
840   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttm: Pointers shall not be null pointers.");
842 Цикл — for(auto i = 0ul; i < r; ++i)
843   Если ( na[i] != nc[i] )
844     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of lhs and res tensor not correct.");
846 Цикл — for(auto i = 0ul; i < s; ++i)
847   Если ( nb[i] != nc[r+i] )
848     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of rhs and res not correct.");
850 Цикл — for(auto i = 0ul; i < q; ++i)
851   Если ( nb[s+i] != na[r+i] )
852     Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::ttt: dimensions of lhs and rhs not correct.");
854 Операция — using value_type = std::decay_t<decltype(*c)>;
858 Если (q == 0ul)
859   Вызывает detail::recursive::outer(pa, pc-1, c,nc,wc, pa-1, a,na,wa, pb-1, b,nb,wb)
860 Иначе
860   Если (r == 0ul && s == 0ul)
861     Записывает в *c значение detail::recursive::inner(q-1, na, a,wa, b,wb, value_type(0) )
862   Иначе
863     Вызывает detail::recursive::ttt(SizeType{0},r,s,q, c,nc,wc, a,na,wa, b,nb,wb)
```

<a id="sym-1713219"></a>

## boost::numeric::ublas::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 884 · function

```
auto boost::numeric::ublas::inner(const SizeType p,SizeType const * const n,const PointerIn1 a,SizeType const * const wa,const PointerIn2 b,SizeType const * const wb,value_t v)
```

AST · строки 884–898

```
889 Операция — static_assert( std::is_pointer<PointerIn1>::value && std::is_pointer<PointerIn2>::value, "Static error in boost::numeric::ublas::inner: Argument types for pointers must be pointer types.");
891 Если (p<2)
892   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::inner: Rank must be greater than zero.");
893 Если (a == nullptr || b == nullptr)
894   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::inner: Pointers shall not be null pointers.");
896 Возвращает detail::recursive::inner(p-1, n, a, wa, b, wb, v)
```

<a id="sym-1713220"></a>

## boost::numeric::ublas::outer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/multiplication.hpp, строка 921 · function

```
void boost::numeric::ublas::outer(PointerOut c,SizeType const pc,SizeType const * const nc,SizeType const * const wc,const PointerIn1 a,SizeType const pa,SizeType const * const na,SizeType const * const wa,const PointerIn2 b,SizeType const pb,SizeType const * const nb,SizeType const * const wb)
```

AST · строки 921–936

```
925 Операция — static_assert( std::is_pointer<PointerIn1>::value & std::is_pointer<PointerIn2>::value & std::is_pointer<PointerOut>::value, "Static error in boost::numeric::ublas::outer: argument types for pointers must be pointer types.");
927 Если (pa < 2u || pb < 2u)
928   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::outer: number of extents of lhs and rhs tensor must be equal or greater than two.");
929 Если ((pa + pb) != pc)
930   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::outer: number of extents of lhs plus rhs tensor must be equal to the number of extents of C.");
931 Если (a == nullptr || b == nullptr || c == nullptr)
932   Выбрасывает исключение — throw std::length_error("Error in boost::numeric::ublas::outer: pointers shall not be null pointers.");
934 Вызывает detail::recursive::outer(pa, pc-1, c, nc, wc, pa-1, a, na, wa, pb-1, b, nb, wb)
```

<a id="sym-1713221"></a>

## operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 82 · function

```
operator +(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 82–84

```
83 Возвращает boost::numeric::ublas::detail::make_binary_tensor_expression<T> (lhs(), rhs(), [](auto const& l, auto const& r){ return l + r; })
```

<a id="sym-1713222"></a>

## operator +::__anona81d81ba0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 83 · function

```
operator +::__anona81d81ba0102(auto const& l, auto const& r)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает l + r
```

<a id="sym-1713223"></a>

## operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 86 · function

```
auto operator -(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 86–89

```
87 Возвращает boost::numeric::ublas::detail::make_binary_tensor_expression<T> (lhs(), rhs(), [](auto const& l, auto const& r){ return l - r; })
```

<a id="sym-1713224"></a>

## operator -::__anona81d81ba0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 87 · function

```
operator -::__anona81d81ba0202(auto const& l, auto const& r)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает l - r
```

<a id="sym-1713225"></a>

## operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 91 · function

```
auto operator *(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 91–93

```
92 Возвращает boost::numeric::ublas::detail::make_binary_tensor_expression<T> (lhs(), rhs(), [](auto const& l, auto const& r){ return l * r; })
```

<a id="sym-1713226"></a>

## operator *::__anona81d81ba0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 92 · function

```
operator *::__anona81d81ba0302(auto const& l, auto const& r)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает l * r
```

<a id="sym-1713227"></a>

## operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 95 · function

```
auto operator /(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 95–97

```
96 Возвращает boost::numeric::ublas::detail::make_binary_tensor_expression<T> (lhs(), rhs(), [](auto const& l, auto const& r){ return l / r; })
```

<a id="sym-1713228"></a>

## operator /::__anona81d81ba0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 96 · function

```
operator /::__anona81d81ba0402(auto const& l, auto const& r)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает l / r
```

<a id="sym-1713229"></a>

## operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 102 · function

```
auto operator +(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 102–105

```
103 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (rhs(), [lhs](auto const& r){ return lhs + r; })
```

<a id="sym-1713230"></a>

## operator +::__anona81d81ba0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 103 · function

```
operator +::__anona81d81ba0502(auto const& r)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [lhs]
103 Возвращает lhs + r
```

<a id="sym-1713231"></a>

## operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 107 · function

```
auto operator -(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 107–109

```
108 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (rhs(), [lhs](auto const& r){ return lhs - r; })
```

<a id="sym-1713232"></a>

## operator -::__anona81d81ba0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 108 · function

```
operator -::__anona81d81ba0602(auto const& r)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [lhs]
108 Возвращает lhs - r
```

<a id="sym-1713233"></a>

## operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 111 · function

```
auto operator *(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 111–113

```
112 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (rhs(), [lhs](auto const& r){ return lhs * r; })
```

<a id="sym-1713234"></a>

## operator *::__anona81d81ba0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 112 · function

```
operator *::__anona81d81ba0702(auto const& r)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [lhs]
112 Возвращает lhs * r
```

<a id="sym-1713235"></a>

## operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 115 · function

```
auto operator /(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

AST · строки 115–117

```
116 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (rhs(), [lhs](auto const& r){ return lhs / r; })
```

<a id="sym-1713236"></a>

## operator /::__anona81d81ba0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 116 · function

```
operator /::__anona81d81ba0802(auto const& r)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [lhs]
116 Возвращает lhs / r
```

<a id="sym-1713237"></a>

## operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 121 · function

```
auto operator +(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,typename T::const_reference rhs)
```

AST · строки 121–123

```
122 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (lhs(), [rhs] (auto const& l) { return l + rhs; } )
```

<a id="sym-1713238"></a>

## operator +::__anona81d81ba0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 122 · function

```
operator +::__anona81d81ba0902(auto const& l)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [rhs]
122 Возвращает l + rhs
```

<a id="sym-1713239"></a>

## operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 125 · function

```
auto operator -(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,typename T::const_reference rhs)
```

AST · строки 125–127

```
126 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (lhs(), [rhs] (auto const& l) { return l - rhs; } )
```

<a id="sym-1713240"></a>

## operator -::__anona81d81ba0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 126 · function

```
operator -::__anona81d81ba0a02(auto const& l)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [rhs]
126 Возвращает l - rhs
```

<a id="sym-1713241"></a>

## operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 129 · function

```
auto operator *(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,typename T::const_reference rhs)
```

AST · строки 129–131

```
130 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (lhs(), [rhs] (auto const& l) { return l * rhs; } )
```

<a id="sym-1713242"></a>

## operator *::__anona81d81ba0b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 130 · function

```
operator *::__anona81d81ba0b02(auto const& l)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [rhs]
130 Возвращает l * rhs
```

<a id="sym-1713243"></a>

## operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 133 · function

```
auto operator /(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,typename T::const_reference rhs)
```

AST · строки 133–135

```
134 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (lhs(), [rhs] (auto const& l) { return l / rhs; } )
```

<a id="sym-1713244"></a>

## operator /::__anona81d81ba0c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 134 · function

```
operator /::__anona81d81ba0c02(auto const& l)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [rhs]
134 Возвращает l / rhs
```

<a id="sym-1713245"></a>

## operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 140 · function

```
auto & operator +=(T & lhs,const boost::numeric::ublas::detail::tensor_expression<T,D> & expr)
```

Границы Ctags · строки 140–143

```
141 Вызывает boost::numeric::ublas::detail::eval(lhs, expr(), [](auto& l, auto const& r) { l+=r; } )
142 Возвращает lhs
```

<a id="sym-1713246"></a>

## operator +=::__anona81d81ba0d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 141 · function

```
operator +=::__anona81d81ba0d02(auto& l, auto const& r)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Обновляет l операцией += с r
```

<a id="sym-1713247"></a>

## operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 146 · function

```
auto & operator -=(T & lhs,const boost::numeric::ublas::detail::tensor_expression<T,D> & expr)
```

Границы Ctags · строки 146–149

```
147 Вызывает boost::numeric::ublas::detail::eval(lhs, expr(), [](auto& l, auto const& r) { l-=r; } )
148 Возвращает lhs
```

<a id="sym-1713248"></a>

## operator -=::__anona81d81ba0e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 147 · function

```
operator -=::__anona81d81ba0e02(auto& l, auto const& r)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — []
147 Обновляет l операцией -= с r
```

<a id="sym-1713249"></a>

## operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 152 · function

```
auto & operator *=(T & lhs,const boost::numeric::ublas::detail::tensor_expression<T,D> & expr)
```

Границы Ctags · строки 152–155

```
153 Вызывает boost::numeric::ublas::detail::eval(lhs, expr(), [](auto& l, auto const& r) { l*=r; } )
154 Возвращает lhs
```

<a id="sym-1713250"></a>

## operator *=::__anona81d81ba0f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 153 · function

```
operator *=::__anona81d81ba0f02(auto& l, auto const& r)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Обновляет l операцией *= с r
```

<a id="sym-1713251"></a>

## operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 158 · function

```
auto & operator /=(T & lhs,const boost::numeric::ublas::detail::tensor_expression<T,D> & expr)
```

Границы Ctags · строки 158–161

```
159 Вызывает boost::numeric::ublas::detail::eval(lhs, expr(), [](auto& l, auto const& r) { l/=r; } )
160 Возвращает lhs
```

<a id="sym-1713252"></a>

## operator /=::__anona81d81ba1002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 159 · function

```
operator /=::__anona81d81ba1002(auto& l, auto const& r)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Обновляет l операцией /= с r
```

<a id="sym-1713253"></a>

## operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 167 · function

```
auto & operator +=(boost::numeric::ublas::tensor<E,F,A> & lhs,typename boost::numeric::ublas::tensor<E,F,A>::const_reference r)
```

Границы Ctags · строки 167–170

```
168 Вызывает boost::numeric::ublas::detail::eval(lhs, [r](auto& l) { l+=r; } )
169 Возвращает lhs
```

<a id="sym-1713254"></a>

## operator +=::__anona81d81ba1102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 168 · function

```
operator +=::__anona81d81ba1102(auto& l)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [r]
168 Обновляет l операцией += с r
```

<a id="sym-1713255"></a>

## operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 173 · function

```
auto & operator -=(boost::numeric::ublas::tensor<E,F,A> & lhs,typename boost::numeric::ublas::tensor<E,F,A>::const_reference r)
```

Границы Ctags · строки 173–176

```
174 Вызывает boost::numeric::ublas::detail::eval(lhs, [r](auto& l) { l-=r; } )
175 Возвращает lhs
```

<a id="sym-1713256"></a>

## operator -=::__anona81d81ba1202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 174 · function

```
operator -=::__anona81d81ba1202(auto& l)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [r]
174 Обновляет l операцией -= с r
```

<a id="sym-1713257"></a>

## operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 179 · function

```
auto & operator *=(boost::numeric::ublas::tensor<E,F,A> & lhs,typename boost::numeric::ublas::tensor<E,F,A>::const_reference r)
```

Границы Ctags · строки 179–182

```
180 Вызывает boost::numeric::ublas::detail::eval(lhs, [r](auto& l) { l*=r; } )
181 Возвращает lhs
```

<a id="sym-1713258"></a>

## operator *=::__anona81d81ba1302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 180 · function

```
operator *=::__anona81d81ba1302(auto& l)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [r]
180 Обновляет l операцией *= с r
```

<a id="sym-1713259"></a>

## operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 185 · function

```
auto & operator /=(boost::numeric::ublas::tensor<E,F,A> & lhs,typename boost::numeric::ublas::tensor<E,F,A>::const_reference r)
```

Границы Ctags · строки 185–188

```
186 Вызывает boost::numeric::ublas::detail::eval(lhs, [r](auto& l) { l/=r; } )
187 Возвращает lhs
```

<a id="sym-1713260"></a>

## operator /=::__anona81d81ba1402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 186 · function

```
operator /=::__anona81d81ba1402(auto& l)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [r]
186 Обновляет l операцией /= с r
```

<a id="sym-1713261"></a>

## operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 196 · function

```
auto const & operator +(const boost::numeric::ublas::detail::tensor_expression<T,D> & lhs)
```

Границы Ctags · строки 196–198

```
197 Возвращает lhs
```

<a id="sym-1713262"></a>

## operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 201 · function

```
auto operator -(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs)
```

AST · строки 201–203

```
202 Возвращает boost::numeric::ublas::detail::make_unary_tensor_expression<T> (lhs(), [] (auto const& l) { return -l; } )
```

<a id="sym-1713263"></a>

## operator -::__anona81d81ba1502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 202 · function

```
operator -::__anona81d81ba1502(auto const& l)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает -l
```

<a id="sym-1713264"></a>

## operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_arithmetic.hpp, строка 214 · function

```
auto operator *(std::pair<tensor_type_left const &,tuple_type_left> lhs,std::pair<tensor_type_right const &,tuple_type_right> rhs)
```

AST · строки 214–242

```
219 Объявляет — using namespace boost::numeric::ublas;
221 Объявляет — auto const& tensor_left = lhs.first;
222 Объявляет — auto const& tensor_right = rhs.first;
224 Объявляет — auto multi_index_left = lhs.second;
225 Объявляет — auto multi_index_right = rhs.second;
227 Объявляет — static constexpr auto num_equal_ind = number_equal_indexes<tuple_type_left, tuple_type_right>::value;
229 Если ( num_equal_ind == 0 )
230   Возвращает tensor_left * tensor_right
232 Иначе
232   Если ( num_equal_ind==std::tuple_size<tuple_type_left>::value && std::is_same<tuple_type_left, tuple_type_right>::value )
234     Возвращает boost::numeric::ublas::inner_prod( tensor_left, tensor_right )
236   Иначе
237     Объявляет — auto array_index_pairs = index_position_pairs(multi_index_left,multi_index_right);
238     Объявляет — auto index_pairs = array_to_vector( array_index_pairs );
239     Возвращает boost::numeric::ublas::prod( tensor_left, tensor_right, index_pairs.first, index_pairs.second )
```

<a id="sym-1713265"></a>

## boost::numeric::ublas::detail::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 28 · function

```
bool boost::numeric::ublas::detail::compare(tensor<T,F,A> const & lhs,tensor<T,F,A> const & rhs,BinaryPred pred)
```

AST · строки 28–46

```
31 Если (lhs.extents() != rhs.extents())
32   Если (!std::is_same<BinaryPred,std::equal_to<>>::value && !std::is_same<BinaryPred,std::not_equal_to<>>::value)
33     Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::detail::compare: cannot compare tensors with different shapes.");
34   Иначе
35     Возвращает false
38 Если (std::is_same<BinaryPred,std::greater<>>::value || std::is_same<BinaryPred,std::less<>>::value)
39   Если (lhs.empty())
40     Возвращает false
42 Цикл — for(auto i = 0u; i < lhs.size(); ++i)
43   Если (!pred(lhs(i), rhs(i)))
44     Возвращает false
45 Возвращает true
```

<a id="sym-1713266"></a>

## boost::numeric::ublas::detail::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 49 · function

```
bool boost::numeric::ublas::detail::compare(tensor<T,F,A> const & rhs,UnaryPred pred)
```

AST · строки 49–55

```
51 Цикл — for(auto i = 0u; i < rhs.size(); ++i)
52   Если (!pred(rhs(i)))
53     Возвращает false
54 Возвращает true
```

<a id="sym-1713267"></a>

## boost::numeric::ublas::detail::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 59 · function

```
bool boost::numeric::ublas::detail::compare(tensor_expression<T,L> const & lhs,tensor_expression<T,R> const & rhs,BinaryPred pred)
```

AST · строки 59–73

```
61 Объявляет — constexpr bool lhs_is_tensor = std::is_same<T,L>::value;
62 Объявляет — constexpr bool rhs_is_tensor = std::is_same<T,R>::value;
64 Если (lhs_is_tensor && rhs_is_tensor)
65   Возвращает compare(static_cast<T const&>( lhs ), static_cast<T const&>( rhs ), pred)
66 Иначе
66   Если (lhs_is_tensor && !rhs_is_tensor)
67     Возвращает compare(static_cast<T const&>( lhs ), T( rhs ), pred)
68   Иначе
68     Если (!lhs_is_tensor && rhs_is_tensor)
69       Возвращает compare(T( lhs ), static_cast<T const&>( rhs ), pred)
70     Иначе
71       Возвращает compare(T( lhs ), T( rhs ), pred)
```

<a id="sym-1713268"></a>

## boost::numeric::ublas::detail::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 76 · function

```
bool boost::numeric::ublas::detail::compare(tensor_expression<T,D> const & expr,UnaryPred pred)
```

AST · строки 76–82

```
78 Если (std::is_same<T,D>::value)
79   Возвращает compare(static_cast<T const&>( expr ), pred)
80 Иначе
81   Возвращает compare(T( expr ), pred)
```

<a id="sym-1713269"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 88 · function

```
bool operator ==(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::equal_to<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::equal_to<>{} )
```

<a id="sym-1713270"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 93 · function

```
auto operator !=(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::not_equal_to<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::not_equal_to<>{} )
```

<a id="sym-1713271"></a>

## operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 98 · function

```
auto operator <(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::less<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::less<>{} )
```

<a id="sym-1713272"></a>

## operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 103 · function

```
auto operator <=(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::less_equal<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::less_equal<>{} )
```

<a id="sym-1713273"></a>

## operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 108 · function

```
auto operator >(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::greater<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::greater<>{} )
```

<a id="sym-1713274"></a>

## operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 113 · function

```
auto operator >=(boost::numeric::ublas::detail::tensor_expression<T,L> const & lhs,boost::numeric::ublas::detail::tensor_expression<T,R> const & rhs)
```

Возвращает результат boost::numeric::ublas::detail::compare с аргументами  lhs, rhs, std::greater_equal<>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает boost::numeric::ublas::detail::compare( lhs, rhs, std::greater_equal<>{} )
```

<a id="sym-1713275"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 123 · function

```
bool operator ==(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 123–125

```
124 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs == r; } )
```

<a id="sym-1713276"></a>

## operator ==::__anon7bd2ce2b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 124 · function

```
operator ==::__anon7bd2ce2b0102(auto const& r)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [lhs]
124 Возвращает lhs == r
```

<a id="sym-1713277"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 127 · function

```
auto operator !=(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 127–129

```
128 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs != r; } )
```

<a id="sym-1713278"></a>

## operator !=::__anon7bd2ce2b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 128 · function

```
operator !=::__anon7bd2ce2b0202(auto const& r)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [lhs]
128 Возвращает lhs != r
```

<a id="sym-1713279"></a>

## operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 131 · function

```
auto operator <(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 131–133

```
132 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs < r; } )
```

<a id="sym-1713280"></a>

## operator <::__anon7bd2ce2b0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 132 · function

```
operator <::__anon7bd2ce2b0302(auto const& r)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [lhs]
132 Возвращает lhs < r
```

<a id="sym-1713281"></a>

## operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 135 · function

```
auto operator <=(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 135–137

```
136 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs <= r; } )
```

<a id="sym-1713282"></a>

## operator <=::__anon7bd2ce2b0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 136 · function

```
operator <=::__anon7bd2ce2b0402(auto const& r)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [lhs]
136 Возвращает lhs <= r
```

<a id="sym-1713283"></a>

## operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 139 · function

```
auto operator >(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 139–141

```
140 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs > r; } )
```

<a id="sym-1713284"></a>

## operator >::__anon7bd2ce2b0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 140 · function

```
operator >::__anon7bd2ce2b0502(auto const& r)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [lhs]
140 Возвращает lhs > r
```

<a id="sym-1713285"></a>

## operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 143 · function

```
auto operator >=(typename T::const_reference lhs,boost::numeric::ublas::detail::tensor_expression<T,D> const & rhs)
```

AST · строки 143–145

```
144 Возвращает boost::numeric::ublas::detail::compare( rhs, [lhs](auto const& r){ return lhs >= r; } )
```

<a id="sym-1713286"></a>

## operator >=::__anon7bd2ce2b0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 144 · function

```
operator >=::__anon7bd2ce2b0602(auto const& r)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [lhs]
144 Возвращает lhs >= r
```

<a id="sym-1713287"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 150 · function

```
bool operator ==(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 150–152

```
151 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l == rhs; } )
```

<a id="sym-1713288"></a>

## operator ==::__anon7bd2ce2b0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 151 · function

```
operator ==::__anon7bd2ce2b0702(auto const& l)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [rhs]
151 Возвращает l == rhs
```

<a id="sym-1713289"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 154 · function

```
auto operator !=(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 154–156

```
155 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l != rhs; } )
```

<a id="sym-1713290"></a>

## operator !=::__anon7bd2ce2b0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 155 · function

```
operator !=::__anon7bd2ce2b0802(auto const& l)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [rhs]
155 Возвращает l != rhs
```

<a id="sym-1713291"></a>

## operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 158 · function

```
auto operator <(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 158–160

```
159 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l < rhs; } )
```

<a id="sym-1713292"></a>

## operator <::__anon7bd2ce2b0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 159 · function

```
operator <::__anon7bd2ce2b0902(auto const& l)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [rhs]
159 Возвращает l < rhs
```

<a id="sym-1713293"></a>

## operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 162 · function

```
auto operator <=(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 162–164

```
163 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l <= rhs; } )
```

<a id="sym-1713294"></a>

## operator <=::__anon7bd2ce2b0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 163 · function

```
operator <=::__anon7bd2ce2b0a02(auto const& l)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [rhs]
163 Возвращает l <= rhs
```

<a id="sym-1713295"></a>

## operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 166 · function

```
auto operator >(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 166–168

```
167 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l > rhs; } )
```

<a id="sym-1713296"></a>

## operator >::__anon7bd2ce2b0b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 167 · function

```
operator >::__anon7bd2ce2b0b02(auto const& l)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [rhs]
167 Возвращает l > rhs
```

<a id="sym-1713297"></a>

## operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 170 · function

```
auto operator >=(boost::numeric::ublas::detail::tensor_expression<T,D> const & lhs,typename T::const_reference rhs)
```

AST · строки 170–172

```
171 Возвращает boost::numeric::ublas::detail::compare( lhs, [rhs](auto const& l){ return l >= rhs; } )
```

<a id="sym-1713298"></a>

## operator >=::__anon7bd2ce2b0c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/operators_comparison.hpp, строка 171 · function

```
operator >=::__anon7bd2ce2b0c02(auto const& l)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [rhs]
171 Возвращает l >= rhs
```

<a id="sym-1713299"></a>

## boost::numeric::ublas::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/ostream.hpp, строка 24 · function

```
void boost::numeric::ublas::detail::print(std::ostream & out,value_type const & p)
```

AST · строки 24–27

```
26 Операция — out << p << " "
```

<a id="sym-1713300"></a>

## boost::numeric::ublas::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/ostream.hpp, строка 30 · function

```
void boost::numeric::ublas::detail::print(std::ostream & out,const std::complex<value_type> & p)
```

AST · строки 30–33

```
32 Операция — out << std::real(p) << "+" << std::imag(p) << "i "
```

<a id="sym-1713301"></a>

## boost::numeric::ublas::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/ostream.hpp, строка 37 · function

```
void boost::numeric::ublas::detail::print(std::ostream & out,size_type r,const value_type * p,const size_type * w,const size_type * n)
```

AST · строки 37–67

```
40 Если (r < 2)
42   Операция — out << "[ ... " << std::endl
44   Цикл — for(auto row = 0u; row < n[0]; p += w[0], ++row) // iterate over one column
46     Объявляет — auto p1 = p;
47     Цикл — for(auto col = 0u; col < n[1]; p1 += w[1], ++col) // iterate over first row
49       Вызывает print(out,*p1)
51     Если (row < n[0]-1)
52       Операция — out << "; " << std::endl
54   Операция — out << "]"
56 Иначе
58   Операция — out << "cat("<< r+1 <<",..." << std::endl
59   Цикл — for(auto d = 0u; d < n[r]-1; p += w[r], ++d)
60     Вызывает print(out, r-1, p, w, n)
61     Операция — out << ",..." << std::endl
63   Вызывает print(out, r-1, p, w, n)
65 Если (r>1)
66   Операция — out << ")"
```

<a id="sym-1713302"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/ostream.hpp, строка 97 · function

```
std::ostream & operator <<(std::ostream & out,boost::numeric::ublas::tensor<V,F,A> const & t)
```

Границы Ctags · строки 97–119

```
100 Если (t.extents().is_scalar())
101   Операция — out << '['
102   Вызывает boost::numeric::ublas::detail::print(out,t[0])
103   Операция — out << ']'
105 Иначе
105   Если (t.extents().is_vector())
106     Объявляет — const auto& cat = t.extents().at(0) > t.extents().at(1) ? ';' : ',';
107     Операция — out << '['
108     Цикл — for(auto i = 0u; i < t.size()-1; ++i)
109       Вызывает boost::numeric::ublas::detail::print(out,t[i])
110       Операция — out << cat << ' '
112     Вызывает boost::numeric::ublas::detail::print(out,t[t.size()-1])
113     Операция — out << ']'
115   Иначе
116     Вызывает boost::numeric::ublas::detail::print(out, t.rank()-1, t.data(), t.strides().data(), t.extents().data())
118 Возвращает out
```

<a id="sym-1713303"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 71 · function

```
boost::numeric::ublas::basic_strides::basic_strides()
```

AST · строки 71–74

```
72 Инициализирует — : _base{}
73 Пустое тело функции.
```

<a id="sym-1713304"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 82 · function

```
boost::numeric::ublas::basic_strides::basic_strides(basic_extents<T> const & s)
```

AST · строки 82–109

```
83 Инициализирует — : _base(s.size(),1)
85 Если (s.empty())
86   Завершает вызов без значения
88 Если (!s.valid())
89   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::basic_strides() : shape is not valid.");
91 Если (s.is_vector() || s.is_scalar())
92   Завершает вызов без значения
94 Если (this->size() < 2)
95   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::basic_strides() : size of strides must be greater or equal 2.");
98 Если (std::is_same<layout_type,first_order>::value)
99   Объявляет — size_type k = 1ul, kend = this->size();
100   Цикл — for(; k < kend; ++k)
101     Записывает в _base[k] значение _base[k-1] * s[k-1]
103 Иначе
104   Объявляет — size_type k = this->size()-2, kend = 0ul;
105   Цикл — for(; k > kend; --k)
106     Записывает в _base[k] значение _base[k+1] * s[k+1]
107   Записывает в _base[0] значение _base[1] * s[1]
```

<a id="sym-1713305"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 111 · function

```
boost::numeric::ublas::basic_strides::basic_strides(basic_strides const & l)
```

AST · строки 111–113

```
112 Инициализирует — : _base(l._base)
113 Пустое тело функции.
```

<a id="sym-1713306"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 115 · function

```
boost::numeric::ublas::basic_strides::basic_strides(basic_strides && l)
```

AST · строки 115–117

```
116 Инициализирует — : _base(std::move(l._base))
117 Пустое тело функции.
```

<a id="sym-1713307"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 119 · function

```
boost::numeric::ublas::basic_strides::basic_strides(base_type const & l)
```

AST · строки 119–121

```
120 Инициализирует — : _base(l)
121 Пустое тело функции.
```

<a id="sym-1713308"></a>

## boost::numeric::ublas::basic_strides::basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 123 · function

```
boost::numeric::ublas::basic_strides::basic_strides(base_type && l)
```

AST · строки 123–125

```
124 Инициализирует — : _base(std::move(l))
125 Пустое тело функции.
```

<a id="sym-1713309"></a>

## boost::numeric::ublas::basic_strides::~basic_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 127 · prototype

```
boost::numeric::ublas::basic_strides::~basic_strides()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1713310"></a>

## boost::numeric::ublas::basic_strides::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 130 · function

```
basic_strides & boost::numeric::ublas::basic_strides::operator =(basic_strides other)
```

Границы Ctags · строки 130–134

```
132 Вызывает swap (*this, other)
133 Возвращает *this
```

<a id="sym-1713311"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 136 · function

```
void boost::numeric::ublas::swap(basic_strides & lhs,basic_strides & rhs)
```

Передаёт управление std::swap с аргументами lhs._base , rhs._base. Сам вызов записан как отдельная инструкция.

AST · строки 136–138

```
137 Вызывает std::swap(lhs._base , rhs._base)
```

<a id="sym-1713312"></a>

## boost::numeric::ublas::basic_strides::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 140 · function

```
const_reference boost::numeric::ublas::basic_strides::operator [] (size_type p) const
```

Возвращает результат индексирования _base значением p. Проверка допустимости индекса внутри оператора [] зависит от типа _base.

AST · строки 140–142

```
141 Возвращает _base[p]
```

<a id="sym-1713313"></a>

## boost::numeric::ublas::basic_strides::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 144 · function

```
const_pointer boost::numeric::ublas::basic_strides::data() const
```

Возвращает результат _base.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–146

```
145 Возвращает _base.data()
```

<a id="sym-1713314"></a>

## boost::numeric::ublas::basic_strides::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 148 · function

```
const_reference boost::numeric::ublas::basic_strides::at(size_type p) const
```

Возвращает результат _base.at с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает _base.at(p)
```

<a id="sym-1713315"></a>

## boost::numeric::ublas::basic_strides::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 153 · function

```
bool boost::numeric::ublas::basic_strides::empty() const
```

Возвращает результат _base.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает _base.empty()
```

<a id="sym-1713316"></a>

## boost::numeric::ublas::basic_strides::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 157 · function

```
size_type boost::numeric::ublas::basic_strides::size() const
```

Возвращает результат _base.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает _base.size()
```

<a id="sym-1713317"></a>

## boost::numeric::ublas::basic_strides::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 162 · function

```
bool boost::numeric::ublas::basic_strides::operator ==(basic_strides<value_type,other_layout> const & b) const
```

AST · строки 162–164

```
163 Возвращает b.base() == this->base()
```

<a id="sym-1713318"></a>

## boost::numeric::ublas::basic_strides::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 167 · function

```
bool boost::numeric::ublas::basic_strides::operator !=(basic_strides<value_type,other_layout> const & b) const
```

AST · строки 167–169

```
168 Возвращает b.base() != this->base()
```

<a id="sym-1713319"></a>

## boost::numeric::ublas::basic_strides::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 171 · function

```
bool boost::numeric::ublas::basic_strides::operator ==(basic_strides const & b) const
```

Результат определяет оператор == для левого операнда b._base и правого операнда _base.

AST · строки 171–173

```
172 Возвращает b._base == _base
```

<a id="sym-1713320"></a>

## boost::numeric::ublas::basic_strides::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 175 · function

```
bool boost::numeric::ublas::basic_strides::operator !=(basic_strides const & b) const
```

Результат определяет оператор != для левого операнда b._base и правого операнда _base.

AST · строки 175–177

```
176 Возвращает b._base != _base
```

<a id="sym-1713321"></a>

## boost::numeric::ublas::basic_strides::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 179 · function

```
const_iterator boost::numeric::ublas::basic_strides::begin() const
```

Возвращает результат _base.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает _base.begin()
```

<a id="sym-1713322"></a>

## boost::numeric::ublas::basic_strides::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 183 · function

```
const_iterator boost::numeric::ublas::basic_strides::end() const
```

Возвращает результат _base.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает _base.end()
```

<a id="sym-1713323"></a>

## boost::numeric::ublas::basic_strides::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 187 · function

```
void boost::numeric::ublas::basic_strides::clear()
```

Передаёт управление this->_base.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–189

```
188 Вызывает this->_base.clear()
```

<a id="sym-1713324"></a>

## boost::numeric::ublas::basic_strides::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 191 · function

```
base_type const & boost::numeric::ublas::basic_strides::base() const
```

Границы Ctags · строки 191–193

```
192 Возвращает this->_base
```

<a id="sym-1713325"></a>

## boost::numeric::ublas::detail::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 216 · function

```
BOOST_UBLAS_INLINE auto boost::numeric::ublas::detail::access(std::vector<size_type> const & i,basic_strides<size_type,layout_type> const & w)
```

AST · строки 216–223

```
218 Объявляет — const auto p = i.size();
219 Объявляет — size_type sum = 0u;
220 Цикл — for(auto r = 0u; r < p; ++r)
221   Обновляет sum операцией += с i[r]*w[r]
222 Возвращает sum
```

<a id="sym-1713326"></a>

## boost::numeric::ublas::detail::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/strides.hpp, строка 236 · function

```
BOOST_UBLAS_INLINE auto boost::numeric::ublas::detail::access(std::size_t sum,basic_strides<std::size_t,layout_type> const & w,std::size_t i,size_types...is)
```

AST · строки 236–243

```
238 Обновляет sum операцией += с i*w[r]
239 Если (sizeof...(is) == 0)
240   Возвращает sum
241 Иначе
242   Возвращает detail::access<r+1>(sum,w,std::forward<size_types>(is)...)
```

<a id="sym-1713327"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 141 · function

```
BOOST_UBLAS_INLINE  boost::numeric::ublas::tensor::tensor()
```

AST · строки 141–147

```
142 Инициализирует — : tensor_expression_type<self_type>() // container_type , extents_() , strides_() , data_()
146 Пустое тело функции.
```

<a id="sym-1713328"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 159 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(std::initializer_list<size_type> l)
```

AST · строки 159–165

```
160 Инициализирует — : tensor_expression_type<self_type>() , extents_ (std::move(l)) , strides_ (extents_) , data_ (extents_.product())
164 Пустое тело функции.
```

<a id="sym-1713329"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 177 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(extents_type const & s)
```

AST · строки 177–182

```
178 Инициализирует — : tensor_expression_type<self_type>() //tensor_container<self_type>() , extents_ (s) , strides_ (extents_) , data_ (extents_.product())
182 Пустое тело функции.
```

<a id="sym-1713330"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 194 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(extents_type const & s,const array_type & a)
```

AST · строки 194–202

```
195 Инициализирует — : tensor_expression_type<self_type>() //tensor_container<self_type>() , extents_ (s) , strides_ (extents_) , data_ (a)
200 Если (this->extents_.product() != this->data_.size())
201   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::tensor: size of provided data and specified extents do not match.");
```

<a id="sym-1713331"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 214 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(extents_type const & e,const value_type & i)
```

AST · строки 214–219

```
215 Инициализирует — : tensor_expression_type<self_type>() //tensor_container<self_type> () , extents_ (e) , strides_ (extents_) , data_ (extents_.product(), i)
219 Пустое тело функции.
```

<a id="sym-1713332"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 228 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const tensor & v)
```

AST · строки 228–233

```
229 Инициализирует — : tensor_expression_type<self_type>() , extents_ (v.extents_) , strides_ (v.strides_) , data_ (v.data_ )
233 Пустое тело функции.
```

<a id="sym-1713333"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 242 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(tensor && v)
```

AST · строки 242–247

```
243 Инициализирует — : tensor_expression_type<self_type>() //tensor_container<self_type> () , extents_ (std::move(v.extents_)) , strides_ (std::move(v.strides_)) , data_ (std::move(v.data_ ))
247 Пустое тело функции.
```

<a id="sym-1713334"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 257 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const matrix_type & v)
```

AST · строки 257–267

```
258 Инициализирует — : tensor_expression_type<self_type>() , extents_ () , strides_ () , data_ (v.data())
263 Если (!data_.empty())
264   Записывает в extents_ значение extents_type{v.size1(),v.size2()}
265   Записывает в strides_ значение strides_type(extents_)
```

<a id="sym-1713335"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 276 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(matrix_type && v)
```

AST · строки 276–287

```
277 Инициализирует — : tensor_expression_type<self_type>() , extents_ {} , strides_ {} , data_ {}
282 Если (v.size1()*v.size2() != 0)
283   Записывает в extents_ значение extents_type{v.size1(),v.size2()}
284   Записывает в strides_ значение strides_type(extents_)
285   Записывает в data_ значение std::move(v.data())
```

<a id="sym-1713336"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 297 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const vector_type & v)
```

AST · строки 297–307

```
298 Инициализирует — : tensor_expression_type<self_type>() , extents_ () , strides_ () , data_ (v.data())
303 Если (!data_.empty())
304   Записывает в extents_ значение extents_type{data_.size(),1}
305   Записывает в strides_ значение strides_type(extents_)
```

<a id="sym-1713337"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 314 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(vector_type && v)
```

AST · строки 314–325

```
315 Инициализирует — : tensor_expression_type<self_type>() , extents_ {} , strides_ {} , data_ {}
320 Если (v.size() != 0)
321   Записывает в extents_ значение extents_type{v.size(),1}
322   Записывает в strides_ значение strides_type(extents_)
323   Записывает в data_ значение std::move(v.data())
```

<a id="sym-1713338"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 334 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const tensor<value_type,other_layout> & other)
```

AST · строки 334–343

```
335 Инициализирует — : tensor_expression_type<self_type> () , extents_ (other.extents()) , strides_ (other.extents()) , data_ (other.extents().product())
340 Вызывает copy(this->rank(), this->extents().data(), this->data(), this->strides().data(), other.data(), other.strides().data())
```

<a id="sym-1713339"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 356 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const tensor_expression_type<derived_type> & expr)
```

AST · строки 356–365

```
357 Инициализирует — : tensor_expression_type<self_type> () , extents_ ( detail::retrieve_extents(expr) ) , strides_ ( extents_ ) , data_ ( extents_.product() )
362 Операция — static_assert( detail::has_tensor_types<self_type, tensor_expression_type<derived_type>>::value, "Error in boost::numeric::ublas::tensor: expression does not contain a tensor. cannot retrieve shape.");
364 Вызывает detail::eval( *this, expr )
```

<a id="sym-1713340"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 378 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const matrix_expression_type<derived_type> & expr)
```

AST · строки 378–381

```
379 Инициализирует — : tensor( matrix_type ( expr ) )
380 Пустое тело функции.
```

<a id="sym-1713341"></a>

## boost::numeric::ublas::tensor::tensor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 394 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::tensor::tensor(const vector_expression_type<derived_type> & expr)
```

AST · строки 394–397

```
395 Инициализирует — : tensor( vector_type ( expr ) )
396 Пустое тело функции.
```

<a id="sym-1713342"></a>

## boost::numeric::ublas::tensor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 409 · function

```
BOOST_UBLAS_INLINE tensor & boost::numeric::ublas::tensor::operator =(const tensor_expression_type<derived_type> & expr)
```

Границы Ctags · строки 409–413

```
411 Вызывает detail::eval(*this, expr)
412 Возвращает *this
```

<a id="sym-1713343"></a>

## boost::numeric::ublas::tensor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 415 · function

```
tensor & boost::numeric::ublas::tensor::operator =(tensor other)
```

Границы Ctags · строки 415–419

```
417 Вызывает swap (*this, other)
418 Возвращает *this
```

<a id="sym-1713344"></a>

## boost::numeric::ublas::tensor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 421 · function

```
tensor & boost::numeric::ublas::tensor::operator =(const_reference v)
```

Границы Ctags · строки 421–425

```
423 Вызывает std::fill(this->begin(), this->end(), v)
424 Возвращает *this
```

<a id="sym-1713345"></a>

## boost::numeric::ublas::tensor::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::tensor::empty() const
```

Возвращает результат this->data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–431

```
430 Возвращает this->data_.empty()
```

<a id="sym-1713346"></a>

## boost::numeric::ublas::tensor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 436 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::tensor::size() const
```

AST · строки 436–438

```
437 Возвращает this->data_.size ()
```

<a id="sym-1713347"></a>

## boost::numeric::ublas::tensor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 442 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::tensor::size(size_type r) const
```

Возвращает результат this->extents_.at с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–444

```
443 Возвращает this->extents_.at(r)
```

<a id="sym-1713348"></a>

## boost::numeric::ublas::tensor::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 448 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::tensor::rank() const
```

Возвращает результат this->extents_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–450

```
449 Возвращает this->extents_.size()
```

<a id="sym-1713349"></a>

## boost::numeric::ublas::tensor::order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 454 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::tensor::order() const
```

Возвращает результат this->extents_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–456

```
455 Возвращает this->extents_.size()
```

<a id="sym-1713350"></a>

## boost::numeric::ublas::tensor::strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 460 · function

```
BOOST_UBLAS_INLINE strides_type const & boost::numeric::ublas::tensor::strides() const
```

Границы Ctags · строки 460–462

```
461 Возвращает this->strides_
```

<a id="sym-1713351"></a>

## boost::numeric::ublas::tensor::extents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE extents_type const & boost::numeric::ublas::tensor::extents() const
```

Границы Ctags · строки 466–468

```
467 Возвращает this->extents_
```

<a id="sym-1713352"></a>

## boost::numeric::ublas::tensor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 473 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::tensor::data() const
```

Возвращает результат this->data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–475

```
474 Возвращает this->data_.data()
```

<a id="sym-1713353"></a>

## boost::numeric::ublas::tensor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 479 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::tensor::data()
```

Возвращает результат this->data_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–481

```
480 Возвращает this->data_.data()
```

<a id="sym-1713354"></a>

## boost::numeric::ublas::tensor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 490 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::tensor::operator [] (size_type i) const
```

Возвращает результат индексирования this->data_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->data_.

AST · строки 490–492

```
491 Возвращает this->data_[i]
```

<a id="sym-1713355"></a>

## boost::numeric::ublas::tensor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 502 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::tensor::operator [] (size_type i)
```

Возвращает результат индексирования this->data_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->data_.

AST · строки 502–505

```
504 Возвращает this->data_[i]
```

<a id="sym-1713356"></a>

## boost::numeric::ublas::tensor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 519 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::tensor::at(size_type i,size_types...is) const
```

AST · строки 519–524

```
520 Если (sizeof...(is) == 0)
521   Возвращает this->data_[i]
522 Иначе
523   Возвращает this->data_[detail::access<0ul>(size_type(0),this->strides_,i,std::forward<size_types>(is)...)]
```

<a id="sym-1713357"></a>

## boost::numeric::ublas::tensor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 537 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::tensor::at(size_type i,size_types...is)
```

AST · строки 537–542

```
538 Если (sizeof...(is) == 0)
539   Возвращает this->data_[i]
540 Иначе
541   Возвращает this->data_[detail::access<0ul>(size_type(0),this->strides_,i,std::forward<size_types>(is)...)]
```

<a id="sym-1713358"></a>

## boost::numeric::ublas::tensor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 555 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::tensor::operator ()(size_type i) const
```

Возвращает результат индексирования this->data_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->data_.

AST · строки 555–557

```
556 Возвращает this->data_[i]
```

<a id="sym-1713359"></a>

## boost::numeric::ublas::tensor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 567 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::tensor::operator ()(size_type i)
```

Возвращает результат индексирования this->data_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->data_.

AST · строки 567–569

```
568 Возвращает this->data_[i]
```

<a id="sym-1713360"></a>

## boost::numeric::ublas::tensor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 584 · function

```
BOOST_UBLAS_INLINE decltype(auto) boost::numeric::ublas::tensor::operator () (index::index_type<I> p,index_types...ps) const
```

AST · строки 584–591

```
586 Объявляет — constexpr auto N = sizeof...(ps)+1;
587 Если ( N != this->rank() )
588   Выбрасывает исключение — throw std::runtime_error("Error in boost::numeric::ublas::operator(): size of provided index_types does not match with the rank.");
590 Возвращает std::make_pair( std::cref(*this), std::make_tuple( p, std::forward<index_types>(ps)... ) )
```

<a id="sym-1713361"></a>

## boost::numeric::ublas::tensor::reshape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 612 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::tensor::reshape(extents_type const & e,value_type v=value_type{})
```

AST · строки 612–619

```
614 Записывает в this->extents_ значение e
615 Записывает в this->strides_ значение strides_type(this->extents_)
617 Если (e.product() != this->size())
618   Вызывает this->data_.resize (this->extents_.product(), v)
```

<a id="sym-1713362"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 625 · function

```
void boost::numeric::ublas::swap(tensor & lhs,tensor & rhs)
```

AST · строки 625–629

```
626 Вызывает std::swap(lhs.data_ , rhs.data_ )
627 Вызывает std::swap(lhs.extents_, rhs.extents_)
628 Вызывает std::swap(lhs.strides_, rhs.strides_)
```

<a id="sym-1713363"></a>

## boost::numeric::ublas::tensor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 634 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::tensor::begin() const
```

AST · строки 634–636

```
635 Возвращает data_.begin ()
```

<a id="sym-1713364"></a>

## boost::numeric::ublas::tensor::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 640 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::tensor::cbegin() const
```

AST · строки 640–642

```
641 Возвращает data_.cbegin ()
```

<a id="sym-1713365"></a>

## boost::numeric::ublas::tensor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 646 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::tensor::end() const
```

Возвращает результат data_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–648

```
647 Возвращает data_.end()
```

<a id="sym-1713366"></a>

## boost::numeric::ublas::tensor::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 652 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::tensor::cend() const
```

AST · строки 652–654

```
653 Возвращает data_.cend ()
```

<a id="sym-1713367"></a>

## boost::numeric::ublas::tensor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 658 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::tensor::begin()
```

Возвращает результат data_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–660

```
659 Возвращает data_.begin()
```

<a id="sym-1713368"></a>

## boost::numeric::ublas::tensor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 664 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::tensor::end()
```

Возвращает результат data_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–666

```
665 Возвращает data_.end()
```

<a id="sym-1713369"></a>

## boost::numeric::ublas::tensor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 670 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::tensor::rbegin() const
```

Возвращает результат data_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–672

```
671 Возвращает data_.rbegin()
```

<a id="sym-1713370"></a>

## boost::numeric::ublas::tensor::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 676 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::tensor::crbegin() const
```

Возвращает результат data_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает data_.crbegin()
```

<a id="sym-1713371"></a>

## boost::numeric::ublas::tensor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 682 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::tensor::rend() const
```

Возвращает результат data_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–684

```
683 Возвращает data_.rend()
```

<a id="sym-1713372"></a>

## boost::numeric::ublas::tensor::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 688 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::tensor::crend() const
```

Возвращает результат data_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–690

```
689 Возвращает data_.crend()
```

<a id="sym-1713373"></a>

## boost::numeric::ublas::tensor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 694 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::tensor::rbegin()
```

Возвращает результат data_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–696

```
695 Возвращает data_.rbegin()
```

<a id="sym-1713374"></a>

## boost::numeric::ublas::tensor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/tensor/tensor.hpp, строка 700 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::tensor::rend()
```

Возвращает результат data_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–702

```
701 Возвращает data_.rend()
```

<a id="sym-1713375"></a>

## __anon53d65edf0111::boost_numeric_ublas_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 45 · function

```
boost::mpl::if_c<boost::is_integral<T>::value,double,T>::type __anon53d65edf0111::boost_numeric_ublas_sqrt(const T & t)
```

AST · строки 45–49

```
46 Объявляет — using namespace std;
48 Возвращает sqrt (t)
```

<a id="sym-1713376"></a>

## __anon53d65edf0111::boost_numeric_ublas_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 54 · function

```
boost::disable_if<boost::is_unsigned<T>,T>::type __anon53d65edf0111::boost_numeric_ublas_abs(const T & t)
```

AST · строки 54–58

```
55 Объявляет — using namespace std;
57 Возвращает static_cast<T>(abs( t ))
```

<a id="sym-1713377"></a>

## __anon53d65edf0111::boost_numeric_ublas_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 63 · function

```
boost::enable_if<boost::is_unsigned<T>,T>::type __anon53d65edf0111::boost_numeric_ublas_abs(const T & t)
```

AST · строки 63–65

```
64 Возвращает t
```

<a id="sym-1713378"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 77 · function

```
boost::numeric::ublas::operator +(I in1,std::complex<R> const & in2)
```

AST · строки 77–79

```
78 Возвращает R (in1) + in2
```

<a id="sym-1713379"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 87 · function

```
boost::numeric::ublas::operator +(std::complex<R> const & in1,I in2)
```

AST · строки 87–89

```
88 Возвращает in1 + R (in2)
```

<a id="sym-1713380"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 97 · function

```
boost::numeric::ublas::operator -(I in1,std::complex<R> const & in2)
```

AST · строки 97–99

```
98 Возвращает R (in1) - in2
```

<a id="sym-1713381"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 107 · function

```
boost::numeric::ublas::operator -(std::complex<R> const & in1,I in2)
```

AST · строки 107–109

```
108 Возвращает in1 - R (in2)
```

<a id="sym-1713382"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 117 · function

```
boost::numeric::ublas::operator *(I in1,std::complex<R> const & in2)
```

AST · строки 117–119

```
118 Возвращает R (in1) * in2
```

<a id="sym-1713383"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 127 · function

```
boost::numeric::ublas::operator *(std::complex<R> const & in1,I in2)
```

AST · строки 127–129

```
128 Возвращает in1 * R(in2)
```

<a id="sym-1713384"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 137 · function

```
boost::numeric::ublas::operator /(I in1,std::complex<R> const & in2)
```

AST · строки 137–139

```
138 Возвращает R(in1) / in2
```

<a id="sym-1713385"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 147 · function

```
boost::numeric::ublas::operator /(std::complex<R> const & in1,I in2)
```

AST · строки 147–149

```
148 Возвращает in1 / R (in2)
```

<a id="sym-1713386"></a>

## boost::numeric::ublas::scalar_traits::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 179 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::real(const_reference t)
```

AST · строки 179–181

```
180 Возвращает t
```

<a id="sym-1713387"></a>

## boost::numeric::ublas::scalar_traits::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 184 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::imag(const_reference)
```

AST · строки 184–186

```
185 Возвращает 0
```

<a id="sym-1713388"></a>

## boost::numeric::ublas::scalar_traits::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 189 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::scalar_traits::conj(const_reference t)
```

AST · строки 189–191

```
190 Возвращает t
```

<a id="sym-1713389"></a>

## boost::numeric::ublas::scalar_traits::type_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 195 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::type_abs(const_reference t)
```

AST · строки 195–197

```
196 Возвращает boost_numeric_ublas_abs (t)
```

<a id="sym-1713390"></a>

## boost::numeric::ublas::scalar_traits::type_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 200 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::scalar_traits::type_sqrt(const_reference t)
```

AST · строки 200–203

```
202 Возвращает value_type (boost_numeric_ublas_sqrt (t))
```

<a id="sym-1713391"></a>

## boost::numeric::ublas::scalar_traits::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 207 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::norm_1(const_reference t)
```

AST · строки 207–209

```
208 Возвращает self_type::type_abs (t)
```

<a id="sym-1713392"></a>

## boost::numeric::ublas::scalar_traits::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 212 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::norm_2(const_reference t)
```

AST · строки 212–214

```
213 Возвращает self_type::type_abs (t)
```

<a id="sym-1713393"></a>

## boost::numeric::ublas::scalar_traits::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::scalar_traits::norm_inf(const_reference t)
```

AST · строки 217–219

```
218 Возвращает self_type::type_abs (t)
```

<a id="sym-1713394"></a>

## boost::numeric::ublas::scalar_traits::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 223 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_traits::equals(const_reference t1,const_reference t2)
```

AST · строки 223–228

```
224 Возвращает self_type::norm_inf (t1 - t2) < BOOST_UBLAS_TYPE_CHECK_EPSILON * (std::max) ((std::max) (self_type::norm_inf (t1), self_type::norm_inf (t2)), BOOST_UBLAS_TYPE_CHECK_MIN)
```

<a id="sym-1713395"></a>

## boost::numeric::ublas::complex_traits::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 290 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::real(const_reference t)
```

AST · строки 290–292

```
291 Возвращает std::real (t)
```

<a id="sym-1713396"></a>

## boost::numeric::ublas::complex_traits::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 295 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::imag(const_reference t)
```

AST · строки 295–297

```
296 Возвращает std::imag (t)
```

<a id="sym-1713397"></a>

## boost::numeric::ublas::complex_traits::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 300 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::complex_traits::conj(const_reference t)
```

AST · строки 300–302

```
301 Возвращает std::conj (t)
```

<a id="sym-1713398"></a>

## boost::numeric::ublas::complex_traits::type_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::type_abs(const_reference t)
```

AST · строки 306–308

```
307 Возвращает abs (t)
```

<a id="sym-1713399"></a>

## boost::numeric::ublas::complex_traits::type_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 311 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::complex_traits::type_sqrt(const_reference t)
```

AST · строки 311–313

```
312 Возвращает sqrt (t)
```

<a id="sym-1713400"></a>

## boost::numeric::ublas::complex_traits::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 317 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::norm_1(const_reference t)
```

AST · строки 317–322

```
318 Возвращает self_type::type_abs (t)
```

<a id="sym-1713401"></a>

## boost::numeric::ublas::complex_traits::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 325 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::norm_2(const_reference t)
```

AST · строки 325–327

```
326 Возвращает self_type::type_abs (t)
```

<a id="sym-1713402"></a>

## boost::numeric::ublas::complex_traits::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 330 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::complex_traits::norm_inf(const_reference t)
```

AST · строки 330–335

```
331 Возвращает self_type::type_abs (t)
```

<a id="sym-1713403"></a>

## boost::numeric::ublas::complex_traits::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 339 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::complex_traits::equals(const_reference t1,const_reference t2)
```

AST · строки 339–344

```
340 Возвращает self_type::norm_inf (t1 - t2) < BOOST_UBLAS_TYPE_CHECK_EPSILON * (std::max) ((std::max) (self_type::norm_inf (t1), self_type::norm_inf (t2)), BOOST_UBLAS_TYPE_CHECK_MIN)
```

<a id="sym-1713404"></a>

## boost::numeric::ublas::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 568 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::increment(I & it,const I & it_end,typename I::difference_type compare,packed_random_access_iterator_tag)
```

AST · строки 568–570

```
569 Обновляет it операцией += с (std::min) (compare, it_end - it)
```

<a id="sym-1713405"></a>

## boost::numeric::ublas::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 573 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::increment(I & it,const I &,typename I::difference_type,sparse_bidirectional_iterator_tag)
```

AST · строки 573–575

```
574 Операция — ++ it
```

<a id="sym-1713406"></a>

## boost::numeric::ublas::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 578 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::increment(I & it,const I & it_end,typename I::difference_type compare)
```

AST с фрагментами · строки 578–580

```
579 Фрагмент с неоднозначным синтаксисом — increment (it, it_end, compare, typename I::iterator_category ())
579 Операция — ;
```

<a id="sym-1713407"></a>

## boost::numeric::ublas::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 584 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::increment(I & it,const I & it_end)
```

AST с фрагментами · строки 584–593

```
585 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
586   Объявляет — I cit (it);
587   Цикл с условием — while (cit != it_end)
588     Вызывает BOOST_UBLAS_CHECK (*cit == typename I::value_type/*zero*/(), internal_logic ())
589     Операция — ++ cit
592 Записывает в it значение it_end
```

<a id="sym-1713408"></a>

## boost::numeric::ublas::vector_view_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 708 · function

```
const_iterator boost::numeric::ublas::vector_view_traits::begin(const VECTOR & v)
```

Возвращает результат v.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–710

```
709 Возвращает v.begin()
```

<a id="sym-1713409"></a>

## boost::numeric::ublas::vector_view_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 713 · function

```
const_iterator boost::numeric::ublas::vector_view_traits::end(const VECTOR & v)
```

Возвращает результат v.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–715

```
714 Возвращает v.end()
```

<a id="sym-1713410"></a>

## boost::numeric::ublas::mutable_vector_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 729 · function

```
iterator boost::numeric::ublas::mutable_vector_traits::begin(VECTOR & v)
```

Возвращает результат v.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–731

```
730 Возвращает v.begin()
```

<a id="sym-1713411"></a>

## boost::numeric::ublas::mutable_vector_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits.hpp, строка 735 · function

```
iterator boost::numeric::ublas::mutable_vector_traits::end(VECTOR & v)
```

Возвращает результат v.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–737

```
736 Возвращает v.end()
```

<a id="sym-1713412"></a>

## boost::numeric::ublas::vector_view_traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits/c_array.hpp, строка 86 · function

```
const_iterator boost::numeric::ublas::vector_view_traits::begin(const vector_type & v)
```

AST · строки 86–88

```
87 Возвращает & (v[0])
```

<a id="sym-1713413"></a>

## boost::numeric::ublas::vector_view_traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/traits/c_array.hpp, строка 91 · function

```
const_iterator boost::numeric::ublas::vector_view_traits::end(const vector_type & v)
```

AST · строки 91–93

```
92 Возвращает & (v[N])
```

<a id="sym-1713414"></a>

## boost::numeric::ublas::detail::matrix_resize_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 30 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::matrix_resize_preserve(M & m,M & temporary)
```

AST · строки 30–57

```
31 Операция — typedef L layout_type;
32 Операция — typedef T triangular_type;
33 Операция — typedef typename M::size_type size_type;
34 Объявляет — const size_type msize1 (m.size1 ());
35 Объявляет — const size_type msize2 (m.size2 ());
36 Объявляет — const size_type size1 (temporary.size1 ());
37 Объявляет — const size_type size2 (temporary.size2 ());
39 Объявляет — const size_type size1_min = (std::min) (size1, msize1);
40 Объявляет — const size_type size2_min = (std::min) (size2, msize2);
42 Объявляет — const size_type major_size = layout_type::size_M (size1_min, size2_min);
43 Объявляет — const size_type minor_size = layout_type::size_m (size1_min, size2_min);
45 Цикл — for (size_type major = 0; major != major_size; ++major)
46   Цикл — for (size_type minor = 0; minor != minor_size; ++minor)
48     Объявляет — const size_type i1 = layout_type::index_M(major, minor);
49     Объявляет — const size_type i2 = layout_type::index_m(major, minor);
50     Если ( triangular_type::other(i1,i2) )
51       Записывает в temporary.data () [triangular_type::element (layout_type (), i1, size1, i2, size2)] значение m.data() [triangular_type::element (layout_type (), i1, msize1, i2, msize2)]
56 Вызывает m.assign_temporary (temporary)
```

<a id="sym-1713415"></a>

## boost::numeric::ublas::triangular_matrix::triangular_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 105 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::triangular_matrix()
```

AST · строки 105–107

```
105 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ (0)
107 Пустое тело функции.
```

<a id="sym-1713416"></a>

## boost::numeric::ublas::triangular_matrix::triangular_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 109 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::triangular_matrix(size_type size1,size_type size2)
```

AST · строки 109–112

```
109 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (triangular_type::packed_size (layout_type (), size1, size2))
111 Пустое тело функции.
```

<a id="sym-1713417"></a>

## boost::numeric::ublas::triangular_matrix::triangular_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 114 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::triangular_matrix(size_type size1,size_type size2,const array_type & data)
```

AST · строки 114–116

```
114 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (data)
116 Пустое тело функции.
```

<a id="sym-1713418"></a>

## boost::numeric::ublas::triangular_matrix::triangular_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 118 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::triangular_matrix(const triangular_matrix & m)
```

AST · строки 118–120

```
118 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
120 Пустое тело функции.
```

<a id="sym-1713419"></a>

## boost::numeric::ublas::triangular_matrix::triangular_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 123 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::triangular_matrix(const matrix_expression<AE> & ae)
```

AST · строки 123–128

```
123 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ (triangular_type::packed_size (layout_type (), size1_, size2_))
127 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1713420"></a>

## boost::numeric::ublas::triangular_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 132 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::size1() const
```

AST · строки 132–134

```
133 Возвращает size1_
```

<a id="sym-1713421"></a>

## boost::numeric::ublas::triangular_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 136 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::size2() const
```

AST · строки 136–138

```
137 Возвращает size2_
```

<a id="sym-1713422"></a>

## boost::numeric::ublas::triangular_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 142 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::triangular_matrix::data() const
```

Границы Ctags · строки 142–144

```
143 Возвращает data_
```

<a id="sym-1713423"></a>

## boost::numeric::ublas::triangular_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 146 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::triangular_matrix::data()
```

Границы Ctags · строки 146–148

```
147 Возвращает data_
```

<a id="sym-1713424"></a>

## boost::numeric::ublas::triangular_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 152 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 152–162

```
153 Если (preserve)
154   Объявляет — self_type temporary (size1, size2);
155   Вызывает detail::matrix_resize_preserve<layout_type, triangular_type> (*this, temporary)
157 Иначе
158   Вызывает data ().resize (triangular_type::packed_size (layout_type (), size1, size2))
159   Записывает в size1_ значение size1
160   Записывает в size2_ значение size2
```

<a id="sym-1713425"></a>

## boost::numeric::ublas::triangular_matrix::resize_packed_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 164 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_matrix::resize_packed_preserve(size_type size1,size_type size2)
```

AST · строки 164–168

```
165 Записывает в size1_ значение size1
166 Записывает в size2_ значение size2
167 Вызывает data ().resize (triangular_type::packed_size (layout_type (), size1_, size2_), value_type ())
```

<a id="sym-1713426"></a>

## boost::numeric::ublas::triangular_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 172 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_matrix::operator () (size_type i,size_type j) const
```

AST · строки 172–181

```
173 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
174 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
175 Если (triangular_type::other (i, j))
176   Возвращает data () [triangular_type::element (layout_type (), i, size1_, j, size2_)]
177 Иначе
177   Если (triangular_type::one (i, j))
178     Возвращает one_
179   Иначе
180     Возвращает zero_
```

<a id="sym-1713427"></a>

## boost::numeric::ublas::triangular_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::at_element(size_type i,size_type j)
```

AST · строки 183–187

```
184 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
185 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
186 Возвращает data () [triangular_type::element (layout_type (), i, size1_, j, size2_)]
```

<a id="sym-1713428"></a>

## boost::numeric::ublas::triangular_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 189 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::operator () (size_type i,size_type j)
```

AST · строки 189–197

```
190 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
191 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
192 Если (!triangular_type::other (i, j))
193   Вызывает bad_index ().raise ()
196 Возвращает data () [triangular_type::element (layout_type (), i, size1_, j, size2_)]
```

<a id="sym-1713429"></a>

## boost::numeric::ublas::triangular_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 201 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 201–203

```
202 Возвращает (operator () (i, j) = t)
```

<a id="sym-1713430"></a>

## boost::numeric::ublas::triangular_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 205 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_matrix::erase_element(size_type i,size_type j)
```

AST с фрагментами · строки 205–207

```
206 Фрагмент с неоднозначным синтаксисом — operator () (i, j) =
206 Вызывает value_type/*zero*/()
```

<a id="sym-1713431"></a>

## boost::numeric::ublas::triangular_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 211 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_matrix::clear()
```

AST · строки 211–214

```
213 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1713432"></a>

## boost::numeric::ublas::triangular_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 218 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator =(const triangular_matrix & m)
```

Границы Ctags · строки 218–223

```
219 Записывает в size1_ значение m.size1_
220 Записывает в size2_ значение m.size2_
221 Записывает в data () значение m.data ()
222 Возвращает *this
```

<a id="sym-1713433"></a>

## boost::numeric::ublas::triangular_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 225 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::assign_temporary(triangular_matrix & m)
```

Границы Ctags · строки 225–228

```
226 Вызывает swap (m)
227 Возвращает *this
```

<a id="sym-1713434"></a>

## boost::numeric::ublas::triangular_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 231 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 231–234

```
232 Объявляет — self_type temporary (ae);
233 Возвращает assign_temporary (temporary)
```

<a id="sym-1713435"></a>

## boost::numeric::ublas::triangular_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 237 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 237–240

```
238 Вызывает matrix_assign<scalar_assign> (*this, ae)
239 Возвращает *this
```

<a id="sym-1713436"></a>

## boost::numeric::ublas::triangular_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 243 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 243–246

```
244 Объявляет — self_type temporary (*this + ae);
245 Возвращает assign_temporary (temporary)
```

<a id="sym-1713437"></a>

## boost::numeric::ublas::triangular_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 249 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 249–252

```
250 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
251 Возвращает *this
```

<a id="sym-1713438"></a>

## boost::numeric::ublas::triangular_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 255 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 255–258

```
256 Объявляет — self_type temporary (*this - ae);
257 Возвращает assign_temporary (temporary)
```

<a id="sym-1713439"></a>

## boost::numeric::ublas::triangular_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 261 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 261–264

```
262 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
263 Возвращает *this
```

<a id="sym-1713440"></a>

## boost::numeric::ublas::triangular_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 267 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 267–270

```
268 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
269 Возвращает *this
```

<a id="sym-1713441"></a>

## boost::numeric::ublas::triangular_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 273 · function

```
BOOST_UBLAS_INLINE triangular_matrix & boost::numeric::ublas::triangular_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 273–276

```
274 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
275 Возвращает *this
```

<a id="sym-1713442"></a>

## boost::numeric::ublas::triangular_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 280 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_matrix::swap(triangular_matrix & m)
```

AST · строки 280–287

```
281 Если (this != &m)
283   Вызывает std::swap (size1_, m.size1_)
284   Вызывает std::swap (size2_, m.size2_)
285   Вызывает data ().swap (m.data ())
```

<a id="sym-1713443"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 289 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(triangular_matrix & m1,triangular_matrix & m2)
```

AST · строки 289–291

```
290 Вызывает m1.swap (m2)
```

<a id="sym-1713444"></a>

## boost::numeric::ublas::triangular_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 312 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_matrix::find1(int rank,size_type i,size_type j) const
```

AST · строки 312–318

```
313 Если (rank == 1)
314   Записывает в i значение triangular_type::restrict1 (i, j, size1_, size2_)
315 Если (rank == 0)
316   Записывает в i значение triangular_type::global_restrict1 (i, size1_, j, size2_)
317 Возвращает const_iterator1 (*this, i, j)
```

<a id="sym-1713445"></a>

## boost::numeric::ublas::triangular_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 320 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_matrix::find1(int rank,size_type i,size_type j)
```

AST · строки 320–326

```
321 Если (rank == 1)
322   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1_, size2_)
323 Если (rank == 0)
324   Записывает в i значение triangular_type::global_mutable_restrict1 (i, size1_, j, size2_)
325 Возвращает iterator1 (*this, i, j)
```

<a id="sym-1713446"></a>

## boost::numeric::ublas::triangular_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 328 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_matrix::find2(int rank,size_type i,size_type j) const
```

AST · строки 328–334

```
329 Если (rank == 1)
330   Записывает в j значение triangular_type::restrict2 (i, j, size1_, size2_)
331 Если (rank == 0)
332   Записывает в j значение triangular_type::global_restrict2 (i, size1_, j, size2_)
333 Возвращает const_iterator2 (*this, i, j)
```

<a id="sym-1713447"></a>

## boost::numeric::ublas::triangular_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 336 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_matrix::find2(int rank,size_type i,size_type j)
```

AST · строки 336–342

```
337 Если (rank == 1)
338   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1_, size2_)
339 Если (rank == 0)
340   Записывает в j значение triangular_type::global_mutable_restrict2 (i, size1_, j, size2_)
341 Возвращает iterator2 (*this, i, j)
```

<a id="sym-1713448"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 362 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1()
```

AST · строки 362–363

```
362 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
363 Пустое тело функции.
```

<a id="sym-1713449"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 365 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1(const self_type & m,size_type it1,size_type it2)
```

AST · строки 365–366

```
365 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
366 Пустое тело функции.
```

<a id="sym-1713450"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 368 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 368–369

```
368 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
369 Пустое тело функции.
```

<a id="sym-1713451"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 373 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 373–376

```
374 Операция — ++ it1_
375 Возвращает *this
```

<a id="sym-1713452"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 378 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 378–381

```
379 Операция — -- it1_
380 Возвращает *this
```

<a id="sym-1713453"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 383 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 383–386

```
384 Обновляет it1_ операцией += с n
385 Возвращает *this
```

<a id="sym-1713454"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 388 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 388–391

```
389 Обновляет it1_ операцией -= с n
390 Возвращает *this
```

<a id="sym-1713455"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 393 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 393–397

```
394 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
395 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
396 Возвращает it1_ - it.it1_
```

<a id="sym-1713456"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 401 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_matrix::const_iterator1::operator *() const
```

AST · строки 401–403

```
402 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1713457"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 405 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 405–407

```
406 Возвращает *(*this + n)
```

<a id="sym-1713458"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 414 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::begin() const
```

AST · строки 414–416

```
415 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1713459"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 421 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::cbegin() const
```

AST · строки 421–423

```
422 Возвращает begin ()
```

<a id="sym-1713460"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 428 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::end() const
```

AST · строки 428–430

```
429 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1713461"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 435 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::cend() const
```

AST · строки 435–437

```
436 Возвращает end ()
```

<a id="sym-1713462"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 442 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::rbegin() const
```

AST · строки 442–444

```
443 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1713463"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 449 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::crbegin() const
```

AST · строки 449–451

```
450 Возвращает rbegin ()
```

<a id="sym-1713464"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 456 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::rend() const
```

AST · строки 456–458

```
457 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1713465"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 463 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::const_iterator1::crend() const
```

AST · строки 463–465

```
464 Возвращает rend ()
```

<a id="sym-1713466"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::const_iterator1::index1() const
```

AST · строки 470–472

```
471 Возвращает it1_
```

<a id="sym-1713467"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 474 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::const_iterator1::index2() const
```

AST · строки 474–476

```
475 Возвращает it2_
```

<a id="sym-1713468"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 480 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 480–485

```
481 Вызывает container_const_reference<self_type>::assign (&it ())
482 Записывает в it1_ значение it.it1_
483 Записывает в it2_ значение it.it2_
484 Возвращает *this
```

<a id="sym-1713469"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 489 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 489–493

```
490 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
491 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
492 Возвращает it1_ == it.it1_
```

<a id="sym-1713470"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 495 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 495–499

```
496 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
497 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
498 Возвращает it1_ < it.it1_
```

<a id="sym-1713471"></a>

## boost::numeric::ublas::triangular_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 508 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_matrix::begin1() const
```

AST · строки 508–510

```
509 Возвращает find1 (0, 0, 0)
```

<a id="sym-1713472"></a>

## boost::numeric::ublas::triangular_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 512 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_matrix::cbegin1() const
```

AST · строки 512–514

```
513 Возвращает begin1 ()
```

<a id="sym-1713473"></a>

## boost::numeric::ublas::triangular_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 516 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_matrix::end1() const
```

AST · строки 516–518

```
517 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1713474"></a>

## boost::numeric::ublas::triangular_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 520 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_matrix::cend1() const
```

AST · строки 520–522

```
521 Возвращает end1 ()
```

<a id="sym-1713475"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 540 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::iterator1::iterator1()
```

AST · строки 540–541

```
540 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
541 Пустое тело функции.
```

<a id="sym-1713476"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 543 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::iterator1::iterator1(self_type & m,size_type it1,size_type it2)
```

AST · строки 543–544

```
543 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
544 Пустое тело функции.
```

<a id="sym-1713477"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 548 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_matrix::iterator1::operator ++()
```

Границы Ctags · строки 548–551

```
549 Операция — ++ it1_
550 Возвращает *this
```

<a id="sym-1713478"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 553 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_matrix::iterator1::operator --()
```

Границы Ctags · строки 553–556

```
554 Операция — -- it1_
555 Возвращает *this
```

<a id="sym-1713479"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 558 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 558–561

```
559 Обновляет it1_ операцией += с n
560 Возвращает *this
```

<a id="sym-1713480"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 563 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 563–566

```
564 Обновляет it1_ операцией -= с n
565 Возвращает *this
```

<a id="sym-1713481"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 568 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 568–572

```
569 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
570 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
571 Возвращает it1_ - it.it1_
```

<a id="sym-1713482"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 576 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::iterator1::operator *() const
```

AST · строки 576–578

```
577 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1713483"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 580 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 580–582

```
581 Возвращает *(*this + n)
```

<a id="sym-1713484"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 589 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::triangular_matrix::iterator1::begin() const
```

AST · строки 589–591

```
590 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1713485"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 596 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::triangular_matrix::iterator1::end() const
```

AST · строки 596–598

```
597 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1713486"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 603 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::triangular_matrix::iterator1::rbegin() const
```

AST · строки 603–605

```
604 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1713487"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 610 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::triangular_matrix::iterator1::rend() const
```

AST · строки 610–612

```
611 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1713488"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 617 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::iterator1::index1() const
```

AST · строки 617–619

```
618 Возвращает it1_
```

<a id="sym-1713489"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 621 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::iterator1::index2() const
```

AST · строки 621–623

```
622 Возвращает it2_
```

<a id="sym-1713490"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 627 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 627–632

```
628 Вызывает container_reference<self_type>::assign (&it ())
629 Записывает в it1_ значение it.it1_
630 Записывает в it2_ значение it.it2_
631 Возвращает *this
```

<a id="sym-1713491"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 636 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 636–640

```
637 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
638 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
639 Возвращает it1_ == it.it1_
```

<a id="sym-1713492"></a>

## boost::numeric::ublas::triangular_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 642 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 642–646

```
643 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
644 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
645 Возвращает it1_ < it.it1_
```

<a id="sym-1713493"></a>

## boost::numeric::ublas::triangular_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 657 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_matrix::begin1()
```

AST · строки 657–659

```
658 Возвращает find1 (0, 0, 0)
```

<a id="sym-1713494"></a>

## boost::numeric::ublas::triangular_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 661 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_matrix::end1()
```

AST · строки 661–663

```
662 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1713495"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 681 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2()
```

AST · строки 681–682

```
681 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
682 Пустое тело функции.
```

<a id="sym-1713496"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 684 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2(const self_type & m,size_type it1,size_type it2)
```

AST · строки 684–685

```
684 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
685 Пустое тело функции.
```

<a id="sym-1713497"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 687 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 687–688

```
687 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
688 Пустое тело функции.
```

<a id="sym-1713498"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 692 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 692–695

```
693 Операция — ++ it2_
694 Возвращает *this
```

<a id="sym-1713499"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 697 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 697–700

```
698 Операция — -- it2_
699 Возвращает *this
```

<a id="sym-1713500"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 702 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 702–705

```
703 Обновляет it2_ операцией += с n
704 Возвращает *this
```

<a id="sym-1713501"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 707 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 707–710

```
708 Обновляет it2_ операцией -= с n
709 Возвращает *this
```

<a id="sym-1713502"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 712 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 712–716

```
713 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
714 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
715 Возвращает it2_ - it.it2_
```

<a id="sym-1713503"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 720 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_matrix::const_iterator2::operator *() const
```

AST · строки 720–722

```
721 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1713504"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 724 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 724–726

```
725 Возвращает *(*this + n)
```

<a id="sym-1713505"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 733 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::begin() const
```

AST · строки 733–735

```
734 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1713506"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 740 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::cbegin() const
```

AST · строки 740–742

```
741 Возвращает begin ()
```

<a id="sym-1713507"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 747 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::end() const
```

AST · строки 747–749

```
748 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1713508"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 754 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::cend() const
```

AST · строки 754–756

```
755 Возвращает end ()
```

<a id="sym-1713509"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 761 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::rbegin() const
```

AST · строки 761–763

```
762 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1713510"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 768 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::crbegin() const
```

AST · строки 768–770

```
769 Возвращает rbegin ()
```

<a id="sym-1713511"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 776 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::rend() const
```

AST · строки 776–778

```
777 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1713512"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 783 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::const_iterator2::crend() const
```

AST · строки 783–785

```
784 Возвращает rend ()
```

<a id="sym-1713513"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 790 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::const_iterator2::index1() const
```

AST · строки 790–792

```
791 Возвращает it1_
```

<a id="sym-1713514"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 794 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::const_iterator2::index2() const
```

AST · строки 794–796

```
795 Возвращает it2_
```

<a id="sym-1713515"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 800 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 800–805

```
801 Вызывает container_const_reference<self_type>::assign (&it ())
802 Записывает в it1_ значение it.it1_
803 Записывает в it2_ значение it.it2_
804 Возвращает *this
```

<a id="sym-1713516"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 809 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 809–813

```
810 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
811 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
812 Возвращает it2_ == it.it2_
```

<a id="sym-1713517"></a>

## boost::numeric::ublas::triangular_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 815 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 815–819

```
816 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
817 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
818 Возвращает it2_ < it.it2_
```

<a id="sym-1713518"></a>

## boost::numeric::ublas::triangular_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 828 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_matrix::begin2() const
```

AST · строки 828–830

```
829 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713519"></a>

## boost::numeric::ublas::triangular_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 832 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_matrix::cbegin2() const
```

AST · строки 832–834

```
833 Возвращает begin2 ()
```

<a id="sym-1713520"></a>

## boost::numeric::ublas::triangular_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 836 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_matrix::end2() const
```

AST · строки 836–838

```
837 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1713521"></a>

## boost::numeric::ublas::triangular_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 840 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_matrix::cend2() const
```

AST · строки 840–842

```
841 Возвращает end2 ()
```

<a id="sym-1713522"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 860 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::iterator2::iterator2()
```

AST · строки 860–861

```
860 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
861 Пустое тело функции.
```

<a id="sym-1713523"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 863 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_matrix::iterator2::iterator2(self_type & m,size_type it1,size_type it2)
```

AST · строки 863–864

```
863 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
864 Пустое тело функции.
```

<a id="sym-1713524"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 868 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_matrix::iterator2::operator ++()
```

Границы Ctags · строки 868–871

```
869 Операция — ++ it2_
870 Возвращает *this
```

<a id="sym-1713525"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 873 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_matrix::iterator2::operator --()
```

Границы Ctags · строки 873–876

```
874 Операция — -- it2_
875 Возвращает *this
```

<a id="sym-1713526"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 878–881

```
879 Обновляет it2_ операцией += с n
880 Возвращает *this
```

<a id="sym-1713527"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 883–886

```
884 Обновляет it2_ операцией -= с n
885 Возвращает *this
```

<a id="sym-1713528"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 888 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 888–892

```
889 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
890 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
891 Возвращает it2_ - it.it2_
```

<a id="sym-1713529"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 896 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::iterator2::operator *() const
```

AST · строки 896–898

```
897 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1713530"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 900 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 900–902

```
901 Возвращает *(*this + n)
```

<a id="sym-1713531"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 909 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::triangular_matrix::iterator2::begin() const
```

AST · строки 909–911

```
910 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1713532"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 916 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::triangular_matrix::iterator2::end() const
```

AST · строки 916–918

```
917 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1713533"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 923 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::triangular_matrix::iterator2::rbegin() const
```

AST · строки 923–925

```
924 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1713534"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 930 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::triangular_matrix::iterator2::rend() const
```

AST · строки 930–932

```
931 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1713535"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 937 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::iterator2::index1() const
```

AST · строки 937–939

```
938 Возвращает it1_
```

<a id="sym-1713536"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 941 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_matrix::iterator2::index2() const
```

AST · строки 941–943

```
942 Возвращает it2_
```

<a id="sym-1713537"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 947 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 947–952

```
948 Вызывает container_reference<self_type>::assign (&it ())
949 Записывает в it1_ значение it.it1_
950 Записывает в it2_ значение it.it2_
951 Возвращает *this
```

<a id="sym-1713538"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 956 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 956–960

```
957 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
958 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
959 Возвращает it2_ == it.it2_
```

<a id="sym-1713539"></a>

## boost::numeric::ublas::triangular_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 962 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 962–966

```
963 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
964 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
965 Возвращает it2_ < it.it2_
```

<a id="sym-1713540"></a>

## boost::numeric::ublas::triangular_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 977 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_matrix::begin2()
```

AST · строки 977–979

```
978 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713541"></a>

## boost::numeric::ublas::triangular_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 981 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_matrix::end2()
```

AST · строки 981–983

```
982 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1713542"></a>

## boost::numeric::ublas::triangular_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 988 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::rbegin1() const
```

AST · строки 988–990

```
989 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1713543"></a>

## boost::numeric::ublas::triangular_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 992 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::crbegin1() const
```

AST · строки 992–994

```
993 Возвращает rbegin1 ()
```

<a id="sym-1713544"></a>

## boost::numeric::ublas::triangular_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 996 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::rend1() const
```

AST · строки 996–998

```
997 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1713545"></a>

## boost::numeric::ublas::triangular_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1000 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_matrix::crend1() const
```

AST · строки 1000–1002

```
1001 Возвращает rend1 ()
```

<a id="sym-1713546"></a>

## boost::numeric::ublas::triangular_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1005 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::triangular_matrix::rbegin1()
```

AST · строки 1005–1007

```
1006 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1713547"></a>

## boost::numeric::ublas::triangular_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1009 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::triangular_matrix::rend1()
```

AST · строки 1009–1011

```
1010 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1713548"></a>

## boost::numeric::ublas::triangular_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1014 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::rbegin2() const
```

AST · строки 1014–1016

```
1015 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1713549"></a>

## boost::numeric::ublas::triangular_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1018 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::crbegin2() const
```

AST · строки 1018–1020

```
1019 Возвращает rbegin2 ()
```

<a id="sym-1713550"></a>

## boost::numeric::ublas::triangular_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1022 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::rend2() const
```

AST · строки 1022–1024

```
1023 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1713551"></a>

## boost::numeric::ublas::triangular_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_matrix::crend2() const
```

AST · строки 1026–1028

```
1027 Возвращает rend2 ()
```

<a id="sym-1713552"></a>

## boost::numeric::ublas::triangular_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1031 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::triangular_matrix::rbegin2()
```

AST · строки 1031–1033

```
1032 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1713553"></a>

## boost::numeric::ublas::triangular_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1035 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::triangular_matrix::rend2()
```

AST · строки 1035–1037

```
1036 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1713554"></a>

## boost::numeric::ublas::triangular_adaptor::triangular_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1088 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::triangular_adaptor(matrix_type & data)
```

AST · строки 1088–1090

```
1088 Инициализирует — : matrix_expression<self_type> (), data_ (data)
1090 Пустое тело функции.
```

<a id="sym-1713555"></a>

## boost::numeric::ublas::triangular_adaptor::triangular_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1092 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::triangular_adaptor(const triangular_adaptor & m)
```

AST · строки 1092–1094

```
1092 Инициализирует — : matrix_expression<self_type> (), data_ (m.data_)
1094 Пустое тело функции.
```

<a id="sym-1713556"></a>

## boost::numeric::ublas::triangular_adaptor::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1098 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::size1() const
```

AST · строки 1098–1100

```
1099 Возвращает data_.size1 ()
```

<a id="sym-1713557"></a>

## boost::numeric::ublas::triangular_adaptor::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1102 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::size2() const
```

AST · строки 1102–1104

```
1103 Возвращает data_.size2 ()
```

<a id="sym-1713558"></a>

## boost::numeric::ublas::triangular_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1108 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::triangular_adaptor::data() const
```

Границы Ctags · строки 1108–1110

```
1109 Возвращает data_
```

<a id="sym-1713559"></a>

## boost::numeric::ublas::triangular_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1112 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::triangular_adaptor::data()
```

Границы Ctags · строки 1112–1114

```
1113 Возвращает data_
```

<a id="sym-1713560"></a>

## boost::numeric::ublas::triangular_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1119 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1119–1128

```
1120 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1121 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1122 Если (triangular_type::other (i, j))
1123   Возвращает data () (i, j)
1124 Иначе
1124   Если (triangular_type::one (i, j))
1125     Возвращает one_
1126   Иначе
1127     Возвращает zero_
```

<a id="sym-1713561"></a>

## boost::numeric::ublas::triangular_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1130 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::operator () (size_type i,size_type j)
```

AST · строки 1130–1138

```
1131 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1132 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1133 Если (!triangular_type::other (i, j))
1134   Вызывает bad_index ().raise ()
1137 Возвращает data () (i, j)
```

<a id="sym-1713562"></a>

## boost::numeric::ublas::triangular_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1141 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1141–1149

```
1142 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1143 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1144 Если (!triangular_type::other (i, j))
1145   Вызывает bad_index ().raise ()
1148 Возвращает data () (i, j)
```

<a id="sym-1713563"></a>

## boost::numeric::ublas::triangular_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1154 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator =(const triangular_adaptor & m)
```

Границы Ctags · строки 1154–1157

```
1155 Вызывает matrix_assign<scalar_assign> (*this, m)
1156 Возвращает *this
```

<a id="sym-1713564"></a>

## boost::numeric::ublas::triangular_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1159 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::assign_temporary(triangular_adaptor & m)
```

Границы Ctags · строки 1159–1162

```
1160 Записывает в *this значение m
1161 Возвращает *this
```

<a id="sym-1713565"></a>

## boost::numeric::ublas::triangular_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1165 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1165–1168

```
1166 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (ae))
1167 Возвращает *this
```

<a id="sym-1713566"></a>

## boost::numeric::ublas::triangular_adaptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1171 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1171–1174

```
1172 Вызывает matrix_assign<scalar_assign> (*this, ae)
1173 Возвращает *this
```

<a id="sym-1713567"></a>

## boost::numeric::ublas::triangular_adaptor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1177 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1177–1180

```
1178 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (*this + ae))
1179 Возвращает *this
```

<a id="sym-1713568"></a>

## boost::numeric::ublas::triangular_adaptor::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1183 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1183–1186

```
1184 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
1185 Возвращает *this
```

<a id="sym-1713569"></a>

## boost::numeric::ublas::triangular_adaptor::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1189 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1189–1192

```
1190 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (*this - ae))
1191 Возвращает *this
```

<a id="sym-1713570"></a>

## boost::numeric::ublas::triangular_adaptor::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1195 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1195–1198

```
1196 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
1197 Возвращает *this
```

<a id="sym-1713571"></a>

## boost::numeric::ublas::triangular_adaptor::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1201 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator *=(const AT & at)
```

Границы Ctags · строки 1201–1204

```
1202 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1203 Возвращает *this
```

<a id="sym-1713572"></a>

## boost::numeric::ublas::triangular_adaptor::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1207 · function

```
BOOST_UBLAS_INLINE triangular_adaptor & boost::numeric::ublas::triangular_adaptor::operator /=(const AT & at)
```

Границы Ctags · строки 1207–1210

```
1208 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1209 Возвращает *this
```

<a id="sym-1713573"></a>

## boost::numeric::ublas::triangular_adaptor::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1214 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::same_closure(const triangular_adaptor & ta) const
```

AST · строки 1214–1216

```
1215 Возвращает (*this).data ().same_closure (ta.data ())
```

<a id="sym-1713574"></a>

## boost::numeric::ublas::triangular_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1220 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::triangular_adaptor::swap(triangular_adaptor & m)
```

AST · строки 1220–1223

```
1221 Если (this != &m)
1222   Вызывает matrix_swap<scalar_swap> (*this, m)
```

<a id="sym-1713575"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1225 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(triangular_adaptor & m1,triangular_adaptor & m2)
```

AST · строки 1225–1227

```
1226 Вызывает m1.swap (m2)
```

<a id="sym-1713576"></a>

## boost::numeric::ublas::triangular_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1259 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_adaptor::find1(int rank,size_type i,size_type j) const
```

AST · строки 1259–1265

```
1260 Если (rank == 1)
1261   Записывает в i значение triangular_type::restrict1 (i, j, size1(), size2())
1262 Если (rank == 0)
1263   Записывает в i значение triangular_type::global_restrict1 (i, size1(), j, size2())
1264 Возвращает const_iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1713577"></a>

## boost::numeric::ublas::triangular_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1267 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_adaptor::find1(int rank,size_type i,size_type j)
```

AST · строки 1267–1273

```
1268 Если (rank == 1)
1269   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1(), size2())
1270 Если (rank == 0)
1271   Записывает в i значение triangular_type::global_mutable_restrict1 (i, size1(), j, size2())
1272 Возвращает iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1713578"></a>

## boost::numeric::ublas::triangular_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1275 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_adaptor::find2(int rank,size_type i,size_type j) const
```

AST · строки 1275–1281

```
1276 Если (rank == 1)
1277   Записывает в j значение triangular_type::restrict2 (i, j, size1(), size2())
1278 Если (rank == 0)
1279   Записывает в j значение triangular_type::global_restrict2 (i, size1(), j, size2())
1280 Возвращает const_iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1713579"></a>

## boost::numeric::ublas::triangular_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1283 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_adaptor::find2(int rank,size_type i,size_type j)
```

AST · строки 1283–1289

```
1284 Если (rank == 1)
1285   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1(), size2())
1286 Если (rank == 0)
1287   Записывает в j значение triangular_type::global_mutable_restrict2 (i, size1(), j, size2())
1288 Возвращает iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1713580"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1310 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1()
```

AST · строки 1310–1311

```
1310 Инициализирует — : container_const_reference<self_type> (), it1_ ()
1311 Пустое тело функции.
```

<a id="sym-1713581"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1313 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1(const self_type & m,const const_subiterator1_type & it1)
```

AST · строки 1313–1314

```
1313 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1)
1314 Пустое тело функции.
```

<a id="sym-1713582"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1316 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1316–1317

```
1316 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_)
1317 Пустое тело функции.
```

<a id="sym-1713583"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1321 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_adaptor::const_iterator1::operator ++()
```

Границы Ctags · строки 1321–1324

```
1322 Операция — ++ it1_
1323 Возвращает *this
```

<a id="sym-1713584"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1326 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_adaptor::const_iterator1::operator --()
```

Границы Ctags · строки 1326–1329

```
1327 Операция — -- it1_
1328 Возвращает *this
```

<a id="sym-1713585"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1331 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_adaptor::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1331–1334

```
1332 Обновляет it1_ операцией += с n
1333 Возвращает *this
```

<a id="sym-1713586"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1336 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_adaptor::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1336–1339

```
1337 Обновляет it1_ операцией -= с n
1338 Возвращает *this
```

<a id="sym-1713587"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1341 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_adaptor::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1341–1344

```
1342 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1343 Возвращает it1_ - it.it1_
```

<a id="sym-1713588"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1348 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_adaptor::const_iterator1::operator *() const
```

AST · строки 1348–1357

```
1349 Объявляет — size_type i = index1 ();
1350 Объявляет — size_type j = index2 ();
1351 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1352 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1353 Если (triangular_type::other (i, j))
1354   Возвращает *it1_
1355 Иначе
1356   Возвращает (*this) () (i, j)
```

<a id="sym-1713589"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1359 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_adaptor::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1359–1361

```
1360 Возвращает *(*this + n)
```

<a id="sym-1713590"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1368 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::begin() const
```

AST · строки 1368–1370

```
1369 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1713591"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1375 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::cbegin() const
```

AST · строки 1375–1377

```
1376 Возвращает begin ()
```

<a id="sym-1713592"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1382 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::end() const
```

AST · строки 1382–1384

```
1383 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1713593"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1389 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::cend() const
```

AST · строки 1389–1391

```
1390 Возвращает end ()
```

<a id="sym-1713594"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1397 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::rbegin() const
```

AST · строки 1397–1399

```
1398 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1713595"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1404 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::crbegin() const
```

AST · строки 1404–1406

```
1405 Возвращает rbegin ()
```

<a id="sym-1713596"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1411 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::rend() const
```

AST · строки 1411–1413

```
1412 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1713597"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1418 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::const_iterator1::crend() const
```

AST · строки 1418–1420

```
1419 Возвращает rend ()
```

<a id="sym-1713598"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1425 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::const_iterator1::index1() const
```

AST · строки 1425–1427

```
1426 Возвращает it1_.index1 ()
```

<a id="sym-1713599"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1429 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::const_iterator1::index2() const
```

AST · строки 1429–1431

```
1430 Возвращает it1_.index2 ()
```

<a id="sym-1713600"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1435 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::triangular_adaptor::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1435–1439

```
1436 Вызывает container_const_reference<self_type>::assign (&it ())
1437 Записывает в it1_ значение it.it1_
1438 Возвращает *this
```

<a id="sym-1713601"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1443 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1443–1446

```
1444 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1445 Возвращает it1_ == it.it1_
```

<a id="sym-1713602"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1448 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1448–1451

```
1449 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1450 Возвращает it1_ < it.it1_
```

<a id="sym-1713603"></a>

## boost::numeric::ublas::triangular_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1459 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_adaptor::begin1() const
```

AST · строки 1459–1461

```
1460 Возвращает find1 (0, 0, 0)
```

<a id="sym-1713604"></a>

## boost::numeric::ublas::triangular_adaptor::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1463 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_adaptor::cbegin1() const
```

AST · строки 1463–1465

```
1464 Возвращает begin1 ()
```

<a id="sym-1713605"></a>

## boost::numeric::ublas::triangular_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1467 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_adaptor::end1() const
```

AST · строки 1467–1469

```
1468 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1713606"></a>

## boost::numeric::ublas::triangular_adaptor::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1471 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::triangular_adaptor::cend1() const
```

AST · строки 1471–1473

```
1472 Возвращает end1 ()
```

<a id="sym-1713607"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1492 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::iterator1::iterator1()
```

AST · строки 1492–1493

```
1492 Инициализирует — : container_reference<self_type> (), it1_ ()
1493 Пустое тело функции.
```

<a id="sym-1713608"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1495 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::iterator1::iterator1(self_type & m,const subiterator1_type & it1)
```

AST · строки 1495–1496

```
1495 Инициализирует — : container_reference<self_type> (m), it1_ (it1)
1496 Пустое тело функции.
```

<a id="sym-1713609"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1500 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_adaptor::iterator1::operator ++()
```

Границы Ctags · строки 1500–1503

```
1501 Операция — ++ it1_
1502 Возвращает *this
```

<a id="sym-1713610"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1505 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_adaptor::iterator1::operator --()
```

Границы Ctags · строки 1505–1508

```
1506 Операция — -- it1_
1507 Возвращает *this
```

<a id="sym-1713611"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1510 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_adaptor::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1510–1513

```
1511 Обновляет it1_ операцией += с n
1512 Возвращает *this
```

<a id="sym-1713612"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1515 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_adaptor::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1515–1518

```
1516 Обновляет it1_ операцией -= с n
1517 Возвращает *this
```

<a id="sym-1713613"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1520 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_adaptor::iterator1::operator -(const iterator1 & it) const
```

AST · строки 1520–1523

```
1521 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1522 Возвращает it1_ - it.it1_
```

<a id="sym-1713614"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1527 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::iterator1::operator *() const
```

AST · строки 1527–1536

```
1528 Объявляет — size_type i = index1 ();
1529 Объявляет — size_type j = index2 ();
1530 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1531 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1532 Если (triangular_type::other (i, j))
1533   Возвращает *it1_
1534 Иначе
1535   Возвращает (*this) () (i, j)
```

<a id="sym-1713615"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1538 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::iterator1::operator [] (difference_type n) const
```

AST · строки 1538–1540

```
1539 Возвращает *(*this + n)
```

<a id="sym-1713616"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1547 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::triangular_adaptor::iterator1::begin() const
```

AST · строки 1547–1549

```
1548 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1713617"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1554 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::triangular_adaptor::iterator1::end() const
```

AST · строки 1554–1556

```
1555 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1713618"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1561 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::triangular_adaptor::iterator1::rbegin() const
```

AST · строки 1561–1563

```
1562 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1713619"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1568 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::triangular_adaptor::iterator1::rend() const
```

AST · строки 1568–1570

```
1569 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1713620"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1575 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::iterator1::index1() const
```

AST · строки 1575–1577

```
1576 Возвращает it1_.index1 ()
```

<a id="sym-1713621"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1579 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::iterator1::index2() const
```

AST · строки 1579–1581

```
1580 Возвращает it1_.index2 ()
```

<a id="sym-1713622"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1585 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::triangular_adaptor::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 1585–1589

```
1586 Вызывает container_reference<self_type>::assign (&it ())
1587 Записывает в it1_ значение it.it1_
1588 Возвращает *this
```

<a id="sym-1713623"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1593 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 1593–1596

```
1594 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1595 Возвращает it1_ == it.it1_
```

<a id="sym-1713624"></a>

## boost::numeric::ublas::triangular_adaptor::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1598 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::iterator1::operator <(const iterator1 & it) const
```

AST · строки 1598–1601

```
1599 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1600 Возвращает it1_ < it.it1_
```

<a id="sym-1713625"></a>

## boost::numeric::ublas::triangular_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1611 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_adaptor::begin1()
```

AST · строки 1611–1613

```
1612 Возвращает find1 (0, 0, 0)
```

<a id="sym-1713626"></a>

## boost::numeric::ublas::triangular_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1615 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::triangular_adaptor::end1()
```

AST · строки 1615–1617

```
1616 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1713627"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1636 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2()
```

AST · строки 1636–1637

```
1636 Инициализирует — : container_const_reference<self_type> (), it2_ ()
1637 Пустое тело функции.
```

<a id="sym-1713628"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1639 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2(const self_type & m,const const_subiterator2_type & it2)
```

AST · строки 1639–1640

```
1639 Инициализирует — : container_const_reference<self_type> (m), it2_ (it2)
1640 Пустое тело функции.
```

<a id="sym-1713629"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1642 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 1642–1643

```
1642 Инициализирует — : container_const_reference<self_type> (it ()), it2_ (it.it2_)
1643 Пустое тело функции.
```

<a id="sym-1713630"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1647 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_adaptor::const_iterator2::operator ++()
```

Границы Ctags · строки 1647–1650

```
1648 Операция — ++ it2_
1649 Возвращает *this
```

<a id="sym-1713631"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1652 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_adaptor::const_iterator2::operator --()
```

Границы Ctags · строки 1652–1655

```
1653 Операция — -- it2_
1654 Возвращает *this
```

<a id="sym-1713632"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1657 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_adaptor::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1657–1660

```
1658 Обновляет it2_ операцией += с n
1659 Возвращает *this
```

<a id="sym-1713633"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1662 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_adaptor::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1662–1665

```
1663 Обновляет it2_ операцией -= с n
1664 Возвращает *this
```

<a id="sym-1713634"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1667 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_adaptor::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1667–1670

```
1668 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1669 Возвращает it2_ - it.it2_
```

<a id="sym-1713635"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1674 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_adaptor::const_iterator2::operator *() const
```

AST · строки 1674–1683

```
1675 Объявляет — size_type i = index1 ();
1676 Объявляет — size_type j = index2 ();
1677 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1678 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1679 Если (triangular_type::other (i, j))
1680   Возвращает *it2_
1681 Иначе
1682   Возвращает (*this) () (i, j)
```

<a id="sym-1713636"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1685 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::triangular_adaptor::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1685–1687

```
1686 Возвращает *(*this + n)
```

<a id="sym-1713637"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1694 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::begin() const
```

AST · строки 1694–1696

```
1695 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1713638"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1701 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::cbegin() const
```

AST · строки 1701–1703

```
1702 Возвращает begin ()
```

<a id="sym-1713639"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1708 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::end() const
```

AST · строки 1708–1710

```
1709 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1713640"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1715 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::cend() const
```

AST · строки 1715–1717

```
1716 Возвращает end ()
```

<a id="sym-1713641"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1722 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::rbegin() const
```

AST · строки 1722–1724

```
1723 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1713642"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1729 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::crbegin() const
```

AST · строки 1729–1731

```
1730 Возвращает rbegin ()
```

<a id="sym-1713643"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1736 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::rend() const
```

AST · строки 1736–1738

```
1737 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1713644"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1743 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::const_iterator2::crend() const
```

AST · строки 1743–1745

```
1744 Возвращает rend ()
```

<a id="sym-1713645"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1750 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::const_iterator2::index1() const
```

AST · строки 1750–1752

```
1751 Возвращает it2_.index1 ()
```

<a id="sym-1713646"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1754 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::const_iterator2::index2() const
```

AST · строки 1754–1756

```
1755 Возвращает it2_.index2 ()
```

<a id="sym-1713647"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1760 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::triangular_adaptor::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 1760–1764

```
1761 Вызывает container_const_reference<self_type>::assign (&it ())
1762 Записывает в it2_ значение it.it2_
1763 Возвращает *this
```

<a id="sym-1713648"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1768 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 1768–1771

```
1769 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1770 Возвращает it2_ == it.it2_
```

<a id="sym-1713649"></a>

## boost::numeric::ublas::triangular_adaptor::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1773 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 1773–1776

```
1774 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1775 Возвращает it2_ < it.it2_
```

<a id="sym-1713650"></a>

## boost::numeric::ublas::triangular_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1784 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_adaptor::begin2() const
```

AST · строки 1784–1786

```
1785 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713651"></a>

## boost::numeric::ublas::triangular_adaptor::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1788 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_adaptor::cbegin2() const
```

AST · строки 1788–1790

```
1789 Возвращает begin2 ()
```

<a id="sym-1713652"></a>

## boost::numeric::ublas::triangular_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1792 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_adaptor::end2() const
```

AST · строки 1792–1794

```
1793 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1713653"></a>

## boost::numeric::ublas::triangular_adaptor::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1796 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::triangular_adaptor::cend2() const
```

AST · строки 1796–1798

```
1797 Возвращает end2 ()
```

<a id="sym-1713654"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1817 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::iterator2::iterator2()
```

AST · строки 1817–1818

```
1817 Инициализирует — : container_reference<self_type> (), it2_ ()
1818 Пустое тело функции.
```

<a id="sym-1713655"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1820 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::triangular_adaptor::iterator2::iterator2(self_type & m,const subiterator2_type & it2)
```

AST · строки 1820–1821

```
1820 Инициализирует — : container_reference<self_type> (m), it2_ (it2)
1821 Пустое тело функции.
```

<a id="sym-1713656"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1825 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_adaptor::iterator2::operator ++()
```

Границы Ctags · строки 1825–1828

```
1826 Операция — ++ it2_
1827 Возвращает *this
```

<a id="sym-1713657"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1830 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_adaptor::iterator2::operator --()
```

Границы Ctags · строки 1830–1833

```
1831 Операция — -- it2_
1832 Возвращает *this
```

<a id="sym-1713658"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1835 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_adaptor::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1835–1838

```
1836 Обновляет it2_ операцией += с n
1837 Возвращает *this
```

<a id="sym-1713659"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1840 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_adaptor::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1840–1843

```
1841 Обновляет it2_ операцией -= с n
1842 Возвращает *this
```

<a id="sym-1713660"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1845 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::triangular_adaptor::iterator2::operator -(const iterator2 & it) const
```

AST · строки 1845–1848

```
1846 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1847 Возвращает it2_ - it.it2_
```

<a id="sym-1713661"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1852 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::iterator2::operator *() const
```

AST · строки 1852–1861

```
1853 Объявляет — size_type i = index1 ();
1854 Объявляет — size_type j = index2 ();
1855 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1856 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1857 Если (triangular_type::other (i, j))
1858   Возвращает *it2_
1859 Иначе
1860   Возвращает (*this) () (i, j)
```

<a id="sym-1713662"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1863 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::triangular_adaptor::iterator2::operator [] (difference_type n) const
```

AST · строки 1863–1865

```
1864 Возвращает *(*this + n)
```

<a id="sym-1713663"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1872 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::triangular_adaptor::iterator2::begin() const
```

AST · строки 1872–1874

```
1873 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1713664"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1879 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::triangular_adaptor::iterator2::end() const
```

AST · строки 1879–1881

```
1880 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1713665"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1886 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::triangular_adaptor::iterator2::rbegin() const
```

AST · строки 1886–1888

```
1887 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1713666"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1893 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::triangular_adaptor::iterator2::rend() const
```

AST · строки 1893–1895

```
1894 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1713667"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1900 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::iterator2::index1() const
```

AST · строки 1900–1902

```
1901 Возвращает it2_.index1 ()
```

<a id="sym-1713668"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1904 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::triangular_adaptor::iterator2::index2() const
```

AST · строки 1904–1906

```
1905 Возвращает it2_.index2 ()
```

<a id="sym-1713669"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1910 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::triangular_adaptor::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1910–1914

```
1911 Вызывает container_reference<self_type>::assign (&it ())
1912 Записывает в it2_ значение it.it2_
1913 Возвращает *this
```

<a id="sym-1713670"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1918 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1918–1921

```
1919 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1920 Возвращает it2_ == it.it2_
```

<a id="sym-1713671"></a>

## boost::numeric::ublas::triangular_adaptor::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1923 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::triangular_adaptor::iterator2::operator <(const iterator2 & it) const
```

AST · строки 1923–1926

```
1924 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1925 Возвращает it2_ < it.it2_
```

<a id="sym-1713672"></a>

## boost::numeric::ublas::triangular_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1936 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_adaptor::begin2()
```

AST · строки 1936–1938

```
1937 Возвращает find2 (0, 0, 0)
```

<a id="sym-1713673"></a>

## boost::numeric::ublas::triangular_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1940 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::triangular_adaptor::end2()
```

AST · строки 1940–1942

```
1941 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1713674"></a>

## boost::numeric::ublas::triangular_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1947 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::rbegin1() const
```

AST · строки 1947–1949

```
1948 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1713675"></a>

## boost::numeric::ublas::triangular_adaptor::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1951 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::crbegin1() const
```

AST · строки 1951–1953

```
1952 Возвращает rbegin1 ()
```

<a id="sym-1713676"></a>

## boost::numeric::ublas::triangular_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1955 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::rend1() const
```

AST · строки 1955–1957

```
1956 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1713677"></a>

## boost::numeric::ublas::triangular_adaptor::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1959 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::triangular_adaptor::crend1() const
```

AST · строки 1959–1961

```
1960 Возвращает rend1 ()
```

<a id="sym-1713678"></a>

## boost::numeric::ublas::triangular_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1964 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::triangular_adaptor::rbegin1()
```

AST · строки 1964–1966

```
1965 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1713679"></a>

## boost::numeric::ublas::triangular_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1968 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::triangular_adaptor::rend1()
```

AST · строки 1968–1970

```
1969 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1713680"></a>

## boost::numeric::ublas::triangular_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1973 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::rbegin2() const
```

AST · строки 1973–1975

```
1974 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1713681"></a>

## boost::numeric::ublas::triangular_adaptor::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1977 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::crbegin2() const
```

AST · строки 1977–1979

```
1978 Возвращает rbegin2 ()
```

<a id="sym-1713682"></a>

## boost::numeric::ublas::triangular_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1981 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::rend2() const
```

AST · строки 1981–1983

```
1982 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1713683"></a>

## boost::numeric::ublas::triangular_adaptor::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1985 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::triangular_adaptor::crend2() const
```

AST · строки 1985–1987

```
1986 Возвращает rend2 ()
```

<a id="sym-1713684"></a>

## boost::numeric::ublas::triangular_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1990 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::triangular_adaptor::rbegin2()
```

AST · строки 1990–1992

```
1991 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1713685"></a>

## boost::numeric::ublas::triangular_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 1994 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::triangular_adaptor::rend2()
```

AST · строки 1994–1996

```
1995 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1713686"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2037 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,column_major_tag,dense_proxy_tag)
```

AST · строки 2037–2058

```
2039 Операция — typedef typename E2::size_type size_type;
2040 Операция — typedef typename E2::value_type value_type;
2042 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2043 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2044 Объявляет — size_type size = e2 ().size ();
2045 Цикл — for (size_type n = 0; n < size; ++ n)
2046   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2047     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2048     Ветка препроцессора — #else
2049       Если (e1 () (n, n) == value_type/*zero*/())
2050         Вызывает singular ().raise ()
2052   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2053   Если (t != value_type/*zero*/())
2054     Цикл — for (size_type m = n + 1; m < size; ++ m)
2055       Обновляет e2 () (m) операцией -= с e1 () (m, n) * t
```

<a id="sym-1713687"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2062 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,column_major_tag,packed_proxy_tag)
```

AST · строки 2062–2087

```
2064 Операция — typedef typename E2::size_type size_type;
2065 Операция — typedef typename E2::difference_type difference_type;
2066 Операция — typedef typename E2::value_type value_type;
2068 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2069 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2070 Объявляет — size_type size = e2 ().size ();
2071 Цикл — for (size_type n = 0; n < size; ++ n)
2072   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2073     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2074     Ветка препроцессора — #else
2075       Если (e1 () (n, n) == value_type/*zero*/())
2076         Вызывает singular ().raise ()
2078   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2079   Если (t != value_type/*zero*/())
2080     Объявляет — typename E1::const_iterator1 it1e1 (e1 ().find1 (1, n + 1, n));
2081     Объявляет — typename E1::const_iterator1 it1e1_end (e1 ().find1 (1, e1 ().size1 (), n));
2082     Объявляет — difference_type m (it1e1_end - it1e1);
2083     Цикл с условием — while (-- m >= 0)
2084       Операция — e2 () (it1e1.index1 ()) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713688"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2091 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,column_major_tag,unknown_storage_tag)
```

AST · строки 2091–2114

```
2093 Операция — typedef typename E2::size_type size_type;
2094 Операция — typedef typename E2::value_type value_type;
2096 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2097 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2098 Объявляет — size_type size = e2 ().size ();
2099 Цикл — for (size_type n = 0; n < size; ++ n)
2100   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2101     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2102     Ветка препроцессора — #else
2103       Если (e1 () (n, n) == value_type/*zero*/())
2104         Вызывает singular ().raise ()
2106   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2107   Если (t != value_type/*zero*/())
2108     Объявляет — typename E1::const_iterator1 it1e1 (e1 ().find1 (1, n + 1, n));
2109     Объявляет — typename E1::const_iterator1 it1e1_end (e1 ().find1 (1, e1 ().size1 (), n));
2110     Цикл с условием — while (it1e1 != it1e1_end)
2111       Операция — e2 () (it1e1.index1 ()) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713689"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2119 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,row_major_tag,dense_proxy_tag)
```

AST · строки 2119–2140

```
2121 Операция — typedef typename E2::size_type size_type;
2122 Операция — typedef typename E2::value_type value_type;
2124 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2125 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2126 Объявляет — size_type size = e2 ().size ();
2127 Цикл — for (size_type n = 0; n < size; ++ n)
2128   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2129     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2130     Ветка препроцессора — #else
2131       Если (e1 () (n, n) == value_type/*zero*/())
2132         Вызывает singular ().raise ()
2134   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2135   Если (t != value_type/*zero*/())
2136     Цикл — for (size_type m = n + 1; m < size; ++ m)
2137       Обновляет e2 () (m) операцией -= с e1 () (m, n) * t
```

<a id="sym-1713690"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2144 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,row_major_tag,packed_proxy_tag)
```

AST · строки 2144–2168

```
2146 Операция — typedef typename E2::size_type size_type;
2147 Операция — typedef typename E2::value_type value_type;
2149 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2150 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2151 Объявляет — size_type size = e2 ().size ();
2152 Цикл — for (size_type n = 0; n < size; ++ n)
2153   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2154     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2155     Ветка препроцессора — #else
2156       Если (e1 () (n, n) == value_type/*zero*/())
2157         Вызывает singular ().raise ()
2159   Объявляет — value_type t = e2 () (n);
2160   Объявляет — typename E1::const_iterator2 it2e1 (e1 ().find2 (1, n, 0));
2161   Объявляет — typename E1::const_iterator2 it2e1_end (e1 ().find2 (1, n, n));
2162   Цикл с условием — while (it2e1 != it2e1_end)
2163     Обновляет t операцией -= с *it2e1 * e2 () (it2e1.index2())
2164     Операция — ++ it2e1
2166   Записывает в e2() (n) значение t / e1 () (n, n)
```

<a id="sym-1713691"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2172 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,row_major_tag,unknown_storage_tag)
```

AST · строки 2172–2196

```
2174 Операция — typedef typename E2::size_type size_type;
2175 Операция — typedef typename E2::value_type value_type;
2177 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2178 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2179 Объявляет — size_type size = e2 ().size ();
2180 Цикл — for (size_type n = 0; n < size; ++ n)
2181   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2182     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2183     Ветка препроцессора — #else
2184       Если (e1 () (n, n) == value_type/*zero*/())
2185         Вызывает singular ().raise ()
2187   Объявляет — value_type t = e2 () (n);
2188   Объявляет — typename E1::const_iterator2 it2e1 (e1 ().find2 (1, n, 0));
2189   Объявляет — typename E1::const_iterator2 it2e1_end (e1 ().find2 (1, n, n));
2190   Цикл с условием — while (it2e1 != it2e1_end)
2191     Обновляет t операцией -= с *it2e1 * e2 () (it2e1.index2())
2192     Операция — ++ it2e1
2194   Записывает в e2() (n) значение t / e1 () (n, n)
```

<a id="sym-1713692"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2201 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,column_major_tag)
```

AST · строки 2201–2206

```
2203 Операция — typedef typename E1::storage_category storage_category;
2204 Вызывает inplace_solve (e1, e2, lower_tag (), column_major_tag (), storage_category ())
```

<a id="sym-1713693"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2209 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag,row_major_tag)
```

AST · строки 2209–2214

```
2211 Операция — typedef typename E1::storage_category storage_category;
2212 Вызывает inplace_solve (e1, e2, lower_tag (), row_major_tag (), storage_category ())
```

<a id="sym-1713694"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2218 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,lower_tag)
```

AST · строки 2218–2223

```
2220 Операция — typedef typename E1::orientation_category orientation_category;
2221 Вызывает inplace_solve (e1, e2, lower_tag (), orientation_category ())
```

<a id="sym-1713695"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2226 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,unit_lower_tag)
```

AST · строки 2226–2231

```
2228 Операция — typedef typename E1::orientation_category orientation_category;
2229 Вызывает inplace_solve (triangular_adaptor<const E1, unit_lower> (e1 ()), e2, unit_lower_tag (), orientation_category ())
```

<a id="sym-1713696"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2236 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,column_major_tag,dense_proxy_tag)
```

AST · строки 2236–2258

```
2238 Операция — typedef typename E2::size_type size_type;
2239 Операция — typedef typename E2::difference_type difference_type;
2240 Операция — typedef typename E2::value_type value_type;
2242 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2243 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2244 Объявляет — size_type size = e2 ().size ();
2245 Цикл — for (difference_type n = size - 1; n >= 0; -- n)
2246   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2247     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2248     Ветка препроцессора — #else
2249       Если (e1 () (n, n) == value_type/*zero*/())
2250         Вызывает singular ().raise ()
2252   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2253   Если (t != value_type/*zero*/())
2254     Цикл — for (difference_type m = n - 1; m >= 0; -- m)
2255       Обновляет e2 () (m) операцией -= с e1 () (m, n) * t
```

<a id="sym-1713697"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2262 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,column_major_tag,packed_proxy_tag)
```

AST · строки 2262–2287

```
2264 Операция — typedef typename E2::size_type size_type;
2265 Операция — typedef typename E2::difference_type difference_type;
2266 Операция — typedef typename E2::value_type value_type;
2268 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2269 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2270 Объявляет — size_type size = e2 ().size ();
2271 Цикл — for (difference_type n = size - 1; n >= 0; -- n)
2272   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2273     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2274     Ветка препроцессора — #else
2275       Если (e1 () (n, n) == value_type/*zero*/())
2276         Вызывает singular ().raise ()
2278   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2279   Если (t != value_type/*zero*/())
2280     Объявляет — typename E1::const_reverse_iterator1 it1e1 (e1 ().find1 (1, n, n));
2281     Объявляет — typename E1::const_reverse_iterator1 it1e1_rend (e1 ().find1 (1, 0, n));
2282     Цикл с условием — while (it1e1 != it1e1_rend)
2283       Операция — e2 () (it1e1.index1 ()) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713698"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2291 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,column_major_tag,unknown_storage_tag)
```

AST · строки 2291–2316

```
2293 Операция — typedef typename E2::size_type size_type;
2294 Операция — typedef typename E2::difference_type difference_type;
2295 Операция — typedef typename E2::value_type value_type;
2297 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2298 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2299 Объявляет — size_type size = e2 ().size ();
2300 Цикл — for (difference_type n = size - 1; n >= 0; -- n)
2301   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2302     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2303     Ветка препроцессора — #else
2304       Если (e1 () (n, n) == value_type/*zero*/())
2305         Вызывает singular ().raise ()
2307   Объявляет — value_type t = e2 () (n) /= e1 () (n, n);
2308   Если (t != value_type/*zero*/())
2309     Объявляет — typename E1::const_reverse_iterator1 it1e1 (e1 ().find1 (1, n, n));
2310     Объявляет — typename E1::const_reverse_iterator1 it1e1_rend (e1 ().find1 (1, 0, n));
2311     Цикл с условием — while (it1e1 != it1e1_rend)
2312       Операция — e2 () (it1e1.index1 ()) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713699"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2321 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,row_major_tag,dense_proxy_tag)
```

AST · строки 2321–2343

```
2323 Операция — typedef typename E2::size_type size_type;
2324 Операция — typedef typename E2::difference_type difference_type;
2325 Операция — typedef typename E2::value_type value_type;
2327 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2328 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2329 Объявляет — size_type size = e1 ().size1 ();
2330 Цикл — for (difference_type n = size-1; n >=0; -- n)
2331   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2332     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2333     Ветка препроцессора — #else
2334       Если (e1 () (n, n) == value_type/*zero*/())
2335         Вызывает singular ().raise ()
2337   Объявляет — value_type t = e2 () (n);
2338   Цикл — for (difference_type m = n + 1; m < static_cast<difference_type>(e1 ().size2()); ++ m)
2339     Обновляет t операцией -= с e1 () (n, m) * e2 () (m)
2341   Записывает в e2() (n) значение t / e1 () (n, n)
```

<a id="sym-1713700"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2347 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,row_major_tag,packed_proxy_tag)
```

AST · строки 2347–2373

```
2349 Операция — typedef typename E2::size_type size_type;
2350 Операция — typedef typename E2::difference_type difference_type;
2351 Операция — typedef typename E2::value_type value_type;
2353 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2354 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2355 Объявляет — size_type size = e1 ().size1 ();
2356 Цикл — for (difference_type n = size-1; n >=0; -- n)
2357   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2358     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2359     Ветка препроцессора — #else
2360       Если (e1 () (n, n) == value_type/*zero*/())
2361         Вызывает singular ().raise ()
2363   Объявляет — value_type t = e2 () (n);
2364   Объявляет — typename E1::const_iterator2 it2e1 (e1 ().find2 (1, n, n+1));
2365   Объявляет — typename E1::const_iterator2 it2e1_end (e1 ().find2 (1, n, e1 ().size2 ()));
2366   Цикл с условием — while (it2e1 != it2e1_end)
2367     Обновляет t операцией -= с *it2e1 * e2 () (it2e1.index2())
2368     Операция — ++ it2e1
2370   Записывает в e2() (n) значение t / e1 () (n, n)
```

<a id="sym-1713701"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2377 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,row_major_tag,unknown_storage_tag)
```

AST · строки 2377–2403

```
2379 Операция — typedef typename E2::size_type size_type;
2380 Операция — typedef typename E2::difference_type difference_type;
2381 Операция — typedef typename E2::value_type value_type;
2383 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2384 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size (), bad_size ())
2385 Объявляет — size_type size = e1 ().size1 ();
2386 Цикл — for (difference_type n = size-1; n >=0; -- n)
2387   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2388     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2389     Ветка препроцессора — #else
2390       Если (e1 () (n, n) == value_type/*zero*/())
2391         Вызывает singular ().raise ()
2393   Объявляет — value_type t = e2 () (n);
2394   Объявляет — typename E1::const_iterator2 it2e1 (e1 ().find2 (1, n, n+1));
2395   Объявляет — typename E1::const_iterator2 it2e1_end (e1 ().find2 (1, n, e1 ().size2 ()));
2396   Цикл с условием — while (it2e1 != it2e1_end)
2397     Обновляет t операцией -= с *it2e1 * e2 () (it2e1.index2())
2398     Операция — ++ it2e1
2400   Записывает в e2() (n) значение t / e1 () (n, n)
```

<a id="sym-1713702"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2408 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,column_major_tag)
```

AST · строки 2408–2413

```
2410 Операция — typedef typename E1::storage_category storage_category;
2411 Вызывает inplace_solve (e1, e2, upper_tag (), column_major_tag (), storage_category ())
```

<a id="sym-1713703"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2416 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag,row_major_tag)
```

AST · строки 2416–2421

```
2418 Операция — typedef typename E1::storage_category storage_category;
2419 Вызывает inplace_solve (e1, e2, upper_tag (), row_major_tag (), storage_category ())
```

<a id="sym-1713704"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2425 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,upper_tag)
```

AST · строки 2425–2430

```
2427 Операция — typedef typename E1::orientation_category orientation_category;
2428 Вызывает inplace_solve (e1, e2, upper_tag (), orientation_category ())
```

<a id="sym-1713705"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2433 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,vector_expression<E2> & e2,unit_upper_tag)
```

AST · строки 2433–2438

```
2435 Операция — typedef typename E1::orientation_category orientation_category;
2436 Вызывает inplace_solve (triangular_adaptor<const E1, unit_upper> (e1 ()), e2, unit_upper_tag (), orientation_category ())
```

<a id="sym-1713706"></a>

## boost::numeric::ublas::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2443 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_solve_traits<E1,E2>::result_type boost::numeric::ublas::solve(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,C)
```

AST · строки 2443–2449

```
2446 Объявляет — typename matrix_vector_solve_traits<E1, E2>::result_type r (e2);
2447 Вызывает inplace_solve (e1, r, C ())
2448 Возвращает r
```

<a id="sym-1713707"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2455 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,lower_tag,row_major_tag)
```

AST · строки 2455–2460

```
2457 Операция — typedef typename E2::storage_category storage_category;
2458 Вызывает inplace_solve (trans(e2), e1, upper_tag (), column_major_tag (), storage_category ())
```

<a id="sym-1713708"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2463 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,lower_tag,column_major_tag)
```

AST · строки 2463–2468

```
2465 Операция — typedef typename E2::storage_category storage_category;
2466 Вызывает inplace_solve (trans (e2), e1, upper_tag (), row_major_tag (), storage_category ())
```

<a id="sym-1713709"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2472 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,lower_tag)
```

AST · строки 2472–2477

```
2474 Операция — typedef typename E2::orientation_category orientation_category;
2475 Вызывает inplace_solve (e1, e2, lower_tag (), orientation_category ())
```

<a id="sym-1713710"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2480 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,unit_lower_tag)
```

AST · строки 2480–2485

```
2482 Операция — typedef typename E2::orientation_category orientation_category;
2483 Вызывает inplace_solve (e1, triangular_adaptor<const E2, unit_lower> (e2 ()), unit_lower_tag (), orientation_category ())
```

<a id="sym-1713711"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2491 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,upper_tag,row_major_tag)
```

AST · строки 2491–2496

```
2493 Операция — typedef typename E2::storage_category storage_category;
2494 Вызывает inplace_solve (trans(e2), e1, lower_tag (), column_major_tag (), storage_category ())
```

<a id="sym-1713712"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2499 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,upper_tag,column_major_tag)
```

AST · строки 2499–2504

```
2501 Операция — typedef typename E2::storage_category storage_category;
2502 Вызывает inplace_solve (trans (e2), e1, lower_tag (), row_major_tag (), storage_category ())
```

<a id="sym-1713713"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2508 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,upper_tag)
```

AST · строки 2508–2513

```
2510 Операция — typedef typename E2::orientation_category orientation_category;
2511 Вызывает inplace_solve (e1, e2, upper_tag (), orientation_category ())
```

<a id="sym-1713714"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2516 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(vector_expression<E1> & e1,const matrix_expression<E2> & e2,unit_upper_tag)
```

AST · строки 2516–2521

```
2518 Операция — typedef typename E2::orientation_category orientation_category;
2519 Вызывает inplace_solve (e1, triangular_adaptor<const E2, unit_upper> (e2 ()), unit_upper_tag (), orientation_category ())
```

<a id="sym-1713715"></a>

## boost::numeric::ublas::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2526 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_solve_traits<E1,E2>::result_type boost::numeric::ublas::solve(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,C)
```

AST · строки 2526–2532

```
2529 Объявляет — typename matrix_vector_solve_traits<E1, E2>::result_type r (e1);
2530 Вызывает inplace_solve (r, e2, C ())
2531 Возвращает r
```

<a id="sym-1713716"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2547 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,lower_tag,dense_proxy_tag)
```

AST · строки 2547–2571

```
2549 Операция — typedef typename E2::size_type size_type;
2550 Операция — typedef typename E2::value_type value_type;
2552 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2553 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2554 Объявляет — size_type size1 = e2 ().size1 ();
2555 Объявляет — size_type size2 = e2 ().size2 ();
2556 Цикл — for (size_type n = 0; n < size1; ++ n)
2557   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2558     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2559     Ветка препроцессора — #else
2560       Если (e1 () (n, n) == value_type/*zero*/())
2561         Вызывает singular ().raise ()
2563   Цикл — for (size_type l = 0; l < size2; ++ l)
2564     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2565     Если (t != value_type/*zero*/())
2566       Цикл — for (size_type m = n + 1; m < size1; ++ m)
2567         Обновляет e2 () (m, l) операцией -= с e1 () (m, n) * t
```

<a id="sym-1713717"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2575 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,lower_tag,packed_proxy_tag)
```

AST · строки 2575–2603

```
2577 Операция — typedef typename E2::size_type size_type;
2578 Операция — typedef typename E2::difference_type difference_type;
2579 Операция — typedef typename E2::value_type value_type;
2581 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2582 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2583 Объявляет — size_type size1 = e2 ().size1 ();
2584 Объявляет — size_type size2 = e2 ().size2 ();
2585 Цикл — for (size_type n = 0; n < size1; ++ n)
2586   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2587     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2588     Ветка препроцессора — #else
2589       Если (e1 () (n, n) == value_type/*zero*/())
2590         Вызывает singular ().raise ()
2592   Цикл — for (size_type l = 0; l < size2; ++ l)
2593     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2594     Если (t != value_type/*zero*/())
2595       Объявляет — typename E1::const_iterator1 it1e1 (e1 ().find1 (1, n + 1, n));
2596       Объявляет — typename E1::const_iterator1 it1e1_end (e1 ().find1 (1, e1 ().size1 (), n));
2597       Объявляет — difference_type m (it1e1_end - it1e1);
2598       Цикл с условием — while (-- m >= 0)
2599         Операция — e2 () (it1e1.index1 (), l) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713718"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2607 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,lower_tag,unknown_storage_tag)
```

AST · строки 2607–2633

```
2609 Операция — typedef typename E2::size_type size_type;
2610 Операция — typedef typename E2::value_type value_type;
2612 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2613 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2614 Объявляет — size_type size1 = e2 ().size1 ();
2615 Объявляет — size_type size2 = e2 ().size2 ();
2616 Цикл — for (size_type n = 0; n < size1; ++ n)
2617   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2618     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2619     Ветка препроцессора — #else
2620       Если (e1 () (n, n) == value_type/*zero*/())
2621         Вызывает singular ().raise ()
2623   Цикл — for (size_type l = 0; l < size2; ++ l)
2624     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2625     Если (t != value_type/*zero*/())
2626       Объявляет — typename E1::const_iterator1 it1e1 (e1 ().find1 (1, n + 1, n));
2627       Объявляет — typename E1::const_iterator1 it1e1_end (e1 ().find1 (1, e1 ().size1 (), n));
2628       Цикл с условием — while (it1e1 != it1e1_end)
2629         Операция — e2 () (it1e1.index1 (), l) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713719"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2637 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,lower_tag)
```

AST · строки 2637–2642

```
2639 Операция — typedef typename E1::storage_category dispatch_category;
2640 Вызывает inplace_solve (e1, e2, lower_tag (), dispatch_category ())
```

<a id="sym-1713720"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2645 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,unit_lower_tag)
```

AST · строки 2645–2650

```
2647 Операция — typedef typename E1::storage_category dispatch_category;
2648 Вызывает inplace_solve (triangular_adaptor<const E1, unit_lower> (e1 ()), e2, unit_lower_tag (), dispatch_category ())
```

<a id="sym-1713721"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2655 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,upper_tag,dense_proxy_tag)
```

AST · строки 2655–2680

```
2657 Операция — typedef typename E2::size_type size_type;
2658 Операция — typedef typename E2::difference_type difference_type;
2659 Операция — typedef typename E2::value_type value_type;
2661 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2662 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2663 Объявляет — size_type size1 = e2 ().size1 ();
2664 Объявляет — size_type size2 = e2 ().size2 ();
2665 Цикл — for (difference_type n = size1 - 1; n >= 0; -- n)
2666   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2667     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2668     Ветка препроцессора — #else
2669       Если (e1 () (n, n) == value_type/*zero*/())
2670         Вызывает singular ().raise ()
2672   Цикл — for (difference_type l = size2 - 1; l >= 0; -- l)
2673     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2674     Если (t != value_type/*zero*/())
2675       Цикл — for (difference_type m = n - 1; m >= 0; -- m)
2676         Обновляет e2 () (m, l) операцией -= с e1 () (m, n) * t
```

<a id="sym-1713722"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2684 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,upper_tag,packed_proxy_tag)
```

AST · строки 2684–2712

```
2686 Операция — typedef typename E2::size_type size_type;
2687 Операция — typedef typename E2::difference_type difference_type;
2688 Операция — typedef typename E2::value_type value_type;
2690 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2691 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2692 Объявляет — size_type size1 = e2 ().size1 ();
2693 Объявляет — size_type size2 = e2 ().size2 ();
2694 Цикл — for (difference_type n = size1 - 1; n >= 0; -- n)
2695   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2696     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2697     Ветка препроцессора — #else
2698       Если (e1 () (n, n) == value_type/*zero*/())
2699         Вызывает singular ().raise ()
2701   Цикл — for (difference_type l = size2 - 1; l >= 0; -- l)
2702     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2703     Если (t != value_type/*zero*/())
2704       Объявляет — typename E1::const_reverse_iterator1 it1e1 (e1 ().find1 (1, n, n));
2705       Объявляет — typename E1::const_reverse_iterator1 it1e1_rend (e1 ().find1 (1, 0, n));
2706       Объявляет — difference_type m (it1e1_rend - it1e1);
2707       Цикл с условием — while (-- m >= 0)
2708         Операция — e2 () (it1e1.index1 (), l) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713723"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2716 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,upper_tag,unknown_storage_tag)
```

AST · строки 2716–2743

```
2718 Операция — typedef typename E2::size_type size_type;
2719 Операция — typedef typename E2::difference_type difference_type;
2720 Операция — typedef typename E2::value_type value_type;
2722 Вызывает BOOST_UBLAS_CHECK (e1 ().size1 () == e1 ().size2 (), bad_size ())
2723 Вызывает BOOST_UBLAS_CHECK (e1 ().size2 () == e2 ().size1 (), bad_size ())
2724 Объявляет — size_type size1 = e2 ().size1 ();
2725 Объявляет — size_type size2 = e2 ().size2 ();
2726 Цикл — for (difference_type n = size1 - 1; n >= 0; -- n)
2727   Ветка препроцессора — #ifndef BOOST_UBLAS_SINGULAR_CHECK
2728     Вызывает BOOST_UBLAS_CHECK (e1 () (n, n) != value_type/*zero*/(), singular ())
2729     Ветка препроцессора — #else
2730       Если (e1 () (n, n) == value_type/*zero*/())
2731         Вызывает singular ().raise ()
2733   Цикл — for (difference_type l = size2 - 1; l >= 0; -- l)
2734     Объявляет — value_type t = e2 () (n, l) /= e1 () (n, n);
2735     Если (t != value_type/*zero*/())
2736       Объявляет — typename E1::const_reverse_iterator1 it1e1 (e1 ().find1 (1, n, n));
2737       Объявляет — typename E1::const_reverse_iterator1 it1e1_rend (e1 ().find1 (1, 0, n));
2738       Цикл с условием — while (it1e1 != it1e1_rend)
2739         Операция — e2 () (it1e1.index1 (), l) -= *it1e1 * t, ++ it1e1
```

<a id="sym-1713724"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2747 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,upper_tag)
```

AST · строки 2747–2752

```
2749 Операция — typedef typename E1::storage_category dispatch_category;
2750 Вызывает inplace_solve (e1, e2, upper_tag (), dispatch_category ())
```

<a id="sym-1713725"></a>

## boost::numeric::ublas::inplace_solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2755 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::inplace_solve(const matrix_expression<E1> & e1,matrix_expression<E2> & e2,unit_upper_tag)
```

AST · строки 2755–2760

```
2757 Операция — typedef typename E1::storage_category dispatch_category;
2758 Вызывает inplace_solve (triangular_adaptor<const E1, unit_upper> (e1 ()), e2, unit_upper_tag (), dispatch_category ())
```

<a id="sym-1713726"></a>

## boost::numeric::ublas::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/triangular.hpp, строка 2765 · function

```
BOOST_UBLAS_INLINE typename matrix_matrix_solve_traits<E1,E2>::result_type boost::numeric::ublas::solve(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,C)
```

AST · строки 2765–2771

```
2768 Объявляет — typename matrix_matrix_solve_traits<E1, E2>::result_type r (e2);
2769 Вызывает inplace_solve (e1, r, C ())
2770 Возвращает r
```

<a id="sym-1713727"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 76 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector()
```

AST · строки 76–78

```
76 Инициализирует — : vector_container<self_type> (), data_ ()
78 Пустое тело функции.
```

<a id="sym-1713728"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 84 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(size_type size)
```

AST · строки 84–87

```
84 Инициализирует — : vector_container<self_type> (), data_ (size)
86 Пустое тело функции.
```

<a id="sym-1713729"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 95 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(size_type,const array_type & data)
```

AST · строки 95–97

```
95 Инициализирует — : vector_container<self_type> (), data_ (data)
97 Пустое тело функции.
```

<a id="sym-1713730"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 103 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(const array_type & data)
```

AST · строки 103–105

```
103 Инициализирует — : vector_container<self_type> (), data_ (data)
105 Пустое тело функции.
```

<a id="sym-1713731"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 111 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(size_type size,const value_type & init)
```

AST · строки 111–113

```
111 Инициализирует — : vector_container<self_type> (), data_ (size, init)
113 Пустое тело функции.
```

<a id="sym-1713732"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 118 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(const vector & v)
```

AST · строки 118–120

```
118 Инициализирует — : vector_container<self_type> (), data_ (v.data_)
120 Пустое тело функции.
```

<a id="sym-1713733"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::vector(const vector_expression<AE> & ae)
```

AST · строки 128–132

```
128 Инициализирует — : vector_container<self_type> (), data_ (ae ().size ())
131 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1713734"></a>

## boost::numeric::ublas::vector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 141 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector::max_size() const
```

AST · строки 141–143

```
142 Возвращает data_.max_size ()
```

<a id="sym-1713735"></a>

## boost::numeric::ublas::vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 148 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector::empty() const
```

AST · строки 148–150

```
149 Возвращает data_.size () == 0
```

<a id="sym-1713736"></a>

## boost::numeric::ublas::vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 158 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector::size() const
```

AST · строки 158–160

```
159 Возвращает data_.size ()
```

<a id="sym-1713737"></a>

## boost::numeric::ublas::vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 168 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::vector::data() const
```

Границы Ctags · строки 168–170

```
169 Возвращает data_
```

<a id="sym-1713738"></a>

## boost::numeric::ublas::vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 174 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::vector::data()
```

Границы Ctags · строки 174–176

```
175 Возвращает data_
```

<a id="sym-1713739"></a>

## boost::numeric::ublas::vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 187 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector::resize(size_type size,bool preserve=true)
```

AST с фрагментами · строки 187–192

```
188 Если (preserve)
189   Вызывает data ().resize (size, typename A::value_type ())
190 Иначе
191   Вызывает data ().resize (size)
```

<a id="sym-1713740"></a>

## boost::numeric::ublas::vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 202 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::vector::find_element(size_type i)
```

AST · строки 202–204

```
203 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

<a id="sym-1713741"></a>

## boost::numeric::ublas::vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 210 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::vector::find_element(size_type i) const
```

AST · строки 210–212

```
211 Возвращает & (data () [i])
```

<a id="sym-1713742"></a>

## boost::numeric::ublas::vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 222 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector::operator () (size_type i) const
```

AST · строки 222–224

```
223 Возвращает data () [i]
```

<a id="sym-1713743"></a>

## boost::numeric::ublas::vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 230 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector::operator () (size_type i)
```

AST · строки 230–232

```
231 Возвращает data () [i]
```

<a id="sym-1713744"></a>

## boost::numeric::ublas::vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 237 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector::operator [] (size_type i) const
```

AST · строки 237–239

```
238 Возвращает (*this) (i)
```

<a id="sym-1713745"></a>

## boost::numeric::ublas::vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector::operator [] (size_type i)
```

AST · строки 244–246

```
245 Возвращает (*this) (i)
```

<a id="sym-1713746"></a>

## boost::numeric::ublas::vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 257 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector::insert_element(size_type i,const_reference t)
```

AST · строки 257–259

```
258 Возвращает (data () [i] = t)
```

<a id="sym-1713747"></a>

## boost::numeric::ublas::vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 264 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector::erase_element(size_type i)
```

AST · строки 264–266

```
265 Записывает в data () [i] значение value_type/*zero*/()
```

<a id="sym-1713748"></a>

## boost::numeric::ublas::vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 274 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector::clear()
```

AST · строки 274–276

```
275 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1713749"></a>

## boost::numeric::ublas::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 286 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator =(vector v)
```

Границы Ctags · строки 286–289

```
287 Вызывает assign_temporary(v)
288 Возвращает *this
```

<a id="sym-1713750"></a>

## boost::numeric::ublas::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 295 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator =(const vector & v)
```

Границы Ctags · строки 295–298

```
296 Записывает в data () значение v.data ()
297 Возвращает *this
```

<a id="sym-1713751"></a>

## boost::numeric::ublas::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 307 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 307–311

```
308 Вызывает resize (v ().size (), false)
309 Вызывает assign (v)
310 Возвращает *this
```

<a id="sym-1713752"></a>

## boost::numeric::ublas::vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 317 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::assign_temporary(vector & v)
```

Границы Ctags · строки 317–320

```
318 Вызывает swap (v)
319 Возвращает *this
```

<a id="sym-1713753"></a>

## boost::numeric::ublas::vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 329 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 329–332

```
330 Объявляет — self_type temporary (ae);
331 Возвращает assign_temporary (temporary)
```

<a id="sym-1713754"></a>

## boost::numeric::ublas::vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 341–344

```
342 Вызывает vector_assign<scalar_assign> (*this, ae)
343 Возвращает *this
```

<a id="sym-1713755"></a>

## boost::numeric::ublas::vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 358 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 358–361

```
359 Объявляет — self_type temporary (*this + ae);
360 Возвращает assign_temporary (temporary)
```

<a id="sym-1713756"></a>

## boost::numeric::ublas::vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 371–374

```
372 Вызывает plus_assign (v)
373 Возвращает *this
```

<a id="sym-1713757"></a>

## boost::numeric::ublas::vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 384 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 384–387

```
385 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
386 Возвращает *this
```

<a id="sym-1713758"></a>

## boost::numeric::ublas::vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 396 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 396–399

```
397 Объявляет — self_type temporary (*this - ae);
398 Возвращает assign_temporary (temporary)
```

<a id="sym-1713759"></a>

## boost::numeric::ublas::vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 409 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 409–412

```
410 Вызывает minus_assign (v)
411 Возвращает *this
```

<a id="sym-1713760"></a>

## boost::numeric::ublas::vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 422 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 422–425

```
423 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
424 Возвращает *this
```

<a id="sym-1713761"></a>

## boost::numeric::ublas::vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 435 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator *=(const AT & at)
```

Границы Ctags · строки 435–438

```
436 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
437 Возвращает *this
```

<a id="sym-1713762"></a>

## boost::numeric::ublas::vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 448 · function

```
BOOST_UBLAS_INLINE vector & boost::numeric::ublas::vector::operator /=(const AT & at)
```

Границы Ctags · строки 448–451

```
449 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
450 Возвращает *this
```

<a id="sym-1713763"></a>

## boost::numeric::ublas::vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 460 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector::swap(vector & v)
```

AST · строки 460–464

```
461 Если (this != &v)
462   Вызывает data ().swap (v.data ())
```

<a id="sym-1713764"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(vector & v1,vector & v2)
```

AST · строки 470–472

```
471 Вызывает v1.swap (v2)
```

<a id="sym-1713765"></a>

## boost::numeric::ublas::vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 496 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector::find(size_type i) const
```

AST · строки 496–502

```
497 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
498   Возвращает const_iterator (*this, data ().begin () + i)
499   Ветка препроцессора — #else
500     Возвращает const_iterator (*this, i)
```

<a id="sym-1713766"></a>

## boost::numeric::ublas::vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 507 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector::find(size_type i)
```

AST · строки 507–513

```
508 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
509   Возвращает iterator (*this, data ().begin () + i)
510   Ветка препроцессора — #else
511     Возвращает iterator (*this, i)
```

<a id="sym-1713767"></a>

## boost::numeric::ublas::vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 532 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::const_iterator::const_iterator()
```

AST · строки 532–533

```
532 Инициализирует — : container_const_reference<self_type> (), it_ ()
533 Пустое тело функции.
```

<a id="sym-1713768"></a>

## boost::numeric::ublas::vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 535 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 535–536

```
535 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
536 Пустое тело функции.
```

<a id="sym-1713769"></a>

## boost::numeric::ublas::vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 538 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 538–539

```
538 Инициализирует — : // ISSUE vector:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
539 Пустое тело функции.
```

<a id="sym-1713770"></a>

## boost::numeric::ublas::vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 548 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector::const_iterator::operator ++()
```

Границы Ctags · строки 548–551

```
549 Операция — ++ it_
550 Возвращает *this
```

<a id="sym-1713771"></a>

## boost::numeric::ublas::vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 556 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector::const_iterator::operator --()
```

Границы Ctags · строки 556–559

```
557 Операция — -- it_
558 Возвращает *this
```

<a id="sym-1713772"></a>

## boost::numeric::ublas::vector::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 564 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 564–567

```
565 Обновляет it_ операцией += с n
566 Возвращает *this
```

<a id="sym-1713773"></a>

## boost::numeric::ublas::vector::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 572 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 572–575

```
573 Обновляет it_ операцией -= с n
574 Возвращает *this
```

<a id="sym-1713774"></a>

## boost::numeric::ublas::vector::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 579 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 579–582

```
580 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
581 Возвращает it_ - it.it_
```

<a id="sym-1713775"></a>

## boost::numeric::ublas::vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 588 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector::const_iterator::operator *() const
```

AST · строки 588–591

```
589 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
590 Возвращает *it_
```

<a id="sym-1713776"></a>

## boost::numeric::ublas::vector::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 598 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector::const_iterator::operator [] (difference_type n) const
```

AST · строки 598–600

```
599 Возвращает *(it_ + n)
```

<a id="sym-1713777"></a>

## boost::numeric::ublas::vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 605 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector::const_iterator::index() const
```

AST · строки 605–608

```
606 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
607 Возвращает it_ - (*this) ().begin ().it_
```

<a id="sym-1713778"></a>

## boost::numeric::ublas::vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 613 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 613–617

```
614 Вызывает container_const_reference<self_type>::assign (&it ())
615 Записывает в it_ значение it.it_
616 Возвращает *this
```

<a id="sym-1713779"></a>

## boost::numeric::ublas::vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 623–626

```
624 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
625 Возвращает it_ == it.it_
```

<a id="sym-1713780"></a>

## boost::numeric::ublas::vector::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 632 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 632–635

```
633 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
634 Возвращает it_ < it.it_
```

<a id="sym-1713781"></a>

## boost::numeric::ublas::vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 646 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector::begin() const
```

AST · строки 646–648

```
647 Возвращает find (0)
```

<a id="sym-1713782"></a>

## boost::numeric::ublas::vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 652 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector::cbegin() const
```

AST · строки 652–654

```
653 Возвращает begin ()
```

<a id="sym-1713783"></a>

## boost::numeric::ublas::vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 658 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector::end() const
```

AST · строки 658–660

```
659 Возвращает find (data_.size ())
```

<a id="sym-1713784"></a>

## boost::numeric::ublas::vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 664 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector::cend() const
```

AST · строки 664–666

```
665 Возвращает end ()
```

<a id="sym-1713785"></a>

## boost::numeric::ublas::vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 682 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::iterator::iterator()
```

AST · строки 682–683

```
682 Инициализирует — : container_reference<self_type> (), it_ ()
683 Пустое тело функции.
```

<a id="sym-1713786"></a>

## boost::numeric::ublas::vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 685 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 685–686

```
685 Инициализирует — : container_reference<self_type> (v), it_ (it)
686 Пустое тело функции.
```

<a id="sym-1713787"></a>

## boost::numeric::ublas::vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 690 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector::iterator::operator ++()
```

Границы Ctags · строки 690–693

```
691 Операция — ++ it_
692 Возвращает *this
```

<a id="sym-1713788"></a>

## boost::numeric::ublas::vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 695 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector::iterator::operator --()
```

Границы Ctags · строки 695–698

```
696 Операция — -- it_
697 Возвращает *this
```

<a id="sym-1713789"></a>

## boost::numeric::ublas::vector::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 700 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 700–703

```
701 Обновляет it_ операцией += с n
702 Возвращает *this
```

<a id="sym-1713790"></a>

## boost::numeric::ublas::vector::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 705 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 705–708

```
706 Обновляет it_ операцией -= с n
707 Возвращает *this
```

<a id="sym-1713791"></a>

## boost::numeric::ublas::vector::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 710 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector::iterator::operator -(const iterator & it) const
```

AST · строки 710–713

```
711 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
712 Возвращает it_ - it.it_
```

<a id="sym-1713792"></a>

## boost::numeric::ublas::vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 717 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector::iterator::operator *() const
```

AST · строки 717–720

```
718 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_ , bad_index ())
719 Возвращает *it_
```

<a id="sym-1713793"></a>

## boost::numeric::ublas::vector::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 722 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector::iterator::operator [] (difference_type n) const
```

AST · строки 722–724

```
723 Возвращает *(it_ + n)
```

<a id="sym-1713794"></a>

## boost::numeric::ublas::vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 728 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector::iterator::index() const
```

AST · строки 728–731

```
729 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_ , bad_index ())
730 Возвращает it_ - (*this) ().begin ().it_
```

<a id="sym-1713795"></a>

## boost::numeric::ublas::vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 735 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 735–739

```
736 Вызывает container_reference<self_type>::assign (&it ())
737 Записывает в it_ значение it.it_
738 Возвращает *this
```

<a id="sym-1713796"></a>

## boost::numeric::ublas::vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 743 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector::iterator::operator ==(const iterator & it) const
```

AST · строки 743–746

```
744 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
745 Возвращает it_ == it.it_
```

<a id="sym-1713797"></a>

## boost::numeric::ublas::vector::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 748 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector::iterator::operator <(const iterator & it) const
```

AST · строки 748–751

```
749 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
750 Возвращает it_ < it.it_
```

<a id="sym-1713798"></a>

## boost::numeric::ublas::vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 762 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector::begin()
```

AST · строки 762–764

```
763 Возвращает find (0)
```

<a id="sym-1713799"></a>

## boost::numeric::ublas::vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 768 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector::end()
```

AST · строки 768–770

```
769 Возвращает find (data_.size ())
```

<a id="sym-1713800"></a>

## boost::numeric::ublas::vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 778 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector::rbegin() const
```

AST · строки 778–780

```
779 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1713801"></a>

## boost::numeric::ublas::vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 784 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector::crbegin() const
```

AST · строки 784–786

```
785 Возвращает rbegin ()
```

<a id="sym-1713802"></a>

## boost::numeric::ublas::vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 790 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector::rend() const
```

AST · строки 790–792

```
791 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1713803"></a>

## boost::numeric::ublas::vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 796 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector::crend() const
```

AST · строки 796–798

```
797 Возвращает rend ()
```

<a id="sym-1713804"></a>

## boost::numeric::ublas::vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 802 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector::rbegin()
```

AST · строки 802–804

```
803 Возвращает reverse_iterator (end ())
```

<a id="sym-1713805"></a>

## boost::numeric::ublas::vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 808 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector::rend()
```

AST · строки 808–810

```
809 Возвращает reverse_iterator (begin ())
```

<a id="sym-1713806"></a>

## boost::numeric::ublas::vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 820 · function

```
void boost::numeric::ublas::vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 820–822

```
821 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1713807"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 866 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector()
```

AST · строки 866–868

```
866 Инициализирует — : vector_container<self_type> (), data_ ()
868 Пустое тело функции.
```

<a id="sym-1713808"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 874 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector(const array_type & data)
```

AST · строки 874–876

```
874 Инициализирует — : vector_container<self_type> (), data_ (data)
876 Пустое тело функции.
```

<a id="sym-1713809"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 881 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector(const value_type & init)
```

AST · строки 881–885

```
881 Инициализирует — : vector_container<self_type> (), data_ ()
884 Вызывает data_.fill( init )
```

<a id="sym-1713810"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 890 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector(const fixed_vector & v)
```

AST · строки 890–892

```
890 Инициализирует — : vector_container<self_type> (), data_ (v.data_)
892 Пустое тело функции.
```

<a id="sym-1713811"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 900 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector(const vector_expression<AE> & ae)
```

AST · строки 900–904

```
900 Инициализирует — : vector_container<self_type> (), data_ ( )
903 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1713812"></a>

## boost::numeric::ublas::fixed_vector::fixed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 911 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::fixed_vector(value_type v0,Types...vrest)
```

AST · строки 911–913

```
911 Инициализирует — : vector_container<self_type> (), data_( array_type{ v0, vrest... } )
913 Пустое тело функции.
```

<a id="sym-1713813"></a>

## boost::numeric::ublas::fixed_vector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 922 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_vector::max_size() const
```

AST · строки 922–924

```
923 Возвращает data_.max_size ()
```

<a id="sym-1713814"></a>

## boost::numeric::ublas::fixed_vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 929 · function

```
BOOST_UBLAS_INLINE const bool & boost::numeric::ublas::fixed_vector::empty() const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 929–931

```
930 Возвращает data_.empty()
```

<a id="sym-1713815"></a>

## boost::numeric::ublas::fixed_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 939 · function

```
BOOST_UBLAS_INLINE BOOST_CONSTEXPR size_type boost::numeric::ublas::fixed_vector::size() const
```

Границы Ctags · строки 939–941

```
940 Возвращает data_.size ()
```

<a id="sym-1713816"></a>

## boost::numeric::ublas::fixed_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 949 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::fixed_vector::data() const
```

Границы Ctags · строки 949–951

```
950 Возвращает data_
```

<a id="sym-1713817"></a>

## boost::numeric::ublas::fixed_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 955 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::fixed_vector::data()
```

Границы Ctags · строки 955–957

```
956 Возвращает data_
```

<a id="sym-1713818"></a>

## boost::numeric::ublas::fixed_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 967 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::fixed_vector::find_element(size_type i)
```

AST · строки 967–969

```
968 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

<a id="sym-1713819"></a>

## boost::numeric::ublas::fixed_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 975 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::fixed_vector::find_element(size_type i) const
```

AST · строки 975–978

```
976 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index() )
977 Возвращает & (data () [i])
```

<a id="sym-1713820"></a>

## boost::numeric::ublas::fixed_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 988 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_vector::operator () (size_type i) const
```

AST · строки 988–991

```
989 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index() )
990 Возвращает data () [i]
```

<a id="sym-1713821"></a>

## boost::numeric::ublas::fixed_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 997 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_vector::operator () (size_type i)
```

AST · строки 997–1000

```
998 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index() )
999 Возвращает data () [i]
```

<a id="sym-1713822"></a>

## boost::numeric::ublas::fixed_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1005 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_vector::operator [] (size_type i) const
```

AST · строки 1005–1008

```
1006 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index() )
1007 Возвращает (*this) (i)
```

<a id="sym-1713823"></a>

## boost::numeric::ublas::fixed_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1013 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_vector::operator [] (size_type i)
```

AST · строки 1013–1016

```
1014 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index() )
1015 Возвращает (*this) (i)
```

<a id="sym-1713824"></a>

## boost::numeric::ublas::fixed_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1027 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_vector::insert_element(size_type i,const_reference t)
```

AST · строки 1027–1030

```
1028 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index ())
1029 Возвращает (data () [i] = t)
```

<a id="sym-1713825"></a>

## boost::numeric::ublas::fixed_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1035 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fixed_vector::erase_element(size_type i)
```

AST · строки 1035–1038

```
1036 Вызывает BOOST_UBLAS_CHECK (i < data_.size(), bad_index ())
1037 Записывает в data () [i] значение value_type/*zero*/()
```

<a id="sym-1713826"></a>

## boost::numeric::ublas::fixed_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1046 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fixed_vector::clear()
```

AST · строки 1046–1048

```
1047 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1713827"></a>

## boost::numeric::ublas::fixed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1058 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator =(fixed_vector v)
```

Границы Ctags · строки 1058–1061

```
1059 Вызывает assign_temporary(v)
1060 Возвращает *this
```

<a id="sym-1713828"></a>

## boost::numeric::ublas::fixed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1067 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator =(const fixed_vector & v)
```

Границы Ctags · строки 1067–1070

```
1068 Записывает в data () значение v.data ()
1069 Возвращает *this
```

<a id="sym-1713829"></a>

## boost::numeric::ublas::fixed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1079 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 1079–1082

```
1080 Вызывает assign (v)
1081 Возвращает *this
```

<a id="sym-1713830"></a>

## boost::numeric::ublas::fixed_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1088 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::assign_temporary(fixed_vector & v)
```

Границы Ctags · строки 1088–1091

```
1089 Вызывает swap ( v )
1090 Возвращает *this
```

<a id="sym-1713831"></a>

## boost::numeric::ublas::fixed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1100 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1100–1103

```
1101 Объявляет — self_type temporary (ae);
1102 Возвращает assign_temporary (temporary)
```

<a id="sym-1713832"></a>

## boost::numeric::ublas::fixed_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1112 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1112–1115

```
1113 Вызывает vector_assign<scalar_assign> (*this, ae)
1114 Возвращает *this
```

<a id="sym-1713833"></a>

## boost::numeric::ublas::fixed_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1129 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1129–1132

```
1130 Объявляет — self_type temporary (*this + ae);
1131 Возвращает assign_temporary (temporary)
```

<a id="sym-1713834"></a>

## boost::numeric::ublas::fixed_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1142 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 1142–1145

```
1143 Вызывает plus_assign (v)
1144 Возвращает *this
```

<a id="sym-1713835"></a>

## boost::numeric::ublas::fixed_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1155 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1155–1158

```
1156 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1157 Возвращает *this
```

<a id="sym-1713836"></a>

## boost::numeric::ublas::fixed_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1167 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1167–1170

```
1168 Объявляет — self_type temporary (*this - ae);
1169 Возвращает assign_temporary (temporary)
```

<a id="sym-1713837"></a>

## boost::numeric::ublas::fixed_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1180 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 1180–1183

```
1181 Вызывает minus_assign (v)
1182 Возвращает *this
```

<a id="sym-1713838"></a>

## boost::numeric::ublas::fixed_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1193 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1193–1196

```
1194 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1195 Возвращает *this
```

<a id="sym-1713839"></a>

## boost::numeric::ublas::fixed_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1206 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator *=(const AT & at)
```

Границы Ctags · строки 1206–1209

```
1207 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1208 Возвращает *this
```

<a id="sym-1713840"></a>

## boost::numeric::ublas::fixed_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1219 · function

```
BOOST_UBLAS_INLINE fixed_vector & boost::numeric::ublas::fixed_vector::operator /=(const AT & at)
```

Границы Ctags · строки 1219–1222

```
1220 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1221 Возвращает *this
```

<a id="sym-1713841"></a>

## boost::numeric::ublas::fixed_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1231 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::fixed_vector::swap(fixed_vector & v)
```

AST · строки 1231–1235

```
1232 Если (this != &v)
1233   Вызывает data ().swap (v.data ())
```

<a id="sym-1713842"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1241 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(fixed_vector & v1,fixed_vector & v2)
```

AST · строки 1241–1243

```
1242 Вызывает v1.swap (v2)
```

<a id="sym-1713843"></a>

## boost::numeric::ublas::fixed_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1267 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::fixed_vector::find(size_type i) const
```

AST · строки 1267–1273

```
1268 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
1269   Возвращает const_iterator (*this, data ().begin () + i)
1270   Ветка препроцессора — #else
1271     Возвращает const_iterator (*this, i)
```

<a id="sym-1713844"></a>

## boost::numeric::ublas::fixed_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1278 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::fixed_vector::find(size_type i)
```

AST · строки 1278–1284

```
1279 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
1280   Возвращает iterator (*this, data ().begin () + i)
1281   Ветка препроцессора — #else
1282     Возвращает iterator (*this, i)
```

<a id="sym-1713845"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1303 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::const_iterator::const_iterator()
```

AST · строки 1303–1304

```
1303 Инициализирует — : container_const_reference<self_type> (), it_ ()
1304 Пустое тело функции.
```

<a id="sym-1713846"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1306 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 1306–1307

```
1306 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
1307 Пустое тело функции.
```

<a id="sym-1713847"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1309 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 1309–1310

```
1309 Инициализирует — : // ISSUE vector:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
1310 Пустое тело функции.
```

<a id="sym-1713848"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1319 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::fixed_vector::const_iterator::operator ++()
```

Границы Ctags · строки 1319–1322

```
1320 Операция — ++ it_
1321 Возвращает *this
```

<a id="sym-1713849"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1327 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::fixed_vector::const_iterator::operator --()
```

Границы Ctags · строки 1327–1330

```
1328 Операция — -- it_
1329 Возвращает *this
```

<a id="sym-1713850"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1335 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::fixed_vector::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1335–1338

```
1336 Обновляет it_ операцией += с n
1337 Возвращает *this
```

<a id="sym-1713851"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1343 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::fixed_vector::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1343–1346

```
1344 Обновляет it_ операцией -= с n
1345 Возвращает *this
```

<a id="sym-1713852"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1350 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_vector::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1350–1353

```
1351 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1352 Возвращает it_ - it.it_
```

<a id="sym-1713853"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1359 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_vector::const_iterator::operator *() const
```

AST · строки 1359–1362

```
1360 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
1361 Возвращает *it_
```

<a id="sym-1713854"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1369 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::fixed_vector::const_iterator::operator [] (difference_type n) const
```

AST · строки 1369–1371

```
1370 Возвращает *(it_ + n)
```

<a id="sym-1713855"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1376 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_vector::const_iterator::index() const
```

AST · строки 1376–1379

```
1377 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
1378 Возвращает it_ - (*this) ().begin ().it_
```

<a id="sym-1713856"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1384 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::fixed_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1384–1388

```
1385 Вызывает container_const_reference<self_type>::assign (&it ())
1386 Записывает в it_ значение it.it_
1387 Возвращает *this
```

<a id="sym-1713857"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1394 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1394–1397

```
1395 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1396 Возвращает it_ == it.it_
```

<a id="sym-1713858"></a>

## boost::numeric::ublas::fixed_vector::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1403 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_vector::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1403–1406

```
1404 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1405 Возвращает it_ < it.it_
```

<a id="sym-1713859"></a>

## boost::numeric::ublas::fixed_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1417 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::fixed_vector::begin() const
```

AST · строки 1417–1419

```
1418 Возвращает find (0)
```

<a id="sym-1713860"></a>

## boost::numeric::ublas::fixed_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1423 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::fixed_vector::cbegin() const
```

AST · строки 1423–1425

```
1424 Возвращает begin ()
```

<a id="sym-1713861"></a>

## boost::numeric::ublas::fixed_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1429 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::fixed_vector::end() const
```

AST · строки 1429–1431

```
1430 Возвращает find (data_.size ())
```

<a id="sym-1713862"></a>

## boost::numeric::ublas::fixed_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1435 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::fixed_vector::cend() const
```

AST · строки 1435–1437

```
1436 Возвращает end ()
```

<a id="sym-1713863"></a>

## boost::numeric::ublas::fixed_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1453 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::iterator::iterator()
```

AST · строки 1453–1454

```
1453 Инициализирует — : container_reference<self_type> (), it_ ()
1454 Пустое тело функции.
```

<a id="sym-1713864"></a>

## boost::numeric::ublas::fixed_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1456 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::fixed_vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 1456–1457

```
1456 Инициализирует — : container_reference<self_type> (v), it_ (it)
1457 Пустое тело функции.
```

<a id="sym-1713865"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1461 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::fixed_vector::iterator::operator ++()
```

Границы Ctags · строки 1461–1464

```
1462 Операция — ++ it_
1463 Возвращает *this
```

<a id="sym-1713866"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1466 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::fixed_vector::iterator::operator --()
```

Границы Ctags · строки 1466–1469

```
1467 Операция — -- it_
1468 Возвращает *this
```

<a id="sym-1713867"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1471 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::fixed_vector::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1471–1474

```
1472 Обновляет it_ операцией += с n
1473 Возвращает *this
```

<a id="sym-1713868"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1476 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::fixed_vector::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1476–1479

```
1477 Обновляет it_ операцией -= с n
1478 Возвращает *this
```

<a id="sym-1713869"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1481 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::fixed_vector::iterator::operator -(const iterator & it) const
```

AST · строки 1481–1484

```
1482 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1483 Возвращает it_ - it.it_
```

<a id="sym-1713870"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1488 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_vector::iterator::operator *() const
```

AST · строки 1488–1491

```
1489 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_ , bad_index ())
1490 Возвращает *it_
```

<a id="sym-1713871"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1493 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::fixed_vector::iterator::operator [] (difference_type n) const
```

AST · строки 1493–1495

```
1494 Возвращает *(it_ + n)
```

<a id="sym-1713872"></a>

## boost::numeric::ublas::fixed_vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1499 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::fixed_vector::iterator::index() const
```

AST · строки 1499–1502

```
1500 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_ , bad_index ())
1501 Возвращает it_ - (*this) ().begin ().it_
```

<a id="sym-1713873"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1506 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::fixed_vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1506–1510

```
1507 Вызывает container_reference<self_type>::assign (&it ())
1508 Записывает в it_ значение it.it_
1509 Возвращает *this
```

<a id="sym-1713874"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1514 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_vector::iterator::operator ==(const iterator & it) const
```

AST · строки 1514–1517

```
1515 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1516 Возвращает it_ == it.it_
```

<a id="sym-1713875"></a>

## boost::numeric::ublas::fixed_vector::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1519 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::fixed_vector::iterator::operator <(const iterator & it) const
```

AST · строки 1519–1522

```
1520 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1521 Возвращает it_ < it.it_
```

<a id="sym-1713876"></a>

## boost::numeric::ublas::fixed_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::fixed_vector::begin()
```

AST · строки 1533–1535

```
1534 Возвращает find (0)
```

<a id="sym-1713877"></a>

## boost::numeric::ublas::fixed_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1539 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::fixed_vector::end()
```

AST · строки 1539–1541

```
1540 Возвращает find (data_.size ())
```

<a id="sym-1713878"></a>

## boost::numeric::ublas::fixed_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1549 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::fixed_vector::rbegin() const
```

AST · строки 1549–1551

```
1550 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1713879"></a>

## boost::numeric::ublas::fixed_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1555 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::fixed_vector::crbegin() const
```

AST · строки 1555–1557

```
1556 Возвращает rbegin ()
```

<a id="sym-1713880"></a>

## boost::numeric::ublas::fixed_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1561 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::fixed_vector::rend() const
```

AST · строки 1561–1563

```
1562 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1713881"></a>

## boost::numeric::ublas::fixed_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1567 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::fixed_vector::crend() const
```

AST · строки 1567–1569

```
1568 Возвращает rend ()
```

<a id="sym-1713882"></a>

## boost::numeric::ublas::fixed_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1573 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::fixed_vector::rbegin()
```

AST · строки 1573–1575

```
1574 Возвращает reverse_iterator (end ())
```

<a id="sym-1713883"></a>

## boost::numeric::ublas::fixed_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1579 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::fixed_vector::rend()
```

AST · строки 1579–1581

```
1580 Возвращает reverse_iterator (begin ())
```

<a id="sym-1713884"></a>

## boost::numeric::ublas::fixed_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1591 · function

```
void boost::numeric::ublas::fixed_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 1591–1593

```
1592 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1713885"></a>

## boost::numeric::ublas::bounded_vector::bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1619 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::bounded_vector()
```

AST · строки 1619–1620

```
1619 Инициализирует — : vector_type (N)
1620 Пустое тело функции.
```

<a id="sym-1713886"></a>

## boost::numeric::ublas::bounded_vector::bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1622 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::bounded_vector(size_type size)
```

AST · строки 1622–1623

```
1622 Инициализирует — : vector_type (size)
1623 Пустое тело функции.
```

<a id="sym-1713887"></a>

## boost::numeric::ublas::bounded_vector::bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1625 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::bounded_vector(const bounded_vector & v)
```

AST · строки 1625–1626

```
1625 Инициализирует — : vector_type (v)
1626 Пустое тело функции.
```

<a id="sym-1713888"></a>

## boost::numeric::ublas::bounded_vector::bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1629 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::bounded_vector(const vector<T,A2> & v)
```

AST · строки 1629–1630

```
1629 Инициализирует — : vector_type (v)
1630 Пустое тело функции.
```

<a id="sym-1713889"></a>

## boost::numeric::ublas::bounded_vector::bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1633 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::bounded_vector(const vector_expression<AE> & ae)
```

AST · строки 1633–1634

```
1633 Инициализирует — : vector_type (ae)
1634 Пустое тело функции.
```

<a id="sym-1713890"></a>

## boost::numeric::ublas::bounded_vector::~bounded_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1636 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_vector::~bounded_vector()
```

AST · строки 1636–1636

```
1636 Пустое тело функции.
```

<a id="sym-1713891"></a>

## boost::numeric::ublas::bounded_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1643 · function

```
BOOST_UBLAS_INLINE bounded_vector & boost::numeric::ublas::bounded_vector::operator =(bounded_vector v)
```

Границы Ctags · строки 1643–1646

```
1644 Вызывает vector_type::operator = (v)
1645 Возвращает *this
```

<a id="sym-1713892"></a>

## boost::numeric::ublas::bounded_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1649 · function

```
BOOST_UBLAS_INLINE bounded_vector & boost::numeric::ublas::bounded_vector::operator =(const bounded_vector & v)
```

Границы Ctags · строки 1649–1652

```
1650 Вызывает vector_type::operator = (v)
1651 Возвращает *this
```

<a id="sym-1713893"></a>

## boost::numeric::ublas::bounded_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1656 · function

```
BOOST_UBLAS_INLINE bounded_vector & boost::numeric::ublas::bounded_vector::operator =(const vector<T,A2> & v)
```

Границы Ctags · строки 1656–1659

```
1657 Вызывает vector_type::operator = (v)
1658 Возвращает *this
```

<a id="sym-1713894"></a>

## boost::numeric::ublas::bounded_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1662 · function

```
BOOST_UBLAS_INLINE bounded_vector & boost::numeric::ublas::bounded_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 1662–1665

```
1663 Вызывает vector_type::operator = (v)
1664 Возвращает *this
```

<a id="sym-1713895"></a>

## boost::numeric::ublas::bounded_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1668 · function

```
BOOST_UBLAS_INLINE bounded_vector & boost::numeric::ublas::bounded_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1668–1671

```
1669 Вызывает vector_type::operator = (ae)
1670 Возвращает *this
```

<a id="sym-1713896"></a>

## boost::numeric::ublas::zero_vector::zero_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1705 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_vector::zero_vector()
```

AST · строки 1705–1707

```
1705 Инициализирует — : vector_container<self_type> (), size_ (0)
1707 Пустое тело функции.
```

<a id="sym-1713897"></a>

## boost::numeric::ublas::zero_vector::zero_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1709 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_vector::zero_vector(size_type size)
```

AST · строки 1709–1711

```
1709 Инициализирует — : vector_container<self_type> (), size_ (size)
1711 Пустое тело функции.
```

<a id="sym-1713898"></a>

## boost::numeric::ublas::zero_vector::zero_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1713 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_vector::zero_vector(const zero_vector & v)
```

AST · строки 1713–1715

```
1713 Инициализирует — : vector_container<self_type> (), size_ (v.size_)
1715 Пустое тело функции.
```

<a id="sym-1713899"></a>

## boost::numeric::ublas::zero_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1719 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_vector::size() const
```

AST · строки 1719–1721

```
1720 Возвращает size_
```

<a id="sym-1713900"></a>

## boost::numeric::ublas::zero_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1725 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::zero_vector::resize(size_type size,bool=true)
```

Выполняет присваивание size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1725–1727

```
1726 Записывает в size_ значение size
```

<a id="sym-1713901"></a>

## boost::numeric::ublas::zero_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1731 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::zero_vector::find_element(size_type) const
```

Применяет унарный оператор & к zero_ и возвращает результат.

AST · строки 1731–1733

```
1732 Возвращает & zero_
```

<a id="sym-1713902"></a>

## boost::numeric::ublas::zero_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1737 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_vector::operator () (size_type) const
```

AST · строки 1737–1739

```
1738 Возвращает zero_
```

<a id="sym-1713903"></a>

## boost::numeric::ublas::zero_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1742 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_vector::operator [] (size_type i) const
```

AST · строки 1742–1744

```
1743 Возвращает (*this) (i)
```

<a id="sym-1713904"></a>

## boost::numeric::ublas::zero_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1748 · function

```
BOOST_UBLAS_INLINE zero_vector & boost::numeric::ublas::zero_vector::operator =(const zero_vector & v)
```

Границы Ctags · строки 1748–1751

```
1749 Записывает в size_ значение v.size_
1750 Возвращает *this
```

<a id="sym-1713905"></a>

## boost::numeric::ublas::zero_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1753 · function

```
BOOST_UBLAS_INLINE zero_vector & boost::numeric::ublas::zero_vector::assign_temporary(zero_vector & v)
```

Границы Ctags · строки 1753–1756

```
1754 Вызывает swap (v)
1755 Возвращает *this
```

<a id="sym-1713906"></a>

## boost::numeric::ublas::zero_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1760 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::zero_vector::swap(zero_vector & v)
```

AST · строки 1760–1764

```
1761 Если (this != &v)
1762   Вызывает std::swap (size_, v.size_)
```

<a id="sym-1713907"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1766 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(zero_vector & v1,zero_vector & v2)
```

AST · строки 1766–1768

```
1767 Вызывает v1.swap (v2)
```

<a id="sym-1713908"></a>

## boost::numeric::ublas::zero_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1776 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::zero_vector::find(size_type) const
```

AST · строки 1776–1778

```
1777 Возвращает const_iterator (*this)
```

<a id="sym-1713909"></a>

## boost::numeric::ublas::zero_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1792 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_vector::const_iterator::const_iterator()
```

AST · строки 1792–1793

```
1792 Инициализирует — : container_const_reference<self_type> ()
1793 Пустое тело функции.
```

<a id="sym-1713910"></a>

## boost::numeric::ublas::zero_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1795 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::zero_vector::const_iterator::const_iterator(const self_type & v)
```

AST · строки 1795–1796

```
1795 Инициализирует — : container_const_reference<self_type> (v)
1796 Пустое тело функции.
```

<a id="sym-1713911"></a>

## boost::numeric::ublas::zero_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1800 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::zero_vector::const_iterator::operator ++()
```

Границы Ctags · строки 1800–1803

```
1801 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
1802 Возвращает *this
```

<a id="sym-1713912"></a>

## boost::numeric::ublas::zero_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1805 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::zero_vector::const_iterator::operator --()
```

Границы Ctags · строки 1805–1808

```
1806 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
1807 Возвращает *this
```

<a id="sym-1713913"></a>

## boost::numeric::ublas::zero_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1812 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::zero_vector::const_iterator::operator *() const
```

AST · строки 1812–1815

```
1813 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
1814 Возвращает zero_
```

<a id="sym-1713914"></a>

## boost::numeric::ublas::zero_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1819 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::zero_vector::const_iterator::index() const
```

AST · строки 1819–1822

```
1820 Вызывает BOOST_UBLAS_CHECK_FALSE (bad_index ())
1821 Возвращает 0
```

<a id="sym-1713915"></a>

## boost::numeric::ublas::zero_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1826 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::zero_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1826–1829

```
1827 Вызывает container_const_reference<self_type>::assign (&it ())
1828 Возвращает *this
```

<a id="sym-1713916"></a>

## boost::numeric::ublas::zero_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1833 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::zero_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1833–1837

```
1834 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1835 Вызывает detail::ignore_unused_variable_warning(it)
1836 Возвращает true
```

<a id="sym-1713917"></a>

## boost::numeric::ublas::zero_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1843 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::zero_vector::begin() const
```

AST · строки 1843–1845

```
1844 Возвращает const_iterator (*this)
```

<a id="sym-1713918"></a>

## boost::numeric::ublas::zero_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1847 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::zero_vector::cbegin() const
```

AST · строки 1847–1849

```
1848 Возвращает begin ()
```

<a id="sym-1713919"></a>

## boost::numeric::ublas::zero_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1851 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::zero_vector::end() const
```

AST · строки 1851–1853

```
1852 Возвращает const_iterator (*this)
```

<a id="sym-1713920"></a>

## boost::numeric::ublas::zero_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1855 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::zero_vector::cend() const
```

AST · строки 1855–1857

```
1856 Возвращает end ()
```

<a id="sym-1713921"></a>

## boost::numeric::ublas::zero_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1863 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::zero_vector::rbegin() const
```

AST · строки 1863–1865

```
1864 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1713922"></a>

## boost::numeric::ublas::zero_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1867 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::zero_vector::crbegin() const
```

AST · строки 1867–1869

```
1868 Возвращает rbegin ()
```

<a id="sym-1713923"></a>

## boost::numeric::ublas::zero_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1871 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::zero_vector::rend() const
```

AST · строки 1871–1873

```
1872 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1713924"></a>

## boost::numeric::ublas::zero_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1875 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::zero_vector::crend() const
```

AST · строки 1875–1877

```
1876 Возвращает rend ()
```

<a id="sym-1713925"></a>

## boost::numeric::ublas::zero_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1881 · function

```
void boost::numeric::ublas::zero_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 1881–1887

```
1882 Объявляет — serialization::collection_size_type s (size_);
1883 Операция — ar & serialization::make_nvp("size",s)
1884 Если (Archive::is_loading::value)
1885   Записывает в size_ значение s
```

<a id="sym-1713926"></a>

## boost::numeric::ublas::unit_vector::unit_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1927 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unit_vector::unit_vector()
```

AST · строки 1927–1929

```
1927 Инициализирует — : vector_container<self_type> (), size_ (0), index_ (0)
1929 Пустое тело функции.
```

<a id="sym-1713927"></a>

## boost::numeric::ublas::unit_vector::unit_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1935 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unit_vector::unit_vector(size_type size,size_type index=0)
```

AST · строки 1935–1937

```
1935 Инициализирует — : vector_container<self_type> (), size_ (size), index_ (index)
1937 Пустое тело функции.
```

<a id="sym-1713928"></a>

## boost::numeric::ublas::unit_vector::unit_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1941 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unit_vector::unit_vector(const unit_vector & v)
```

AST · строки 1941–1943

```
1941 Инициализирует — : vector_container<self_type> (), size_ (v.size_), index_ (v.index_)
1943 Пустое тело функции.
```

<a id="sym-1713929"></a>

## boost::numeric::ublas::unit_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1950 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::unit_vector::size() const
```

AST · строки 1950–1952

```
1951 Возвращает size_
```

<a id="sym-1713930"></a>

## boost::numeric::ublas::unit_vector::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1956 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::unit_vector::index() const
```

AST · строки 1956–1958

```
1957 Возвращает index_
```

<a id="sym-1713931"></a>

## boost::numeric::ublas::unit_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1966 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unit_vector::resize(size_type size,bool=true)
```

Выполняет присваивание size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1966–1968

```
1967 Записывает в size_ значение size
```

<a id="sym-1713932"></a>

## boost::numeric::ublas::unit_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1975 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::unit_vector::find_element(size_type i) const
```

AST · строки 1975–1980

```
1976 Если (i == index_)
1977   Возвращает & one_
1978 Иначе
1979   Возвращает & zero_
```

<a id="sym-1713933"></a>

## boost::numeric::ublas::unit_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1984 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::unit_vector::operator () (size_type i) const
```

AST · строки 1984–1989

```
1985 Если (i == index_)
1986   Возвращает one_
1987 Иначе
1988   Возвращает zero_
```

<a id="sym-1713934"></a>

## boost::numeric::ublas::unit_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1992 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::unit_vector::operator [] (size_type i) const
```

AST · строки 1992–1994

```
1993 Возвращает (*this) (i)
```

<a id="sym-1713935"></a>

## boost::numeric::ublas::unit_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 1998 · function

```
BOOST_UBLAS_INLINE unit_vector & boost::numeric::ublas::unit_vector::operator =(const unit_vector & v)
```

Границы Ctags · строки 1998–2002

```
1999 Записывает в size_ значение v.size_
2000 Записывает в index_ значение v.index_
2001 Возвращает *this
```

<a id="sym-1713936"></a>

## boost::numeric::ublas::unit_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2004 · function

```
BOOST_UBLAS_INLINE unit_vector & boost::numeric::ublas::unit_vector::assign_temporary(unit_vector & v)
```

Границы Ctags · строки 2004–2007

```
2005 Вызывает swap (v)
2006 Возвращает *this
```

<a id="sym-1713937"></a>

## boost::numeric::ublas::unit_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2011 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unit_vector::swap(unit_vector & v)
```

AST · строки 2011–2016

```
2012 Если (this != &v)
2013   Вызывает std::swap (size_, v.size_)
2014   Вызывает std::swap (index_, v.index_)
```

<a id="sym-1713938"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2018 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(unit_vector & v1,unit_vector & v2)
```

AST · строки 2018–2020

```
2019 Вызывает v1.swap (v2)
```

<a id="sym-1713939"></a>

## boost::numeric::ublas::unit_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2031 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unit_vector::find(size_type i) const
```

AST · строки 2031–2033

```
2032 Возвращает const_iterator (*this, i <= index_)
```

<a id="sym-1713940"></a>

## boost::numeric::ublas::unit_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2047 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unit_vector::const_iterator::const_iterator()
```

AST · строки 2047–2048

```
2047 Инициализирует — : container_const_reference<unit_vector> (), it_ ()
2048 Пустое тело функции.
```

<a id="sym-1713941"></a>

## boost::numeric::ublas::unit_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2050 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unit_vector::const_iterator::const_iterator(const unit_vector & v,const const_subiterator_type & it)
```

AST · строки 2050–2051

```
2050 Инициализирует — : container_const_reference<unit_vector> (v), it_ (it)
2051 Пустое тело функции.
```

<a id="sym-1713942"></a>

## boost::numeric::ublas::unit_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2055 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::unit_vector::const_iterator::operator ++()
```

Границы Ctags · строки 2055–2059

```
2056 Вызывает BOOST_UBLAS_CHECK (it_, bad_index ())
2057 Записывает в it_ значение !it_
2058 Возвращает *this
```

<a id="sym-1713943"></a>

## boost::numeric::ublas::unit_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2061 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::unit_vector::const_iterator::operator --()
```

Границы Ctags · строки 2061–2065

```
2062 Вызывает BOOST_UBLAS_CHECK (!it_, bad_index ())
2063 Записывает в it_ значение !it_
2064 Возвращает *this
```

<a id="sym-1713944"></a>

## boost::numeric::ublas::unit_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2069 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::unit_vector::const_iterator::operator *() const
```

AST · строки 2069–2072

```
2070 Вызывает BOOST_UBLAS_CHECK (it_, bad_index ())
2071 Возвращает one_
```

<a id="sym-1713945"></a>

## boost::numeric::ublas::unit_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2076 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::unit_vector::const_iterator::index() const
```

AST · строки 2076–2079

```
2077 Вызывает BOOST_UBLAS_CHECK (it_, bad_index ())
2078 Возвращает (*this) ().index_
```

<a id="sym-1713946"></a>

## boost::numeric::ublas::unit_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2083 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::unit_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 2083–2087

```
2084 Вызывает container_const_reference<unit_vector>::assign (&it ())
2085 Записывает в it_ значение it.it_
2086 Возвращает *this
```

<a id="sym-1713947"></a>

## boost::numeric::ublas::unit_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2091 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::unit_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 2091–2094

```
2092 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2093 Возвращает it_ == it.it_
```

<a id="sym-1713948"></a>

## boost::numeric::ublas::unit_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2103 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unit_vector::begin() const
```

AST · строки 2103–2105

```
2104 Возвращает const_iterator (*this, true)
```

<a id="sym-1713949"></a>

## boost::numeric::ublas::unit_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2107 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unit_vector::cbegin() const
```

AST · строки 2107–2109

```
2108 Возвращает begin ()
```

<a id="sym-1713950"></a>

## boost::numeric::ublas::unit_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2111 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unit_vector::end() const
```

AST · строки 2111–2113

```
2112 Возвращает const_iterator (*this, false)
```

<a id="sym-1713951"></a>

## boost::numeric::ublas::unit_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2115 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unit_vector::cend() const
```

AST · строки 2115–2117

```
2116 Возвращает end ()
```

<a id="sym-1713952"></a>

## boost::numeric::ublas::unit_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2123 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unit_vector::rbegin() const
```

AST · строки 2123–2125

```
2124 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1713953"></a>

## boost::numeric::ublas::unit_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2127 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unit_vector::crbegin() const
```

AST · строки 2127–2129

```
2128 Возвращает rbegin ()
```

<a id="sym-1713954"></a>

## boost::numeric::ublas::unit_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2131 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unit_vector::rend() const
```

AST · строки 2131–2133

```
2132 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1713955"></a>

## boost::numeric::ublas::unit_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2135 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unit_vector::crend() const
```

AST · строки 2135–2137

```
2136 Возвращает rend ()
```

<a id="sym-1713956"></a>

## boost::numeric::ublas::unit_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2141 · function

```
void boost::numeric::ublas::unit_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 2141–2148

```
2142 Объявляет — serialization::collection_size_type s (size_);
2143 Операция — ar & serialization::make_nvp("size",s)
2144 Если (Archive::is_loading::value)
2145   Записывает в size_ значение s
2147 Операция — ar & serialization::make_nvp("index", index_)
```

<a id="sym-1713957"></a>

## boost::numeric::ublas::scalar_vector::scalar_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2189 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_vector::scalar_vector()
```

AST · строки 2189–2191

```
2189 Инициализирует — : vector_container<self_type> (), size_ (0), value_ ()
2191 Пустое тело функции.
```

<a id="sym-1713958"></a>

## boost::numeric::ublas::scalar_vector::scalar_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2193 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_vector::scalar_vector(size_type size,const value_type & value=value_type (1))
```

AST · строки 2193–2195

```
2193 Инициализирует — : vector_container<self_type> (), size_ (size), value_ (value)
2195 Пустое тело функции.
```

<a id="sym-1713959"></a>

## boost::numeric::ublas::scalar_vector::scalar_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2197 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_vector::scalar_vector(const scalar_vector & v)
```

AST · строки 2197–2199

```
2197 Инициализирует — : vector_container<self_type> (), size_ (v.size_), value_ (v.value_)
2199 Пустое тело функции.
```

<a id="sym-1713960"></a>

## boost::numeric::ublas::scalar_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2203 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_vector::size() const
```

AST · строки 2203–2205

```
2204 Возвращает size_
```

<a id="sym-1713961"></a>

## boost::numeric::ublas::scalar_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2209 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_vector::resize(size_type size,bool=true)
```

Выполняет присваивание size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2209–2211

```
2210 Записывает в size_ значение size
```

<a id="sym-1713962"></a>

## boost::numeric::ublas::scalar_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2215 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::scalar_vector::find_element(size_type) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 2215–2217

```
2216 Возвращает & value_
```

<a id="sym-1713963"></a>

## boost::numeric::ublas::scalar_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2221 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_vector::operator () (size_type) const
```

AST · строки 2221–2223

```
2222 Возвращает value_
```

<a id="sym-1713964"></a>

## boost::numeric::ublas::scalar_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2226 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_vector::operator [] (size_type) const
```

AST · строки 2226–2228

```
2227 Возвращает value_
```

<a id="sym-1713965"></a>

## boost::numeric::ublas::scalar_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2232 · function

```
BOOST_UBLAS_INLINE scalar_vector & boost::numeric::ublas::scalar_vector::operator =(const scalar_vector & v)
```

Границы Ctags · строки 2232–2236

```
2233 Записывает в size_ значение v.size_
2234 Записывает в value_ значение v.value_
2235 Возвращает *this
```

<a id="sym-1713966"></a>

## boost::numeric::ublas::scalar_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2238 · function

```
BOOST_UBLAS_INLINE scalar_vector & boost::numeric::ublas::scalar_vector::assign_temporary(scalar_vector & v)
```

Границы Ctags · строки 2238–2241

```
2239 Вызывает swap (v)
2240 Возвращает *this
```

<a id="sym-1713967"></a>

## boost::numeric::ublas::scalar_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2245 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_vector::swap(scalar_vector & v)
```

AST · строки 2245–2250

```
2246 Если (this != &v)
2247   Вызывает std::swap (size_, v.size_)
2248   Вызывает std::swap (value_, v.value_)
```

<a id="sym-1713968"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2252 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(scalar_vector & v1,scalar_vector & v2)
```

AST · строки 2252–2254

```
2253 Вызывает v1.swap (v2)
```

<a id="sym-1713969"></a>

## boost::numeric::ublas::scalar_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2271 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::scalar_vector::find(size_type i) const
```

AST · строки 2271–2273

```
2272 Возвращает const_iterator (*this, i)
```

<a id="sym-1713970"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2288 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_vector::const_iterator::const_iterator()
```

AST · строки 2288–2289

```
2288 Инициализирует — : container_const_reference<scalar_vector> (), it_ ()
2289 Пустое тело функции.
```

<a id="sym-1713971"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2291 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_vector::const_iterator::const_iterator(const scalar_vector & v,const const_subiterator_type & it)
```

AST · строки 2291–2292

```
2291 Инициализирует — : container_const_reference<scalar_vector> (v), it_ (it)
2292 Пустое тело функции.
```

<a id="sym-1713972"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2296 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::scalar_vector::const_iterator::operator ++()
```

Границы Ctags · строки 2296–2299

```
2297 Операция — ++ it_
2298 Возвращает *this
```

<a id="sym-1713973"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2301 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::scalar_vector::const_iterator::operator --()
```

Границы Ctags · строки 2301–2304

```
2302 Операция — -- it_
2303 Возвращает *this
```

<a id="sym-1713974"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2306 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::scalar_vector::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 2306–2309

```
2307 Обновляет it_ операцией += с n
2308 Возвращает *this
```

<a id="sym-1713975"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2311 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::scalar_vector::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 2311–2314

```
2312 Обновляет it_ операцией -= с n
2313 Возвращает *this
```

<a id="sym-1713976"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2316 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::scalar_vector::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 2316–2319

```
2317 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2318 Возвращает it_ - it.it_
```

<a id="sym-1713977"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2323 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_vector::const_iterator::operator *() const
```

AST · строки 2323–2326

```
2324 Вызывает BOOST_UBLAS_CHECK (it_ < (*this) ().size (), bad_index ())
2325 Возвращает (*this) () (index ())
```

<a id="sym-1713978"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2328 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_vector::const_iterator::operator [] (difference_type n) const
```

AST · строки 2328–2330

```
2329 Возвращает *(*this + n)
```

<a id="sym-1713979"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2334 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_vector::const_iterator::index() const
```

AST · строки 2334–2337

```
2335 Вызывает BOOST_UBLAS_CHECK (it_ < (*this) ().size (), bad_index ())
2336 Возвращает it_
```

<a id="sym-1713980"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2341 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::scalar_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 2341–2345

```
2342 Вызывает container_const_reference<scalar_vector>::assign (&it ())
2343 Записывает в it_ значение it.it_
2344 Возвращает *this
```

<a id="sym-1713981"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2349 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 2349–2352

```
2350 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2351 Возвращает it_ == it.it_
```

<a id="sym-1713982"></a>

## boost::numeric::ublas::scalar_vector::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2354 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_vector::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 2354–2357

```
2355 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2356 Возвращает it_ < it.it_
```

<a id="sym-1713983"></a>

## boost::numeric::ublas::scalar_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2367 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::scalar_vector::begin() const
```

AST · строки 2367–2369

```
2368 Возвращает find (0)
```

<a id="sym-1713984"></a>

## boost::numeric::ublas::scalar_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2371 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::scalar_vector::cbegin() const
```

AST · строки 2371–2373

```
2372 Возвращает begin ()
```

<a id="sym-1713985"></a>

## boost::numeric::ublas::scalar_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2375 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::scalar_vector::end() const
```

AST · строки 2375–2377

```
2376 Возвращает find (size_)
```

<a id="sym-1713986"></a>

## boost::numeric::ublas::scalar_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2379 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::scalar_vector::cend() const
```

AST · строки 2379–2381

```
2380 Возвращает end ()
```

<a id="sym-1713987"></a>

## boost::numeric::ublas::scalar_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2387 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::scalar_vector::rbegin() const
```

AST · строки 2387–2389

```
2388 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1713988"></a>

## boost::numeric::ublas::scalar_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2391 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::scalar_vector::crbegin() const
```

AST · строки 2391–2393

```
2392 Возвращает rbegin ()
```

<a id="sym-1713989"></a>

## boost::numeric::ublas::scalar_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2395 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::scalar_vector::rend() const
```

AST · строки 2395–2397

```
2396 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1713990"></a>

## boost::numeric::ublas::scalar_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2399 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::scalar_vector::crend() const
```

AST · строки 2399–2401

```
2400 Возвращает rend ()
```

<a id="sym-1713991"></a>

## boost::numeric::ublas::scalar_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2405 · function

```
void boost::numeric::ublas::scalar_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 2405–2412

```
2406 Объявляет — serialization::collection_size_type s (size_);
2407 Операция — ar & serialization::make_nvp("size",s)
2408 Если (Archive::is_loading::value)
2409   Записывает в size_ значение s
2411 Операция — ar & serialization::make_nvp("value", value_)
```

<a id="sym-1713992"></a>

## boost::numeric::ublas::c_vector::c_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2448 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::c_vector()
```

AST · строки 2448–2449

```
2448 Инициализирует — : size_ (N)
2449 Пустое тело функции.
```

<a id="sym-1713993"></a>

## boost::numeric::ublas::c_vector::c_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2451 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::c_vector(size_type size)
```

AST · строки 2451–2455

```
2451 Инициализирует — : size_ (size)
2453 Если (size_ > N)
2454   Вызывает bad_size ().raise ()
```

<a id="sym-1713994"></a>

## boost::numeric::ublas::c_vector::c_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2457 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::c_vector(const c_vector & v)
```

AST · строки 2457–2462

```
2457 Инициализирует — : size_ (v.size_)
2459 Если (size_ > N)
2460   Вызывает bad_size ().raise ()
2461 Вызывает assign(v)
```

<a id="sym-1713995"></a>

## boost::numeric::ublas::c_vector::c_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2465 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::c_vector(const vector_expression<AE> & ae)
```

AST · строки 2465–2470

```
2465 Инициализирует — : size_ (ae ().size ())
2467 Если (size_ > N)
2468   Вызывает bad_size ().raise ()
2469 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1713996"></a>

## boost::numeric::ublas::c_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2474 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_vector::size() const
```

AST · строки 2474–2476

```
2475 Возвращает size_
```

<a id="sym-1713997"></a>

## boost::numeric::ublas::c_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2478 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::c_vector::data() const
```

AST · строки 2478–2480

```
2479 Возвращает data_
```

<a id="sym-1713998"></a>

## boost::numeric::ublas::c_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2482 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::c_vector::data()
```

AST · строки 2482–2484

```
2483 Возвращает data_
```

<a id="sym-1713999"></a>

## boost::numeric::ublas::c_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2488 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_vector::resize(size_type size,bool=true)
```

AST · строки 2488–2492

```
2489 Если (size > N)
2490   Вызывает bad_size ().raise ()
2491 Записывает в size_ значение size
```

<a id="sym-1714000"></a>

## boost::numeric::ublas::c_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2496 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::c_vector::find_element(size_type i)
```

AST · строки 2496–2498

```
2497 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

