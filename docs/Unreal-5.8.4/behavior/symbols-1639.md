# Записи 1638001–1639000

[По модулям](README.md) · [Предыдущий том](symbols-1638.md) · [Следующий том](symbols-1640.md)

<a id="sym-1638001"></a>

## boost::pseudo_sentry::~pseudo_sentry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1829 · function

```
boost::pseudo_sentry::~pseudo_sentry()
```

Передаёт управление m_r.isfx без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1829–1829

```
1829 Вызывает m_r.isfx()
```

<a id="sym-1638002"></a>

## boost::pseudo_sentry::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1830 · function

```
boost::pseudo_sentry::operator bool() const
```

Границы Ctags · строки 1830–1830

```
1830 Возвращает m_ok
```

<a id="sym-1638003"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1835 · function

```
std::istream & boost::operator >>(std::istream & is,dynamic_bitset<Block,Alloc> & b)
```

AST с фрагментами · строки 1835–1888

```
1844 Операция — typedef dynamic_bitset<Block, Alloc> bitset_type;
1845 Операция — typedef typename bitset_type::size_type size_type;
1847 Объявляет — std::ios::iostate err = std::ios::goodbit;
1848 Объявляет — pseudo_sentry cerberos(is);
1849 Если (cerberos)
1851   Вызывает b.clear()
1853   Объявляет — const std::streamsize w = is.width();
1854   Объявляет — const size_type limit = w > 0 && static_cast<size_type>(w) < b.max_size() ? static_cast<size_type>(w) : b.max_size();
1856   Объявляет — typename bitset_type::bit_appender appender(b);
1857   Объявляет — std::streambuf * buf = is.rdbuf();
1858   Цикл — for(int c = buf->sgetc(); appender.get_count() < limit; c = buf->snextc() )
1860     Если (c == EOF)
1861       Обновляет err операцией |= с std::ios::eofbit
1862       Выходит из ближайшего цикла или switch — break;
1864     Иначе
1864       Если (char(c) != '0' && char(c) != '1')
1865         Выходит из ближайшего цикла или switch — break;
1867       Иначе
1868         Операция — BOOST_TRY { appender.do_append(char(c) == '1')
1871     Вложенное определение — BOOST_CATCH(...) {
1875     Операция — BOOST_CATCH_END
```

<a id="sym-1638004"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1894 · function

```
std::basic_istream<Ch,Tr> & boost::operator >>(std::basic_istream<Ch,Tr> & is,dynamic_bitset<Block,Alloc> & b)
```

AST с фрагментами · строки 1894–1966

```
1897 Объявляет — using namespace std;
1899 Операция — typedef dynamic_bitset<Block, Alloc> bitset_type;
1900 Операция — typedef typename bitset_type::size_type size_type;
1902 Объявляет — const streamsize w = is.width();
1903 Объявляет — const size_type limit = 0 < w && static_cast<size_type>(w) < b.max_size()? static_cast<size_type>(w) : b.max_size();
1906 Объявляет — ios_base::iostate err = ios_base::goodbit;
1907 Объявляет — typename basic_istream<Ch, Tr>::sentry cerberos(is);
1908 Если (cerberos)
1911   Вызывает BOOST_DYNAMIC_BITSET_CTYPE_FACET(Ch, fac, is.getloc())
1912   Объявляет — const Ch zero = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '0');
1913   Объявляет — const Ch one = BOOST_DYNAMIC_BITSET_WIDEN_CHAR(fac, '1');
1915   Вызывает b.clear()
1916   Операция — BOOST_TRY { typename bitset_type::bit_appender appender(b); basic_streambuf <Ch, Tr> * buf = is.rdbuf()
1919   Объявляет — typename Tr::int_type c = buf->sgetc();
1920   Цикл — for( ; appender.get_count() < limit; c = buf->snextc() )
1922     Если (Tr::eq_int_type(Tr::eof(), c))
1923       Обновляет err операцией |= с ios_base::eofbit
1924       Выходит из ближайшего цикла или switch — break;
1926     Иначе
1927       Объявляет — const Ch to_c = Tr::to_char_type(c);
1928       Объявляет — const bool is_one = Tr::eq(to_c, one);
1930       Если (!is_one && !Tr::eq(to_c, zero))
1931         Выходит из ближайшего цикла или switch — break;
1933       Вызывает appender.do_append(is_one)
1939 Вложенное определение — BOOST_CATCH (...) {
1948 Вложенное определение — BOOST_CATCH(...) { rethrow = true; }
1949 Объявляет — BOOST_CATCH_END if (rethrow)
1952 Операция — BOOST_RETHROW
```

<a id="sym-1638005"></a>

## boost::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1977 · function

```
dynamic_bitset<Block,Allocator> boost::operator &(const dynamic_bitset<Block,Allocator> & x,const dynamic_bitset<Block,Allocator> & y)
```

AST · строки 1977–1982

```
1980 Объявляет — dynamic_bitset<Block, Allocator> b(x);
1981 Возвращает b &= y
```

<a id="sym-1638006"></a>

## boost::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1986 · function

```
dynamic_bitset<Block,Allocator> boost::operator |(const dynamic_bitset<Block,Allocator> & x,const dynamic_bitset<Block,Allocator> & y)
```

AST · строки 1986–1991

```
1989 Объявляет — dynamic_bitset<Block, Allocator> b(x);
1990 Возвращает b |= y
```

<a id="sym-1638007"></a>

## boost::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 1995 · function

```
dynamic_bitset<Block,Allocator> boost::operator ^(const dynamic_bitset<Block,Allocator> & x,const dynamic_bitset<Block,Allocator> & y)
```

AST · строки 1995–2000

```
1998 Объявляет — dynamic_bitset<Block, Allocator> b(x);
1999 Возвращает b ^= y
```

<a id="sym-1638008"></a>

## boost::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2004 · function

```
dynamic_bitset<Block,Allocator> boost::operator -(const dynamic_bitset<Block,Allocator> & x,const dynamic_bitset<Block,Allocator> & y)
```

AST · строки 2004–2009

```
2007 Объявляет — dynamic_bitset<Block, Allocator> b(x);
2008 Возвращает b -= y
```

<a id="sym-1638009"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2016 · function

```
void boost::swap(dynamic_bitset<Block,Allocator> & left,dynamic_bitset<Block,Allocator> & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 2016–2020

```
2019 Вызывает left.swap(right)
```

<a id="sym-1638010"></a>

## boost::dynamic_bitset::calc_num_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2029 · function

```
dynamic_bitset<Block,Allocator>::size_type boost::dynamic_bitset::calc_num_blocks(size_type num_bits)
```

AST · строки 2029–2033

```
2031 Возвращает num_bits / bits_per_block + static_cast<size_type>( num_bits % bits_per_block != 0 )
```

<a id="sym-1638011"></a>

## boost::dynamic_bitset::m_highest_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2038 · function

```
Block & boost::dynamic_bitset::m_highest_block()
```

Границы Ctags · строки 2038–2042

```
2040 Возвращает const_cast<Block &> (static_cast<const dynamic_bitset *>(this)->m_highest_block())
```

<a id="sym-1638012"></a>

## boost::dynamic_bitset::m_highest_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2047 · function

```
const Block & boost::dynamic_bitset::m_highest_block() const
```

Границы Ctags · строки 2047–2051

```
2049 Вызывает assert(size() > 0 && num_blocks() > 0)
2050 Возвращает m_bits.back()
```

<a id="sym-1638013"></a>

## boost::dynamic_bitset::range_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2054 · function

```
dynamic_bitset<Block,Allocator> & boost::dynamic_bitset::range_operation(size_type pos,size_type len,Block (* partial_block_operation)(Block,size_type,size_type),Block (* full_block_operation)(Block))
```

Границы Ctags · строки 2054–2109

```
2059 Вызывает assert(pos + len <= m_num_bits)
2062 Если (!len)
2063   Возвращает *this
2068 Вызывает assert(pos + len >= len)
2071 Объявляет — const size_type first_block = block_index(pos);
2072 Объявляет — const size_type last_block = block_index(pos + len - 1);
2074 Объявляет — const size_type first_bit_index = bit_index(pos);
2075 Объявляет — const size_type last_bit_index = bit_index(pos + len - 1);
2077 Если (first_block == last_block)
2079   Записывает в m_bits[first_block] значение partial_block_operation(m_bits[first_block], first_bit_index, last_bit_index)
2081 Иначе
2083   Объявляет — const size_type first_block_shift = bit_index(pos) ? 1 : 0;
2084   Объявляет — const size_type last_block_shift = (bit_index(pos + len - 1) == bits_per_block - 1) ? 0 : 1;
2088   Объявляет — const size_type first_full_block = first_block + first_block_shift;
2089   Объявляет — const size_type last_full_block = last_block - last_block_shift;
2091   Цикл — for (size_type i = first_full_block; i <= last_full_block; ++i)
2092     Записывает в m_bits[i] значение full_block_operation(m_bits[i])
2096   Если (first_block_shift)
2097     Записывает в m_bits[first_block] значение partial_block_operation(m_bits[first_block], first_bit_index, bits_per_block - 1)
2102   Если (last_block_shift)
2103     Записывает в m_bits[last_block] значение partial_block_operation(m_bits[last_block], 0, last_bit_index)
2108 Возвращает *this
```

<a id="sym-1638014"></a>

## boost::dynamic_bitset::m_zero_unused_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2117 · function

```
void boost::dynamic_bitset::m_zero_unused_bits()
```

AST · строки 2117–2126

```
2119 Вызывает assert (num_blocks() == calc_num_blocks(m_num_bits))
2122 Объявляет — const block_width_type extra_bits = count_extra_bits();
2124 Если (extra_bits != 0)
2125   Обновляет m_highest_block() операцией &= с (Block(1) << extra_bits) - 1
```

<a id="sym-1638015"></a>

## boost::dynamic_bitset::m_check_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2130 · function

```
bool boost::dynamic_bitset::m_check_invariants() const
```

AST · строки 2130–2143

```
2132 Объявляет — const block_width_type extra_bits = count_extra_bits();
2133 Если (extra_bits > 0)
2134   Объявляет — const block_type mask = detail::dynamic_bitset_impl::max_limit<Block>::value << extra_bits;
2135   Если ((m_highest_block() & mask) != 0)
2136     Возвращает false
2138 Если (m_bits.size() > m_bits.capacity() || num_blocks() != calc_num_blocks(size()))
2139   Возвращает false
2141 Возвращает true
```

<a id="sym-1638016"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/dynamic_bitset.hpp, строка 2160 · function

```
result_type std::hash::operator ()(const argument_type & a) const
```

AST · строки 2160–2164

```
2162 Объявляет — boost::hash<argument_type> hasher;
2163 Возвращает hasher(a)
```

<a id="sym-1638017"></a>

## boost::dynamic_bitset::serialize_impl::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/serialization.hpp, строка 25 · function

```
void boost::dynamic_bitset::serialize_impl::serialize(Ar & ar,dynamic_bitset<Block,Allocator> & bs,unsigned)
```

AST · строки 25–28

```
26 Операция — ar & boost::make_nvp("m_num_bits", bs.m_num_bits) & boost::make_nvp("m_bits", bs.m_bits)
```

<a id="sym-1638018"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/dynamic_bitset/serialization.hpp, строка 38 · function

```
void boost::serialization::serialize(Ar & ar,dynamic_bitset<Block,Allocator> & bs,unsigned version)
```

AST · строки 38–40

```
39 Вызывает dynamic_bitset<Block, Allocator>::serialize_impl::serialize(ar, bs, version)
```

<a id="sym-1638019"></a>

## boost::endian::endian_arithmetic::endian_arithmetic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 187 · prototype

```
boost::endian::endian_arithmetic::endian_arithmetic()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638020"></a>

## boost::endian::endian_arithmetic::endian_arithmetic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 189 · function

```
BOOST_ENDIAN_EXPLICIT_OPT boost::endian::endian_arithmetic::endian_arithmetic(T val)
```

Границы Ctags · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-1638021"></a>

## boost::endian::endian_arithmetic::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 195 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator =(T val)
```

Границы Ctags · строки 195–199

```
197 Записывает в buf_ значение val
198 Возвращает *this
```

<a id="sym-1638022"></a>

## boost::endian::endian_arithmetic::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 201 · function

```
value_type boost::endian::endian_arithmetic::value() const
```

Возвращает результат buf_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201–204

```
203 Возвращает buf_.value()
```

<a id="sym-1638023"></a>

## boost::endian::endian_arithmetic::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 206 · function

```
unsigned char const * boost::endian::endian_arithmetic::data() const
```

Возвращает результат buf_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает buf_.data()
```

<a id="sym-1638024"></a>

## boost::endian::endian_arithmetic::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 211 · function

```
unsigned char * boost::endian::endian_arithmetic::data()
```

Возвращает результат buf_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает buf_.data()
```

<a id="sym-1638025"></a>

## boost::endian::endian_arithmetic::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 216 · function

```
boost::endian::endian_arithmetic::operator value_type() const
```

Возвращает результат this->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–219

```
218 Возвращает this->value()
```

<a id="sym-1638026"></a>

## boost::endian::endian_arithmetic::operator buffer_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 221 · function

```
boost::endian::endian_arithmetic::operator buffer_type&()
```

Границы Ctags · строки 221–224

```
223 Возвращает buf_
```

<a id="sym-1638027"></a>

## boost::endian::endian_arithmetic::operator buffer_type const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 226 · function

```
boost::endian::endian_arithmetic::operator buffer_type const&()
```

Границы Ctags · строки 226–229

```
228 Возвращает buf_
```

<a id="sym-1638028"></a>

## boost::endian::endian_arithmetic::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 233 · function

```
T boost::endian::endian_arithmetic::operator +() const
```

Возвращает результат this->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает this->value()
```

<a id="sym-1638029"></a>

## boost::endian::endian_arithmetic::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 238 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator +=(T y)
```

Границы Ctags · строки 238–242

```
240 Записывает в *this значение static_cast<T>( this->value() + y )
241 Возвращает *this
```

<a id="sym-1638030"></a>

## boost::endian::endian_arithmetic::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 244 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator -=(T y)
```

Границы Ctags · строки 244–248

```
246 Записывает в *this значение static_cast<T>( this->value() - y )
247 Возвращает *this
```

<a id="sym-1638031"></a>

## boost::endian::endian_arithmetic::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 250 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator *=(T y)
```

Границы Ctags · строки 250–254

```
252 Записывает в *this значение static_cast<T>( this->value() * y )
253 Возвращает *this
```

<a id="sym-1638032"></a>

## boost::endian::endian_arithmetic::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 256 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator /=(T y)
```

Границы Ctags · строки 256–260

```
258 Записывает в *this значение static_cast<T>( this->value() / y )
259 Возвращает *this
```

<a id="sym-1638033"></a>

## boost::endian::endian_arithmetic::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 262 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator %=(T y)
```

Границы Ctags · строки 262–266

```
264 Записывает в *this значение static_cast<T>( this->value() % y )
265 Возвращает *this
```

<a id="sym-1638034"></a>

## boost::endian::endian_arithmetic::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 268 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator &=(T y)
```

Границы Ctags · строки 268–272

```
270 Записывает в *this значение static_cast<T>( this->value() & y )
271 Возвращает *this
```

<a id="sym-1638035"></a>

## boost::endian::endian_arithmetic::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 274 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator |=(T y)
```

Границы Ctags · строки 274–278

```
276 Записывает в *this значение static_cast<T>( this->value() | y )
277 Возвращает *this
```

<a id="sym-1638036"></a>

## boost::endian::endian_arithmetic::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 280 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator ^=(T y)
```

Границы Ctags · строки 280–284

```
282 Записывает в *this значение static_cast<T>( this->value() ^ y )
283 Возвращает *this
```

<a id="sym-1638037"></a>

## boost::endian::endian_arithmetic::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 286 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator <<=(T y)
```

Границы Ctags · строки 286–290

```
288 Записывает в *this значение static_cast<T>( this->value() << y )
289 Возвращает *this
```

<a id="sym-1638038"></a>

## boost::endian::endian_arithmetic::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 292 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator >>=(T y)
```

Границы Ctags · строки 292–296

```
294 Записывает в *this значение static_cast<T>( this->value() >> y )
295 Возвращает *this
```

<a id="sym-1638039"></a>

## boost::endian::endian_arithmetic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 298 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator ++()
```

Границы Ctags · строки 298–302

```
300 Обновляет *this операцией += с 1
301 Возвращает *this
```

<a id="sym-1638040"></a>

## boost::endian::endian_arithmetic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 304 · function

```
endian_arithmetic & boost::endian::endian_arithmetic::operator --()
```

Границы Ctags · строки 304–308

```
306 Обновляет *this операцией -= с 1
307 Возвращает *this
```

<a id="sym-1638041"></a>

## boost::endian::endian_arithmetic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 310 · function

```
endian_arithmetic boost::endian::endian_arithmetic::operator ++(int)
```

AST · строки 310–315

```
312 Объявляет — endian_arithmetic tmp( *this );
313 Обновляет *this операцией += с 1
314 Возвращает tmp
```

<a id="sym-1638042"></a>

## boost::endian::endian_arithmetic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 317 · function

```
endian_arithmetic boost::endian::endian_arithmetic::operator --(int)
```

AST · строки 317–322

```
319 Объявляет — endian_arithmetic tmp( *this );
320 Обновляет *this операцией -= с 1
321 Возвращает tmp
```

<a id="sym-1638043"></a>

## boost::endian::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 326 · function

```
std::basic_ostream<Ch,Tr> & boost::endian::operator <<(std::basic_ostream<Ch,Tr> & os,endian_arithmetic const & x)
```

AST · строки 326–329

```
328 Возвращает os << x.value()
```

<a id="sym-1638044"></a>

## boost::endian::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/arithmetic.hpp, строка 333 · function

```
std::basic_istream<Ch,Tr> & boost::endian::operator >>(std::basic_istream<Ch,Tr> & is,endian_arithmetic & x)
```

AST · строки 333–343

```
335 Объявляет — T i;
337 Если ( is >> i )
339   Записывает в x значение i
342 Возвращает is
```

<a id="sym-1638045"></a>

## boost::endian::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 170 · function

```
std::basic_ostream<charT,traits> & boost::endian::operator <<(std::basic_ostream<charT,traits> & os,const endian_buffer<Order,T,n_bits,A> & x)
```

AST · строки 170–174

```
173 Возвращает os << x.value()
```

<a id="sym-1638046"></a>

## boost::endian::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 180 · function

```
std::basic_istream<charT,traits> & boost::endian::operator >>(std::basic_istream<charT,traits> & is,endian_buffer<Order,T,n_bits,A> & x)
```

AST · строки 180–187

```
183 Объявляет — T i;
184 Если (is >> i)
185   Записывает в x значение i
186 Возвращает is
```

<a id="sym-1638047"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 222 · prototype

```
boost::endian::endian_buffer::endian_buffer()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638048"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 224 · function

```
boost::endian::endian_buffer::endian_buffer(T val)
```

AST · строки 224–227

```
226 Вызывает boost::endian::endian_store<T, n_bits / 8, Order>( value_, val )
```

<a id="sym-1638049"></a>

## boost::endian::endian_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 231 · function

```
endian_buffer & boost::endian::endian_buffer::operator =(T val)
```

Границы Ctags · строки 231–235

```
233 Вызывает boost::endian::endian_store<T, n_bits / 8, Order>( value_, val )
234 Возвращает *this
```

<a id="sym-1638050"></a>

## boost::endian::endian_buffer::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 237 · function

```
value_type boost::endian::endian_buffer::value() const
```

Границы Ctags · строки 237–240

```
239 Возвращает boost::endian::endian_load<T, n_bits / 8, Order>( value_ )
```

<a id="sym-1638051"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 242 · function

```
unsigned char const * boost::endian::endian_buffer::data() const
```

Границы Ctags · строки 242–245

```
244 Возвращает value_
```

<a id="sym-1638052"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 247 · function

```
unsigned char * boost::endian::endian_buffer::data()
```

Границы Ctags · строки 247–250

```
249 Возвращает value_
```

<a id="sym-1638053"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 277 · prototype

```
boost::endian::endian_buffer::endian_buffer()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638054"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 279 · function

```
boost::endian::endian_buffer::endian_buffer(T val)
```

AST · строки 279–282

```
281 Вызывает boost::endian::endian_store<T, n_bits / 8, Order>( value_, val )
```

<a id="sym-1638055"></a>

## boost::endian::endian_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 286 · function

```
endian_buffer & boost::endian::endian_buffer::operator =(T val)
```

Границы Ctags · строки 286–290

```
288 Вызывает boost::endian::endian_store<T, n_bits / 8, Order>( value_, val )
289 Возвращает *this
```

<a id="sym-1638056"></a>

## boost::endian::endian_buffer::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 292 · function

```
value_type boost::endian::endian_buffer::value() const
```

Границы Ctags · строки 292–295

```
294 Возвращает boost::endian::endian_load<T, n_bits / 8, Order>( value_ )
```

<a id="sym-1638057"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 297 · function

```
unsigned char const * boost::endian::endian_buffer::data() const
```

Границы Ctags · строки 297–300

```
299 Возвращает value_
```

<a id="sym-1638058"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 302 · function

```
unsigned char * boost::endian::endian_buffer::data()
```

Границы Ctags · строки 302–305

```
304 Возвращает value_
```

<a id="sym-1638059"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 326 · prototype

```
boost::endian::endian_buffer::endian_buffer()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638060"></a>

## boost::endian::endian_buffer::endian_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 328 · function

```
boost::endian::endian_buffer::endian_buffer(T val)
```

AST · строки 328–330

```
328 Инициализирует — : value_( val )
329 Пустое тело функции.
```

<a id="sym-1638061"></a>

## boost::endian::endian_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 334 · function

```
endian_buffer & boost::endian::endian_buffer::operator =(T val)
```

Границы Ctags · строки 334–338

```
336 Записывает в value_ значение val
337 Возвращает *this
```

<a id="sym-1638062"></a>

## boost::endian::endian_buffer::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 340 · function

```
value_type boost::endian::endian_buffer::value() const
```

Границы Ctags · строки 340–343

```
342 Возвращает value_
```

<a id="sym-1638063"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 345 · function

```
unsigned char const * boost::endian::endian_buffer::data() const
```

Границы Ctags · строки 345–348

```
347 Возвращает reinterpret_cast< unsigned char const* >( &value_ )
```

<a id="sym-1638064"></a>

## boost::endian::endian_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/buffers.hpp, строка 350 · function

```
unsigned char * boost::endian::endian_buffer::data()
```

Границы Ctags · строки 350–353

```
352 Возвращает reinterpret_cast< unsigned char* >( &value_ )
```

<a id="sym-1638065"></a>

## boost::endian::big_to_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 51 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::big_to_native(EndianReversible x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638077)

Комментарий исходника

```
reverse byte order unless native endianness is big
```

<a id="sym-1638066"></a>

## boost::endian::native_to_big

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 54 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::native_to_big(EndianReversible x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638078)

Комментарий исходника

```
Returns: x if native endian order is big, otherwise endian_reverse(x)
```

<a id="sym-1638067"></a>

## boost::endian::little_to_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 59 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::little_to_native(EndianReversible x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638079)

Комментарий исходника

```
reverse byte order unless native endianness is little
```

<a id="sym-1638068"></a>

## boost::endian::native_to_little

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 62 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::native_to_little(EndianReversible x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638080)

Комментарий исходника

```
Returns: x if native endian order is little, otherwise endian_reverse(x)
```

<a id="sym-1638069"></a>

## boost::endian::conditional_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 68 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::conditional_reverse(EndianReversible from)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638083)

<a id="sym-1638070"></a>

## boost::endian::conditional_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 76 · prototype

```
BOOST_CONSTEXPR EndianReversible boost::endian::conditional_reverse(EndianReversible from,order from_order,order to_order)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638084)

Комментарий исходника

```
runtime conditional reverse byte order
```

<a id="sym-1638071"></a>

## boost::endian::big_to_native_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 118 · prototype

```
void boost::endian::big_to_native_inplace(EndianReversibleInplace & x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638085)

Комментарий исходника

```
reverse in place unless native endianness is big
```

<a id="sym-1638072"></a>

## boost::endian::native_to_big_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 121 · prototype

```
void boost::endian::native_to_big_inplace(EndianReversibleInplace & x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638086)

Комментарий исходника

```
Effects: none if native byte-order is big, otherwise endian_reverse_inplace(x)
```

<a id="sym-1638073"></a>

## boost::endian::little_to_native_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 126 · prototype

```
void boost::endian::little_to_native_inplace(EndianReversibleInplace & x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638087)

Комментарий исходника

```
reverse in place unless native endianness is little
```

<a id="sym-1638074"></a>

## boost::endian::native_to_little_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 129 · prototype

```
void boost::endian::native_to_little_inplace(EndianReversibleInplace & x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638088)

Комментарий исходника

```
Effects: none if native byte-order is little, otherwise endian_reverse_inplace(x);
```

<a id="sym-1638075"></a>

## boost::endian::conditional_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 135 · prototype

```
void boost::endian::conditional_reverse_inplace(EndianReversibleInplace & x)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638091)

<a id="sym-1638076"></a>

## boost::endian::conditional_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 139 · prototype

```
void boost::endian::conditional_reverse_inplace(EndianReversibleInplace & x,order from_order,order to_order)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638092)

Комментарий исходника

```
runtime reverse in place
```

<a id="sym-1638077"></a>

## boost::endian::big_to_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 146 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::big_to_native(EndianReversible x)
```

AST · строки 146–149

```
148 Возвращает boost::endian::conditional_reverse<order::big, order::native>( x )
```

<a id="sym-1638078"></a>

## boost::endian::native_to_big

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 152 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::native_to_big(EndianReversible x)
```

AST · строки 152–155

```
154 Возвращает boost::endian::conditional_reverse<order::native, order::big>( x )
```

<a id="sym-1638079"></a>

## boost::endian::little_to_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 158 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::little_to_native(EndianReversible x)
```

AST · строки 158–161

```
160 Возвращает boost::endian::conditional_reverse<order::little, order::native>( x )
```

<a id="sym-1638080"></a>

## boost::endian::native_to_little

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 164 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::native_to_little(EndianReversible x)
```

AST · строки 164–167

```
166 Возвращает boost::endian::conditional_reverse<order::native, order::little>( x )
```

<a id="sym-1638081"></a>

## boost::endian::detail::conditional_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 173 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::detail::conditional_reverse_impl(EndianReversible x,std::true_type)
```

AST · строки 173–176

```
175 Возвращает x
```

<a id="sym-1638082"></a>

## boost::endian::detail::conditional_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 179 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::detail::conditional_reverse_impl(EndianReversible x,std::false_type)
```

Возвращает результат endian_reverse с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает endian_reverse( x )
```

<a id="sym-1638083"></a>

## boost::endian::conditional_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 188 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::conditional_reverse(EndianReversible x)
```

AST · строки 188–192

```
190 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_class<EndianReversible>::value || detail::is_endian_reversible<EndianReversible>::value )
191 Возвращает detail::conditional_reverse_impl( x, std::integral_constant<bool, From == To>() )
```

<a id="sym-1638084"></a>

## boost::endian::conditional_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 196 · function

```
BOOST_CONSTEXPR EndianReversible boost::endian::conditional_reverse(EndianReversible x,order from_order,order to_order)
```

AST · строки 196–201

```
199 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_class<EndianReversible>::value || detail::is_endian_reversible<EndianReversible>::value )
200 Возвращает from_order == to_order? x: endian_reverse( x )
```

<a id="sym-1638085"></a>

## boost::endian::big_to_native_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 208 · function

```
void boost::endian::big_to_native_inplace(EndianReversibleInplace & x)
```

AST · строки 208–211

```
210 Вызывает boost::endian::conditional_reverse_inplace<order::big, order::native>( x )
```

<a id="sym-1638086"></a>

## boost::endian::native_to_big_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 214 · function

```
void boost::endian::native_to_big_inplace(EndianReversibleInplace & x)
```

AST · строки 214–217

```
216 Вызывает boost::endian::conditional_reverse_inplace<order::native, order::big>( x )
```

<a id="sym-1638087"></a>

## boost::endian::little_to_native_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 220 · function

```
void boost::endian::little_to_native_inplace(EndianReversibleInplace & x)
```

AST · строки 220–223

```
222 Вызывает boost::endian::conditional_reverse_inplace<order::little, order::native>( x )
```

<a id="sym-1638088"></a>

## boost::endian::native_to_little_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 226 · function

```
void boost::endian::native_to_little_inplace(EndianReversibleInplace & x)
```

AST · строки 226–229

```
228 Вызывает boost::endian::conditional_reverse_inplace<order::native, order::little>( x )
```

<a id="sym-1638089"></a>

## boost::endian::detail::conditional_reverse_inplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 235 · function

```
void boost::endian::detail::conditional_reverse_inplace_impl(EndianReversibleInplace &,std::true_type)
```

AST · строки 235–237

```
236 Пустое тело функции.
```

<a id="sym-1638090"></a>

## boost::endian::detail::conditional_reverse_inplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 240 · function

```
void boost::endian::detail::conditional_reverse_inplace_impl(EndianReversibleInplace & x,std::false_type)
```

Передаёт управление endian_reverse_inplace с аргументами  x . Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает endian_reverse_inplace( x )
```

<a id="sym-1638091"></a>

## boost::endian::conditional_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 249 · function

```
void boost::endian::conditional_reverse_inplace(EndianReversibleInplace & x)
```

AST · строки 249–257

```
251 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_class<EndianReversibleInplace>::value || std::is_array<EndianReversibleInplace>::value || detail::is_endian_reversible_inplace<EndianReversibleInplace>::value )
256 Вызывает detail::conditional_reverse_inplace_impl( x, std::integral_constant<bool, From == To>() )
```

<a id="sym-1638092"></a>

## boost::endian::conditional_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 261 · function

```
void boost::endian::conditional_reverse_inplace(EndianReversibleInplace & x,order from_order,order to_order)
```

AST · строки 261–273

```
264 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_class<EndianReversibleInplace>::value || std::is_array<EndianReversibleInplace>::value || detail::is_endian_reversible_inplace<EndianReversibleInplace>::value )
269 Если ( from_order != to_order )
271   Вызывает endian_reverse_inplace( x )
```

<a id="sym-1638093"></a>

## boost::endian::load_little_s16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 279 · function

```
std::int16_t boost::endian::load_little_s16(unsigned char const * p)
```

AST · строки 279–282

```
281 Возвращает boost::endian::endian_load<std::int16_t, 2, order::little>( p )
```

<a id="sym-1638094"></a>

## boost::endian::load_little_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 284 · function

```
std::uint16_t boost::endian::load_little_u16(unsigned char const * p)
```

AST · строки 284–287

```
286 Возвращает boost::endian::endian_load<std::uint16_t, 2, order::little>( p )
```

<a id="sym-1638095"></a>

## boost::endian::load_big_s16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 289 · function

```
std::int16_t boost::endian::load_big_s16(unsigned char const * p)
```

AST · строки 289–292

```
291 Возвращает boost::endian::endian_load<std::int16_t, 2, order::big>( p )
```

<a id="sym-1638096"></a>

## boost::endian::load_big_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 294 · function

```
std::uint16_t boost::endian::load_big_u16(unsigned char const * p)
```

AST · строки 294–297

```
296 Возвращает boost::endian::endian_load<std::uint16_t, 2, order::big>( p )
```

<a id="sym-1638097"></a>

## boost::endian::load_little_s24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 301 · function

```
std::int32_t boost::endian::load_little_s24(unsigned char const * p)
```

AST · строки 301–304

```
303 Возвращает boost::endian::endian_load<std::int32_t, 3, order::little>( p )
```

<a id="sym-1638098"></a>

## boost::endian::load_little_u24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 306 · function

```
std::uint32_t boost::endian::load_little_u24(unsigned char const * p)
```

AST · строки 306–309

```
308 Возвращает boost::endian::endian_load<std::uint32_t, 3, order::little>( p )
```

<a id="sym-1638099"></a>

## boost::endian::load_big_s24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 311 · function

```
std::int32_t boost::endian::load_big_s24(unsigned char const * p)
```

AST · строки 311–314

```
313 Возвращает boost::endian::endian_load<std::int32_t, 3, order::big>( p )
```

<a id="sym-1638100"></a>

## boost::endian::load_big_u24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 316 · function

```
std::uint32_t boost::endian::load_big_u24(unsigned char const * p)
```

AST · строки 316–319

```
318 Возвращает boost::endian::endian_load<std::uint32_t, 3, order::big>( p )
```

<a id="sym-1638101"></a>

## boost::endian::load_little_s32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 323 · function

```
std::int32_t boost::endian::load_little_s32(unsigned char const * p)
```

AST · строки 323–326

```
325 Возвращает boost::endian::endian_load<std::int32_t, 4, order::little>( p )
```

<a id="sym-1638102"></a>

## boost::endian::load_little_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 328 · function

```
std::uint32_t boost::endian::load_little_u32(unsigned char const * p)
```

AST · строки 328–331

```
330 Возвращает boost::endian::endian_load<std::uint32_t, 4, order::little>( p )
```

<a id="sym-1638103"></a>

## boost::endian::load_big_s32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 333 · function

```
std::int32_t boost::endian::load_big_s32(unsigned char const * p)
```

AST · строки 333–336

```
335 Возвращает boost::endian::endian_load<std::int32_t, 4, order::big>( p )
```

<a id="sym-1638104"></a>

## boost::endian::load_big_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 338 · function

```
std::uint32_t boost::endian::load_big_u32(unsigned char const * p)
```

AST · строки 338–341

```
340 Возвращает boost::endian::endian_load<std::uint32_t, 4, order::big>( p )
```

<a id="sym-1638105"></a>

## boost::endian::load_little_s40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 345 · function

```
std::int64_t boost::endian::load_little_s40(unsigned char const * p)
```

AST · строки 345–348

```
347 Возвращает boost::endian::endian_load<std::int64_t, 5, order::little>( p )
```

<a id="sym-1638106"></a>

## boost::endian::load_little_u40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 350 · function

```
std::uint64_t boost::endian::load_little_u40(unsigned char const * p)
```

AST · строки 350–353

```
352 Возвращает boost::endian::endian_load<std::uint64_t, 5, order::little>( p )
```

<a id="sym-1638107"></a>

## boost::endian::load_big_s40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 355 · function

```
std::int64_t boost::endian::load_big_s40(unsigned char const * p)
```

AST · строки 355–358

```
357 Возвращает boost::endian::endian_load<std::int64_t, 5, order::big>( p )
```

<a id="sym-1638108"></a>

## boost::endian::load_big_u40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 360 · function

```
std::uint64_t boost::endian::load_big_u40(unsigned char const * p)
```

AST · строки 360–363

```
362 Возвращает boost::endian::endian_load<std::uint64_t, 5, order::big>( p )
```

<a id="sym-1638109"></a>

## boost::endian::load_little_s48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 367 · function

```
std::int64_t boost::endian::load_little_s48(unsigned char const * p)
```

AST · строки 367–370

```
369 Возвращает boost::endian::endian_load<std::int64_t, 6, order::little>( p )
```

<a id="sym-1638110"></a>

## boost::endian::load_little_u48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 372 · function

```
std::uint64_t boost::endian::load_little_u48(unsigned char const * p)
```

AST · строки 372–375

```
374 Возвращает boost::endian::endian_load<std::uint64_t, 6, order::little>( p )
```

<a id="sym-1638111"></a>

## boost::endian::load_big_s48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 377 · function

```
std::int64_t boost::endian::load_big_s48(unsigned char const * p)
```

AST · строки 377–380

```
379 Возвращает boost::endian::endian_load<std::int64_t, 6, order::big>( p )
```

<a id="sym-1638112"></a>

## boost::endian::load_big_u48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 382 · function

```
std::uint64_t boost::endian::load_big_u48(unsigned char const * p)
```

AST · строки 382–385

```
384 Возвращает boost::endian::endian_load<std::uint64_t, 6, order::big>( p )
```

<a id="sym-1638113"></a>

## boost::endian::load_little_s56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 389 · function

```
std::int64_t boost::endian::load_little_s56(unsigned char const * p)
```

AST · строки 389–392

```
391 Возвращает boost::endian::endian_load<std::int64_t, 7, order::little>( p )
```

<a id="sym-1638114"></a>

## boost::endian::load_little_u56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 394 · function

```
std::uint64_t boost::endian::load_little_u56(unsigned char const * p)
```

AST · строки 394–397

```
396 Возвращает boost::endian::endian_load<std::uint64_t, 7, order::little>( p )
```

<a id="sym-1638115"></a>

## boost::endian::load_big_s56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 399 · function

```
std::int64_t boost::endian::load_big_s56(unsigned char const * p)
```

AST · строки 399–402

```
401 Возвращает boost::endian::endian_load<std::int64_t, 7, order::big>( p )
```

<a id="sym-1638116"></a>

## boost::endian::load_big_u56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 404 · function

```
std::uint64_t boost::endian::load_big_u56(unsigned char const * p)
```

AST · строки 404–407

```
406 Возвращает boost::endian::endian_load<std::uint64_t, 7, order::big>( p )
```

<a id="sym-1638117"></a>

## boost::endian::load_little_s64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 411 · function

```
std::int64_t boost::endian::load_little_s64(unsigned char const * p)
```

AST · строки 411–414

```
413 Возвращает boost::endian::endian_load<std::int64_t, 8, order::little>( p )
```

<a id="sym-1638118"></a>

## boost::endian::load_little_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 416 · function

```
std::uint64_t boost::endian::load_little_u64(unsigned char const * p)
```

AST · строки 416–419

```
418 Возвращает boost::endian::endian_load<std::uint64_t, 8, order::little>( p )
```

<a id="sym-1638119"></a>

## boost::endian::load_big_s64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 421 · function

```
std::int64_t boost::endian::load_big_s64(unsigned char const * p)
```

AST · строки 421–424

```
423 Возвращает boost::endian::endian_load<std::int64_t, 8, order::big>( p )
```

<a id="sym-1638120"></a>

## boost::endian::load_big_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 426 · function

```
std::uint64_t boost::endian::load_big_u64(unsigned char const * p)
```

AST · строки 426–429

```
428 Возвращает boost::endian::endian_load<std::uint64_t, 8, order::big>( p )
```

<a id="sym-1638121"></a>

## boost::endian::store_little_s16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 433 · function

```
void boost::endian::store_little_s16(unsigned char * p,std::int16_t v)
```

AST · строки 433–436

```
435 Вызывает boost::endian::endian_store<std::int16_t, 2, order::little>( p, v )
```

<a id="sym-1638122"></a>

## boost::endian::store_little_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 438 · function

```
void boost::endian::store_little_u16(unsigned char * p,std::uint16_t v)
```

AST · строки 438–441

```
440 Вызывает boost::endian::endian_store<std::uint16_t, 2, order::little>( p, v )
```

<a id="sym-1638123"></a>

## boost::endian::store_big_s16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 443 · function

```
void boost::endian::store_big_s16(unsigned char * p,std::int16_t v)
```

AST · строки 443–446

```
445 Вызывает boost::endian::endian_store<std::int16_t, 2, order::big>( p, v )
```

<a id="sym-1638124"></a>

## boost::endian::store_big_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 448 · function

```
void boost::endian::store_big_u16(unsigned char * p,std::uint16_t v)
```

AST · строки 448–451

```
450 Вызывает boost::endian::endian_store<std::uint16_t, 2, order::big>( p, v )
```

<a id="sym-1638125"></a>

## boost::endian::store_little_s24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 455 · function

```
void boost::endian::store_little_s24(unsigned char * p,std::int32_t v)
```

AST · строки 455–458

```
457 Вызывает boost::endian::endian_store<std::int32_t, 3, order::little>( p, v )
```

<a id="sym-1638126"></a>

## boost::endian::store_little_u24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 460 · function

```
void boost::endian::store_little_u24(unsigned char * p,std::uint32_t v)
```

AST · строки 460–463

```
462 Вызывает boost::endian::endian_store<std::uint32_t, 3, order::little>( p, v )
```

<a id="sym-1638127"></a>

## boost::endian::store_big_s24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 465 · function

```
void boost::endian::store_big_s24(unsigned char * p,std::int32_t v)
```

AST · строки 465–468

```
467 Вызывает boost::endian::endian_store<std::int32_t, 3, order::big>( p, v )
```

<a id="sym-1638128"></a>

## boost::endian::store_big_u24

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 470 · function

```
void boost::endian::store_big_u24(unsigned char * p,std::uint32_t v)
```

AST · строки 470–473

```
472 Вызывает boost::endian::endian_store<std::uint32_t, 3, order::big>( p, v )
```

<a id="sym-1638129"></a>

## boost::endian::store_little_s32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 477 · function

```
void boost::endian::store_little_s32(unsigned char * p,std::int32_t v)
```

AST · строки 477–480

```
479 Вызывает boost::endian::endian_store<std::int32_t, 4, order::little>( p, v )
```

<a id="sym-1638130"></a>

## boost::endian::store_little_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 482 · function

```
void boost::endian::store_little_u32(unsigned char * p,std::uint32_t v)
```

AST · строки 482–485

```
484 Вызывает boost::endian::endian_store<std::uint32_t, 4, order::little>( p, v )
```

<a id="sym-1638131"></a>

## boost::endian::store_big_s32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 487 · function

```
void boost::endian::store_big_s32(unsigned char * p,std::int32_t v)
```

AST · строки 487–490

```
489 Вызывает boost::endian::endian_store<std::int32_t, 4, order::big>( p, v )
```

<a id="sym-1638132"></a>

## boost::endian::store_big_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 492 · function

```
void boost::endian::store_big_u32(unsigned char * p,std::uint32_t v)
```

AST · строки 492–495

```
494 Вызывает boost::endian::endian_store<std::uint32_t, 4, order::big>( p, v )
```

<a id="sym-1638133"></a>

## boost::endian::store_little_s40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 499 · function

```
void boost::endian::store_little_s40(unsigned char * p,std::int64_t v)
```

AST · строки 499–502

```
501 Вызывает boost::endian::endian_store<std::int64_t, 5, order::little>( p, v )
```

<a id="sym-1638134"></a>

## boost::endian::store_little_u40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 504 · function

```
void boost::endian::store_little_u40(unsigned char * p,std::uint64_t v)
```

AST · строки 504–507

```
506 Вызывает boost::endian::endian_store<std::uint64_t, 5, order::little>( p, v )
```

<a id="sym-1638135"></a>

## boost::endian::store_big_s40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 509 · function

```
void boost::endian::store_big_s40(unsigned char * p,std::int64_t v)
```

AST · строки 509–512

```
511 Вызывает boost::endian::endian_store<std::int64_t, 5, order::big>( p, v )
```

<a id="sym-1638136"></a>

## boost::endian::store_big_u40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 514 · function

```
void boost::endian::store_big_u40(unsigned char * p,std::uint64_t v)
```

AST · строки 514–517

```
516 Вызывает boost::endian::endian_store<std::uint64_t, 5, order::big>( p, v )
```

<a id="sym-1638137"></a>

## boost::endian::store_little_s48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 521 · function

```
void boost::endian::store_little_s48(unsigned char * p,std::int64_t v)
```

AST · строки 521–524

```
523 Вызывает boost::endian::endian_store<std::int64_t, 6, order::little>( p, v )
```

<a id="sym-1638138"></a>

## boost::endian::store_little_u48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 526 · function

```
void boost::endian::store_little_u48(unsigned char * p,std::uint64_t v)
```

AST · строки 526–529

```
528 Вызывает boost::endian::endian_store<std::uint64_t, 6, order::little>( p, v )
```

<a id="sym-1638139"></a>

## boost::endian::store_big_s48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 531 · function

```
void boost::endian::store_big_s48(unsigned char * p,std::int64_t v)
```

AST · строки 531–534

```
533 Вызывает boost::endian::endian_store<std::int64_t, 6, order::big>( p, v )
```

<a id="sym-1638140"></a>

## boost::endian::store_big_u48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 536 · function

```
void boost::endian::store_big_u48(unsigned char * p,std::uint64_t v)
```

AST · строки 536–539

```
538 Вызывает boost::endian::endian_store<std::uint64_t, 6, order::big>( p, v )
```

<a id="sym-1638141"></a>

## boost::endian::store_little_s56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 543 · function

```
void boost::endian::store_little_s56(unsigned char * p,std::int64_t v)
```

AST · строки 543–546

```
545 Вызывает boost::endian::endian_store<std::int64_t, 7, order::little>( p, v )
```

<a id="sym-1638142"></a>

## boost::endian::store_little_u56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 548 · function

```
void boost::endian::store_little_u56(unsigned char * p,std::uint64_t v)
```

AST · строки 548–551

```
550 Вызывает boost::endian::endian_store<std::uint64_t, 7, order::little>( p, v )
```

<a id="sym-1638143"></a>

## boost::endian::store_big_s56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 553 · function

```
void boost::endian::store_big_s56(unsigned char * p,std::int64_t v)
```

AST · строки 553–556

```
555 Вызывает boost::endian::endian_store<std::int64_t, 7, order::big>( p, v )
```

<a id="sym-1638144"></a>

## boost::endian::store_big_u56

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 558 · function

```
void boost::endian::store_big_u56(unsigned char * p,std::uint64_t v)
```

AST · строки 558–561

```
560 Вызывает boost::endian::endian_store<std::uint64_t, 7, order::big>( p, v )
```

<a id="sym-1638145"></a>

## boost::endian::store_little_s64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 565 · function

```
void boost::endian::store_little_s64(unsigned char * p,std::int64_t v)
```

AST · строки 565–568

```
567 Вызывает boost::endian::endian_store<std::int64_t, 8, order::little>( p, v )
```

<a id="sym-1638146"></a>

## boost::endian::store_little_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 570 · function

```
void boost::endian::store_little_u64(unsigned char * p,std::uint64_t v)
```

AST · строки 570–573

```
572 Вызывает boost::endian::endian_store<std::uint64_t, 8, order::little>( p, v )
```

<a id="sym-1638147"></a>

## boost::endian::store_big_s64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 575 · function

```
void boost::endian::store_big_s64(unsigned char * p,std::int64_t v)
```

AST · строки 575–578

```
577 Вызывает boost::endian::endian_store<std::int64_t, 8, order::big>( p, v )
```

<a id="sym-1638148"></a>

## boost::endian::store_big_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/conversion.hpp, строка 580 · function

```
void boost::endian::store_big_u64(unsigned char * p,std::uint64_t v)
```

AST · строки 580–583

```
582 Вызывает boost::endian::endian_store<std::uint64_t, 8, order::big>( p, v )
```

<a id="sym-1638149"></a>

## boost::endian::endian_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 40 · function

```
T boost::endian::endian_load(unsigned char const * p)
```

AST · строки 40–46

```
42 Вызывает BOOST_ENDIAN_STATIC_ASSERT( sizeof(T) == 1 || sizeof(T) == 2 || sizeof(T) == 4 || sizeof(T) == 8 )
43 Вызывает BOOST_ENDIAN_STATIC_ASSERT( N >= 1 && N <= sizeof(T) )
45 Возвращает detail::endian_load_impl<T, sizeof(T), order::native, N, Order>()( p )
```

<a id="sym-1638150"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 55 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 55–62

```
57 Вызывает BOOST_ENDIAN_STATIC_ASSERT( is_trivially_copyable<T>::value )
59 Объявляет — T t;
60 Вызывает std::memcpy( &t, p, N )
61 Возвращает t
```

<a id="sym-1638151"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 69 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 69–81

```
71 Вызывает BOOST_ENDIAN_STATIC_ASSERT( is_trivially_copyable<T>::value )
73 Объявляет — typename integral_by_size<N>::type tmp;
74 Вызывает std::memcpy( &tmp, p, N )
76 Вызывает endian_reverse_inplace( tmp )
78 Объявляет — T t;
79 Вызывает std::memcpy( &t, &tmp, N )
80 Возвращает t
```

<a id="sym-1638152"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 88 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 88–98

```
90 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
92 Объявляет — unsigned char tmp[ 2 ];
94 Записывает в tmp[0] значение p[0]
95 Записывает в tmp[1] значение std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00
97 Возвращает boost::endian::endian_load<T, 2, order::little>( tmp )
```

<a id="sym-1638153"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 103 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 103–113

```
105 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
107 Объявляет — unsigned char tmp[ 2 ];
109 Записывает в tmp[0] значение std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00
110 Записывает в tmp[1] значение p[0]
112 Возвращает boost::endian::endian_load<T, 2, order::big>( tmp )
```

<a id="sym-1638154"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 120 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 120–134

```
122 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
124 Объявляет — unsigned char tmp[ 4 ];
126 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
128 Записывает в tmp[0] значение p[0]
129 Записывает в tmp[1] значение fill
130 Записывает в tmp[2] значение fill
131 Записывает в tmp[3] значение fill
133 Возвращает boost::endian::endian_load<T, 4, order::little>( tmp )
```

<a id="sym-1638155"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 139 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 139–153

```
141 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
143 Объявляет — unsigned char tmp[ 4 ];
145 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
147 Записывает в tmp[0] значение fill
148 Записывает в tmp[1] значение fill
149 Записывает в tmp[2] значение fill
150 Записывает в tmp[3] значение p[0]
152 Возвращает boost::endian::endian_load<T, 4, order::big>( tmp )
```

<a id="sym-1638156"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 160 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 160–174

```
162 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
164 Объявляет — unsigned char tmp[ 4 ];
166 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[1] & 0x80 )? 0xFF: 0x00;
168 Записывает в tmp[0] значение p[0]
169 Записывает в tmp[1] значение p[1]
170 Записывает в tmp[2] значение fill
171 Записывает в tmp[3] значение fill
173 Возвращает boost::endian::endian_load<T, 4, order::little>( tmp )
```

<a id="sym-1638157"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 179 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 179–193

```
181 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
183 Объявляет — unsigned char tmp[ 4 ];
185 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
187 Записывает в tmp[0] значение fill
188 Записывает в tmp[1] значение fill
189 Записывает в tmp[2] значение p[0]
190 Записывает в tmp[3] значение p[1]
192 Возвращает boost::endian::endian_load<T, 4, order::big>( tmp )
```

<a id="sym-1638158"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 200 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 200–212

```
202 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
204 Объявляет — unsigned char tmp[ 4 ];
206 Записывает в tmp[0] значение p[0]
207 Записывает в tmp[1] значение p[1]
208 Записывает в tmp[2] значение p[2]
209 Записывает в tmp[3] значение std::is_signed<T>::value && ( p[2] & 0x80 )? 0xFF: 0x00
211 Возвращает boost::endian::endian_load<T, 4, order::little>( tmp )
```

<a id="sym-1638159"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 217 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 217–229

```
219 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
221 Объявляет — unsigned char tmp[ 4 ];
223 Записывает в tmp[0] значение std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00
224 Записывает в tmp[1] значение p[0]
225 Записывает в tmp[2] значение p[1]
226 Записывает в tmp[3] значение p[2]
228 Возвращает boost::endian::endian_load<T, 4, order::big>( tmp )
```

<a id="sym-1638160"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 236 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 236–255

```
238 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
240 Объявляет — unsigned char tmp[ 8 ];
242 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
244 Записывает в tmp[0] значение p[0]
246 Записывает в tmp[1] значение fill
247 Записывает в tmp[2] значение fill
248 Записывает в tmp[3] значение fill
249 Записывает в tmp[4] значение fill
250 Записывает в tmp[5] значение fill
251 Записывает в tmp[6] значение fill
252 Записывает в tmp[7] значение fill
254 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638161"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 260 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 260–279

```
262 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
264 Объявляет — unsigned char tmp[ 8 ];
266 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
268 Записывает в tmp[0] значение fill
269 Записывает в tmp[1] значение fill
270 Записывает в tmp[2] значение fill
271 Записывает в tmp[3] значение fill
272 Записывает в tmp[4] значение fill
273 Записывает в tmp[5] значение fill
274 Записывает в tmp[6] значение fill
276 Записывает в tmp[7] значение p[0]
278 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638162"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 286 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 286–305

```
288 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
290 Объявляет — unsigned char tmp[ 8 ];
292 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[1] & 0x80 )? 0xFF: 0x00;
294 Записывает в tmp[0] значение p[0]
295 Записывает в tmp[1] значение p[1]
297 Записывает в tmp[2] значение fill
298 Записывает в tmp[3] значение fill
299 Записывает в tmp[4] значение fill
300 Записывает в tmp[5] значение fill
301 Записывает в tmp[6] значение fill
302 Записывает в tmp[7] значение fill
304 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638163"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 310 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 310–329

```
312 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
314 Объявляет — unsigned char tmp[ 8 ];
316 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
318 Записывает в tmp[0] значение fill
319 Записывает в tmp[1] значение fill
320 Записывает в tmp[2] значение fill
321 Записывает в tmp[3] значение fill
322 Записывает в tmp[4] значение fill
323 Записывает в tmp[5] значение fill
325 Записывает в tmp[6] значение p[0]
326 Записывает в tmp[7] значение p[1]
328 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638164"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 336 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 336–355

```
338 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
340 Объявляет — unsigned char tmp[ 8 ];
342 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[2] & 0x80 )? 0xFF: 0x00;
344 Записывает в tmp[0] значение p[0]
345 Записывает в tmp[1] значение p[1]
346 Записывает в tmp[2] значение p[2]
348 Записывает в tmp[3] значение fill
349 Записывает в tmp[4] значение fill
350 Записывает в tmp[5] значение fill
351 Записывает в tmp[6] значение fill
352 Записывает в tmp[7] значение fill
354 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638165"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 360 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 360–379

```
362 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
364 Объявляет — unsigned char tmp[ 8 ];
366 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
368 Записывает в tmp[0] значение fill
369 Записывает в tmp[1] значение fill
370 Записывает в tmp[2] значение fill
371 Записывает в tmp[3] значение fill
372 Записывает в tmp[4] значение fill
374 Записывает в tmp[5] значение p[0]
375 Записывает в tmp[6] значение p[1]
376 Записывает в tmp[7] значение p[2]
378 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638166"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 386 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 386–405

```
388 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
390 Объявляет — unsigned char tmp[ 8 ];
392 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[3] & 0x80 )? 0xFF: 0x00;
394 Записывает в tmp[0] значение p[0]
395 Записывает в tmp[1] значение p[1]
396 Записывает в tmp[2] значение p[2]
397 Записывает в tmp[3] значение p[3]
399 Записывает в tmp[4] значение fill
400 Записывает в tmp[5] значение fill
401 Записывает в tmp[6] значение fill
402 Записывает в tmp[7] значение fill
404 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638167"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 410 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 410–429

```
412 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
414 Объявляет — unsigned char tmp[ 8 ];
416 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
418 Записывает в tmp[0] значение fill
419 Записывает в tmp[1] значение fill
420 Записывает в tmp[2] значение fill
421 Записывает в tmp[3] значение fill
423 Записывает в tmp[4] значение p[0]
424 Записывает в tmp[5] значение p[1]
425 Записывает в tmp[6] значение p[2]
426 Записывает в tmp[7] значение p[3]
428 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638168"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 436 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 436–455

```
438 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
440 Объявляет — unsigned char tmp[ 8 ];
442 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[4] & 0x80 )? 0xFF: 0x00;
444 Записывает в tmp[0] значение p[0]
445 Записывает в tmp[1] значение p[1]
446 Записывает в tmp[2] значение p[2]
447 Записывает в tmp[3] значение p[3]
448 Записывает в tmp[4] значение p[4]
450 Записывает в tmp[5] значение fill
451 Записывает в tmp[6] значение fill
452 Записывает в tmp[7] значение fill
454 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638169"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 460 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 460–479

```
462 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
464 Объявляет — unsigned char tmp[ 8 ];
466 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
468 Записывает в tmp[0] значение fill
469 Записывает в tmp[1] значение fill
470 Записывает в tmp[2] значение fill
472 Записывает в tmp[3] значение p[0]
473 Записывает в tmp[4] значение p[1]
474 Записывает в tmp[5] значение p[2]
475 Записывает в tmp[6] значение p[3]
476 Записывает в tmp[7] значение p[4]
478 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638170"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 486 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 486–505

```
488 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
490 Объявляет — unsigned char tmp[ 8 ];
492 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[5] & 0x80 )? 0xFF: 0x00;
494 Записывает в tmp[0] значение p[0]
495 Записывает в tmp[1] значение p[1]
496 Записывает в tmp[2] значение p[2]
497 Записывает в tmp[3] значение p[3]
498 Записывает в tmp[4] значение p[4]
499 Записывает в tmp[5] значение p[5]
501 Записывает в tmp[6] значение fill
502 Записывает в tmp[7] значение fill
504 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638171"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 510 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 510–529

```
512 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
514 Объявляет — unsigned char tmp[ 8 ];
516 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
518 Записывает в tmp[0] значение fill
519 Записывает в tmp[1] значение fill
521 Записывает в tmp[2] значение p[0]
522 Записывает в tmp[3] значение p[1]
523 Записывает в tmp[4] значение p[2]
524 Записывает в tmp[5] значение p[3]
525 Записывает в tmp[6] значение p[4]
526 Записывает в tmp[7] значение p[5]
528 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638172"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 536 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 536–555

```
538 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
540 Объявляет — unsigned char tmp[ 8 ];
542 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[6] & 0x80 )? 0xFF: 0x00;
544 Записывает в tmp[0] значение p[0]
545 Записывает в tmp[1] значение p[1]
546 Записывает в tmp[2] значение p[2]
547 Записывает в tmp[3] значение p[3]
548 Записывает в tmp[4] значение p[4]
549 Записывает в tmp[5] значение p[5]
550 Записывает в tmp[6] значение p[6]
552 Записывает в tmp[7] значение fill
554 Возвращает boost::endian::endian_load<T, 8, order::little>( tmp )
```

<a id="sym-1638173"></a>

## boost::endian::detail::endian_load_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_load.hpp, строка 560 · function

```
T boost::endian::detail::endian_load_impl::operator ()(unsigned char const * p) const
```

AST · строки 560–579

```
562 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
564 Объявляет — unsigned char tmp[ 8 ];
566 Объявляет — unsigned char fill = std::is_signed<T>::value && ( p[0] & 0x80 )? 0xFF: 0x00;
568 Записывает в tmp[0] значение fill
570 Записывает в tmp[1] значение p[0]
571 Записывает в tmp[2] значение p[1]
572 Записывает в tmp[3] значение p[2]
573 Записывает в tmp[4] значение p[3]
574 Записывает в tmp[5] значение p[4]
575 Записывает в tmp[6] значение p[5]
576 Записывает в tmp[7] значение p[6]
578 Возвращает boost::endian::endian_load<T, 8, order::big>( tmp )
```

<a id="sym-1638174"></a>

## boost::endian::detail::endian_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 47 · function

```
std::uint8_t BOOST_CONSTEXPR boost::endian::detail::endian_reverse_impl(std::uint8_t x)
```

AST · строки 47–50

```
49 Возвращает x
```

<a id="sym-1638175"></a>

## boost::endian::detail::endian_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 52 · function

```
std::uint16_t BOOST_ENDIAN_CONSTEXPR boost::endian::detail::endian_reverse_impl(std::uint16_t x)
```

AST · строки 52–63

```
54 Ветка препроцессора — #ifdef BOOST_ENDIAN_NO_INTRINSICS
56   Возвращает (x << 8) | (x >> 8)
58   Ветка препроцессора — #else
60     Возвращает BOOST_ENDIAN_INTRINSIC_BYTE_SWAP_2(x)
```

<a id="sym-1638176"></a>

## boost::endian::detail::endian_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 65 · function

```
std::uint32_t BOOST_ENDIAN_CONSTEXPR boost::endian::detail::endian_reverse_impl(std::uint32_t x)
```

AST · строки 65–77

```
67 Ветка препроцессора — #ifdef BOOST_ENDIAN_NO_INTRINSICS
69   Объявляет — std::uint32_t step16 = x << 16 | x >> 16;
70   Возвращает ((step16 << 8) & 0xff00ff00) | ((step16 >> 8) & 0x00ff00ff)
72   Ветка препроцессора — #else
74     Возвращает BOOST_ENDIAN_INTRINSIC_BYTE_SWAP_4(x)
```

<a id="sym-1638177"></a>

## boost::endian::detail::endian_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 79 · function

```
std::uint64_t BOOST_ENDIAN_CONSTEXPR boost::endian::detail::endian_reverse_impl(std::uint64_t x)
```

AST · строки 79–92

```
81 Ветка препроцессора — #ifdef BOOST_ENDIAN_NO_INTRINSICS
83   Объявляет — std::uint64_t step32 = x << 32 | x >> 32;
84   Объявляет — std::uint64_t step16 = (step32 & 0x0000FFFF0000FFFFULL) << 16 | (step32 & 0xFFFF0000FFFF0000ULL) >> 16;
85   Возвращает (step16 & 0x00FF00FF00FF00FFULL) << 8 | (step16 & 0xFF00FF00FF00FF00ULL) >> 8
87   Ветка препроцессора — #else
89     Возвращает BOOST_ENDIAN_INTRINSIC_BYTE_SWAP_8(x)
```

<a id="sym-1638178"></a>

## boost::endian::detail::endian_reverse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 96 · function

```
__uint128_t BOOST_ENDIAN_CONSTEXPR boost::endian::detail::endian_reverse_impl(__uint128_t x)
```

AST · строки 96–100

```
98 Возвращает endian_reverse_impl( static_cast<std::uint64_t>( x >> 64 ) ) | static_cast<__uint128_t>( endian_reverse_impl( static_cast<std::uint64_t>( x ) ) ) << 64
```

<a id="sym-1638179"></a>

## boost::endian::endian_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 125 · function

```
BOOST_CONSTEXPR typename std::enable_if<!std::is_class<T>::value,T>::type boost::endian::endian_reverse(T x)
```

AST · строки 125–132

```
127 Вызывает BOOST_ENDIAN_STATIC_ASSERT( detail::is_endian_reversible<T>::value )
129 Операция — typedef typename detail::integral_by_size< sizeof(T) >::type uintN_t;
131 Возвращает static_cast<T>( detail::endian_reverse_impl( static_cast<uintN_t>( x ) ) )
```

<a id="sym-1638180"></a>

## boost::endian::endian_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 139 · function

```
std::enable_if<!std::is_class<T>::value>::type boost::endian::endian_reverse_inplace(T & x)
```

AST · строки 139–150

```
141 Вызывает BOOST_ENDIAN_STATIC_ASSERT( detail::is_endian_reversible_inplace<T>::value )
143 Объявляет — typename detail::integral_by_size< sizeof(T) >::type x2;
145 Вызывает std::memcpy( &x2, &x, sizeof(T) )
147 Записывает в x2 значение detail::endian_reverse_impl( x2 )
149 Вызывает std::memcpy( &x, &x2, sizeof(T) )
```

<a id="sym-1638181"></a>

## boost::endian::endian_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 156 · function

```
std::enable_if<std::is_class<T>::value>::type boost::endian::endian_reverse_inplace(T & x)
```

AST · строки 156–159

```
158 Записывает в x значение endian_reverse( x )
```

<a id="sym-1638182"></a>

## boost::endian::endian_reverse_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_reverse.hpp, строка 164 · function

```
void boost::endian::endian_reverse_inplace(T (& x)[N])
```

Границы Ctags · строки 164–170

```
166 Цикл — for( std::size_t i = 0; i < N; ++i )
168   Вызывает endian_reverse_inplace( x[i] )
```

<a id="sym-1638183"></a>

## boost::endian::endian_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 40 · function

```
void boost::endian::endian_store(unsigned char * p,T const & v)
```

AST · строки 40–46

```
42 Вызывает BOOST_ENDIAN_STATIC_ASSERT( sizeof(T) == 1 || sizeof(T) == 2 || sizeof(T) == 4 || sizeof(T) == 8 )
43 Вызывает BOOST_ENDIAN_STATIC_ASSERT( N >= 1 && N <= sizeof(T) )
45 Возвращает detail::endian_store_impl<T, sizeof(T), order::native, N, Order>()( p, v )
```

<a id="sym-1638184"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 55 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 55–60

```
57 Вызывает BOOST_ENDIAN_STATIC_ASSERT( is_trivially_copyable<T>::value )
59 Вызывает std::memcpy( p, &v, N )
```

<a id="sym-1638185"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 67 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 67–77

```
69 Вызывает BOOST_ENDIAN_STATIC_ASSERT( is_trivially_copyable<T>::value )
71 Объявляет — typename integral_by_size<N>::type tmp;
72 Вызывает std::memcpy( &tmp, &v, N )
74 Вызывает endian_reverse_inplace( tmp )
76 Вызывает std::memcpy( p, &tmp, N )
```

<a id="sym-1638186"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 84 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 84–92

```
86 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
88 Объявляет — unsigned char tmp[ 2 ];
89 Вызывает boost::endian::endian_store<T, 2, order::little>( tmp, v )
91 Записывает в p[0] значение tmp[0]
```

<a id="sym-1638187"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 97 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 97–105

```
99 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
101 Объявляет — unsigned char tmp[ 2 ];
102 Вызывает boost::endian::endian_store<T, 2, order::big>( tmp, v )
104 Записывает в p[0] значение tmp[1]
```

<a id="sym-1638188"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 112 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 112–120

```
114 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
116 Объявляет — unsigned char tmp[ 4 ];
117 Вызывает boost::endian::endian_store<T, 4, order::little>( tmp, v )
119 Записывает в p[0] значение tmp[0]
```

<a id="sym-1638189"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 125 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 125–133

```
127 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
129 Объявляет — unsigned char tmp[ 4 ];
130 Вызывает boost::endian::endian_store<T, 4, order::big>( tmp, v )
132 Записывает в p[0] значение tmp[3]
```

<a id="sym-1638190"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 140 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 140–149

```
142 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
144 Объявляет — unsigned char tmp[ 4 ];
145 Вызывает boost::endian::endian_store<T, 4, order::little>( tmp, v )
147 Записывает в p[0] значение tmp[0]
148 Записывает в p[1] значение tmp[1]
```

<a id="sym-1638191"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 154 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 154–163

```
156 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
158 Объявляет — unsigned char tmp[ 4 ];
159 Вызывает boost::endian::endian_store<T, 4, order::big>( tmp, v )
161 Записывает в p[0] значение tmp[2]
162 Записывает в p[1] значение tmp[3]
```

<a id="sym-1638192"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 170 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 170–180

```
172 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
174 Объявляет — unsigned char tmp[ 4 ];
175 Вызывает boost::endian::endian_store<T, 4, order::little>( tmp, v )
177 Записывает в p[0] значение tmp[0]
178 Записывает в p[1] значение tmp[1]
179 Записывает в p[2] значение tmp[2]
```

<a id="sym-1638193"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 185 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 185–195

```
187 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
189 Объявляет — unsigned char tmp[ 4 ];
190 Вызывает boost::endian::endian_store<T, 4, order::big>( tmp, v )
192 Записывает в p[0] значение tmp[1]
193 Записывает в p[1] значение tmp[2]
194 Записывает в p[2] значение tmp[3]
```

<a id="sym-1638194"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 202 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 202–210

```
204 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
206 Объявляет — unsigned char tmp[ 8 ];
207 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
209 Записывает в p[0] значение tmp[0]
```

<a id="sym-1638195"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 215 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 215–223

```
217 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
219 Объявляет — unsigned char tmp[ 8 ];
220 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
222 Записывает в p[0] значение tmp[7]
```

<a id="sym-1638196"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 230 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 230–239

```
232 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
234 Объявляет — unsigned char tmp[ 8 ];
235 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
237 Записывает в p[0] значение tmp[0]
238 Записывает в p[1] значение tmp[1]
```

<a id="sym-1638197"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 244 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 244–253

```
246 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
248 Объявляет — unsigned char tmp[ 8 ];
249 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
251 Записывает в p[0] значение tmp[6]
252 Записывает в p[1] значение tmp[7]
```

<a id="sym-1638198"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 260 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 260–270

```
262 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
264 Объявляет — unsigned char tmp[ 8 ];
265 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
267 Записывает в p[0] значение tmp[0]
268 Записывает в p[1] значение tmp[1]
269 Записывает в p[2] значение tmp[2]
```

<a id="sym-1638199"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 275 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 275–285

```
277 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
279 Объявляет — unsigned char tmp[ 8 ];
280 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
282 Записывает в p[0] значение tmp[5]
283 Записывает в p[1] значение tmp[6]
284 Записывает в p[2] значение tmp[7]
```

<a id="sym-1638200"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 292 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 292–303

```
294 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
296 Объявляет — unsigned char tmp[ 8 ];
297 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
299 Записывает в p[0] значение tmp[0]
300 Записывает в p[1] значение tmp[1]
301 Записывает в p[2] значение tmp[2]
302 Записывает в p[3] значение tmp[3]
```

<a id="sym-1638201"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 308 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 308–319

```
310 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
312 Объявляет — unsigned char tmp[ 8 ];
313 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
315 Записывает в p[0] значение tmp[4]
316 Записывает в p[1] значение tmp[5]
317 Записывает в p[2] значение tmp[6]
318 Записывает в p[3] значение tmp[7]
```

<a id="sym-1638202"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 326 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 326–338

```
328 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
330 Объявляет — unsigned char tmp[ 8 ];
331 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
333 Записывает в p[0] значение tmp[0]
334 Записывает в p[1] значение tmp[1]
335 Записывает в p[2] значение tmp[2]
336 Записывает в p[3] значение tmp[3]
337 Записывает в p[4] значение tmp[4]
```

<a id="sym-1638203"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 343 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 343–355

```
345 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
347 Объявляет — unsigned char tmp[ 8 ];
348 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
350 Записывает в p[0] значение tmp[3]
351 Записывает в p[1] значение tmp[4]
352 Записывает в p[2] значение tmp[5]
353 Записывает в p[3] значение tmp[6]
354 Записывает в p[4] значение tmp[7]
```

<a id="sym-1638204"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 362 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 362–375

```
364 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
366 Объявляет — unsigned char tmp[ 8 ];
367 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
369 Записывает в p[0] значение tmp[0]
370 Записывает в p[1] значение tmp[1]
371 Записывает в p[2] значение tmp[2]
372 Записывает в p[3] значение tmp[3]
373 Записывает в p[4] значение tmp[4]
374 Записывает в p[5] значение tmp[5]
```

<a id="sym-1638205"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 380 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 380–393

```
382 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
384 Объявляет — unsigned char tmp[ 8 ];
385 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
387 Записывает в p[0] значение tmp[2]
388 Записывает в p[1] значение tmp[3]
389 Записывает в p[2] значение tmp[4]
390 Записывает в p[3] значение tmp[5]
391 Записывает в p[4] значение tmp[6]
392 Записывает в p[5] значение tmp[7]
```

<a id="sym-1638206"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 400 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 400–414

```
402 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
404 Объявляет — unsigned char tmp[ 8 ];
405 Вызывает boost::endian::endian_store<T, 8, order::little>( tmp, v )
407 Записывает в p[0] значение tmp[0]
408 Записывает в p[1] значение tmp[1]
409 Записывает в p[2] значение tmp[2]
410 Записывает в p[3] значение tmp[3]
411 Записывает в p[4] значение tmp[4]
412 Записывает в p[5] значение tmp[5]
413 Записывает в p[6] значение tmp[6]
```

<a id="sym-1638207"></a>

## boost::endian::detail::endian_store_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/endian/detail/endian_store.hpp, строка 419 · function

```
void boost::endian::detail::endian_store_impl::operator ()(unsigned char * p,T const & v) const
```

AST · строки 419–433

```
421 Вызывает BOOST_ENDIAN_STATIC_ASSERT( std::is_integral<T>::value || std::is_enum<T>::value )
423 Объявляет — unsigned char tmp[ 8 ];
424 Вызывает boost::endian::endian_store<T, 8, order::big>( tmp, v )
426 Записывает в p[0] значение tmp[1]
427 Записывает в p[1] значение tmp[2]
428 Записывает в p[2] значение tmp[3]
429 Записывает в p[3] значение tmp[4]
430 Записывает в p[4] значение tmp[5]
431 Записывает в p[5] значение tmp[6]
432 Записывает в p[6] значение tmp[7]
```

<a id="sym-1638208"></a>

## boost::current_exception_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/current_exception_cast.hpp, строка 27 · function

```
E * boost::current_exception_cast()
```

AST · строки 27–43

```
29 Защищённый блок — try
31   Выбрасывает исключение — throw;
33   Обработчик исключения — catch( E & e )
36     Возвращает &e
38   Обработчик исключения — catch( ...)
41     Возвращает 0
```

<a id="sym-1638209"></a>

## boost::exception_detail::clone_current_exception_non_intrusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/clone_current_exception.hpp, строка 34 · prototype

```
int boost::exception_detail::clone_current_exception_non_intrusive(clone_base const * & cloned)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-1639.md#sym-1638210)

<a id="sym-1638210"></a>

## boost::exception_detail::clone_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/clone_current_exception.hpp, строка 48 · function

```
int boost::exception_detail::clone_current_exception(clone_base const * & cloned)
```

AST · строки 48–55

```
50 Ветка препроцессора — #ifdef BOOST_ENABLE_NON_INTRUSIVE_EXCEPTION_PTR
51   Возвращает clone_current_exception_non_intrusive(cloned)
52   Ветка препроцессора — #else
53     Возвращает clone_current_exception_result::not_supported
```

<a id="sym-1638211"></a>

## boost::exception_detail::error_info_base::name_value_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 39 · prototype

```
std::string boost::exception_detail::error_info_base::name_value_string() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638212"></a>

## boost::exception_detail::error_info_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 40 · prototype

```
error_info_base * boost::exception_detail::error_info_base::clone() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638213"></a>

## boost::exception_detail::error_info_base::~error_info_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 43 · function

```
boost::exception_detail::error_info_base::~error_info_base()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1638214"></a>

## boost::error_info::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 55 · function

```
exception_detail::error_info_base * boost::error_info::clone() const
```

AST · строки 55–58

```
57 Возвращает new error_info<Tag,T>(*this)
```

<a id="sym-1638215"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 61 · function

```
boost::error_info::error_info(value_type const & v)
```

AST · строки 61–64

```
61 Инициализирует — : v_(v)
63 Пустое тело функции.
```

<a id="sym-1638216"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 67 · function

```
boost::error_info::error_info(error_info const & x)
```

AST · строки 67–70

```
67 Инициализирует — : v_(x.v_)
69 Пустое тело функции.
```

<a id="sym-1638217"></a>

## boost::error_info::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 71 · function

```
T && v boost::error_info::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<T>::value)
```

AST · строки 71–74

```
71 Инициализирует — : v_(std::move(v))
73 Пустое тело функции.
```

<a id="sym-1638218"></a>

## boost::error_info::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 75 · function

```
error_info && x boost::error_info::BOOST_NOEXCEPT_IF(boost::is_nothrow_move_constructible<T>::value)
```

AST · строки 75–78

```
75 Инициализирует — : v_(std::move(x.v_))
77 Пустое тело функции.
```

<a id="sym-1638219"></a>

## boost::error_info::~error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 81 · function

```
boost::error_info::~error_info()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1638220"></a>

## boost::error_info::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 85 · function

```
value_type const & boost::error_info::value() const
```

AST · строки 85–88

```
87 Возвращает v_
```

<a id="sym-1638221"></a>

## boost::error_info::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 90 · function

```
value_type & boost::error_info::value()
```

AST · строки 90–93

```
92 Возвращает v_
```

<a id="sym-1638222"></a>

## boost::error_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 95 · prototype

```
error_info & boost::error_info::operator =(error_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638223"></a>

## boost::error_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 97 · prototype

```
error_info & boost::error_info::operator =(error_info && x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638224"></a>

## boost::error_info::name_value_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/error_info_impl.hpp, строка 99 · prototype

```
std::string boost::error_info::name_value_string() const
```

[Разбор связанной реализации](symbols-1639.md#sym-1638349)

<a id="sym-1638225"></a>

## boost::exception_detail::std_exception_ptr_wrapper::std_exception_ptr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 52 · function

```
boost::exception_detail::std_exception_ptr_wrapper::std_exception_ptr_wrapper(std::exception_ptr const & ptr)
```

AST · строки 52–55

```
52 Инициализирует — : p(ptr)
54 Пустое тело функции.
```

<a id="sym-1638226"></a>

## boost::exception_detail::std_exception_ptr_wrapper::std_exception_ptr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 57 · function

```
boost::exception_detail::std_exception_ptr_wrapper::std_exception_ptr_wrapper(std::exception_ptr && ptr)
```

AST · строки 57–60

```
57 Инициализирует — : p(static_cast<std::exception_ptr &&>(ptr))
59 Пустое тело функции.
```

<a id="sym-1638227"></a>

## boost::exception_detail::wrap_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 65 · function

```
shared_ptr<exception_detail::clone_base const> boost::exception_detail::wrap_exception_ptr(std::exception_ptr const & e)
```

AST · строки 65–69

```
67 Объявляет — exception_detail::clone_base const & base = boost::enable_current_exception(std_exception_ptr_wrapper(e));
68 Возвращает shared_ptr<exception_detail::clone_base const>(base.clone())
```

<a id="sym-1638228"></a>

## boost::exception_detail::rethrow_exception_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 74 · prototype

```
void boost::exception_detail::rethrow_exception_(exception_ptr const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638259)

<a id="sym-1638229"></a>

## boost::exception_ptr::exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 84 · function

```
boost::exception_ptr::exception_ptr()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1638230"></a>

## boost::exception_ptr::exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 88 · function

```
boost::exception_ptr::exception_ptr(std::exception_ptr const & e)
```

AST · строки 88–91

```
88 Инициализирует — : ptr_(exception_detail::wrap_exception_ptr(e))
90 Пустое тело функции.
```

<a id="sym-1638231"></a>

## boost::exception_ptr::exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 94 · function

```
boost::exception_ptr::exception_ptr(impl const & ptr)
```

AST · строки 94–97

```
94 Инициализирует — : ptr_(ptr)
96 Пустое тело функции.
```

<a id="sym-1638232"></a>

## boost::exception_ptr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 99 · function

```
bool boost::exception_ptr::operator ==(exception_ptr const & other) const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 99–102

```
101 Возвращает ptr_==other.ptr_
```

<a id="sym-1638233"></a>

## boost::exception_ptr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 104 · function

```
bool boost::exception_ptr::operator !=(exception_ptr const & other) const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда other.ptr_.

AST · строки 104–107

```
106 Возвращает ptr_!=other.ptr_
```

<a id="sym-1638234"></a>

## boost::exception_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 108 · function

```
boost::exception_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 108–111

```
110 Возвращает ptr_?&impl::get:0
```

<a id="sym-1638235"></a>

## boost::exception_detail::copy_exception_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 120 · function

```
exception_ptr boost::exception_detail::copy_exception_impl(E const & e)
```

AST · строки 120–123

```
122 Возвращает exception_ptr(boost::make_shared<E>(e))
```

<a id="sym-1638236"></a>

## boost::copy_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 129 · function

```
exception_ptr boost::copy_exception(E const & e)
```

AST · строки 129–132

```
131 Возвращает exception_detail::copy_exception_impl(boost::enable_current_exception(e))
```

<a id="sym-1638237"></a>

## boost::make_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 137 · function

```
exception_ptr boost::make_exception_ptr(T const & e)
```

Возвращает результат boost::copy_exception с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает boost::copy_exception(e)
```

<a id="sym-1638238"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 147 · function

```
std::string boost::to_string(original_exception_type const & x)
```

AST · строки 147–150

```
149 Возвращает core::demangle(x.value()->name())
```

<a id="sym-1638239"></a>

## boost::exception_detail::bad_alloc_::~bad_alloc_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 162 · function

```
boost::exception_detail::bad_alloc_::~bad_alloc_()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1638240"></a>

## boost::exception_detail::bad_exception_::~bad_exception_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 170 · function

```
boost::exception_detail::bad_exception_::~bad_exception_()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1638241"></a>

## boost::exception_detail::get_static_exception_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 175 · function

```
exception_ptr boost::exception_detail::get_static_exception_object()
```

AST · строки 175–187

```
177 Объявляет — Exception ba;
178 Объявляет — exception_detail::clone_impl<Exception> c(ba);
179 Ветка препроцессора — #ifndef BOOST_EXCEPTION_DISABLE
180   Операция — c << throw_function(BOOST_CURRENT_FUNCTION) << throw_file(__FILE__) << throw_line(__LINE__)
185 Объявляет — static exception_ptr ep(shared_ptr<exception_detail::clone_base const>(new exception_detail::clone_impl<Exception>(c)));
186 Возвращает ep
```

<a id="sym-1638242"></a>

## boost::unknown_exception::unknown_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 214 · function

```
boost::unknown_exception::unknown_exception()
```

AST · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-1638243"></a>

## boost::unknown_exception::unknown_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 219 · function

```
boost::unknown_exception::unknown_exception(std::exception const & e)
```

Передаёт управление add_original_type с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает add_original_type(e)
```

<a id="sym-1638244"></a>

## boost::unknown_exception::unknown_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 225 · function

```
boost::unknown_exception::unknown_exception(boost::exception const & e)
```

AST · строки 225–229

```
225 Инициализирует — : boost::exception(e)
228 Вызывает add_original_type(e)
```

<a id="sym-1638245"></a>

## boost::unknown_exception::~unknown_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 231 · function

```
boost::unknown_exception::~unknown_exception()
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-1638246"></a>

## boost::unknown_exception::add_original_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 239 · function

```
void boost::unknown_exception::add_original_type(E const & e)
```

AST · строки 239–244

```
241 Ветка препроцессора — #ifndef BOOST_NO_RTTI
242   Операция — (*this) << original_exception_type(&typeid(e))
```

<a id="sym-1638247"></a>

## boost::exception_detail::current_exception_std_exception_wrapper::current_exception_std_exception_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 264 · function

```
boost::exception_detail::current_exception_std_exception_wrapper::current_exception_std_exception_wrapper(T const & e1)
```

AST · строки 264–268

```
264 Инициализирует — : T(e1)
267 Вызывает add_original_type(e1)
```

<a id="sym-1638248"></a>

## boost::exception_detail::current_exception_std_exception_wrapper::current_exception_std_exception_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 270 · function

```
boost::exception_detail::current_exception_std_exception_wrapper::current_exception_std_exception_wrapper(T const & e1,boost::exception const & e2)
```

AST · строки 270–275

```
270 Инициализирует — : T(e1), boost::exception(e2)
274 Вызывает add_original_type(e1)
```

<a id="sym-1638249"></a>

## boost::exception_detail::current_exception_std_exception_wrapper::~current_exception_std_exception_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 277 · function

```
boost::exception_detail::current_exception_std_exception_wrapper::~current_exception_std_exception_wrapper()
```

AST · строки 277–279

```
278 Пустое тело функции.
```

<a id="sym-1638250"></a>

## boost::exception_detail::current_exception_std_exception_wrapper::add_original_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 285 · function

```
void boost::exception_detail::current_exception_std_exception_wrapper::add_original_type(E const & e)
```

AST · строки 285–290

```
287 Ветка препроцессора — #ifndef BOOST_NO_RTTI
288   Операция — (*this) << original_exception_type(&typeid(e))
```

<a id="sym-1638251"></a>

## boost::exception_detail::get_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 296 · function

```
boost::exception const * boost::exception_detail::get_boost_exception(T const *)
```

AST · строки 296–311

```
298 Защищённый блок — try
300   Выбрасывает исключение — throw;
302   Обработчик исключения — catch( boost::exception & x )
305     Возвращает &x
307   Обработчик исключения — catch(...)
309     Возвращает 0
```

<a id="sym-1638252"></a>

## boost::exception_detail::get_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 315 · function

```
boost::exception const * boost::exception_detail::get_boost_exception(T const * x)
```

AST · строки 315–318

```
317 Возвращает dynamic_cast<boost::exception const *>(x)
```

<a id="sym-1638253"></a>

## boost::exception_detail::current_exception_std_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 324 · function

```
exception_ptr boost::exception_detail::current_exception_std_exception(T const & e1)
```

AST · строки 324–330

```
326 Если ( boost::exception const * e2 = get_boost_exception(&e1) )
327   Возвращает boost::copy_exception(current_exception_std_exception_wrapper<T>(e1,*e2))
328 Иначе
329   Возвращает boost::copy_exception(current_exception_std_exception_wrapper<T>(e1))
```

<a id="sym-1638254"></a>

## boost::exception_detail::current_exception_unknown_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 334 · function

```
exception_ptr boost::exception_detail::current_exception_unknown_exception()
```

AST · строки 334–337

```
336 Возвращает boost::copy_exception(unknown_exception())
```

<a id="sym-1638255"></a>

## boost::exception_detail::current_exception_unknown_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 341 · function

```
exception_ptr boost::exception_detail::current_exception_unknown_boost_exception(boost::exception const & e)
```

AST · строки 341–344

```
343 Возвращает boost::copy_exception(unknown_exception(e))
```

<a id="sym-1638256"></a>

## boost::exception_detail::current_exception_unknown_std_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 348 · function

```
exception_ptr boost::exception_detail::current_exception_unknown_std_exception(std::exception const & e)
```

AST · строки 348–354

```
350 Если ( boost::exception const * be = get_boost_exception(&e) )
351   Возвращает current_exception_unknown_boost_exception(*be)
352 Иначе
353   Возвращает boost::copy_exception(unknown_exception(e))
```

<a id="sym-1638257"></a>

## boost::exception_detail::current_exception_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 358 · function

```
exception_ptr boost::exception_detail::current_exception_impl()
```

AST · строки 358–504

```
360 Объявляет — exception_detail::clone_base const * e=0;
361 Выбор ветви — switch( exception_detail::clone_current_exception(e) )
364   Ветка exception_detail::clone_current_exception_result:: success
367     Вызывает BOOST_ASSERT(e!=0)
368     Возвращает exception_ptr(shared_ptr<exception_detail::clone_base const>(e))
370   Ветка exception_detail::clone_current_exception_result:: bad_alloc
373     Вызывает BOOST_ASSERT(!e)
374     Возвращает exception_detail::exception_ptr_static_exception_object<bad_alloc_>::e
376   Ветка exception_detail::clone_current_exception_result:: bad_exception
379     Вызывает BOOST_ASSERT(!e)
380     Возвращает exception_detail::exception_ptr_static_exception_object<bad_exception_>::e
382   Ветка default
383     Вызывает BOOST_ASSERT(0)
384   Ветка exception_detail::clone_current_exception_result:: not_supported
387     Вызывает BOOST_ASSERT(!e)
388     Защищённый блок — try
390       Выбрасывает исключение — throw;
392       Обработчик исключения — catch( exception_detail::clone_base & e )
395         Возвращает exception_ptr(shared_ptr<exception_detail::clone_base const>(e.clone()))
398     Ветка препроцессора — #ifdef BOOST_NO_CXX11_HDR_EXCEPTION
400       Вложенное определение — catch(
405       Вложенное определение — catch(
410       Вложенное определение — catch(
415       Вложенное определение — catch(
420       Вложенное определение — catch(
425       Вложенное определение — catch(
430       Вложенное определение — catch(
435       Вложенное определение — catch(
440       Вложенное определение — catch(
445       Вложенное определение — catch(
450       Вложенное определение — catch(
455       Ветка препроцессора — #ifndef BOOST_NO_TYPEID
456         Вложенное определение — catch(
461         Вложенное определение — catch(
467       Вложенное определение — catch(
472       Вложенное определение — catch(
477       Вложенное определение — catch(
485     Вложенное определение — catch(
```

<a id="sym-1638258"></a>

## boost::current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 509 · function

```
exception_ptr boost::current_exception()
```

AST · строки 509–528

```
511 Объявляет — exception_ptr ret;
512 Защищённый блок — try
514   Записывает в ret значение exception_detail::current_exception_impl()
516   Обработчик исключения — catch( std::bad_alloc & )
519     Записывает в ret значение exception_detail::exception_ptr_static_exception_object<exception_detail::bad_alloc_>::e
521   Обработчик исключения — catch( ... )
524     Записывает в ret значение exception_detail::exception_ptr_static_exception_object<exception_detail::bad_exception_>::e
526 Вызывает BOOST_ASSERT(ret)
527 Возвращает ret
```

<a id="sym-1638259"></a>

## boost::exception_detail::rethrow_exception_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 536 · function

```
void boost::exception_detail::rethrow_exception_(exception_ptr const & p)
```

AST · строки 536–553

```
538 Вызывает BOOST_ASSERT(p)
539 Ветка препроцессора — #if defined( BOOST_NO_CXX11_HDR_EXCEPTION ) || defined( BOOST_NO_EXCEPTIONS )
540   Вызывает p.ptr_->rethrow()
541   Ветка препроцессора — #else
542     Защищённый блок — try
544       Вызывает p.ptr_->rethrow()
546       Обработчик исключения — catch( std_exception_ptr_wrapper const & wrp)
550         Вызывает std::rethrow_exception(wrp.p)
```

<a id="sym-1638260"></a>

## boost::rethrow_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 559 · function

```
BOOST_NORETURN void boost::rethrow_exception(exception_ptr const & p)
```

AST · строки 559–569

```
561 Вызывает exception_detail::rethrow_exception_(p)
562 Вызывает BOOST_ASSERT(0)
563 Ветка препроцессора — #if defined(UNDER_CE)
565   Вызывает exit(-1)
566   Ветка препроцессора — #else
567     Вызывает abort()
```

<a id="sym-1638261"></a>

## boost::diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 573 · function

```
std::string boost::diagnostic_information(exception_ptr const & p,bool verbose=true)
```

AST с фрагментами · строки 573–590

```
575 Если ( p )
575   Операция — 
576 Ветка препроцессора — #ifdef BOOST_NO_EXCEPTIONS
577   Возвращает "<unavailable> due to BOOST_NO_EXCEPTIONS"
578   Ветка препроцессора — #else
579     Защищённый блок — try
581       Вызывает rethrow_exception(p)
583       Обработчик исключения — catch( ... )
586         Возвращает current_exception_diagnostic_information(verbose)
589 Возвращает "<empty>"
```

<a id="sym-1638262"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/exception_ptr.hpp, строка 594 · function

```
std::string boost::to_string(exception_ptr const & p)
```

AST · строки 594–609

```
596 Объявляет — std::string s='\n'+diagnostic_information(p);
597 Объявляет — std::string padding("  ");
598 Объявляет — std::string r;
599 Объявляет — bool f=false;
600 Цикл — for( std::string::const_iterator i=s.begin(),e=s.end(); i!=e; ++i )
602   Если ( f )
603     Обновляет r операцией += с padding
604   Объявляет — char c=*i;
605   Обновляет r операцией += с c
606   Записывает в f значение (c=='\n')
608 Возвращает r
```

<a id="sym-1638263"></a>

## boost::to_string_detail::partial_ordering_helper1::partial_ordering_helper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/is_output_streamable.hpp, строка 33 · prototype

```
boost::to_string_detail::partial_ordering_helper1::partial_ordering_helper1(std::basic_ostream<CharT,Traits> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638264"></a>

## boost::to_string_detail::partial_ordering_helper2::partial_ordering_helper2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/is_output_streamable.hpp, строка 40 · prototype

```
boost::to_string_detail::partial_ordering_helper2::partial_ordering_helper2(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638265"></a>

## boost::to_string_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/is_output_streamable.hpp, строка 43 · prototype

```
char boost::to_string_detail::operator <<(partial_ordering_helper1,partial_ordering_helper2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638266"></a>

## boost::to_string_detail::is_output_streamable_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/is_output_streamable.hpp, строка 49 · prototype

```
std::basic_ostream<CharT,Traits> & boost::to_string_detail::is_output_streamable_impl::f()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638267"></a>

## boost::to_string_detail::is_output_streamable_impl::g

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/is_output_streamable.hpp, строка 50 · prototype

```
T const & boost::to_string_detail::is_output_streamable_impl::g()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638268"></a>

## boost::exception_detail::object_hex_dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/object_hex_dump.hpp, строка 37 · function

```
std::string boost::exception_detail::object_hex_dump(T const & x,std::size_t max_size=16)
```

AST · строки 37–49

```
39 Объявляет — std::ostringstream s;
40 Операция — s << "type: " << type_name<T>() << ", size: " << sizeof(T) << ", dump: "
41 Объявляет — std::size_t n=sizeof(T)>max_size?max_size:sizeof(T);
42 Вызывает s.fill('0')
43 Вызывает s.width(2)
44 Объявляет — unsigned char const * b=reinterpret_cast<unsigned char const *>(&x);
45 Операция — s << std::setw(2) << std::hex << (unsigned int)*b
46 Цикл — for( unsigned char const * e=b+n; ++b!=e; )
47   Операция — s << " " << std::setw(2) << std::hex << (unsigned int)*b
48 Возвращает s.str()
```

<a id="sym-1638269"></a>

## boost::tag_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/type_info.hpp, строка 34 · function

```
std::string boost::tag_type_name()
```

AST с фрагментами · строки 34–41

```
36 Ветка препроцессора — #ifdef BOOST_NO_TYPEID
37   Возвращает BOOST_CURRENT_FUNCTION
38   Ветка препроцессора — #else
39     Возвращает core::demangle(typeid(T*).name())
```

<a id="sym-1638270"></a>

## boost::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/type_info.hpp, строка 46 · function

```
std::string boost::type_name()
```

AST · строки 46–53

```
48 Ветка препроцессора — #ifdef BOOST_NO_TYPEID
49   Возвращает BOOST_CURRENT_FUNCTION
50   Ветка препроцессора — #else
51     Возвращает core::demangle(typeid(T).name())
```

<a id="sym-1638271"></a>

## boost::exception_detail::type_info_::type_info_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/type_info.hpp, строка 64 · function

```
boost::exception_detail::type_info_::type_info_(core::typeinfo const & type)
```

AST · строки 64–67

```
64 Инициализирует — : type_(&type)
66 Пустое тело функции.
```

<a id="sym-1638272"></a>

## boost::exception_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/detail/type_info.hpp, строка 71 · function

```
bool boost::exception_detail::operator <(type_info_ const & a,type_info_ const & b)
```

AST · строки 71–74

```
73 Возвращает a.type_!=b.type_ && strcmp(a.type_->name(), b.type_->name()) < 0
```

<a id="sym-1638273"></a>

## boost::exception_detail::diagnostic_information_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 42 · prototype

```
std::string boost::exception_detail::diagnostic_information_impl(boost::exception const *,std::exception const *,bool,bool)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638280)

<a id="sym-1638274"></a>

## boost::current_exception_diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 47 · function

```
std::string boost::current_exception_diagnostic_information(bool verbose=true)
```

AST с фрагментами · строки 47–59

```
49 Объявляет — boost::exception const * be=current_exception_cast<boost::exception const>();
50 Объявляет — std::exception const * se=current_exception_cast<std::exception const>();
51 Если ( be || se )
52   Возвращает exception_detail::diagnostic_information_impl(be,se,true,verbose)
53 Ветка препроцессора — #if defined(__GLIBCXX__) && __cplusplus >= 201103L && !defined(BOOST_NO_RTTI)
54   Объявляет — else if (auto* p=std::current_exception().__cxa_exception_type())
55   Возвращает "Dynamic exception type: "+boost::core::demangle(p->name())
57 Объявляет — else return
58 Операция — "No diagnostic information available."
```

<a id="sym-1638275"></a>

## boost::exception_detail::get_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 71 · function

```
exception const * boost::exception_detail::get_boost_exception(exception const * e)
```

AST · строки 71–74

```
73 Возвращает e
```

<a id="sym-1638276"></a>

## boost::exception_detail::get_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 78 · function

```
exception const * boost::exception_detail::get_boost_exception(...)
```

AST · строки 78–81

```
80 Возвращает 0
```

<a id="sym-1638277"></a>

## boost::exception_detail::get_std_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 85 · function

```
std::exception const * boost::exception_detail::get_std_exception(std::exception const * e)
```

AST · строки 85–88

```
87 Возвращает e
```

<a id="sym-1638278"></a>

## boost::exception_detail::get_std_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 92 · function

```
std::exception const * boost::exception_detail::get_std_exception(...)
```

AST · строки 92–95

```
94 Возвращает 0
```

<a id="sym-1638279"></a>

## boost::exception_detail::get_diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 99 · function

```
char const * boost::exception_detail::get_diagnostic_information(exception const & x,char const * header)
```

AST с фрагментами · строки 99–118

```
101 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
102   Защищённый блок — try
104     Операция — #endif
105     Объявляет — error_info_container * c=x.data_.get();
106     Если ( !c )
107       Вызывает x.data_.adopt(c=new exception_detail::error_info_container_impl)
108     Объявляет — char const * di=c->diagnostic_information(header);
109     Вызывает BOOST_ASSERT(di!=0)
110     Возвращает di
111     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
113     Обработчик исключения — catch(...)
115       Возвращает 0
```

<a id="sym-1638280"></a>

## boost::exception_detail::diagnostic_information_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 122 · function

```
std::string boost::exception_detail::diagnostic_information_impl(boost::exception const * be,std::exception const * se,bool with_what,bool verbose)
```

AST · строки 122–175

```
124 Если ( !be && !se )
125   Возвращает "Unknown exception."
126 Ветка препроцессора — #ifndef BOOST_NO_RTTI
127   Если ( !be )
128     Записывает в be значение dynamic_cast<boost::exception const *>(se)
129   Если ( !se )
130     Записывает в se значение dynamic_cast<std::exception const *>(be)
132 Объявляет — char const * wh=0;
133 Если ( with_what && se )
135   Записывает в wh значение se->what()
136   Если ( be && exception_detail::get_diagnostic_information(*be,0)==wh )
137     Возвращает wh
139 Объявляет — std::ostringstream tmp;
140 Если ( be && verbose )
142   Объявляет — char const * const * f=get_error_info<throw_file>(*be);
143   Объявляет — int const * l=get_error_info<throw_line>(*be);
144   Объявляет — char const * const * fn=get_error_info<throw_function>(*be);
145   Если ( !f && !l && !fn )
146     Операция — tmp << "Throw location unknown (consider using BOOST_THROW_EXCEPTION)\n"
147   Иначе
149     Если ( f )
151       Операция — tmp << *f
152       Если ( l )
153         Операция — tmp << '(' << *l << "): "
155     Операция — tmp << "Throw in function "
156     Если ( fn )
157       Операция — tmp << *fn
158     Иначе
159       Операция — tmp << "(unknown)"
160     Операция — tmp << '\n'
163 Ветка препроцессора — #ifndef BOOST_NO_RTTI
164   Если ( verbose )
165     Операция — tmp << std::string("Dynamic exception type: ") << core::demangle((be?(BOOST_EXCEPTION_DYNAMIC_TYPEID(*be)):(BOOST_EXCEPTION_DYNAMIC_TYPEID(*se))).type_->name()) << '\n'
168 Если ( with_what && se && verbose )
169   Операция — tmp << "std::exception::what: " << (wh ? wh : "(null)") << '\n'
170 Если ( be )
171   Если ( char const * s=exception_detail::get_diagnostic_information(*be,tmp.str().c_str()) )
172     Если ( *s )
173       Возвращает std::string(s)
174 Возвращает tmp.str()
```

<a id="sym-1638281"></a>

## boost::diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 180 · function

```
std::string boost::diagnostic_information(T const & e,bool verbose=true)
```

AST · строки 180–183

```
182 Возвращает exception_detail::diagnostic_information_impl(exception_detail::get_boost_exception(&e),exception_detail::get_std_exception(&e),true,verbose)
```

<a id="sym-1638282"></a>

## boost::diagnostic_information_what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/diagnostic_information.hpp, строка 187 · function

```
char const * boost::diagnostic_information_what(exception const & e,bool verbose=true)
```

AST с фрагментами · строки 187–207

```
189 Объявляет — char const * w=0;
190 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
191   Защищённый блок — try
193     Операция — #endif
194     Операция — (void) exception_detail::diagnostic_information_impl(&e,0,false,verbose)
195     Если ( char const * di=exception_detail::get_diagnostic_information(e,0) )
196       Возвращает di
197     Иначе
198       Возвращает "Failed to produce boost::diagnostic_information_what()"
199     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
201     Обработчик исключения — catch( ... )
206 Возвращает w
```

<a id="sym-1638283"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/errinfo_errno.hpp, строка 39 · function

```
std::string boost::to_string(errinfo_errno const & e)
```

AST · строки 39–45

```
41 Объявляет — std::ostringstream tmp;
42 Объявляет — int v=e.value();
43 Операция — tmp << '[' << error_info_name(e) << "] = " << v << ", \"" << strerror(v) << "\"\n"
44 Возвращает tmp.str()
```

<a id="sym-1638284"></a>

## boost::exception_detail::refcount_ptr::refcount_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 46 · function

```
boost::exception_detail::refcount_ptr::refcount_ptr()
```

AST · строки 46–49

```
46 Инициализирует — : px_(0)
48 Пустое тело функции.
```

<a id="sym-1638285"></a>

## boost::exception_detail::refcount_ptr::~refcount_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 51 · function

```
boost::exception_detail::refcount_ptr::~refcount_ptr()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает release()
```

<a id="sym-1638286"></a>

## boost::exception_detail::refcount_ptr::refcount_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 56 · function

```
boost::exception_detail::refcount_ptr::refcount_ptr(refcount_ptr const & x)
```

AST · строки 56–60

```
56 Инициализирует — : px_(x.px_)
59 Вызывает add_ref()
```

<a id="sym-1638287"></a>

## boost::exception_detail::refcount_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 63 · function

```
refcount_ptr & boost::exception_detail::refcount_ptr::operator =(refcount_ptr const & x)
```

AST · строки 63–67

```
65 Вызывает adopt(x.px_)
66 Возвращает *this
```

<a id="sym-1638288"></a>

## boost::exception_detail::refcount_ptr::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 70 · function

```
void boost::exception_detail::refcount_ptr::adopt(T * px)
```

AST · строки 70–75

```
72 Вызывает release()
73 Записывает в px_ значение px
74 Вызывает add_ref()
```

<a id="sym-1638289"></a>

## boost::exception_detail::refcount_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 78 · function

```
T * boost::exception_detail::refcount_ptr::get() const
```

AST · строки 78–81

```
80 Возвращает px_
```

<a id="sym-1638290"></a>

## boost::exception_detail::refcount_ptr::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 88 · function

```
void boost::exception_detail::refcount_ptr::add_ref()
```

AST · строки 88–92

```
90 Если ( px_ )
91   Вызывает px_->add_ref()
```

<a id="sym-1638291"></a>

## boost::exception_detail::refcount_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 95 · function

```
void boost::exception_detail::refcount_ptr::release()
```

AST · строки 95–99

```
97 Если ( px_ && px_->release() )
98   Записывает в px_ значение 0
```

<a id="sym-1638292"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 121 · function

```
boost::error_info::error_info(value_type v)
```

AST · строки 121–124

```
121 Инициализирует — : v_(v)
123 Пустое тело функции.
```

<a id="sym-1638293"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 135 · function

```
boost::error_info::error_info(value_type v)
```

AST · строки 135–138

```
135 Инициализирует — : v_(v)
137 Пустое тело функции.
```

<a id="sym-1638294"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 149 · function

```
boost::error_info::error_info(value_type v)
```

AST · строки 149–152

```
149 Инициализирует — : v_(v)
151 Пустое тело функции.
```

<a id="sym-1638295"></a>

## boost::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 163 · function

```
boost::error_info::error_info(value_type v)
```

AST · строки 163–166

```
163 Инициализирует — : v_(v)
165 Пустое тело функции.
```

<a id="sym-1638296"></a>

## boost::exception_detail::error_info_container::diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 182 · prototype

```
char const * boost::exception_detail::error_info_container::diagnostic_information(char const *) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638297"></a>

## boost::exception_detail::error_info_container::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 183 · prototype

```
shared_ptr<error_info_base> boost::exception_detail::error_info_container::get(type_info_ const &) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638298"></a>

## boost::exception_detail::error_info_container::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 184 · prototype

```
void boost::exception_detail::error_info_container::set(shared_ptr<error_info_base> const &,type_info_ const &)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638299"></a>

## boost::exception_detail::error_info_container::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 185 · prototype

```
void boost::exception_detail::error_info_container::add_ref() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638300"></a>

## boost::exception_detail::error_info_container::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 186 · prototype

```
bool boost::exception_detail::error_info_container::release() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638301"></a>

## boost::exception_detail::error_info_container::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 187 · prototype

```
refcount_ptr<exception_detail::error_info_container> boost::exception_detail::error_info_container::clone() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638302"></a>

## boost::exception_detail::error_info_container::~error_info_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 191 · function

```
boost::exception_detail::error_info_container::~error_info_container()
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1638303"></a>

## boost::exception_detail::get_diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 226 · prototype

```
char const * boost::exception_detail::get_diagnostic_information(exception const &,char const *)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638279)

<a id="sym-1638304"></a>

## boost::exception_detail::copy_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 228 · prototype

```
void boost::exception_detail::copy_boost_exception(exception *,exception const *)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638332)

<a id="sym-1638305"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 231 · prototype

```
E const & boost::exception_detail::set_info(E const &,error_info<Tag,T> const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638360)

<a id="sym-1638306"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 234 · prototype

```
E const & boost::exception_detail::set_info(E const &,throw_function const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638317)

<a id="sym-1638307"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 237 · prototype

```
E const & boost::exception_detail::set_info(E const &,throw_file const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638318)

<a id="sym-1638308"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 240 · prototype

```
E const & boost::exception_detail::set_info(E const &,throw_line const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638319)

<a id="sym-1638309"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 243 · prototype

```
E const & boost::exception_detail::set_info(E const &,throw_column const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638320)

<a id="sym-1638310"></a>

## boost::exception_detail::get_exception_throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 245 · prototype

```
boost::source_location boost::exception_detail::get_exception_throw_location(exception const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638322)

<a id="sym-1638311"></a>

## boost::exception::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 254 · prototype

```
void boost::exception::set(typename Tag::type const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638312"></a>

## boost::exception::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 255 · prototype

```
Tag::type const * boost::exception::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638313"></a>

## boost::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 260 · function

```
boost::exception::exception()
```

AST · строки 260–266

```
260 Инициализирует — : throw_function_(0), throw_file_(0), throw_line_(-1), throw_column_(-1)
265 Пустое тело функции.
```

<a id="sym-1638314"></a>

## boost::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 271 · function

```
boost::exception::exception(exception const & x)
```

AST · строки 271–278

```
271 Инициализирует — : data_(x.data_), throw_function_(x.throw_function_), throw_file_(x.throw_file_), throw_line_(x.throw_line_), throw_column_(x.throw_column_)
277 Пустое тело функции.
```

<a id="sym-1638315"></a>

## boost::exception::~exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 281 · prototype

```
boost::exception::~exception()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638316)

<a id="sym-1638316"></a>

## boost::exception::~exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 334 · function

```
boost::exception::~exception()
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-1638317"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 343 · function

```
E const & boost::exception_detail::set_info(E const & x,throw_function const & y)
```

AST · строки 343–347

```
345 Записывает в x.throw_function_ значение y.v_
346 Возвращает x
```

<a id="sym-1638318"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 351 · function

```
E const & boost::exception_detail::set_info(E const & x,throw_file const & y)
```

AST · строки 351–355

```
353 Записывает в x.throw_file_ значение y.v_
354 Возвращает x
```

<a id="sym-1638319"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 359 · function

```
E const & boost::exception_detail::set_info(E const & x,throw_line const & y)
```

AST · строки 359–363

```
361 Записывает в x.throw_line_ значение y.v_
362 Возвращает x
```

<a id="sym-1638320"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 367 · function

```
E const & boost::exception_detail::set_info(E const & x,throw_column const & y)
```

AST · строки 367–371

```
369 Записывает в x.throw_column_ значение y.v_
370 Возвращает x
```

<a id="sym-1638321"></a>

## boost::exception_detail::set_info_rv::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 382 · function

```
E const & boost::exception_detail::set_info_rv::set(E const & x,throw_column && y)
```

AST · строки 382–386

```
384 Записывает в x.throw_column_ значение y.v_
385 Возвращает x
```

<a id="sym-1638322"></a>

## boost::exception_detail::get_exception_throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 391 · function

```
boost::source_location boost::exception_detail::get_exception_throw_location(exception const & x)
```

Возвращает результат boost::source_location с аргументами  x.throw_file_? x.throw_file_: "", x.throw_line_ >= 0? x.throw_line_: 0, x.throw_function_? x.throw_function_: "", x.throw_column_ >= 0? x.throw_column_: 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–399

```
393 Возвращает boost::source_location( x.throw_file_? x.throw_file_: "", x.throw_line_ >= 0? x.throw_line_: 0, x.throw_function_? x.throw_function_: "", x.throw_column_ >= 0? x.throw_column_: 0 )
```

<a id="sym-1638323"></a>

## boost::exception_detail::error_info_injector::error_info_injector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 415 · function

```
boost::exception_detail::error_info_injector::error_info_injector(T const & x)
```

AST · строки 415–418

```
415 Инициализирует — : T(x)
417 Пустое тело функции.
```

<a id="sym-1638324"></a>

## boost::exception_detail::error_info_injector::~error_info_injector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 420 · function

```
boost::exception_detail::error_info_injector::~error_info_injector()
```

AST · строки 420–422

```
421 Пустое тело функции.
```

<a id="sym-1638325"></a>

## boost::exception_detail::dispatch_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 426 · prototype

```
large_size boost::exception_detail::dispatch_boost_exception(exception const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638326"></a>

## boost::exception_detail::dispatch_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 429 · prototype

```
small_size boost::exception_detail::dispatch_boost_exception(void const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638327"></a>

## boost::enable_error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 460 · function

```
exception_detail::enable_error_info_return_type<T>::type boost::enable_error_info(T const & x)
```

AST · строки 460–464

```
462 Операция — typedef typename exception_detail::enable_error_info_return_type<T>::type rt;
463 Возвращает rt(x)
```

<a id="sym-1638328"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 468 · prototype

```
BOOST_NORETURN void boost::throw_exception(std::exception const & e)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1638329"></a>

## boost::exception_detail::clone_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 480 · prototype

```
clone_base const * boost::exception_detail::clone_base::clone() const
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638330"></a>

## boost::exception_detail::clone_base::rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 481 · prototype

```
void boost::exception_detail::clone_base::rethrow() const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638331"></a>

## boost::exception_detail::clone_base::~clone_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 484 · function

```
boost::exception_detail::clone_base::~clone_base()
```

AST · строки 484–486

```
485 Пустое тело функции.
```

<a id="sym-1638332"></a>

## boost::exception_detail::copy_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 491 · function

```
void boost::exception_detail::copy_boost_exception(exception * a,exception const * b)
```

AST · строки 491–501

```
493 Объявляет — refcount_ptr<error_info_container> data;
494 Если ( error_info_container * d=b->data_.get() )
495   Записывает в data значение d->clone()
496 Записывает в a->throw_file_ значение b->throw_file_
497 Записывает в a->throw_line_ значение b->throw_line_
498 Записывает в a->throw_function_ значение b->throw_function_
499 Записывает в a->throw_column_ значение b->throw_column_
500 Записывает в a->data_ значение data
```

<a id="sym-1638333"></a>

## boost::exception_detail::copy_boost_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 505 · function

```
void boost::exception_detail::copy_boost_exception(void *,void const *)
```

AST · строки 505–507

```
506 Пустое тело функции.
```

<a id="sym-1638334"></a>

## boost::exception_detail::clone_impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 517 · function

```
boost::exception_detail::clone_impl::clone_impl(clone_impl const & x,clone_tag)
```

AST · строки 517–521

```
517 Инициализирует — : T(x)
520 Вызывает copy_boost_exception(this,&x)
```

<a id="sym-1638335"></a>

## boost::exception_detail::clone_impl::clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 526 · function

```
boost::exception_detail::clone_impl::clone_impl(T const & x)
```

AST · строки 526–530

```
526 Инициализирует — : T(x)
529 Вызывает copy_boost_exception(this,&x)
```

<a id="sym-1638336"></a>

## boost::exception_detail::clone_impl::~clone_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 532 · function

```
boost::exception_detail::clone_impl::~clone_impl()
```

AST · строки 532–534

```
533 Пустое тело функции.
```

<a id="sym-1638337"></a>

## boost::exception_detail::clone_impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 539 · function

```
clone_base const * boost::exception_detail::clone_impl::clone() const
```

AST · строки 539–542

```
541 Возвращает new clone_impl(*this,clone_tag())
```

<a id="sym-1638338"></a>

## boost::exception_detail::clone_impl::rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 545 · function

```
void boost::exception_detail::clone_impl::rethrow() const
```

AST · строки 545–552

```
547 Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
548   Вызывает boost::throw_exception(*this)
549   Ветка препроцессора — #else
550     Выбрасывает исключение — throw*this;
```

<a id="sym-1638339"></a>

## boost::enable_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/exception.hpp, строка 559 · function

```
exception_detail::clone_impl<T> boost::enable_current_exception(T const & x)
```

AST · строки 559–562

```
561 Возвращает exception_detail::clone_impl<T>(x)
```

<a id="sym-1638340"></a>

## boost::exception_detail::get_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 40 · function

```
ErrorInfo::value_type * boost::exception_detail::get_info::get(exception const & x)
```

AST · строки 40–52

```
42 Если ( exception_detail::error_info_container * c=x.data_.get() )
43   Если ( shared_ptr<exception_detail::error_info_base> eib = c->get(BOOST_EXCEPTION_STATIC_TYPEID(ErrorInfo)) )
45     Ветка препроцессора — #ifndef BOOST_NO_RTTI
46       Вызывает BOOST_ASSERT( 0!=dynamic_cast<ErrorInfo *>(eib.get()) )
48     Объявляет — ErrorInfo * w = static_cast<ErrorInfo *>(eib.get());
49     Возвращает &w->value()
51 Возвращает 0
```

<a id="sym-1638341"></a>

## boost::exception_detail::get_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 61 · function

```
char const ** boost::exception_detail::get_info::get(exception const & x)
```

AST · строки 61–64

```
63 Возвращает x.throw_function_ ? &x.throw_function_ : 0
```

<a id="sym-1638342"></a>

## boost::exception_detail::get_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 73 · function

```
char const ** boost::exception_detail::get_info::get(exception const & x)
```

AST · строки 73–76

```
75 Возвращает x.throw_file_ ? &x.throw_file_ : 0
```

<a id="sym-1638343"></a>

## boost::exception_detail::get_info::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 85 · function

```
int * boost::exception_detail::get_info::get(exception const & x)
```

AST · строки 85–88

```
87 Возвращает x.throw_line_!=-1 ? &x.throw_line_ : 0
```

<a id="sym-1638344"></a>

## boost::get_error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 110 · function

```
ErrorInfo::value_type const * boost::get_error_info(boost::exception const & x)
```

AST · строки 110–113

```
112 Возвращает exception_detail::get_info<ErrorInfo>::get(x)
```

<a id="sym-1638345"></a>

## boost::get_error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 117 · function

```
ErrorInfo::value_type * boost::get_error_info(boost::exception & x)
```

AST · строки 117–120

```
119 Возвращает exception_detail::get_info<ErrorInfo>::get(x)
```

<a id="sym-1638346"></a>

## boost::get_error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/get_error_info.hpp, строка 125 · function

```
exception_detail::get_error_info_return_type<E,typename ErrorInfo::value_type>::type boost::get_error_info(E & some_exception)
```

AST · строки 125–131

```
127 Если ( exception const * x = dynamic_cast<exception const *>(&some_exception) )
128   Возвращает exception_detail::get_info<ErrorInfo>::get(*x)
129 Иначе
130   Возвращает 0
```

<a id="sym-1638347"></a>

## boost::error_info_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 34 · function

```
std::string boost::error_info_name(error_info<Tag,T> const &)
```

AST · строки 34–37

```
36 Возвращает tag_type_name<Tag>()
```

<a id="sym-1638348"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 42 · function

```
std::string boost::to_string(error_info<Tag,T> const & x)
```

AST · строки 42–45

```
44 Возвращает '[' + error_info_name(x) + "] = " + to_string_stub(x.value()) + '\n'
```

<a id="sym-1638349"></a>

## boost::error_info::name_value_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 51 · function

```
std::string boost::error_info::name_value_string() const
```

Возвращает результат to_string_stub с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает to_string_stub(*this)
```

<a id="sym-1638350"></a>

## boost::exception_detail::BOOST_FINAL::error_info_container_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 65 · function

```
boost::exception_detail::BOOST_FINAL::error_info_container_impl()
```

AST · строки 65–68

```
65 Инициализирует — : count_(0)
67 Пустое тело функции.
```

<a id="sym-1638351"></a>

## boost::exception_detail::BOOST_FINAL::~error_info_container_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 70 · function

```
boost::exception_detail::BOOST_FINAL::~error_info_container_impl()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1638352"></a>

## boost::exception_detail::BOOST_FINAL::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 75 · function

```
void boost::exception_detail::BOOST_FINAL::set(shared_ptr<error_info_base> const & x,type_info_ const & typeid_)
```

AST · строки 75–80

```
77 Вызывает BOOST_ASSERT(x)
78 Записывает в info_[typeid_] значение x
79 Вызывает diagnostic_info_str_.clear()
```

<a id="sym-1638353"></a>

## boost::exception_detail::BOOST_FINAL::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 83 · function

```
shared_ptr<error_info_base> boost::exception_detail::BOOST_FINAL::get(type_info_ const & ti) const
```

AST · строки 83–92

```
85 Объявляет — error_info_map::const_iterator i=info_.find(ti);
86 Если ( info_.end()!=i )
88   Объявляет — shared_ptr<error_info_base> const & p = i->second;
89   Возвращает p
91 Возвращает shared_ptr<error_info_base>()
```

<a id="sym-1638354"></a>

## boost::exception_detail::BOOST_FINAL::diagnostic_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 95 · function

```
char const * boost::exception_detail::BOOST_FINAL::diagnostic_information(char const * header) const
```

AST · строки 95–109

```
97 Если ( header )
99   Объявляет — std::ostringstream tmp;
100   Операция — tmp << header
101   Цикл — for( error_info_map::const_iterator i=info_.begin(),end=info_.end(); i!=end; ++i )
103     Объявляет — error_info_base const & x = *i->second;
104     Операция — tmp << x.name_value_string()
106   Вызывает tmp.str().swap(diagnostic_info_str_)
108 Возвращает diagnostic_info_str_.c_str()
```

<a id="sym-1638355"></a>

## boost::exception_detail::BOOST_FINAL::error_info_container_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 120 · prototype

```
boost::exception_detail::BOOST_FINAL::error_info_container_impl(error_info_container_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638356"></a>

## boost::exception_detail::BOOST_FINAL::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 121 · prototype

```
error_info_container_impl & boost::exception_detail::BOOST_FINAL::operator =(error_info_container const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638357"></a>

## boost::exception_detail::BOOST_FINAL::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 124 · function

```
void boost::exception_detail::BOOST_FINAL::add_ref() const
```

AST · строки 124–127

```
126 Операция — ++count_
```

<a id="sym-1638358"></a>

## boost::exception_detail::BOOST_FINAL::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 130 · function

```
bool boost::exception_detail::BOOST_FINAL::release() const
```

AST · строки 130–139

```
132 Если ( --count_ )
133   Возвращает false
134 Иначе
136   Операция — delete this
137   Возвращает true
```

<a id="sym-1638359"></a>

## boost::exception_detail::BOOST_FINAL::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 142 · function

```
refcount_ptr<error_info_container> boost::exception_detail::BOOST_FINAL::clone() const
```

AST · строки 142–153

```
144 Объявляет — refcount_ptr<error_info_container> p;
145 Объявляет — error_info_container_impl * c=new error_info_container_impl;
146 Вызывает p.adopt(c)
147 Цикл — for( error_info_map::const_iterator i=info_.begin(),e=info_.end(); i!=e; ++i )
149   Объявляет — shared_ptr<error_info_base> cp(i->second->clone());
150   Вызывает c->info_.insert(std::make_pair(i->first,cp))
152 Возвращает p
```

<a id="sym-1638360"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 159 · function

```
E const & boost::exception_detail::set_info(E const & x,error_info<Tag,T> const & v)
```

AST · строки 159–168

```
161 Операция — typedef error_info<Tag,T> error_info_tag_t;
162 Объявляет — shared_ptr<error_info_tag_t> p( new error_info_tag_t(v) );
163 Объявляет — exception_detail::error_info_container * c=x.data_.get();
164 Если ( !c )
165   Вызывает x.data_.adopt(c=new exception_detail::error_info_container_impl)
166 Вызывает c->set(p,BOOST_EXCEPTION_STATIC_TYPEID(error_info_tag_t))
167 Возвращает x
```

<a id="sym-1638361"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 172 · prototype

```
E const & boost::exception_detail::set_info(E const &,error_info<Tag,T> &&)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638366)

<a id="sym-1638362"></a>

## boost::exception_detail::set_info_rv::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 184 · function

```
E const & boost::exception_detail::set_info_rv::set(E const & x,error_info<Tag,T> && v)
```

AST · строки 184–193

```
186 Операция — typedef error_info<Tag,T> error_info_tag_t;
187 Объявляет — shared_ptr<error_info_tag_t> p( new error_info_tag_t(std::move(v)) );
188 Объявляет — exception_detail::error_info_container * c=x.data_.get();
189 Если ( !c )
190   Вызывает x.data_.adopt(c=new exception_detail::error_info_container_impl)
191 Вызывает c->set(p,BOOST_EXCEPTION_STATIC_TYPEID(error_info_tag_t))
192 Возвращает x
```

<a id="sym-1638363"></a>

## boost::exception_detail::set_info_rv::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 204 · function

```
E const & boost::exception_detail::set_info_rv::set(E const & x,throw_function && y)
```

AST · строки 204–208

```
206 Записывает в x.throw_function_ значение y.v_
207 Возвращает x
```

<a id="sym-1638364"></a>

## boost::exception_detail::set_info_rv::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 219 · function

```
E const & boost::exception_detail::set_info_rv::set(E const & x,throw_file && y)
```

AST · строки 219–223

```
221 Записывает в x.throw_file_ значение y.v_
222 Возвращает x
```

<a id="sym-1638365"></a>

## boost::exception_detail::set_info_rv::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 234 · function

```
E const & boost::exception_detail::set_info_rv::set(E const & x,throw_line && y)
```

AST · строки 234–238

```
236 Записывает в x.throw_line_ значение y.v_
237 Возвращает x
```

<a id="sym-1638366"></a>

## boost::exception_detail::set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 243 · function

```
E const & boost::exception_detail::set_info(E const & x,error_info<Tag,T> && v)
```

AST · строки 243–246

```
245 Возвращает set_info_rv<error_info<Tag,T> >::template set<E>(x,std::move(v))
```

<a id="sym-1638367"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 260 · function

```
enable_if<exception_detail::derives_boost_exception<E>,E const &>::type boost::operator <<(E const & x,error_info<Tag,T> const & v)
```

Возвращает результат exception_detail::set_info с аргументами x,v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает exception_detail::set_info(x,v)
```

<a id="sym-1638368"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info.hpp, строка 269 · function

```
enable_if<exception_detail::derives_boost_exception<E>,E const &>::type boost::operator <<(E const & x,error_info<Tag,T> && v)
```

AST · строки 269–272

```
271 Возвращает exception_detail::set_info(x,std::move(v))
```

<a id="sym-1638369"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info_tuple.hpp, строка 31 · function

```
E const & boost::operator <<(E const & x,tuple<> const & v)
```

AST · строки 31–36

```
35 Возвращает x
```

<a id="sym-1638370"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info_tuple.hpp, строка 43 · function

```
E const & boost::operator <<(E const & x,tuple<error_info<Tag1,T1>> const & v)
```

AST · строки 43–49

```
48 Возвращает x << v.template get<0>()
```

<a id="sym-1638371"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info_tuple.hpp, строка 57 · function

```
E const & boost::operator <<(E const & x,tuple<error_info<Tag1,T1>,error_info<Tag2,T2>> const & v)
```

AST · строки 57–64

```
63 Возвращает x << v.template get<0>() << v.template get<1>()
```

<a id="sym-1638372"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info_tuple.hpp, строка 73 · function

```
E const & boost::operator <<(E const & x,tuple<error_info<Tag1,T1>,error_info<Tag2,T2>,error_info<Tag3,T3>> const & v)
```

AST · строки 73–81

```
80 Возвращает x << v.template get<0>() << v.template get<1>() << v.template get<2>()
```

<a id="sym-1638373"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/info_tuple.hpp, строка 91 · function

```
E const & boost::operator <<(E const & x,tuple<error_info<Tag1,T1>,error_info<Tag2,T2>,error_info<Tag3,T3>,error_info<Tag4,T4>> const & v)
```

AST · строки 91–100

```
99 Возвращает x << v.template get<0>() << v.template get<1>() << v.template get<2>() << v.template get<3>()
```

<a id="sym-1638374"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 29 · prototype

```
std::string boost::to_string(std::pair<T,U> const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638379)

<a id="sym-1638375"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 30 · prototype

```
std::string boost::to_string(std::exception const &)
```

[Разбор связанной реализации](symbols-1639.md#sym-1638380)

<a id="sym-1638376"></a>

## boost::to_string_detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 36 · prototype

```
disable_if<is_output_streamable<T>,char>::type boost::to_string_detail::to_string(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638377"></a>

## boost::to_string_detail::has_to_string_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 53 · prototype

```
T const & boost::to_string_detail::has_to_string_impl::f()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638378"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 61 · function

```
enable_if<is_output_streamable<T>,std::string>::type boost::to_string(T const & x)
```

AST · строки 61–66

```
63 Объявляет — std::ostringstream out;
64 Операция — out << x
65 Возвращает out.str()
```

<a id="sym-1638379"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 78 · function

```
std::string boost::to_string(std::pair<T,U> const & x)
```

AST · строки 78–81

```
80 Возвращает std::string("(") + to_string(x.first) + ',' + to_string(x.second) + ')'
```

<a id="sym-1638380"></a>

## boost::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string.hpp, строка 85 · function

```
std::string boost::to_string(std::exception const & x)
```

Возвращает результат x.what без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает x.what()
```

<a id="sym-1638381"></a>

## boost::exception_detail::to_string_dispatcher::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 38 · function

```
std::string boost::exception_detail::to_string_dispatcher::convert(T const & x,Stub)
```

Возвращает результат to_string с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает to_string(x)
```

<a id="sym-1638382"></a>

## boost::exception_detail::to_string_dispatcher::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 51 · function

```
std::string boost::exception_detail::to_string_dispatcher::convert(T const & x,Stub s)
```

Возвращает результат s с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает s(x)
```

<a id="sym-1638383"></a>

## boost::exception_detail::to_string_dispatcher::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 59 · function

```
std::string boost::exception_detail::to_string_dispatcher::convert(T const & x,std::string s)
```

AST · строки 59–62

```
61 Возвращает s
```

<a id="sym-1638384"></a>

## boost::exception_detail::to_string_dispatcher::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 67 · function

```
std::string boost::exception_detail::to_string_dispatcher::convert(T const & x,char const * s)
```

AST · строки 67–71

```
69 Вызывает BOOST_ASSERT(s!=0)
70 Возвращает s
```

<a id="sym-1638385"></a>

## boost::exception_detail::to_string_dispatch::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 80 · function

```
std::string boost::exception_detail::to_string_dispatch::dispatch(T const & x,Stub s)
```

AST · строки 80–83

```
82 Возвращает to_string_dispatcher<has_to_string<T>::value>::convert(x,s)
```

<a id="sym-1638386"></a>

## boost::exception_detail::string_stub_dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 89 · function

```
std::string boost::exception_detail::string_stub_dump(T const & x)
```

AST · строки 89–92

```
91 Возвращает "[ " + exception_detail::object_hex_dump(x) + " ]"
```

<a id="sym-1638387"></a>

## boost::to_string_stub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 98 · function

```
std::string boost::to_string_stub(T const & x)
```

Возвращает результат exception_detail::to_string_dispatch::dispatch с аргументами x,&exception_detail::string_stub_dump<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает exception_detail::to_string_dispatch::dispatch(x,&exception_detail::string_stub_dump<T>)
```

<a id="sym-1638388"></a>

## boost::to_string_stub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 106 · function

```
std::string boost::to_string_stub(T const & x,Stub s)
```

Возвращает результат exception_detail::to_string_dispatch::dispatch с аргументами x,s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает exception_detail::to_string_dispatch::dispatch(x,s)
```

<a id="sym-1638389"></a>

## boost::to_string_stub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/exception/to_string_stub.hpp, строка 114 · function

```
std::string boost::to_string_stub(std::pair<T,U> const & x,Stub s)
```

AST · строки 114–117

```
116 Возвращает std::string("(") + to_string_stub(x.first,s) + ',' + to_string_stub(x.second,s) + ')'
```

<a id="sym-1638390"></a>

## boost::fibers::algo::algorithm::~algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 38 · prototype

```
boost::fibers::algo::algorithm::~algorithm()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638391"></a>

## boost::fibers::algo::algorithm::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 40 · prototype

```
void boost::fibers::algo::algorithm::awakened(context *)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638392"></a>

## boost::fibers::algo::algorithm::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 42 · prototype

```
context * boost::fibers::algo::algorithm::pick_next()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638393"></a>

## boost::fibers::algo::algorithm::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 44 · prototype

```
bool boost::fibers::algo::algorithm::has_ready_fibers() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638394"></a>

## boost::fibers::algo::algorithm::suspend_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 46 · prototype

```
void boost::fibers::algo::algorithm::suspend_until(std::chrono::steady_clock::time_point const &)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638395"></a>

## boost::fibers::algo::algorithm::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 48 · prototype

```
void boost::fibers::algo::algorithm::notify()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638396"></a>

## boost::fibers::algo::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 52 · function

```
void boost::fibers::algo::intrusive_ptr_add_ref(algorithm * algo)
```

AST · строки 52–55

```
53 Вызывает BOOST_ASSERT( nullptr != algo)
54 Вызывает algo->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638397"></a>

## boost::fibers::algo::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 57 · function

```
void boost::fibers::algo::intrusive_ptr_release(algorithm * algo)
```

AST · строки 57–63

```
58 Вызывает BOOST_ASSERT( nullptr != algo)
59 Если ( 1 == algo->use_count_.fetch_sub( 1, std::memory_order_release) )
60   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
61   Операция — delete algo
```

<a id="sym-1638398"></a>

## boost::fibers::algo::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 76 · function

```
void boost::fibers::algo::intrusive_ptr_add_ref(algorithm * algo)
```

AST · строки 76–79

```
77 Вызывает BOOST_ASSERT( nullptr != algo)
78 Вызывает algo->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638399"></a>

## boost::fibers::algo::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 81 · function

```
void boost::fibers::algo::intrusive_ptr_release(algorithm * algo)
```

AST · строки 81–87

```
82 Вызывает BOOST_ASSERT( nullptr != algo)
83 Если ( 1 == algo->use_count_.fetch_sub( 1, std::memory_order_release) )
84   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
85   Операция — delete algo
```

<a id="sym-1638400"></a>

## boost::fibers::algo::algorithm_with_properties_base::property_change_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 94 · prototype

```
void boost::fibers::algo::algorithm_with_properties_base::property_change_(context * ctx,fiber_properties * props)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638401"></a>

## boost::fibers::algo::algorithm_with_properties_base::get_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 97 · prototype

```
fiber_properties * boost::fibers::algo::algorithm_with_properties_base::get_properties(context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638402"></a>

## boost::fibers::algo::algorithm_with_properties_base::set_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 98 · prototype

```
void boost::fibers::algo::algorithm_with_properties_base::set_properties(context * ctx,fiber_properties * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638403"></a>

## boost::fibers::algo::algorithm_with_properties::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 109 · function

```
void boost::fibers::algo::algorithm_with_properties::awakened(context * ctx)
```

AST · строки 109–129

```
110 Объявляет — fiber_properties * props = super::get_properties( ctx);
111 Если ( BOOST_LIKELY( nullptr == props) )
114   Записывает в props значение new_properties( ctx)
116   Вызывает BOOST_ASSERT_MSG( props, "new_properties() must return non-NULL")
118   Вызывает BOOST_ASSERT_MSG( dynamic_cast< PROPS * >( props), "new_properties() must return properties class")
120   Вызывает super::set_properties( ctx, props)
125 Вызывает props->set_algorithm( this)
128 Вызывает awakened( ctx, properties( ctx) )
```

<a id="sym-1638404"></a>

## boost::fibers::algo::algorithm_with_properties::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 132 · prototype

```
void boost::fibers::algo::algorithm_with_properties::awakened(context *,PROPS &)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638405"></a>

## boost::fibers::algo::algorithm_with_properties::properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 135 · function

```
PROPS & boost::fibers::algo::algorithm_with_properties::properties(context * ctx)
```

Границы Ctags · строки 135–137

```
136 Возвращает static_cast< PROPS & >( * super::get_properties( ctx) )
```

<a id="sym-1638406"></a>

## boost::fibers::algo::algorithm_with_properties::property_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 140 · function

```
void boost::fibers::algo::algorithm_with_properties::property_change(context *,PROPS &)
```

AST · строки 140–141

```
140 Пустое тело функции.
```

<a id="sym-1638407"></a>

## boost::fibers::algo::algorithm_with_properties::property_change_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 144 · function

```
void boost::fibers::algo::algorithm_with_properties::property_change_(context * ctx,fiber_properties * props)
```

AST · строки 144–146

```
145 Вызывает property_change( ctx, * static_cast< PROPS * >( props) )
```

<a id="sym-1638408"></a>

## boost::fibers::algo::algorithm_with_properties::new_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/algorithm.hpp, строка 151 · function

```
fiber_properties * boost::fibers::algo::algorithm_with_properties::new_properties(context * ctx)
```

AST · строки 151–153

```
152 Возвращает new PROPS( ctx)
```

<a id="sym-1638409"></a>

## boost::fibers::algo::round_robin::round_robin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 43 · prototype

```
boost::fibers::algo::round_robin::round_robin()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638410"></a>

## boost::fibers::algo::round_robin::round_robin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 45 · prototype

```
boost::fibers::algo::round_robin::round_robin(round_robin const &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638411"></a>

## boost::fibers::algo::round_robin::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 46 · prototype

```
round_robin & boost::fibers::algo::round_robin::operator =(round_robin const &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638412"></a>

## boost::fibers::algo::round_robin::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 48 · prototype

```
void boost::fibers::algo::round_robin::awakened(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638413"></a>

## boost::fibers::algo::round_robin::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 50 · prototype

```
context * boost::fibers::algo::round_robin::pick_next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638414"></a>

## boost::fibers::algo::round_robin::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 52 · prototype

```
bool boost::fibers::algo::round_robin::has_ready_fibers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638415"></a>

## boost::fibers::algo::round_robin::suspend_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 54 · prototype

```
void boost::fibers::algo::round_robin::suspend_until(std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638416"></a>

## boost::fibers::algo::round_robin::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/round_robin.hpp, строка 56 · prototype

```
void boost::fibers::algo::round_robin::notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638417"></a>

## boost::fibers::algo::shared_work::shared_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 50 · prototype

```
boost::fibers::algo::shared_work::shared_work()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638418"></a>

## boost::fibers::algo::shared_work::shared_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 52 · function

```
boost::fibers::algo::shared_work::shared_work(bool suspend)
```

AST · строки 52–54

```
52 Инициализирует — : suspend_{ suspend }
53 Пустое тело функции.
```

<a id="sym-1638419"></a>

## boost::fibers::algo::shared_work::shared_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 56 · prototype

```
boost::fibers::algo::shared_work::shared_work(shared_work const &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638420"></a>

## boost::fibers::algo::shared_work::shared_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 57 · prototype

```
boost::fibers::algo::shared_work::shared_work(shared_work &&)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638421"></a>

## boost::fibers::algo::shared_work::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 59 · prototype

```
shared_work & boost::fibers::algo::shared_work::operator =(shared_work const &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638422"></a>

## boost::fibers::algo::shared_work::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 60 · prototype

```
shared_work & boost::fibers::algo::shared_work::operator =(shared_work &&)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638423"></a>

## boost::fibers::algo::shared_work::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 62 · prototype

```
void boost::fibers::algo::shared_work::awakened(context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638424"></a>

## boost::fibers::algo::shared_work::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 64 · prototype

```
context * boost::fibers::algo::shared_work::pick_next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638425"></a>

## boost::fibers::algo::shared_work::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 66 · function

```
bool boost::fibers::algo::shared_work::has_ready_fibers() const
```

AST · строки 66–69

```
67 Объявляет — std::unique_lock< std::mutex > lock{ rqueue_mtx_ };
68 Возвращает ! rqueue_.empty() || ! lqueue_.empty()
```

<a id="sym-1638426"></a>

## boost::fibers::algo::shared_work::suspend_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 71 · prototype

```
void boost::fibers::algo::shared_work::suspend_until(std::chrono::steady_clock::time_point const & time_point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638427"></a>

## boost::fibers::algo::shared_work::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/shared_work.hpp, строка 73 · prototype

```
void boost::fibers::algo::shared_work::notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638428"></a>

## boost::fibers::algo::work_stealing::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 54 · prototype

```
void boost::fibers::algo::work_stealing::init_(std::uint32_t,std::vector<intrusive_ptr<work_stealing>> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638429"></a>

## boost::fibers::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 57 · prototype

```
boost::fibers::algo::work_stealing::work_stealing(std::uint32_t,bool=false)
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается work_stealing( std::uint32_t, bool = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1638430"></a>

## boost::fibers::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 59 · prototype

```
boost::fibers::algo::work_stealing::work_stealing(work_stealing const &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638431"></a>

## boost::fibers::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 60 · prototype

```
boost::fibers::algo::work_stealing::work_stealing(work_stealing &&)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638432"></a>

## boost::fibers::algo::work_stealing::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 62 · prototype

```
work_stealing & boost::fibers::algo::work_stealing::operator =(work_stealing const &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638433"></a>

## boost::fibers::algo::work_stealing::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 63 · prototype

```
work_stealing & boost::fibers::algo::work_stealing::operator =(work_stealing &&)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638434"></a>

## boost::fibers::algo::work_stealing::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 65 · prototype

```
void boost::fibers::algo::work_stealing::awakened(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638435"></a>

## boost::fibers::algo::work_stealing::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 67 · prototype

```
context * boost::fibers::algo::work_stealing::pick_next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638436"></a>

## boost::fibers::algo::work_stealing::steal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 69 · function

```
context * boost::fibers::algo::work_stealing::steal()
```

Возвращает результат rqueue_.steal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает rqueue_.steal()
```

<a id="sym-1638437"></a>

## boost::fibers::algo::work_stealing::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 73 · function

```
bool boost::fibers::algo::work_stealing::has_ready_fibers() const
```

AST · строки 73–75

```
74 Возвращает ! rqueue_.empty()
```

<a id="sym-1638438"></a>

## boost::fibers::algo::work_stealing::suspend_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 77 · prototype

```
void boost::fibers::algo::work_stealing::suspend_until(std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638439"></a>

## boost::fibers::algo::work_stealing::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/algo/work_stealing.hpp, строка 79 · prototype

```
void boost::fibers::algo::work_stealing::notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638440"></a>

## boost::fibers::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/barrier.hpp, строка 34 · prototype

```
boost::fibers::barrier::barrier(std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638441"></a>

## boost::fibers::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/barrier.hpp, строка 36 · prototype

```
boost::fibers::barrier::barrier(barrier const &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638442"></a>

## boost::fibers::barrier::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/barrier.hpp, строка 37 · prototype

```
barrier & boost::fibers::barrier::operator =(barrier const &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638443"></a>

## boost::fibers::barrier::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/barrier.hpp, строка 39 · prototype

```
bool boost::fibers::barrier::wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638444"></a>

## boost::fibers::buffered_channel::is_full_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 52 · function

```
bool boost::fibers::buffered_channel::is_full_() const
```

AST · строки 52–54

```
53 Возвращает cidx_ == ((pidx_ + 1) % capacity_)
```

<a id="sym-1638445"></a>

## boost::fibers::buffered_channel::is_empty_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 56 · function

```
bool boost::fibers::buffered_channel::is_empty_() const
```

Результат определяет оператор == для левого операнда cidx_ и правого операнда pidx_.

AST · строки 56–58

```
57 Возвращает cidx_ == pidx_
```

<a id="sym-1638446"></a>

## boost::fibers::buffered_channel::is_closed_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 60 · function

```
bool boost::fibers::buffered_channel::is_closed_() const
```

AST · строки 60–62

```
61 Возвращает closed_
```

<a id="sym-1638447"></a>

## boost::fibers::buffered_channel::buffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 65 · function

```
boost::fibers::buffered_channel::buffered_channel(std::size_t capacity)
```

AST · строки 65–72

```
65 Инициализирует — : capacity_{ capacity }
67 Если ( BOOST_UNLIKELY( 2 > capacity_ || 0 != ( capacity_ & (capacity_ - 1) ) ) )
68   Выбрасывает исключение — throw fiber_error{ std::make_error_code( std::errc::invalid_argument), "boost fiber: buffer capacity is invalid" };
71 Записывает в slots_ значение new slot_type[capacity_]
```

<a id="sym-1638448"></a>

## boost::fibers::buffered_channel::~buffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 74 · function

```
boost::fibers::buffered_channel::~buffered_channel()
```

AST · строки 74–77

```
75 Вызывает close()
76 Операция — delete [] slots_
```

<a id="sym-1638449"></a>

## boost::fibers::buffered_channel::buffered_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 79 · prototype

```
boost::fibers::buffered_channel::buffered_channel(buffered_channel const &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638450"></a>

## boost::fibers::buffered_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 80 · prototype

```
buffered_channel & boost::fibers::buffered_channel::operator =(buffered_channel const &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638451"></a>

## boost::fibers::buffered_channel::is_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 82 · function

```
bool boost::fibers::buffered_channel::is_closed() const
```

AST · строки 82–90

```
83 Объявляет — detail::spinlock_lock lk{splk_, std::defer_lock};
84 Цикл — for(;;)
85   Если (lk.try_lock())
86     Выходит из ближайшего цикла или switch — break;
87   Вызывает context::active()->yield()
89 Возвращает is_closed_()
```

<a id="sym-1638452"></a>

## boost::fibers::buffered_channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 92 · function

```
void boost::fibers::buffered_channel::close()
```

AST · строки 92–104

```
93 Объявляет — detail::spinlock_lock lk{splk_, std::defer_lock};
94 Цикл — for(;;)
95   Если (lk.try_lock())
96     Выходит из ближайшего цикла или switch — break;
97   Вызывает context::active()->yield()
99 Если ( ! closed_)
100   Записывает в closed_ значение true
101   Вызывает waiting_producers_.notify_all()
102   Вызывает waiting_consumers_.notify_all()
```

<a id="sym-1638453"></a>

## boost::fibers::buffered_channel::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 106 · function

```
channel_op_status boost::fibers::buffered_channel::try_push(value_type const & value)
```

AST · строки 106–123

```
107 Объявляет — detail::spinlock_lock lk{splk_, std::defer_lock};
108 Цикл — for(;;)
109   Если (lk.try_lock())
110     Выходит из ближайшего цикла или switch — break;
111   Вызывает context::active()->yield()
113 Если ( BOOST_UNLIKELY( is_closed_() ) )
114   Возвращает channel_op_status::closed
116 Если ( is_full_() )
117   Возвращает channel_op_status::full
119 Записывает в slots_[pidx_] значение value
120 Записывает в pidx_ значение (pidx_ + 1) % capacity_
121 Вызывает waiting_consumers_.notify_one()
122 Возвращает channel_op_status::success
```

<a id="sym-1638454"></a>

## boost::fibers::buffered_channel::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 125 · function

```
channel_op_status boost::fibers::buffered_channel::try_push(value_type && value)
```

AST · строки 125–143

```
127 Объявляет — detail::spinlock_lock lk{splk_, std::defer_lock};
128 Цикл — for(;;)
129   Если (lk.try_lock())
130     Выходит из ближайшего цикла или switch — break;
131   Вызывает context::active()->yield()
133 Если ( BOOST_UNLIKELY( is_closed_() ) )
134   Возвращает channel_op_status::closed
136 Если ( is_full_() )
137   Возвращает channel_op_status::full
139 Записывает в slots_[pidx_] значение std::move( value)
140 Записывает в pidx_ значение (pidx_ + 1) % capacity_
141 Вызывает waiting_consumers_.notify_one()
142 Возвращает channel_op_status::success
```

<a id="sym-1638455"></a>

## boost::fibers::buffered_channel::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 145 · function

```
channel_op_status boost::fibers::buffered_channel::push(value_type const & value)
```

AST · строки 145–165

```
146 Объявляет — context * active_ctx = context::active();
147 Цикл — for (;;)
148   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
149   Если (!lk)
150     Вызывает active_ctx->yield()
151     Переходит к следующей итерации — continue;
153   Если ( BOOST_UNLIKELY( is_closed_() ) )
154     Возвращает channel_op_status::closed
156   Если ( is_full_() )
157     Вызывает waiting_producers_.suspend_and_wait( lk, active_ctx)
158   Иначе
159     Записывает в slots_[pidx_] значение value
160     Записывает в pidx_ значение (pidx_ + 1) % capacity_
161     Вызывает waiting_consumers_.notify_one()
162     Возвращает channel_op_status::success
```

<a id="sym-1638456"></a>

## boost::fibers::buffered_channel::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 167 · function

```
channel_op_status boost::fibers::buffered_channel::push(value_type && value)
```

AST · строки 167–188

```
168 Объявляет — context * active_ctx = context::active();
169 Цикл — for (;;)
170   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
171   Если (!lk)
172     Вызывает active_ctx->yield()
173     Переходит к следующей итерации — continue;
175   Если ( BOOST_UNLIKELY( is_closed_() ) )
176     Возвращает channel_op_status::closed
178   Если ( is_full_() )
179     Вызывает waiting_producers_.suspend_and_wait( lk, active_ctx)
180   Иначе
181     Записывает в slots_[pidx_] значение std::move( value)
182     Записывает в pidx_ значение (pidx_ + 1) % capacity_
184     Вызывает waiting_consumers_.notify_one()
185     Возвращает channel_op_status::success
```

<a id="sym-1638457"></a>

## boost::fibers::buffered_channel::push_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 191 · function

```
channel_op_status boost::fibers::buffered_channel::push_wait_for(value_type const & value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 191–195

```
193 Возвращает push_wait_until( value, std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638458"></a>

## boost::fibers::buffered_channel::push_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 198 · function

```
channel_op_status boost::fibers::buffered_channel::push_wait_for(value_type && value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 198–202

```
200 Возвращает push_wait_until( std::forward< value_type >( value), std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638459"></a>

## boost::fibers::buffered_channel::push_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 205 · function

```
channel_op_status boost::fibers::buffered_channel::push_wait_until(value_type const & value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 205–229

```
207 Объявляет — context * active_ctx = context::active();
208 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
209 Цикл — for (;;)
210   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
211   Если (!lk)
212     Вызывает active_ctx->yield()
213     Переходит к следующей итерации — continue;
215   Если ( BOOST_UNLIKELY( is_closed_() ) )
216     Возвращает channel_op_status::closed
218   Если ( is_full_() )
219     Если ( ! waiting_producers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
220       Возвращает channel_op_status::timeout
222   Иначе
223     Записывает в slots_[pidx_] значение value
224     Записывает в pidx_ значение (pidx_ + 1) % capacity_
225     Вызывает waiting_consumers_.notify_one()
226     Возвращает channel_op_status::success
```

<a id="sym-1638460"></a>

## boost::fibers::buffered_channel::push_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 232 · function

```
channel_op_status boost::fibers::buffered_channel::push_wait_until(value_type && value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 232–257

```
234 Объявляет — context * active_ctx = context::active();
235 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
236 Цикл — for (;;)
237   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
238   Если (!lk)
239     Вызывает active_ctx->yield()
240     Переходит к следующей итерации — continue;
242   Если ( BOOST_UNLIKELY( is_closed_() ) )
243     Возвращает channel_op_status::closed
245   Если ( is_full_() )
246     Если ( ! waiting_producers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
247       Возвращает channel_op_status::timeout
249   Иначе
250     Записывает в slots_[pidx_] значение std::move( value)
251     Записывает в pidx_ значение (pidx_ + 1) % capacity_
253     Вызывает waiting_consumers_.notify_one()
254     Возвращает channel_op_status::success
```

<a id="sym-1638461"></a>

## boost::fibers::buffered_channel::try_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 259 · function

```
channel_op_status boost::fibers::buffered_channel::try_pop(value_type & value)
```

AST · строки 259–275

```
260 Объявляет — detail::spinlock_lock lk{splk_, std::defer_lock};
261 Цикл — for(;;)
262   Если (lk.try_lock())
263     Выходит из ближайшего цикла или switch — break;
264   Вызывает context::active()->yield()
266 Если ( is_empty_() )
267   Возвращает is_closed_() ? channel_op_status::closed : channel_op_status::empty
271 Записывает в value значение std::move( slots_[cidx_])
272 Записывает в cidx_ значение (cidx_ + 1) % capacity_
273 Вызывает waiting_producers_.notify_one()
274 Возвращает channel_op_status::success
```

<a id="sym-1638462"></a>

## boost::fibers::buffered_channel::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 277 · function

```
channel_op_status boost::fibers::buffered_channel::pop(value_type & value)
```

AST · строки 277–297

```
278 Объявляет — context * active_ctx = context::active();
279 Цикл — for (;;)
280   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
281   Если (!lk)
282     Вызывает active_ctx->yield()
283     Переходит к следующей итерации — continue;
285   Если ( is_empty_() )
286     Если ( BOOST_UNLIKELY( is_closed_() ) )
287       Возвращает channel_op_status::closed
289     Вызывает waiting_consumers_.suspend_and_wait( lk, active_ctx)
290   Иначе
291     Записывает в value значение std::move( slots_[cidx_])
292     Записывает в cidx_ значение (cidx_ + 1) % capacity_
293     Вызывает waiting_producers_.notify_one()
294     Возвращает channel_op_status::success
```

<a id="sym-1638463"></a>

## boost::fibers::buffered_channel::value_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 299 · function

```
value_type boost::fibers::buffered_channel::value_pop()
```

AST · строки 299–321

```
300 Объявляет — context * active_ctx = context::active();
301 Цикл — for (;;)
302   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
303   Если (!lk)
304     Вызывает active_ctx->yield()
305     Переходит к следующей итерации — continue;
307   Если ( is_empty_() )
308     Если ( BOOST_UNLIKELY( is_closed_() ) )
309       Выбрасывает исключение — throw fiber_error{ std::make_error_code( std::errc::operation_not_permitted), "boost fiber: channel is closed" };
313     Вызывает waiting_consumers_.suspend_and_wait( lk, active_ctx)
314   Иначе
315     Объявляет — value_type value = std::move( slots_[cidx_]);
316     Записывает в cidx_ значение (cidx_ + 1) % capacity_
317     Вызывает waiting_producers_.notify_one()
318     Возвращает value
```

<a id="sym-1638464"></a>

## boost::fibers::buffered_channel::pop_wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 324 · function

```
channel_op_status boost::fibers::buffered_channel::pop_wait_for(value_type & value,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 324–328

```
326 Возвращает pop_wait_until( value, std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638465"></a>

## boost::fibers::buffered_channel::pop_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 331 · function

```
channel_op_status boost::fibers::buffered_channel::pop_wait_until(value_type & value,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 331–355

```
333 Объявляет — context * active_ctx = context::active();
334 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
335 Цикл — for (;;)
336   Объявляет — detail::spinlock_lock lk{splk_, std::try_to_lock};
337   Если (!lk)
338     Вызывает active_ctx->yield()
339     Переходит к следующей итерации — continue;
341   Если ( is_empty_() )
342     Если ( BOOST_UNLIKELY( is_closed_() ) )
343       Возвращает channel_op_status::closed
345     Если ( ! waiting_consumers_.suspend_and_wait_until( lk, active_ctx, timeout_time))
346       Возвращает channel_op_status::timeout
348   Иначе
349     Записывает в value значение std::move( slots_[cidx_])
350     Записывает в cidx_ значение (cidx_ + 1) % capacity_
351     Вызывает waiting_producers_.notify_one()
352     Возвращает channel_op_status::success
```

<a id="sym-1638466"></a>

## boost::fibers::buffered_channel::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 364 · function

```
void boost::fibers::buffered_channel::iterator::increment_(bool initial=false)
```

AST · строки 364–374

```
365 Вызывает BOOST_ASSERT( nullptr != chan_)
366 Защищённый блок — try
367   Если ( ! initial)
368     Вызывает reinterpret_cast< value_type * >( std::addressof( storage_) )->~value_type()
370   Операция — ::new ( static_cast< void * >( std::addressof( storage_) ) ) value_type{ chan_->value_pop() }
371   Обработчик исключения — catch ( fiber_error const&)
372     Записывает в chan_ значение nullptr
```

<a id="sym-1638467"></a>

## boost::fibers::buffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 385 · prototype

```
boost::fibers::buffered_channel::iterator::iterator()
```

Явное объявление · строки 385–385

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638468"></a>

## boost::fibers::buffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 387 · function

```
boost::fibers::buffered_channel::iterator::iterator(buffered_channel<T> * chan)
```

AST · строки 387–390

```
387 Инициализирует — : chan_{ chan }
389 Вызывает increment_( true)
```

<a id="sym-1638469"></a>

## boost::fibers::buffered_channel::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 392 · function

```
boost::fibers::buffered_channel::iterator::iterator(iterator const & other)
```

AST · строки 392–394

```
392 Инициализирует — : chan_{ other.chan_ }
393 Пустое тело функции.
```

<a id="sym-1638470"></a>

## boost::fibers::buffered_channel::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 396 · function

```
iterator & boost::fibers::buffered_channel::iterator::operator =(iterator const & other)
```

Границы Ctags · строки 396–401

```
397 Если ( BOOST_LIKELY( this != & other) )
398   Записывает в chan_ значение other.chan_
400 Возвращает * this
```

<a id="sym-1638471"></a>

## boost::fibers::buffered_channel::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 403 · function

```
bool boost::fibers::buffered_channel::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.chan_ и правого операнда chan_.

AST · строки 403–405

```
404 Возвращает other.chan_ == chan_
```

<a id="sym-1638472"></a>

## boost::fibers::buffered_channel::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 407 · function

```
bool boost::fibers::buffered_channel::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.chan_ и правого операнда chan_.

AST · строки 407–409

```
408 Возвращает other.chan_ != chan_
```

<a id="sym-1638473"></a>

## boost::fibers::buffered_channel::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 411 · function

```
iterator & boost::fibers::buffered_channel::iterator::operator ++()
```

Границы Ctags · строки 411–415

```
412 Вызывает reinterpret_cast< value_type * >( std::addressof( storage_) )->~value_type()
413 Вызывает increment_()
414 Возвращает * this
```

<a id="sym-1638474"></a>

## boost::fibers::buffered_channel::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 417 · prototype

```
const iterator boost::fibers::buffered_channel::iterator::operator ++(int)
```

Явное объявление · строки 417–417

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638475"></a>

## boost::fibers::buffered_channel::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 419 · function

```
reference_t boost::fibers::buffered_channel::iterator::operator *()
```

AST · строки 419–421

```
420 Возвращает * reinterpret_cast< value_type * >( std::addressof( storage_) )
```

<a id="sym-1638476"></a>

## boost::fibers::buffered_channel::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 423 · function

```
pointer_t boost::fibers::buffered_channel::iterator::operator ->()
```

AST · строки 423–425

```
424 Возвращает reinterpret_cast< value_type * >( std::addressof( storage_) )
```

<a id="sym-1638477"></a>

## boost::fibers::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 433 · function

```
buffered_channel<T>::iterator boost::fibers::begin(buffered_channel<T> & chan)
```

AST с фрагментами · строки 433–435

```
434 Возвращает typename buffered_channel< T >::iterator( & chan)
```

<a id="sym-1638478"></a>

## boost::fibers::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/buffered_channel.hpp, строка 439 · function

```
buffered_channel<T>::iterator boost::fibers::end(buffered_channel<T> &)
```

AST с фрагментами · строки 439–441

```
440 Возвращает typename buffered_channel< T >::iterator()
```

<a id="sym-1638479"></a>

## boost::fibers::condition_variable_any::condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 52 · prototype

```
boost::fibers::condition_variable_any::condition_variable_any()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638480"></a>

## boost::fibers::condition_variable_any::~condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 54 · function

```
boost::fibers::condition_variable_any::~condition_variable_any()
```

AST · строки 54–56

```
55 Вызывает BOOST_ASSERT( wait_queue_.empty() )
```

<a id="sym-1638481"></a>

## boost::fibers::condition_variable_any::condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 58 · prototype

```
boost::fibers::condition_variable_any::condition_variable_any(condition_variable_any const &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638482"></a>

## boost::fibers::condition_variable_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 59 · prototype

```
condition_variable_any & boost::fibers::condition_variable_any::operator =(condition_variable_any const &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638483"></a>

## boost::fibers::condition_variable_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 61 · prototype

```
void boost::fibers::condition_variable_any::notify_one()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638484"></a>

## boost::fibers::condition_variable_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 63 · prototype

```
void boost::fibers::condition_variable_any::notify_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638485"></a>

## boost::fibers::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 66 · function

```
void boost::fibers::condition_variable_any::wait(LockType & lt)
```

AST с фрагментами · строки 66–84

```
67 Объявляет — context * active_ctx = context::active();
70 Объявляет — detail::spinlock_lock lk{ wait_queue_splk_ };
71 Вызывает lt.unlock()
72 Вызывает wait_queue_.suspend_and_wait( lk, active_ctx)
75 Защищённый блок — try
76   Вызывает lt.lock()
77   Ветка препроцессора — #if defined(BOOST_CONTEXT_HAS_CXXABI_H)
78   Обработчик исключения — catch ( abi::__forced_unwind const&)
79     Выбрасывает исключение — throw;
80     Операция — #endif
81   Обработчик исключения — catch (...)
82     Вызывает std::terminate()
```

<a id="sym-1638486"></a>

## boost::fibers::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 87 · function

```
void boost::fibers::condition_variable_any::wait(LockType & lt,Pred pred)
```

AST · строки 87–91

```
88 Цикл с условием — while ( ! pred() )
89   Вызывает wait( lt)
```

<a id="sym-1638487"></a>

## boost::fibers::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 94 · function

```
cv_status boost::fibers::condition_variable_any::wait_until(LockType & lt,std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST с фрагментами · строки 94–117

```
95 Объявляет — context * active_ctx = context::active();
96 Объявляет — cv_status status = cv_status::no_timeout;
97 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
100 Объявляет — detail::spinlock_lock lk{ wait_queue_splk_ };
102 Вызывает lt.unlock()
103 Если ( ! wait_queue_.suspend_and_wait_until( lk, active_ctx, timeout_time))
104   Записывает в status значение cv_status::timeout
107 Защищённый блок — try
108   Вызывает lt.lock()
109   Ветка препроцессора — #if defined(BOOST_CONTEXT_HAS_CXXABI_H)
110   Обработчик исключения — catch ( abi::__forced_unwind const&)
111     Выбрасывает исключение — throw;
112     Операция — #endif
113   Обработчик исключения — catch (...)
114     Вызывает std::terminate()
116 Возвращает status
```

<a id="sym-1638488"></a>

## boost::fibers::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 120 · function

```
bool boost::fibers::condition_variable_any::wait_until(LockType & lt,std::chrono::time_point<Clock,Duration> const & timeout_time,Pred pred)
```

AST · строки 120–128

```
122 Цикл с условием — while ( ! pred() )
123   Если ( cv_status::timeout == wait_until( lt, timeout_time) )
124     Возвращает pred()
127 Возвращает true
```

<a id="sym-1638489"></a>

## boost::fibers::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 131 · function

```
cv_status boost::fibers::condition_variable_any::wait_for(LockType & lt,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 131–134

```
132 Возвращает wait_until( lt, std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638490"></a>

## boost::fibers::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 137 · function

```
bool boost::fibers::condition_variable_any::wait_for(LockType & lt,std::chrono::duration<Rep,Period> const & timeout_duration,Pred pred)
```

AST · строки 137–141

```
138 Возвращает wait_until( lt, std::chrono::steady_clock::now() + timeout_duration, pred)
```

<a id="sym-1638491"></a>

## boost::fibers::condition_variable::condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 149 · prototype

```
boost::fibers::condition_variable::condition_variable()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638492"></a>

## boost::fibers::condition_variable::condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 151 · prototype

```
boost::fibers::condition_variable::condition_variable(condition_variable const &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638493"></a>

## boost::fibers::condition_variable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 152 · prototype

```
condition_variable & boost::fibers::condition_variable::operator =(condition_variable const &)
```

Явное объявление · строки 152–152

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638494"></a>

## boost::fibers::condition_variable::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 154 · function

```
void boost::fibers::condition_variable::notify_one()
```

Передаёт управление cnd_.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает cnd_.notify_one()
```

<a id="sym-1638495"></a>

## boost::fibers::condition_variable::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 158 · function

```
void boost::fibers::condition_variable::notify_all()
```

Передаёт управление cnd_.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–160

```
159 Вызывает cnd_.notify_all()
```

<a id="sym-1638496"></a>

## boost::fibers::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 162 · function

```
void boost::fibers::condition_variable::wait(std::unique_lock<mutex> & lt)
```

AST · строки 162–170

```
164 Вызывает BOOST_ASSERT( lt.owns_lock() )
165 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
166 Вызывает cnd_.wait( lt)
168 Вызывает BOOST_ASSERT( lt.owns_lock() )
169 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
```

<a id="sym-1638497"></a>

## boost::fibers::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 173 · function

```
void boost::fibers::condition_variable::wait(std::unique_lock<mutex> & lt,Pred pred)
```

AST · строки 173–181

```
175 Вызывает BOOST_ASSERT( lt.owns_lock() )
176 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
177 Вызывает cnd_.wait( lt, pred)
179 Вызывает BOOST_ASSERT( lt.owns_lock() )
180 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
```

<a id="sym-1638498"></a>

## boost::fibers::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 184 · function

```
cv_status boost::fibers::condition_variable::wait_until(std::unique_lock<mutex> & lt,std::chrono::time_point<Clock,Duration> const & timeout_time)
```

AST · строки 184–194

```
187 Вызывает BOOST_ASSERT( lt.owns_lock() )
188 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
189 Объявляет — cv_status result = cnd_.wait_until( lt, timeout_time);
191 Вызывает BOOST_ASSERT( lt.owns_lock() )
192 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
193 Возвращает result
```

<a id="sym-1638499"></a>

## boost::fibers::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 197 · function

```
bool boost::fibers::condition_variable::wait_until(std::unique_lock<mutex> & lt,std::chrono::time_point<Clock,Duration> const & timeout_time,Pred pred)
```

AST · строки 197–207

```
200 Вызывает BOOST_ASSERT( lt.owns_lock() )
201 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
202 Объявляет — bool result = cnd_.wait_until( lt, timeout_time, pred);
204 Вызывает BOOST_ASSERT( lt.owns_lock() )
205 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
206 Возвращает result
```

<a id="sym-1638500"></a>

## boost::fibers::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 210 · function

```
cv_status boost::fibers::condition_variable::wait_for(std::unique_lock<mutex> & lt,std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 210–220

```
213 Вызывает BOOST_ASSERT( lt.owns_lock() )
214 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
215 Объявляет — cv_status result = cnd_.wait_for( lt, timeout_duration);
217 Вызывает BOOST_ASSERT( lt.owns_lock() )
218 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
219 Возвращает result
```

<a id="sym-1638501"></a>

## boost::fibers::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/condition_variable.hpp, строка 223 · function

```
bool boost::fibers::condition_variable::wait_for(std::unique_lock<mutex> & lt,std::chrono::duration<Rep,Period> const & timeout_duration,Pred pred)
```

AST · строки 223–233

```
226 Вызывает BOOST_ASSERT( lt.owns_lock() )
227 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
228 Объявляет — bool result = cnd_.wait_for( lt, timeout_duration, pred);
230 Вызывает BOOST_ASSERT( lt.owns_lock() )
231 Вызывает BOOST_ASSERT( context::active() == lt.mutex()->owner_)
232 Возвращает result
```

<a id="sym-1638502"></a>

## boost::fibers::context::fss_data::fss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 122 · prototype

```
boost::fibers::context::fss_data::fss_data()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638503"></a>

## boost::fibers::context::fss_data::fss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 124 · function

```
boost::fibers::context::fss_data::fss_data(void * vp_,detail::fss_cleanup_function::ptr_t fn)
```

AST · строки 124–129

```
125 Инициализирует — : vp( vp_), cleanup_function(std::move( fn))
128 Вызывает BOOST_ASSERT( cleanup_function)
```

<a id="sym-1638504"></a>

## boost::fibers::context::fss_data::do_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 131 · function

```
void boost::fibers::context::fss_data::do_cleanup()
```

AST · строки 131–133

```
132 Вызывает ( * cleanup_function)( vp)
```

<a id="sym-1638505"></a>

## boost::fibers::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 167 · function

```
boost::fibers::context::context(std::size_t initial_count,type t,launch policy)
```

AST · строки 167–172

```
167 Инициализирует — : use_count_{ initial_count }, tp_{ (std::chrono::steady_clock::time_point::max)() }, type_{ t }, policy_{ policy }
171 Пустое тело функции.
```

<a id="sym-1638506"></a>

## boost::fibers::context::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 181 · prototype

```
boost::fibers::context::id::id()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638507"></a>

## boost::fibers::context::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 183 · function

```
boost::fibers::context::id::id(context * impl)
```

AST · строки 183–185

```
183 Инициализирует — : impl_{ impl }
184 Пустое тело функции.
```

<a id="sym-1638508"></a>

## boost::fibers::context::id::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 187 · function

```
bool boost::fibers::context::id::operator ==(id const & other) const
```

Результат определяет оператор == для левого операнда impl_ и правого операнда other.impl_.

AST · строки 187–189

```
188 Возвращает impl_ == other.impl_
```

<a id="sym-1638509"></a>

## boost::fibers::context::id::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 191 · function

```
bool boost::fibers::context::id::operator !=(id const & other) const
```

Результат определяет оператор != для левого операнда impl_ и правого операнда other.impl_.

AST · строки 191–193

```
192 Возвращает impl_ != other.impl_
```

<a id="sym-1638510"></a>

## boost::fibers::context::id::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 195 · function

```
bool boost::fibers::context::id::operator <(id const & other) const
```

Результат определяет оператор < для левого операнда impl_ и правого операнда other.impl_.

AST · строки 195–197

```
196 Возвращает impl_ < other.impl_
```

<a id="sym-1638511"></a>

## boost::fibers::context::id::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 199 · function

```
bool boost::fibers::context::id::operator >(id const & other) const
```

Результат определяет оператор < для левого операнда other.impl_ и правого операнда impl_.

AST · строки 199–201

```
200 Возвращает other.impl_ < impl_
```

<a id="sym-1638512"></a>

## boost::fibers::context::id::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 203 · function

```
bool boost::fibers::context::id::operator <=(id const & other) const
```

AST · строки 203–205

```
204 Возвращает ! ( * this > other)
```

<a id="sym-1638513"></a>

## boost::fibers::context::id::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 207 · function

```
bool boost::fibers::context::id::operator >=(id const & other) const
```

AST · строки 207–209

```
208 Возвращает ! ( * this < other)
```

<a id="sym-1638514"></a>

## boost::fibers::context::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 213 · function

```
std::basic_ostream<charT,traitsT> & boost::fibers::context::operator <<(std::basic_ostream<charT,traitsT> & os,id const & other)
```

AST · строки 213–218

```
214 Если ( nullptr != other.impl_)
215   Возвращает os << other.impl_
217 Возвращает os << "{not-valid}"
```

<a id="sym-1638515"></a>

## boost::fibers::context::id::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 220 · function

```
boost::fibers::context::id::operator bool() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда impl_.

Границы Ctags · строки 220–222

```
221 Возвращает nullptr != impl_
```

<a id="sym-1638516"></a>

## boost::fibers::context::id::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 224 · function

```
bool boost::fibers::context::id::operator !() const
```

Результат определяет оператор == для левого операнда nullptr и правого операнда impl_.

AST · строки 224–226

```
225 Возвращает nullptr == impl_
```

<a id="sym-1638517"></a>

## boost::fibers::context::initialize_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 230 · prototype

```
bool boost::fibers::context::initialize_thread(algo::algorithm::ptr_t algo,stack_allocator_wrapper && salloc)
```

Комментарий исходника

```
Returns true if the thread could be initialize, false otherwise (it was already initialized previously).
```

<a id="sym-1638518"></a>

## boost::fibers::context::active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 232 · prototype

```
context * boost::fibers::context::active()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1639.md#sym-1638956)

<a id="sym-1638519"></a>

## boost::fibers::context::reset_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 234 · prototype

```
void boost::fibers::context::reset_active()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638520"></a>

## boost::fibers::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 236 · prototype

```
boost::fibers::context::context(context const &)
```

Явное объявление · строки 236–236

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638521"></a>

## boost::fibers::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 237 · prototype

```
boost::fibers::context::context(context &&)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638522"></a>

## boost::fibers::context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 238 · prototype

```
context & boost::fibers::context::operator =(context const &)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638523"></a>

## boost::fibers::context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 239 · prototype

```
context & boost::fibers::context::operator =(context &&)
```

Явное объявление · строки 239–239

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638524"></a>

## boost::fibers::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 244 · function

```
bool boost::fibers::operator ==(context const & lhs,context const & rhs)
```

AST · строки 244–246

```
245 Возвращает & lhs == & rhs
```

<a id="sym-1638525"></a>

## boost::fibers::context::~context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 255 · prototype

```
boost::fibers::context::~context()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638526"></a>

## boost::fibers::context::get_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 257 · function

```
scheduler * boost::fibers::context::get_scheduler() const
```

AST · строки 257–259

```
258 Возвращает scheduler_
```

<a id="sym-1638527"></a>

## boost::fibers::context::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 261 · prototype

```
id boost::fibers::context::get_id() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638528"></a>

## boost::fibers::context::is_resumable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 263 · function

```
bool boost::fibers::context::is_resumable() const
```

AST · строки 263–265

```
264 Возвращает static_cast<bool>(c_)
```

<a id="sym-1638529"></a>

## boost::fibers::context::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 267 · prototype

```
void boost::fibers::context::resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638530"></a>

## boost::fibers::context::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 268 · prototype

```
void boost::fibers::context::resume(detail::spinlock_lock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638531"></a>

## boost::fibers::context::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 269 · prototype

```
void boost::fibers::context::resume(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638532"></a>

## boost::fibers::context::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 271 · prototype

```
void boost::fibers::context::suspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638533"></a>

## boost::fibers::context::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 272 · prototype

```
void boost::fibers::context::suspend(detail::spinlock_lock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638534"></a>

## boost::fibers::context::suspend_with_cc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 274 · prototype

```
boost::context::fiber boost::fibers::context::suspend_with_cc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638535"></a>

## boost::fibers::context::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 275 · prototype

```
boost::context::fiber boost::fibers::context::terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638536"></a>

## boost::fibers::context::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 277 · prototype

```
void boost::fibers::context::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638537"></a>

## boost::fibers::context::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 279 · prototype

```
void boost::fibers::context::yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638538"></a>

## boost::fibers::context::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 281 · prototype

```
bool boost::fibers::context::wait_until(std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638539"></a>

## boost::fibers::context::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 282 · prototype

```
bool boost::fibers::context::wait_until(std::chrono::steady_clock::time_point const &,detail::spinlock_lock &,waker &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638540"></a>

## boost::fibers::context::wake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 286 · prototype

```
bool boost::fibers::context::wake(const size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638541"></a>

## boost::fibers::context::create_waker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 288 · function

```
waker boost::fibers::context::create_waker()
```

AST · строки 288–291

```
290 Возвращает { this, ++waker_epoch_ }
```

<a id="sym-1638542"></a>

## boost::fibers::context::schedule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 293 · prototype

```
void boost::fibers::context::schedule(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638543"></a>

## boost::fibers::context::is_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 295 · function

```
bool boost::fibers::context::is_context(type t) const
```

AST · строки 295–297

```
296 Возвращает type::none != ( type_ & t)
```

<a id="sym-1638544"></a>

## boost::fibers::context::get_fss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 299 · prototype

```
void * boost::fibers::context::get_fss_data(void const * vp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638545"></a>

## boost::fibers::context::set_fss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 301 · prototype

```
void boost::fibers::context::set_fss_data(void const * vp,detail::fss_cleanup_function::ptr_t const & cleanup_fn,void * data,bool cleanup_existing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638546"></a>

## boost::fibers::context::set_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 307 · prototype

```
void boost::fibers::context::set_properties(fiber_properties * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638547"></a>

## boost::fibers::context::get_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 309 · function

```
fiber_properties * boost::fibers::context::get_properties() const
```

AST · строки 309–311

```
310 Возвращает properties_
```

<a id="sym-1638548"></a>

## boost::fibers::context::get_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 313 · function

```
launch boost::fibers::context::get_policy() const
```

AST · строки 313–315

```
314 Возвращает policy_
```

<a id="sym-1638549"></a>

## boost::fibers::context::worker_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 317 · prototype

```
bool boost::fibers::context::worker_is_linked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638550"></a>

## boost::fibers::context::ready_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 319 · prototype

```
bool boost::fibers::context::ready_is_linked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638551"></a>

## boost::fibers::context::remote_ready_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 321 · prototype

```
bool boost::fibers::context::remote_ready_is_linked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638552"></a>

## boost::fibers::context::sleep_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 323 · prototype

```
bool boost::fibers::context::sleep_is_linked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638553"></a>

## boost::fibers::context::terminated_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 325 · prototype

```
bool boost::fibers::context::terminated_is_linked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638554"></a>

## boost::fibers::context::worker_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 328 · function

```
void boost::fibers::context::worker_link(List & lst)
```

AST · строки 328–332

```
329 Операция — static_assert( std::is_same< typename List::value_traits::hook_type, detail::worker_hook >::value, "not a worker-queue");
330 Вызывает BOOST_ASSERT( ! worker_is_linked() )
331 Вызывает lst.push_back( * this)
```

<a id="sym-1638555"></a>

## boost::fibers::context::ready_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 335 · function

```
void boost::fibers::context::ready_link(List & lst)
```

AST · строки 335–339

```
336 Операция — static_assert( std::is_same< typename List::value_traits::hook_type, detail::ready_hook >::value, "not a ready-queue");
337 Вызывает BOOST_ASSERT( ! ready_is_linked() )
338 Вызывает lst.push_back( * this)
```

<a id="sym-1638556"></a>

## boost::fibers::context::remote_ready_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 342 · function

```
void boost::fibers::context::remote_ready_link(List & lst)
```

AST · строки 342–346

```
343 Операция — static_assert( std::is_same< typename List::value_traits::hook_type, detail::remote_ready_hook >::value, "not a remote-ready-queue");
344 Вызывает BOOST_ASSERT( ! remote_ready_is_linked() )
345 Вызывает lst.push_back( * this)
```

<a id="sym-1638557"></a>

## boost::fibers::context::sleep_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 349 · function

```
void boost::fibers::context::sleep_link(Set & set)
```

AST · строки 349–353

```
350 Операция — static_assert( std::is_same< typename Set::value_traits::hook_type,detail::sleep_hook >::value, "not a sleep-queue");
351 Вызывает BOOST_ASSERT( ! sleep_is_linked() )
352 Вызывает set.insert( * this)
```

<a id="sym-1638558"></a>

## boost::fibers::context::terminated_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 356 · function

```
void boost::fibers::context::terminated_link(List & lst)
```

AST · строки 356–360

```
357 Операция — static_assert( std::is_same< typename List::value_traits::hook_type, detail::terminated_hook >::value, "not a terminated-queue");
358 Вызывает BOOST_ASSERT( ! terminated_is_linked() )
359 Вызывает lst.push_back( * this)
```

<a id="sym-1638559"></a>

## boost::fibers::context::worker_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 362 · prototype

```
void boost::fibers::context::worker_unlink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638560"></a>

## boost::fibers::context::ready_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 364 · prototype

```
void boost::fibers::context::ready_unlink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638561"></a>

## boost::fibers::context::sleep_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 366 · prototype

```
void boost::fibers::context::sleep_unlink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638562"></a>

## boost::fibers::context::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 368 · prototype

```
void boost::fibers::context::detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638563"></a>

## boost::fibers::context::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 370 · prototype

```
void boost::fibers::context::attach(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638564"></a>

## boost::fibers::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 374 · function

```
void boost::fibers::intrusive_ptr_add_ref(context * ctx)
```

AST · строки 374–377

```
375 Вызывает BOOST_ASSERT( nullptr != ctx)
376 Вызывает ctx->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638565"></a>

## boost::fibers::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 379 · function

```
void boost::fibers::intrusive_ptr_release(context * ctx)
```

AST · строки 379–389

```
380 Вызывает BOOST_ASSERT( nullptr != ctx)
381 Если ( 1 == ctx->use_count_.fetch_sub( 1, std::memory_order_release) )
382   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
383   Объявляет — boost::context::fiber c = std::move( ctx->c_);
385   Вызывает ctx->~context()
387   Вызывает std::move( c).resume()
```

<a id="sym-1638566"></a>

## boost::fibers::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 403 · function

```
bool boost::fibers::operator ==(context const & lhs,context const & rhs)
```

AST · строки 403–405

```
404 Возвращает & lhs == & rhs
```

<a id="sym-1638567"></a>

## boost::fibers::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 407 · function

```
void boost::fibers::intrusive_ptr_add_ref(context * ctx)
```

AST · строки 407–410

```
408 Вызывает BOOST_ASSERT( nullptr != ctx)
409 Вызывает ctx->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638568"></a>

## boost::fibers::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 412 · function

```
void boost::fibers::intrusive_ptr_release(context * ctx)
```

AST · строки 412–422

```
413 Вызывает BOOST_ASSERT( nullptr != ctx)
414 Если ( 1 == ctx->use_count_.fetch_sub( 1, std::memory_order_release) )
415   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
416   Объявляет — boost::context::fiber c = std::move( ctx->c_);
418   Вызывает ctx->~context()
420   Вызывает std::move( c).resume()
```

<a id="sym-1638569"></a>

## boost::fibers::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 427 · function

```
bool boost::fibers::operator <(context const & l,context const & r)
```

AST · строки 427–429

```
428 Возвращает l.get_id() < r.get_id()
```

<a id="sym-1638570"></a>

## boost::fibers::worker_context::run_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 438 · function

```
boost::context::fiber boost::fibers::worker_context::run_(boost::context::fiber && c)
```

AST · строки 438–456

```
441 Объявляет — auto fn = std::move( fn_);
442 Объявляет — auto arg = std::move( arg_);
443 Ветка препроцессора — #if (defined(BOOST_USE_UCONTEXT)||defined(BOOST_USE_WINFIB))
444   Вызывает std::move( c).resume()
445   Ветка препроцессора — #else
446     Вызывает boost::ignore_unused(c)
448 Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_APPLY)
449   Вызывает boost::context::detail::apply( std::move( fn), std::move( arg) )
450   Ветка препроцессора — #else
451     Вызывает std::apply( std::move( fn), std::move( arg) )
455 Возвращает terminate()
```

<a id="sym-1638571"></a>

## boost::fibers::worker_context::worker_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 460 · function

```
boost::fibers::worker_context::worker_context(launch policy,fiber_properties * properties,boost::context::preallocated const & palloc,StackAlloc && salloc,Fn && fn,Arg...arg)
```

AST · строки 460–476

```
463 Инициализирует — : context{ 1, type::worker_context, policy }, fn_( std::forward< Fn >( fn) ), arg_( std::forward< Arg >( arg) ... )
467 Если ( properties != nullptr )
468   Вызывает set_properties(properties)
469   Вызывает properties->set_context(this)
471 Записывает в c_ значение boost::context::fiber{ std::allocator_arg, palloc, std::forward< StackAlloc >( salloc), std::bind( & worker_context::run_, this, std::placeholders::_1) }
473 Ветка препроцессора — #if (defined(BOOST_USE_UCONTEXT)||defined(BOOST_USE_WINFIB))
474   Записывает в c_ значение std::move( c_).resume()
```

<a id="sym-1638572"></a>

## boost::fibers::worker_context::worker_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 479 · function

```
boost::fibers::worker_context::worker_context(launch policy,boost::context::preallocated const & palloc,StackAlloc && salloc,Fn && fn,Arg...arg)
```

AST · строки 479–483

```
481 Инициализирует — : worker_context( policy, palloc, salloc, nullptr, std::forward<Fn>( fn ), std::forward<Arg>( arg ) ... )
482 Пустое тело функции.
```

<a id="sym-1638573"></a>

## boost::fibers::make_worker_context_with_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 488 · function

```
intrusive_ptr<context> boost::fibers::make_worker_context_with_properties(launch policy,fiber_properties * properties,StackAlloc && salloc,Fn && fn,Arg...arg)
```

AST · строки 488–511

```
492 Операция — typedef worker_context< Fn, Arg ... > context_t;
494 Объявляет — auto sctx = salloc.allocate();
496 Объявляет — void * storage = reinterpret_cast< void * >( ( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sizeof( context_t) ) ) & ~ static_cast< uintptr_t >( 0xff) );
499 Объявляет — void * stack_bottom = reinterpret_cast< void * >( reinterpret_cast< uintptr_t >( sctx.sp) - static_cast< uintptr_t >( sctx.size) );
501 Объявляет — const std::size_t size = reinterpret_cast< uintptr_t >( storage) - reinterpret_cast< uintptr_t >( stack_bottom);
503 Возвращает intrusive_ptr< context >{ new ( storage) context_t{ policy, properties, boost::context::preallocated{ storage, size, sctx }, std::forward< StackAlloc >( salloc), std::forward< Fn >( fn), std::forward< Arg >( arg) ... } }
```

<a id="sym-1638574"></a>

## boost::fibers::make_worker_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 514 · function

```
intrusive_ptr<context> boost::fibers::make_worker_context(launch policy,StackAlloc && salloc,Fn && fn,Arg...arg)
```

AST · строки 514–519

```
517 Возвращает make_worker_context_with_properties( policy, nullptr, std::forward<StackAlloc>(salloc), std::forward<Fn>( fn ), std::forward<Arg>( arg ) ... )
```

<a id="sym-1638575"></a>

## std::hash::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/context.hpp, строка 530 · prototype

```
std::size_t std::hash::operator () (::boost::fibers::context::id const & id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638576"></a>

## boost::fibers::cuda::detail::trampoline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 37 · function

```
void boost::fibers::cuda::detail::trampoline(cudaStream_t st,cudaError_t status,void * vp)
```

AST · строки 37–40

```
38 Объявляет — Rendezvous * data = static_cast< Rendezvous * >( vp);
39 Вызывает data->notify( st, status)
```

<a id="sym-1638577"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::single_stream_rendezvous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 44 · function

```
boost::fibers::cuda::detail::single_stream_rendezvous::single_stream_rendezvous(cudaStream_t st)
```

AST · строки 44–52

```
45 Объявляет — unsigned int flags = 0;
46 Объявляет — cudaError_t status = ::cudaStreamAddCallback( st, trampoline< single_stream_rendezvous >, this, flags);
47 Если ( cudaSuccess != status)
48   Записывает в st_ значение st
49   Записывает в status_ значение status
50   Записывает в done_ значение true
```

<a id="sym-1638578"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 54 · function

```
void boost::fibers::cuda::detail::single_stream_rendezvous::notify(cudaStream_t st,cudaError_t status)
```

AST · строки 54–61

```
55 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
56 Записывает в st_ значение st
57 Записывает в status_ значение status
58 Записывает в done_ значение true
59 Вызывает lk.unlock()
60 Вызывает cv_.notify_one()
```

<a id="sym-1638579"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 63 · function

```
std::tuple<cudaStream_t,cudaError_t> boost::fibers::cuda::detail::single_stream_rendezvous::wait()
```

AST · строки 63–67

```
64 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
65 Вызывает cv_.wait( lk, [this]{ return done_; })
66 Возвращает std::make_tuple( st_, status_)
```

<a id="sym-1638580"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::wait::__anon7c66913f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 65 · function

```
boost::fibers::cuda::detail::single_stream_rendezvous::wait::__anon7c66913f0102
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает done_
```

<a id="sym-1638581"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::many_streams_rendezvous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 79 · function

```
boost::fibers::cuda::detail::many_streams_rendezvous::many_streams_rendezvous(std::initializer_list<cudaStream_t> l)
```

AST · строки 79–91

```
79 Инициализирует — : stx_{ l }
81 Вызывает results_.reserve( stx_.size() )
82 Перебор — for ( cudaStream_t st : stx_)
83   Объявляет — unsigned int flags = 0;
84   Объявляет — cudaError_t status = ::cudaStreamAddCallback( st, trampoline< many_streams_rendezvous >, this, flags);
85   Если ( cudaSuccess != status)
86     Объявляет — std::unique_lock< mutex > lk{ mtx_ };
87     Вызывает stx_.erase( st)
88     Вызывает results_.push_back( std::make_tuple( st, status) )
```

<a id="sym-1638582"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 93 · function

```
void boost::fibers::cuda::detail::many_streams_rendezvous::notify(cudaStream_t st,cudaError_t status)
```

AST · строки 93–101

```
94 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
95 Вызывает stx_.erase( st)
96 Вызывает results_.push_back( std::make_tuple( st, status) )
97 Если ( stx_.empty() )
98   Вызывает lk.unlock()
99   Вызывает cv_.notify_one()
```

<a id="sym-1638583"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 103 · function

```
std::vector<std::tuple<cudaStream_t,cudaError_t>> boost::fibers::cuda::detail::many_streams_rendezvous::wait()
```

AST · строки 103–107

```
104 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
105 Вызывает cv_.wait( lk, [this]{ return stx_.empty(); })
106 Возвращает results_
```

<a id="sym-1638584"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::wait::__anon7c66913f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 105 · function

```
boost::fibers::cuda::detail::many_streams_rendezvous::wait::__anon7c66913f0202
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает stx_.empty()
```

<a id="sym-1638585"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 118 · prototype

```
void boost::fibers::cuda::waitfor_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638586"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 121 · function

```
std::tuple<cudaStream_t,cudaError_t> boost::fibers::cuda::waitfor_all(cudaStream_t st)
```

AST · строки 121–124

```
122 Объявляет — detail::single_stream_rendezvous rendezvous( st);
123 Возвращает rendezvous.wait()
```

<a id="sym-1638587"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/cuda/waitfor.hpp, строка 127 · function

```
std::vector<std::tuple<cudaStream_t,cudaError_t>> boost::fibers::cuda::waitfor_all(cudaStream_t st0,STP...stx)
```

AST · строки 127–131

```
128 Операция — static_assert( boost::fibers::detail::is_all_same< cudaStream_t, STP ...>::value, "all arguments must be of type `CUstream*`.");
129 Объявляет — detail::many_streams_rendezvous rendezvous{ st0, stx ... };
130 Возвращает rendezvous.wait()
```

<a id="sym-1638588"></a>

## boost::fibers::detail::context_spinlock_queue::resize_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 39 · function

```
void boost::fibers::detail::context_spinlock_queue::resize_()
```

AST · строки 39–51

```
40 Объявляет — slot_type * old_slots = slots_;
41 Записывает в slots_ значение new slot_type[2*capacity_]
42 Объявляет — std::size_t offset = capacity_ - cidx_;
43 Вызывает std::memcpy( slots_, old_slots + cidx_, offset * sizeof( slot_type) )
44 Если ( 0 < cidx_)
45   Вызывает std::memcpy( slots_ + offset, old_slots, pidx_ * sizeof( slot_type) )
47 Записывает в cidx_ значение 0
48 Записывает в pidx_ значение capacity_ - 1
49 Обновляет capacity_ операцией *= с 2
50 Операция — delete [] old_slots
```

<a id="sym-1638589"></a>

## boost::fibers::detail::context_spinlock_queue::is_full_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 53 · function

```
bool boost::fibers::detail::context_spinlock_queue::is_full_() const
```

AST · строки 53–55

```
54 Возвращает cidx_ == ((pidx_ + 1) % capacity_)
```

<a id="sym-1638590"></a>

## boost::fibers::detail::context_spinlock_queue::is_empty_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 57 · function

```
bool boost::fibers::detail::context_spinlock_queue::is_empty_() const
```

Результат определяет оператор == для левого операнда cidx_ и правого операнда pidx_.

AST · строки 57–59

```
58 Возвращает cidx_ == pidx_
```

<a id="sym-1638591"></a>

## boost::fibers::detail::context_spinlock_queue::context_spinlock_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 62 · function

```
boost::fibers::detail::context_spinlock_queue::context_spinlock_queue(std::size_t capacity=4096)
```

AST · строки 62–65

```
62 Инициализирует — : capacity_{ capacity }
64 Записывает в slots_ значение new slot_type[capacity_]
```

<a id="sym-1638592"></a>

## boost::fibers::detail::context_spinlock_queue::~context_spinlock_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 67 · function

```
boost::fibers::detail::context_spinlock_queue::~context_spinlock_queue()
```

AST · строки 67–69

```
68 Операция — delete [] slots_
```

<a id="sym-1638593"></a>

## boost::fibers::detail::context_spinlock_queue::context_spinlock_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 71 · prototype

```
boost::fibers::detail::context_spinlock_queue::context_spinlock_queue(context_spinlock_queue const &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638594"></a>

## boost::fibers::detail::context_spinlock_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 72 · prototype

```
context_spinlock_queue & boost::fibers::detail::context_spinlock_queue::operator =(context_spinlock_queue const &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638595"></a>

## boost::fibers::detail::context_spinlock_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 74 · function

```
bool boost::fibers::detail::context_spinlock_queue::empty() const
```

AST · строки 74–77

```
75 Объявляет — spinlock_lock lk{ splk_ };
76 Возвращает is_empty_()
```

<a id="sym-1638596"></a>

## boost::fibers::detail::context_spinlock_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 79 · function

```
void boost::fibers::detail::context_spinlock_queue::push(context * c)
```

AST · строки 79–86

```
80 Объявляет — spinlock_lock lk{ splk_ };
81 Если ( is_full_() )
82   Вызывает resize_()
84 Записывает в slots_[pidx_] значение c
85 Записывает в pidx_ значение (pidx_ + 1) % capacity_
```

<a id="sym-1638597"></a>

## boost::fibers::detail::context_spinlock_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 88 · function

```
context * boost::fibers::detail::context_spinlock_queue::pop()
```

AST · строки 88–96

```
89 Объявляет — spinlock_lock lk{ splk_ };
90 Объявляет — context * c = nullptr;
91 Если ( ! is_empty_() )
92   Записывает в c значение slots_[cidx_]
93   Записывает в cidx_ значение (cidx_ + 1) % capacity_
95 Возвращает c
```

<a id="sym-1638598"></a>

## boost::fibers::detail::context_spinlock_queue::steal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spinlock_queue.hpp, строка 98 · function

```
context * boost::fibers::detail::context_spinlock_queue::steal()
```

AST · строки 98–109

```
99 Объявляет — spinlock_lock lk{ splk_ };
100 Объявляет — context * c = nullptr;
101 Если ( ! is_empty_() )
102   Записывает в c значение slots_[cidx_]
103   Если ( c->is_context( type::pinned_context) )
104     Возвращает nullptr
106   Записывает в cidx_ значение (cidx_ + 1) % capacity_
108 Возвращает c
```

<a id="sym-1638599"></a>

## boost::fibers::detail::context_spmc_queue::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 53 · function

```
boost::fibers::detail::context_spmc_queue::array::array(std::size_t capacity)
```

AST · строки 53–59

```
53 Инициализирует — : capacity_{ capacity }, storage_{ new storage_type[capacity_] }
56 Цикл — for ( std::size_t i = 0; i < capacity_; ++i)
57   Операция — ::new ( static_cast< void * >( std::addressof( storage_[i]) ) ) atomic_type{ nullptr }
```

<a id="sym-1638600"></a>

## boost::fibers::detail::context_spmc_queue::array::~array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 61 · function

```
boost::fibers::detail::context_spmc_queue::array::~array()
```

AST · строки 61–66

```
62 Цикл — for ( std::size_t i = 0; i < capacity_; ++i)
63   Вызывает reinterpret_cast< atomic_type * >( std::addressof( storage_[i]) )->~atomic_type()
65 Операция — delete [] storage_
```

<a id="sym-1638601"></a>

## boost::fibers::detail::context_spmc_queue::array::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 68 · function

```
std::size_t boost::fibers::detail::context_spmc_queue::array::capacity() const
```

AST · строки 68–70

```
69 Возвращает capacity_
```

<a id="sym-1638602"></a>

## boost::fibers::detail::context_spmc_queue::array::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 72 · function

```
void boost::fibers::detail::context_spmc_queue::array::push(std::size_t bottom,context * ctx)
```

AST · строки 72–76

```
73 Вызывает reinterpret_cast< atomic_type * >( std::addressof( storage_[bottom % capacity_]) ) ->store( ctx, std::memory_order_relaxed)
```

<a id="sym-1638603"></a>

## boost::fibers::detail::context_spmc_queue::array::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 78 · function

```
context * boost::fibers::detail::context_spmc_queue::array::pop(std::size_t top)
```

AST · строки 78–82

```
79 Возвращает reinterpret_cast< atomic_type * >( std::addressof( storage_[top % capacity_]) ) ->load( std::memory_order_relaxed)
```

<a id="sym-1638604"></a>

## boost::fibers::detail::context_spmc_queue::array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 84 · function

```
array * boost::fibers::detail::context_spmc_queue::array::resize(std::size_t bottom,std::size_t top)
```

AST · строки 84–90

```
85 Объявляет — std::unique_ptr< array > tmp{ new array{ 2 * capacity_ } };
86 Цикл — for ( std::size_t i = top; i != bottom; ++i)
87   Вызывает tmp->push( i, pop( i) )
89 Возвращает tmp.release()
```

<a id="sym-1638605"></a>

## boost::fibers::detail::context_spmc_queue::context_spmc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 100 · function

```
boost::fibers::detail::context_spmc_queue::context_spmc_queue(std::size_t capacity=4096)
```

AST · строки 100–103

```
100 Инициализирует — : array_{ new array{ capacity } }
102 Вызывает old_arrays_.reserve( 32)
```

<a id="sym-1638606"></a>

## boost::fibers::detail::context_spmc_queue::~context_spmc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 105 · function

```
boost::fibers::detail::context_spmc_queue::~context_spmc_queue()
```

AST · строки 105–110

```
106 Перебор — for ( array * a : old_arrays_)
107   Операция — delete a
109 Операция — delete array_.load()
```

<a id="sym-1638607"></a>

## boost::fibers::detail::context_spmc_queue::context_spmc_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 112 · prototype

```
boost::fibers::detail::context_spmc_queue::context_spmc_queue(context_spmc_queue const &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638608"></a>

## boost::fibers::detail::context_spmc_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 113 · prototype

```
context_spmc_queue & boost::fibers::detail::context_spmc_queue::operator =(context_spmc_queue const &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638609"></a>

## boost::fibers::detail::context_spmc_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 115 · function

```
bool boost::fibers::detail::context_spmc_queue::empty() const
```

AST · строки 115–119

```
116 Объявляет — std::size_t bottom = bottom_.load( std::memory_order_relaxed);
117 Объявляет — std::size_t top = top_.load( std::memory_order_relaxed);
118 Возвращает bottom <= top
```

<a id="sym-1638610"></a>

## boost::fibers::detail::context_spmc_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 121 · function

```
void boost::fibers::detail::context_spmc_queue::push(context * ctx)
```

AST · строки 121–136

```
122 Объявляет — std::size_t bottom = bottom_.load( std::memory_order_relaxed);
123 Объявляет — std::size_t top = top_.load( std::memory_order_acquire);
124 Объявляет — array * a = array_.load( std::memory_order_relaxed);
125 Если ( (a->capacity() - 1) < (bottom - top) )
128   Объявляет — array * tmp = a->resize( bottom, top);
129   Вызывает old_arrays_.push_back( a)
130   Вызывает std::swap( a, tmp)
131   Вызывает array_.store( a, std::memory_order_relaxed)
133 Вызывает a->push( bottom, ctx)
134 Вызывает std::atomic_thread_fence( std::memory_order_release)
135 Вызывает bottom_.store( bottom + 1, std::memory_order_relaxed)
```

<a id="sym-1638611"></a>

## boost::fibers::detail::context_spmc_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 138 · function

```
context * boost::fibers::detail::context_spmc_queue::pop()
```

AST · строки 138–164

```
139 Объявляет — std::size_t bottom = bottom_.load( std::memory_order_relaxed) - 1;
140 Объявляет — array * a = array_.load( std::memory_order_relaxed);
141 Вызывает bottom_.store( bottom, std::memory_order_relaxed)
142 Вызывает std::atomic_thread_fence( std::memory_order_seq_cst)
143 Объявляет — std::size_t top = top_.load( std::memory_order_relaxed);
144 Объявляет — context * ctx = nullptr;
145 Если ( top <= bottom)
147   Записывает в ctx значение a->pop( bottom)
148   Вызывает BOOST_ASSERT( nullptr != ctx)
149   Если ( top == bottom)
151     Если ( ! top_.compare_exchange_strong( top, top + 1, std::memory_order_seq_cst, std::memory_order_relaxed) )
155       Записывает в ctx значение nullptr
157     Вызывает bottom_.store( bottom + 1, std::memory_order_relaxed)
159 Иначе
161   Вызывает bottom_.store( bottom + 1, std::memory_order_relaxed)
163 Возвращает ctx
```

<a id="sym-1638612"></a>

## boost::fibers::detail::context_spmc_queue::steal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/context_spmc_queue.hpp, строка 166 · function

```
context * boost::fibers::detail::context_spmc_queue::steal()
```

AST · строки 166–188

```
167 Объявляет — std::size_t top = top_.load( std::memory_order_acquire);
168 Вызывает std::atomic_thread_fence( std::memory_order_seq_cst)
169 Объявляет — std::size_t bottom = bottom_.load( std::memory_order_acquire);
170 Объявляет — context * ctx = nullptr;
171 Если ( top < bottom)
173   Объявляет — array * a = array_.load( std::memory_order_consume);
174   Записывает в ctx значение a->pop( top)
175   Вызывает BOOST_ASSERT( nullptr != ctx)
177   Если ( ctx->is_context( type::pinned_context) )
178     Возвращает nullptr
180   Если ( ! top_.compare_exchange_strong( top, top + 1, std::memory_order_seq_cst, std::memory_order_relaxed) )
184     Возвращает nullptr
187 Возвращает ctx
```

<a id="sym-1638613"></a>

## boost::fibers::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/convert.hpp, строка 26 · function

```
std::chrono::steady_clock::time_point boost::fibers::detail::convert(std::chrono::steady_clock::time_point const & timeout_time)
```

AST · строки 26–29

```
28 Возвращает timeout_time
```

<a id="sym-1638614"></a>

## boost::fibers::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/convert.hpp, строка 32 · function

```
std::chrono::steady_clock::time_point boost::fibers::detail::convert(std::chrono::time_point<Clock,Duration> const & timeout_time)
```

AST · строки 32–35

```
34 Возвращает std::chrono::steady_clock::now() + ( timeout_time - Clock::now() )
```

<a id="sym-1638615"></a>

## boost::fibers::detail::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/data.hpp, строка 31 · function

```
boost::fibers::detail::data_t::data_t(context * from_)
```

AST · строки 31–33

```
31 Инициализирует — : from{ from_ }
32 Пустое тело функции.
```

<a id="sym-1638616"></a>

## boost::fibers::detail::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/data.hpp, строка 35 · function

```
boost::fibers::detail::data_t::data_t(spinlock_lock * lk_,context * from_)
```

AST · строки 35–39

```
36 Инициализирует — : lk{ lk_ }, from{ from_ }
38 Пустое тело функции.
```

<a id="sym-1638617"></a>

## boost::fibers::detail::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/data.hpp, строка 41 · function

```
boost::fibers::detail::data_t::data_t(context * ctx_,context * from_)
```

AST · строки 41–45

```
42 Инициализирует — : ctx{ ctx_ }, from{ from_ }
44 Пустое тело функции.
```

<a id="sym-1638618"></a>

## boost::fibers::detail::decay_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/decay_copy.hpp, строка 26 · function

```
std::decay<T>::type boost::fibers::detail::decay_copy(T && t)
```

AST · строки 26–28

```
27 Возвращает std::forward< T >( t)
```

<a id="sym-1638619"></a>

## boost::fibers::detail::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/exchange.hpp, строка 24 · function

```
T boost::fibers::detail::exchange(T & t,U && nv)
```

AST · строки 24–28

```
25 Объявляет — T ov = std::move( t);
26 Записывает в t значение std::forward< U >( nv)
27 Возвращает ov
```

<a id="sym-1638620"></a>

## boost::fibers::detail::fss_cleanup_function::fss_cleanup_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/fss.hpp, строка 33 · prototype

```
boost::fibers::detail::fss_cleanup_function::fss_cleanup_function()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638621"></a>

## boost::fibers::detail::fss_cleanup_function::~fss_cleanup_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/fss.hpp, строка 35 · prototype

```
boost::fibers::detail::fss_cleanup_function::~fss_cleanup_function()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638622"></a>

## boost::fibers::detail::fss_cleanup_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/fss.hpp, строка 37 · prototype

```
void boost::fibers::detail::fss_cleanup_function::operator ()(void * data)
```

Явное объявление · строки 37–37

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1638623"></a>

## boost::fibers::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/fss.hpp, строка 40 · function

```
void boost::fibers::detail::intrusive_ptr_add_ref(fss_cleanup_function * p)
```

Передаёт управление p->use_count_.fetch_add с аргументами  1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 40–42

```
41 Вызывает p->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638624"></a>

## boost::fibers::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/fss.hpp, строка 45 · function

```
void boost::fibers::detail::intrusive_ptr_release(fss_cleanup_function * p)
```

AST · строки 45–50

```
46 Если ( 1 == p->use_count_.fetch_sub( 1, std::memory_order_release) )
47   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
48   Операция — delete p
```

<a id="sym-1638625"></a>

## boost::fibers::detail::sys_futex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/futex.hpp, строка 38 · function

```
BOOST_FORCEINLINE int boost::fibers::detail::sys_futex(void * addr,std::int32_t op,std::int32_t x)
```

AST · строки 38–51

```
39 Ветка препроцессора — #if BOOST_OS_BSD_OPEN
40   Возвращает ::futex ( static_cast< volatile uint32_t* >(addr), static_cast< int >(op), x, nullptr, nullptr )
48   Ветка препроцессора — #else
49     Возвращает ::syscall( SYS_futex, addr, op, x, nullptr, nullptr, 0)
```

<a id="sym-1638626"></a>

## boost::fibers::detail::futex_wake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/futex.hpp, строка 54 · function

```
BOOST_FORCEINLINE int boost::fibers::detail::futex_wake(std::atomic<std::int32_t> * addr)
```

AST · строки 54–56

```
55 Возвращает 0 <= sys_futex( static_cast< void * >( addr), FUTEX_WAKE_PRIVATE, 1) ? 0 : -1
```

<a id="sym-1638627"></a>

## boost::fibers::detail::futex_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/futex.hpp, строка 59 · function

```
BOOST_FORCEINLINE int boost::fibers::detail::futex_wait(std::atomic<std::int32_t> * addr,std::int32_t x)
```

AST · строки 59–61

```
60 Возвращает 0 <= sys_futex( static_cast< void * >( addr), FUTEX_WAIT_PRIVATE, x) ? 0 : -1
```

<a id="sym-1638628"></a>

## boost::fibers::detail::rtm_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/rtm.hpp, строка 41 · function

```
BOOST_FORCEINLINE std::uint32_t boost::fibers::detail::rtm_begin()
```

AST · строки 41–51

```
42 Объявляет — std::uint32_t result = rtm_status::success;
43 Операция — __asm__ __volatile__ ( ".byte 0xc7,0xf8 ; .long 0" : "+a" (result) : : "memory" )
50 Возвращает result
```

<a id="sym-1638629"></a>

## boost::fibers::detail::rtm_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/rtm.hpp, строка 54 · function

```
BOOST_FORCEINLINE void boost::fibers::detail::rtm_end()
```

AST · строки 54–62

```
55 Операция — __asm__ __volatile__ ( ".byte 0x0f,0x01,0xd5" : : : "memory" )
```

<a id="sym-1638630"></a>

## boost::fibers::detail::rtm_abort_lock_not_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/rtm.hpp, строка 65 · function

```
BOOST_FORCEINLINE void boost::fibers::detail::rtm_abort_lock_not_free()
```

AST · строки 65–73

```
66 Операция — __asm__ __volatile__ ( ".byte 0xc6,0xf8,0xff" : : : "memory" )
```

<a id="sym-1638631"></a>

## boost::fibers::detail::rtm_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/rtm.hpp, строка 76 · function

```
BOOST_FORCEINLINE bool boost::fibers::detail::rtm_test()
```

AST · строки 76–86

```
77 Объявляет — bool result;
78 Операция — __asm__ __volatile__ ( ".byte 0x0f,0x01,0xd6; setz %0" : "=q" (result) : : "memory" )
85 Возвращает result
```

<a id="sym-1638632"></a>

## boost::fibers::detail::spinlock::spinlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 37 · function

```
boost::fibers::detail::spinlock::spinlock()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1638633"></a>

## boost::fibers::detail::spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 38 · function

```
void boost::fibers::detail::spinlock::lock()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1638634"></a>

## boost::fibers::detail::spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 39 · function

```
void boost::fibers::detail::spinlock::unlock()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1638635"></a>

## boost::fibers::detail::spinlock_lock::spinlock_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 43 · function

```
boost::fibers::detail::spinlock_lock::spinlock_lock(spinlock &)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1638636"></a>

## boost::fibers::detail::spinlock_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 44 · function

```
void boost::fibers::detail::spinlock_lock::lock()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1638637"></a>

## boost::fibers::detail::spinlock_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock.hpp, строка 45 · function

```
void boost::fibers::detail::spinlock_lock::unlock()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1638638"></a>

## boost::fibers::detail::spinlock_rtm::spinlock_rtm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 32 · prototype

```
boost::fibers::detail::spinlock_rtm::spinlock_rtm()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638639"></a>

## boost::fibers::detail::spinlock_rtm::spinlock_rtm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 34 · prototype

```
boost::fibers::detail::spinlock_rtm::spinlock_rtm(spinlock_rtm const &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638640"></a>

## boost::fibers::detail::spinlock_rtm::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 35 · prototype

```
spinlock_rtm & boost::fibers::detail::spinlock_rtm::operator =(spinlock_rtm const &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638641"></a>

## boost::fibers::detail::spinlock_rtm::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 37 · function

```
void boost::fibers::detail::spinlock_rtm::lock()
```

AST · строки 37–100

```
38 Объявляет — static thread_local std::minstd_rand generator{ std::random_device{}() };
39 Объявляет — std::size_t collisions = 0 ;
40 Цикл — for ( std::size_t retries = 0; retries < BOOST_FIBERS_RETRY_THRESHOLD; ++retries)
41   Объявляет — std::uint32_t status;
42   Если ( rtm_status::success == ( status = rtm_begin() ) )
44     Если ( spinlock_status::unlocked == splk_.state_.load( std::memory_order_relaxed) )
46       Завершает вызов без значения
50     Вызывает rtm_abort_lock_not_free()
53   Если ( rtm_status::none != (status & rtm_status::may_retry) || rtm_status::none != (status & rtm_status::memory_conflict) )
57     Если ( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD > collisions)
58       Объявляет — std::uniform_int_distribution< std::size_t > distribution{ 0, static_cast< std::size_t >( 1) << (std::min)(collisions, static_cast< std::size_t >( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD)) };
60       Объявляет — const std::size_t z = distribution( generator);
61       Операция — ++collisions
62       Цикл — for ( std::size_t i = 0; i < z; ++i)
63         Вызывает cpu_relax()
65     Иначе
66       Вызывает std::this_thread::yield()
68   Иначе
68     Если ( rtm_status::none != (status & rtm_status::explicit_abort) && rtm_status::none == (status & rtm_status::nested_abort) )
73       Объявляет — std::size_t count = 0;
74       Цикл с условием — while ( spinlock_status::locked == splk_.state_.load( std::memory_order_relaxed) )
75         Если ( BOOST_FIBERS_SPIN_BEFORE_SLEEP0 > count)
76           Операция — ++count
77           Вызывает cpu_relax()
78         Иначе
78           Если ( BOOST_FIBERS_SPIN_BEFORE_YIELD > count)
79             Операция — ++count
80             Объявляет — static constexpr std::chrono::microseconds us0{ 0 };
81             Вызывает std::this_thread::sleep_for( us0)
82             Ветка препроцессора — #if 0
83               Объявляет — using namespace std::chrono_literals;
84               Вызывает std::this_thread::sleep_for( 0ms)
86           Иначе
87             Вызывает std::this_thread::yield()
90     Иначе
96       Выходит из ближайшего цикла или switch — break;
99 Вызывает splk_.lock()
```

<a id="sym-1638642"></a>

## boost::fibers::detail::spinlock_rtm::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 102 · function

```
bool boost::fibers::detail::spinlock_rtm::try_lock()
```

AST · строки 102–114

```
103 Если ( rtm_status::success != rtm_begin() )
104   Возвращает false
108 Если ( spinlock_status::unlocked != splk_.state_.load( std::memory_order_relaxed) )
111   Вызывает rtm_abort_lock_not_free()
113 Возвращает true
```

<a id="sym-1638643"></a>

## boost::fibers::detail::spinlock_rtm::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_rtm.hpp, строка 116 · function

```
void boost::fibers::detail::spinlock_rtm::unlock()
```

AST · строки 116–122

```
117 Если ( spinlock_status::unlocked == splk_.state_.load( std::memory_order_acquire) )
118   Вызывает rtm_end()
119 Иначе
120   Вызывает splk_.unlock()
```

<a id="sym-1638644"></a>

## boost::fibers::detail::spinlock_ttas::spinlock_ttas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 37 · prototype

```
boost::fibers::detail::spinlock_ttas::spinlock_ttas()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638645"></a>

## boost::fibers::detail::spinlock_ttas::spinlock_ttas

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 39 · prototype

```
boost::fibers::detail::spinlock_ttas::spinlock_ttas(spinlock_ttas const &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638646"></a>

## boost::fibers::detail::spinlock_ttas::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 40 · prototype

```
spinlock_ttas & boost::fibers::detail::spinlock_ttas::operator =(spinlock_ttas const &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638647"></a>

## boost::fibers::detail::spinlock_ttas::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 42 · function

```
void boost::fibers::detail::spinlock_ttas::lock()
```

AST · строки 42–105

```
43 Объявляет — static thread_local std::minstd_rand generator{ std::random_device{}() };
44 Объявляет — std::size_t collisions = 0 ;
45 Цикл — for (;;)
51   Объявляет — std::size_t retries = 0;
57   Цикл с условием — while ( spinlock_status::locked == state_.load( std::memory_order_relaxed) )
58     Ветка препроцессора — #if !defined(BOOST_FIBERS_SPIN_SINGLE_CORE)
59       Если ( BOOST_FIBERS_SPIN_BEFORE_SLEEP0 > retries)
60         Операция — ++retries
66         Вызывает cpu_relax()
67       Иначе
67         Если ( BOOST_FIBERS_SPIN_BEFORE_YIELD > retries)
68           Операция — ++retries
73           Объявляет — static constexpr std::chrono::microseconds us0{ 0 };
74           Вызывает std::this_thread::sleep_for( us0)
75         Иначе
79           Вызывает std::this_thread::yield()
81       Ветка препроцессора — #else
82         Вызывает std::this_thread::yield()
87   Если ( spinlock_status::locked == state_.exchange( spinlock_status::locked, std::memory_order_acquire) )
91     Объявляет — std::uniform_int_distribution< std::size_t > distribution{ 0, static_cast< std::size_t >( 1) << (std::min)(collisions, static_cast< std::size_t >( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD)) };
93     Объявляет — const std::size_t z = distribution( generator);
94     Операция — ++collisions
95     Цикл — for ( std::size_t i = 0; i < z; ++i)
98       Вызывает cpu_relax()
100   Иначе
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1638648"></a>

## boost::fibers::detail::spinlock_ttas::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 107 · function

```
bool boost::fibers::detail::spinlock_ttas::try_lock()
```

AST · строки 107–109

```
108 Возвращает spinlock_status::unlocked == state_.exchange( spinlock_status::locked, std::memory_order_acquire)
```

<a id="sym-1638649"></a>

## boost::fibers::detail::spinlock_ttas::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas.hpp, строка 111 · function

```
void boost::fibers::detail::spinlock_ttas::unlock()
```

Передаёт управление state_.store с аргументами  spinlock_status::unlocked, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
112 Вызывает state_.store( spinlock_status::unlocked, std::memory_order_release)
```

<a id="sym-1638650"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::spinlock_ttas_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 38 · prototype

```
boost::fibers::detail::spinlock_ttas_adaptive::spinlock_ttas_adaptive()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638651"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::spinlock_ttas_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 40 · prototype

```
boost::fibers::detail::spinlock_ttas_adaptive::spinlock_ttas_adaptive(spinlock_ttas_adaptive const &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638652"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 41 · prototype

```
spinlock_ttas_adaptive & boost::fibers::detail::spinlock_ttas_adaptive::operator =(spinlock_ttas_adaptive const &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638653"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 43 · function

```
void boost::fibers::detail::spinlock_ttas_adaptive::lock()
```

AST · строки 43–112

```
44 Объявляет — static thread_local std::minstd_rand generator{ std::random_device{}() };
45 Объявляет — std::size_t collisions = 0 ;
46 Цикл — for (;;)
47   Объявляет — std::size_t retries = 0;
48   Объявляет — const std::size_t prev_retries = retries_.load( std::memory_order_relaxed);
49   Объявляет — const std::size_t max_relax_retries = (std::min)( static_cast< std::size_t >( BOOST_FIBERS_SPIN_BEFORE_SLEEP0), 2 * prev_retries + 10);
51   Объявляет — const std::size_t max_sleep_retries = (std::min)( static_cast< std::size_t >( BOOST_FIBERS_SPIN_BEFORE_YIELD), 2 * prev_retries + 10);
63   Цикл с условием — while ( spinlock_status::locked == state_.load( std::memory_order_relaxed) )
64     Ветка препроцессора — #if !defined(BOOST_FIBERS_SPIN_SINGLE_CORE)
65       Если ( max_relax_retries > retries)
66         Операция — ++retries
72         Вызывает cpu_relax()
73       Иначе
73         Если ( max_sleep_retries > retries)
74           Операция — ++retries
79           Объявляет — static constexpr std::chrono::microseconds us0{ 0 };
80           Вызывает std::this_thread::sleep_for( us0)
81         Иначе
85           Вызывает std::this_thread::yield()
87       Ветка препроцессора — #else
88         Вызывает std::this_thread::yield()
93   Если ( spinlock_status::locked == state_.exchange( spinlock_status::locked, std::memory_order_acquire) )
97     Объявляет — std::uniform_int_distribution< std::size_t > distribution{ 0, static_cast< std::size_t >( 1) << (std::min)(collisions, static_cast< std::size_t >( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD)) };
99     Объявляет — const std::size_t z = distribution( generator);
100     Операция — ++collisions
101     Цикл — for ( std::size_t i = 0; i < z; ++i)
104       Вызывает cpu_relax()
106   Иначе
107     Вызывает retries_.store( prev_retries + (retries - prev_retries) / 8, std::memory_order_relaxed)
109     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1638654"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 114 · function

```
bool boost::fibers::detail::spinlock_ttas_adaptive::try_lock()
```

AST · строки 114–116

```
115 Возвращает spinlock_status::unlocked == state_.exchange( spinlock_status::locked, std::memory_order_acquire)
```

<a id="sym-1638655"></a>

## boost::fibers::detail::spinlock_ttas_adaptive::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive.hpp, строка 118 · function

```
void boost::fibers::detail::spinlock_ttas_adaptive::unlock()
```

Передаёт управление state_.store с аргументами  spinlock_status::unlocked, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 118–120

```
119 Вызывает state_.store( spinlock_status::unlocked, std::memory_order_release)
```

<a id="sym-1638656"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::spinlock_ttas_adaptive_futex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 37 · prototype

```
boost::fibers::detail::spinlock_ttas_adaptive_futex::spinlock_ttas_adaptive_futex()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638657"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::spinlock_ttas_adaptive_futex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 39 · prototype

```
boost::fibers::detail::spinlock_ttas_adaptive_futex::spinlock_ttas_adaptive_futex(spinlock_ttas_adaptive_futex const &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638658"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 40 · prototype

```
spinlock_ttas_adaptive_futex & boost::fibers::detail::spinlock_ttas_adaptive_futex::operator =(spinlock_ttas_adaptive_futex const &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638659"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 42 · function

```
void boost::fibers::detail::spinlock_ttas_adaptive_futex::lock()
```

AST · строки 42–120

```
43 Объявляет — static thread_local std::minstd_rand generator{ std::random_device{}() };
44 Объявляет — std::int32_t collisions = 0, retries = 0, expected = 0;
45 Объявляет — const std::int32_t prev_retries = retries_.load( std::memory_order_relaxed);
46 Объявляет — const std::int32_t max_relax_retries = (std::min)( static_cast< std::int32_t >( BOOST_FIBERS_SPIN_BEFORE_SLEEP0), 2 * prev_retries + 10);
48 Объявляет — const std::int32_t max_sleep_retries = (std::min)( static_cast< std::int32_t >( BOOST_FIBERS_SPIN_BEFORE_YIELD), 2 * prev_retries + 10);
51 Цикл с условием — while ( retries++ < BOOST_FIBERS_RETRY_THRESHOLD)
62   Если ( 0 != ( expected = value_.load( std::memory_order_relaxed) ) )
63     Ветка препроцессора — #if !defined(BOOST_FIBERS_SPIN_SINGLE_CORE)
64       Если ( max_relax_retries > retries)
70         Вызывает cpu_relax()
71       Иначе
71         Если ( max_sleep_retries > retries)
76           Объявляет — static constexpr std::chrono::microseconds us0{ 0 };
77           Вызывает std::this_thread::sleep_for( us0)
78         Иначе
82           Вызывает std::this_thread::yield()
84       Ветка препроцессора — #else
88         Вызывает std::this_thread::yield()
90   Иначе
90     Если ( ! value_.compare_exchange_strong( expected, 1, std::memory_order_acquire) )
94       Объявляет — std::uniform_int_distribution< std::int32_t > distribution{ 0, static_cast< std::int32_t >( 1) << (std::min)(collisions, static_cast< std::int32_t >( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD)) };
96       Объявляет — const std::int32_t z = distribution( generator);
97       Операция — ++collisions
98       Цикл — for ( std::int32_t i = 0; i < z; ++i)
101         Вызывает cpu_relax()
103     Иначе
105       Вызывает retries_.store( prev_retries + (retries - prev_retries) / 8, std::memory_order_relaxed)
106       Завершает вызов без значения
111 Если ( 2 != expected)
112   Записывает в expected значение value_.exchange( 2, std::memory_order_acquire)
114 Цикл с условием — while ( 0 != expected)
115   Вызывает futex_wait( & value_, 2)
116   Записывает в expected значение value_.exchange( 2, std::memory_order_acquire)
119 Вызывает retries_.store( prev_retries + (retries - prev_retries) / 8, std::memory_order_relaxed)
```

<a id="sym-1638660"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 122 · function

```
bool boost::fibers::detail::spinlock_ttas_adaptive_futex::try_lock()
```

AST · строки 122–125

```
123 Объявляет — std::int32_t expected = 0;
124 Возвращает value_.compare_exchange_strong( expected, 1, std::memory_order_acquire)
```

<a id="sym-1638661"></a>

## boost::fibers::detail::spinlock_ttas_adaptive_futex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_adaptive_futex.hpp, строка 127 · function

```
void boost::fibers::detail::spinlock_ttas_adaptive_futex::unlock()
```

AST · строки 127–132

```
128 Если ( 1 != value_.fetch_sub( 1, std::memory_order_acquire) )
129   Вызывает value_.store( 0, std::memory_order_release)
130   Вызывает futex_wake( & value_)
```

<a id="sym-1638662"></a>

## boost::fibers::detail::spinlock_ttas_futex::spinlock_ttas_futex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 36 · prototype

```
boost::fibers::detail::spinlock_ttas_futex::spinlock_ttas_futex()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638663"></a>

## boost::fibers::detail::spinlock_ttas_futex::spinlock_ttas_futex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 38 · prototype

```
boost::fibers::detail::spinlock_ttas_futex::spinlock_ttas_futex(spinlock_ttas_futex const &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638664"></a>

## boost::fibers::detail::spinlock_ttas_futex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 39 · prototype

```
spinlock_ttas_futex & boost::fibers::detail::spinlock_ttas_futex::operator =(spinlock_ttas_futex const &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638665"></a>

## boost::fibers::detail::spinlock_ttas_futex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 41 · function

```
void boost::fibers::detail::spinlock_ttas_futex::lock()
```

AST · строки 41–111

```
42 Объявляет — static thread_local std::minstd_rand generator{ std::random_device{}() };
43 Объявляет — std::int32_t collisions = 0, retries = 0, expected = 0;
45 Цикл с условием — while ( retries++ < BOOST_FIBERS_RETRY_THRESHOLD)
56   Если ( 0 != ( expected = value_.load( std::memory_order_relaxed) ) )
57     Ветка препроцессора — #if !defined(BOOST_FIBERS_SPIN_SINGLE_CORE)
58       Если ( BOOST_FIBERS_SPIN_BEFORE_SLEEP0 > retries)
64         Вызывает cpu_relax()
65       Иначе
65         Если ( BOOST_FIBERS_SPIN_BEFORE_YIELD > retries)
70           Объявляет — static constexpr std::chrono::microseconds us0{ 0 };
71           Вызывает std::this_thread::sleep_for( us0)
72         Иначе
76           Вызывает std::this_thread::yield()
78       Ветка препроцессора — #else
82         Вызывает std::this_thread::yield()
84   Иначе
84     Если ( ! value_.compare_exchange_strong( expected, 1, std::memory_order_acquire) )
88       Объявляет — std::uniform_int_distribution< std::int32_t > distribution{ 0, static_cast< std::int32_t >( 1) << (std::min)(collisions, static_cast< std::int32_t >( BOOST_FIBERS_CONTENTION_WINDOW_THRESHOLD)) };
90       Объявляет — const std::int32_t z = distribution( generator);
91       Операция — ++collisions
92       Цикл — for ( std::int32_t i = 0; i < z; ++i)
95         Вызывает cpu_relax()
97     Иначе
99       Завершает вызов без значения
104 Если ( 2 != expected)
105   Записывает в expected значение value_.exchange( 2, std::memory_order_acquire)
107 Цикл с условием — while ( 0 != expected)
108   Вызывает futex_wait( & value_, 2)
109   Записывает в expected значение value_.exchange( 2, std::memory_order_acquire)
```

<a id="sym-1638666"></a>

## boost::fibers::detail::spinlock_ttas_futex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 113 · function

```
bool boost::fibers::detail::spinlock_ttas_futex::try_lock()
```

AST · строки 113–116

```
114 Объявляет — std::int32_t expected = 0;
115 Возвращает value_.compare_exchange_strong( expected, 1, std::memory_order_acquire)
```

<a id="sym-1638667"></a>

## boost::fibers::detail::spinlock_ttas_futex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/spinlock_ttas_futex.hpp, строка 118 · function

```
void boost::fibers::detail::spinlock_ttas_futex::unlock()
```

AST · строки 118–123

```
119 Если ( 1 != value_.fetch_sub( 1, std::memory_order_acquire) )
120   Вызывает value_.store( 0, std::memory_order_release)
121   Вызывает futex_wake( & value_)
```

<a id="sym-1638668"></a>

## boost::fibers::detail::thread_barrier::thread_barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/thread_barrier.hpp, строка 36 · function

```
boost::fibers::detail::thread_barrier::thread_barrier(std::size_t initial)
```

AST · строки 36–40

```
36 Инициализирует — : initial_{ initial }, current_{ initial_ }
39 Вызывает BOOST_ASSERT ( 0 != initial)
```

<a id="sym-1638669"></a>

## boost::fibers::detail::thread_barrier::thread_barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/thread_barrier.hpp, строка 42 · prototype

```
boost::fibers::detail::thread_barrier::thread_barrier(thread_barrier const &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638670"></a>

## boost::fibers::detail::thread_barrier::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/thread_barrier.hpp, строка 43 · prototype

```
thread_barrier & boost::fibers::detail::thread_barrier::operator =(thread_barrier const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638671"></a>

## boost::fibers::detail::thread_barrier::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/thread_barrier.hpp, строка 45 · function

```
bool boost::fibers::detail::thread_barrier::wait()
```

AST · строки 45–57

```
46 Объявляет — std::unique_lock< std::mutex > lk( mtx_);
47 Объявляет — const bool cycle = cycle_;
48 Если ( 0 == --current_)
49   Записывает в cycle_ значение ! cycle_
50   Записывает в current_ значение initial_
51   Вызывает lk.unlock()
52   Вызывает cond_.notify_all()
53   Возвращает true
55 Вызывает cond_.wait( lk, [&](){ return cycle != cycle_; })
56 Возвращает false
```

<a id="sym-1638672"></a>

## boost::fibers::detail::thread_barrier::wait::__anoncb82d7f70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/detail/thread_barrier.hpp, строка 55 · function

```
boost::fibers::detail::thread_barrier::wait::__anoncb82d7f70102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&]
55 Возвращает cycle != cycle_
```

<a id="sym-1638673"></a>

## boost::fibers::fiber_error::fiber_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 30 · function

```
boost::fibers::fiber_error::fiber_error(std::error_code ec)
```

AST с фрагментами · строки 30–31

```
30 Инициализирует — : std::system_error{ ec }
31 Пустое тело функции.
```

<a id="sym-1638674"></a>

## boost::fibers::fiber_error::fiber_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 34 · function

```
boost::fibers::fiber_error::fiber_error(std::error_code ec,const char * what_arg)
```

AST с фрагментами · строки 34–35

```
34 Инициализирует — : std::system_error{ ec, what_arg }
35 Пустое тело функции.
```

<a id="sym-1638675"></a>

## boost::fibers::fiber_error::fiber_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 38 · function

```
boost::fibers::fiber_error::fiber_error(std::error_code ec,std::string const & what_arg)
```

AST с фрагментами · строки 38–39

```
38 Инициализирует — : std::system_error{ ec, what_arg }
39 Пустое тело функции.
```

<a id="sym-1638676"></a>

## boost::fibers::fiber_error::~fiber_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 42 · prototype

```
boost::fibers::fiber_error::~fiber_error()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638677"></a>

## boost::fibers::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 47 · function

```
boost::fibers::lock_error::lock_error(std::error_code ec)
```

AST · строки 47–49

```
47 Инициализирует — : fiber_error{ ec }
48 Пустое тело функции.
```

<a id="sym-1638678"></a>

## boost::fibers::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 51 · function

```
boost::fibers::lock_error::lock_error(std::error_code ec,const char * what_arg)
```

AST · строки 51–53

```
51 Инициализирует — : fiber_error{ ec, what_arg }
52 Пустое тело функции.
```

<a id="sym-1638679"></a>

## boost::fibers::lock_error::lock_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 55 · function

```
boost::fibers::lock_error::lock_error(std::error_code ec,std::string const & what_arg)
```

AST · строки 55–57

```
55 Инициализирует — : fiber_error{ ec, what_arg }
56 Пустое тело функции.
```

<a id="sym-1638680"></a>

## boost::fibers::future_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 68 · prototype

```
BOOST_FIBERS_DECL std::error_category const & boost::fibers::future_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638681"></a>

## std::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 79 · function

```
std::error_code std::make_error_code(boost::fibers::future_errc e)
```

AST · строки 79–81

```
80 Возвращает std::error_code{ static_cast< int >( e), boost::fibers::future_category() }
```

<a id="sym-1638682"></a>

## std::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 84 · function

```
std::error_condition std::make_error_condition(boost::fibers::future_errc e)
```

AST · строки 84–86

```
85 Возвращает std::error_condition{ static_cast< int >( e), boost::fibers::future_category() }
```

<a id="sym-1638683"></a>

## boost::fibers::future_error::future_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 95 · function

```
boost::fibers::future_error::future_error(std::error_code ec)
```

AST · строки 95–97

```
95 Инициализирует — : fiber_error{ ec }
96 Пустое тело функции.
```

<a id="sym-1638684"></a>

## boost::fibers::future_uninitialized::future_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 102 · function

```
boost::fibers::future_uninitialized::future_uninitialized()
```

AST · строки 102–104

```
102 Инициализирует — : future_error{ std::make_error_code( future_errc::no_state) }
103 Пустое тело функции.
```

<a id="sym-1638685"></a>

## boost::fibers::future_already_retrieved::future_already_retrieved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 109 · function

```
boost::fibers::future_already_retrieved::future_already_retrieved()
```

AST · строки 109–111

```
109 Инициализирует — : future_error{ std::make_error_code( future_errc::future_already_retrieved) }
110 Пустое тело функции.
```

<a id="sym-1638686"></a>

## boost::fibers::broken_promise::broken_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 116 · function

```
boost::fibers::broken_promise::broken_promise()
```

AST · строки 116–118

```
116 Инициализирует — : future_error{ std::make_error_code( future_errc::broken_promise) }
117 Пустое тело функции.
```

<a id="sym-1638687"></a>

## boost::fibers::promise_already_satisfied::promise_already_satisfied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 123 · function

```
boost::fibers::promise_already_satisfied::promise_already_satisfied()
```

AST · строки 123–125

```
123 Инициализирует — : future_error{ std::make_error_code( future_errc::promise_already_satisfied) }
124 Пустое тело функции.
```

<a id="sym-1638688"></a>

## boost::fibers::promise_uninitialized::promise_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 130 · function

```
boost::fibers::promise_uninitialized::promise_uninitialized()
```

AST · строки 130–132

```
130 Инициализирует — : future_error{ std::make_error_code( future_errc::no_state) }
131 Пустое тело функции.
```

<a id="sym-1638689"></a>

## boost::fibers::packaged_task_uninitialized::packaged_task_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/exceptions.hpp, строка 137 · function

```
boost::fibers::packaged_task_uninitialized::packaged_task_uninitialized()
```

AST · строки 137–139

```
137 Инициализирует — : future_error{ std::make_error_code( future_errc::no_state) }
138 Пустое тело функции.
```

<a id="sym-1638690"></a>

## boost::fibers::fiber::start_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 48 · prototype

```
void boost::fibers::fiber::start_()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-1639.md#sym-1638699)

<a id="sym-1638691"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 53 · prototype

```
boost::fibers::fiber::fiber()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638692"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 62 · function

```
boost::fibers::fiber::fiber(Fn && fn,Arg &&...arg)
```

AST · строки 62–69

```
62 Инициализирует — : #else fiber( Fn && fn, Arg ... arg) : #endif fiber{ launch::post, std::allocator_arg, default_stack(), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
68 Пустое тело функции.
```

<a id="sym-1638693"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 76 · function

```
boost::fibers::fiber::fiber(launch policy,Fn && fn,Arg &&...arg)
```

AST · строки 76–83

```
76 Инициализирует — : #else fiber( launch policy, Fn && fn, Arg ... arg) : #endif fiber{ policy, std::allocator_arg, default_stack(), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
82 Пустое тело функции.
```

<a id="sym-1638694"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 90 · function

```
boost::fibers::fiber::fiber(std::allocator_arg_t,StackAllocator && salloc,Fn && fn,Arg &&...arg)
```

AST · строки 90–97

```
90 Инициализирует — : #else fiber( std::allocator_arg_t, StackAllocator && salloc, Fn && fn, Arg ... arg) : #endif fiber{ launch::post, std::allocator_arg, std::forward< StackAllocator >( salloc), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
96 Пустое тело функции.
```

<a id="sym-1638695"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 104 · function

```
boost::fibers::fiber::fiber(launch policy,std::allocator_arg_t,StackAllocator && salloc,Fn && fn,Arg &&...arg)
```

AST · строки 104–112

```
104 Инициализирует — : #else fiber( launch policy, std::allocator_arg_t, StackAllocator && salloc, Fn && fn, Arg ... arg) : #endif fiber{ policy, static_cast<fiber_properties*>(nullptr), std::allocator_arg, std::forward< StackAllocator >( salloc), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
111 Пустое тело функции.
```

<a id="sym-1638696"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 121 · function

```
boost::fibers::fiber::fiber(fiber_properties * properties,Fn && fn,Arg &&...arg)
```

AST · строки 121–129

```
121 Инициализирует — : #else fiber( fiber_properties* properties, Fn && fn, Arg ... arg) : #endif fiber{ launch::post, properties, std::allocator_arg, default_stack(), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
128 Пустое тело функции.
```

<a id="sym-1638697"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 136 · function

```
boost::fibers::fiber::fiber(launch policy,fiber_properties * properties,Fn && fn,Arg &&...arg)
```

AST · строки 136–144

```
136 Инициализирует — : #else fiber( launch policy, fiber_properties* properties, Fn && fn, Arg ... arg) : #endif fiber{ policy, properties, std::allocator_arg, default_stack(), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
143 Пустое тело функции.
```

<a id="sym-1638698"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 151 · function

```
boost::fibers::fiber::fiber(fiber_properties * properties,std::allocator_arg_t,StackAllocator && salloc,Fn && fn,Arg &&...arg)
```

AST · строки 151–159

```
151 Инициализирует — : #else fiber( fiber_properties* properties, std::allocator_arg_t, StackAllocator && salloc, Fn && fn, Arg ... arg) : #endif fiber{ launch::post, properties, std::allocator_arg, std::forward< StackAllocator >( salloc), std::forward< Fn >( fn), std::forward< Arg >( arg) ... }
158 Пустое тело функции.
```

<a id="sym-1638699"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 166 · function

```
boost::fibers::fiber::fiber(launch policy,fiber_properties * properties,std::allocator_arg_t,StackAllocator && salloc,Fn && fn,Arg &&...arg)
```

AST · строки 166–172

```
166 Инициализирует — : #else fiber( launch policy, fiber_properties* properties, std::allocator_arg_t, StackAllocator && salloc, Fn && fn, Arg ... arg) : #endif impl_{ make_worker_context_with_properties( policy, properties, std::forward< StackAllocator >( salloc), std::forward< Fn >( fn), std::forward< Arg >( arg) ... ) }
171 Вызывает start_()
```

<a id="sym-1638700"></a>

## boost::fibers::fiber::~fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 174 · function

```
boost::fibers::fiber::~fiber()
```

AST · строки 174–178

```
175 Если ( joinable() )
176   Вызывает std::terminate()
```

<a id="sym-1638701"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 180 · prototype

```
boost::fibers::fiber::fiber(fiber const &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638702"></a>

## boost::fibers::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 181 · prototype

```
fiber & boost::fibers::fiber::operator =(fiber const &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638703"></a>

## boost::fibers::fiber::fiber

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 183 · function

```
boost::fibers::fiber::fiber(fiber && other)
```

AST · строки 183–186

```
183 Инициализирует — : impl_{}
185 Вызывает swap( other)
```

<a id="sym-1638704"></a>

## boost::fibers::fiber::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 188 · function

```
fiber & boost::fibers::fiber::operator =(fiber && other)
```

Границы Ctags · строки 188–197

```
189 Если ( joinable() )
190   Вызывает std::terminate()
192 Если ( BOOST_UNLIKELY( this == & other) )
193   Возвращает * this
195 Вызывает impl_.swap( other.impl_)
196 Возвращает * this
```

<a id="sym-1638705"></a>

## boost::fibers::fiber::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 199 · function

```
void boost::fibers::fiber::swap(fiber & other)
```

Передаёт управление impl_.swap с аргументами  other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 199–201

```
200 Вызывает impl_.swap( other.impl_)
```

<a id="sym-1638706"></a>

## boost::fibers::fiber::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 203 · function

```
id boost::fibers::fiber::get_id() const
```

AST · строки 203–205

```
204 Возвращает impl_ ? impl_->get_id() : id()
```

<a id="sym-1638707"></a>

## boost::fibers::fiber::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 207 · function

```
bool boost::fibers::fiber::joinable() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда impl_.

AST · строки 207–209

```
208 Возвращает nullptr != impl_
```

<a id="sym-1638708"></a>

## boost::fibers::fiber::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 211 · prototype

```
void boost::fibers::fiber::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638709"></a>

## boost::fibers::fiber::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 213 · prototype

```
void boost::fibers::fiber::detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638710"></a>

## boost::fibers::fiber::properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 216 · function

```
PROPS & boost::fibers::fiber::properties()
```

Границы Ctags · строки 216–220

```
217 Объявляет — auto props = impl_->get_properties();
218 Вызывает BOOST_ASSERT_MSG( props, "fiber::properties not set")
219 Возвращает dynamic_cast< PROPS & >( * props )
```

<a id="sym-1638711"></a>

## boost::fibers::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 224 · function

```
bool boost::fibers::operator <(fiber const & l,fiber const & r)
```

AST · строки 224–226

```
225 Возвращает l.get_id() < r.get_id()
```

<a id="sym-1638712"></a>

## boost::fibers::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fiber.hpp, строка 229 · function

```
void boost::fibers::swap(fiber & l,fiber & r)
```

Возвращает результат l.swap с аргументами  r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
230 Возвращает l.swap( r)
```

<a id="sym-1638713"></a>

## boost::fibers::fiber_specific_ptr::default_cleanup_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 28 · function

```
void boost::fibers::fiber_specific_ptr::default_cleanup_function::operator ()(void * data)
```

AST · строки 28–30

```
29 Операция — delete static_cast< T * >( data)
```

<a id="sym-1638714"></a>

## boost::fibers::fiber_specific_ptr::custom_cleanup_function::custom_cleanup_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 36 · function

```
boost::fibers::fiber_specific_ptr::custom_cleanup_function::custom_cleanup_function(void (* fn_)(T *))
```

AST · строки 36–38

```
36 Инициализирует — : fn{ fn_ }
37 Пустое тело функции.
```

<a id="sym-1638715"></a>

## boost::fibers::fiber_specific_ptr::custom_cleanup_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 40 · function

```
void boost::fibers::fiber_specific_ptr::custom_cleanup_function::operator ()(void * data)
```

AST · строки 40–44

```
41 Если ( BOOST_LIKELY( nullptr != fn) )
42   Вызывает fn( static_cast< T * >( data) )
```

<a id="sym-1638716"></a>

## boost::fibers::fiber_specific_ptr::fiber_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 52 · function

```
boost::fibers::fiber_specific_ptr::fiber_specific_ptr()
```

AST · строки 52–54

```
52 Инициализирует — : cleanup_fn_{ new default_cleanup_function() }
53 Пустое тело функции.
```

<a id="sym-1638717"></a>

## boost::fibers::fiber_specific_ptr::fiber_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 56 · function

```
boost::fibers::fiber_specific_ptr::fiber_specific_ptr(void (* fn)(T *))
```

AST · строки 56–58

```
56 Инициализирует — : cleanup_fn_{ new custom_cleanup_function( fn) }
57 Пустое тело функции.
```

<a id="sym-1638718"></a>

## boost::fibers::fiber_specific_ptr::~fiber_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 60 · function

```
boost::fibers::fiber_specific_ptr::~fiber_specific_ptr()
```

AST · строки 60–66

```
61 Объявляет — context * active_ctx = context::active();
62 Если ( nullptr != active_ctx)
63   Вызывает active_ctx->set_fss_data( this, cleanup_fn_, nullptr, true)
```

<a id="sym-1638719"></a>

## boost::fibers::fiber_specific_ptr::fiber_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 68 · prototype

```
boost::fibers::fiber_specific_ptr::fiber_specific_ptr(fiber_specific_ptr const &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638720"></a>

## boost::fibers::fiber_specific_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 69 · prototype

```
fiber_specific_ptr & boost::fibers::fiber_specific_ptr::operator =(fiber_specific_ptr const &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638721"></a>

## boost::fibers::fiber_specific_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 71 · function

```
T * boost::fibers::fiber_specific_ptr::get() const
```

AST · строки 71–75

```
72 Вызывает BOOST_ASSERT( context::active() )
73 Объявляет — void * vp = context::active()->get_fss_data( this);
74 Возвращает static_cast< T * >( vp)
```

<a id="sym-1638722"></a>

## boost::fibers::fiber_specific_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 77 · function

```
T * boost::fibers::fiber_specific_ptr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает get()
```

<a id="sym-1638723"></a>

## boost::fibers::fiber_specific_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 81 · function

```
T & boost::fibers::fiber_specific_ptr::operator *() const
```

Границы Ctags · строки 81–83

```
82 Возвращает * get()
```

<a id="sym-1638724"></a>

## boost::fibers::fiber_specific_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 85 · function

```
T * boost::fibers::fiber_specific_ptr::release()
```

AST · строки 85–90

```
86 Объявляет — T * tmp = get();
87 Вызывает context::active()->set_fss_data( this, cleanup_fn_, nullptr, false)
89 Возвращает tmp
```

<a id="sym-1638725"></a>

## boost::fibers::fiber_specific_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/fss.hpp, строка 92 · function

```
void boost::fibers::fiber_specific_ptr::reset(T * t)
```

AST · строки 92–98

```
93 Объявляет — T * c = get();
94 Если ( BOOST_LIKELY( c != t) )
95   Вызывает context::active()->set_fss_data( this, cleanup_fn_, t, true)
```

<a id="sym-1638726"></a>

## boost::fibers::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/async.hpp, строка 43 · function

```
boost::fibers::async(Fn && fn,Args...args)
```

AST · строки 43–53

```
44 Операция — typedef typename result_of< typename std::decay< Fn >::type( typename std::decay< Args >::type ... ) >::type result_type;
48 Объявляет — packaged_task< result_type( typename std::decay< Args >::type ... ) > pt{ std::forward< Fn >( fn) };
50 Объявляет — future< result_type > f{ pt.get_future() };
51 Вызывает fiber{ std::move( pt), std::forward< Args >( args) ... }.detach()
52 Возвращает f
```

<a id="sym-1638727"></a>

## boost::fibers::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/async.hpp, строка 64 · function

```
boost::fibers::async(Policy policy,Fn && fn,Args...args)
```

AST · строки 64–74

```
65 Операция — typedef typename result_of< typename std::decay< Fn >::type( typename std::decay< Args >::type ... ) >::type result_type;
69 Объявляет — packaged_task< result_type( typename std::decay< Args >::type ... ) > pt{ std::forward< Fn >( fn) };
71 Объявляет — future< result_type > f{ pt.get_future() };
72 Вызывает fiber{ policy, std::move( pt), std::forward< Args >( args) ... }.detach()
73 Возвращает f
```

<a id="sym-1638728"></a>

## boost::fibers::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/async.hpp, строка 85 · function

```
boost::fibers::async(Policy policy,std::allocator_arg_t,StackAllocator salloc,Fn && fn,Args...args)
```

AST · строки 85–96

```
86 Операция — typedef typename result_of< typename std::decay< Fn >::type( typename std::decay< Args >::type ... ) >::type result_type;
90 Объявляет — packaged_task< result_type( typename std::decay< Args >::type ... ) > pt{ std::forward< Fn >( fn) };
92 Объявляет — future< result_type > f{ pt.get_future() };
93 Вызывает fiber{ policy, std::allocator_arg, salloc, std::move( pt), std::forward< Args >( args) ... }.detach()
95 Возвращает f
```

<a id="sym-1638729"></a>

## boost::fibers::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/async.hpp, строка 107 · function

```
boost::fibers::async(Policy policy,std::allocator_arg_t,StackAllocator salloc,Allocator alloc,Fn && fn,Args...args)
```

AST · строки 107–118

```
108 Операция — typedef typename result_of< typename std::decay< Fn >::type( typename std::decay< Args >::type ... ) >::type result_type;
112 Объявляет — packaged_task< result_type( typename std::decay< Args >::type ... ) > pt{ std::allocator_arg, alloc, std::forward< Fn >( fn) };
114 Объявляет — future< result_type > f{ pt.get_future() };
115 Вызывает fiber{ policy, std::allocator_arg, salloc, std::move( pt), std::forward< Args >( args) ... }.detach()
117 Возвращает f
```

<a id="sym-1638730"></a>

## boost::fibers::detail::shared_state_base::mark_ready_and_notify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 47 · function

```
void boost::fibers::detail::shared_state_base::mark_ready_and_notify_(std::unique_lock<mutex> & lk)
```

AST · строки 47–52

```
48 Вызывает BOOST_ASSERT( lk.owns_lock() )
49 Записывает в ready_ значение true
50 Вызывает lk.unlock()
51 Вызывает waiters_.notify_all()
```

<a id="sym-1638731"></a>

## boost::fibers::detail::shared_state_base::owner_destroyed_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 54 · function

```
void boost::fibers::detail::shared_state_base::owner_destroyed_(std::unique_lock<mutex> & lk)
```

AST · строки 54–61

```
55 Вызывает BOOST_ASSERT( lk.owns_lock() )
56 Если ( ! ready_)
57   Вызывает set_exception_( std::make_exception_ptr( broken_promise() ), lk)
```

<a id="sym-1638732"></a>

## boost::fibers::detail::shared_state_base::set_exception_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 63 · function

```
void boost::fibers::detail::shared_state_base::set_exception_(std::exception_ptr except,std::unique_lock<mutex> & lk)
```

AST · строки 63–70

```
64 Вызывает BOOST_ASSERT( lk.owns_lock() )
65 Если ( BOOST_UNLIKELY( ready_) )
66   Выбрасывает исключение — throw promise_already_satisfied();
68 Записывает в except_ значение except
69 Вызывает mark_ready_and_notify_( lk)
```

<a id="sym-1638733"></a>

## boost::fibers::detail::shared_state_base::get_exception_ptr_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 72 · function

```
std::exception_ptr boost::fibers::detail::shared_state_base::get_exception_ptr_(std::unique_lock<mutex> & lk)
```

AST · строки 72–76

```
73 Вызывает BOOST_ASSERT( lk.owns_lock() )
74 Вызывает wait_( lk)
75 Возвращает except_
```

<a id="sym-1638734"></a>

## boost::fibers::detail::shared_state_base::wait_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 78 · function

```
void boost::fibers::detail::shared_state_base::wait_(std::unique_lock<mutex> & lk) const
```

AST · строки 78–81

```
79 Вызывает BOOST_ASSERT( lk.owns_lock() )
80 Вызывает waiters_.wait( lk, [this](){ return ready_; })
```

<a id="sym-1638735"></a>

## boost::fibers::detail::shared_state_base::wait_::__anonec97f53a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 80 · function

```
boost::fibers::detail::shared_state_base::wait_::__anonec97f53a0102()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает ready_
```

<a id="sym-1638736"></a>

## boost::fibers::detail::shared_state_base::wait_for_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 84 · function

```
future_status boost::fibers::detail::shared_state_base::wait_for_(std::unique_lock<mutex> & lk,std::chrono::duration<Rep,Period> const & timeout_duration) const
```

AST · строки 84–90

```
86 Вызывает BOOST_ASSERT( lk.owns_lock() )
87 Возвращает waiters_.wait_for( lk, timeout_duration, [this](){ return ready_; }) ? future_status::ready : future_status::timeout
```

<a id="sym-1638737"></a>

## boost::fibers::detail::shared_state_base::wait_for_::__anonec97f53a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 87 · function

```
boost::fibers::detail::shared_state_base::wait_for_::__anonec97f53a0202()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Возвращает ready_
```

<a id="sym-1638738"></a>

## boost::fibers::detail::shared_state_base::wait_until_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 93 · function

```
future_status boost::fibers::detail::shared_state_base::wait_until_(std::unique_lock<mutex> & lk,std::chrono::time_point<Clock,Duration> const & timeout_time) const
```

AST · строки 93–99

```
95 Вызывает BOOST_ASSERT( lk.owns_lock() )
96 Возвращает waiters_.wait_until( lk, timeout_time, [this](){ return ready_; }) ? future_status::ready : future_status::timeout
```

<a id="sym-1638739"></a>

## boost::fibers::detail::shared_state_base::wait_until_::__anonec97f53a0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 96 · function

```
boost::fibers::detail::shared_state_base::wait_until_::__anonec97f53a0302()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает ready_
```

<a id="sym-1638740"></a>

## boost::fibers::detail::shared_state_base::deallocate_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 101 · prototype

```
void boost::fibers::detail::shared_state_base::deallocate_future()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638741"></a>

## boost::fibers::detail::shared_state_base::shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 104 · prototype

```
boost::fibers::detail::shared_state_base::shared_state_base()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638742"></a>

## boost::fibers::detail::shared_state_base::~shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 106 · prototype

```
boost::fibers::detail::shared_state_base::~shared_state_base()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638743"></a>

## boost::fibers::detail::shared_state_base::shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 108 · prototype

```
boost::fibers::detail::shared_state_base::shared_state_base(shared_state_base const &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638744"></a>

## boost::fibers::detail::shared_state_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 109 · prototype

```
shared_state_base & boost::fibers::detail::shared_state_base::operator =(shared_state_base const &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638745"></a>

## boost::fibers::detail::shared_state_base::owner_destroyed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 111 · function

```
void boost::fibers::detail::shared_state_base::owner_destroyed()
```

AST · строки 111–114

```
112 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
113 Вызывает owner_destroyed_( lk)
```

<a id="sym-1638746"></a>

## boost::fibers::detail::shared_state_base::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 116 · function

```
void boost::fibers::detail::shared_state_base::set_exception(std::exception_ptr except)
```

AST · строки 116–119

```
117 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
118 Вызывает set_exception_( except, lk)
```

<a id="sym-1638747"></a>

## boost::fibers::detail::shared_state_base::get_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 121 · function

```
std::exception_ptr boost::fibers::detail::shared_state_base::get_exception_ptr()
```

AST · строки 121–124

```
122 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
123 Возвращает get_exception_ptr_( lk)
```

<a id="sym-1638748"></a>

## boost::fibers::detail::shared_state_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 126 · function

```
void boost::fibers::detail::shared_state_base::wait() const
```

AST · строки 126–129

```
127 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
128 Вызывает wait_( lk)
```

<a id="sym-1638749"></a>

## boost::fibers::detail::shared_state_base::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 132 · function

```
future_status boost::fibers::detail::shared_state_base::wait_for(std::chrono::duration<Rep,Period> const & timeout_duration) const
```

AST · строки 132–135

```
133 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
134 Возвращает wait_for_( lk, timeout_duration)
```

<a id="sym-1638750"></a>

## boost::fibers::detail::shared_state_base::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 138 · function

```
future_status boost::fibers::detail::shared_state_base::wait_until(std::chrono::time_point<Clock,Duration> const & timeout_time) const
```

AST · строки 138–141

```
139 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
140 Возвращает wait_until_( lk, timeout_time)
```

<a id="sym-1638751"></a>

## boost::fibers::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 144 · function

```
void boost::fibers::detail::intrusive_ptr_add_ref(shared_state_base * p)
```

Передаёт управление p->use_count_.fetch_add с аргументами  1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 144–146

```
145 Вызывает p->use_count_.fetch_add( 1, std::memory_order_relaxed)
```

<a id="sym-1638752"></a>

## boost::fibers::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 149 · function

```
void boost::fibers::detail::intrusive_ptr_release(shared_state_base * p)
```

AST · строки 149–154

```
150 Если ( 1 == p->use_count_.fetch_sub( 1, std::memory_order_release) )
151   Вызывает std::atomic_thread_fence( std::memory_order_acquire)
152   Вызывает p->deallocate_future()
```

<a id="sym-1638753"></a>

## boost::fibers::detail::shared_state::set_value_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 162 · function

```
void boost::fibers::detail::shared_state::set_value_(R const & value,std::unique_lock<mutex> & lk)
```

AST · строки 162–169

```
163 Вызывает BOOST_ASSERT( lk.owns_lock() )
164 Если ( BOOST_UNLIKELY( ready_) )
165   Выбрасывает исключение — throw promise_already_satisfied{};
167 Операция — ::new ( static_cast< void * >( std::addressof( storage_) ) ) R( value )
168 Вызывает mark_ready_and_notify_( lk)
```

<a id="sym-1638754"></a>

## boost::fibers::detail::shared_state::set_value_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 171 · function

```
void boost::fibers::detail::shared_state::set_value_(R && value,std::unique_lock<mutex> & lk)
```

AST · строки 171–178

```
172 Вызывает BOOST_ASSERT( lk.owns_lock() )
173 Если ( BOOST_UNLIKELY( ready_) )
174   Выбрасывает исключение — throw promise_already_satisfied{};
176 Операция — ::new ( static_cast< void * >( std::addressof( storage_) ) ) R( std::move( value) )
177 Вызывает mark_ready_and_notify_( lk)
```

<a id="sym-1638755"></a>

## boost::fibers::detail::shared_state::get_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 180 · function

```
R & boost::fibers::detail::shared_state::get_(std::unique_lock<mutex> & lk)
```

Границы Ctags · строки 180–187

```
181 Вызывает BOOST_ASSERT( lk.owns_lock() )
182 Вызывает wait_( lk)
183 Если ( except_)
184   Вызывает std::rethrow_exception( except_)
186 Возвращает * reinterpret_cast< R * >( std::addressof( storage_) )
```

<a id="sym-1638756"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 192 · prototype

```
boost::fibers::detail::shared_state::shared_state()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638757"></a>

## boost::fibers::detail::shared_state::~shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 194 · function

```
boost::fibers::detail::shared_state::~shared_state()
```

AST · строки 194–198

```
195 Если ( ready_ && ! except_)
196   Вызывает reinterpret_cast< R * >( std::addressof( storage_) )->~R()
```

<a id="sym-1638758"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 200 · prototype

```
boost::fibers::detail::shared_state::shared_state(shared_state const &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638759"></a>

## boost::fibers::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 201 · prototype

```
shared_state & boost::fibers::detail::shared_state::operator =(shared_state const &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638760"></a>

## boost::fibers::detail::shared_state::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 203 · function

```
void boost::fibers::detail::shared_state::set_value(R const & value)
```

AST · строки 203–206

```
204 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
205 Вызывает set_value_( value, lk)
```

<a id="sym-1638761"></a>

## boost::fibers::detail::shared_state::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 208 · function

```
void boost::fibers::detail::shared_state::set_value(R && value)
```

AST · строки 208–211

```
209 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
210 Вызывает set_value_( std::move( value), lk)
```

<a id="sym-1638762"></a>

## boost::fibers::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 213 · function

```
R & boost::fibers::detail::shared_state::get()
```

Границы Ctags · строки 213–216

```
214 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
215 Возвращает get_( lk)
```

<a id="sym-1638763"></a>

## boost::fibers::detail::shared_state::set_value_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 224 · function

```
void boost::fibers::detail::shared_state::set_value_(R & value,std::unique_lock<mutex> & lk)
```

AST · строки 224–231

```
225 Вызывает BOOST_ASSERT( lk.owns_lock() )
226 Если ( BOOST_UNLIKELY( ready_) )
227   Выбрасывает исключение — throw promise_already_satisfied();
229 Записывает в value_ значение std::addressof( value)
230 Вызывает mark_ready_and_notify_( lk)
```

<a id="sym-1638764"></a>

## boost::fibers::detail::shared_state::get_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 233 · function

```
R & boost::fibers::detail::shared_state::get_(std::unique_lock<mutex> & lk)
```

Границы Ctags · строки 233–240

```
234 Вызывает BOOST_ASSERT( lk.owns_lock() )
235 Вызывает wait_( lk)
236 Если ( except_)
237   Вызывает std::rethrow_exception( except_)
239 Возвращает * value_
```

<a id="sym-1638765"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 245 · prototype

```
boost::fibers::detail::shared_state::shared_state()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638766"></a>

## boost::fibers::detail::shared_state::~shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 247 · prototype

```
boost::fibers::detail::shared_state::~shared_state()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638757)

<a id="sym-1638767"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 249 · prototype

```
boost::fibers::detail::shared_state::shared_state(shared_state const &)
```

Явное объявление · строки 249–249

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638768"></a>

## boost::fibers::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 250 · prototype

```
shared_state & boost::fibers::detail::shared_state::operator =(shared_state const &)
```

Явное объявление · строки 250–250

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638769"></a>

## boost::fibers::detail::shared_state::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 252 · function

```
void boost::fibers::detail::shared_state::set_value(R & value)
```

AST · строки 252–255

```
253 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
254 Вызывает set_value_( value, lk)
```

<a id="sym-1638770"></a>

## boost::fibers::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 257 · function

```
R & boost::fibers::detail::shared_state::get()
```

Границы Ctags · строки 257–260

```
258 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
259 Возвращает get_( lk)
```

<a id="sym-1638771"></a>

## boost::fibers::detail::shared_state::set_value_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 267 · function

```
void boost::fibers::detail::shared_state::set_value_(std::unique_lock<mutex> & lk)
```

AST · строки 267–273

```
268 Вызывает BOOST_ASSERT( lk.owns_lock() )
269 Если ( BOOST_UNLIKELY( ready_) )
270   Выбрасывает исключение — throw promise_already_satisfied();
272 Вызывает mark_ready_and_notify_( lk)
```

<a id="sym-1638772"></a>

## boost::fibers::detail::shared_state::get_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 276 · function

```
void boost::fibers::detail::shared_state::get_(std::unique_lock<mutex> & lk)
```

AST · строки 276–282

```
277 Вызывает BOOST_ASSERT( lk.owns_lock() )
278 Вызывает wait_( lk)
279 Если ( except_)
280   Вызывает std::rethrow_exception( except_)
```

<a id="sym-1638773"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 287 · prototype

```
boost::fibers::detail::shared_state::shared_state()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638774"></a>

## boost::fibers::detail::shared_state::~shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 289 · prototype

```
boost::fibers::detail::shared_state::~shared_state()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638757)

<a id="sym-1638775"></a>

## boost::fibers::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 291 · prototype

```
boost::fibers::detail::shared_state::shared_state(shared_state const &)
```

Явное объявление · строки 291–291

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638776"></a>

## boost::fibers::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 292 · prototype

```
shared_state & boost::fibers::detail::shared_state::operator =(shared_state const &)
```

Явное объявление · строки 292–292

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638777"></a>

## boost::fibers::detail::shared_state::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 295 · function

```
void boost::fibers::detail::shared_state::set_value()
```

AST · строки 295–298

```
296 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
297 Вызывает set_value_( lk)
```

<a id="sym-1638778"></a>

## boost::fibers::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state.hpp, строка 301 · function

```
void boost::fibers::detail::shared_state::get()
```

AST · строки 301–304

```
302 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
303 Вызывает get_( lk)
```

<a id="sym-1638779"></a>

## boost::fibers::detail::shared_state_object::shared_state_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state_object.hpp, строка 32 · function

```
boost::fibers::detail::shared_state_object::shared_state_object(allocator_type const & alloc)
```

AST файла · строки 32–35

```
32 Инициализирует — : shared_state< R >{}, alloc_{ alloc }
34 Пустое тело функции.
```

<a id="sym-1638780"></a>

## boost::fibers::detail::shared_state_object::deallocate_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state_object.hpp, строка 38 · function

```
void boost::fibers::detail::shared_state_object::deallocate_future()
```

Передаёт управление destroy_ с аргументами  alloc_, this. Сам вызов записан как отдельная инструкция.

AST · строки 38–40

```
39 Вызывает destroy_( alloc_, this)
```

<a id="sym-1638781"></a>

## boost::fibers::detail::shared_state_object::destroy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/shared_state_object.hpp, строка 45 · function

```
void boost::fibers::detail::shared_state_object::destroy_(allocator_type const & alloc,shared_state_object * p)
```

AST · строки 45–50

```
46 Объявляет — allocator_type a{ alloc };
47 Операция — typedef std::allocator_traits< allocator_type > traity_type;
48 Вызывает traity_type::destroy( a, p)
49 Вызывает traity_type::deallocate( a, p, 1)
```

<a id="sym-1638782"></a>

## boost::fibers::detail::task_base::~task_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_base.hpp, строка 27 · function

```
boost::fibers::detail::task_base::~task_base()
```

AST · строки 27–28

```
27 Пустое тело функции.
```

<a id="sym-1638783"></a>

## boost::fibers::detail::task_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_base.hpp, строка 30 · prototype

```
void boost::fibers::detail::task_base::run(Args &&...args)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638784"></a>

## boost::fibers::detail::task_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_base.hpp, строка 32 · prototype

```
ptr_type boost::fibers::detail::task_base::reset()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1638785"></a>

## boost::fibers::detail::task_object::task_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 44 · function

```
boost::fibers::detail::task_object::task_object(allocator_type const & alloc,Fn const & fn)
```

AST · строки 44–48

```
44 Инициализирует — : base_type{}, fn_{ fn }, alloc_{ alloc }
47 Пустое тело функции.
```

<a id="sym-1638786"></a>

## boost::fibers::detail::task_object::task_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 50 · function

```
boost::fibers::detail::task_object::task_object(allocator_type const & alloc,Fn && fn)
```

AST · строки 50–54

```
50 Инициализирует — : base_type{}, fn_{ std::move( fn) }, alloc_{ alloc }
53 Пустое тело функции.
```

<a id="sym-1638787"></a>

## boost::fibers::detail::task_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 56 · function

```
void boost::fibers::detail::task_object::run(Args &&...args)
```

AST с фрагментами · строки 56–74

```
57 Защищённый блок — try
58   Фрагмент с неоднозначным синтаксисом — this->set_value(
59   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_APPLY)
60     Вызывает boost::context::detail::apply( fn_, std::make_tuple( std::forward< Args >( args) ... ) )
62     Ветка препроцессора — #else
63       Вызывает std::apply( fn_, std::make_tuple( std::forward< Args >( args) ... ) )
67       Ветка препроцессора — #if defined(BOOST_CONTEXT_HAS_CXXABI_H)
68         Фрагмент с неоднозначным синтаксисом — } catch
68         Операция — ( abi::__forced_unwind const&) { throw
71   Обработчик исключения — catch (...)
72     Вызывает this->set_exception( std::current_exception() )
```

<a id="sym-1638788"></a>

## boost::fibers::detail::task_object::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 76 · function

```
base_type::ptr_type boost::fibers::detail::task_object::reset()
```

AST · строки 76–89

```
77 Операция — typedef std::allocator_traits< allocator_type > traity_type;
78 Операция — typedef pointer_traits< typename traity_type::pointer> ptrait_type;
80 Объявляет — typename traity_type::pointer ptr{ traity_type::allocate( alloc_, 1) };
81 Объявляет — typename ptrait_type::element_type* p = boost::to_address(ptr);
82 Защищённый блок — try
83   Вызывает traity_type::construct( alloc_, p, alloc_, std::move( fn_) )
84   Обработчик исключения — catch (...)
85     Вызывает traity_type::deallocate( alloc_, ptr, 1)
86     Выбрасывает исключение — throw;
88 Возвращает { p }
```

<a id="sym-1638789"></a>

## boost::fibers::detail::task_object::deallocate_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 92 · function

```
void boost::fibers::detail::task_object::deallocate_future()
```

Передаёт управление destroy_ с аргументами  alloc_, this. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает destroy_( alloc_, this)
```

<a id="sym-1638790"></a>

## boost::fibers::detail::task_object::destroy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 100 · function

```
void boost::fibers::detail::task_object::destroy_(allocator_type const & alloc,task_object * p)
```

AST · строки 100–105

```
101 Объявляет — allocator_type a{ alloc };
102 Операция — typedef std::allocator_traits< allocator_type > traity_type;
103 Вызывает traity_type::destroy( a, p)
104 Вызывает traity_type::deallocate( a, p, 1)
```

<a id="sym-1638791"></a>

## boost::fibers::detail::task_object::task_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 119 · function

```
boost::fibers::detail::task_object::task_object(allocator_type const & alloc,Fn const & fn)
```

AST · строки 119–123

```
119 Инициализирует — : base_type{}, fn_{ fn }, alloc_{ alloc }
122 Пустое тело функции.
```

<a id="sym-1638792"></a>

## boost::fibers::detail::task_object::task_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 125 · function

```
boost::fibers::detail::task_object::task_object(allocator_type const & alloc,Fn && fn)
```

AST · строки 125–129

```
125 Инициализирует — : base_type{}, fn_{ std::move( fn) }, alloc_{ alloc }
128 Пустое тело функции.
```

<a id="sym-1638793"></a>

## boost::fibers::detail::task_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 131 · function

```
void boost::fibers::detail::task_object::run(Args &&...args)
```

AST с фрагментами · строки 131–148

```
132 Защищённый блок — try
133   Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_APPLY)
134     Вызывает boost::context::detail::apply( fn_, std::make_tuple( std::forward< Args >( args) ... ) )
136     Ветка препроцессора — #else
137       Вызывает std::apply( fn_, std::make_tuple( std::forward< Args >( args) ... ) )
140   Вызывает this->set_value()
141   Ветка препроцессора — #if defined(BOOST_CONTEXT_HAS_CXXABI_H)
142   Обработчик исключения — catch ( abi::__forced_unwind const&)
143     Выбрасывает исключение — throw;
144     Операция — #endif
145   Обработчик исключения — catch (...)
146     Вызывает this->set_exception( std::current_exception() )
```

<a id="sym-1638794"></a>

## boost::fibers::detail::task_object::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 150 · function

```
base_type::ptr_type boost::fibers::detail::task_object::reset()
```

AST · строки 150–163

```
151 Операция — typedef std::allocator_traits< allocator_type > traity_type;
152 Операция — typedef pointer_traits< typename traity_type::pointer> ptrait_type;
154 Объявляет — typename traity_type::pointer ptr{ traity_type::allocate( alloc_, 1) };
155 Объявляет — typename ptrait_type::element_type* p = boost::to_address(ptr);
156 Защищённый блок — try
157   Вызывает traity_type::construct( alloc_, p, alloc_, std::move( fn_) )
158   Обработчик исключения — catch (...)
159     Вызывает traity_type::deallocate( alloc_, ptr, 1)
160     Выбрасывает исключение — throw;
162 Возвращает { p }
```

<a id="sym-1638795"></a>

## boost::fibers::detail::task_object::deallocate_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 166 · function

```
void boost::fibers::detail::task_object::deallocate_future()
```

Передаёт управление destroy_ с аргументами  alloc_, this. Сам вызов записан как отдельная инструкция.

AST · строки 166–168

```
167 Вызывает destroy_( alloc_, this)
```

<a id="sym-1638796"></a>

## boost::fibers::detail::task_object::destroy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/detail/task_object.hpp, строка 174 · function

```
void boost::fibers::detail::task_object::destroy_(allocator_type const & alloc,task_object * p)
```

AST · строки 174–179

```
175 Объявляет — allocator_type a{ alloc };
176 Операция — typedef std::allocator_traits< allocator_type > traity_type;
177 Вызывает traity_type::destroy( a, p)
178 Вызывает traity_type::deallocate( a, p, 1)
```

<a id="sym-1638797"></a>

## boost::fibers::detail::future_base::future_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 32 · prototype

```
boost::fibers::detail::future_base::future_base()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638798"></a>

## boost::fibers::detail::future_base::future_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 34 · function

```
boost::fibers::detail::future_base::future_base(ptr_type p)
```

AST · строки 34–36

```
34 Инициализирует — : state_{std::move( p )}
35 Пустое тело функции.
```

<a id="sym-1638799"></a>

## boost::fibers::detail::future_base::~future_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 38 · prototype

```
boost::fibers::detail::future_base::~future_base()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638800"></a>

## boost::fibers::detail::future_base::future_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 40 · function

```
boost::fibers::detail::future_base::future_base(future_base const & other)
```

AST · строки 40–42

```
40 Инициализирует — : state_{ other.state_ }
41 Пустое тело функции.
```

<a id="sym-1638801"></a>

## boost::fibers::detail::future_base::future_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 44 · function

```
boost::fibers::detail::future_base::future_base(future_base && other)
```

AST · строки 44–47

```
44 Инициализирует — : state_{ other.state_ }
46 Вызывает other.state_.reset()
```

<a id="sym-1638802"></a>

## boost::fibers::detail::future_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 49 · function

```
future_base & boost::fibers::detail::future_base::operator =(future_base const & other)
```

Границы Ctags · строки 49–54

```
50 Если ( BOOST_LIKELY( this != & other) )
51   Записывает в state_ значение other.state_
53 Возвращает * this
```

<a id="sym-1638803"></a>

## boost::fibers::detail::future_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 56 · function

```
future_base & boost::fibers::detail::future_base::operator =(future_base && other)
```

Границы Ctags · строки 56–62

```
57 Если ( BOOST_LIKELY( this != & other) )
58   Записывает в state_ значение other.state_
59   Вызывает other.state_.reset()
61 Возвращает * this
```

<a id="sym-1638804"></a>

## boost::fibers::detail::future_base::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 64 · function

```
bool boost::fibers::detail::future_base::valid() const
```

AST · строки 64–66

```
65 Возвращает nullptr != state_.get()
```

<a id="sym-1638805"></a>

## boost::fibers::detail::future_base::get_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 68 · function

```
std::exception_ptr boost::fibers::detail::future_base::get_exception_ptr()
```

AST · строки 68–73

```
69 Если ( BOOST_UNLIKELY( ! valid() ) )
70   Выбрасывает исключение — throw future_uninitialized{};
72 Возвращает state_->get_exception_ptr()
```

<a id="sym-1638806"></a>

## boost::fibers::detail::future_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 75 · function

```
void boost::fibers::detail::future_base::wait() const
```

AST · строки 75–80

```
76 Если ( BOOST_UNLIKELY( ! valid() ) )
77   Выбрасывает исключение — throw future_uninitialized{};
79 Вызывает state_->wait()
```

<a id="sym-1638807"></a>

## boost::fibers::detail::future_base::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 83 · function

```
future_status boost::fibers::detail::future_base::wait_for(std::chrono::duration<Rep,Period> const & timeout_duration) const
```

AST · строки 83–88

```
84 Если ( BOOST_UNLIKELY( ! valid() ) )
85   Выбрасывает исключение — throw future_uninitialized{};
87 Возвращает state_->wait_for( timeout_duration)
```

<a id="sym-1638808"></a>

## boost::fibers::detail::future_base::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 91 · function

```
future_status boost::fibers::detail::future_base::wait_until(std::chrono::time_point<Clock,Duration> const & timeout_time) const
```

AST · строки 91–96

```
92 Если ( BOOST_UNLIKELY( ! valid() ) )
93   Выбрасывает исключение — throw future_uninitialized{};
95 Возвращает state_->wait_until( timeout_time)
```

<a id="sym-1638809"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 120 · function

```
boost::fibers::future::future(typename base_type::ptr_type const & p)
```

AST · строки 120–122

```
120 Инициализирует — : base_type{ p }
121 Пустое тело функции.
```

<a id="sym-1638810"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 125 · prototype

```
boost::fibers::future::future()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638811"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 127 · prototype

```
boost::fibers::future::future(future const &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638812"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 128 · prototype

```
future & boost::fibers::future::operator =(future const &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638813"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 130 · function

```
boost::fibers::future::future(future && other)
```

AST · строки 130–132

```
130 Инициализирует — : base_type{ std::move( other) }
131 Пустое тело функции.
```

<a id="sym-1638814"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 134 · function

```
future & boost::fibers::future::operator =(future && other)
```

Границы Ctags · строки 134–139

```
135 Если ( BOOST_LIKELY( this != & other) )
136   Вызывает base_type::operator=( std::move( other) )
138 Возвращает * this
```

<a id="sym-1638815"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 141 · prototype

```
shared_future<R> boost::fibers::future::share()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638863)

<a id="sym-1638816"></a>

## boost::fibers::future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 143 · function

```
R boost::fibers::future::get()
```

AST · строки 143–150

```
144 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
145   Выбрасывает исключение — throw future_uninitialized{};
147 Объявляет — typename base_type::ptr_type tmp{};
148 Вызывает tmp.swap( base_type::state_)
149 Возвращает std::move( tmp->get() )
```

<a id="sym-1638817"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 169 · function

```
boost::fibers::future::future(typename base_type::ptr_type const & p)
```

AST · строки 169–171

```
169 Инициализирует — : base_type{ p }
170 Пустое тело функции.
```

<a id="sym-1638818"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 174 · prototype

```
boost::fibers::future::future()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638819"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 176 · prototype

```
boost::fibers::future::future(future const &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638820"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 177 · prototype

```
future & boost::fibers::future::operator =(future const &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638821"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 179 · function

```
boost::fibers::future::future(future && other)
```

AST · строки 179–181

```
179 Инициализирует — : base_type{ std::move( other) }
180 Пустое тело функции.
```

<a id="sym-1638822"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 183 · function

```
future & boost::fibers::future::operator =(future && other)
```

Границы Ctags · строки 183–188

```
184 Если ( BOOST_LIKELY( this != & other) )
185   Вызывает base_type::operator=( std::move( other) )
187 Возвращает * this
```

<a id="sym-1638823"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 190 · prototype

```
shared_future<R &> boost::fibers::future::share()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638864)

<a id="sym-1638824"></a>

## boost::fibers::future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 192 · function

```
R & boost::fibers::future::get()
```

Границы Ctags · строки 192–199

```
193 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
194   Выбрасывает исключение — throw future_uninitialized{};
196 Объявляет — typename base_type::ptr_type tmp{};
197 Вызывает tmp.swap( base_type::state_)
198 Возвращает tmp->get()
```

<a id="sym-1638825"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 218 · function

```
boost::fibers::future::future(base_type::ptr_type const & p)
```

AST · строки 218–220

```
218 Инициализирует — : base_type{ p }
219 Пустое тело функции.
```

<a id="sym-1638826"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 223 · prototype

```
boost::fibers::future::future()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638827"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 225 · prototype

```
boost::fibers::future::future(future const &)
```

Явное объявление · строки 225–225

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638828"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 226 · prototype

```
future & boost::fibers::future::operator =(future const &)
```

Явное объявление · строки 226–226

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638829"></a>

## boost::fibers::future::future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 229 · function

```
boost::fibers::future::future(future && other)
```

AST · строки 229–231

```
229 Инициализирует — : base_type{ std::move( other) }
230 Пустое тело функции.
```

<a id="sym-1638830"></a>

## boost::fibers::future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 234 · function

```
future & boost::fibers::future::operator =(future && other)
```

Границы Ctags · строки 234–239

```
235 Если ( BOOST_LIKELY( this != & other) )
236   Вызывает base_type::operator=( std::move( other) )
238 Возвращает * this
```

<a id="sym-1638831"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 241 · prototype

```
shared_future<void> boost::fibers::future::share()
```

[Разбор связанной реализации](symbols-1639.md#sym-1638865)

<a id="sym-1638832"></a>

## boost::fibers::future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 244 · function

```
void boost::fibers::future::get()
```

AST · строки 244–251

```
245 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
246   Выбрасывает исключение — throw future_uninitialized{};
248 Объявляет — base_type::ptr_type tmp{};
249 Вызывает tmp.swap( base_type::state_)
250 Вызывает tmp->get()
```

<a id="sym-1638833"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 266 · function

```
boost::fibers::shared_future::shared_future(typename base_type::ptr_type const & p)
```

AST · строки 266–268

```
266 Инициализирует — : base_type{ p }
267 Пустое тело функции.
```

<a id="sym-1638834"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 271 · prototype

```
boost::fibers::shared_future::shared_future()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638835"></a>

## boost::fibers::shared_future::~shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 273 · prototype

```
boost::fibers::shared_future::~shared_future()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638836"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 275 · function

```
boost::fibers::shared_future::shared_future(shared_future const & other)
```

AST · строки 275–277

```
275 Инициализирует — : base_type{ other }
276 Пустое тело функции.
```

<a id="sym-1638837"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 279 · function

```
boost::fibers::shared_future::shared_future(shared_future && other)
```

AST · строки 279–281

```
279 Инициализирует — : base_type{ std::move( other) }
280 Пустое тело функции.
```

<a id="sym-1638838"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 283 · function

```
boost::fibers::shared_future::shared_future(future<R> && other)
```

AST · строки 283–285

```
283 Инициализирует — : base_type{ std::move( other) }
284 Пустое тело функции.
```

<a id="sym-1638839"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 287 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future const & other)
```

Границы Ctags · строки 287–292

```
288 Если ( BOOST_LIKELY( this != & other) )
289   Вызывает base_type::operator=( other)
291 Возвращает * this
```

<a id="sym-1638840"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 294 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future && other)
```

Границы Ctags · строки 294–299

```
295 Если ( BOOST_LIKELY( this != & other) )
296   Вызывает base_type::operator=( std::move( other) )
298 Возвращает * this
```

<a id="sym-1638841"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 301 · function

```
shared_future & boost::fibers::shared_future::operator =(future<R> && other)
```

Границы Ctags · строки 301–304

```
302 Вызывает base_type::operator=( std::move( other) )
303 Возвращает * this
```

<a id="sym-1638842"></a>

## boost::fibers::shared_future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 306 · function

```
R const & boost::fibers::shared_future::get() const
```

Границы Ctags · строки 306–311

```
307 Если ( BOOST_UNLIKELY( ! valid() ) )
308   Выбрасывает исключение — throw future_uninitialized{};
310 Возвращает base_type::state_->get()
```

<a id="sym-1638843"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 325 · function

```
boost::fibers::shared_future::shared_future(typename base_type::ptr_type const & p)
```

AST · строки 325–327

```
325 Инициализирует — : base_type{ p }
326 Пустое тело функции.
```

<a id="sym-1638844"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 330 · prototype

```
boost::fibers::shared_future::shared_future()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638845"></a>

## boost::fibers::shared_future::~shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 332 · prototype

```
boost::fibers::shared_future::~shared_future()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638846"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 334 · function

```
boost::fibers::shared_future::shared_future(shared_future const & other)
```

AST · строки 334–336

```
334 Инициализирует — : base_type{ other }
335 Пустое тело функции.
```

<a id="sym-1638847"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 338 · function

```
boost::fibers::shared_future::shared_future(shared_future && other)
```

AST · строки 338–340

```
338 Инициализирует — : base_type{ std::move( other) }
339 Пустое тело функции.
```

<a id="sym-1638848"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 342 · function

```
boost::fibers::shared_future::shared_future(future<R &> && other)
```

AST · строки 342–344

```
342 Инициализирует — : base_type{ std::move( other) }
343 Пустое тело функции.
```

<a id="sym-1638849"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 346 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future const & other)
```

Границы Ctags · строки 346–351

```
347 Если ( BOOST_LIKELY( this != & other) )
348   Вызывает base_type::operator=( other)
350 Возвращает * this
```

<a id="sym-1638850"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 353 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future && other)
```

Границы Ctags · строки 353–358

```
354 Если ( BOOST_LIKELY( this != & other) )
355   Вызывает base_type::operator=( std::move( other) )
357 Возвращает * this
```

<a id="sym-1638851"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 360 · function

```
shared_future & boost::fibers::shared_future::operator =(future<R &> && other)
```

Границы Ctags · строки 360–363

```
361 Вызывает base_type::operator=( std::move( other) )
362 Возвращает * this
```

<a id="sym-1638852"></a>

## boost::fibers::shared_future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 365 · function

```
R & boost::fibers::shared_future::get() const
```

Границы Ctags · строки 365–370

```
366 Если ( BOOST_UNLIKELY( ! valid() ) )
367   Выбрасывает исключение — throw future_uninitialized{};
369 Возвращает base_type::state_->get()
```

<a id="sym-1638853"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 384 · function

```
boost::fibers::shared_future::shared_future(base_type::ptr_type const & p)
```

AST · строки 384–386

```
384 Инициализирует — : base_type{ p }
385 Пустое тело функции.
```

<a id="sym-1638854"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 389 · prototype

```
boost::fibers::shared_future::shared_future()
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638855"></a>

## boost::fibers::shared_future::~shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 391 · prototype

```
boost::fibers::shared_future::~shared_future()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638856"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 394 · function

```
boost::fibers::shared_future::shared_future(shared_future const & other)
```

AST · строки 394–396

```
394 Инициализирует — : base_type{ other }
395 Пустое тело функции.
```

<a id="sym-1638857"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 399 · function

```
boost::fibers::shared_future::shared_future(shared_future && other)
```

AST · строки 399–401

```
399 Инициализирует — : base_type{ std::move( other) }
400 Пустое тело функции.
```

<a id="sym-1638858"></a>

## boost::fibers::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 404 · function

```
boost::fibers::shared_future::shared_future(future<void> && other)
```

AST · строки 404–406

```
404 Инициализирует — : base_type{ std::move( other) }
405 Пустое тело функции.
```

<a id="sym-1638859"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 409 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future const & other)
```

Границы Ctags · строки 409–414

```
410 Если ( BOOST_LIKELY( this != & other) )
411   Вызывает base_type::operator=( other)
413 Возвращает * this
```

<a id="sym-1638860"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 417 · function

```
shared_future & boost::fibers::shared_future::operator =(shared_future && other)
```

Границы Ctags · строки 417–422

```
418 Если ( BOOST_LIKELY( this != & other) )
419   Вызывает base_type::operator=( std::move( other) )
421 Возвращает * this
```

<a id="sym-1638861"></a>

## boost::fibers::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 425 · function

```
shared_future & boost::fibers::shared_future::operator =(future<void> && other)
```

Границы Ctags · строки 425–428

```
426 Вызывает base_type::operator=( std::move( other) )
427 Возвращает * this
```

<a id="sym-1638862"></a>

## boost::fibers::shared_future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 431 · function

```
void boost::fibers::shared_future::get() const
```

AST · строки 431–436

```
432 Если ( BOOST_UNLIKELY( ! valid() ) )
433   Выбрасывает исключение — throw future_uninitialized{};
435 Вызывает base_type::state_->get()
```

<a id="sym-1638863"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 448 · function

```
shared_future<R> boost::fibers::future::share()
```

AST · строки 448–453

```
449 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
450   Выбрасывает исключение — throw future_uninitialized{};
452 Возвращает shared_future< R >{ std::move( * this) }
```

<a id="sym-1638864"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 457 · function

```
shared_future<R &> boost::fibers::future::share()
```

AST · строки 457–462

```
458 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
459   Выбрасывает исключение — throw future_uninitialized{};
461 Возвращает shared_future< R & >{ std::move( * this) }
```

<a id="sym-1638865"></a>

## boost::fibers::future::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/future.hpp, строка 466 · function

```
shared_future<void> boost::fibers::future::share()
```

AST · строки 466–471

```
467 Если ( BOOST_UNLIKELY( ! base_type::valid() ) )
468   Выбрасывает исключение — throw future_uninitialized{};
470 Возвращает shared_future< void >{ std::move( * this) }
```

<a id="sym-1638866"></a>

## boost::fibers::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 38 · prototype

```
boost::fibers::packaged_task::packaged_task()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638867"></a>

## boost::fibers::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 43 · function

```
boost::fibers::packaged_task::packaged_task(Fn && fn)
```

AST · строки 43–47

```
43 Инициализирует — : packaged_task{ std::allocator_arg, std::allocator< packaged_task >{}, std::forward< Fn >( fn) }
46 Пустое тело функции.
```

<a id="sym-1638868"></a>

## boost::fibers::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 52 · function

```
boost::fibers::packaged_task::packaged_task(std::allocator_arg_t,Allocator const & alloc,Fn && fn)
```

AST · строки 52–71

```
53 Операция — typedef detail::task_object< typename std::decay< Fn >::type, Allocator, R, Args ... > object_type;
56 Операция — typedef std::allocator_traits< typename object_type::allocator_type > traits_type;
59 Операция — typedef pointer_traits< typename traits_type::pointer > ptrait_type;
61 Объявляет — typename object_type::allocator_type a{ alloc };
62 Объявляет — typename traits_type::pointer ptr{ traits_type::allocate( a, 1) };
63 Объявляет — typename ptrait_type::element_type* p = boost::to_address(ptr);
64 Защищённый блок — try
65   Вызывает traits_type::construct( a, p, a, std::forward< Fn >( fn) )
66   Обработчик исключения — catch (...)
67     Вызывает traits_type::deallocate( a, ptr, 1)
68     Выбрасывает исключение — throw;
70 Вызывает task_.reset(p)
```

<a id="sym-1638869"></a>

## boost::fibers::packaged_task::~packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 73 · function

```
boost::fibers::packaged_task::~packaged_task()
```

AST · строки 73–77

```
74 Если ( task_ && obtained_)
75   Вызывает task_->owner_destroyed()
```

<a id="sym-1638870"></a>

## boost::fibers::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 79 · prototype

```
boost::fibers::packaged_task::packaged_task(packaged_task const &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638871"></a>

## boost::fibers::packaged_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 80 · prototype

```
packaged_task & boost::fibers::packaged_task::operator =(packaged_task const &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638872"></a>

## boost::fibers::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 82 · function

```
boost::fibers::packaged_task::packaged_task(packaged_task && other)
```

AST · строки 82–86

```
82 Инициализирует — : obtained_{ other.obtained_ }, task_{ std::move( other.task_) }
85 Записывает в other.obtained_ значение false
```

<a id="sym-1638873"></a>

## boost::fibers::packaged_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 88 · function

```
packaged_task & boost::fibers::packaged_task::operator =(packaged_task && other)
```

Границы Ctags · строки 88–94

```
89 Если ( BOOST_LIKELY( this != & other) )
90   Объявляет — packaged_task tmp{ std::move( other) };
91   Вызывает swap( tmp)
93 Возвращает * this
```

<a id="sym-1638874"></a>

## boost::fibers::packaged_task::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 96 · function

```
void boost::fibers::packaged_task::swap(packaged_task & other)
```

AST · строки 96–99

```
97 Вызывает std::swap( obtained_, other.obtained_)
98 Вызывает task_.swap( other.task_)
```

<a id="sym-1638875"></a>

## boost::fibers::packaged_task::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 101 · function

```
bool boost::fibers::packaged_task::valid() const
```

AST · строки 101–103

```
102 Возвращает nullptr != task_.get()
```

<a id="sym-1638876"></a>

## boost::fibers::packaged_task::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 105 · function

```
future<R> boost::fibers::packaged_task::get_future()
```

AST · строки 105–115

```
106 Если ( obtained_)
107   Выбрасывает исключение — throw future_already_retrieved{};
109 Если ( BOOST_UNLIKELY( ! valid() ) )
110   Выбрасывает исключение — throw packaged_task_uninitialized{};
112 Записывает в obtained_ значение true
113 Возвращает future< R >{ boost::static_pointer_cast< detail::shared_state< R > >( task_) }
```

<a id="sym-1638877"></a>

## boost::fibers::packaged_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 117 · function

```
void boost::fibers::packaged_task::operator ()(Args...args)
```

AST · строки 117–122

```
118 Если ( BOOST_UNLIKELY( ! valid() ) )
119   Выбрасывает исключение — throw packaged_task_uninitialized{};
121 Вызывает task_->run( std::forward< Args >( args) ... )
```

<a id="sym-1638878"></a>

## boost::fibers::packaged_task::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 124 · function

```
void boost::fibers::packaged_task::reset()
```

AST · строки 124–132

```
125 Если ( BOOST_UNLIKELY( ! valid() ) )
126   Выбрасывает исключение — throw packaged_task_uninitialized{};
128 Объявляет — packaged_task tmp;
129 Записывает в tmp.task_ значение task_
130 Записывает в task_ значение tmp.task_->reset()
131 Записывает в obtained_ значение false
```

<a id="sym-1638879"></a>

## boost::fibers::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/packaged_task.hpp, строка 136 · function

```
void boost::fibers::swap(packaged_task<Signature> & l,packaged_task<Signature> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 136–138

```
137 Вызывает l.swap( r)
```

<a id="sym-1638880"></a>

## boost::fibers::detail::promise_base::promise_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 33 · function

```
boost::fibers::detail::promise_base::promise_base()
```

AST · строки 33–35

```
33 Инициализирует — : promise_base{ std::allocator_arg, std::allocator< promise_base >{} }
34 Пустое тело функции.
```

<a id="sym-1638881"></a>

## boost::fibers::detail::promise_base::promise_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 38 · function

```
boost::fibers::detail::promise_base::promise_base(std::allocator_arg_t,Allocator alloc)
```

AST · строки 38–53

```
39 Операция — typedef detail::shared_state_object< R, Allocator > object_type;
40 Операция — typedef std::allocator_traits< typename object_type::allocator_type > traits_type;
41 Операция — typedef pointer_traits< typename traits_type::pointer > ptrait_type;
42 Объявляет — typename object_type::allocator_type a{ alloc };
43 Объявляет — typename traits_type::pointer ptr{ traits_type::allocate( a, 1) };
44 Объявляет — typename ptrait_type::element_type* p = boost::to_address(ptr);
46 Защищённый блок — try
47   Вызывает traits_type::construct( a, p, a)
48   Обработчик исключения — catch (...)
49     Вызывает traits_type::deallocate( a, ptr, 1)
50     Выбрасывает исключение — throw;
52 Вызывает future_.reset(p)
```

<a id="sym-1638882"></a>

## boost::fibers::detail::promise_base::~promise_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 55 · function

```
boost::fibers::detail::promise_base::~promise_base()
```

AST · строки 55–59

```
56 Если ( future_ && obtained_)
57   Вызывает future_->owner_destroyed()
```

<a id="sym-1638883"></a>

## boost::fibers::detail::promise_base::promise_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 61 · prototype

```
boost::fibers::detail::promise_base::promise_base(promise_base const &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638884"></a>

## boost::fibers::detail::promise_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 62 · prototype

```
promise_base & boost::fibers::detail::promise_base::operator =(promise_base const &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638885"></a>

## boost::fibers::detail::promise_base::promise_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 64 · function

```
boost::fibers::detail::promise_base::promise_base(promise_base && other)
```

AST · строки 64–68

```
64 Инициализирует — : obtained_{ other.obtained_ }, future_{ std::move( other.future_) }
67 Записывает в other.obtained_ значение false
```

<a id="sym-1638886"></a>

## boost::fibers::detail::promise_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 70 · function

```
promise_base & boost::fibers::detail::promise_base::operator =(promise_base && other)
```

Границы Ctags · строки 70–76

```
71 Если ( BOOST_LIKELY( this != & other) )
72   Объявляет — promise_base tmp{ std::move( other) };
73   Вызывает swap( tmp)
75 Возвращает * this
```

<a id="sym-1638887"></a>

## boost::fibers::detail::promise_base::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 78 · function

```
future<R> boost::fibers::detail::promise_base::get_future()
```

AST · строки 78–87

```
79 Если ( BOOST_UNLIKELY( obtained_) )
80   Выбрасывает исключение — throw future_already_retrieved{};
82 Если ( BOOST_UNLIKELY( ! future_) )
83   Выбрасывает исключение — throw promise_uninitialized{};
85 Записывает в obtained_ значение true
86 Возвращает future< R >{ future_ }
```

<a id="sym-1638888"></a>

## boost::fibers::detail::promise_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 89 · function

```
void boost::fibers::detail::promise_base::swap(promise_base & other)
```

AST · строки 89–92

```
90 Вызывает std::swap( obtained_, other.obtained_)
91 Вызывает future_.swap( other.future_)
```

<a id="sym-1638889"></a>

## boost::fibers::detail::promise_base::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 94 · function

```
void boost::fibers::detail::promise_base::set_exception(std::exception_ptr p)
```

AST · строки 94–99

```
95 Если ( BOOST_UNLIKELY( ! future_) )
96   Выбрасывает исключение — throw promise_uninitialized{};
98 Вызывает future_->set_exception( p)
```

<a id="sym-1638890"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 110 · prototype

```
boost::fibers::promise::promise()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638891"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 113 · function

```
boost::fibers::promise::promise(std::allocator_arg_t,Allocator alloc)
```

AST · строки 113–115

```
113 Инициализирует — : base_type{ std::allocator_arg, alloc }
114 Пустое тело функции.
```

<a id="sym-1638892"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 117 · prototype

```
boost::fibers::promise::promise(promise const &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638893"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 118 · prototype

```
promise & boost::fibers::promise::operator =(promise const &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638894"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 120 · prototype

```
boost::fibers::promise::promise(promise && other)
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638895"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 121 · prototype

```
promise & boost::fibers::promise::operator =(promise && other)
```

Явное объявление · строки 121–121

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1638896"></a>

## boost::fibers::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 123 · function

```
void boost::fibers::promise::set_value(R const & value)
```

AST · строки 123–128

```
124 Если ( BOOST_UNLIKELY( ! base_type::future_) )
125   Выбрасывает исключение — throw promise_uninitialized{};
127 Вызывает base_type::future_->set_value( value)
```

<a id="sym-1638897"></a>

## boost::fibers::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 130 · function

```
void boost::fibers::promise::set_value(R && value)
```

AST · строки 130–135

```
131 Если ( BOOST_UNLIKELY( ! base_type::future_) )
132   Выбрасывает исключение — throw promise_uninitialized{};
134 Вызывает base_type::future_->set_value( std::move( value) )
```

<a id="sym-1638898"></a>

## boost::fibers::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 137 · function

```
void boost::fibers::promise::swap(promise & other)
```

Передаёт управление base_type::swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает base_type::swap( other)
```

<a id="sym-1638899"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 151 · prototype

```
boost::fibers::promise::promise()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638900"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 154 · function

```
boost::fibers::promise::promise(std::allocator_arg_t,Allocator alloc)
```

AST · строки 154–156

```
154 Инициализирует — : base_type{ std::allocator_arg, alloc }
155 Пустое тело функции.
```

<a id="sym-1638901"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 158 · prototype

```
boost::fibers::promise::promise(promise const &)
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638902"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 159 · prototype

```
promise & boost::fibers::promise::operator =(promise const &)
```

Явное объявление · строки 159–159

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638903"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 161 · prototype

```
boost::fibers::promise::promise(promise && other)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638904"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 162 · prototype

```
promise & boost::fibers::promise::operator =(promise && other)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1638905"></a>

## boost::fibers::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 164 · function

```
void boost::fibers::promise::set_value(R & value)
```

AST · строки 164–169

```
165 Если ( BOOST_UNLIKELY( ! base_type::future_) )
166   Выбрасывает исключение — throw promise_uninitialized{};
168 Вызывает base_type::future_->set_value( value)
```

<a id="sym-1638906"></a>

## boost::fibers::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 171 · function

```
void boost::fibers::promise::swap(promise & other)
```

Передаёт управление base_type::swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 171–173

```
172 Вызывает base_type::swap( other)
```

<a id="sym-1638907"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 185 · prototype

```
boost::fibers::promise::promise()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638908"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 188 · function

```
boost::fibers::promise::promise(std::allocator_arg_t,Allocator alloc)
```

AST · строки 188–190

```
188 Инициализирует — : base_type{ std::allocator_arg, alloc }
189 Пустое тело функции.
```

<a id="sym-1638909"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 192 · prototype

```
boost::fibers::promise::promise(promise const &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638910"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 193 · prototype

```
promise & boost::fibers::promise::operator =(promise const &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638911"></a>

## boost::fibers::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 195 · prototype

```
boost::fibers::promise::promise(promise && other)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638912"></a>

## boost::fibers::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 196 · prototype

```
promise & boost::fibers::promise::operator =(promise && other)
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1638913"></a>

## boost::fibers::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 199 · function

```
void boost::fibers::promise::set_value()
```

AST · строки 199–204

```
200 Если ( BOOST_UNLIKELY( ! base_type::future_) )
201   Выбрасывает исключение — throw promise_uninitialized{};
203 Вызывает base_type::future_->set_value()
```

<a id="sym-1638914"></a>

## boost::fibers::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 207 · function

```
void boost::fibers::promise::swap(promise & other)
```

Передаёт управление base_type::swap с аргументами  other. Сам вызов записан как отдельная инструкция.

AST · строки 207–209

```
208 Вызывает base_type::swap( other)
```

<a id="sym-1638915"></a>

## boost::fibers::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/future/promise.hpp, строка 216 · function

```
void boost::fibers::swap(promise<R> & l,promise<R> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 216–218

```
217 Вызывает l.swap( r)
```

<a id="sym-1638916"></a>

## boost::fibers::cuda::detail::trampoline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 37 · function

```
void boost::fibers::cuda::detail::trampoline(hipStream_t st,hipError_t status,void * vp)
```

AST · строки 37–40

```
38 Объявляет — Rendezvous * data = static_cast< Rendezvous * >( vp);
39 Вызывает data->notify( st, status)
```

<a id="sym-1638917"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::single_stream_rendezvous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 44 · function

```
boost::fibers::cuda::detail::single_stream_rendezvous::single_stream_rendezvous(hipStream_t st)
```

AST · строки 44–52

```
45 Объявляет — unsigned int flags = 0;
46 Объявляет — hipError_t status = ::hipStreamAddCallback( st, trampoline< single_stream_rendezvous >, this, flags);
47 Если ( hipSuccess != status)
48   Записывает в st_ значение st
49   Записывает в status_ значение status
50   Записывает в done_ значение true
```

<a id="sym-1638918"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 54 · function

```
void boost::fibers::cuda::detail::single_stream_rendezvous::notify(hipStream_t st,hipError_t status)
```

AST · строки 54–61

```
55 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
56 Записывает в st_ значение st
57 Записывает в status_ значение status
58 Записывает в done_ значение true
59 Вызывает lk.unlock()
60 Вызывает cv_.notify_one()
```

<a id="sym-1638919"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 63 · function

```
std::tuple<hipStream_t,hipError_t> boost::fibers::cuda::detail::single_stream_rendezvous::wait()
```

AST · строки 63–67

```
64 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
65 Вызывает cv_.wait( lk, [this]{ return done_; })
66 Возвращает std::make_tuple( st_, status_)
```

<a id="sym-1638920"></a>

## boost::fibers::cuda::detail::single_stream_rendezvous::wait::__anond5f21b030102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 65 · function

```
boost::fibers::cuda::detail::single_stream_rendezvous::wait::__anond5f21b030102
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает done_
```

<a id="sym-1638921"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::many_streams_rendezvous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 79 · function

```
boost::fibers::cuda::detail::many_streams_rendezvous::many_streams_rendezvous(std::initializer_list<hipStream_t> l)
```

AST · строки 79–91

```
79 Инициализирует — : stx_{ l }
81 Вызывает results_.reserve( stx_.size() )
82 Перебор — for ( hipStream_t st : stx_)
83   Объявляет — unsigned int flags = 0;
84   Объявляет — hipError_t status = ::hipStreamAddCallback( st, trampoline< many_streams_rendezvous >, this, flags);
85   Если ( hipSuccess != status)
86     Объявляет — std::unique_lock< mutex > lk{ mtx_ };
87     Вызывает stx_.erase( st)
88     Вызывает results_.push_back( std::make_tuple( st, status) )
```

<a id="sym-1638922"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 93 · function

```
void boost::fibers::cuda::detail::many_streams_rendezvous::notify(hipStream_t st,hipError_t status)
```

AST · строки 93–101

```
94 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
95 Вызывает stx_.erase( st)
96 Вызывает results_.push_back( std::make_tuple( st, status) )
97 Если ( stx_.empty() )
98   Вызывает lk.unlock()
99   Вызывает cv_.notify_one()
```

<a id="sym-1638923"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 103 · function

```
std::vector<std::tuple<hipStream_t,hipError_t>> boost::fibers::cuda::detail::many_streams_rendezvous::wait()
```

AST · строки 103–107

```
104 Объявляет — std::unique_lock< mutex > lk{ mtx_ };
105 Вызывает cv_.wait( lk, [this]{ return stx_.empty(); })
106 Возвращает results_
```

<a id="sym-1638924"></a>

## boost::fibers::cuda::detail::many_streams_rendezvous::wait::__anond5f21b030202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 105 · function

```
boost::fibers::cuda::detail::many_streams_rendezvous::wait::__anond5f21b030202
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает stx_.empty()
```

<a id="sym-1638925"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 118 · prototype

```
void boost::fibers::cuda::waitfor_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638926"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 121 · function

```
std::tuple<hipStream_t,hipError_t> boost::fibers::cuda::waitfor_all(hipStream_t st)
```

AST · строки 121–124

```
122 Объявляет — detail::single_stream_rendezvous rendezvous( st);
123 Возвращает rendezvous.wait()
```

<a id="sym-1638927"></a>

## boost::fibers::cuda::waitfor_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/hip/waitfor.hpp, строка 127 · function

```
std::vector<std::tuple<hipStream_t,hipError_t>> boost::fibers::cuda::waitfor_all(hipStream_t st0,STP...stx)
```

AST · строки 127–131

```
128 Операция — static_assert( boost::fibers::detail::is_all_same< hipStream_t, STP ...>::value, "all arguments must be of type `CUstream*`.");
129 Объявляет — detail::many_streams_rendezvous rendezvous{ st0, stx ... };
130 Возвращает rendezvous.wait()
```

<a id="sym-1638928"></a>

## boost::fibers::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 42 · prototype

```
boost::fibers::mutex::mutex()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638929"></a>

## boost::fibers::mutex::~mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 44 · function

```
boost::fibers::mutex::~mutex()
```

AST · строки 44–47

```
45 Вызывает BOOST_ASSERT( nullptr == owner_)
46 Вызывает BOOST_ASSERT( wait_queue_.empty() )
```

<a id="sym-1638930"></a>

## boost::fibers::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 49 · prototype

```
boost::fibers::mutex::mutex(mutex const &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638931"></a>

## boost::fibers::mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 50 · prototype

```
mutex & boost::fibers::mutex::operator =(mutex const &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638932"></a>

## boost::fibers::mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 52 · prototype

```
void boost::fibers::mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638933"></a>

## boost::fibers::mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 54 · prototype

```
bool boost::fibers::mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638934"></a>

## boost::fibers::mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/mutex.hpp, строка 56 · prototype

```
void boost::fibers::mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638935"></a>

## boost::fibers::numa::algo::work_stealing::init_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 56 · prototype

```
void boost::fibers::numa::algo::work_stealing::init_(std::vector<boost::fibers::numa::node> const &,std::vector<intrusive_ptr<work_stealing>> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638936"></a>

## boost::fibers::numa::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 60 · prototype

```
boost::fibers::numa::algo::work_stealing::work_stealing(std::uint32_t,std::uint32_t,std::vector<boost::fibers::numa::node> const &,bool=false)
```

Вхождение вызова · строки 60–62

```
60 В теле другой функции вызывается work_stealing( std::uint32_t, std::uint32_t, std::vector< boost::fibers::numa::node > const&, bool = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1638937"></a>

## boost::fibers::numa::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 64 · prototype

```
boost::fibers::numa::algo::work_stealing::work_stealing(work_stealing const &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638938"></a>

## boost::fibers::numa::algo::work_stealing::work_stealing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 65 · prototype

```
boost::fibers::numa::algo::work_stealing::work_stealing(work_stealing &&)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638939"></a>

## boost::fibers::numa::algo::work_stealing::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 67 · prototype

```
work_stealing & boost::fibers::numa::algo::work_stealing::operator =(work_stealing const &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638940"></a>

## boost::fibers::numa::algo::work_stealing::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 68 · prototype

```
work_stealing & boost::fibers::numa::algo::work_stealing::operator =(work_stealing &&)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638941"></a>

## boost::fibers::numa::algo::work_stealing::awakened

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 70 · prototype

```
void boost::fibers::numa::algo::work_stealing::awakened(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638942"></a>

## boost::fibers::numa::algo::work_stealing::pick_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 72 · prototype

```
context * boost::fibers::numa::algo::work_stealing::pick_next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638943"></a>

## boost::fibers::numa::algo::work_stealing::steal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 74 · function

```
context * boost::fibers::numa::algo::work_stealing::steal()
```

Возвращает результат rqueue_.steal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает rqueue_.steal()
```

<a id="sym-1638944"></a>

## boost::fibers::numa::algo::work_stealing::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 78 · function

```
bool boost::fibers::numa::algo::work_stealing::has_ready_fibers() const
```

AST · строки 78–80

```
79 Возвращает ! rqueue_.empty()
```

<a id="sym-1638945"></a>

## boost::fibers::numa::algo::work_stealing::suspend_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 82 · prototype

```
void boost::fibers::numa::algo::work_stealing::suspend_until(std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638946"></a>

## boost::fibers::numa::algo::work_stealing::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/algo/work_stealing.hpp, строка 84 · prototype

```
void boost::fibers::numa::algo::work_stealing::notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638947"></a>

## boost::fibers::numa::pin_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/pin_thread.hpp, строка 26 · prototype

```
BOOST_FIBERS_DECL void boost::fibers::numa::pin_thread(std::uint32_t,std::thread::native_handle_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638948"></a>

## boost::fibers::numa::pin_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/pin_thread.hpp, строка 29 · prototype

```
BOOST_FIBERS_DECL void boost::fibers::numa::pin_thread(std::uint32_t cpuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638949"></a>

## boost::fibers::numa::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/topology.hpp, строка 33 · function

```
bool boost::fibers::numa::operator <(node const & lhs,node const & rhs)
```

Результат определяет оператор < для левого операнда lhs.id и правого операнда rhs.id.

AST · строки 33–35

```
34 Возвращает lhs.id < rhs.id
```

<a id="sym-1638950"></a>

## boost::fibers::numa::topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/numa/topology.hpp, строка 38 · prototype

```
BOOST_FIBERS_DECL std::vector<node> boost::fibers::numa::topology()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638951"></a>

## boost::this_fiber::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 29 · function

```
fibers::fiber::id boost::this_fiber::get_id()
```

AST · строки 29–31

```
30 Возвращает fibers::context::active()->get_id()
```

<a id="sym-1638952"></a>

## boost::this_fiber::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 34 · function

```
void boost::this_fiber::yield()
```

AST · строки 34–36

```
35 Вызывает fibers::context::active()->yield()
```

<a id="sym-1638953"></a>

## boost::this_fiber::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 39 · function

```
void boost::this_fiber::sleep_until(std::chrono::time_point<Clock,Duration> const & sleep_time_)
```

AST · строки 39–43

```
40 Объявляет — std::chrono::steady_clock::time_point sleep_time = boost::fibers::detail::convert( sleep_time_);
41 Объявляет — fibers::context * active_ctx = fibers::context::active();
42 Вызывает active_ctx->wait_until( sleep_time)
```

<a id="sym-1638954"></a>

## boost::this_fiber::sleep_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 46 · function

```
void boost::this_fiber::sleep_for(std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 46–49

```
47 Объявляет — fibers::context * active_ctx = fibers::context::active();
48 Вызывает active_ctx->wait_until( std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638955"></a>

## boost::this_fiber::properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 52 · function

```
PROPS & boost::this_fiber::properties()
```

Границы Ctags · строки 52–68

```
53 Объявляет — fibers::fiber_properties * props = fibers::context::active()->get_properties();
54 Если ( BOOST_LIKELY( nullptr == props) )
58   Вызывает yield()
62   Записывает в props значение fibers::context::active()->get_properties()
65   Вызывает BOOST_ASSERT_MSG( props, "this_fiber::properties not set")
67 Возвращает dynamic_cast< PROPS & >( * props )
```

<a id="sym-1638956"></a>

## boost::fibers::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 75 · function

```
bool boost::fibers::has_ready_fibers()
```

AST · строки 75–77

```
76 Возвращает boost::fibers::context::active()->get_scheduler()->has_ready_fibers()
```

<a id="sym-1638957"></a>

## boost::fibers::initialize_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 80 · function

```
bool boost::fibers::initialize_thread(algo::algorithm::ptr_t algo,stack_allocator_wrapper && salloc)
```

AST · строки 80–82

```
81 Возвращает boost::fibers::context::initialize_thread(algo, std::move(salloc))
```

<a id="sym-1638958"></a>

## boost::fibers::use_scheduling_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/operations.hpp, строка 85 · function

```
void boost::fibers::use_scheduling_algorithm(Args &&...args)
```

AST · строки 85–87

```
86 Вызывает initialize_thread(new SchedAlgo(std::forward< Args >( args) ... ), make_stack_allocator_wrapper<boost::fibers::default_stack>())
```

<a id="sym-1638959"></a>

## boost::fibers::fiber_properties::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/properties.hpp, строка 46 · prototype

```
void boost::fibers::fiber_properties::notify()
```

Комментарий исходника

```
Inform the relevant algorithm instance that something important
has changed, so it can (presumably) adjust its data structures
accordingly.
```

<a id="sym-1638960"></a>

## boost::fibers::fiber_properties::fiber_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/properties.hpp, строка 57 · function

```
boost::fibers::fiber_properties::fiber_properties(context * ctx)
```

AST · строки 57–59

```
57 Инициализирует — : ctx_{ ctx }
58 Пустое тело функции.
```

<a id="sym-1638961"></a>

## boost::fibers::fiber_properties::~fiber_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/properties.hpp, строка 64 · prototype

```
boost::fibers::fiber_properties::~fiber_properties()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638962"></a>

## boost::fibers::fiber_properties::set_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/properties.hpp, строка 68 · function

```
void boost::fibers::fiber_properties::set_algorithm(algo::algorithm * algo)
```

Выполняет присваивание algo_ из algo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–70

```
69 Записывает в algo_ значение algo
```

<a id="sym-1638963"></a>

## boost::fibers::fiber_properties::set_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/properties.hpp, строка 74 · function

```
void boost::fibers::fiber_properties::set_context(context * ctx)
```

AST · строки 74–78

```
75 Вызывает BOOST_ASSERT( ctx_ == nullptr )
76 Вызывает BOOST_ASSERT( ctx != nullptr )
77 Записывает в ctx_ значение ctx
```

<a id="sym-1638964"></a>

## boost::fibers::recursive_mutex::recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 47 · prototype

```
boost::fibers::recursive_mutex::recursive_mutex()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638965"></a>

## boost::fibers::recursive_mutex::~recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 49 · function

```
boost::fibers::recursive_mutex::~recursive_mutex()
```

AST · строки 49–53

```
50 Вызывает BOOST_ASSERT( nullptr == owner_)
51 Вызывает BOOST_ASSERT( 0 == count_)
52 Вызывает BOOST_ASSERT( wait_queue_.empty() )
```

<a id="sym-1638966"></a>

## boost::fibers::recursive_mutex::recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 55 · prototype

```
boost::fibers::recursive_mutex::recursive_mutex(recursive_mutex const &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638967"></a>

## boost::fibers::recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 56 · prototype

```
recursive_mutex & boost::fibers::recursive_mutex::operator =(recursive_mutex const &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638968"></a>

## boost::fibers::recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 58 · prototype

```
void boost::fibers::recursive_mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638969"></a>

## boost::fibers::recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 60 · prototype

```
bool boost::fibers::recursive_mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638970"></a>

## boost::fibers::recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_mutex.hpp, строка 62 · prototype

```
void boost::fibers::recursive_mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638971"></a>

## boost::fibers::recursive_timed_mutex::try_lock_until_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 48 · prototype

```
bool boost::fibers::recursive_timed_mutex::try_lock_until_(std::chrono::steady_clock::time_point const & timeout_time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1639.md#sym-1638978) · [строка 74](symbols-1639.md#sym-1638979)

<a id="sym-1638972"></a>

## boost::fibers::recursive_timed_mutex::recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 51 · prototype

```
boost::fibers::recursive_timed_mutex::recursive_timed_mutex()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1638973"></a>

## boost::fibers::recursive_timed_mutex::~recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 53 · function

```
boost::fibers::recursive_timed_mutex::~recursive_timed_mutex()
```

AST · строки 53–57

```
54 Вызывает BOOST_ASSERT( nullptr == owner_)
55 Вызывает BOOST_ASSERT( 0 == count_)
56 Вызывает BOOST_ASSERT( wait_queue_.empty() )
```

<a id="sym-1638974"></a>

## boost::fibers::recursive_timed_mutex::recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 59 · prototype

```
boost::fibers::recursive_timed_mutex::recursive_timed_mutex(recursive_timed_mutex const &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638975"></a>

## boost::fibers::recursive_timed_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 60 · prototype

```
recursive_timed_mutex & boost::fibers::recursive_timed_mutex::operator =(recursive_timed_mutex const &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638976"></a>

## boost::fibers::recursive_timed_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 62 · prototype

```
void boost::fibers::recursive_timed_mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638977"></a>

## boost::fibers::recursive_timed_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 64 · prototype

```
bool boost::fibers::recursive_timed_mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638978"></a>

## boost::fibers::recursive_timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 67 · function

```
bool boost::fibers::recursive_timed_mutex::try_lock_until(std::chrono::time_point<Clock,Duration> const & timeout_time_)
```

AST · строки 67–70

```
68 Объявляет — std::chrono::steady_clock::time_point timeout_time = detail::convert( timeout_time_);
69 Возвращает try_lock_until_( timeout_time)
```

<a id="sym-1638979"></a>

## boost::fibers::recursive_timed_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 73 · function

```
bool boost::fibers::recursive_timed_mutex::try_lock_for(std::chrono::duration<Rep,Period> const & timeout_duration)
```

AST · строки 73–75

```
74 Возвращает try_lock_until_( std::chrono::steady_clock::now() + timeout_duration)
```

<a id="sym-1638980"></a>

## boost::fibers::recursive_timed_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/recursive_timed_mutex.hpp, строка 77 · prototype

```
void boost::fibers::recursive_timed_mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638981"></a>

## boost::fibers::scheduler::timepoint_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 43 · function

```
bool boost::fibers::scheduler::timepoint_less::operator ()(context const & l,context const & r) const
```

Результат определяет оператор < для левого операнда l.tp_ и правого операнда r.tp_.

AST · строки 43–45

```
44 Возвращает l.tp_ < r.tp_
```

<a id="sym-1638982"></a>

## boost::fibers::scheduler::release_terminated_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 103 · prototype

```
void boost::fibers::scheduler::release_terminated_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638983"></a>

## boost::fibers::scheduler::remote_ready2ready_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 106 · prototype

```
void boost::fibers::scheduler::remote_ready2ready_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638984"></a>

## boost::fibers::scheduler::sleep2ready_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 109 · prototype

```
void boost::fibers::scheduler::sleep2ready_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638985"></a>

## boost::fibers::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 112 · prototype

```
boost::fibers::scheduler::scheduler(algo::algorithm::ptr_t algo)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается scheduler(algo::algorithm::ptr_t algo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1638986"></a>

## boost::fibers::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 114 · prototype

```
boost::fibers::scheduler::scheduler(scheduler const &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1638987"></a>

## boost::fibers::scheduler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 115 · prototype

```
scheduler & boost::fibers::scheduler::operator =(scheduler const &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1638988"></a>

## boost::fibers::scheduler::~scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 117 · prototype

```
boost::fibers::scheduler::~scheduler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638989"></a>

## boost::fibers::scheduler::schedule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 119 · prototype

```
void boost::fibers::scheduler::schedule(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638990"></a>

## boost::fibers::scheduler::schedule_from_remote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 122 · prototype

```
void boost::fibers::scheduler::schedule_from_remote(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638991"></a>

## boost::fibers::scheduler::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 125 · prototype

```
boost::context::fiber boost::fibers::scheduler::dispatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638992"></a>

## boost::fibers::scheduler::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 127 · prototype

```
boost::context::fiber boost::fibers::scheduler::terminate(detail::spinlock_lock &,context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638993"></a>

## boost::fibers::scheduler::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 129 · prototype

```
void boost::fibers::scheduler::yield(context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638994"></a>

## boost::fibers::scheduler::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 131 · prototype

```
bool boost::fibers::scheduler::wait_until(context *,std::chrono::steady_clock::time_point const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638995"></a>

## boost::fibers::scheduler::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 134 · prototype

```
bool boost::fibers::scheduler::wait_until(context *,std::chrono::steady_clock::time_point const &,detail::spinlock_lock &,waker &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638996"></a>

## boost::fibers::scheduler::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 139 · prototype

```
void boost::fibers::scheduler::suspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1638997"></a>

## boost::fibers::scheduler::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 140 · prototype

```
void boost::fibers::scheduler::suspend(detail::spinlock_lock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1638998"></a>

## boost::fibers::scheduler::has_ready_fibers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 142 · prototype

```
bool boost::fibers::scheduler::has_ready_fibers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1638999"></a>

## boost::fibers::scheduler::set_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 144 · prototype

```
void boost::fibers::scheduler::set_algo(algo::algorithm::ptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1639000"></a>

## boost::fibers::scheduler::attach_main_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fiber/scheduler.hpp, строка 146 · prototype

```
void boost::fibers::scheduler::attach_main_context(context *)
```

Реализация для этой записи пока не установлена.

