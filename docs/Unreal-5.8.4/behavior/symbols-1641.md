# Записи 1640001–1641000

[По модулям](README.md) · [Предыдущий том](symbols-1640.md) · [Следующий том](symbols-1642.md)

<a id="sym-1640001"></a>

## boost::foreach_detail_::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 787 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,C>::type> boost::foreach_detail_::rbegin(auto_any_t col,type2type<T,C> *,boost::mpl::true_ *)
```

AST с фрагментами · строки 787–791

```
789 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type>( boost::rbegin(auto_any_cast<T, C>(col)))
```

<a id="sym-1640002"></a>

## boost::foreach_detail_::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 795 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,C>::type> boost::foreach_detail_::rbegin(auto_any_t col,type2type<T,C> *,boost::mpl::false_ *)
```

AST с фрагментами · строки 795–801

```
797 Операция — typedef BOOST_DEDUCED_TYPENAME type2type<T, C>::type type;
798 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type iterator;
799 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type>( iterator(boost::rbegin(BOOST_FOREACH_DEREFOF((auto_any_cast<type *, boost::mpl::false_>(col))))))
```

<a id="sym-1640003"></a>

## boost::foreach_detail_::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 806 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,const_>::type> boost::foreach_detail_::rbegin(auto_any_t col,type2type<T,const_> *,bool *)
```

AST с фрагментами · строки 806–810

```
808 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, const_>::type>( boost::rbegin(*auto_any_cast<simple_variant<T>, boost::mpl::false_>(col).get()))
```

<a id="sym-1640004"></a>

## boost::foreach_detail_::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 816 · function

```
auto_any<reverse_iterator<T * >> boost::foreach_detail_::rbegin(auto_any_t col,type2type<T *,C> *,boost::mpl::true_ *)
```

AST · строки 816–822

```
818 Объявляет — T *p = auto_any_cast<T *, boost::mpl::false_>(col);
819 Цикл с условием — while(0 != *p)
820   Операция — ++p
821 Возвращает auto_any<reverse_iterator<T *> >(reverse_iterator<T *>(p))
```

<a id="sym-1640005"></a>

## boost::foreach_detail_::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 830 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,C>::type> boost::foreach_detail_::rend(auto_any_t col,type2type<T,C> *,boost::mpl::true_ *)
```

AST с фрагментами · строки 830–834

```
832 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type>( boost::rend(auto_any_cast<T, C>(col)))
```

<a id="sym-1640006"></a>

## boost::foreach_detail_::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 838 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,C>::type> boost::foreach_detail_::rend(auto_any_t col,type2type<T,C> *,boost::mpl::false_ *)
```

AST с фрагментами · строки 838–844

```
840 Операция — typedef BOOST_DEDUCED_TYPENAME type2type<T, C>::type type;
841 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type iterator;
842 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type>( iterator(boost::rend(BOOST_FOREACH_DEREFOF((auto_any_cast<type *, boost::mpl::false_>(col))))))
```

<a id="sym-1640007"></a>

## boost::foreach_detail_::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 849 · function

```
auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T,const_>::type> boost::foreach_detail_::rend(auto_any_t col,type2type<T,const_> *,bool *)
```

AST с фрагментами · строки 849–853

```
851 Возвращает auto_any<BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, const_>::type>( boost::rend(*auto_any_cast<simple_variant<T>, boost::mpl::false_>(col).get()))
```

<a id="sym-1640008"></a>

## boost::foreach_detail_::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 859 · function

```
auto_any<reverse_iterator<T * >> boost::foreach_detail_::rend(auto_any_t col,type2type<T *,C> *,boost::mpl::true_ *)
```

AST · строки 859–863

```
861 Возвращает auto_any<reverse_iterator<T *> >( reverse_iterator<T *>(auto_any_cast<T *, boost::mpl::false_>(col)))
```

<a id="sym-1640009"></a>

## boost::foreach_detail_::rdone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 870 · function

```
bool boost::foreach_detail_::rdone(auto_any_t cur,auto_any_t end,type2type<T,C> *)
```

AST с фрагментами · строки 870–874

```
872 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type iter_t;
873 Возвращает auto_any_cast<iter_t, boost::mpl::false_>(cur) == auto_any_cast<iter_t, boost::mpl::false_>(end)
```

<a id="sym-1640010"></a>

## boost::foreach_detail_::rnext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 880 · function

```
void boost::foreach_detail_::rnext(auto_any_t cur,type2type<T,C> *)
```

AST с фрагментами · строки 880–884

```
882 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type iter_t;
883 Операция — ++auto_any_cast<iter_t, boost::mpl::false_>(cur)
```

<a id="sym-1640011"></a>

## boost::foreach_detail_::rderef

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/foreach.hpp, строка 891 · function

```
BOOST_DEDUCED_TYPENAME foreach_reference<T,C>::type boost::foreach_detail_::rderef(auto_any_t cur,type2type<T,C> *)
```

AST с фрагментами · строки 891–895

```
893 Операция — typedef BOOST_DEDUCED_TYPENAME foreach_reverse_iterator<T, C>::type iter_t;
894 Возвращает *auto_any_cast<iter_t, boost::mpl::false_>(cur)
```

<a id="sym-1640012"></a>

## boost::io::basic_altstringbuf::basic_altstringbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 58 · function

```
boost::io::basic_altstringbuf::basic_altstringbuf(std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 58–61

```
60 Инициализирует — : putend_(NULL), is_allocated_(false), mode_(mode)
61 Пустое тело функции.
```

<a id="sym-1640013"></a>

## boost::io::basic_altstringbuf::basic_altstringbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 62 · function

```
boost::io::basic_altstringbuf::basic_altstringbuf(const string_type & s,::std::ios_base::openmode mode=::std::ios_base::in|::std::ios_base::out)
```

AST · строки 62–66

```
65 Инициализирует — : putend_(NULL), is_allocated_(false), mode_(mode)
66 Вызывает dealloc()
66 Вызывает str(s)
```

<a id="sym-1640014"></a>

## boost::io::basic_altstringbuf::~basic_altstringbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 67 · function

```
boost::io::basic_altstringbuf::~basic_altstringbuf()
```

Передаёт управление dealloc без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–68

```
68 Вызывает dealloc()
```

<a id="sym-1640015"></a>

## boost::io::basic_altstringbuf::clear_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 76 · prototype

```
void boost::io::basic_altstringbuf::clear_buffer()
```

[Разбор связанной реализации](symbols-1641.md#sym-1640043)

<a id="sym-1640016"></a>

## boost::io::basic_altstringbuf::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 77 · prototype

```
void boost::io::basic_altstringbuf::str(const string_type & s)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640044)

<a id="sym-1640017"></a>

## boost::io::basic_altstringbuf::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 80 · prototype

```
Ch * boost::io::basic_altstringbuf::begin() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640045)

Комментарий исходника

```
0-copy access :
```

<a id="sym-1640018"></a>

## boost::io::basic_altstringbuf::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 81 · prototype

```
size_type boost::io::basic_altstringbuf::size() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640046)

<a id="sym-1640019"></a>

## boost::io::basic_altstringbuf::cur_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 82 · prototype

```
size_type boost::io::basic_altstringbuf::cur_size() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640047)

<a id="sym-1640020"></a>

## boost::io::basic_altstringbuf::pend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 83 · function

```
Ch * boost::io::basic_altstringbuf::pend() const
```

AST · строки 83–84

```
84 Возвращает ((putend_ < pptr()) ? pptr() : putend_)
```

<a id="sym-1640021"></a>

## boost::io::basic_altstringbuf::pcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 85 · function

```
size_type boost::io::basic_altstringbuf::pcount() const
```

AST · строки 85–86

```
86 Возвращает static_cast<size_type>( pptr() - pbase())
```

<a id="sym-1640022"></a>

## boost::io::basic_altstringbuf::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 89 · function

```
string_type boost::io::basic_altstringbuf::str() const
```

AST · строки 89–90

```
90 Возвращает string_type(begin(), size())
```

<a id="sym-1640023"></a>

## boost::io::basic_altstringbuf::cur_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 91 · function

```
string_type boost::io::basic_altstringbuf::cur_str() const
```

AST · строки 91–92

```
92 Возвращает string_type(begin(), cur_size())
```

<a id="sym-1640024"></a>

## boost::io::basic_altstringbuf::basic_altstringbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 94 · function

```
boost::io::basic_altstringbuf::basic_altstringbuf(basic_altstringbuf * s,::std::ios_base::openmode mode=::std::ios_base::in|::std::ios_base::out)
```

AST · строки 94–98

```
97 Инициализирует — : putend_(NULL), is_allocated_(false), mode_(mode)
98 Вызывает dealloc()
98 Вызывает str(s)
```

<a id="sym-1640025"></a>

## boost::io::basic_altstringbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 100 · prototype

```
pos_type boost::io::basic_altstringbuf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which=::std::ios_base::in|::std::ios_base::out)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640048)

<a id="sym-1640026"></a>

## boost::io::basic_altstringbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 103 · prototype

```
pos_type boost::io::basic_altstringbuf::seekpos(pos_type pos,::std::ios_base::openmode which=::std::ios_base::in|::std::ios_base::out)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640049)

<a id="sym-1640027"></a>

## boost::io::basic_altstringbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 106 · prototype

```
int_type boost::io::basic_altstringbuf::underflow()
```

[Разбор связанной реализации](symbols-1641.md#sym-1640050)

<a id="sym-1640028"></a>

## boost::io::basic_altstringbuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 107 · prototype

```
int_type boost::io::basic_altstringbuf::pbackfail(int_type meta=compat_traits_type::eof ())
```

[Разбор связанной реализации](symbols-1641.md#sym-1640051)

<a id="sym-1640029"></a>

## boost::io::basic_altstringbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 108 · prototype

```
int_type boost::io::basic_altstringbuf::overflow(int_type meta=compat_traits_type::eof ())
```

[Разбор связанной реализации](symbols-1641.md#sym-1640052)

<a id="sym-1640030"></a>

## boost::io::basic_altstringbuf::dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 109 · prototype

```
void boost::io::basic_altstringbuf::dealloc()
```

[Разбор связанной реализации](symbols-1641.md#sym-1640053)

<a id="sym-1640031"></a>

## boost::io::basic_oaltstringstream::No_Op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 130 · function

```
const T & boost::io::basic_oaltstringstream::No_Op::operator ()(const T & arg)
```

Границы Ctags · строки 130–130

```
130 Возвращает arg
```

<a id="sym-1640032"></a>

## boost::io::basic_oaltstringstream::basic_oaltstringstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 141 · function

```
boost::io::basic_oaltstringstream::basic_oaltstringstream()
```

AST · строки 141–143

```
142 Инициализирует — : pbase_type(new stringbuf_t), stream_t(pbase_type::member.get())
143 Пустое тело функции.
```

<a id="sym-1640033"></a>

## boost::io::basic_oaltstringstream::basic_oaltstringstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 144 · function

```
boost::io::basic_oaltstringstream::basic_oaltstringstream(::boost::shared_ptr<stringbuf_t> buf)
```

AST · строки 144–146

```
145 Инициализирует — : pbase_type(buf), stream_t(pbase_type::member.get())
146 Пустое тело функции.
```

<a id="sym-1640034"></a>

## boost::io::basic_oaltstringstream::basic_oaltstringstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 147 · function

```
boost::io::basic_oaltstringstream::basic_oaltstringstream(stringbuf_t * buf)
```

AST · строки 147–149

```
148 Инициализирует — : pbase_type(buf, No_Op() ), stream_t(pbase_type::member.get())
149 Пустое тело функции.
```

<a id="sym-1640035"></a>

## boost::io::basic_oaltstringstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 150 · function

```
stringbuf_t * boost::io::basic_oaltstringstream::rdbuf() const
```

Возвращает результат pbase_type::member.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–151

```
151 Возвращает pbase_type::member.get()
```

<a id="sym-1640036"></a>

## boost::io::basic_oaltstringstream::clear_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 152 · function

```
void boost::io::basic_oaltstringstream::clear_buffer()
```

AST · строки 152–153

```
153 Вызывает rdbuf()->clear_buffer()
```

<a id="sym-1640037"></a>

## boost::io::basic_oaltstringstream::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 156 · function

```
Ch * boost::io::basic_oaltstringstream::begin() const
```

AST · строки 156–157

```
157 Возвращает rdbuf()->begin()
```

<a id="sym-1640038"></a>

## boost::io::basic_oaltstringstream::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 158 · function

```
size_type boost::io::basic_oaltstringstream::size() const
```

AST · строки 158–159

```
159 Возвращает rdbuf()->size()
```

<a id="sym-1640039"></a>

## boost::io::basic_oaltstringstream::cur_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 160 · function

```
size_type boost::io::basic_oaltstringstream::cur_size() const
```

AST · строки 160–161

```
161 Возвращает rdbuf()->cur_size()
```

<a id="sym-1640040"></a>

## boost::io::basic_oaltstringstream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 164 · function

```
string_type boost::io::basic_oaltstringstream::str() const
```

AST · строки 164–165

```
165 Возвращает rdbuf()->str()
```

<a id="sym-1640041"></a>

## boost::io::basic_oaltstringstream::cur_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 166 · function

```
string_type boost::io::basic_oaltstringstream::cur_str() const
```

AST · строки 166–167

```
167 Возвращает rdbuf()->cur_str()
```

<a id="sym-1640042"></a>

## boost::io::basic_oaltstringstream::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream.hpp, строка 168 · function

```
void boost::io::basic_oaltstringstream::str(const string_type & s)
```

AST · строки 168–169

```
169 Вызывает rdbuf()->str(s)
```

<a id="sym-1640043"></a>

## boost::io::basic_altstringbuf::clear_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 22 · function

```
void boost::io::basic_altstringbuf::clear_buffer()
```

AST · строки 22–33

```
23 Объявляет — const Ch * p = pptr();
24 Объявляет — const Ch * b = pbase();
25 Если (p != NULL && p != b)
26   Вызывает seekpos(0, ::std::ios_base::out)
28 Записывает в p значение gptr()
29 Записывает в b значение eback()
30 Если (p != NULL && p != b)
31   Вызывает seekpos(0, ::std::ios_base::in)
```

<a id="sym-1640044"></a>

## boost::io::basic_altstringbuf::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 37 · function

```
void boost::io::basic_altstringbuf::str(const string_type & s)
```

AST · строки 37–63

```
38 Объявляет — size_type sz=s.size();
39 Если (sz != 0 && mode_ & (::std::ios_base::in | ::std::ios_base::out) )
40   Ветка препроцессора — #ifdef _RWSTD_NO_CLASS_PARTIAL_SPEC
41     Объявляет — void *vd_ptr = boost::allocator_allocate(alloc_, sz, is_allocated_? eback() : 0);
42     Объявляет — Ch *new_ptr = static_cast<Ch *>(vd_ptr);
43     Ветка препроцессора — #else
44       Объявляет — Ch *new_ptr = boost::allocator_allocate(alloc_, sz, is_allocated_? eback() : 0);
47   Вызывает dealloc()
48   Записывает в sz значение s.copy(new_ptr, sz)
49   Записывает в putend_ значение new_ptr + sz
50   Если (mode_ & ::std::ios_base::in)
51     Вызывает streambuf_t::setg(new_ptr, new_ptr, new_ptr + sz)
52   Если (mode_ & ::std::ios_base::out)
53     Вызывает streambuf_t::setp(new_ptr, new_ptr + sz)
54     Если (mode_ & (::std::ios_base::app | ::std::ios_base::ate))
55       Вызывает streambuf_t::pbump(static_cast<int>(sz))
56     Если (gptr() == NULL)
57       Вызывает streambuf_t::setg(new_ptr, NULL, new_ptr)
59   Записывает в is_allocated_ значение true
61 Иначе
62   Вызывает dealloc()
```

<a id="sym-1640045"></a>

## boost::io::basic_altstringbuf::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 66 · function

```
Ch * boost::io::basic_altstringbuf::begin() const
```

AST · строки 66–72

```
67 Если (mode_ & ::std::ios_base::out && pptr() != NULL)
68   Возвращает pbase()
69 Иначе
69   Если (mode_ & ::std::ios_base::in && gptr() != NULL)
70     Возвращает eback()
71 Возвращает NULL
```

<a id="sym-1640046"></a>

## boost::io::basic_altstringbuf::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 77 · function

```
std::basic_string<Ch,Tr,Alloc>::size_type boost::io::basic_altstringbuf::size() const
```

AST · строки 77–84

```
78 Если (mode_ & ::std::ios_base::out && pptr())
79   Возвращает static_cast<size_type>(pend() - pbase())
80 Иначе
80   Если (mode_ & ::std::ios_base::in && gptr())
81     Возвращает static_cast<size_type>(egptr() - eback())
82   Иначе
83     Возвращает 0
```

<a id="sym-1640047"></a>

## boost::io::basic_altstringbuf::cur_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 89 · function

```
std::basic_string<Ch,Tr,Alloc>::size_type boost::io::basic_altstringbuf::cur_size() const
```

AST · строки 89–96

```
90 Если (mode_ & ::std::ios_base::out && pptr())
91   Возвращает static_cast<streamsize>( pptr() - pbase())
92 Иначе
92   Если (mode_ & ::std::ios_base::in && gptr())
93     Возвращает static_cast<streamsize>( gptr() - eback())
94   Иначе
95     Возвращает 0
```

<a id="sym-1640048"></a>

## boost::io::basic_altstringbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 101 · function

```
basic_altstringbuf<Ch,Tr,Alloc>::pos_type boost::io::basic_altstringbuf::seekoff(off_type off,::std::ios_base::seekdir way,::std::ios_base::openmode which)
```

AST · строки 101–140

```
102 Если (pptr() != NULL && putend_ < pptr())
103   Записывает в putend_ значение pptr()
104 Если (which & ::std::ios_base::in && gptr() != NULL)
106   Если (way == ::std::ios_base::end)
107     Обновляет off операцией += с static_cast<off_type>(putend_ - gptr())
108   Иначе
108     Если (way == ::std::ios_base::beg)
109       Обновляет off операцией += с static_cast<off_type>(eback() - gptr())
110     Иначе
110       Если (way != ::std::ios_base::cur || (which & ::std::ios_base::out) )
112         Возвращает pos_type(off_type(-1))
113   Если (eback() <= off+gptr() && off+gptr() <= putend_ )
115     Вызывает streambuf_t::gbump(static_cast<int>(off))
116     Если (which & ::std::ios_base::out && pptr() != NULL)
118       Вызывает streambuf_t::pbump(static_cast<int>(gptr()-pptr()))
120   Иначе
121     Записывает в off значение off_type(-1)
123 Иначе
123   Если (which & ::std::ios_base::out && pptr() != NULL)
125     Если (way == ::std::ios_base::end)
126       Обновляет off операцией += с static_cast<off_type>(putend_ - pptr())
127     Иначе
127       Если (way == ::std::ios_base::beg)
128         Обновляет off операцией += с static_cast<off_type>(pbase() - pptr())
129       Иначе
130         Возвращает pos_type(off_type(-1))
131     Если (pbase() <= off+pptr() && off+pptr() <= putend_)
133       Вызывает streambuf_t::pbump(static_cast<int>(off))
134     Иначе
135       Записывает в off значение off_type(-1)
137   Иначе
138     Записывает в off значение off_type(-1)
139 Возвращает (pos_type(off))
```

<a id="sym-1640049"></a>

## boost::io::basic_altstringbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 147 · function

```
basic_altstringbuf<Ch,Tr,Alloc>::pos_type boost::io::basic_altstringbuf::seekpos(pos_type pos,::std::ios_base::openmode which)
```

AST · строки 147–179

```
148 Объявляет — off_type off = off_type(pos);
149 Если (pptr() != NULL && putend_ < pptr())
150   Записывает в putend_ значение pptr()
151 Если (off != off_type(-1))
152   Если (which & ::std::ios_base::in && gptr() != NULL)
154     Если (0 <= off && off <= putend_ - eback())
155       Вызывает streambuf_t::gbump(static_cast<int>(eback() - gptr() + off))
156       Если (which & ::std::ios_base::out && pptr() != NULL)
158         Вызывает streambuf_t::pbump(static_cast<int>(gptr()-pptr()))
161     Иначе
162       Записывает в off значение off_type(-1)
164   Иначе
164     Если (which & ::std::ios_base::out && pptr() != NULL)
166       Если (0 <= off && off <= putend_ - eback())
167         Вызывает streambuf_t::pbump(static_cast<int>(eback() - pptr() + off))
168       Иначе
169         Записывает в off значение off_type(-1)
171     Иначе
172       Записывает в off значение off_type(-1)
173   Возвращает (pos_type(off))
175 Иначе
176   Вызывает BOOST_ASSERT(0)
177   Возвращает pos_type(off_type(-1))
```

<a id="sym-1640050"></a>

## boost::io::basic_altstringbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 186 · function

```
basic_altstringbuf<Ch,Tr,Alloc>::int_type boost::io::basic_altstringbuf::underflow()
```

AST · строки 186–201

```
187 Если (gptr() == NULL)
188   Возвращает (compat_traits_type::eof())
189 Иначе
189   Если (gptr() < egptr())
190     Возвращает (compat_traits_type::to_int_type(*gptr()))
191   Иначе
191     Если (mode_ & ::std::ios_base::in && pptr() != NULL && (gptr() < pptr() || gptr() < putend_) )
194       Если (putend_ < pptr())
195         Записывает в putend_ значение pptr()
196       Вызывает streambuf_t::setg(eback(), gptr(), putend_)
197       Возвращает (compat_traits_type::to_int_type(*gptr()))
199     Иначе
200       Возвращает (compat_traits_type::eof())
```

<a id="sym-1640051"></a>

## boost::io::basic_altstringbuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 208 · function

```
basic_altstringbuf<Ch,Tr,Alloc>::int_type boost::io::basic_altstringbuf::pbackfail(int_type meta)
```

AST · строки 208–221

```
209 Если (gptr() != NULL && (eback() < gptr()) && (mode_ & (::std::ios_base::out) || compat_traits_type::eq_int_type(compat_traits_type::eof(), meta) || compat_traits_type::eq(compat_traits_type::to_char_type(meta), gptr()[-1]) ) )
213   Вызывает streambuf_t::gbump(-1)
214   Если (!compat_traits_type::eq_int_type(compat_traits_type::eof(), meta))
216     Записывает в *gptr() значение compat_traits_type::to_char_type(meta)
217   Возвращает (compat_traits_type::not_eof(meta))
219 Иначе
220   Возвращает (compat_traits_type::eof())
```

<a id="sym-1640052"></a>

## boost::io::basic_altstringbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 228 · function

```
basic_altstringbuf<Ch,Tr,Alloc>::int_type boost::io::basic_altstringbuf::overflow(int_type meta)
```

AST · строки 228–296

```
229 Ветка препроцессора — #ifdef BOOST_MSVC
230   Операция — #pragma warning(push)
231   Операция — #pragma warning(disable:4996)
233 Если (compat_traits_type::eq_int_type(compat_traits_type::eof(), meta))
234   Возвращает compat_traits_type::not_eof(meta)
235 Иначе
235   Если (pptr() != NULL && pptr() < epptr())
236     Вызывает streambuf_t::sputc(compat_traits_type::to_char_type(meta))
237     Возвращает meta
239   Иначе
239     Если (! (mode_ & ::std::ios_base::out))
241       Возвращает compat_traits_type::eof()
242     Иначе
243       Объявляет — std::size_t prev_size = pptr() == NULL ? 0 : epptr() - eback();
244       Объявляет — std::size_t new_size = prev_size;
246       Объявляет — std::size_t add_size = new_size / 2;
247       Если (add_size < alloc_min)
248         Записывает в add_size значение alloc_min
249       Объявляет — Ch * newptr = NULL, *oldptr = eback();
252       Цикл с условием — while (0 < add_size && ((std::numeric_limits<std::size_t>::max)() - add_size < new_size) )
254         Обновляет add_size операцией /= с 2
255       Если (0 < add_size)
256         Обновляет new_size операцией += с add_size
257         Ветка препроцессора — #ifdef _RWSTD_NO_CLASS_PARTIAL_SPEC
258           Объявляет — void *vdptr = boost::allocator_allocate(alloc_, new_size, is_allocated_? oldptr : 0);
259           Записывает в newptr значение static_cast<Ch *>(vdptr)
260           Ветка препроцессора — #else
261             Записывает в newptr значение boost::allocator_allocate(alloc_, new_size, is_allocated_? oldptr : 0)
265       Если (0 < prev_size)
266         Вызывает compat_traits_type::copy(newptr, oldptr, prev_size)
267       Если (is_allocated_)
268         Вызывает alloc_.deallocate(oldptr, prev_size)
269       Записывает в is_allocated_ значение true
271       Если (prev_size == 0)
272         Записывает в putend_ значение newptr
273         Вызывает streambuf_t::setp(newptr, newptr + new_size)
274         Если (mode_ & ::std::ios_base::in)
275           Вызывает streambuf_t::setg(newptr, newptr, newptr + 1)
276         Иначе
277           Вызывает streambuf_t::setg(newptr, 0, newptr)
279       Иначе
280         Записывает в putend_ значение putend_ - oldptr + newptr
281         Объявляет — int pptr_count = static_cast<int>(pptr()-pbase());
282         Объявляет — int gptr_count = static_cast<int>(gptr()-eback());
283         Вызывает streambuf_t::setp(pbase() - oldptr + newptr, newptr + new_size)
284         Вызывает streambuf_t::pbump(pptr_count)
285         Если (mode_ & ::std::ios_base::in)
286           Вызывает streambuf_t::setg(newptr, newptr + gptr_count, pptr() + 1)
287         Иначе
288           Вызывает streambuf_t::setg(newptr, 0, newptr)
290       Вызывает streambuf_t::sputc(compat_traits_type::to_char_type(meta))
291       Возвращает meta
293 Ветка препроцессора — #ifdef BOOST_MSVC
294   Операция — #pragma warning(pop)
```

<a id="sym-1640053"></a>

## boost::io::basic_altstringbuf::dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/alt_sstream_impl.hpp, строка 300 · function

```
void boost::io::basic_altstringbuf::dealloc()
```

AST · строки 300–307

```
301 Если (is_allocated_)
302   Вызывает alloc_.deallocate(eback(), (pptr() != NULL ? epptr() : egptr()) - eback())
303 Записывает в is_allocated_ значение false
304 Вызывает streambuf_t::setg(0, 0, 0)
305 Вызывает streambuf_t::setp(0, 0)
306 Записывает в putend_ значение NULL
```

<a id="sym-1640054"></a>

## boost::io::detail::disambiguater::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/msvc_disambiguater.hpp, строка 30 · function

```
void boost::io::detail::disambiguater::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,group1<U> const & x,long)
```

AST · строки 30–33

```
32 Операция — os << group_head(x.a1_)
```

<a id="sym-1640055"></a>

## boost::io::detail::disambiguater::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/msvc_disambiguater.hpp, строка 34 · function

```
void boost::io::detail::disambiguater::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,T const & x,int)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1640056"></a>

## boost::io::detail::disambiguater::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/msvc_disambiguater.hpp, строка 38 · function

```
void boost::io::detail::disambiguater::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,group1<U> const & x,long)
```

AST · строки 38–41

```
40 Операция — os << group_last(x.a1_)
```

<a id="sym-1640057"></a>

## boost::io::detail::disambiguater::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/msvc_disambiguater.hpp, строка 42 · function

```
void boost::io::detail::disambiguater::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,T const & x,int)
```

AST · строки 42–45

```
44 Операция — os << x
```

<a id="sym-1640058"></a>

## std::basic_ios::basic_ios

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 72 · function

```
std::basic_ios::basic_ios(streambuf * p)
```

AST · строки 72–72

```
72 Инициализирует — : ostream(p)
72 Пустое тело функции.
```

<a id="sym-1640059"></a>

## std::basic_ios::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 73 · function

```
char std::basic_ios::fill() const
```

Возвращает результат ios::fill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает ios::fill()
```

<a id="sym-1640060"></a>

## std::basic_ios::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 74 · function

```
char std::basic_ios::fill(char c)
```

Возвращает результат ios::fill с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает ios::fill(c)
```

<a id="sym-1640061"></a>

## std::basic_ios::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 75 · function

```
char std::basic_ios::widen(char c)
```

AST · строки 75–75

```
75 Возвращает c
```

<a id="sym-1640062"></a>

## std::basic_ios::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 76 · function

```
char std::basic_ios::narrow(char c,char def)
```

AST · строки 76–76

```
76 Возвращает c
```

<a id="sym-1640063"></a>

## std::basic_ios::copyfmt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 77 · function

```
basic_ios & std::basic_ios::copyfmt(const ios & right)
```

Границы Ctags · строки 77–84

```
78 Вызывает fill(right.fill())
79 Вызывает flags(right.flags() )
80 Вызывает exceptions(right.exceptions())
81 Вызывает width(right.width())
82 Вызывает precision(right.precision())
83 Возвращает *this
```

<a id="sym-1640064"></a>

## std::basic_ostream::basic_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 97 · function

```
std::basic_ostream::basic_ostream(streambuf * p)
```

AST · строки 97–97

```
97 Инициализирует — : basic_ios<char,Tr> (p)
97 Пустое тело функции.
```

<a id="sym-1640065"></a>

## boost::io::CompatTraits::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 121 · function

```
char_type boost::io::CompatTraits::to_char_type(const int_type & meta)
```

AST · строки 121–122

```
122 Возвращает static_cast<char_type>(meta)
```

<a id="sym-1640066"></a>

## boost::io::CompatTraits::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 124 · function

```
int_type boost::io::CompatTraits::to_int_type(const char_type & ch)
```

AST · строки 124–125

```
125 Возвращает static_cast<int_type>(static_cast<unsigned char>(ch) )
```

<a id="sym-1640067"></a>

## boost::io::CompatTraits::eq_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 127 · function

```
bool boost::io::CompatTraits::eq_int_type(const int_type & left,const int_type & right)
```

Результат определяет оператор == для левого операнда left и правого операнда right.

AST · строки 127–128

```
128 Возвращает left == right
```

<a id="sym-1640068"></a>

## boost::io::CompatTraits::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 130 · function

```
int_type boost::io::CompatTraits::eof()
```

AST · строки 130–132

```
131 Возвращает static_cast<int_type>(EOF)
```

<a id="sym-1640069"></a>

## boost::io::CompatTraits::not_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/detail/workarounds_gcc-2_95.hpp, строка 134 · function

```
int_type boost::io::CompatTraits::not_eof(const int_type & meta)
```

AST · строки 134–136

```
135 Возвращает (meta == eof()) ? 0 : meta
```

<a id="sym-1640070"></a>

## boost::io::format_error::format_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 33 · function

```
boost::io::format_error::format_error()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1640071"></a>

## boost::io::format_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 34 · function

```
const char * boost::io::format_error::what() const
```

Границы Ctags · строки 34–37

```
35 Возвращает "boost::format_error: " "format generic failure"
```

<a id="sym-1640072"></a>

## boost::io::bad_format_string::bad_format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 44 · function

```
boost::io::bad_format_string::bad_format_string(std::size_t pos,std::size_t size)
```

AST · строки 44–45

```
45 Инициализирует — : pos_(pos), next_(size)
45 Пустое тело функции.
```

<a id="sym-1640073"></a>

## boost::io::bad_format_string::get_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 46 · function

```
std::size_t boost::io::bad_format_string::get_pos() const
```

AST · строки 46–46

```
46 Возвращает pos_
```

<a id="sym-1640074"></a>

## boost::io::bad_format_string::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 47 · function

```
std::size_t boost::io::bad_format_string::get_next() const
```

AST · строки 47–47

```
47 Возвращает next_
```

<a id="sym-1640075"></a>

## boost::io::bad_format_string::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 48 · function

```
const char * boost::io::bad_format_string::what() const
```

Границы Ctags · строки 48–50

```
49 Возвращает "boost::bad_format_string: format-string is ill-formed"
```

<a id="sym-1640076"></a>

## boost::io::too_few_args::too_few_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 57 · function

```
boost::io::too_few_args::too_few_args(std::size_t cur,std::size_t expected)
```

AST · строки 57–58

```
58 Инициализирует — : cur_(cur), expected_(expected)
58 Пустое тело функции.
```

<a id="sym-1640077"></a>

## boost::io::too_few_args::get_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 59 · function

```
std::size_t boost::io::too_few_args::get_cur() const
```

AST · строки 59–59

```
59 Возвращает cur_
```

<a id="sym-1640078"></a>

## boost::io::too_few_args::get_expected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 60 · function

```
std::size_t boost::io::too_few_args::get_expected() const
```

AST · строки 60–60

```
60 Возвращает expected_
```

<a id="sym-1640079"></a>

## boost::io::too_few_args::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 61 · function

```
const char * boost::io::too_few_args::what() const
```

Границы Ctags · строки 61–64

```
62 Возвращает "boost::too_few_args: " "format-string referred to more arguments than were passed"
```

<a id="sym-1640080"></a>

## boost::io::too_many_args::too_many_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 71 · function

```
boost::io::too_many_args::too_many_args(std::size_t cur,std::size_t expected)
```

AST · строки 71–72

```
72 Инициализирует — : cur_(cur), expected_(expected)
72 Пустое тело функции.
```

<a id="sym-1640081"></a>

## boost::io::too_many_args::get_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 73 · function

```
std::size_t boost::io::too_many_args::get_cur() const
```

AST · строки 73–73

```
73 Возвращает cur_
```

<a id="sym-1640082"></a>

## boost::io::too_many_args::get_expected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 74 · function

```
std::size_t boost::io::too_many_args::get_expected() const
```

AST · строки 74–74

```
74 Возвращает expected_
```

<a id="sym-1640083"></a>

## boost::io::too_many_args::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 75 · function

```
const char * boost::io::too_many_args::what() const
```

Границы Ctags · строки 75–78

```
76 Возвращает "boost::too_many_args: " "format-string referred to fewer arguments than were passed"
```

<a id="sym-1640084"></a>

## boost::io::out_of_range::out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 86 · function

```
boost::io::out_of_range::out_of_range(int index,int beg,int end)
```

AST · строки 86–87

```
87 Инициализирует — : index_(index), beg_(beg), end_(end)
87 Пустое тело функции.
```

<a id="sym-1640085"></a>

## boost::io::out_of_range::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 88 · function

```
int boost::io::out_of_range::get_index() const
```

AST · строки 88–88

```
88 Возвращает index_
```

<a id="sym-1640086"></a>

## boost::io::out_of_range::get_beg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 89 · function

```
int boost::io::out_of_range::get_beg() const
```

AST · строки 89–89

```
89 Возвращает beg_
```

<a id="sym-1640087"></a>

## boost::io::out_of_range::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 90 · function

```
int boost::io::out_of_range::get_end() const
```

AST · строки 90–90

```
90 Возвращает end_
```

<a id="sym-1640088"></a>

## boost::io::out_of_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/exceptions.hpp, строка 91 · function

```
const char * boost::io::out_of_range::what() const
```

Границы Ctags · строки 91–95

```
92 Возвращает "boost::out_of_range: " "tried to refer to an argument (or item) number which" " is out of range, according to the format string"
```

<a id="sym-1640089"></a>

## boost::io::detail::mk_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 30 · function

```
void boost::io::detail::mk_str(std::basic_string<Ch,Tr,Alloc> & res,const Ch * beg,typename std::basic_string<Ch,Tr,Alloc>::size_type size,std::streamsize w,const Ch fill_char,std::ios_base::fmtflags f,const Ch prefix_space,bool center)
```

AST · строки 30–70

```
41 Операция — typedef typename std::basic_string<Ch,Tr,Alloc>::size_type size_type;
42 Вызывает res.resize(0)
43 Если (w<=0 || static_cast<size_type>(w) <=size)
45   Вызывает res.reserve(size + !!prefix_space)
46   Если (prefix_space)
47     Вызывает res.append(1, prefix_space)
48   Если (size)
49     Вызывает res.append(beg, size)
51 Иначе
52   Объявляет — std::streamsize n=static_cast<std::streamsize>(w-size-!!prefix_space);
53   Объявляет — std::streamsize n_after = 0, n_before = 0;
54   Вызывает res.reserve(static_cast<size_type>(w))
55   Если (center)
56     Операция — n_after = n/2, n_before = n - n_after
57   Иначе
58     Если (f & std::ios_base::left)
59       Записывает в n_after значение n
60     Иначе
61       Записывает в n_before значение n
63   Если (n_before)
63     Вызывает res.append(static_cast<size_type>(n_before), fill_char)
64   Если (prefix_space)
65     Вызывает res.append(1, prefix_space)
66   Если (size)
67     Вызывает res.append(beg, size)
68   Если (n_after)
68     Вызывает res.append(static_cast<size_type>(n_after), fill_char)
```

<a id="sym-1640090"></a>

## boost::io::detail::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 78 · function

```
void boost::io::detail::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const T & x)
```

AST · строки 78–80

```
79 Вызывает disambiguater<Ch, Tr, T>::put_head(os, x, 1L)
```

<a id="sym-1640091"></a>

## boost::io::detail::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 82 · function

```
void boost::io::detail::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const T & x)
```

AST · строки 82–84

```
83 Вызывает disambiguater<Ch, Tr, T>::put_last(os, x, 1L)
```

<a id="sym-1640092"></a>

## boost::io::detail::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 89 · function

```
void boost::io::detail::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> &,const T &)
```

AST · строки 89–90

```
89 Пустое тело функции.
```

<a id="sym-1640093"></a>

## boost::io::detail::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 93 · function

```
void boost::io::detail::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group1<T> & x)
```

AST · строки 93–95

```
94 Операция — os << group_head(x.a1_)
```

<a id="sym-1640094"></a>

## boost::io::detail::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 98 · function

```
void boost::io::detail::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const T & x)
```

AST · строки 98–100

```
99 Операция — os << x
```

<a id="sym-1640095"></a>

## boost::io::detail::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 103 · function

```
void boost::io::detail::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group1<T> & x)
```

AST · строки 103–105

```
104 Операция — os << group_last(x.a1_)
```

<a id="sym-1640096"></a>

## boost::io::detail::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 109 · function

```
void boost::io::detail::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> &,T &)
```

AST · строки 109–110

```
109 Пустое тело функции.
```

<a id="sym-1640097"></a>

## boost::io::detail::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 113 · function

```
void boost::io::detail::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,T & x)
```

AST · строки 113–115

```
114 Операция — os << x
```

<a id="sym-1640098"></a>

## boost::io::detail::call_put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 120 · function

```
void boost::io::detail::call_put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const void * x)
```

AST · строки 120–122

```
121 Вызывает put_head(os, *(static_cast<T const *>(x)))
```

<a id="sym-1640099"></a>

## boost::io::detail::call_put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 125 · function

```
void boost::io::detail::call_put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const void * x)
```

AST · строки 125–127

```
126 Вызывает put_last(os, *(static_cast<T const *>(x)))
```

<a id="sym-1640100"></a>

## boost::io::detail::put_holder::put_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 132 · function

```
boost::io::detail::put_holder::put_holder(T & t)
```

AST · строки 132–136

```
133 Инициализирует — : arg(&t), put_head(&call_put_head<Ch, Tr, T>), put_last(&call_put_last<Ch, Tr, T>)
136 Пустое тело функции.
```

<a id="sym-1640101"></a>

## boost::io::detail::put_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 143 · function

```
void boost::io::detail::put_head(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const put_holder<Ch,Tr> & t)
```

Передаёт управление t.put_head с аргументами os, t.arg. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает t.put_head(os, t.arg)
```

<a id="sym-1640102"></a>

## boost::io::detail::put_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 148 · function

```
void boost::io::detail::put_last(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const put_holder<Ch,Tr> & t)
```

Передаёт управление t.put_last с аргументами os, t.arg. Сам вызов записан как отдельная инструкция.

AST · строки 148–150

```
149 Вызывает t.put_last(os, t.arg)
```

<a id="sym-1640103"></a>

## boost::io::detail::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 154 · function

```
void boost::io::detail::put(T x,const format_item<Ch,Tr,Alloc> & specs,typename basic_format<Ch,Tr,Alloc>::string_type & res,typename basic_format<Ch,Tr,Alloc>::internal_streambuf_t & buf,io::detail::locale_t * loc_p=NULL)
```

AST · строки 154–278

```
160 Ветка препроцессора — #ifdef BOOST_MSVC
164   Операция — #pragma warning(push)
165   Операция — #pragma warning(disable:4267)
170 Операция — typedef typename basic_format<Ch, Tr, Alloc>::string_type string_type;
171 Операция — typedef typename basic_format<Ch, Tr, Alloc>::format_item_t format_item_t;
172 Операция — typedef typename string_type::size_type size_type;
174 Объявляет — basic_oaltstringstream<Ch, Tr, Alloc> oss( &buf);
176 Ветка препроцессора — #if !defined(BOOST_NO_STD_LOCALE)
177   Если (loc_p != NULL)
178     Вызывает oss.imbue(*loc_p)
181 Вызывает specs.fmtstate_.apply_on(oss, loc_p)
184 Вызывает put_head( oss, x )
188 Объявляет — const std::ios_base::fmtflags fl=oss.flags();
189 Объявляет — const bool internal = (fl & std::ios_base::internal) != 0;
190 Объявляет — const std::streamsize w = oss.width();
191 Объявляет — const bool two_stepped_padding= internal && (w!=0);
193 Вызывает res.resize(0)
194 Если (! two_stepped_padding)
195   Если (w>0)
196     Вызывает oss.width(0)
197   Вызывает put_last( oss, x)
198   Объявляет — const Ch * res_beg = buf.pbase();
199   Объявляет — Ch prefix_space = 0;
200   Если (specs.pad_scheme_ & format_item_t::spacepad)
201     Если (buf.pcount()== 0 || (res_beg[0] !=oss.widen('+') && res_beg[0] !=oss.widen('-') ))
203       Записывает в prefix_space значение oss.widen(' ')
204   Объявляет — size_type res_size = (std::min)( (static_cast<size_type>((specs.truncate_ & (std::numeric_limits<size_type>::max)())) - !!prefix_space), buf.pcount() );
207   Вызывает mk_str(res, res_beg, res_size, w, oss.fill(), fl, prefix_space, (specs.pad_scheme_ & format_item_t::centered) !=0 )
210 Иначе
214   Вызывает put_last( oss, x)
215   Объявляет — const Ch * res_beg = buf.pbase();
216   Объявляет — size_type res_size = buf.pcount();
217   Объявляет — bool prefix_space=false;
218   Если (specs.pad_scheme_ & format_item_t::spacepad)
219     Если (buf.pcount()== 0 || (res_beg[0] !=oss.widen('+') && res_beg[0] !=oss.widen('-') ))
221       Записывает в prefix_space значение true
222   Если (res_size == static_cast<size_type>(w) && w<=specs.truncate_ && !prefix_space)
224     Вызывает res.assign(res_beg, res_size)
226   Иначе
230     Вызывает res.assign(res_beg, res_size)
231     Записывает в res_beg значение NULL
234     Вызывает buf.clear_buffer()
235     Объявляет — basic_oaltstringstream<Ch, Tr, Alloc> oss2( &buf);
236     Вызывает specs.fmtstate_.apply_on(oss2, loc_p)
237     Вызывает put_head( oss2, x )
239     Вызывает oss2.width(0)
240     Если (prefix_space)
241       Операция — oss2 << ' '
242     Вызывает put_last(oss2, x )
243     Если (buf.pcount()==0 && specs.pad_scheme_ & format_item_t::spacepad)
244       Записывает в prefix_space значение true
245       Операция — oss2 << ' '
248     Объявляет — const Ch * tmp_beg = buf.pbase();
249     Объявляет — size_type tmp_size = (std::min)( (static_cast<size_type>(specs.truncate_ & (std::numeric_limits<size_type>::max)())), buf.pcount());
253     Если (static_cast<size_type>(w) <= tmp_size)
255       Вызывает res.assign(tmp_beg, tmp_size)
257     Иначе
259       Объявляет — size_type sz = (std::min)(res_size + (prefix_space ? 1 : 0), tmp_size);
260       Объявляет — size_type i = prefix_space;
261       Цикл — for(; i<sz && tmp_beg[i] == res[i - (prefix_space ? 1 : 0)]; ++i)
262       Если (i>=tmp_size)
262         Записывает в i значение prefix_space
263       Вызывает res.assign(tmp_beg, i)
264       Объявляет — std::streamsize d = w - static_cast<std::streamsize>(tmp_size);
265       Вызывает BOOST_ASSERT(d>0)
266       Вызывает res.append(static_cast<size_type>( d ), oss2.fill())
267       Вызывает res.append(tmp_beg+i, tmp_size-i)
268       Вызывает BOOST_ASSERT(i+(tmp_size-i)+(std::max)(d,(std::streamsize)0) == static_cast<size_type>(w))
270       Вызывает BOOST_ASSERT(res.size() == static_cast<size_type>(w))
274 Вызывает buf.clear_buffer()
275 Ветка препроцессора — #ifdef BOOST_MSVC
276   Операция — #pragma warning(pop)
```

<a id="sym-1640104"></a>

## boost::io::detail::distribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 282 · function

```
void boost::io::detail::distribute(basic_format<Ch,Tr,Alloc> & self,T x)
```

AST · строки 282–295

```
284 Если (self.cur_arg_ >= self.num_args_)
285   Если ( self.exceptions() & too_many_args_bit )
286     Вызывает boost::throw_exception(too_many_args(self.cur_arg_, self.num_args_))
287   Иначе
287     Завершает вызов без значения
289 Цикл — for(unsigned long i=0; i < self.items_.size(); ++i)
290   Если (self.items_[i].argN_ == self.cur_arg_)
291     Вызывает put<Ch, Tr, Alloc, T> (x, self.items_[i], self.items_[i].res_, self.buf_, boost::get_pointer(self.loc_) )
```

<a id="sym-1640105"></a>

## boost::io::detail::feed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 299 · function

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::feed_impl(basic_format<Ch,Tr,Alloc> & self,T x)
```

AST · строки 299–308

```
300 Если (self.dumped_)
300   Вызывает self.clear()
301 Вызывает distribute<Ch, Tr, Alloc, T> (self, x)
302 Операция — ++self.cur_arg_
303 Если (self.bound_.size() != 0)
304   Цикл с условием — while( self.cur_arg_ < self.num_args_ && self.bound_[self.cur_arg_] )
305     Операция — ++self.cur_arg_
307 Возвращает self
```

<a id="sym-1640106"></a>

## boost::io::detail::feed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/feed_args.hpp, строка 312 · function

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::feed(basic_format<Ch,Tr,Alloc> & self,T x)
```

AST · строки 312–314

```
313 Возвращает feed_impl<Ch, Tr, Alloc, const put_holder<Ch, Tr>&>(self, put_holder<Ch, Tr>(x))
```

<a id="sym-1640107"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 41 · prototype

```
boost::basic_format::basic_format(const Ch * str=NULL)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640137)

<a id="sym-1640108"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 42 · prototype

```
boost::basic_format::basic_format(const string_type & s)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640141)

<a id="sym-1640109"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 43 · prototype

```
boost::basic_format::basic_format(const basic_format & x)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640142)

<a id="sym-1640110"></a>

## boost::basic_format::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 44 · prototype

```
basic_format & boost::basic_format::operator =(const basic_format & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640111"></a>

## boost::basic_format::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 45 · prototype

```
void boost::basic_format::swap(basic_format & x)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640144)

<a id="sym-1640112"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 48 · prototype

```
boost::basic_format::basic_format(const Ch * str,const std::locale & loc)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640138)

<a id="sym-1640113"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 49 · prototype

```
boost::basic_format::basic_format(const string_type & s,const std::locale & loc)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640139)

<a id="sym-1640114"></a>

## boost::basic_format::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 51 · prototype

```
io::detail::locale_t boost::basic_format::getloc() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640140)

<a id="sym-1640115"></a>

## boost::basic_format::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 53 · prototype

```
basic_format & boost::basic_format::clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 156](symbols-1641.md#sym-1640149) · [строка 170](symbols-1641.md#sym-1640150)

<a id="sym-1640116"></a>

## boost::basic_format::clear_binds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 54 · prototype

```
basic_format & boost::basic_format::clear_binds()
```

Реализация для этой записи пока не установлена.

<a id="sym-1640117"></a>

## boost::basic_format::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 55 · prototype

```
basic_format & boost::basic_format::parse(const string_type &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1641.md#sym-1640137) · [строка 42](symbols-1641.md#sym-1640138) · [строка 50](symbols-1641.md#sym-1640139) · [строка 64](symbols-1641.md#sym-1640141)

<a id="sym-1640118"></a>

## boost::basic_format::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 58 · prototype

```
size_type boost::basic_format::size() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640156)

Комментарий исходника

```
** formatted result ** //
```

<a id="sym-1640119"></a>

## boost::basic_format::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 59 · prototype

```
string_type boost::basic_format::str() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640155)

<a id="sym-1640120"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 63 · function

```
basic_format & boost::basic_format::operator %(const T & x)
```

Границы Ctags · строки 63–64

```
64 Возвращает io::detail::feed<CharT, Tr, Alloc, const T&>(*this,x)
```

<a id="sym-1640121"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 67 · function

```
basic_format & boost::basic_format::operator %(T & x)
```

Границы Ctags · строки 67–68

```
68 Возвращает io::detail::feed<CharT, Tr, Alloc, T&>(*this,x)
```

<a id="sym-1640122"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 72 · function

```
basic_format & boost::basic_format::operator %(volatile const T & x)
```

Границы Ctags · строки 72–74

```
73 Объявляет — const T v(x);
74 Возвращает io::detail::feed<CharT, Tr, Alloc, const T&>(*this, v)
```

<a id="sym-1640123"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 78 · function

```
basic_format & boost::basic_format::operator %(volatile T & x)
```

Границы Ctags · строки 78–80

```
79 Объявляет — T v(x);
80 Возвращает io::detail::feed<CharT, Tr, Alloc, T&>(*this, v)
```

<a id="sym-1640124"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 86 · function

```
basic_format & boost::basic_format::operator %(const int & x)
```

Границы Ctags · строки 86–87

```
87 Возвращает io::detail::feed<CharT, Tr, Alloc, const int&>(*this,x)
```

<a id="sym-1640125"></a>

## boost::basic_format::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 90 · function

```
basic_format & boost::basic_format::operator %(int & x)
```

Границы Ctags · строки 90–91

```
91 Возвращает io::detail::feed<CharT, Tr, Alloc, int&>(*this,x)
```

<a id="sym-1640126"></a>

## boost::basic_format::expected_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 96 · function

```
int boost::basic_format::expected_args() const
```

AST · строки 96–97

```
97 Возвращает num_args_
```

<a id="sym-1640127"></a>

## boost::basic_format::bound_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 99 · prototype

```
int boost::basic_format::bound_args() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640151)

Комментарий исходника

```
The number of arguments currently bound (see bind_arg(..) )
```

<a id="sym-1640128"></a>

## boost::basic_format::fed_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 101 · prototype

```
int boost::basic_format::fed_args() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640152)

Комментарий исходника

```
The number of arguments currently fed to the format object
```

<a id="sym-1640129"></a>

## boost::basic_format::cur_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 103 · prototype

```
int boost::basic_format::cur_arg() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640153)

Комментарий исходника

```
The index (1-based) of the current argument (i.e. next to be formatted)
```

<a id="sym-1640130"></a>

## boost::basic_format::remaining_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 105 · prototype

```
int boost::basic_format::remaining_args() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640154)

Комментарий исходника

```
The number of arguments still required to be fed
```

<a id="sym-1640131"></a>

## boost::basic_format::bind_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 110 · function

```
basic_format & boost::basic_format::bind_arg(int argN,const T & val)
```

Возвращает результат io::detail::bind_arg_body с аргументами *this, argN, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–111

```
111 Возвращает io::detail::bind_arg_body(*this, argN, val)
```

<a id="sym-1640132"></a>

## boost::basic_format::clear_bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 112 · prototype

```
basic_format & boost::basic_format::clear_bind(int argN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640133"></a>

## boost::basic_format::modify_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 114 · function

```
basic_format & boost::basic_format::modify_item(int itemN,T manipulator)
```

Границы Ctags · строки 114–115

```
115 Возвращает io::detail::modify_item_body<Ch,Tr, Alloc, T> (*this, itemN, manipulator)
```

<a id="sym-1640134"></a>

## boost::basic_format::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 118 · prototype

```
unsigned char boost::basic_format::exceptions() const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640145)

Комментарий исходника

```
Choosing which errors will throw exceptions :
```

<a id="sym-1640135"></a>

## boost::basic_format::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 119 · prototype

```
unsigned char boost::basic_format::exceptions(unsigned char newexcept)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640146)

<a id="sym-1640136"></a>

## boost::basic_format::make_or_reuse_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_class.hpp, строка 161 · prototype

```
void boost::basic_format::make_or_reuse_data(std::size_t nbitems)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640147)

<a id="sym-1640137"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 28 · function

```
boost::basic_format::basic_format(const Ch * s)
```

AST · строки 28–34

```
29 Инициализирует — : style_(0), cur_arg_(0), num_args_(0), dumped_(false), exceptions_(io::all_error_bits)
32 Если ( s)
33   Вызывает parse( s )
```

<a id="sym-1640138"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 38 · function

```
boost::basic_format::basic_format(const Ch * s,const std::locale & loc)
```

AST · строки 38–43

```
39 Инициализирует — : style_(0), cur_arg_(0), num_args_(0), dumped_(false), exceptions_(io::all_error_bits), loc_(loc)
42 Если (s)
42   Вызывает parse( s )
```

<a id="sym-1640139"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 46 · function

```
boost::basic_format::basic_format(const string_type & s,const std::locale & loc)
```

AST · строки 46–51

```
47 Инициализирует — : style_(0), cur_arg_(0), num_args_(0), dumped_(false), exceptions_(io::all_error_bits), loc_(loc)
50 Вызывает parse(s)
```

<a id="sym-1640140"></a>

## boost::basic_format::getloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 55 · function

```
io::detail::locale_t boost::basic_format::getloc() const
```

AST · строки 55–57

```
56 Возвращает loc_ ? loc_.get() : io::detail::locale_t()
```

<a id="sym-1640141"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 60 · function

```
boost::basic_format::basic_format(const string_type & s)
```

AST · строки 60–65

```
61 Инициализирует — : style_(0), cur_arg_(0), num_args_(0), dumped_(false), exceptions_(io::all_error_bits)
64 Вызывает parse(s)
```

<a id="sym-1640142"></a>

## boost::basic_format::basic_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 68 · function

```
boost::basic_format::basic_format(const basic_format & x)
```

AST · строки 68–73

```
69 Инициализирует — : items_(x.items_), bound_(x.bound_), style_(x.style_), cur_arg_(x.cur_arg_), num_args_(x.num_args_), dumped_(x.dumped_), prefix_(x.prefix_), exceptions_(x.exceptions_), loc_(x.loc_)
72 Пустое тело функции.
```

<a id="sym-1640143"></a>

## boost::basic_format::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 77 · function

```
basic_format<Ch,Tr,Alloc> & boost::basic_format::operator =(const basic_format & x)
```

AST · строки 77–82

```
78 Если (this == &x)
79   Возвращает *this
80 Вызывает (basic_format<Ch, Tr, Alloc>(x)).swap(*this)
81 Возвращает *this
```

<a id="sym-1640144"></a>

## boost::basic_format::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 85 · function

```
void boost::basic_format::swap(basic_format & x)
```

AST · строки 85–95

```
86 Вызывает std::swap(exceptions_, x.exceptions_)
87 Вызывает std::swap(style_, x.style_)
88 Вызывает std::swap(cur_arg_, x.cur_arg_)
89 Вызывает std::swap(num_args_, x.num_args_)
90 Вызывает std::swap(dumped_, x.dumped_)
92 Вызывает items_.swap(x.items_)
93 Вызывает prefix_.swap(x.prefix_)
94 Вызывает bound_.swap(x.bound_)
```

<a id="sym-1640145"></a>

## boost::basic_format::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 98 · function

```
unsigned char boost::basic_format::exceptions() const
```

AST · строки 98–100

```
99 Возвращает exceptions_
```

<a id="sym-1640146"></a>

## boost::basic_format::exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 103 · function

```
unsigned char boost::basic_format::exceptions(unsigned char newexcept)
```

AST · строки 103–107

```
104 Объявляет — unsigned char swp = exceptions_;
105 Записывает в exceptions_ значение newexcept
106 Возвращает swp
```

<a id="sym-1640147"></a>

## boost::basic_format::make_or_reuse_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 111 · function

```
void boost::basic_format::make_or_reuse_data(std::size_t nbitems)
```

AST · строки 111–127

```
112 Ветка препроцессора — #if !defined(BOOST_NO_STD_LOCALE)
113   Объявляет — Ch fill = ( BOOST_USE_FACET(std::ctype<Ch>, getloc()) ). widen(' ');
114   Ветка препроцессора — #else
115     Объявляет — Ch fill = ' ';
117 Если (items_.size() == 0)
118   Вызывает items_.assign( nbitems, format_item_t(fill) )
119 Иначе
120   Если (nbitems>items_.size())
121     Вызывает items_.resize(nbitems, format_item_t(fill))
122   Вызывает bound_.resize(0)
123   Цикл — for(std::size_t i=0; i < nbitems; ++i)
124     Вызывает items_[i].reset(fill)
126 Вызывает prefix_.resize(0)
```

<a id="sym-1640148"></a>

## boost::basic_format::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 131 · function

```
basic_format<Ch,Tr,Alloc> & boost::basic_format::clear()
```

AST · строки 131–149

```
135 Вызывает BOOST_ASSERT( bound_.size()==0 || num_args_ == static_cast<int>(bound_.size()) )
137 Цикл — for(unsigned long i=0; i<items_.size(); ++i)
139   Если ( bound_.size()==0 || items_[i].argN_<0 || !bound_[ items_[i].argN_ ] )
140     Вызывает items_[i].res_.resize(0)
142 Записывает в cur_arg_ значение 0
142 Записывает в dumped_ значение false
144 Если (bound_.size() != 0)
145   Цикл — for(; cur_arg_ < num_args_ && bound_[cur_arg_]; ++cur_arg_)
148 Возвращает *this
```

<a id="sym-1640149"></a>

## boost::basic_format::clear_binds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 153 · function

```
basic_format<Ch,Tr,Alloc> & boost::basic_format::clear_binds()
```

AST · строки 153–158

```
155 Вызывает bound_.resize(0)
156 Вызывает clear()
157 Возвращает *this
```

<a id="sym-1640150"></a>

## boost::basic_format::clear_bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 162 · function

```
basic_format<Ch,Tr,Alloc> & boost::basic_format::clear_bind(int argN)
```

AST · строки 162–172

```
164 Если (argN<1 || argN > num_args_ || bound_.size()==0 || !bound_[argN-1] )
165   Если ( exceptions() & io::out_of_range_bit)
166     Вызывает boost::throw_exception(io::out_of_range(argN, 1, num_args_+1 ) )
167   Иначе
167     Возвращает *this
169 Записывает в bound_[argN-1] значение false
170 Вызывает clear()
171 Возвращает *this
```

<a id="sym-1640151"></a>

## boost::basic_format::bound_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 176 · function

```
int boost::basic_format::bound_args() const
```

AST · строки 176–184

```
177 Если (bound_.size()==0)
178   Возвращает 0
179 Объявляет — int n=0;
180 Цикл — for(int i=0; i<num_args_ ; ++i)
181   Если (bound_[i])
182     Операция — ++n
183 Возвращает n
```

<a id="sym-1640152"></a>

## boost::basic_format::fed_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 188 · function

```
int boost::basic_format::fed_args() const
```

AST · строки 188–196

```
189 Если (bound_.size()==0)
190   Возвращает cur_arg_
191 Объявляет — int n=0;
192 Цикл — for(int i=0; i<cur_arg_ ; ++i)
193   Если (!bound_[i])
194     Операция — ++n
195 Возвращает n
```

<a id="sym-1640153"></a>

## boost::basic_format::cur_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 200 · function

```
int boost::basic_format::cur_arg() const
```

AST · строки 200–201

```
201 Возвращает cur_arg_+1
```

<a id="sym-1640154"></a>

## boost::basic_format::remaining_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 205 · function

```
int boost::basic_format::remaining_args() const
```

AST · строки 205–213

```
206 Если (bound_.size()==0)
207   Возвращает num_args_-cur_arg_
208 Объявляет — int n=0;
209 Цикл — for(int i=cur_arg_; i<num_args_ ; ++i)
210   Если (!bound_[i])
211     Операция — ++n
212 Возвращает n
```

<a id="sym-1640155"></a>

## boost::basic_format::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 218 · function

```
basic_format<Ch,Tr,Alloc>::string_type boost::basic_format::str() const
```

AST · строки 218–243

```
219 Если (items_.size()==0)
220   Возвращает prefix_
221 Если ( cur_arg_ < num_args_)
222   Если ( exceptions() & io::too_few_args_bit )
224     Вызывает boost::throw_exception(io::too_few_args(cur_arg_, num_args_))
226 Объявляет — unsigned long i;
227 Объявляет — string_type res;
228 Вызывает res.reserve(size())
229 Обновляет res операцией += с prefix_
230 Цикл — for(i=0; i < items_.size(); ++i)
231   Объявляет — const format_item_t& item = items_[i];
232   Обновляет res операцией += с item.res_
233   Если ( item.argN_ == format_item_t::argN_tabulation)
234     Вызывает BOOST_ASSERT( item.pad_scheme_ & format_item_t::tabulation)
235     Если ( static_cast<size_type>(item.fmtstate_.width_) > res.size() )
236       Вызывает res.append( static_cast<size_type>(item.fmtstate_.width_) - res.size(), item.fmtstate_.fill_ )
239   Обновляет res операцией += с item.appendix_
241 Записывает в dumped_ значение true
242 Возвращает res
```

<a id="sym-1640156"></a>

## boost::basic_format::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 246 · function

```
std::basic_string<Ch,Tr,Alloc>::size_type boost::basic_format::size() const
```

AST с фрагментами · строки 246–269

```
247 Ветка препроцессора — #ifdef BOOST_MSVC
251   Операция — #pragma warning(push)
252   Операция — #pragma warning(disable:4267)
254 Вызывает BOOST_USING_STD_MAX()
255 Объявляет — size_type sz = prefix_.size();
256 Объявляет — unsigned long i;
257 Цикл — for(i=0; i < items_.size(); ++i)
258   Объявляет — const format_item_t& item = items_[i];
259   Обновляет sz операцией += с item.res_.size()
260   Если ( item.argN_ == format_item_t::argN_tabulation)
261     Обновляет sz операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION (sz, static_cast<size_type>(item.fmtstate_.width_) )
263   Обновляет sz операцией += с item.appendix_.size()
265 Возвращает sz
266 Ветка препроцессора — #ifdef BOOST_MSVC
267   Операция — #pragma warning(pop)
```

<a id="sym-1640157"></a>

## boost::io::detail::bind_arg_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 276 · function

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::bind_arg_body(basic_format<Ch,Tr,Alloc> & self,int argN,const T & val)
```

AST с фрагментами · строки 276–308

```
279 Если (self.dumped_)
280   Вызывает self.clear()
281 Если (argN<1 || argN > self.num_args_)
282   Если ( self.exceptions() & io::out_of_range_bit )
283     Вызывает boost::throw_exception(io::out_of_range(argN, 1, self.num_args_+1 ) )
284   Иначе
284     Возвращает self
286 Если (self.bound_.size()==0)
287   Вызывает self.bound_.assign(self.num_args_,false)
288 Иначе
289   Вызывает BOOST_ASSERT( self.num_args_ == static_cast<signed int>(self.bound_.size()) )
290 Объявляет — int o_cur_arg = self.cur_arg_;
291 Записывает в self.cur_arg_ значение argN-1
293 Записывает в self.bound_[self.cur_arg_] значение false
294 Вызывает self.operator%(val)
298 Записывает в self.cur_arg_ значение o_cur_arg
299 Записывает в self.bound_[argN-1] значение true
300 Если (self.cur_arg_ == argN-1 )
302   Цикл с условием — while(self.cur_arg_ < self.num_args_ && self.bound_[self.cur_arg_])
303     Операция — ++self.cur_arg_
306 Вызывает BOOST_ASSERT( self.cur_arg_ >= self.num_args_ || ! self.bound_[self.cur_arg_])
307 Возвращает self
```

<a id="sym-1640158"></a>

## boost::io::detail::modify_item_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/format_implementation.hpp, строка 311 · function

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::modify_item_body(basic_format<Ch,Tr,Alloc> & self,int itemN,T manipulator)
```

AST · строки 311–321

```
314 Если (itemN<1 || itemN > static_cast<signed int>(self.items_.size() ))
315   Если ( self.exceptions() & io::out_of_range_bit )
316     Вызывает boost::throw_exception(io::out_of_range(itemN, 1, static_cast<int>(self.items_.size()) ))
317   Иначе
317     Возвращает self
319 Вызывает self.items_[itemN-1].fmtstate_. template apply_manip<T> ( manipulator )
320 Возвращает self
```

<a id="sym-1640159"></a>

## boost::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/free_funcs.hpp, строка 22 · function

```
std::basic_string<Ch,Tr,Alloc> boost::str(const basic_format<Ch,Tr,Alloc> & f)
```

Возвращает результат f.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает f.str()
```

<a id="sym-1640160"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/free_funcs.hpp, строка 33 · function

```
std::basic_ostream<Ch,Tr> & boost::operator <<(std::basic_ostream<Ch,Tr> & os,const basic_format<Ch,Tr,Alloc> & f)
```

Границы Ctags · строки 33–65

```
43 Операция — typedef boost::basic_format<Ch, Tr, Alloc> format_t;
44 Если (f.items_.size()==0)
45   Операция — os << f.prefix_
46 Иначе
47   Если (f.cur_arg_ < f.num_args_)
48     Если ( f.exceptions() & io::too_few_args_bit )
50       Вызывает boost::throw_exception(io::too_few_args(f.cur_arg_, f.num_args_))
51   Если (f.style_ & format_t::special_needs)
52     Операция — os << f.str()
53   Иначе
55     Операция — os << f.prefix_
56     Цикл — for(unsigned long i=0; i<f.items_.size(); ++i)
57       Объявляет — const typename format_t::format_item_t& item = f.items_[i];
58       Операция — os << item.res_
59       Операция — os << item.appendix_
63 Записывает в f.dumped_ значение true
64 Возвращает os
```

<a id="sym-1640161"></a>

## boost::io::detail::group0::group0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 39 · function

```
boost::io::detail::group0::group0()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1640162"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 45 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group0 &)
```

AST · строки 45–49

```
48 Возвращает os
```

<a id="sym-1640163"></a>

## boost::io::detail::group1::group1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 55 · function

```
boost::io::detail::group1::group1(T1 a1)
```

AST · строки 55–57

```
56 Инициализирует — : a1_(a1)
57 Пустое тело функции.
```

<a id="sym-1640164"></a>

## boost::io::detail::group1::group1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 58 · prototype

```
boost::io::detail::group1::group1(const group1 &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640165"></a>

## boost::io::detail::group1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 59 · prototype

```
group1 & boost::io::detail::group1::operator =(const group1 &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640166"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 65 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group1<T1> & x)
```

AST · строки 65–70

```
68 Операция — os << x.a1_
69 Возвращает os
```

<a id="sym-1640167"></a>

## boost::io::detail::group2::group2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 80 · function

```
boost::io::detail::group2::group2(T1 a1,T2 a2)
```

AST · строки 80–82

```
81 Инициализирует — : a1_(a1),a2_(a2)
82 Пустое тело функции.
```

<a id="sym-1640168"></a>

## boost::io::detail::group2::group2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 83 · prototype

```
boost::io::detail::group2::group2(const group2 &)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640169"></a>

## boost::io::detail::group2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 84 · prototype

```
group2 & boost::io::detail::group2::operator =(const group2 &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640170"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 90 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group2<T1,T2> & x)
```

AST · строки 90–95

```
93 Операция — os << x.a1_<< x.a2_
94 Возвращает os
```

<a id="sym-1640171"></a>

## boost::io::detail::group3::group3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 103 · function

```
boost::io::detail::group3::group3(T1 a1,T2 a2,T3 a3)
```

AST · строки 103–105

```
104 Инициализирует — : a1_(a1),a2_(a2),a3_(a3)
105 Пустое тело функции.
```

<a id="sym-1640172"></a>

## boost::io::detail::group3::group3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 106 · prototype

```
boost::io::detail::group3::group3(const group3 &)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640173"></a>

## boost::io::detail::group3::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 107 · prototype

```
group3 & boost::io::detail::group3::operator =(const group3 &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640174"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 113 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group3<T1,T2,T3> & x)
```

AST · строки 113–118

```
116 Операция — os << x.a1_<< x.a2_<< x.a3_
117 Возвращает os
```

<a id="sym-1640175"></a>

## boost::io::detail::group4::group4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 127 · function

```
boost::io::detail::group4::group4(T1 a1,T2 a2,T3 a3,T4 a4)
```

AST · строки 127–129

```
128 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4)
129 Пустое тело функции.
```

<a id="sym-1640176"></a>

## boost::io::detail::group4::group4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 130 · prototype

```
boost::io::detail::group4::group4(const group4 &)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640177"></a>

## boost::io::detail::group4::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 131 · prototype

```
group4 & boost::io::detail::group4::operator =(const group4 &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640178"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 137 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group4<T1,T2,T3,T4> & x)
```

AST · строки 137–142

```
140 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_
141 Возвращает os
```

<a id="sym-1640179"></a>

## boost::io::detail::group5::group5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 152 · function

```
boost::io::detail::group5::group5(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5)
```

AST · строки 152–154

```
153 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5)
154 Пустое тело функции.
```

<a id="sym-1640180"></a>

## boost::io::detail::group5::group5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 155 · prototype

```
boost::io::detail::group5::group5(const group5 &)
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640181"></a>

## boost::io::detail::group5::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 156 · prototype

```
group5 & boost::io::detail::group5::operator =(const group5 &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640182"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 162 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group5<T1,T2,T3,T4,T5> & x)
```

AST · строки 162–167

```
165 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_
166 Возвращает os
```

<a id="sym-1640183"></a>

## boost::io::detail::group6::group6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 178 · function

```
boost::io::detail::group6::group6(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6)
```

AST · строки 178–180

```
179 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5),a6_(a6)
180 Пустое тело функции.
```

<a id="sym-1640184"></a>

## boost::io::detail::group6::group6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 181 · prototype

```
boost::io::detail::group6::group6(const group6 &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640185"></a>

## boost::io::detail::group6::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 182 · prototype

```
group6 & boost::io::detail::group6::operator =(const group6 &)
```

Явное объявление · строки 182–182

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640186"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 188 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group6<T1,T2,T3,T4,T5,T6> & x)
```

AST · строки 188–193

```
191 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_<< x.a6_
192 Возвращает os
```

<a id="sym-1640187"></a>

## boost::io::detail::group7::group7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 205 · function

```
boost::io::detail::group7::group7(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7)
```

AST · строки 205–207

```
206 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5),a6_(a6),a7_(a7)
207 Пустое тело функции.
```

<a id="sym-1640188"></a>

## boost::io::detail::group7::group7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 208 · prototype

```
boost::io::detail::group7::group7(const group7 &)
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640189"></a>

## boost::io::detail::group7::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 209 · prototype

```
group7 & boost::io::detail::group7::operator =(const group7 &)
```

Явное объявление · строки 209–209

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640190"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 215 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group7<T1,T2,T3,T4,T5,T6,T7> & x)
```

AST · строки 215–220

```
218 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_<< x.a6_<< x.a7_
219 Возвращает os
```

<a id="sym-1640191"></a>

## boost::io::detail::group8::group8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 233 · function

```
boost::io::detail::group8::group8(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8)
```

AST · строки 233–235

```
234 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5),a6_(a6),a7_(a7),a8_(a8)
235 Пустое тело функции.
```

<a id="sym-1640192"></a>

## boost::io::detail::group8::group8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 236 · prototype

```
boost::io::detail::group8::group8(const group8 &)
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640193"></a>

## boost::io::detail::group8::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 237 · prototype

```
group8 & boost::io::detail::group8::operator =(const group8 &)
```

Явное объявление · строки 237–237

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640194"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 243 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group8<T1,T2,T3,T4,T5,T6,T7,T8> & x)
```

AST · строки 243–248

```
246 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_<< x.a6_<< x.a7_<< x.a8_
247 Возвращает os
```

<a id="sym-1640195"></a>

## boost::io::detail::group9::group9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 262 · function

```
boost::io::detail::group9::group9(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,T9 a9)
```

AST · строки 262–264

```
263 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5),a6_(a6),a7_(a7),a8_(a8),a9_(a9)
264 Пустое тело функции.
```

<a id="sym-1640196"></a>

## boost::io::detail::group9::group9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 265 · prototype

```
boost::io::detail::group9::group9(const group9 &)
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640197"></a>

## boost::io::detail::group9::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 266 · prototype

```
group9 & boost::io::detail::group9::operator =(const group9 &)
```

Явное объявление · строки 266–266

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640198"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 272 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group9<T1,T2,T3,T4,T5,T6,T7,T8,T9> & x)
```

AST · строки 272–277

```
275 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_<< x.a6_<< x.a7_<< x.a8_<< x.a9_
276 Возвращает os
```

<a id="sym-1640199"></a>

## boost::io::detail::group10::group10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 292 · function

```
boost::io::detail::group10::group10(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,T9 a9,T10 a10)
```

AST · строки 292–294

```
293 Инициализирует — : a1_(a1),a2_(a2),a3_(a3),a4_(a4),a5_(a5),a6_(a6),a7_(a7),a8_(a8),a9_(a9),a10_(a10)
294 Пустое тело функции.
```

<a id="sym-1640200"></a>

## boost::io::detail::group10::group10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 295 · prototype

```
boost::io::detail::group10::group10(const group10 &)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1640201"></a>

## boost::io::detail::group10::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 296 · prototype

```
group10 & boost::io::detail::group10::operator =(const group10 &)
```

Явное объявление · строки 296–296

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1640202"></a>

## boost::io::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 302 · function

```
BOOST_IO_STD basic_ostream<Ch,Tr> & boost::io::detail::operator <<(BOOST_IO_STD basic_ostream<Ch,Tr> & os,const group10<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10> & x)
```

AST · строки 302–307

```
305 Операция — os << x.a1_<< x.a2_<< x.a3_<< x.a4_<< x.a5_<< x.a6_<< x.a7_<< x.a8_<< x.a9_<< x.a10_
306 Возвращает os
```

<a id="sym-1640203"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 315 · function

```
group1<T1> boost::io::detail::group_head(group2<T1,T2> const & x)
```

AST · строки 315–318

```
317 Возвращает group1<T1> (x.a1_)
```

<a id="sym-1640204"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 323 · function

```
group1<T2> boost::io::detail::group_last(group2<T1,T2> const & x)
```

AST · строки 323–326

```
325 Возвращает group1<T2> (x.a2_)
```

<a id="sym-1640205"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 333 · function

```
group2<T1,T2> boost::io::detail::group_head(group3<T1,T2,T3> const & x)
```

AST · строки 333–336

```
335 Возвращает group2<T1,T2> (x.a1_,x.a2_)
```

<a id="sym-1640206"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 341 · function

```
group1<T3> boost::io::detail::group_last(group3<T1,T2,T3> const & x)
```

AST · строки 341–344

```
343 Возвращает group1<T3> (x.a3_)
```

<a id="sym-1640207"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 351 · function

```
group3<T1,T2,T3> boost::io::detail::group_head(group4<T1,T2,T3,T4> const & x)
```

AST · строки 351–354

```
353 Возвращает group3<T1,T2,T3> (x.a1_,x.a2_,x.a3_)
```

<a id="sym-1640208"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 359 · function

```
group1<T4> boost::io::detail::group_last(group4<T1,T2,T3,T4> const & x)
```

AST · строки 359–362

```
361 Возвращает group1<T4> (x.a4_)
```

<a id="sym-1640209"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 369 · function

```
group4<T1,T2,T3,T4> boost::io::detail::group_head(group5<T1,T2,T3,T4,T5> const & x)
```

AST · строки 369–372

```
371 Возвращает group4<T1,T2,T3,T4> (x.a1_,x.a2_,x.a3_,x.a4_)
```

<a id="sym-1640210"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 377 · function

```
group1<T5> boost::io::detail::group_last(group5<T1,T2,T3,T4,T5> const & x)
```

AST · строки 377–380

```
379 Возвращает group1<T5> (x.a5_)
```

<a id="sym-1640211"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 387 · function

```
group5<T1,T2,T3,T4,T5> boost::io::detail::group_head(group6<T1,T2,T3,T4,T5,T6> const & x)
```

AST · строки 387–390

```
389 Возвращает group5<T1,T2,T3,T4,T5> (x.a1_,x.a2_,x.a3_,x.a4_,x.a5_)
```

<a id="sym-1640212"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 395 · function

```
group1<T6> boost::io::detail::group_last(group6<T1,T2,T3,T4,T5,T6> const & x)
```

AST · строки 395–398

```
397 Возвращает group1<T6> (x.a6_)
```

<a id="sym-1640213"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 405 · function

```
group6<T1,T2,T3,T4,T5,T6> boost::io::detail::group_head(group7<T1,T2,T3,T4,T5,T6,T7> const & x)
```

AST · строки 405–408

```
407 Возвращает group6<T1,T2,T3,T4,T5,T6> (x.a1_,x.a2_,x.a3_,x.a4_,x.a5_,x.a6_)
```

<a id="sym-1640214"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 413 · function

```
group1<T7> boost::io::detail::group_last(group7<T1,T2,T3,T4,T5,T6,T7> const & x)
```

AST · строки 413–416

```
415 Возвращает group1<T7> (x.a7_)
```

<a id="sym-1640215"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 423 · function

```
group7<T1,T2,T3,T4,T5,T6,T7> boost::io::detail::group_head(group8<T1,T2,T3,T4,T5,T6,T7,T8> const & x)
```

AST · строки 423–426

```
425 Возвращает group7<T1,T2,T3,T4,T5,T6,T7> (x.a1_,x.a2_,x.a3_,x.a4_,x.a5_,x.a6_,x.a7_)
```

<a id="sym-1640216"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 431 · function

```
group1<T8> boost::io::detail::group_last(group8<T1,T2,T3,T4,T5,T6,T7,T8> const & x)
```

AST · строки 431–434

```
433 Возвращает group1<T8> (x.a8_)
```

<a id="sym-1640217"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 441 · function

```
group8<T1,T2,T3,T4,T5,T6,T7,T8> boost::io::detail::group_head(group9<T1,T2,T3,T4,T5,T6,T7,T8,T9> const & x)
```

AST · строки 441–444

```
443 Возвращает group8<T1,T2,T3,T4,T5,T6,T7,T8> (x.a1_,x.a2_,x.a3_,x.a4_,x.a5_,x.a6_,x.a7_,x.a8_)
```

<a id="sym-1640218"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 449 · function

```
group1<T9> boost::io::detail::group_last(group9<T1,T2,T3,T4,T5,T6,T7,T8,T9> const & x)
```

AST · строки 449–452

```
451 Возвращает group1<T9> (x.a9_)
```

<a id="sym-1640219"></a>

## boost::io::detail::group_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 459 · function

```
group9<T1,T2,T3,T4,T5,T6,T7,T8,T9> boost::io::detail::group_head(group10<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10> const & x)
```

AST · строки 459–462

```
461 Возвращает group9<T1,T2,T3,T4,T5,T6,T7,T8,T9> (x.a1_,x.a2_,x.a3_,x.a4_,x.a5_,x.a6_,x.a7_,x.a8_,x.a9_)
```

<a id="sym-1640220"></a>

## boost::io::detail::group_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 467 · function

```
group1<T10> boost::io::detail::group_last(group10<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10> const & x)
```

AST · строки 467–470

```
469 Возвращает group1<T10> (x.a10_)
```

<a id="sym-1640221"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 484 · function

```
detail::group1<detail::group0> boost::io::group()
```

AST · строки 484–484

```
484 Возвращает detail::group1< detail::group0 > ( detail::group0() )
```

<a id="sym-1640222"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 489 · function

```
detail::group1<detail::group2<T1,Var const &>> boost::io::group(T1 a1,Var const & var)
```

AST · строки 489–495

```
491 Возвращает detail::group1< detail::group2<T1, Var const&> > ( detail::group2<T1, Var const&> (a1, var) )
```

<a id="sym-1640223"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 500 · function

```
detail::group1<detail::group3<T1,T2,Var const &>> boost::io::group(T1 a1,T2 a2,Var const & var)
```

AST · строки 500–506

```
502 Возвращает detail::group1< detail::group3<T1,T2, Var const&> > ( detail::group3<T1,T2, Var const&> (a1,a2, var) )
```

<a id="sym-1640224"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 511 · function

```
detail::group1<detail::group4<T1,T2,T3,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,Var const & var)
```

AST · строки 511–517

```
513 Возвращает detail::group1< detail::group4<T1,T2,T3, Var const&> > ( detail::group4<T1,T2,T3, Var const&> (a1,a2,a3, var) )
```

<a id="sym-1640225"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 522 · function

```
detail::group1<detail::group5<T1,T2,T3,T4,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,Var const & var)
```

AST · строки 522–528

```
524 Возвращает detail::group1< detail::group5<T1,T2,T3,T4, Var const&> > ( detail::group5<T1,T2,T3,T4, Var const&> (a1,a2,a3,a4, var) )
```

<a id="sym-1640226"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 533 · function

```
detail::group1<detail::group6<T1,T2,T3,T4,T5,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,Var const & var)
```

AST · строки 533–539

```
535 Возвращает detail::group1< detail::group6<T1,T2,T3,T4,T5, Var const&> > ( detail::group6<T1,T2,T3,T4,T5, Var const&> (a1,a2,a3,a4,a5, var) )
```

<a id="sym-1640227"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 544 · function

```
detail::group1<detail::group7<T1,T2,T3,T4,T5,T6,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,Var const & var)
```

AST · строки 544–550

```
546 Возвращает detail::group1< detail::group7<T1,T2,T3,T4,T5,T6, Var const&> > ( detail::group7<T1,T2,T3,T4,T5,T6, Var const&> (a1,a2,a3,a4,a5,a6, var) )
```

<a id="sym-1640228"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 555 · function

```
detail::group1<detail::group8<T1,T2,T3,T4,T5,T6,T7,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,Var const & var)
```

AST · строки 555–561

```
557 Возвращает detail::group1< detail::group8<T1,T2,T3,T4,T5,T6,T7, Var const&> > ( detail::group8<T1,T2,T3,T4,T5,T6,T7, Var const&> (a1,a2,a3,a4,a5,a6,a7, var) )
```

<a id="sym-1640229"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 566 · function

```
detail::group1<detail::group9<T1,T2,T3,T4,T5,T6,T7,T8,Var const &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,Var const & var)
```

AST · строки 566–572

```
568 Возвращает detail::group1< detail::group9<T1,T2,T3,T4,T5,T6,T7,T8, Var const&> > ( detail::group9<T1,T2,T3,T4,T5,T6,T7,T8, Var const&> (a1,a2,a3,a4,a5,a6,a7,a8, var) )
```

<a id="sym-1640230"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 577 · function

```
boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,T9 a9,Var const & var)
```

AST · строки 577–583

```
579 Возвращает detail::group1< detail::group10<T1,T2,T3,T4,T5,T6,T7,T8,T9, Var const&> > ( detail::group10<T1,T2,T3,T4,T5,T6,T7,T8,T9, Var const&> (a1,a2,a3,a4,a5,a6,a7,a8,a9, var) )
```

<a id="sym-1640231"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 591 · function

```
detail::group1<detail::group2<T1,Var &>> boost::io::group(T1 a1,Var & var)
```

AST · строки 591–597

```
593 Возвращает detail::group1< detail::group2<T1, Var&> > ( detail::group2<T1, Var&> (a1, var) )
```

<a id="sym-1640232"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 602 · function

```
detail::group1<detail::group3<T1,T2,Var &>> boost::io::group(T1 a1,T2 a2,Var & var)
```

AST · строки 602–608

```
604 Возвращает detail::group1< detail::group3<T1,T2, Var&> > ( detail::group3<T1,T2, Var&> (a1,a2, var) )
```

<a id="sym-1640233"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 613 · function

```
detail::group1<detail::group4<T1,T2,T3,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,Var & var)
```

AST · строки 613–619

```
615 Возвращает detail::group1< detail::group4<T1,T2,T3, Var&> > ( detail::group4<T1,T2,T3, Var&> (a1,a2,a3, var) )
```

<a id="sym-1640234"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 624 · function

```
detail::group1<detail::group5<T1,T2,T3,T4,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,Var & var)
```

AST · строки 624–630

```
626 Возвращает detail::group1< detail::group5<T1,T2,T3,T4, Var&> > ( detail::group5<T1,T2,T3,T4, Var&> (a1,a2,a3,a4, var) )
```

<a id="sym-1640235"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 635 · function

```
detail::group1<detail::group6<T1,T2,T3,T4,T5,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,Var & var)
```

AST · строки 635–641

```
637 Возвращает detail::group1< detail::group6<T1,T2,T3,T4,T5, Var&> > ( detail::group6<T1,T2,T3,T4,T5, Var&> (a1,a2,a3,a4,a5, var) )
```

<a id="sym-1640236"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 646 · function

```
detail::group1<detail::group7<T1,T2,T3,T4,T5,T6,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,Var & var)
```

AST · строки 646–652

```
648 Возвращает detail::group1< detail::group7<T1,T2,T3,T4,T5,T6, Var&> > ( detail::group7<T1,T2,T3,T4,T5,T6, Var&> (a1,a2,a3,a4,a5,a6, var) )
```

<a id="sym-1640237"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 657 · function

```
detail::group1<detail::group8<T1,T2,T3,T4,T5,T6,T7,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,Var & var)
```

AST · строки 657–663

```
659 Возвращает detail::group1< detail::group8<T1,T2,T3,T4,T5,T6,T7, Var&> > ( detail::group8<T1,T2,T3,T4,T5,T6,T7, Var&> (a1,a2,a3,a4,a5,a6,a7, var) )
```

<a id="sym-1640238"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 668 · function

```
detail::group1<detail::group9<T1,T2,T3,T4,T5,T6,T7,T8,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,Var & var)
```

AST · строки 668–674

```
670 Возвращает detail::group1< detail::group9<T1,T2,T3,T4,T5,T6,T7,T8, Var&> > ( detail::group9<T1,T2,T3,T4,T5,T6,T7,T8, Var&> (a1,a2,a3,a4,a5,a6,a7,a8, var) )
```

<a id="sym-1640239"></a>

## boost::io::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/group.hpp, строка 679 · function

```
detail::group1<detail::group10<T1,T2,T3,T4,T5,T6,T7,T8,T9,Var &>> boost::io::group(T1 a1,T2 a2,T3 a3,T4 a4,T5 a5,T6 a6,T7 a7,T8 a8,T9 a9,Var & var)
```

AST · строки 679–685

```
681 Возвращает detail::group1< detail::group10<T1,T2,T3,T4,T5,T6,T7,T8,T9, Var&> > ( detail::group10<T1,T2,T3,T4,T5,T6,T7,T8,T9, Var&> (a1,a2,a3,a4,a5,a6,a7,a8,a9, var) )
```

<a id="sym-1640240"></a>

## boost::io::detail::stream_format_state::stream_format_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 39 · function

```
boost::io::detail::stream_format_state::stream_format_state(Ch fill)
```

Передаёт управление reset с аргументами fill. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает reset(fill)
```

<a id="sym-1640241"></a>

## boost::io::detail::stream_format_state::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 42 · prototype

```
void boost::io::detail::stream_format_state::reset(Ch fill)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640252)

<a id="sym-1640242"></a>

## boost::io::detail::stream_format_state::set_by_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 43 · prototype

```
void boost::io::detail::stream_format_state::set_by_stream(const basic_ios & os)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640250)

<a id="sym-1640243"></a>

## boost::io::detail::stream_format_state::apply_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 44 · prototype

```
void boost::io::detail::stream_format_state::apply_on(basic_ios & os,boost::io::detail::locale_t * loc_default=0) const
```

[Разбор связанной реализации](symbols-1641.md#sym-1640249)

<a id="sym-1640244"></a>

## boost::io::detail::stream_format_state::apply_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 47 · function

```
void boost::io::detail::stream_format_state::apply_manip(T manipulator)
```

AST · строки 47–48

```
48 Вызывает apply_manip_body<Ch, Tr, T>( *this, manipulator)
```

<a id="sym-1640245"></a>

## boost::io::detail::format_item::format_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 79 · function

```
boost::io::detail::format_item::format_item(Ch fill)
```

AST · строки 79–80

```
79 Инициализирует — :argN_(argN_no_posit), fmtstate_(fill), truncate_(max_streamsize()), pad_scheme_(0)
80 Пустое тело функции.
```

<a id="sym-1640246"></a>

## boost::io::detail::format_item::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 81 · prototype

```
void boost::io::detail::format_item::reset(Ch fill)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640253)

<a id="sym-1640247"></a>

## boost::io::detail::format_item::compute_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 82 · prototype

```
void boost::io::detail::format_item::compute_states()
```

[Разбор связанной реализации](symbols-1641.md#sym-1640254)

<a id="sym-1640248"></a>

## boost::io::detail::format_item::max_streamsize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 84 · function

```
std::streamsize boost::io::detail::format_item::max_streamsize()
```

AST · строки 84–86

```
85 Возвращает (std::numeric_limits<std::streamsize>::max)()
```

<a id="sym-1640249"></a>

## boost::io::detail::stream_format_state::apply_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 106 · function

```
void boost::io::detail::stream_format_state::apply_on(basic_ios & os,boost::io::detail::locale_t * loc_default) const
```

AST · строки 106–127

```
109 Ветка препроцессора — #if !defined(BOOST_NO_STD_LOCALE)
110   Если (loc_)
111     Вызывает os.imbue(loc_.get())
112   Иначе
112     Если (loc_default)
113       Вызывает os.imbue(*loc_default)
114   Ветка препроцессора — #else
115     Вызывает ignore_unused(loc_default)
118 Если (width_ != -1)
119   Вызывает os.width(width_)
120 Если (precision_ != -1)
121   Вызывает os.precision(precision_)
122 Если (fill_ != 0)
123   Вызывает os.fill(fill_)
124 Вызывает os.flags(flags_)
125 Вызывает os.clear(rdstate_)
126 Вызывает os.exceptions(exceptions_)
```

<a id="sym-1640250"></a>

## boost::io::detail::stream_format_state::set_by_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 130 · function

```
void boost::io::detail::stream_format_state::set_by_stream(const basic_ios & os)
```

AST · строки 130–138

```
132 Записывает в flags_ значение os.flags()
133 Записывает в width_ значение os.width()
134 Записывает в precision_ значение os.precision()
135 Записывает в fill_ значение os.fill()
136 Записывает в rdstate_ значение os.rdstate()
137 Записывает в exceptions_ значение os.exceptions()
```

<a id="sym-1640251"></a>

## boost::io::detail::apply_manip_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 142 · function

```
void boost::io::detail::apply_manip_body(stream_format_state<Ch,Tr> & self,T manipulator)
```

AST · строки 142–149

```
145 Объявляет — basic_oaltstringstream<Ch, Tr> ss;
146 Вызывает self.apply_on( ss )
147 Операция — ss << manipulator
148 Вызывает self.set_by_stream( ss )
```

<a id="sym-1640252"></a>

## boost::io::detail::stream_format_state::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 152 · function

```
void boost::io::detail::stream_format_state::reset(Ch fill)
```

AST · строки 152–160

```
154 Записывает в width_ значение 0
154 Записывает в precision_ значение 6
155 Записывает в fill_ значение fill
156 Записывает в flags_ значение std::ios_base::dec | std::ios_base::skipws
158 Записывает в exceptions_ значение std::ios_base::goodbit
159 Записывает в rdstate_ значение std::ios_base::goodbit
```

<a id="sym-1640253"></a>

## boost::io::detail::format_item::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 167 · function

```
void boost::io::detail::format_item::reset(Ch fill)
```

AST · строки 167–171

```
168 Записывает в argN_ значение argN_no_posit
168 Записывает в truncate_ значение max_streamsize()
168 Записывает в pad_scheme_ значение 0
169 Вызывает res_.resize(0)
169 Вызывает appendix_.resize(0)
170 Вызывает fmtstate_.reset(fill)
```

<a id="sym-1640254"></a>

## boost::io::detail::format_item::compute_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals.hpp, строка 175 · function

```
void boost::io::detail::format_item::compute_states()
```

AST · строки 175–197

```
178 Если (pad_scheme_ & zeropad)
180   Если (fmtstate_.flags_ & std::ios_base::left)
181     Вызывает BOOST_ASSERT(!(fmtstate_.flags_ &(std::ios_base::adjustfield ^std::ios_base::left)))
183     Записывает в pad_scheme_ значение pad_scheme_ & (~zeropad)
185   Иначе
186     Обновляет pad_scheme_ операцией &= с ~spacepad
187     Записывает в fmtstate_.fill_ значение '0'
188     Записывает в fmtstate_.flags_ значение (fmtstate_.flags_ & ~std::ios_base::adjustfield) | std::ios_base::internal
193 Если (pad_scheme_ & spacepad)
194   Если (fmtstate_.flags_ & std::ios_base::showpos)
195     Обновляет pad_scheme_ операцией &= с ~spacepad
```

<a id="sym-1640255"></a>

## boost::io::detail::modify_item_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 33 · prototype

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::modify_item_body(basic_format<Ch,Tr,Alloc> & self,int itemN,T manipulator)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640158)

<a id="sym-1640256"></a>

## boost::io::detail::bind_arg_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 38 · prototype

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::bind_arg_body(basic_format<Ch,Tr,Alloc> & self,int argN,const T & val)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640157)

<a id="sym-1640257"></a>

## boost::io::detail::apply_manip_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 43 · prototype

```
void boost::io::detail::apply_manip_body(stream_format_state<Ch,Tr> & self,T manipulator)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640251)

Комментарий исходника

```
in internals.hpp :
```

<a id="sym-1640258"></a>

## boost::io::detail::distribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 48 · prototype

```
void boost::io::detail::distribute(basic_format<Ch,Tr,Alloc> & self,T x)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640104)

Комментарий исходника

```
argument feeding (defined in feed_args.hpp ) :
```

<a id="sym-1640259"></a>

## boost::io::detail::feed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 52 · prototype

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::feed(basic_format<Ch,Tr,Alloc> & self,T x)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640106)

<a id="sym-1640260"></a>

## boost::io::detail::feed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/internals_fwd.hpp, строка 56 · prototype

```
basic_format<Ch,Tr,Alloc> & boost::io::detail::feed_impl(basic_format<Ch,Tr,Alloc> & self,T x)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640105)

<a id="sym-1640261"></a>

## boost::io::detail::const_or_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 32 · function

```
T & boost::io::detail::const_or_not(const T & x)
```

Границы Ctags · строки 32–34

```
33 Возвращает const_cast<T&> (x)
```

<a id="sym-1640262"></a>

## boost::io::detail::wrap_narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 43 · function

```
char boost::io::detail::wrap_narrow(const Facet & fac,Ch c,char deflt)
```

AST · строки 43–45

```
44 Возвращает const_or_not(fac).narrow(c, deflt)
```

<a id="sym-1640263"></a>

## boost::io::detail::wrap_isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 48 · function

```
bool boost::io::detail::wrap_isdigit(const Facet & fac,Ch c)
```

AST · строки 48–56

```
49 Ветка препроцессора — #if ! defined( BOOST_NO_LOCALE_ISDIGIT )
50   Возвращает fac.is(std::ctype<Ch>::digit, c)
51   Ветка препроцессора — # else
52     Вызывает ignore_unused(fac)
53     Объявляет — using namespace std;
54     Возвращает isdigit(c) != 0
```

<a id="sym-1640264"></a>

## boost::io::detail::wrap_scan_notdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 59 · function

```
Iter boost::io::detail::wrap_scan_notdigit(const Facet & fac,Iter beg,Iter end)
```

AST · строки 59–63

```
60 Объявляет — using namespace std;
61 Цикл — for( ; beg!=end && wrap_isdigit(fac, *beg); ++beg)
61   Операция — ;
62 Возвращает beg
```

<a id="sym-1640265"></a>

## boost::io::detail::str2int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 71 · function

```
Iter boost::io::detail::str2int(const Iter & start,const Iter & last,Res & res,const Facet & fac)
```

AST · строки 71–83

```
74 Объявляет — using namespace std;
75 Объявляет — Iter it;
76 Записывает в res значение 0
77 Цикл — for(it=start; it != last && wrap_isdigit(fac, *it); ++it )
78   Объявляет — char cur_ch = wrap_narrow(fac, *it, 0);
79   Обновляет res операцией *= с 10
80   Обновляет res операцией += с cur_ch - '0'
82 Возвращает it
```

<a id="sym-1640266"></a>

## boost::io::detail::maybe_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 88 · function

```
void boost::io::detail::maybe_throw_exception(unsigned char exceptions,std::size_t pos,std::size_t size)
```

AST · строки 88–93

```
91 Если (exceptions & io::bad_format_string_bit)
92   Вызывает boost::throw_exception(io::bad_format_string(pos, size) )
```

<a id="sym-1640267"></a>

## boost::io::detail::parse_printf_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 107 · function

```
bool boost::io::detail::parse_printf_directive(Iter & start,const Iter & last,detail::format_item<Ch,Tr,Alloc> * fpar,const Facet & fac,std::size_t offset,unsigned char exceptions)
```

AST · строки 107–416

```
112 Операция — typedef typename basic_format<Ch, Tr, Alloc>::format_item_t format_item_t;
114 Записывает в fpar->argN_ значение format_item_t::argN_no_posit
115 Объявляет — bool precision_set = false;
116 Объявляет — bool in_brackets=false;
117 Объявляет — Iter start0 = start;
118 Объявляет — std::size_t fstring_size = last-start0+offset;
119 Объявляет — char mssiz = 0;
121 Если (start>= last)
122   Вызывает maybe_throw_exception(exceptions, start-start0 + offset, fstring_size)
123   Возвращает false
126 Если (*start== const_or_not(fac).widen( '|'))
127   Записывает в in_brackets значение true
128   Если ( ++start >= last )
129     Вызывает maybe_throw_exception(exceptions, start-start0 + offset, fstring_size)
130     Возвращает false
135 Если (*start== const_or_not(fac).widen( '0'))
136   Переходит к метке — goto parse_flags;
139 Если (wrap_isdigit(fac, *start))
140   Объявляет — int n;
141   Записывает в start значение str2int(start, last, n, fac)
142   Если ( start >= last )
143     Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
144     Возвращает false
148   Если ( *start == const_or_not(fac).widen( '%') )
149     Записывает в fpar->argN_ значение n-1
150     Операция — ++start
151     Если ( in_brackets)
152       Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
153     Возвращает true
156   Если ( *start== const_or_not(fac).widen( '$') )
157     Записывает в fpar->argN_ значение n-1
158     Операция — ++start
160   Иначе
162     Записывает в fpar->fmtstate_.width_ значение n
163     Записывает в fpar->argN_ значение format_item_t::argN_no_posit
164     Переходит к метке — goto parse_precision;
168 Операция — parse_flags: // handle flags while (start != last) { // as long as char is one of + - = _ # 0 or ' ' switch ( wrap_narrow(fac, *start, 0)) { case '\'': break; // no effect yet. (painful to implement) case '-': fpar->fmtstate_.flags_ |= std::ios_base::left; break; case '=': fpar->pad_scheme_ |= format_item_t::centered; break; case '_': fpar->fmtstate_.flags_ |= std::ios_base::internal; break; case ' ': fpar->pad_scheme_ |= format_item_t::spacepad; break; case '+': fpar->fmtstate_.flags_ |= std::ios_base::showpos; break; case '0': fpar->pad_scheme_ |= format_item_t::zeropad; // need to know alignment before really setting flags, // so just add 'zeropad' flag for now, it will be processed later. break; case '#': fpar->fmtstate_.flags_ |= std::ios_base::showpoint | std::ios_base::showbase; break; default: goto parse_width; } ++start; }
203 Если ( start>=last)
204   Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
205   Возвращает true
209 Операция — parse_width: if(*start == const_or_not(fac).widen( '*') ) ++start; else if(start!=last && wrap_isdigit(fac, *start)) start = str2int(start, last, fpar->fmtstate_.width_, fac);
215 Операция — parse_precision: if( start>= last) { maybe_throw_exception(exceptions, start-start0+offset, fstring_size); return true; }
221 Если (*start== const_or_not(fac).widen( '.'))
222   Операция — ++start
223   Если (start != last && *start == const_or_not(fac).widen( '*') )
224     Операция — ++start
225   Иначе
225     Если (start != last && wrap_isdigit(fac, *start))
226       Записывает в start значение str2int(start, last, fpar->fmtstate_.precision_, fac)
227       Записывает в precision_set значение true
229     Иначе
230       Записывает в fpar->fmtstate_.precision_ значение 0
234 Цикл с условием — while (start != last)
235   Выбор ветви — switch (wrap_narrow(fac, *start, 0))
236     Ветка 'h'
237     Ветка 'l'
238     Ветка 'j'
239     Ветка 'z'
240     Ветка 'L'
243       Выходит из ближайшего цикла или switch — break;
252     Ветка 'w'
253       Выходит из ближайшего цикла или switch — break;
254     Ветка 'I'
255       Записывает в mssiz значение 'I'
256       Выходит из ближайшего цикла или switch — break;
257     Ветка '3'
258       Если (mssiz != 'I')
259         Вызывает maybe_throw_exception(exceptions, start - start0 + offset, fstring_size)
260         Возвращает true
262       Записывает в mssiz значение '3'
263       Выходит из ближайшего цикла или switch — break;
264     Ветка '2'
265       Если (mssiz != '3')
266         Вызывает maybe_throw_exception(exceptions, start - start0 + offset, fstring_size)
267         Возвращает true
269       Записывает в mssiz значение 0x00
270       Выходит из ближайшего цикла или switch — break;
271     Ветка '6'
272       Если (mssiz != 'I')
273         Вызывает maybe_throw_exception(exceptions, start - start0 + offset, fstring_size)
274         Возвращает true
276       Записывает в mssiz значение '6'
277       Выходит из ближайшего цикла или switch — break;
278     Ветка '4'
279       Если (mssiz != '6')
280         Вызывает maybe_throw_exception(exceptions, start - start0 + offset, fstring_size)
281         Возвращает true
283       Записывает в mssiz значение 0x00
284       Выходит из ближайшего цикла или switch — break;
285     Ветка default
286       Если (mssiz && mssiz == 'I')
287         Записывает в mssiz значение 0
289       Переходит к метке — goto parse_conversion_specification;
291   Операция — ++start
294 Операция — parse_conversion_specification: if (start >= last || mssiz) { maybe_throw_exception(exceptions, start - start0 + offset, fstring_size); return true; }
300 Если ( in_brackets && *start== const_or_not(fac).widen( '|') )
301   Операция — ++start
302   Возвращает true
308 Выбор ветви — switch (wrap_narrow(fac, *start, 0))
311   Ветка 'b'
312     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::boolalpha
313     Выходит из ближайшего цикла или switch — break;
316   Ветка 'u'
317   Ветка 'd'
318   Ветка 'i'
320     Выходит из ближайшего цикла или switch — break;
323   Ветка 'X'
324     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::uppercase
325     Операция — BOOST_FALLTHROUGH
326   Ветка 'x'
327   Ветка 'p'
328     Обновляет fpar->fmtstate_.flags_ операцией &= с ~std::ios_base::basefield
329     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::hex
330     Выходит из ближайшего цикла или switch — break;
333   Ветка 'o'
334     Обновляет fpar->fmtstate_.flags_ операцией &= с ~std::ios_base::basefield
335     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::oct
336     Выходит из ближайшего цикла или switch — break;
339   Ветка 'A'
340     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::uppercase
341     Операция — BOOST_FALLTHROUGH
342   Ветка 'a'
343     Обновляет fpar->fmtstate_.flags_ операцией &= с ~std::ios_base::basefield
344     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::fixed
345     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::scientific
346     Выходит из ближайшего цикла или switch — break;
347   Ветка 'E'
348     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::uppercase
349     Операция — BOOST_FALLTHROUGH
350   Ветка 'e'
351     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::scientific
352     Выходит из ближайшего цикла или switch — break;
353   Ветка 'F'
354     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::uppercase
355     Операция — BOOST_FALLTHROUGH
356   Ветка 'f'
357     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::fixed
358     Выходит из ближайшего цикла или switch — break;
359   Ветка 'G'
360     Обновляет fpar->fmtstate_.flags_ операцией |= с std::ios_base::uppercase
361     Операция — BOOST_FALLTHROUGH
362   Ветка 'g'
364     Выходит из ближайшего цикла или switch — break;
367   Ветка 'T'
368     Операция — ++start
369     Если ( start >= last)
370       Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
371       Возвращает false
372     Иначе
373       Записывает в fpar->fmtstate_.fill_ значение *start
375     Обновляет fpar->pad_scheme_ операцией |= с format_item_t::tabulation
376     Записывает в fpar->argN_ значение format_item_t::argN_tabulation
377     Выходит из ближайшего цикла или switch — break;
378   Ветка 't'
379     Записывает в fpar->fmtstate_.fill_ значение const_or_not(fac).widen( ' ')
380     Обновляет fpar->pad_scheme_ операцией |= с format_item_t::tabulation
381     Записывает в fpar->argN_ значение format_item_t::argN_tabulation
382     Выходит из ближайшего цикла или switch — break;
385   Ветка 'C'
386   Ветка 'c'
387     Записывает в fpar->truncate_ значение 1
388     Выходит из ближайшего цикла или switch — break;
391   Ветка 'S'
392   Ветка 's'
393     Если (precision_set)
394       Записывает в fpar->truncate_ значение fpar->fmtstate_.precision_
395     Записывает в fpar->fmtstate_.precision_ значение 6
396     Выходит из ближайшего цикла или switch — break;
399   Ветка 'n'
400     Записывает в fpar->argN_ значение format_item_t::argN_ignored
401     Выходит из ближайшего цикла или switch — break;
403   Ветка default
404     Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
406 Операция — ++start
408 Если ( in_brackets )
409   Если ( start != last && *start== const_or_not(fac).widen( '|') )
410     Операция — ++start
411     Возвращает true
413   Иначе
413     Вызывает maybe_throw_exception(exceptions, start-start0+offset, fstring_size)
415 Возвращает true
```

<a id="sym-1640268"></a>

## boost::io::detail::upper_bound_from_fstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 420 · function

```
int boost::io::detail::upper_bound_from_fstring(const String & buf,const typename String::value_type arg_mark,const Facet & fac,unsigned char exceptions)
```

AST · строки 420–451

```
427 Объявляет — using namespace boost::io;
428 Объявляет — typename String::size_type i1=0;
429 Объявляет — int num_items=0;
430 Цикл с условием — while( (i1=buf.find(arg_mark,i1)) != String::npos )
431   Если ( i1+1 >= buf.size() )
432     Если (exceptions & bad_format_string_bit)
433       Вызывает boost::throw_exception(bad_format_string(i1, buf.size() ))
434     Иначе
435       Операция — ++num_items
436       Выходит из ближайшего цикла или switch — break;
439   Если (buf[i1+1] == buf[i1] )
440     Обновляет i1 операцией += с 2
440     Переходит к следующей итерации — continue;
443   Операция — ++i1
445   Записывает в i1 значение detail::wrap_scan_notdigit(fac, buf.begin()+i1, buf.end()) - buf.begin()
446   Если ( i1 < buf.size() && buf[i1] == arg_mark )
447     Операция — ++i1
448   Операция — ++num_items
450 Возвращает num_items
```

<a id="sym-1640269"></a>

## boost::io::detail::append_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 453 · function

```
void boost::io::detail::append_string(String & dst,const String & src,const typename String::size_type beg,const typename String::size_type end)
```

AST · строки 453–457

```
456 Вызывает dst.append(src.begin()+beg, src.begin()+end)
```

<a id="sym-1640270"></a>

## boost::basic_format::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/format/parsing.hpp, строка 469 · function

```
basic_format<Ch,Tr,Alloc> & boost::basic_format::parse(const string_type & buf)
```

AST · строки 469–559

```
471 Объявляет — using namespace std;
472 Ветка препроцессора — #if !defined(BOOST_NO_STD_LOCALE)
473   Объявляет — const std::ctype<Ch> & fac = BOOST_USE_FACET( std::ctype<Ch>, getloc());
474   Ветка препроцессора — #else
475     Объявляет — io::basic_oaltstringstream<Ch, Tr, Alloc> fac;
479 Объявляет — const Ch arg_mark = io::detail::const_or_not(fac).widen( '%');
480 Объявляет — bool ordered_args=true;
481 Объявляет — int max_argN=-1;
484 Объявляет — int num_items = io::detail::upper_bound_from_fstring(buf, arg_mark, fac, exceptions());
485 Вызывает make_or_reuse_data(num_items)
488 Записывает в num_items значение 0
489 Объявляет — typename string_type::size_type i0=0, i1=0;
490 Объявляет — typename string_type::const_iterator it;
491 Объявляет — bool special_things=false;
492 Объявляет — int cur_item=0;
493 Цикл с условием — while( (i1=buf.find(arg_mark,i1)) != string_type::npos )
494   Объявляет — string_type & piece = (cur_item==0) ? prefix_ : items_[cur_item-1].appendix_;
495   Если ( buf[i1+1] == buf[i1] )
496     Вызывает io::detail::append_string(piece, buf, i0, i1+1)
497     Обновляет i1 операцией += с 2
497     Записывает в i0 значение i1
498     Переходит к следующей итерации — continue;
500   Вызывает BOOST_ASSERT( static_cast<unsigned int>(cur_item) < items_.size() || cur_item==0)
502   Если (i1!=i0)
503     Вызывает io::detail::append_string(piece, buf, i0, i1)
504     Записывает в i0 значение i1
506   Операция — ++i1
507   Записывает в it значение buf.begin()+i1
508   Объявляет — bool parse_ok = io::detail::parse_printf_directive( it, buf.end(), &items_[cur_item], fac, i1, exceptions());
510   Записывает в i1 значение it - buf.begin()
511   Если ( ! parse_ok )
512     Переходит к следующей итерации — continue;
513   Записывает в i0 значение i1
514   Вызывает items_[cur_item].compute_states()
516   Объявляет — int argN=items_[cur_item].argN_;
517   Если (argN == format_item_t::argN_ignored)
518     Переходит к следующей итерации — continue;
519   Если (argN ==format_item_t::argN_no_posit)
520     Записывает в ordered_args значение false
521   Иначе
521     Если (argN == format_item_t::argN_tabulation)
521       Записывает в special_things значение true
522     Иначе
522       Если (argN > max_argN)
522         Записывает в max_argN значение argN
523   Операция — ++num_items
524   Операция — ++cur_item
526 Вызывает BOOST_ASSERT(cur_item == num_items)
530 Объявляет — string_type & piece = (cur_item==0) ? prefix_ : items_[cur_item-1].appendix_;
531 Вызывает io::detail::append_string(piece, buf, i0, buf.size())
534 Если ( !ordered_args)
535   Если (max_argN >= 0 )
536     Если (exceptions() & io::bad_format_string_bit)
537       Вызывает boost::throw_exception( io::bad_format_string(static_cast<std::size_t>(max_argN), 0))
542   Объявляет — int non_ordered_items = 0;
543   Цикл — for(int i=0; i< num_items; ++i)
544     Если (items_[i].argN_ == format_item_t::argN_no_posit)
545       Записывает в items_[i].argN_ значение non_ordered_items
546       Операция — ++non_ordered_items
548   Записывает в max_argN значение non_ordered_items-1
552 Вызывает items_.resize(num_items, format_item_t(io::detail::const_or_not(fac).widen( ' ')) )
554 Если (special_things)
554   Обновляет style_ операцией |= с special_needs
555 Записывает в num_args_ значение max_argN + 1
556 Если (ordered_args)
556   Обновляет style_ операцией |= с ordered
557 Иначе
557   Обновляет style_ операцией &= с ~ordered
558 Возвращает *this
```

<a id="sym-1640271"></a>

## boost::detail::function::reference_manager::manage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 144 · function

```
void boost::detail::function::reference_manager::manage(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op)
```

AST · строки 144–182

```
147 Выбор ветви — switch (op)
148   Ветка clone_functor_tag
149     Записывает в out_buffer.members.obj_ref значение in_buffer.members.obj_ref
150     Завершает вызов без значения
152   Ветка move_functor_tag
153     Записывает в out_buffer.members.obj_ref значение in_buffer.members.obj_ref
154     Записывает в in_buffer.members.obj_ref.obj_ptr значение 0
155     Завершает вызов без значения
157   Ветка destroy_functor_tag
158     Записывает в out_buffer.members.obj_ref.obj_ptr значение 0
159     Завершает вызов без значения
161   Ветка check_functor_type_tag
165     Если (*out_buffer.members.type.type == BOOST_CORE_TYPEID(F) && (!in_buffer.members.obj_ref.is_const_qualified || out_buffer.members.type.const_qualified) && (!in_buffer.members.obj_ref.is_volatile_qualified || out_buffer.members.type.volatile_qualified))
170       Записывает в out_buffer.members.obj_ptr значение in_buffer.members.obj_ref.obj_ptr
171     Иначе
172       Записывает в out_buffer.members.obj_ptr значение 0
174     Завершает вызов без значения
176   Ветка get_functor_type_tag
177     Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(F)
178     Записывает в out_buffer.members.type.const_qualified значение in_buffer.members.obj_ref.is_const_qualified
179     Записывает в out_buffer.members.type.volatile_qualified значение in_buffer.members.obj_ref.is_volatile_qualified
180     Завершает вызов без значения
```

<a id="sym-1640272"></a>

## boost::detail::function::function_allows_small_object_optimization::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 192 · prototype

```
boost::detail::function::function_allows_small_object_optimization::BOOST_STATIC_CONSTANT(bool,value=((sizeof (F)<=sizeof (function_buffer)&& (std::alignment_of<function_buffer>::value%std::alignment_of<F>::value==0))))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640273"></a>

## boost::detail::function::functor_wrapper::functor_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 202 · function

```
boost::detail::function::functor_wrapper::functor_wrapper(F f,A a)
```

AST · строки 202–206

```
202 Инициализирует — : F(f), A(a)
205 Пустое тело функции.
```

<a id="sym-1640274"></a>

## boost::detail::function::functor_wrapper::functor_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 208 · function

```
boost::detail::function::functor_wrapper::functor_wrapper(const functor_wrapper & f)
```

AST · строки 208–212

```
208 Инициализирует — : F(static_cast<const F&>(f)), A(static_cast<const A&>(f))
211 Пустое тело функции.
```

<a id="sym-1640275"></a>

## boost::detail::function::functor_manager_common::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 226 · function

```
void boost::detail::function::functor_manager_common::manage_ptr(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op)
```

AST · строки 226–246

```
229 Если (op == clone_functor_tag)
230   Записывает в out_buffer.members.func_ptr значение in_buffer.members.func_ptr
231 Иначе
231   Если (op == move_functor_tag)
232     Записывает в out_buffer.members.func_ptr значение in_buffer.members.func_ptr
233     Записывает в in_buffer.members.func_ptr значение 0
234   Иначе
234     Если (op == destroy_functor_tag)
235       Записывает в out_buffer.members.func_ptr значение 0
236     Иначе
236       Если (op == check_functor_type_tag)
237         Если (*out_buffer.members.type.type == BOOST_CORE_TYPEID(Functor))
238           Записывает в out_buffer.members.obj_ptr значение &in_buffer.members.func_ptr
239         Иначе
240           Записывает в out_buffer.members.obj_ptr значение 0
241       Иначе
242         Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(Functor)
243         Записывает в out_buffer.members.type.const_qualified значение false
244         Записывает в out_buffer.members.type.volatile_qualified значение false
```

<a id="sym-1640276"></a>

## boost::detail::function::functor_manager_common::manage_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 250 · function

```
void boost::detail::function::functor_manager_common::manage_small(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op)
```

AST · строки 250–277

```
253 Если (op == clone_functor_tag)
254   Объявляет — const functor_type* in_functor = reinterpret_cast<const functor_type*>(in_buffer.data);
256   Операция — new (reinterpret_cast<void*>(out_buffer.data)) functor_type(*in_functor)
258 Иначе
258   Если (op == move_functor_tag)
259     Объявляет — functor_type* f = reinterpret_cast<functor_type*>(in_buffer.data);
260     Операция — new (reinterpret_cast<void*>(out_buffer.data)) functor_type(std::move(*f))
261     Вызывает f->~Functor()
262   Иначе
262     Если (op == destroy_functor_tag)
264       Объявляет — functor_type* f = reinterpret_cast<functor_type*>(out_buffer.data);
265       Операция — (void)f
266       Вызывает f->~Functor()
267     Иначе
267       Если (op == check_functor_type_tag)
268         Если (*out_buffer.members.type.type == BOOST_CORE_TYPEID(Functor))
269           Записывает в out_buffer.members.obj_ptr значение in_buffer.data
270         Иначе
271           Записывает в out_buffer.members.obj_ptr значение 0
272       Иначе
273         Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(Functor)
274         Записывает в out_buffer.members.type.const_qualified значение false
275         Записывает в out_buffer.members.type.volatile_qualified значение false
```

<a id="sym-1640277"></a>

## boost::detail::function::functor_manager::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 288 · function

```
void boost::detail::function::functor_manager::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,function_ptr_tag)
```

AST · строки 288–292

```
291 Вызывает functor_manager_common<Functor>::manage_ptr(in_buffer,out_buffer,op)
```

<a id="sym-1640278"></a>

## boost::detail::function::functor_manager::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 296 · function

```
void boost::detail::function::functor_manager::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,std::true_type)
```

AST · строки 296–300

```
299 Вызывает functor_manager_common<Functor>::manage_small(in_buffer,out_buffer,op)
```

<a id="sym-1640279"></a>

## boost::detail::function::functor_manager::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 304 · function

```
void boost::detail::function::functor_manager::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,std::false_type)
```

AST · строки 304–336

```
307 Если (op == clone_functor_tag)
313   Объявляет — const functor_type* f = static_cast<const functor_type*>(in_buffer.members.obj_ptr);
315   Объявляет — functor_type* new_f = new functor_type(*f);
316   Записывает в out_buffer.members.obj_ptr значение new_f
317 Иначе
317   Если (op == move_functor_tag)
318     Записывает в out_buffer.members.obj_ptr значение in_buffer.members.obj_ptr
319     Записывает в in_buffer.members.obj_ptr значение 0
320   Иначе
320     Если (op == destroy_functor_tag)
322       Объявляет — functor_type* f = static_cast<functor_type*>(out_buffer.members.obj_ptr);
324       Операция — delete f
325       Записывает в out_buffer.members.obj_ptr значение 0
326     Иначе
326       Если (op == check_functor_type_tag)
327         Если (*out_buffer.members.type.type == BOOST_CORE_TYPEID(Functor))
328           Записывает в out_buffer.members.obj_ptr значение in_buffer.members.obj_ptr
329         Иначе
330           Записывает в out_buffer.members.obj_ptr значение 0
331       Иначе
332         Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(Functor)
333         Записывает в out_buffer.members.type.const_qualified значение false
334         Записывает в out_buffer.members.type.volatile_qualified значение false
```

<a id="sym-1640280"></a>

## boost::detail::function::functor_manager::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 342 · function

```
void boost::detail::function::functor_manager::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,function_obj_tag)
```

AST · строки 342–347

```
345 Вызывает manager(in_buffer, out_buffer, op, std::integral_constant<bool, (function_allows_small_object_optimization<functor_type>::value)>())
```

<a id="sym-1640281"></a>

## boost::detail::function::functor_manager::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 351 · function

```
void boost::detail::function::functor_manager::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,member_ptr_tag)
```

AST · строки 351–355

```
354 Вызывает manager(in_buffer, out_buffer, op, std::true_type())
```

<a id="sym-1640282"></a>

## boost::detail::function::functor_manager::manage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 361 · function

```
void boost::detail::function::functor_manager::manage(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op)
```

AST · строки 361–372

```
364 Операция — typedef typename get_function_tag<functor_type>::type tag_type;
365 Если (op == get_functor_type_tag)
366   Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(functor_type)
367   Записывает в out_buffer.members.type.const_qualified значение false
368   Записывает в out_buffer.members.type.volatile_qualified значение false
369 Иначе
370   Вызывает manager(in_buffer, out_buffer, op, tag_type())
```

<a id="sym-1640283"></a>

## boost::detail::function::functor_manager_a::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 383 · function

```
void boost::detail::function::functor_manager_a::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,function_ptr_tag)
```

AST · строки 383–387

```
386 Вызывает functor_manager_common<Functor>::manage_ptr(in_buffer,out_buffer,op)
```

<a id="sym-1640284"></a>

## boost::detail::function::functor_manager_a::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 391 · function

```
void boost::detail::function::functor_manager_a::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,std::true_type)
```

AST · строки 391–395

```
394 Вызывает functor_manager_common<Functor>::manage_small(in_buffer,out_buffer,op)
```

<a id="sym-1640285"></a>

## boost::detail::function::functor_manager_a::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 399 · function

```
void boost::detail::function::functor_manager_a::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,std::false_type)
```

AST · строки 399–441

```
402 Операция — typedef functor_wrapper<Functor,Allocator> functor_wrapper_type;
404 Операция — using wrapper_allocator_type = typename std::allocator_traits<Allocator>::template rebind_alloc<functor_wrapper_type>;
405 Операция — using wrapper_allocator_pointer_type = typename std::allocator_traits<wrapper_allocator_type>::pointer;
407 Если (op == clone_functor_tag)
411   Объявляет — const functor_wrapper_type* f = static_cast<const functor_wrapper_type*>(in_buffer.members.obj_ptr);
413   Объявляет — wrapper_allocator_type wrapper_allocator(static_cast<Allocator const &>(*f));
414   Объявляет — wrapper_allocator_pointer_type copy = wrapper_allocator.allocate(1);
415   Вызывает std::allocator_traits<wrapper_allocator_type>::construct(wrapper_allocator, copy, *f)
418   Объявляет — functor_wrapper_type* new_f = static_cast<functor_wrapper_type*>(copy);
419   Записывает в out_buffer.members.obj_ptr значение new_f
420 Иначе
420   Если (op == move_functor_tag)
421     Записывает в out_buffer.members.obj_ptr значение in_buffer.members.obj_ptr
422     Записывает в in_buffer.members.obj_ptr значение 0
423   Иначе
423     Если (op == destroy_functor_tag)
425       Объявляет — functor_wrapper_type* victim = static_cast<functor_wrapper_type*>(in_buffer.members.obj_ptr);
427       Объявляет — wrapper_allocator_type wrapper_allocator(static_cast<Allocator const &>(*victim));
428       Вызывает std::allocator_traits<wrapper_allocator_type>::destroy(wrapper_allocator, victim)
429       Вызывает wrapper_allocator.deallocate(victim,1)
430       Записывает в out_buffer.members.obj_ptr значение 0
431     Иначе
431       Если (op == check_functor_type_tag)
432         Если (*out_buffer.members.type.type == BOOST_CORE_TYPEID(Functor))
433           Записывает в out_buffer.members.obj_ptr значение in_buffer.members.obj_ptr
434         Иначе
435           Записывает в out_buffer.members.obj_ptr значение 0
436       Иначе
437         Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(Functor)
438         Записывает в out_buffer.members.type.const_qualified значение false
439         Записывает в out_buffer.members.type.volatile_qualified значение false
```

<a id="sym-1640286"></a>

## boost::detail::function::functor_manager_a::manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 447 · function

```
void boost::detail::function::functor_manager_a::manager(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op,function_obj_tag)
```

AST · строки 447–452

```
450 Вызывает manager(in_buffer, out_buffer, op, std::integral_constant<bool, (function_allows_small_object_optimization<functor_type>::value)>())
```

<a id="sym-1640287"></a>

## boost::detail::function::functor_manager_a::manage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 458 · function

```
void boost::detail::function::functor_manager_a::manage(const function_buffer & in_buffer,function_buffer & out_buffer,functor_manager_operation_type op)
```

AST · строки 458–469

```
461 Операция — typedef typename get_function_tag<functor_type>::type tag_type;
462 Если (op == get_functor_type_tag)
463   Записывает в out_buffer.members.type.type значение &BOOST_CORE_TYPEID(functor_type)
464   Записывает в out_buffer.members.type.const_qualified значение false
465   Записывает в out_buffer.members.type.volatile_qualified значение false
466 Иначе
467   Вызывает manager(in_buffer, out_buffer, op, tag_type())
```

<a id="sym-1640288"></a>

## boost::function_base::function_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 497 · function

```
boost::function_base::function_base()
```

AST · строки 497–497

```
497 Инициализирует — : vtable(0)
497 Пустое тело функции.
```

<a id="sym-1640289"></a>

## boost::function_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 500 · function

```
bool boost::function_base::empty() const
```

Возвращает результат применения оператора ! к vtable.

AST · строки 500–500

```
500 Возвращает !vtable
```

<a id="sym-1640290"></a>

## boost::function_base::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 504 · function

```
const boost::core::typeinfo & boost::function_base::target_type() const
```

Границы Ctags с фрагментами · строки 504–511

```
506 Если (!vtable)
506   Возвращает BOOST_CORE_TYPEID(void)
508 Объявляет — detail::function::function_buffer type;
509 Вызывает get_vtable()->manager(functor, type, detail::function::get_functor_type_tag)
510 Возвращает *type.members.type.type
```

<a id="sym-1640291"></a>

## boost::function_base::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 514 · function

```
Functor * boost::function_base::target()
```

AST · строки 514–525

```
516 Если (!vtable)
516   Возвращает 0
518 Объявляет — detail::function::function_buffer type_result;
519 Записывает в type_result.members.type.type значение &BOOST_CORE_TYPEID(Functor)
520 Записывает в type_result.members.type.const_qualified значение std::is_const<Functor>::value
521 Записывает в type_result.members.type.volatile_qualified значение std::is_volatile<Functor>::value
522 Вызывает get_vtable()->manager(functor, type_result, detail::function::check_functor_type_tag)
524 Возвращает static_cast<Functor*>(type_result.members.obj_ptr)
```

<a id="sym-1640292"></a>

## boost::function_base::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 528 · function

```
const Functor * boost::function_base::target() const
```

AST · строки 528–541

```
530 Если (!vtable)
530   Возвращает 0
532 Объявляет — detail::function::function_buffer type_result;
533 Записывает в type_result.members.type.type значение &BOOST_CORE_TYPEID(Functor)
534 Записывает в type_result.members.type.const_qualified значение true
535 Записывает в type_result.members.type.volatile_qualified значение std::is_volatile<Functor>::value
536 Вызывает get_vtable()->manager(functor, type_result, detail::function::check_functor_type_tag)
540 Возвращает static_cast<const Functor*>(type_result.members.obj_ptr)
```

<a id="sym-1640293"></a>

## boost::function_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 545 · function

```
std::enable_if<!std::is_function<F>::value,bool>::type boost::function_base::contains(const F & f) const
```

AST · строки 545–553

```
547 Если (const F* fp = this->template target<F>())
549   Возвращает function_equal(*fp, f)
550 Иначе
551   Возвращает false
```

<a id="sym-1640294"></a>

## boost::function_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 557 · function

```
std::enable_if<std::is_function<Fn>::value,bool>::type boost::function_base::contains(Fn & f) const
```

AST · строки 557–566

```
559 Операция — typedef Fn* F;
560 Если (const F* fp = this->template target<F>())
562   Возвращает function_equal(*fp, &f)
563 Иначе
564   Возвращает false
```

<a id="sym-1640295"></a>

## boost::function_base::get_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 569 · function

```
detail::function::vtable_base * boost::function_base::get_vtable() const
```

AST · строки 569–572

```
570 Возвращает reinterpret_cast<detail::function::vtable_base*>( reinterpret_cast<std::size_t>(vtable) & ~static_cast<std::size_t>(0x01))
```

<a id="sym-1640296"></a>

## boost::function_base::has_trivial_copy_and_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 574 · function

```
bool boost::function_base::has_trivial_copy_and_destroy() const
```

AST · строки 574–576

```
575 Возвращает reinterpret_cast<std::size_t>(vtable) & 0x01
```

<a id="sym-1640297"></a>

## boost::bad_function_call::bad_function_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 593 · function

```
boost::bad_function_call::bad_function_call()
```

AST · строки 593–593

```
593 Инициализирует — : std::runtime_error("call to empty boost::function")
593 Пустое тело функции.
```

<a id="sym-1640298"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 599 · function

```
bool boost::operator ==(const function_base & f,detail::function::useless_clear_type *)
```

Возвращает результат f.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–603

```
602 Возвращает f.empty()
```

<a id="sym-1640299"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 605 · function

```
bool boost::operator !=(const function_base & f,detail::function::useless_clear_type *)
```

AST · строки 605–609

```
608 Возвращает !f.empty()
```

<a id="sym-1640300"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 611 · function

```
bool boost::operator ==(detail::function::useless_clear_type *,const function_base & f)
```

Возвращает результат f.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–615

```
614 Возвращает f.empty()
```

<a id="sym-1640301"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 617 · function

```
bool boost::operator !=(detail::function::useless_clear_type *,const function_base & f)
```

AST · строки 617–621

```
620 Возвращает !f.empty()
```

<a id="sym-1640302"></a>

## boost::detail::function::has_empty_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 700 · function

```
bool boost::detail::function::has_empty_target(const function_base * f)
```

Возвращает результат f->empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает f->empty()
```

<a id="sym-1640303"></a>

## boost::detail::function::has_empty_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 706 · function

```
bool boost::detail::function::has_empty_target(const void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 706–709

```
708 Возвращает false
```

<a id="sym-1640304"></a>

## boost::detail::function::has_empty_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_base.hpp, строка 711 · function

```
bool boost::detail::function::has_empty_target(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 711–714

```
713 Возвращает false
```

<a id="sym-1640305"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_fwd.hpp, строка 20 · function

```
void boost::swap(function<Signature> & f1,function<Signature> & f2)
```

Передаёт управление f1.swap с аргументами f2. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает f1.swap(f2)
```

<a id="sym-1640306"></a>

## boost::detail::function::function_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 38 · function

```
R boost::detail::function::function_invoker::invoke(function_buffer & function_ptr,T...a)
```

AST · строки 38–43

```
41 Объявляет — FunctionPtr f = reinterpret_cast<FunctionPtr>(function_ptr.members.func_ptr);
42 Возвращает f(static_cast<T&&>(a)...)
```

<a id="sym-1640307"></a>

## boost::detail::function::void_function_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 54 · function

```
void boost::detail::function::void_function_invoker::invoke(function_buffer & function_ptr,T...a)
```

AST · строки 54–60

```
58 Объявляет — FunctionPtr f = reinterpret_cast<FunctionPtr>(function_ptr.members.func_ptr);
59 Вызывает f(static_cast<T&&>(a)...)
```

<a id="sym-1640308"></a>

## boost::detail::function::function_obj_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 70 · function

```
R boost::detail::function::function_obj_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 70–80

```
74 Объявляет — FunctionObj* f;
75 Если (function_allows_small_object_optimization<FunctionObj>::value)
76   Записывает в f значение reinterpret_cast<FunctionObj*>(function_obj_ptr.data)
77 Иначе
78   Записывает в f значение reinterpret_cast<FunctionObj*>(function_obj_ptr.members.obj_ptr)
79 Возвращает (*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640309"></a>

## boost::detail::function::void_function_obj_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 91 · function

```
void boost::detail::function::void_function_obj_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 91–101

```
95 Объявляет — FunctionObj* f;
96 Если (function_allows_small_object_optimization<FunctionObj>::value)
97   Записывает в f значение reinterpret_cast<FunctionObj*>(function_obj_ptr.data)
98 Иначе
99   Записывает в f значение reinterpret_cast<FunctionObj*>(function_obj_ptr.members.obj_ptr)
100 Вызывает (*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640310"></a>

## boost::detail::function::function_ref_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 111 · function

```
R boost::detail::function::function_ref_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 111–118

```
115 Объявляет — FunctionObj* f = reinterpret_cast<FunctionObj*>(function_obj_ptr.members.obj_ptr);
117 Возвращает (*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640311"></a>

## boost::detail::function::void_function_ref_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 129 · function

```
void boost::detail::function::void_function_ref_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 129–136

```
133 Объявляет — FunctionObj* f = reinterpret_cast<FunctionObj*>(function_obj_ptr.members.obj_ptr);
135 Вызывает (*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640312"></a>

## boost::detail::function::member_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 147 · function

```
R boost::detail::function::member_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 147–154

```
151 Объявляет — MemberPtr* f = reinterpret_cast<MemberPtr*>(function_obj_ptr.data);
153 Возвращает boost::mem_fn(*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640313"></a>

## boost::detail::function::void_member_invoker::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 165 · function

```
void boost::detail::function::void_member_invoker::invoke(function_buffer & function_obj_ptr,T...a)
```

AST · строки 165–172

```
169 Объявляет — MemberPtr* f = reinterpret_cast<MemberPtr*>(function_obj_ptr.data);
171 Вызывает boost::mem_fn(*f)(static_cast<T&&>(a)...)
```

<a id="sym-1640314"></a>

## boost::detail::function::basic_vtable::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 422 · function

```
bool boost::detail::function::basic_vtable::assign_to(F f,function_buffer & functor) const
```

AST · строки 422–426

```
424 Операция — typedef typename get_function_tag<F>::type tag;
425 Возвращает assign_to(std::move(f), functor, tag())
```

<a id="sym-1640315"></a>

## boost::detail::function::basic_vtable::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 428 · function

```
bool boost::detail::function::basic_vtable::assign_to_a(F f,function_buffer & functor,Allocator a) const
```

AST · строки 428–432

```
430 Операция — typedef typename get_function_tag<F>::type tag;
431 Возвращает assign_to_a(std::move(f), functor, a, tag())
```

<a id="sym-1640316"></a>

## boost::detail::function::basic_vtable::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 434 · function

```
void boost::detail::function::basic_vtable::clear(function_buffer & functor) const
```

AST · строки 434–446

```
436 Ветка препроцессора — #if defined(BOOST_GCC) && (__GNUC__ >= 11)
437   Операция — # pragma GCC diagnostic push
439   Операция — # pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
441 Если (base.manager)
442   Вызывает base.manager(functor, functor, destroy_functor_tag)
443 Ветка препроцессора — #if defined(BOOST_GCC) && (__GNUC__ >= 11)
444   Операция — # pragma GCC diagnostic pop
```

<a id="sym-1640317"></a>

## boost::detail::function::basic_vtable::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 452 · function

```
bool boost::detail::function::basic_vtable::assign_to(FunctionPtr f,function_buffer & functor,function_ptr_tag) const
```

AST · строки 452–461

```
454 Вызывает this->clear(functor)
455 Если (f)
456   Записывает в functor.members.func_ptr значение reinterpret_cast<void (*)()>(f)
457   Возвращает true
458 Иначе
459   Возвращает false
```

<a id="sym-1640318"></a>

## boost::detail::function::basic_vtable::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 464 · function

```
bool boost::detail::function::basic_vtable::assign_to_a(FunctionPtr f,function_buffer & functor,Allocator,function_ptr_tag) const
```

AST · строки 464–467

```
466 Возвращает assign_to(std::move(f),functor,function_ptr_tag())
```

<a id="sym-1640319"></a>

## boost::detail::function::basic_vtable::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 471 · function

```
bool boost::detail::function::basic_vtable::assign_to(MemberPtr f,function_buffer & functor,member_ptr_tag) const
```

AST · строки 471–482

```
476 Если (f)
477   Вызывает this->assign_to(boost::mem_fn(f), functor)
478   Возвращает true
479 Иначе
480   Возвращает false
```

<a id="sym-1640320"></a>

## boost::detail::function::basic_vtable::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 484 · function

```
bool boost::detail::function::basic_vtable::assign_to_a(MemberPtr f,function_buffer & functor,Allocator a,member_ptr_tag) const
```

AST · строки 484–495

```
489 Если (f)
490   Вызывает this->assign_to_a(boost::mem_fn(f), functor, a)
491   Возвращает true
492 Иначе
493   Возвращает false
```

<a id="sym-1640321"></a>

## boost::detail::function::basic_vtable::assign_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 501 · function

```
void boost::detail::function::basic_vtable::assign_functor(FunctionObj f,function_buffer & functor,std::true_type) const
```

AST · строки 501–504

```
503 Операция — new (reinterpret_cast<void*>(functor.data)) FunctionObj(std::move(f))
```

<a id="sym-1640322"></a>

## boost::detail::function::basic_vtable::assign_functor_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 507 · function

```
void boost::detail::function::basic_vtable::assign_functor_a(FunctionObj f,function_buffer & functor,Allocator,std::true_type) const
```

AST · строки 507–510

```
509 Вызывает assign_functor(std::move(f),functor,std::true_type())
```

<a id="sym-1640323"></a>

## boost::detail::function::basic_vtable::assign_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 515 · function

```
void boost::detail::function::basic_vtable::assign_functor(FunctionObj f,function_buffer & functor,std::false_type) const
```

AST · строки 515–518

```
517 Записывает в functor.members.obj_ptr значение new FunctionObj(std::move(f))
```

<a id="sym-1640324"></a>

## boost::detail::function::basic_vtable::assign_functor_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 521 · function

```
void boost::detail::function::basic_vtable::assign_functor_a(FunctionObj f,function_buffer & functor,Allocator a,std::false_type) const
```

AST · строки 521–534

```
523 Операция — typedef functor_wrapper<FunctionObj,Allocator> functor_wrapper_type;
525 Операция — using wrapper_allocator_type = typename std::allocator_traits<Allocator>::template rebind_alloc<functor_wrapper_type>;
526 Операция — using wrapper_allocator_pointer_type = typename std::allocator_traits<wrapper_allocator_type>::pointer;
528 Объявляет — wrapper_allocator_type wrapper_allocator(a);
529 Объявляет — wrapper_allocator_pointer_type copy = wrapper_allocator.allocate(1);
530 Вызывает std::allocator_traits<wrapper_allocator_type>::construct(wrapper_allocator, copy, functor_wrapper_type(f,a))
532 Объявляет — functor_wrapper_type* new_f = static_cast<functor_wrapper_type*>(copy);
533 Записывает в functor.members.obj_ptr значение new_f
```

<a id="sym-1640325"></a>

## boost::detail::function::basic_vtable::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 538 · function

```
bool boost::detail::function::basic_vtable::assign_to(FunctionObj f,function_buffer & functor,function_obj_tag) const
```

AST · строки 538–547

```
540 Если (!boost::detail::function::has_empty_target(boost::addressof(f)))
541   Вызывает assign_functor(std::move(f), functor, std::integral_constant<bool, (function_allows_small_object_optimization<FunctionObj>::value)>())
543   Возвращает true
544 Иначе
545   Возвращает false
```

<a id="sym-1640326"></a>

## boost::detail::function::basic_vtable::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 550 · function

```
bool boost::detail::function::basic_vtable::assign_to_a(FunctionObj f,function_buffer & functor,Allocator a,function_obj_tag) const
```

AST · строки 550–559

```
552 Если (!boost::detail::function::has_empty_target(boost::addressof(f)))
553   Вызывает assign_functor_a(std::move(f), functor, a, std::integral_constant<bool, (function_allows_small_object_optimization<FunctionObj>::value)>())
555   Возвращает true
556 Иначе
557   Возвращает false
```

<a id="sym-1640327"></a>

## boost::detail::function::basic_vtable::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 564 · function

```
bool boost::detail::function::basic_vtable::assign_to(const reference_wrapper<FunctionObj> & f,function_buffer & functor,function_obj_ref_tag) const
```

AST · строки 564–571

```
567 Записывает в functor.members.obj_ref.obj_ptr значение (void *)(f.get_pointer())
568 Записывает в functor.members.obj_ref.is_const_qualified значение std::is_const<FunctionObj>::value
569 Записывает в functor.members.obj_ref.is_volatile_qualified значение std::is_volatile<FunctionObj>::value
570 Возвращает true
```

<a id="sym-1640328"></a>

## boost::detail::function::basic_vtable::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 574 · function

```
bool boost::detail::function::basic_vtable::assign_to_a(const reference_wrapper<FunctionObj> & f,function_buffer & functor,Allocator,function_obj_ref_tag) const
```

AST · строки 574–578

```
577 Возвращает assign_to(f,functor,function_obj_ref_tag())
```

<a id="sym-1640329"></a>

## boost::function_n::get_vtable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 726 · function

```
vtable_type * boost::function_n::get_vtable() const
```

AST · строки 726–729

```
727 Возвращает reinterpret_cast<vtable_type*>( reinterpret_cast<std::size_t>(vtable) & ~static_cast<std::size_t>(0x01))
```

<a id="sym-1640330"></a>

## boost::function_n::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 741 · prototype

```
boost::function_n::BOOST_STATIC_CONSTANT(int,arity=sizeof...(T))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640331"></a>

## boost::function_n::function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 745 · function

```
boost::function_n::function_n()
```

AST · строки 745–758

```
754 Инициализирует — : function_base()
757 Вызывает this->assign_to(std::move(f))
```

<a id="sym-1640332"></a>

## boost::function_n::function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 760 · function

```
boost::function_n::function_n(Functor f,Allocator a,typename std::enable_if<!std::is_integral<Functor>::value,int>::type=0)
```

AST · строки 760–768

```
764 Инициализирует — : function_base()
767 Вызывает this->assign_to_a(std::move(f),a)
```

<a id="sym-1640333"></a>

## boost::function_n::function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 770 · function

```
boost::function_n::function_n(clear_type *)
```

AST · строки 770–770

```
770 Инициализирует — : function_base()
770 Пустое тело функции.
```

<a id="sym-1640334"></a>

## boost::function_n::function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 772 · function

```
boost::function_n::function_n(const function_n & f)
```

AST · строки 772–775

```
772 Инициализирует — : function_base()
774 Вызывает this->assign_to_own(f)
```

<a id="sym-1640335"></a>

## boost::function_n::function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 777 · function

```
boost::function_n::function_n(function_n && f)
```

AST · строки 777–780

```
777 Инициализирует — : function_base()
779 Вызывает this->move_assign(f)
```

<a id="sym-1640336"></a>

## boost::function_n::~function_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 782 · function

```
boost::function_n::~function_n()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 782–782

```
782 Вызывает clear()
```

<a id="sym-1640337"></a>

## boost::function_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 784 · function

```
result_type boost::function_n::operator ()(T...a) const
```

AST · строки 784–791

```
786 Если (this->empty())
787   Вызывает boost::throw_exception(bad_function_call())
789 Возвращает get_vtable()->invoker (this->functor, static_cast<T&&>(a)...)
```

<a id="sym-1640338"></a>

## boost::function_n::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 802 · function

```
std::enable_if<!std::is_integral<Functor>::value,function_n &>::type boost::function_n::operator =(Functor f)
```

AST с фрагментами · строки 802–813

```
804 Вызывает this->clear()
805 Операция — BOOST_TRY { this->assign_to(f)
```

<a id="sym-1640339"></a>

## boost::function_n::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 815 · function

```
void boost::function_n::assign(Functor f,Allocator a)
```

AST с фрагментами · строки 815–825

```
817 Вызывает this->clear()
818 Операция — BOOST_TRY{ this->assign_to_a(f,a)
```

<a id="sym-1640340"></a>

## boost::function_n::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 827 · function

```
function_n & boost::function_n::operator =(clear_type *)
```

Границы Ctags · строки 827–831

```
829 Вызывает this->clear()
830 Возвращает *this
```

<a id="sym-1640341"></a>

## boost::function_n::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 834 · function

```
function_n & boost::function_n::operator =(const function_n & f)
```

Границы Ctags с фрагментами · строки 834–848

```
836 Если (&f == this)
837   Возвращает *this
839 Вызывает this->clear()
840 Операция — BOOST_TRY { this->assign_to_own(f)
```

<a id="sym-1640342"></a>

## boost::function_n::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 851 · function

```
function_n & boost::function_n::operator =(function_n && f)
```

Границы Ctags с фрагментами · строки 851–865

```
853 Если (&f == this)
854   Возвращает *this
856 Вызывает this->clear()
857 Операция — BOOST_TRY { this->move_assign(f)
```

<a id="sym-1640343"></a>

## boost::function_n::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 867 · function

```
void boost::function_n::swap(function_n & other)
```

AST · строки 867–876

```
869 Если (&other == this)
870   Завершает вызов без значения
872 Объявляет — function_n tmp;
873 Вызывает tmp.move_assign(*this)
874 Вызывает this->move_assign(other)
875 Вызывает other.move_assign(tmp)
```

<a id="sym-1640344"></a>

## boost::function_n::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 879 · function

```
void boost::function_n::clear()
```

AST · строки 879–886

```
881 Если (vtable)
882   Если (!this->has_trivial_copy_and_destroy())
883     Вызывает get_vtable()->clear(this->functor)
884   Записывает в vtable значение 0
```

<a id="sym-1640345"></a>

## boost::function_n::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 888 · function

```
boost::function_n::operator bool() const
```

Границы Ctags · строки 888–888

```
888 Возвращает !this->empty()
```

<a id="sym-1640346"></a>

## boost::function_n::assign_to_own

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 891 · function

```
void boost::function_n::assign_to_own(const function_n & f)
```

AST · строки 891–916

```
893 Если (!f.empty())
894   Записывает в this->vtable значение f.vtable
895   Если (this->has_trivial_copy_and_destroy())
898     Ветка препроцессора — # if defined(BOOST_GCC) && (BOOST_GCC >= 40700)
899       Операция — # pragma GCC diagnostic push
902       Операция — # pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
903       Ветка препроцессора — # if (BOOST_GCC >= 110000)
905         Операция — # pragma GCC diagnostic ignored "-Wuninitialized"
908     Вызывает std::memcpy(this->functor.data, f.functor.data, sizeof(boost::detail::function::function_buffer))
909     Ветка препроцессора — # if defined(BOOST_GCC) && (BOOST_GCC >= 40700)
910       Операция — # pragma GCC diagnostic pop
912   Иначе
913     Вызывает get_vtable()->base.manager(f.functor, this->functor, boost::detail::function::clone_functor_tag)
```

<a id="sym-1640347"></a>

## boost::function_n::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 919 · function

```
void boost::function_n::assign_to(Functor f)
```

AST · строки 919–949

```
921 Объявляет — using boost::detail::function::vtable_base;
923 Операция — typedef typename boost::detail::function::get_function_tag<Functor>::type tag;
924 Операция — typedef boost::detail::function::get_invoker<tag> get_invoker;
925 Операция — typedef typename get_invoker:: template apply_<Functor, R, T...> handler_type;
930 Операция — typedef typename handler_type::invoker_type invoker_type;
931 Операция — typedef typename handler_type::manager_type manager_type;
937 Объявляет — static const vtable_type stored_vtable = { { &manager_type::manage }, &invoker_type::invoke };
940 Если (stored_vtable.assign_to(std::move(f), functor))
941   Объявляет — std::size_t value = reinterpret_cast<std::size_t>(&stored_vtable.base);
943   Если (boost::detail::function::is_trivially_copyable<Functor>::value && boost::detail::function::function_allows_small_object_optimization<Functor>::value)
945     Обновляет value операцией |= с static_cast<std::size_t>(0x01)
946   Записывает в vtable значение reinterpret_cast<boost::detail::function::vtable_base *>(value)
947 Иначе
948   Записывает в vtable значение 0
```

<a id="sym-1640348"></a>

## boost::function_n::assign_to_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 952 · function

```
void boost::function_n::assign_to_a(Functor f,Allocator a)
```

AST · строки 952–982

```
954 Объявляет — using boost::detail::function::vtable_base;
956 Операция — typedef typename boost::detail::function::get_function_tag<Functor>::type tag;
957 Операция — typedef boost::detail::function::get_invoker<tag> get_invoker;
958 Операция — typedef typename get_invoker:: template apply_a<Functor, Allocator, R, T...> handler_type;
963 Операция — typedef typename handler_type::invoker_type invoker_type;
964 Операция — typedef typename handler_type::manager_type manager_type;
970 Объявляет — static const vtable_type stored_vtable = { { &manager_type::manage }, &invoker_type::invoke };
973 Если (stored_vtable.assign_to_a(std::move(f), functor, a))
974   Объявляет — std::size_t value = reinterpret_cast<std::size_t>(&stored_vtable.base);
976   Если (boost::detail::function::is_trivially_copyable<Functor>::value && boost::detail::function::function_allows_small_object_optimization<Functor>::value)
978     Обновляет value операцией |= с static_cast<std::size_t>(0x01)
979   Записывает в vtable значение reinterpret_cast<boost::detail::function::vtable_base *>(value)
980 Иначе
981   Записывает в vtable значение 0
```

<a id="sym-1640349"></a>

## boost::function_n::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 987 · function

```
void boost::function_n::move_assign(function_n & f)
```

AST с фрагментами · строки 987–1032

```
989 Если (&f == this)
990   Завершает вызов без значения
992 Фрагмент с неоднозначным синтаксисом — BOOST_TRY { if (!f.empty()) { this->vtable = f.vtable; if (this->has_trivial_copy_and_destroy()) {
998 Ветка препроцессора — # if defined(BOOST_GCC) && (BOOST_GCC >= 40700)
999   Операция — # pragma GCC diagnostic push
1002   Операция — # pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
1003   Ветка препроцессора — # if (BOOST_GCC >= 120000)
1005     Операция — # pragma GCC diagnostic ignored "-Wuninitialized"
1008 Вызывает std::memcpy(this->functor.data, f.functor.data, sizeof(this->functor.data))
1009 Ветка препроцессора — # if defined(BOOST_GCC) && (BOOST_GCC >= 40700)
1010   Операция — # pragma GCC diagnostic pop
```

<a id="sym-1640350"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1036 · function

```
void boost::swap(function_n<R,T...> & f1,function_n<R,T...> & f2)
```

Передаёт управление f1.swap с аргументами f2. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1046

```
1045 Вызывает f1.swap(f2)
```

<a id="sym-1640351"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1050 · prototype

```
void boost::operator ==(const function_n<R,T...> &,const function_n<R,T...> &)
```

Комментарий исходника

```
Poison comparisons between boost::function objects of the same type.
```

<a id="sym-1640352"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1057 · prototype

```
void boost::operator !=(const function_n<R,T...> &,const function_n<R,T...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640353"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1076 · function

```
boost::function::function()
```

AST · строки 1076–1086

```
1083 Инициализирует — : base_type(std::move(f))
1085 Пустое тело функции.
```

<a id="sym-1640354"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1088 · function

```
boost::function::function(Functor f,Allocator a,typename std::enable_if<!std::is_integral<Functor>::value,int>::type=0)
```

AST · строки 1088–1095

```
1092 Инициализирует — : base_type(std::move(f),a)
1094 Пустое тело функции.
```

<a id="sym-1640355"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1097 · function

```
boost::function::function(clear_type *)
```

AST · строки 1097–1097

```
1097 Инициализирует — : base_type()
1097 Пустое тело функции.
```

<a id="sym-1640356"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1099 · function

```
boost::function::function(const self_type & f)
```

AST · строки 1099–1099

```
1099 Инициализирует — : base_type(static_cast<const base_type&>(f))
1099 Пустое тело функции.
```

<a id="sym-1640357"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1101 · function

```
boost::function::function(const base_type & f)
```

AST · строки 1101–1101

```
1101 Инициализирует — : base_type(static_cast<const base_type&>(f))
1101 Пустое тело функции.
```

<a id="sym-1640358"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1104 · function

```
boost::function::function(self_type && f)
```

AST · строки 1104–1104

```
1104 Инициализирует — : base_type(static_cast<base_type&&>(f))
1104 Пустое тело функции.
```

<a id="sym-1640359"></a>

## boost::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1105 · function

```
boost::function::function(base_type && f)
```

AST · строки 1105–1105

```
1105 Инициализирует — : base_type(static_cast<base_type&&>(f))
1105 Пустое тело функции.
```

<a id="sym-1640360"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1107 · function

```
self_type & boost::function::operator =(const self_type & f)
```

Границы Ctags · строки 1107–1111

```
1109 Вызывает self_type(f).swap(*this)
1110 Возвращает *this
```

<a id="sym-1640361"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1113 · function

```
self_type & boost::function::operator =(self_type && f)
```

Границы Ctags · строки 1113–1117

```
1115 Вызывает self_type(static_cast<self_type&&>(f)).swap(*this)
1116 Возвращает *this
```

<a id="sym-1640362"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1123 · function

```
std::enable_if<!std::is_integral<Functor>::value,self_type &>::type boost::function::operator =(Functor f)
```

AST · строки 1123–1127

```
1125 Вызывает self_type(f).swap(*this)
1126 Возвращает *this
```

<a id="sym-1640363"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1129 · function

```
self_type & boost::function::operator =(clear_type *)
```

Границы Ctags · строки 1129–1133

```
1131 Вызывает this->clear()
1132 Возвращает *this
```

<a id="sym-1640364"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1135 · function

```
self_type & boost::function::operator =(const base_type & f)
```

Границы Ctags · строки 1135–1139

```
1137 Вызывает self_type(f).swap(*this)
1138 Возвращает *this
```

<a id="sym-1640365"></a>

## boost::function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1141 · function

```
self_type & boost::function::operator =(base_type && f)
```

Границы Ctags · строки 1141–1145

```
1143 Вызывает self_type(static_cast<base_type&&>(f)).swap(*this)
1144 Возвращает *this
```

<a id="sym-1640366"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1167 · function

```
bool boost::operator ==(function<S> const & f,_bi::bind_t<R,F,L> const & b)
```

Возвращает результат f.contains с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1170

```
1169 Возвращает f.contains( b )
```

<a id="sym-1640367"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function/function_template.hpp, строка 1172 · function

```
bool boost::operator !=(function<S> const & f,_bi::bind_t<R,F,L> const & b)
```

AST · строки 1172–1175

```
1174 Возвращает !f.contains( b )
```

<a id="sym-1640368"></a>

## boost::function_equal_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_equal.hpp, строка 16 · function

```
bool boost::function_equal_impl(const F & f,const G & g,long)
```

Результат определяет оператор == для левого операнда f и правого операнда g.

AST · строки 16–17

```
17 Возвращает f == g
```

<a id="sym-1640369"></a>

## boost::function_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_equal.hpp, строка 23 · function

```
bool boost::function_equal(const F & f,const G & g)
```

Возвращает результат function_equal_impl с аргументами f, g, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–24

```
24 Возвращает function_equal_impl(f, g, 0)
```

<a id="sym-1640370"></a>

## boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 286 · prototype

```
boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT(std::size_t,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
BCC lets us test the cv-qualification of a function type by template
partial specialization - so we use this bug feature to find out the
member function's cv-qualification (unfortunately there are some
invisible modifiers that impose some limitations on these types even if
we remove the qualifiers, So we cannot exploit the same bug to make the
library work for cv-qualified function types).
```

<a id="sym-1640371"></a>

## boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 288 · prototype

```
boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT(std::size_t,value=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640372"></a>

## boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 290 · prototype

```
boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT(std::size_t,value=3)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640373"></a>

## boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 292 · prototype

```
boost::function_types::detail::encode_cv::BOOST_STATIC_CONSTANT(std::size_t,value=4)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640374"></a>

## boost::function_types::detail::mfp_cv_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 298 · prototype

```
encode_cv<T * >::type boost::function_types::detail::mfp_cv_tester(T C::*)
```

Комментарий исходника

```
For member function pointers we have to use a function template (partial
template specialization for a member pointer drops the cv qualification
of the function type).
```

<a id="sym-1640375"></a>

## boost::function_types::detail::encode_mfp_cv::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/components.hpp, строка 302 · prototype

```
boost::function_types::detail::encode_mfp_cv::BOOST_STATIC_CONSTANT(std::size_t,value=sizeof (detail::mfp_cv_tester ((T)0L)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640376"></a>

## boost::function_types::detail::classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier.hpp, строка 39 · prototype

```
char BOOST_FT_DECL boost::function_types::detail::classifier_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640377"></a>

## boost::function_types::detail::classifier_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier.hpp, строка 60 · prototype

```
boost::function_types::detail::classifier_bits::BOOST_STATIC_CONSTANT(bits_t,value=(bits_t)sizeof (boost::function_types::detail::classifier_impl (& tester))-1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640378"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 24 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,0>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(BOOST_FT_nullary_param BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640379"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 27 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,1>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640380"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 30 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,2>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640381"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 33 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,3>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640382"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 36 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,4>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640383"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 39 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,5>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640384"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 42 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,6>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640385"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 45 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,7>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640386"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 48 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,8>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640387"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 51 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,9>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640388"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_0.hpp, строка 54 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,10>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640389"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 24 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,1>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640390"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 27 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,2>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640391"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 30 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,3>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640392"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 33 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,4>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640393"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 36 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,5>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640394"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 39 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,6>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640395"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 42 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,7>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640396"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 45 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,8>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640397"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 48 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,9>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640398"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity10_1.hpp, строка 51 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,10>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640399"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,11>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640400"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,12>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640401"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,13>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640402"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,14>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640403"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,15>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640404"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,16>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640405"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,17>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640406"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,18>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640407"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,19>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640408"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_0.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,20>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640409"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,11>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640410"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,12>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640411"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,13>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640412"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,14>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640413"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,15>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640414"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,16>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640415"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,17>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640416"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,18>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640417"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,19>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640418"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity20_1.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,20>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640419"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,21>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640420"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,22>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640421"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,23>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640422"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,24>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640423"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,25>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640424"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,26>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640425"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,27>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640426"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,28>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640427"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,29>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640428"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_0.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,30>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640429"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,21>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640430"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,22>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640431"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,23>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640432"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,24>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640433"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,25>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640434"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,26>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640435"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,27>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640436"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,28>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640437"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,29>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640438"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity30_1.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,30>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640439"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,31>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640440"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,32>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640441"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,33>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640442"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,34>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640443"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,35>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640444"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,36>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640445"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,37>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640446"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,38>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640447"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,39>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640448"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_0.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,40>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640449"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,31>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640450"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,32>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640451"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,33>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640452"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,34>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640453"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,35>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640454"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,36>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640455"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,37>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640456"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,38>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640457"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,39>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640458"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity40_1.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,40>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640459"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,41>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640460"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,42>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640461"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,43>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640462"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,44>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640463"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,45>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640464"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,46>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640465"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,47>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640466"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,48>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640467"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,49>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47,T48 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640468"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_0.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,50>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T0,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47,T48,T49 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640469"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 25 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,41>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640470"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 28 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,42>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640471"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 31 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,43>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640472"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 34 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,44>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640473"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 37 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,45>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640474"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 40 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,46>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640475"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 43 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,47>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640476"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 46 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,48>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640477"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 49 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,49>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47,T48 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640478"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/arity50_1.hpp, строка 52 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,50>::type classifier_impl(BOOST_FT_syntax (BOOST_FT_cc,BOOST_PP_EMPTY)(T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16,T17,T18,T19,T20,T21,T22,T23,T24,T25,T26,T27,T28,T29,T30,T31,T32,T33,T34,T35,T36,T37,T38,T39,T40,T41,T42,T43,T44,T45,T46,T47,T48,T49 BOOST_FT_ell)BOOST_FT_cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640479"></a>

## classifier_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/classifier_impl/master.hpp, строка 24 · prototype

```
encode_charr<BOOST_FT_flags,BOOST_FT_cc_id,BOOST_FT_arity>::type classifier_impl(BOOST_FT_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640480"></a>

## boost::function_types::detail::selector_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_retag_default_cc/master.hpp, строка 32 · prototype

```
boost::function_types::detail::selector_bits::BOOST_STATIC_CONSTANT(bits_t,value=((::boost::function_types::detail::bits<Tag>::value & BOOST_FT_default_cc)|(::boost::function_types::detail::bits<RefTag>::value & BOOST_PP_SLOT (1))))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640481"></a>

## boost::function_types::detail::selector_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_retag_default_cc/preprocessed.hpp, строка 17 · prototype

```
boost::function_types::detail::selector_bits::BOOST_STATIC_CONSTANT(bits_t,value=((::boost::function_types::detail::bits<Tag>::value &0x00008000)|(::boost::function_types::detail::bits<RefTag>::value &802)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640482"></a>

## boost::function_types::detail::encode_bits_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 50 · prototype

```
boost::function_types::detail::encode_bits_impl::BOOST_STATIC_CONSTANT(bits_t,value=Flags|(BOOST_FT_default_cc * CCID)<<1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640483"></a>

## boost::function_types::detail::encode_charr_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 57 · prototype

```
boost::function_types::detail::encode_charr_impl::BOOST_STATIC_CONSTANT(std::size_t,value=(std::size_t)(1+Flags|(BOOST_FT_default_cc * CCID)<<1|Arity<<BOOST_FT_arity_shift))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640484"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 64 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,flags=Bits & BOOST_FT_flags_mask)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640485"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 66 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,cc_id=((Bits & BOOST_FT_full_mask)/BOOST_FT_default_cc)>>1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640486"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 70 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,tag_bits=(Bits & BOOST_FT_full_mask))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640487"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 72 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(std::size_t,arity=(std::size_t)(Bits>> BOOST_FT_arity_shift))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640488"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 80 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bool,match=RHS_bits==(LHS_bits & RHS_mask & (RHS_bits|~BOOST_FT_type_mask)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640489"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 84 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,combined_bits=(LHS_bits & ~RHS_mask)|RHS_bits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640490"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 88 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,combined_mask=LHS_mask|RHS_mask)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640491"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/master.hpp, строка 92 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,extracted_bits=LHS_bits & RHS_mask)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640492"></a>

## boost::function_types::detail::encode_bits_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 28 · prototype

```
boost::function_types::detail::encode_bits_impl::BOOST_STATIC_CONSTANT(bits_t,value=Flags|(0x00008000* CCID)<<1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640493"></a>

## boost::function_types::detail::encode_charr_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 34 · prototype

```
boost::function_types::detail::encode_charr_impl::BOOST_STATIC_CONSTANT(std::size_t,value=(std::size_t)(1+Flags|(0x00008000* CCID)<<1|Arity<<24))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640494"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 40 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,flags=Bits &0x00000fff)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640495"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 41 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,cc_id=((Bits &0x00ff0fff)/0x00008000)>>1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640496"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 44 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(bits_t,tag_bits=(Bits &0x00ff0fff))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640497"></a>

## boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 45 · prototype

```
boost::function_types::detail::decode_bits::BOOST_STATIC_CONSTANT(std::size_t,arity=(std::size_t)(Bits>>24))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640498"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 52 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bool,match=RHS_bits==(LHS_bits & RHS_mask & (RHS_bits|~0x000000ff)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640499"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 55 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,combined_bits=(LHS_bits & ~RHS_mask)|RHS_bits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640500"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 58 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,combined_mask=LHS_mask|RHS_mask)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640501"></a>

## boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/function_types/detail/pp_tags/preprocessed.hpp, строка 61 · prototype

```
boost::function_types::detail::tag_ice::BOOST_STATIC_CONSTANT(bits_t,extracted_bits=LHS_bits & RHS_mask)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640502"></a>

## boost::unary_negate::unary_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 176 · function

```
boost::unary_negate::unary_negate(typename unary_traits<Predicate>::param_type x)
```

AST · строки 176–179

```
177 Инициализирует — : pred(x)
179 Пустое тело функции.
```

<a id="sym-1640503"></a>

## boost::unary_negate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 180 · function

```
bool boost::unary_negate::operator ()(typename call_traits<typename unary_traits<Predicate>::argument_type>::param_type x) const
```

AST · строки 180–183

```
182 Возвращает !pred(x)
```

<a id="sym-1640504"></a>

## boost::not1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 189 · function

```
unary_negate<Predicate> boost::not1(const Predicate & pred)
```

AST · строки 189–194

```
193 Возвращает unary_negate<Predicate>((typename unary_traits<Predicate>::param_type)pred)
```

<a id="sym-1640505"></a>

## boost::not1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 197 · function

```
unary_negate<Predicate> boost::not1(Predicate & pred)
```

AST · строки 197–200

```
199 Возвращает unary_negate<Predicate>(pred)
```

<a id="sym-1640506"></a>

## boost::binary_negate::binary_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 213 · function

```
boost::binary_negate::binary_negate(typename binary_traits<Predicate>::param_type x)
```

AST · строки 213–216

```
214 Инициализирует — : pred(x)
216 Пустое тело функции.
```

<a id="sym-1640507"></a>

## boost::binary_negate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 217 · function

```
bool boost::binary_negate::operator ()(typename call_traits<typename binary_traits<Predicate>::first_argument_type>::param_type x,typename call_traits<typename binary_traits<Predicate>::second_argument_type>::param_type y) const
```

AST · строки 217–221

```
220 Возвращает !pred(x,y)
```

<a id="sym-1640508"></a>

## boost::not2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 227 · function

```
binary_negate<Predicate> boost::not2(const Predicate & pred)
```

AST · строки 227–232

```
231 Возвращает binary_negate<Predicate>((typename binary_traits<Predicate>::param_type)pred)
```

<a id="sym-1640509"></a>

## boost::not2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 235 · function

```
binary_negate<Predicate> boost::not2(Predicate & pred)
```

AST · строки 235–238

```
237 Возвращает binary_negate<Predicate>(pred)
```

<a id="sym-1640510"></a>

## boost::binder1st::binder1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 250 · function

```
boost::binder1st::binder1st(typename binary_traits<Operation>::param_type x,typename call_traits<typename binary_traits<Operation>::first_argument_type>::param_type y)
```

AST · строки 250–254

```
252 Инициализирует — : op(x), value(y)
254 Пустое тело функции.
```

<a id="sym-1640511"></a>

## boost::binder1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 257 · function

```
binary_traits<Operation>::result_type boost::binder1st::operator ()(typename call_traits<typename binary_traits<Operation>::second_argument_type>::param_type x) const
```

Возвращает результат op с аргументами value, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает op(value, x)
```

<a id="sym-1640512"></a>

## boost::bind1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 268 · function

```
binder1st<Operation> boost::bind1st(const Operation & op,typename call_traits<typename binary_traits<Operation>::first_argument_type>::param_type x)
```

AST · строки 268–276

```
275 Возвращает binder1st<Operation>((typename binary_traits<Operation>::param_type)op, x)
```

<a id="sym-1640513"></a>

## boost::bind1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 279 · function

```
binder1st<Operation> boost::bind1st(Operation & op,typename call_traits<typename binary_traits<Operation>::first_argument_type>::param_type x)
```

AST · строки 279–285

```
284 Возвращает binder1st<Operation>(op, x)
```

<a id="sym-1640514"></a>

## boost::binder2nd::binder2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 297 · function

```
boost::binder2nd::binder2nd(typename binary_traits<Operation>::param_type x,typename call_traits<typename binary_traits<Operation>::second_argument_type>::param_type y)
```

AST · строки 297–301

```
299 Инициализирует — : op(x), value(y)
301 Пустое тело функции.
```

<a id="sym-1640515"></a>

## boost::binder2nd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 304 · function

```
binary_traits<Operation>::result_type boost::binder2nd::operator ()(typename call_traits<typename binary_traits<Operation>::first_argument_type>::param_type x) const
```

Возвращает результат op с аргументами x, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает op(x, value)
```

<a id="sym-1640516"></a>

## boost::bind2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 315 · function

```
binder2nd<Operation> boost::bind2nd(const Operation & op,typename call_traits<typename binary_traits<Operation>::second_argument_type>::param_type x)
```

AST · строки 315–323

```
322 Возвращает binder2nd<Operation>((typename binary_traits<Operation>::param_type)op, x)
```

<a id="sym-1640517"></a>

## boost::bind2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 326 · function

```
binder2nd<Operation> boost::bind2nd(Operation & op,typename call_traits<typename binary_traits<Operation>::second_argument_type>::param_type x)
```

AST · строки 326–332

```
331 Возвращает binder2nd<Operation>(op, x)
```

<a id="sym-1640518"></a>

## boost::mem_fun_t::mem_fun_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 341 · function

```
boost::mem_fun_t::mem_fun_t(S (T::* p)())
```

AST · строки 341–344

```
342 Инициализирует — : ptr(p)
344 Пустое тело функции.
```

<a id="sym-1640519"></a>

## boost::mem_fun_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 345 · function

```
S boost::mem_fun_t::operator ()(T * p) const
```

AST с фрагментами · строки 345–348

```
347 Возвращает (p->*ptr)()
```

<a id="sym-1640520"></a>

## boost::mem_fun_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 350 · prototype

```
boost::mem_fun_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640521"></a>

## boost::mem_fun1_t::mem_fun1_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 357 · function

```
boost::mem_fun1_t::mem_fun1_t(S (T::* p)(A))
```

AST · строки 357–360

```
358 Инициализирует — : ptr(p)
360 Пустое тело функции.
```

<a id="sym-1640522"></a>

## boost::mem_fun1_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 361 · function

```
S boost::mem_fun1_t::operator ()(T * p,typename call_traits<A>::param_type x) const
```

AST с фрагментами · строки 361–364

```
363 Возвращает (p->*ptr)(x)
```

<a id="sym-1640523"></a>

## boost::mem_fun1_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 366 · prototype

```
boost::mem_fun1_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640524"></a>

## boost::const_mem_fun_t::const_mem_fun_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 373 · function

```
boost::const_mem_fun_t::const_mem_fun_t(S (T::* p)()const)
```

AST · строки 373–376

```
374 Инициализирует — : ptr(p)
376 Пустое тело функции.
```

<a id="sym-1640525"></a>

## boost::const_mem_fun_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 377 · function

```
S boost::const_mem_fun_t::operator ()(const T * p) const
```

AST с фрагментами · строки 377–380

```
379 Возвращает (p->*ptr)()
```

<a id="sym-1640526"></a>

## boost::const_mem_fun_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 382 · prototype

```
boost::const_mem_fun_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640527"></a>

## boost::const_mem_fun1_t::const_mem_fun1_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 389 · function

```
boost::const_mem_fun1_t::const_mem_fun1_t(S (T::* p)(A)const)
```

AST · строки 389–392

```
390 Инициализирует — : ptr(p)
392 Пустое тело функции.
```

<a id="sym-1640528"></a>

## boost::const_mem_fun1_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 393 · function

```
S boost::const_mem_fun1_t::operator ()(const T * p,typename call_traits<A>::param_type x) const
```

AST с фрагментами · строки 393–396

```
395 Возвращает (p->*ptr)(x)
```

<a id="sym-1640529"></a>

## boost::const_mem_fun1_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 398 · prototype

```
boost::const_mem_fun1_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640530"></a>

## boost::mem_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 402 · function

```
mem_fun_t<S,T> boost::mem_fun(S (T::* f)())
```

AST · строки 402–405

```
404 Возвращает mem_fun_t<S,T>(f)
```

<a id="sym-1640531"></a>

## boost::mem_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 408 · function

```
mem_fun1_t<S,T,A> boost::mem_fun(S (T::* f)(A))
```

AST · строки 408–411

```
410 Возвращает mem_fun1_t<S,T,A>(f)
```

<a id="sym-1640532"></a>

## boost::mem_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 415 · function

```
const_mem_fun_t<S,T> boost::mem_fun(S (T::* f)()const)
```

AST · строки 415–418

```
417 Возвращает const_mem_fun_t<S,T>(f)
```

<a id="sym-1640533"></a>

## boost::mem_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 421 · function

```
const_mem_fun1_t<S,T,A> boost::mem_fun(S (T::* f)(A)const)
```

AST · строки 421–424

```
423 Возвращает const_mem_fun1_t<S,T,A>(f)
```

<a id="sym-1640534"></a>

## boost::mem_fun_ref_t::mem_fun_ref_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 434 · function

```
boost::mem_fun_ref_t::mem_fun_ref_t(S (T::* p)())
```

AST · строки 434–437

```
435 Инициализирует — : ptr(p)
437 Пустое тело функции.
```

<a id="sym-1640535"></a>

## boost::mem_fun_ref_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 438 · function

```
S boost::mem_fun_ref_t::operator ()(T & p) const
```

AST · строки 438–441

```
440 Возвращает (p.*ptr)()
```

<a id="sym-1640536"></a>

## boost::mem_fun_ref_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 443 · prototype

```
boost::mem_fun_ref_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640537"></a>

## boost::mem_fun1_ref_t::mem_fun1_ref_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 450 · function

```
boost::mem_fun1_ref_t::mem_fun1_ref_t(S (T::* p)(A))
```

AST · строки 450–453

```
451 Инициализирует — : ptr(p)
453 Пустое тело функции.
```

<a id="sym-1640538"></a>

## boost::mem_fun1_ref_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 454 · function

```
S boost::mem_fun1_ref_t::operator ()(T & p,typename call_traits<A>::param_type x) const
```

AST · строки 454–457

```
456 Возвращает (p.*ptr)(x)
```

<a id="sym-1640539"></a>

## boost::mem_fun1_ref_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 459 · prototype

```
boost::mem_fun1_ref_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640540"></a>

## boost::const_mem_fun_ref_t::const_mem_fun_ref_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 466 · function

```
boost::const_mem_fun_ref_t::const_mem_fun_ref_t(S (T::* p)()const)
```

AST · строки 466–469

```
467 Инициализирует — : ptr(p)
469 Пустое тело функции.
```

<a id="sym-1640541"></a>

## boost::const_mem_fun_ref_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 471 · function

```
S boost::const_mem_fun_ref_t::operator ()(const T & p) const
```

AST · строки 471–474

```
473 Возвращает (p.*ptr)()
```

<a id="sym-1640542"></a>

## boost::const_mem_fun_ref_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 476 · prototype

```
boost::const_mem_fun_ref_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640543"></a>

## boost::const_mem_fun1_ref_t::const_mem_fun1_ref_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 483 · function

```
boost::const_mem_fun1_ref_t::const_mem_fun1_ref_t(S (T::* p)(A)const)
```

AST · строки 483–486

```
484 Инициализирует — : ptr(p)
486 Пустое тело функции.
```

<a id="sym-1640544"></a>

## boost::const_mem_fun1_ref_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 488 · function

```
S boost::const_mem_fun1_ref_t::operator ()(const T & p,typename call_traits<A>::param_type x) const
```

AST · строки 488–491

```
490 Возвращает (p.*ptr)(x)
```

<a id="sym-1640545"></a>

## boost::const_mem_fun1_ref_t::S

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 493 · prototype

```
boost::const_mem_fun1_ref_t::S(T::* ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640546"></a>

## boost::mem_fun_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 497 · function

```
mem_fun_ref_t<S,T> boost::mem_fun_ref(S (T::* f)())
```

AST · строки 497–500

```
499 Возвращает mem_fun_ref_t<S,T>(f)
```

<a id="sym-1640547"></a>

## boost::mem_fun_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 503 · function

```
mem_fun1_ref_t<S,T,A> boost::mem_fun_ref(S (T::* f)(A))
```

AST · строки 503–506

```
505 Возвращает mem_fun1_ref_t<S,T,A>(f)
```

<a id="sym-1640548"></a>

## boost::mem_fun_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 510 · function

```
const_mem_fun_ref_t<S,T> boost::mem_fun_ref(S (T::* f)()const)
```

AST · строки 510–513

```
512 Возвращает const_mem_fun_ref_t<S,T>(f)
```

<a id="sym-1640549"></a>

## boost::mem_fun_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 516 · function

```
const_mem_fun1_ref_t<S,T,A> boost::mem_fun_ref(S (T::* f)(A)const)
```

AST · строки 516–519

```
518 Возвращает const_mem_fun1_ref_t<S,T,A>(f)
```

<a id="sym-1640550"></a>

## boost::pointer_to_unary_function::pointer_to_unary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 529 · function

```
boost::pointer_to_unary_function::pointer_to_unary_function(Result (* f)(Arg))
```

AST · строки 529–532

```
530 Инициализирует — : func(f)
532 Пустое тело функции.
```

<a id="sym-1640551"></a>

## boost::pointer_to_unary_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 534 · function

```
Result boost::pointer_to_unary_function::operator ()(typename call_traits<Arg>::param_type x) const
```

Возвращает результат func с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает func(x)
```

<a id="sym-1640552"></a>

## boost::ptr_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 544 · function

```
pointer_to_unary_function<Arg,Result> boost::ptr_fun(Result (* f)(Arg))
```

AST · строки 544–547

```
546 Возвращает pointer_to_unary_function<Arg,Result>(f)
```

<a id="sym-1640553"></a>

## boost::pointer_to_binary_function::pointer_to_binary_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 553 · function

```
boost::pointer_to_binary_function::pointer_to_binary_function(Result (* f)(Arg1,Arg2))
```

AST · строки 553–556

```
554 Инициализирует — : func(f)
556 Пустое тело функции.
```

<a id="sym-1640554"></a>

## boost::pointer_to_binary_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 558 · function

```
Result boost::pointer_to_binary_function::operator ()(typename call_traits<Arg1>::param_type x,typename call_traits<Arg2>::param_type y) const
```

Возвращает результат func с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает func(x,y)
```

<a id="sym-1640555"></a>

## boost::ptr_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional.hpp, строка 568 · function

```
pointer_to_binary_function<Arg1,Arg2,Result> boost::ptr_fun(Result (* f)(Arg1,Arg2))
```

AST · строки 568–571

```
570 Возвращает pointer_to_binary_function<Arg1,Arg2,Result>(f)
```

<a id="sym-1640556"></a>

## boost::detail::fc_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 65 · function

```
void boost::detail::fc_destroy(A & a,T * p)
```

AST · строки 65–68

```
67 Вызывает std::allocator_traits<A>::destroy(a, p)
```

<a id="sym-1640557"></a>

## boost::detail::fc_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 72 · function

```
void boost::detail::fc_destroy(A &,T * p)
```

AST · строки 72–75

```
74 Вызывает p->~T()
```

<a id="sym-1640558"></a>

## boost::detail::fc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 83 · function

```
void boost::detail::fc_construct(A & a,T * p,Args &&...args)
```

AST · строки 83–86

```
85 Вызывает std::allocator_traits<A>::construct(a, p, std::forward<Args>(args)...)
```

<a id="sym-1640559"></a>

## boost::detail::fc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 90 · function

```
void boost::detail::fc_construct(A &,T * p,Args &&...args)
```

AST · строки 90–93

```
92 Операция — ::new((void*)p) T(std::forward<Args>(args)...)
```

<a id="sym-1640560"></a>

## boost::detail::fc_delete::fc_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 103 · function

```
boost::detail::fc_delete::fc_delete(const A & a)
```

AST · строки 103–104

```
104 Инициализирует — : base(boost::empty_init_t(), a)
104 Пустое тело функции.
```

<a id="sym-1640561"></a>

## boost::detail::fc_delete::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 106 · function

```
void boost::detail::fc_delete::operator ()(typename fc_pointer<A>::type p)
```

AST · строки 106–109

```
107 Вызывает boost::detail::fc_destroy(base::get(), boost::to_address(p))
108 Вызывает base::get().deallocate(p, 1)
```

<a id="sym-1640562"></a>

## boost::detail::fc_allocate::fc_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 115 · function

```
boost::detail::fc_allocate::fc_allocate(const A & a)
```

AST · строки 115–117

```
116 Инициализирует — : a_(a) , p_(a_.allocate(1))
117 Пустое тело функции.
```

<a id="sym-1640563"></a>

## boost::detail::fc_allocate::~fc_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 119 · function

```
boost::detail::fc_allocate::~fc_allocate()
```

AST · строки 119–123

```
120 Если (p_)
121   Вызывает a_.deallocate(p_, 1)
```

<a id="sym-1640564"></a>

## boost::detail::fc_allocate::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 125 · function

```
A & boost::detail::fc_allocate::state()
```

Границы Ctags · строки 125–127

```
126 Возвращает a_
```

<a id="sym-1640565"></a>

## boost::detail::fc_allocate::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 129 · function

```
A::value_type * boost::detail::fc_allocate::get() const
```

Возвращает результат boost::to_address с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–131

```
130 Возвращает boost::to_address(p_)
```

<a id="sym-1640566"></a>

## boost::detail::fc_allocate::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 133 · function

```
R boost::detail::fc_allocate::release(fc_tag<factory_alloc_for_pointee_and_deleter>)
```

AST · строки 133–135

```
134 Возвращает R(release(), fc_delete<A>(a_), a_)
```

<a id="sym-1640567"></a>

## boost::detail::fc_allocate::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 137 · function

```
R boost::detail::fc_allocate::release(fc_tag<factory_passes_alloc_to_smart_pointer>)
```

AST · строки 137–139

```
138 Возвращает R(release(), fc_delete<A>(a_))
```

<a id="sym-1640568"></a>

## boost::detail::fc_allocate::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 144 · function

```
pointer boost::detail::fc_allocate::release()
```

Границы Ctags · строки 144–148

```
145 Объявляет — pointer p = p_;
146 Записывает в p_ значение pointer()
147 Возвращает p
```

<a id="sym-1640569"></a>

## boost::detail::fc_allocate::fc_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 150 · prototype

```
boost::detail::fc_allocate::fc_allocate(const fc_allocate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640570"></a>

## boost::detail::fc_allocate::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 151 · prototype

```
fc_allocate & boost::detail::fc_allocate::operator =(const fc_allocate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1640571"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 175 · function

```
result_type boost::factory::operator ()(Args &&...args) const
```

AST · строки 175–177

```
176 Возвращает result_type(new type(std::forward<Args>(args)...))
```

<a id="sym-1640572"></a>

## boost::factory::factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 258 · function

```
boost::factory::factory()
```

Границы Ctags · строки 258–259

```
259 Пустое тело функции.
```

<a id="sym-1640573"></a>

## boost::factory::factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 261 · function

```
boost::factory::factory(const Allocator & a)
```

AST · строки 261–262

```
262 Инициализирует — : base(empty_init_t(), a)
262 Пустое тело функции.
```

<a id="sym-1640574"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 267 · function

```
result_type boost::factory::operator ()(Args &&...args) const
```

AST · строки 267–271

```
268 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
269 Вызывает detail::fc_construct(s.state(), s.get(), std::forward<Args>(args)...)
270 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640575"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 273 · function

```
result_type boost::factory::operator ()() const
```

AST · строки 273–277

```
274 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
275 Операция — ::new((void*)s.get()) type()
276 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640576"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 280 · function

```
result_type boost::factory::operator ()(A0 & a0) const
```

AST · строки 280–284

```
281 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
282 Операция — ::new((void*)s.get()) type(a0)
283 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640577"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 287 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1) const
```

AST · строки 287–291

```
288 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
289 Операция — ::new((void*)s.get()) type(a0, a1)
290 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640578"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 294 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

AST · строки 294–298

```
295 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
296 Операция — ::new((void*)s.get()) type(a0, a1, a2)
297 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640579"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 301 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

AST · строки 301–305

```
302 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
303 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3)
304 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640580"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 308 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

AST · строки 308–312

```
309 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
310 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4)
311 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640581"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 315 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

AST · строки 315–320

```
317 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
318 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4, a5)
319 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640582"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 324 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

AST · строки 324–329

```
326 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
327 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4, a5, a6)
328 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640583"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 333 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

AST · строки 333–338

```
335 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
336 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4, a5, a6, a7)
337 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640584"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 342 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

AST · строки 342–347

```
344 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
345 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4, a5, a6, a7, a8)
346 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640585"></a>

## boost::factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/factory.hpp, строка 351 · function

```
result_type boost::factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

AST · строки 351–356

```
353 Объявляет — detail::fc_allocate<result_type, allocator> s(base::get());
354 Операция — ::new((void*)s.get()) type(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9)
355 Возвращает s.release(detail::fc_tag<Policy>())
```

<a id="sym-1640586"></a>

## boost::forward_adapter::forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 78 · function

```
boost::forward_adapter::forward_adapter(Function const & f=Function ())
```

AST · строки 78–80

```
79 Инициализирует — : Function(f)
80 Пустое тело функции.
```

<a id="sym-1640587"></a>

## boost::forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 85 · function

```
Function & boost::forward_adapter::target_function()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 85–85

```
85 Возвращает *this
```

<a id="sym-1640588"></a>

## boost::forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 86 · function

```
Function const & boost::forward_adapter::target_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 86–86

```
86 Возвращает *this
```

<a id="sym-1640589"></a>

## boost::forward_adapter::forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 100 · function

```
boost::forward_adapter::forward_adapter(Function const & f=Function ())
```

AST · строки 100–102

```
101 Инициализирует — : Function(f)
102 Пустое тело функции.
```

<a id="sym-1640590"></a>

## boost::forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 107 · function

```
Function const & boost::forward_adapter::target_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 107–107

```
107 Возвращает *this
```

<a id="sym-1640591"></a>

## boost::forward_adapter::forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 122 · function

```
boost::forward_adapter::forward_adapter(Function & f)
```

AST · строки 122–124

```
123 Инициализирует — : ref_function(f)
124 Пустое тело функции.
```

<a id="sym-1640592"></a>

## boost::forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 129 · function

```
Function & boost::forward_adapter::target_function() const
```

Границы Ctags · строки 129–129

```
129 Возвращает this->ref_function
```

<a id="sym-1640593"></a>

## boost::detail::forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 165 · function

```
never_instantiate<T>::type boost::detail::forward_adapter_impl_zero::operator ()(T) const
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1640594"></a>

## boost::detail::forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 173 · function

```
boost::result_of<FC ()>::type boost::detail::forward_adapter_impl_zero::operator ()() const
```

AST · строки 173–176

```
175 Возвращает static_cast<MD const*>(this)->target_function()()
```

<a id="sym-1640595"></a>

## boost::detail::forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/forward_adapter.hpp, строка 179 · function

```
boost::result_of<F ()>::type boost::detail::forward_adapter_impl_zero::operator ()()
```

AST · строки 179–182

```
181 Возвращает static_cast<MD*>(this)->target_function()()
```

<a id="sym-1640596"></a>

## boost::lightweight_forward_adapter::lightweight_forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 82 · function

```
boost::lightweight_forward_adapter::lightweight_forward_adapter(Function const & f=Function ())
```

AST · строки 82–84

```
83 Инициализирует — : Function(f)
84 Пустое тело функции.
```

<a id="sym-1640597"></a>

## boost::lightweight_forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 89 · function

```
Function & boost::lightweight_forward_adapter::target_function()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 89–89

```
89 Возвращает *this
```

<a id="sym-1640598"></a>

## boost::lightweight_forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 90 · function

```
Function const & boost::lightweight_forward_adapter::target_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 90–90

```
90 Возвращает *this
```

<a id="sym-1640599"></a>

## boost::lightweight_forward_adapter::lightweight_forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 105 · function

```
boost::lightweight_forward_adapter::lightweight_forward_adapter(Function const & f=Function ())
```

AST · строки 105–107

```
106 Инициализирует — : Function(f)
107 Пустое тело функции.
```

<a id="sym-1640600"></a>

## boost::lightweight_forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 112 · function

```
Function const & boost::lightweight_forward_adapter::target_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 112–112

```
112 Возвращает *this
```

<a id="sym-1640601"></a>

## boost::lightweight_forward_adapter::lightweight_forward_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 127 · function

```
boost::lightweight_forward_adapter::lightweight_forward_adapter(Function & f)
```

AST · строки 127–129

```
128 Инициализирует — : ref_function(f)
129 Пустое тело функции.
```

<a id="sym-1640602"></a>

## boost::lightweight_forward_adapter::target_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 134 · function

```
Function & boost::lightweight_forward_adapter::target_function() const
```

Границы Ctags · строки 134–134

```
134 Возвращает this->ref_function
```

<a id="sym-1640603"></a>

## boost::detail::lightweight_forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 171 · function

```
never_instantiate<T>::type boost::detail::lightweight_forward_adapter_impl_zero::operator ()(T) const
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1640604"></a>

## boost::detail::lightweight_forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 180 · function

```
boost::result_of<FC ()>::type boost::detail::lightweight_forward_adapter_impl_zero::operator ()() const
```

AST · строки 180–183

```
182 Возвращает static_cast<MD const*>(this)->target_function()()
```

<a id="sym-1640605"></a>

## boost::detail::lightweight_forward_adapter_impl_zero::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 186 · function

```
boost::result_of<F ()>::type boost::detail::lightweight_forward_adapter_impl_zero::operator ()()
```

AST · строки 186–189

```
188 Возвращает static_cast<MD*>(this)->target_function()()
```

<a id="sym-1640606"></a>

## lightweight_forward_adapter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 248 · prototype

```
boost::result_of<F (BOOST_PP_ENUM_BINARY_PARAMS (N,T,const & BOOST_PP_INTERCEPT))>::type lightweight_forward_adapter_impl::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,T,& BOOST_PP_INTERCEPT))
```

Реализация для этой записи пока не установлена.

<a id="sym-1640607"></a>

## lightweight_forward_adapter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 265 · function

```
lightweight_forward_adapter_result::apply::type lightweight_forward_adapter_impl::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,T,const & a)) const
```

AST · строки 265–270

```
267 Операция — typedef lightweight_forward_adapter_result _;
268 Возвращает static_cast<MD const*>(this)->target_function()( BOOST_PP_ENUM(N,M,_))
```

<a id="sym-1640608"></a>

## lightweight_forward_adapter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/lightweight_forward_adapter.hpp, строка 275 · function

```
lightweight_forward_adapter_result::apply::type lightweight_forward_adapter_impl::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,T,const & a))
```

AST · строки 275–280

```
277 Операция — typedef lightweight_forward_adapter_result _;
278 Возвращает static_cast<MD*>(this)->target_function()( BOOST_PP_ENUM(N,M,_))
```

<a id="sym-1640609"></a>

## base::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/overloaded_function/detail/base.hpp, строка 68 · function

```
base::base(boost::function<BOOST_FUNCTIONAL_DETAIL_f> const & f)
```

AST · строки 68–72

```
71 Инициализирует — : f_(f)
72 Пустое тело функции.
```

<a id="sym-1640610"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 32 · function

```
result_type boost::value_factory::operator ()(Args &&...args) const
```

AST · строки 32–34

```
33 Возвращает result_type(std::forward<Args>(args)...)
```

<a id="sym-1640611"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 36 · function

```
result_type boost::value_factory::operator ()() const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает result_type()
```

<a id="sym-1640612"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 41 · function

```
result_type boost::value_factory::operator ()(A0 & a0) const
```

Возвращает результат result_type с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает result_type(a0)
```

<a id="sym-1640613"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 46 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1) const
```

Возвращает результат result_type с аргументами a0, a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает result_type(a0, a1)
```

<a id="sym-1640614"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 51 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

Возвращает результат result_type с аргументами a0, a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает result_type(a0, a1, a2)
```

<a id="sym-1640615"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 56 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает result_type(a0, a1, a2, a3)
```

<a id="sym-1640616"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 61 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает result_type(a0, a1, a2, a3, a4)
```

<a id="sym-1640617"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 66 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает result_type(a0, a1, a2, a3, a4, a5)
```

<a id="sym-1640618"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 73 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает result_type(a0, a1, a2, a3, a4, a5, a6)
```

<a id="sym-1640619"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 80 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает result_type(a0, a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1640620"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 87 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает result_type(a0, a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1640621"></a>

## boost::value_factory::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/functional/value_factory.hpp, строка 94 · function

```
result_type boost::value_factory::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

Возвращает результат result_type с аргументами a0, a1, a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает result_type(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1640622"></a>

## boost::fusion::extension::as_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/adt/detail/extension.hpp, строка 34 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename adt_attribute_proxy<T,N,Const>::type boost::fusion::extension::as_const(const adt_attribute_proxy<T,N,Const> & proxy)
```

Возвращает результат proxy.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает proxy.get()
```

<a id="sym-1640623"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/array/at_impl.hpp, строка 32 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::at_impl::apply::call(Seq & seq)
```

Возвращает результат индексирования seq значением N::value. Проверка допустимости индекса внутри оператора [] зависит от типа seq.

AST · строки 32–35

```
34 Возвращает seq[N::value]
```

<a id="sym-1640624"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/array/begin_impl.hpp, строка 36 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает type(seq,0)
```

<a id="sym-1640625"></a>

## boost::fusion::extension::deref_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/array/deref_impl.hpp, строка 34 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::deref_impl::apply::call(It const & it)
```

AST · строки 34–37

```
36 Возвращает (*it.seq)[It::index::value]
```

<a id="sym-1640626"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/array/end_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает type(seq,0)
```

<a id="sym-1640627"></a>

## boost::fusion::array_iterator::array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/array_iterator.hpp, строка 41 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::array_iterator::array_iterator(Array & a)
```

AST · строки 41–42

```
42 Инициализирует — : array(a)
42 Пустое тело функции.
```

<a id="sym-1640628"></a>

## boost::fusion::array_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/array_iterator.hpp, строка 67 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::array_iterator::deref::call(Iterator const & it)
```

Возвращает результат индексирования it.array значением Iterator::index::value. Проверка допустимости индекса внутри оператора [] зависит от типа it.array.

AST · строки 67–70

```
69 Возвращает it.array[Iterator::index::value]
```

<a id="sym-1640629"></a>

## boost::fusion::array_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/array_iterator.hpp, строка 82 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::array_iterator::advance::call(Iterator const & i)
```

Возвращает результат type с аргументами i.array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает type(i.array)
```

<a id="sym-1640630"></a>

## boost::fusion::array_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/array_iterator.hpp, строка 105 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::array_iterator::distance::call(I1 const &,I2 const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает type()
```

<a id="sym-1640631"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/detail/at_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

Возвращает результат индексирования seq значением N::value. Проверка допустимости индекса внутри оператора [] зависит от типа seq.

AST · строки 38–41

```
40 Возвращает seq[N::value]
```

<a id="sym-1640632"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/detail/begin_impl.hpp, строка 33 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает type(v)
```

<a id="sym-1640633"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_array/detail/end_impl.hpp, строка 33 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает type(v)
```

<a id="sym-1640634"></a>

## boost::fusion::boost_tuple_iterator::boost_tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 62 · function

```
BOOST_FUSION_GPU_ENABLED boost::fusion::boost_tuple_iterator::boost_tuple_iterator(Cons & in_cons)
```

AST · строки 62–63

```
63 Инициализирует — : cons(in_cons)
63 Пустое тело функции.
```

<a id="sym-1640635"></a>

## boost::fusion::boost_tuple_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 84 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::boost_tuple_iterator::deref::call(Iterator const & iter)
```

Возвращает результат iter.cons.get_head без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает iter.cons.get_head()
```

<a id="sym-1640636"></a>

## boost::fusion::boost_tuple_iterator::next::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 106 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::boost_tuple_iterator::next::call(Iterator const & iter)
```

AST · строки 106–109

```
108 Возвращает type(iter.cons.get_tail())
```

<a id="sym-1640637"></a>

## boost::fusion::boost_tuple_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 140 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::boost_tuple_iterator::distance::call(I1 const &,I2 const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает type()
```

<a id="sym-1640638"></a>

## boost::fusion::boost_tuple_iterator::boost_tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 182 · function

```
BOOST_FUSION_GPU_ENABLED boost::fusion::boost_tuple_iterator::boost_tuple_iterator(Cons const &)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1640639"></a>

## boost::fusion::boost_tuple_iterator::boost_tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/boost_tuple_iterator.hpp, строка 191 · function

```
BOOST_FUSION_GPU_ENABLED boost::fusion::boost_tuple_iterator::boost_tuple_iterator(Cons const &)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1640640"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/at_impl.hpp, строка 43 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

AST · строки 43–46

```
45 Возвращает tuples::get<N::value>(seq)
```

<a id="sym-1640641"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/begin_impl.hpp, строка 32 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает type(v)
```

<a id="sym-1640642"></a>

## boost::fusion::detail::build_tuple_cons::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/build_cons.hpp, строка 31 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::build_tuple_cons::call(First const &,Last const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает type()
```

<a id="sym-1640643"></a>

## boost::fusion::detail::build_tuple_cons::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/build_cons.hpp, строка 51 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::build_tuple_cons::call(First const & f,Last const & l)
```

AST · строки 51–55

```
53 Объявляет — typename result_of::value_of<First>::type v = *f;
54 Возвращает type(v, next_build_tuple_cons::call(fusion::next(f), l))
```

<a id="sym-1640644"></a>

## boost::fusion::extension::convert_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/convert_impl.hpp, строка 41 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::convert_impl::apply::call(Sequence & seq)
```

AST · строки 41–44

```
43 Возвращает build_tuple_cons::call(fusion::begin(seq), fusion::end(seq))
```

<a id="sym-1640645"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/boost_tuple/detail/end_impl.hpp, строка 47 · function

```
BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Sequence & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает type(seq)
```

<a id="sym-1640646"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/detail/at_impl.hpp, строка 33 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::at_impl::apply::call(Sequence)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает type()
```

<a id="sym-1640647"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/detail/begin_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Sequence)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает type()
```

<a id="sym-1640648"></a>

## boost::fusion::detail::mpl_sequence_category_of::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/detail/category_of_impl.hpp, строка 28 · prototype

```
boost::fusion::detail::mpl_sequence_category_of::BOOST_STATIC_ASSERT(mpl::is_sequence<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1640649"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/detail/end_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Sequence)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает type()
```

<a id="sym-1640650"></a>

## boost::fusion::mpl_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/mpl_iterator.hpp, строка 43 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::mpl_iterator::deref::call(Iterator)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает type()
```

<a id="sym-1640651"></a>

## boost::fusion::mpl_iterator::next::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/mpl_iterator.hpp, строка 58 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::mpl_iterator::next::call(Iterator)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает type()
```

<a id="sym-1640652"></a>

## boost::fusion::mpl_iterator::prior::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/mpl_iterator.hpp, строка 73 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::mpl_iterator::prior::call(Iterator)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает type()
```

<a id="sym-1640653"></a>

## boost::fusion::mpl_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/mpl_iterator.hpp, строка 88 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::mpl_iterator::advance::call(Iterator const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает type()
```

<a id="sym-1640654"></a>

## boost::fusion::mpl_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/mpl/mpl_iterator.hpp, строка 109 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::mpl_iterator::distance::call(I1 const &,I2 const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает type()
```

<a id="sym-1640655"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/detail/at_impl.hpp, строка 36 · function

```
type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

Возвращает результат индексирования seq значением N::value. Проверка допустимости индекса внутри оператора [] зависит от типа seq.

AST · строки 36–39

```
38 Возвращает seq[N::value]
```

<a id="sym-1640656"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/detail/begin_impl.hpp, строка 32 · function

```
type boost::fusion::extension::begin_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает type(v)
```

<a id="sym-1640657"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/detail/end_impl.hpp, строка 36 · function

```
type boost::fusion::extension::end_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает type(v)
```

<a id="sym-1640658"></a>

## boost::fusion::std_array_iterator::std_array_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/std_array_iterator.hpp, строка 41 · function

```
boost::fusion::std_array_iterator::std_array_iterator(Array & a)
```

AST · строки 41–42

```
42 Инициализирует — : array(a)
42 Пустое тело функции.
```

<a id="sym-1640659"></a>

## boost::fusion::std_array_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/std_array_iterator.hpp, строка 66 · function

```
type boost::fusion::std_array_iterator::deref::call(Iterator const & it)
```

Возвращает результат индексирования it.array значением Iterator::index::value. Проверка допустимости индекса внутри оператора [] зависит от типа it.array.

AST · строки 66–69

```
68 Возвращает it.array[Iterator::index::value]
```

<a id="sym-1640660"></a>

## boost::fusion::std_array_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/std_array_iterator.hpp, строка 80 · function

```
type boost::fusion::std_array_iterator::advance::call(Iterator const & i)
```

Возвращает результат type с аргументами i.array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает type(i.array)
```

<a id="sym-1640661"></a>

## boost::fusion::std_array_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_array/std_array_iterator.hpp, строка 102 · function

```
type boost::fusion::std_array_iterator::distance::call(I1 const &,I2 const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает type()
```

<a id="sym-1640662"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/at_impl.hpp, строка 45 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

AST · строки 45–48

```
47 Возвращает std::get<N::value>(seq)
```

<a id="sym-1640663"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/begin_impl.hpp, строка 32 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает type(v)
```

<a id="sym-1640664"></a>

## boost::fusion::detail::build_std_tuple::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/build_std_tuple.hpp, строка 32 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::build_std_tuple::call(First const &,Last const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает type()
```

<a id="sym-1640665"></a>

## boost::fusion::detail::push_front_std_tuple::indexed_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/build_std_tuple.hpp, строка 49 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::push_front_std_tuple::indexed_call(T const & first,std::tuple<Rest...> const & rest,index_sequence<I...>)
```

AST · строки 49–52

```
51 Возвращает type(first, std::get<I>(rest)...)
```

<a id="sym-1640666"></a>

## boost::fusion::detail::push_front_std_tuple::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/build_std_tuple.hpp, строка 56 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::push_front_std_tuple::call(T const & first,std::tuple<Rest...> const & rest)
```

AST · строки 56–60

```
58 Операция — typedef typename make_index_sequence<sizeof...(Rest)>::type gen;
59 Возвращает indexed_call(first, rest, gen())
```

<a id="sym-1640667"></a>

## boost::fusion::detail::build_std_tuple::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/build_std_tuple.hpp, строка 79 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::build_std_tuple::call(First const & f,Last const & l)
```

AST · строки 79–84

```
81 Объявляет — typename result_of::value_of<First>::type v = *f;
82 Возвращает push_front::call( v, next_build_std_tuple::call(fusion::next(f), l))
```

<a id="sym-1640668"></a>

## boost::fusion::extension::convert_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/convert_impl.hpp, строка 39 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::convert_impl::apply::call(Sequence & seq)
```

AST · строки 39–42

```
41 Возвращает gen::call(begin(seq), end(seq))
```

<a id="sym-1640669"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/detail/end_impl.hpp, строка 36 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Sequence & v)
```

Возвращает результат type с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает type(v)
```

<a id="sym-1640670"></a>

## boost::fusion::std_tuple_iterator::std_tuple_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/std_tuple_iterator.hpp, строка 45 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::std_tuple_iterator::std_tuple_iterator(Tuple & tuple)
```

AST · строки 45–46

```
46 Инициализирует — : tuple(tuple)
46 Пустое тело функции.
```

<a id="sym-1640671"></a>

## boost::fusion::std_tuple_iterator::deref::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/std_tuple_iterator.hpp, строка 69 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::std_tuple_iterator::deref::call(Iterator const & iter)
```

AST · строки 69–72

```
71 Возвращает std::get<Index>(iter.tuple)
```

<a id="sym-1640672"></a>

## boost::fusion::std_tuple_iterator::advance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/std_tuple_iterator.hpp, строка 84 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::std_tuple_iterator::advance::call(Iterator const & i)
```

Возвращает результат type с аргументами i.tuple. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает type(i.tuple)
```

<a id="sym-1640673"></a>

## boost::fusion::std_tuple_iterator::distance::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/std_tuple/std_tuple_iterator.hpp, строка 107 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::std_tuple_iterator::distance::call(First const &,Last const &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает type()
```

<a id="sym-1640674"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/struct/detail/begin_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает type(seq,0)
```

<a id="sym-1640675"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/struct/detail/begin_impl.hpp, строка 62 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::begin_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает type(seq,0)
```

<a id="sym-1640676"></a>

## boost::fusion::extension::deref_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/struct/detail/deref_impl.hpp, строка 33 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::deref_impl::apply::call(It const & it)
```

Возвращает результат impl::call с аргументами *it.seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает impl::call(*it.seq)
```

<a id="sym-1640677"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/struct/detail/end_impl.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает type(seq,0)
```

<a id="sym-1640678"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/adapted/struct/detail/end_impl.hpp, строка 62 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::extension::end_impl::apply::call(Seq & seq)
```

Возвращает результат type с аргументами seq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает type(seq,0)
```

<a id="sym-1640679"></a>

## boost::fusion::detail::sequence_copy::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/copy.hpp, строка 39 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_copy::call(I1 const &,I2 const &,mpl::true_)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1640680"></a>

## boost::fusion::detail::sequence_copy::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/copy.hpp, строка 46 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_copy::call(I1 const & src,I2 const & dest,mpl::false_)
```

AST · строки 46–50

```
48 Записывает в *dest значение *src
49 Вызывает call(fusion::next(src), fusion::next(dest))
```

<a id="sym-1640681"></a>

## boost::fusion::detail::sequence_copy::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/copy.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_copy::call(I1 const & src,I2 const & dest)
```

AST · строки 55–59

```
57 Объявляет — typename result_of::equal_to<I1, end1_type>::type eq;
58 Возвращает call(src, dest, eq)
```

<a id="sym-1640682"></a>

## boost::fusion::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/copy.hpp, строка 76 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::copy<Seq1 const,Seq2>::type boost::fusion::copy(Seq1 const & src,Seq2 & dest)
```

AST · строки 76–84

```
78 Вызывает BOOST_STATIC_ASSERT( result_of::size<Seq1>::value <= result_of::size<Seq2>::value)
81 Вызывает detail::sequence_copy< Seq1 const, Seq2>:: call(fusion::begin(src), fusion::begin(dest))
```

<a id="sym-1640683"></a>

## boost::fusion::detail::sequence_move::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/move.hpp, строка 41 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_move::call(I1 const &,I2 const &,mpl::true_)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1640684"></a>

## boost::fusion::detail::sequence_move::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/move.hpp, строка 48 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_move::call(I1 const & src,I2 const & dest,mpl::false_)
```

AST · строки 48–52

```
50 Записывает в *dest значение std::move(*src)
51 Вызывает call(fusion::next(src), fusion::next(dest))
```

<a id="sym-1640685"></a>

## boost::fusion::detail::sequence_move::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/move.hpp, строка 57 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::sequence_move::call(I1 const & src,I2 const & dest)
```

AST · строки 57–61

```
59 Объявляет — typename result_of::equal_to<I1, end1_type>::type eq;
60 Возвращает call(src, dest, eq)
```

<a id="sym-1640686"></a>

## boost::fusion::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/auxiliary/move.hpp, строка 78 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::move<Seq1,Seq2>::type boost::fusion::move(Seq1 && src,Seq2 & dest)
```

AST · строки 78–86

```
80 Вызывает BOOST_STATIC_ASSERT( result_of::size<Seq1>::value <= result_of::size<Seq2>::value)
83 Вызывает detail::sequence_move< Seq1, Seq2>:: call(fusion::begin(src), fusion::begin(dest))
```

<a id="sym-1640687"></a>

## boost::fusion::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/accumulate.hpp, строка 30 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::accumulate<Sequence,State const,F>::type boost::fusion::accumulate(Sequence & seq,State const & state,F f)
```

Возвращает результат fusion::fold с аргументами seq, state, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает fusion::fold(seq, state, f)
```

<a id="sym-1640688"></a>

## boost::fusion::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/accumulate.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::accumulate<Sequence const,State const,F>::type boost::fusion::accumulate(Sequence const & seq,State const & state,F f)
```

Возвращает результат fusion::fold с аргументами seq, state, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает fusion::fold(seq, state, f)
```

<a id="sym-1640689"></a>

## boost::fusion::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/accumulate_fwd.hpp, строка 24 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::accumulate<Sequence,State const,F>::type boost::fusion::accumulate(Sequence & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640687)

<a id="sym-1640690"></a>

## boost::fusion::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/accumulate_fwd.hpp, строка 29 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::accumulate<Sequence const,State const,F>::type boost::fusion::accumulate(Sequence const & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640688)

<a id="sym-1640691"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 51 · function

```
FUSION_HASH define BOOST_FUSION_FOLD_IMPL_ENABLER(T)
```

Границы Ctags с фрагментами · строки 51–284

```
61 Операция — namespace fusion { namespace detail { template<int SeqSize, typename It, typename State, typename F, typename = void #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH if BOOST_WORKAROUND BOOST_PREVENT_MACRO_SUBSTITUTION (BOOST_MSVC, < 1500) #endif #if BOOST_WORKAROUND(BOOST_MSVC, < 1500) || \ (defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES)) // Dirty hack: those compilers cannot choose exactly one partial specialization. , bool = SeqSize == 0 #endif #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH endif #endif > struct BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME) {}; template<typename It, typename State, typename F> struct BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)<0,It,State,F , typename boost::enable_if_has_type<BOOST_FUSION_FOLD_IMPL_ENABLER(State)>::type #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH if BOOST_WORKAROUND BOOST_PREVENT_MACRO_SUBSTITUTION (BOOST_MSVC, < 1500) #endif #if BOOST_WORKAROUND(BOOST_MSVC, < 1500) || \ (defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES)) , true #endif #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH endif #endif > { typedef typename State::type type; }; template<int SeqSize, typename It, typename State, typename F> struct BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)<SeqSize,It,State,F , typename boost::enable_if_has_type< #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH if BOOST_WORKAROUND BOOST_PREVENT_MACRO_SUBSTITUTION (BOOST_MSVC, >= 1500) #endif #if BOOST_WORKAROUND(BOOST_MSVC, >= 1500) || \ (defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES)) // Following SFINAE enables to avoid MSVC 9's partial specialization
                // ambiguous bug but MSVC 8 don't compile, and moreover MSVC 8 style // workaround won't work with MSVC 9. typename boost::disable_if_c<SeqSize == 0, State>::type::type #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH else BOOST_FUSION_FOLD_IMPL_ENABLER(State) #endif #else BOOST_FUSION_FOLD_IMPL_ENABLER(State) #endif #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH endif #endif >::type #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH if BOOST_WORKAROUND BOOST_PREVENT_MACRO_SUBSTITUTION (BOOST_MSVC, < 1500) #endif #if BOOST_WORKAROUND(BOOST_MSVC, < 1500) || \ (defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES)) , false #endif #if defined(__WAVE__) && defined(BOOST_FUSION_CREATE_PREPROCESSED_FILES) FUSION_HASH endif #endif > : BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)< SeqSize-1 , typename result_of::BOOST_FUSION_FOLD_IMPL_NEXT_IT_FUNCTION<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, BOOST_FUSION_FOLD_IMPL_INVOKE_IT_META_TRANSFORM(It const) ) > , F > {}; template<typename It, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)< 0 , It , State , F >::type BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)(mpl::int_<0>, It const&, typename State::type state, F&) { return state; } template<typename It, typename State, typename F, int SeqSize> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename lazy_enable_if_c< SeqSize != 0 , BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)< SeqSize , It , State , F > >::type BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)(mpl::int_<SeqSize>, It const& it, typename State::type state, F& f) { return BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)< typename result_of::BOOST_FUSION_FOLD_IMPL_NEXT_IT_FUNCTION<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, BOOST_FUSION_FOLD_IMPL_INVOKE_IT_META_TRANSFORM(It const) ) > , F >( mpl::int_<SeqSize-1>() , fusion::BOOST_FUSION_FOLD_IMPL_NEXT_IT_FUNCTION(it) , f(state, BOOST_FUSION_FOLD_IMPL_INVOKE_IT_TRANSFORM(it)) , f ); } template<typename Seq, typename State, typename F , bool = traits::is_sequence<Seq>::value , bool = traits::is_segmented<Seq>::value> struct BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME) {}; template<typename Seq, typename State, typename F> struct BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)<Seq, State, F, true, false> : BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)< result_of::size<Seq>::value , BOOST_FUSION_FOLD_IMPL_FIRST_IT_META_TRANSFORM( typename result_of::BOOST_FUSION_FOLD_IMPL_FIRST_IT_FUNCTION<Seq>::type ) , add_reference<State> , F > {}; template<typename Seq, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)<Seq, State, F>::type BOOST_FUSION_FOLD_NAME(Seq& seq, State& state, F& f) { return BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)< BOOST_FUSION_FOLD_IMPL_FIRST_IT_META_TRANSFORM( typename result_of::BOOST_FUSION_FOLD_IMPL_FIRST_IT_FUNCTION<Seq>::type ) , add_reference<State> , F >( typename result_of::size<Seq>::type() , BOOST_FUSION_FOLD_IMPL_FIRST_IT_TRANSFORM( fusion::BOOST_FUSION_FOLD_IMPL_FIRST_IT_FUNCTION(seq) ) , state , f ); } } namespace result_of { template<typename Seq, typename State, typename F> struct BOOST_FUSION_FOLD_NAME : detail::BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)<Seq, State, F> {}; } template<typename Seq, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename result_of::BOOST_FUSION_FOLD_NAME< Seq , State const , F >::type BOOST_FUSION_FOLD_NAME(Seq& seq, State const& state, F f) { return detail::BOOST_FUSION_FOLD_NAME<Seq, State const, F>(seq, state, f); } template<typename Seq, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename result_of::BOOST_FUSION_FOLD_NAME< Seq const , State const , F >::type BOOST_FUSION_FOLD_NAME(Seq const& seq, State const& state, F f) { return detail::BOOST_FUSION_FOLD_NAME<Seq const, State const, F>(seq, state, f); } template<typename Seq, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename result_of::BOOST_FUSION_FOLD_NAME< Seq , State , F >::type BOOST_FUSION_FOLD_NAME(Seq& seq, State& state, F f) { return detail::BOOST_FUSION_FOLD_NAME<Seq, State, F>(seq, state, f); } template<typename Seq, typename State, typename F> BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED inline typename result_of::BOOST_FUSION_FOLD_NAME< Seq const , State , F >::type BOOST_FUSION_FOLD_NAME(Seq const& seq, State& state, F f) { return detail::BOOST_FUSION_FOLD_NAME<Seq const, State, F>(seq, state, f); } }}
```

<a id="sym-1640692"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 78 · function

```
meta:struct BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)
```

Границы Ctags · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1640693"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 148 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(result_of_it_,BOOST_FUSION_FOLD_NAME)
```

Границы Ctags · строки 148–157

```
156 Возвращает state
```

<a id="sym-1640694"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 170 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if_c<SeqSize!=0,BOOST_PP_CAT (result_of_it_,BOOST_FUSION_FOLD_NAME)<SeqSize,It,State,F>>::type BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)
```

AST с фрагментами · строки 170–187

```
172 Возвращает BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)< typename result_of::BOOST_FUSION_FOLD_IMPL_NEXT_IT_FUNCTION<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, BOOST_FUSION_FOLD_IMPL_INVOKE_IT_META_TRANSFORM(It const) ) > , F >( mpl::int_<SeqSize-1>() , fusion::BOOST_FUSION_FOLD_IMPL_NEXT_IT_FUNCTION(it) , f(state, BOOST_FUSION_FOLD_IMPL_INVOKE_IT_TRANSFORM(it)) , f )
```

<a id="sym-1640695"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 192 · function

```
meta:struct BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)
```

Границы Ctags · строки 192–193

```
193 Пустое тело функции.
```

<a id="sym-1640696"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 196 · function

```
meta:struct BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)
```

Границы Ctags · строки 196–205

```
205 Пустое тело функции.
```

<a id="sym-1640697"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 209 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::detail::BOOST_PP_CAT(result_of_,BOOST_FUSION_FOLD_NAME)
```

Границы Ctags с фрагментами · строки 209–226

```
212 Возвращает BOOST_PP_CAT(it_,BOOST_FUSION_FOLD_NAME)< BOOST_FUSION_FOLD_IMPL_FIRST_IT_META_TRANSFORM( typename result_of::BOOST_FUSION_FOLD_IMPL_FIRST_IT_FUNCTION<Seq>::type ) , add_reference<State> , F >( typename result_of::size<Seq>::type() , BOOST_FUSION_FOLD_IMPL_FIRST_IT_TRANSFORM( fusion::BOOST_FUSION_FOLD_IMPL_FIRST_IT_FUNCTION(seq) ) , state , f )
```

<a id="sym-1640698"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 244 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::BOOST_FUSION_FOLD_NAME<Seq,State const,F>::type BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME(Seq & seq,State const & state,F f)
```

AST · строки 244–247

```
246 Возвращает detail::BOOST_FUSION_FOLD_NAME<Seq, State const, F>(seq, state, f)
```

<a id="sym-1640699"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 256 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::BOOST_FUSION_FOLD_NAME<Seq const,State const,F>::type BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME(Seq const & seq,State const & state,F f)
```

AST · строки 256–259

```
258 Возвращает detail::BOOST_FUSION_FOLD_NAME<Seq const, State const, F>(seq, state, f)
```

<a id="sym-1640700"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 268 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::BOOST_FUSION_FOLD_NAME<Seq,State,F>::type BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME(Seq & seq,State & state,F f)
```

AST · строки 268–271

```
270 Возвращает detail::BOOST_FUSION_FOLD_NAME<Seq, State, F>(seq, state, f)
```

<a id="sym-1640701"></a>

## BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/fold.hpp, строка 280 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::BOOST_FUSION_FOLD_NAME<Seq const,State,F>::type BOOST_FUSION_FOLD_IMPL_ENABLER::fusion::BOOST_FUSION_FOLD_NAME(Seq const & seq,State & state,F f)
```

AST · строки 280–283

```
282 Возвращает detail::BOOST_FUSION_FOLD_NAME<Seq const, State, F>(seq, state, f)
```

<a id="sym-1640702"></a>

## boost::fusion::detail::for_each_linear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 26 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_linear(First const &,Last const &,F const &,mpl::true_)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1640703"></a>

## boost::fusion::detail::for_each_linear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_linear(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 33–38

```
35 Вызывает f(*first)
36 Вызывает detail::for_each_linear(fusion::next(first), last, f, result_of::equal_to<typename result_of::next<First>::type, Last>())
```

<a id="sym-1640704"></a>

## boost::fusion::detail::for_each_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 44 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_dispatch(Sequence & seq,F & f,Tag)
```

AST · строки 44–53

```
46 Вызывает detail::for_each_linear( fusion::begin(seq) , fusion::end(seq) , f , result_of::equal_to< typename result_of::begin<Sequence>::type , typename result_of::end<Sequence>::type>())
```

<a id="sym-1640705"></a>

## boost::fusion::detail::for_each_unrolled::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 60 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_unrolled::call(I0 const & i0,F & f)
```

AST · строки 60–73

```
62 Вызывает f(*i0)
63 Операция — typedef typename result_of::next<I0>::type I1;
64 Объявляет — I1 i1(fusion::next(i0));
65 Вызывает f(*i1)
66 Операция — typedef typename result_of::next<I1>::type I2;
67 Объявляет — I2 i2(fusion::next(i1));
68 Вызывает f(*i2)
69 Операция — typedef typename result_of::next<I2>::type I3;
70 Объявляет — I3 i3(fusion::next(i2));
71 Вызывает f(*i3)
72 Вызывает for_each_unrolled<N-4>::call(fusion::next(i3), f)
```

<a id="sym-1640706"></a>

## boost::fusion::detail::for_each_unrolled::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 81 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_unrolled::call(I0 const & i0,F & f)
```

AST · строки 81–90

```
83 Вызывает f(*i0)
84 Операция — typedef typename result_of::next<I0>::type I1;
85 Объявляет — I1 i1(fusion::next(i0));
86 Вызывает f(*i1)
87 Операция — typedef typename result_of::next<I1>::type I2;
88 Объявляет — I2 i2(fusion::next(i1));
89 Вызывает f(*i2)
```

<a id="sym-1640707"></a>

## boost::fusion::detail::for_each_unrolled::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 98 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_unrolled::call(I0 const & i0,F & f)
```

AST · строки 98–104

```
100 Вызывает f(*i0)
101 Операция — typedef typename result_of::next<I0>::type I1;
102 Объявляет — I1 i1(fusion::next(i0));
103 Вызывает f(*i1)
```

<a id="sym-1640708"></a>

## boost::fusion::detail::for_each_unrolled::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 112 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_unrolled::call(I0 const & i0,F & f)
```

Передаёт управление f с аргументами *i0. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает f(*i0)
```

<a id="sym-1640709"></a>

## boost::fusion::detail::for_each_unrolled::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 123 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_unrolled::call(It const &,F const &)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1640710"></a>

## boost::fusion::detail::for_each_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 131 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each_dispatch(Sequence & seq,F & f,random_access_traversal_tag)
```

AST · строки 131–136

```
133 Операция — typedef typename result_of::begin<Sequence>::type begin;
134 Операция — typedef typename result_of::end<Sequence>::type end;
135 Вызывает for_each_unrolled<result_of::distance<begin, end>::type::value>::call(fusion::begin(seq), f)
```

<a id="sym-1640711"></a>

## boost::fusion::detail::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/for_each.hpp, строка 141 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each(Sequence & seq,F & f,mpl::false_)
```

AST с фрагментами · строки 141–144

```
143 Фрагмент с неоднозначным синтаксисом — detail::for_each_dispatch(seq, f, typename traits::category_of<Sequence>::type())
143 Операция — ;
```

<a id="sym-1640712"></a>

## boost::fusion::detail::it_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 74 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_it_fold<0,It,State,F>::type boost::fusion::detail::it_fold(mpl::int_<0>,It const &,typename State::type state,F &)
```

AST · строки 74–77

```
76 Возвращает state
```

<a id="sym-1640713"></a>

## boost::fusion::detail::it_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 89 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if_c<SeqSize!=0,result_of_it_fold<SeqSize,It,State,F>>::type boost::fusion::detail::it_fold(mpl::int_<SeqSize>,It const & it,typename State::type state,F & f)
```

AST · строки 89–106

```
91 Возвращает it_fold< typename result_of::next<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, typename fusion::result_of::deref<It const>::type ) > , F >( mpl::int_<SeqSize-1>() , fusion::next(it) , f(state, fusion::deref(it)) , f )
```

<a id="sym-1640714"></a>

## boost::fusion::detail::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 124 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_fold<Seq,State,F>::type boost::fusion::detail::fold(Seq & seq,State & state,F & f)
```

AST с фрагментами · строки 124–136

```
126 Возвращает it_fold< typename result_of::begin<Seq>::type , add_reference<State> , F >( typename result_of::size<Seq>::type() , fusion::begin(seq) , state , f )
```

<a id="sym-1640715"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 152 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq,State const,F>::type boost::fusion::fold(Seq & seq,State const & state,F f)
```

AST · строки 152–155

```
154 Возвращает detail::fold<Seq, State const, F>(seq, state, f)
```

<a id="sym-1640716"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 163 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq const,State const,F>::type boost::fusion::fold(Seq const & seq,State const & state,F f)
```

AST · строки 163–166

```
165 Возвращает detail::fold<Seq const, State const, F>(seq, state, f)
```

<a id="sym-1640717"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 174 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq,State,F>::type boost::fusion::fold(Seq & seq,State & state,F f)
```

AST · строки 174–177

```
176 Возвращает detail::fold<Seq, State, F>(seq, state, f)
```

<a id="sym-1640718"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/fold.hpp, строка 185 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq const,State,F>::type boost::fusion::fold(Seq const & seq,State & state,F f)
```

AST · строки 185–188

```
187 Возвращает detail::fold<Seq const, State, F>(seq, state, f)
```

<a id="sym-1640719"></a>

## boost::fusion::detail::it_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 73 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_it_iter_fold<0,It,State,F>::type boost::fusion::detail::it_iter_fold(mpl::int_<0>,It const &,typename State::type state,F &)
```

AST · строки 73–76

```
75 Возвращает state
```

<a id="sym-1640720"></a>

## boost::fusion::detail::it_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 88 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if_c<SeqSize!=0,result_of_it_iter_fold<SeqSize,It,State,F>>::type boost::fusion::detail::it_iter_fold(mpl::int_<SeqSize>,It const & it,typename State::type state,F & f)
```

AST · строки 88–105

```
90 Возвращает it_iter_fold< typename result_of::next<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, It const& ) > , F >( mpl::int_<SeqSize-1>() , fusion::next(it) , f(state, it) , f )
```

<a id="sym-1640721"></a>

## boost::fusion::detail::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 123 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_iter_fold<Seq,State,F>::type boost::fusion::detail::iter_fold(Seq & seq,State & state,F & f)
```

AST с фрагментами · строки 123–135

```
125 Возвращает it_iter_fold< typename result_of::begin<Seq>::type , add_reference<State> , F >( typename result_of::size<Seq>::type() , fusion::begin(seq) , state , f )
```

<a id="sym-1640722"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 151 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq,State const,F>::type boost::fusion::iter_fold(Seq & seq,State const & state,F f)
```

AST · строки 151–154

```
153 Возвращает detail::iter_fold<Seq, State const, F>(seq, state, f)
```

<a id="sym-1640723"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 162 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq const,State const,F>::type boost::fusion::iter_fold(Seq const & seq,State const & state,F f)
```

AST · строки 162–165

```
164 Возвращает detail::iter_fold<Seq const, State const, F>(seq, state, f)
```

<a id="sym-1640724"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 173 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq,State,F>::type boost::fusion::iter_fold(Seq & seq,State & state,F f)
```

AST · строки 173–176

```
175 Возвращает detail::iter_fold<Seq, State, F>(seq, state, f)
```

<a id="sym-1640725"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/iter_fold.hpp, строка 184 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq const,State,F>::type boost::fusion::iter_fold(Seq const & seq,State & state,F f)
```

AST · строки 184–187

```
186 Возвращает detail::iter_fold<Seq const, State, F>(seq, state, f)
```

<a id="sym-1640726"></a>

## boost::fusion::detail::it_reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 73 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_it_reverse_fold<0,It,State,F>::type boost::fusion::detail::it_reverse_fold(mpl::int_<0>,It const &,typename State::type state,F &)
```

AST · строки 73–76

```
75 Возвращает state
```

<a id="sym-1640727"></a>

## boost::fusion::detail::it_reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 88 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if_c<SeqSize!=0,result_of_it_reverse_fold<SeqSize,It,State,F>>::type boost::fusion::detail::it_reverse_fold(mpl::int_<SeqSize>,It const & it,typename State::type state,F & f)
```

AST · строки 88–105

```
90 Возвращает it_reverse_fold< typename result_of::prior<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, typename fusion::result_of::deref<It const>::type ) > , F >( mpl::int_<SeqSize-1>() , fusion::prior(it) , f(state, fusion::deref(it)) , f )
```

<a id="sym-1640728"></a>

## boost::fusion::detail::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 123 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_reverse_fold<Seq,State,F>::type boost::fusion::detail::reverse_fold(Seq & seq,State & state,F & f)
```

AST с фрагментами · строки 123–135

```
125 Возвращает it_reverse_fold< typename fusion::result_of::prior< typename result_of::end<Seq>::type >::type , add_reference<State> , F >( typename result_of::size<Seq>::type() , fusion::prior( fusion::end(seq) ) , state , f )
```

<a id="sym-1640729"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 151 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq,State const,F>::type boost::fusion::reverse_fold(Seq & seq,State const & state,F f)
```

AST · строки 151–154

```
153 Возвращает detail::reverse_fold<Seq, State const, F>(seq, state, f)
```

<a id="sym-1640730"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 162 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq const,State const,F>::type boost::fusion::reverse_fold(Seq const & seq,State const & state,F f)
```

AST · строки 162–165

```
164 Возвращает detail::reverse_fold<Seq const, State const, F>(seq, state, f)
```

<a id="sym-1640731"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 173 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq,State,F>::type boost::fusion::reverse_fold(Seq & seq,State & state,F f)
```

AST · строки 173–176

```
175 Возвращает detail::reverse_fold<Seq, State, F>(seq, state, f)
```

<a id="sym-1640732"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_fold.hpp, строка 184 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq const,State,F>::type boost::fusion::reverse_fold(Seq const & seq,State & state,F f)
```

AST · строки 184–187

```
186 Возвращает detail::reverse_fold<Seq const, State, F>(seq, state, f)
```

<a id="sym-1640733"></a>

## boost::fusion::detail::it_reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 73 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_it_reverse_iter_fold<0,It,State,F>::type boost::fusion::detail::it_reverse_iter_fold(mpl::int_<0>,It const &,typename State::type state,F &)
```

AST · строки 73–76

```
75 Возвращает state
```

<a id="sym-1640734"></a>

## boost::fusion::detail::it_reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 88 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if_c<SeqSize!=0,result_of_it_reverse_iter_fold<SeqSize,It,State,F>>::type boost::fusion::detail::it_reverse_iter_fold(mpl::int_<SeqSize>,It const & it,typename State::type state,F & f)
```

AST · строки 88–105

```
90 Возвращает it_reverse_iter_fold< typename result_of::prior<It>::type , boost::result_of< F( typename add_reference<typename State::type>::type, It const& ) > , F >( mpl::int_<SeqSize-1>() , fusion::prior(it) , f(state, it) , f )
```

<a id="sym-1640735"></a>

## boost::fusion::detail::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 123 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of_reverse_iter_fold<Seq,State,F>::type boost::fusion::detail::reverse_iter_fold(Seq & seq,State & state,F & f)
```

AST с фрагментами · строки 123–135

```
125 Возвращает it_reverse_iter_fold< typename fusion::result_of::prior< typename result_of::end<Seq>::type >::type , add_reference<State> , F >( typename result_of::size<Seq>::type() , fusion::prior( fusion::end(seq) ) , state , f )
```

<a id="sym-1640736"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 151 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq,State const,F>::type boost::fusion::reverse_iter_fold(Seq & seq,State const & state,F f)
```

AST · строки 151–154

```
153 Возвращает detail::reverse_iter_fold<Seq, State const, F>(seq, state, f)
```

<a id="sym-1640737"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 162 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq const,State const,F>::type boost::fusion::reverse_iter_fold(Seq const & seq,State const & state,F f)
```

AST · строки 162–165

```
164 Возвращает detail::reverse_iter_fold<Seq const, State const, F>(seq, state, f)
```

<a id="sym-1640738"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 173 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq,State,F>::type boost::fusion::reverse_iter_fold(Seq & seq,State & state,F f)
```

AST · строки 173–176

```
175 Возвращает detail::reverse_iter_fold<Seq, State, F>(seq, state, f)
```

<a id="sym-1640739"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/preprocessed/reverse_iter_fold.hpp, строка 184 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq const,State,F>::type boost::fusion::reverse_iter_fold(Seq const & seq,State & state,F f)
```

AST · строки 184–187

```
186 Возвращает detail::reverse_iter_fold<Seq const, State, F>(seq, state, f)
```

<a id="sym-1640740"></a>

## boost::fusion::detail::segmented_fold_fun::segmented_fold_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_fold.hpp, строка 25 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::detail::segmented_fold_fun::segmented_fold_fun(Fun const & f)
```

AST · строки 25–27

```
26 Инициализирует — : fun(f)
27 Пустое тело функции.
```

<a id="sym-1640741"></a>

## boost::fusion::detail::segmented_fold_fun::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_fold.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_fold_fun::apply::call(Sequence & seq,State const & state,Context const &,segmented_fold_fun const & fun)
```

Возвращает результат fusion::fold с аргументами seq, state, fun.fun. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает fusion::fold(seq, state, fun.fun)
```

<a id="sym-1640742"></a>

## boost::fusion::detail::result_of_fold::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_fold.hpp, строка 64 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::result_of_fold::call(Sequence & seq,State & state,Fun & fun)
```

AST · строки 64–67

```
66 Возвращает fusion::segmented_fold_until(seq, state, segmented_fold_fun<Fun>(fun))
```

<a id="sym-1640743"></a>

## boost::fusion::detail::segmented_for_each_fun::segmented_for_each_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_for_each.hpp, строка 27 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::detail::segmented_for_each_fun::segmented_for_each_fun(Fun & f)
```

AST · строки 27–29

```
28 Инициализирует — : fun(f)
29 Пустое тело функции.
```

<a id="sym-1640744"></a>

## boost::fusion::detail::segmented_for_each_fun::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_for_each.hpp, строка 40 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_for_each_fun::apply::call(Sequence & seq,State const &,Context const &,segmented_for_each_fun const & fun)
```

AST · строки 40–44

```
42 Вызывает fusion::for_each(seq, fun.fun)
43 Возвращает void_()
```

<a id="sym-1640745"></a>

## boost::fusion::detail::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/detail/segmented_for_each.hpp, строка 51 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED void boost::fusion::detail::for_each(Sequence & seq,F & f,mpl::true_)
```

AST · строки 51–54

```
53 Вызывает fusion::segmented_fold_until(seq, void_(), segmented_for_each_fun<F>(f))
```

<a id="sym-1640746"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/fold_fwd.hpp, строка 26 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq,State const,F>::type boost::fusion::fold(Seq & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640715)

<a id="sym-1640747"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/fold_fwd.hpp, строка 35 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq const,State const,F>::type boost::fusion::fold(Seq const & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640716)

<a id="sym-1640748"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/fold_fwd.hpp, строка 44 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq,State,F>::type boost::fusion::fold(Seq & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640717)

<a id="sym-1640749"></a>

## boost::fusion::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/fold_fwd.hpp, строка 53 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::fold<Seq const,State,F>::type boost::fusion::fold(Seq const & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640718)

<a id="sym-1640750"></a>

## boost::fusion::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/for_each.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>>::type boost::fusion::for_each(Sequence & seq,F f)
```

AST с фрагментами · строки 33–36

```
35 Фрагмент с неоднозначным синтаксисом — detail::for_each(seq, f, typename traits::is_segmented<Sequence>::type())
35 Операция — ;
```

<a id="sym-1640751"></a>

## boost::fusion::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/for_each.hpp, строка 41 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>>::type boost::fusion::for_each(Sequence const & seq,F f)
```

AST с фрагментами · строки 41–44

```
43 Фрагмент с неоднозначным синтаксисом — detail::for_each(seq, f, typename traits::is_segmented<Sequence>::type())
43 Операция — ;
```

<a id="sym-1640752"></a>

## boost::fusion::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/for_each_fwd.hpp, строка 26 · prototype

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>>::type boost::fusion::for_each(Sequence & seq,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640750)

<a id="sym-1640753"></a>

## boost::fusion::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/for_each_fwd.hpp, строка 31 · prototype

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>>::type boost::fusion::for_each(Sequence const & seq,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640751)

<a id="sym-1640754"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/iter_fold_fwd.hpp, строка 26 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq,State const,F>::type boost::fusion::iter_fold(Seq & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640722)

<a id="sym-1640755"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/iter_fold_fwd.hpp, строка 35 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq const,State const,F>::type boost::fusion::iter_fold(Seq const & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640723)

<a id="sym-1640756"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/iter_fold_fwd.hpp, строка 44 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq,State,F>::type boost::fusion::iter_fold(Seq & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640724)

<a id="sym-1640757"></a>

## boost::fusion::iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/iter_fold_fwd.hpp, строка 53 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::iter_fold<Seq const,State,F>::type boost::fusion::iter_fold(Seq const & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640725)

<a id="sym-1640758"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_fold_fwd.hpp, строка 26 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq,State const,F>::type boost::fusion::reverse_fold(Seq & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640729)

<a id="sym-1640759"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_fold_fwd.hpp, строка 35 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq const,State const,F>::type boost::fusion::reverse_fold(Seq const & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640730)

<a id="sym-1640760"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_fold_fwd.hpp, строка 44 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq,State,F>::type boost::fusion::reverse_fold(Seq & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640731)

<a id="sym-1640761"></a>

## boost::fusion::reverse_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_fold_fwd.hpp, строка 53 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_fold<Seq const,State,F>::type boost::fusion::reverse_fold(Seq const & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640732)

<a id="sym-1640762"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_iter_fold_fwd.hpp, строка 26 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq,State const,F>::type boost::fusion::reverse_iter_fold(Seq & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640736)

<a id="sym-1640763"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_iter_fold_fwd.hpp, строка 35 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq const,State const,F>::type boost::fusion::reverse_iter_fold(Seq const & seq,State const & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640737)

<a id="sym-1640764"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_iter_fold_fwd.hpp, строка 44 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq,State,F>::type boost::fusion::reverse_iter_fold(Seq & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640738)

<a id="sym-1640765"></a>

## boost::fusion::reverse_iter_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/iteration/reverse_iter_fold_fwd.hpp, строка 53 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::reverse_iter_fold<Seq const,State,F>::type boost::fusion::reverse_iter_fold(Seq const & seq,State & state,F f)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640739)

<a id="sym-1640766"></a>

## boost::fusion::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/all.hpp, строка 29 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::all(Sequence const & seq,F f)
```

AST с фрагментами · строки 29–32

```
31 Возвращает detail::all(seq, f, typename traits::category_of<Sequence>::type())
```

<a id="sym-1640767"></a>

## boost::fusion::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/any.hpp, строка 30 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::any(Sequence const & seq,F f)
```

AST с фрагментами · строки 30–33

```
32 Возвращает detail::any(seq, f, typename traits::category_of<Sequence>::type())
```

<a id="sym-1640768"></a>

## boost::fusion::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/count.hpp, строка 35 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>,int>::type boost::fusion::count(Sequence const & seq,T const & x)
```

AST · строки 35–39

```
37 Объявляет — detail::count_compare<T> f(x);
38 Возвращает fusion::count_if(seq, f)
```

<a id="sym-1640769"></a>

## boost::fusion::count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/count_if.hpp, строка 35 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename enable_if<traits::is_sequence<Sequence>,int>::type boost::fusion::count_if(Sequence const & seq,F f)
```

AST с фрагментами · строки 35–39

```
37 Возвращает detail::count_if( seq, f, typename traits::category_of<Sequence>::type())
```

<a id="sym-1640770"></a>

## boost::fusion::detail::linear_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 26 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::linear_all(First const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-1640771"></a>

## boost::fusion::detail::linear_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 34 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::linear_all(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 34–43

```
36 Объявляет — typename result_of::deref<First>::type x = *first;
37 Возвращает f(x) && detail::linear_all( fusion::next(first) , last , f , result_of::equal_to<typename result_of::next<First>::type, Last>())
```

<a id="sym-1640772"></a>

## boost::fusion::detail::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 48 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::all(Sequence const & seq,F f,Tag)
```

AST · строки 48–57

```
50 Возвращает detail::linear_all( fusion::begin(seq) , fusion::end(seq) , f , result_of::equal_to< typename result_of::begin<Sequence>::type , typename result_of::end<Sequence>::type>())
```

<a id="sym-1640773"></a>

## boost::fusion::detail::unrolled_all::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 64 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_all::call(It const & it,F f)
```

AST · строки 64–72

```
66 Возвращает f(*it) && f(*fusion::advance_c<1>(it))&& f(*fusion::advance_c<2>(it)) && f(*fusion::advance_c<3>(it)) && detail::unrolled_all<N-4>::call(fusion::advance_c<4>(it), f)
```

<a id="sym-1640774"></a>

## boost::fusion::detail::unrolled_all::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 80 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_all::call(It const & it,F f)
```

AST · строки 80–86

```
82 Возвращает f(*it) && f(*fusion::advance_c<1>(it)) && f(*fusion::advance_c<2>(it))
```

<a id="sym-1640775"></a>

## boost::fusion::detail::unrolled_all::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 94 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_all::call(It const & it,F f)
```

AST · строки 94–99

```
96 Возвращает f(*it) && f(*fusion::advance_c<1>(it))
```

<a id="sym-1640776"></a>

## boost::fusion::detail::unrolled_all::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 107 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_all::call(It const & it,F f)
```

Возвращает результат f с аргументами *it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает f(*it)
```

<a id="sym-1640777"></a>

## boost::fusion::detail::unrolled_all::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 118 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_all::call(It const &,F)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-1640778"></a>

## boost::fusion::detail::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/all.hpp, строка 127 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::all(Sequence const & seq,F f,random_access_traversal_tag)
```

AST · строки 127–133

```
129 Операция — typedef typename result_of::begin<Sequence>::type begin;
130 Операция — typedef typename result_of::end<Sequence>::type end;
131 Возвращает detail::unrolled_all<result_of::distance<begin, end>::type::value>::call( fusion::begin(seq), f)
```

<a id="sym-1640779"></a>

## boost::fusion::detail::linear_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 29 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::linear_any(First const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1640780"></a>

## boost::fusion::detail::linear_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 37 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::linear_any(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 37–46

```
39 Объявляет — typename result_of::deref<First>::type x = *first;
40 Возвращает f(x) || detail::linear_any( fusion::next(first) , last , f , result_of::equal_to<typename result_of::next<First>::type, Last>())
```

<a id="sym-1640781"></a>

## boost::fusion::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 51 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::any(Sequence const & seq,F f,Tag)
```

AST · строки 51–60

```
53 Возвращает detail::linear_any( fusion::begin(seq) , fusion::end(seq) , f , result_of::equal_to< typename result_of::begin<Sequence>::type , typename result_of::end<Sequence>::type>())
```

<a id="sym-1640782"></a>

## boost::fusion::detail::unrolled_any::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 67 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_any::call(It const & it,F f)
```

AST · строки 67–75

```
69 Возвращает f(*it) || f(*fusion::advance_c<1>(it))|| f(*fusion::advance_c<2>(it)) || f(*fusion::advance_c<3>(it)) || detail::unrolled_any<N-4>::call(fusion::advance_c<4>(it), f)
```

<a id="sym-1640783"></a>

## boost::fusion::detail::unrolled_any::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 83 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_any::call(It const & it,F f)
```

AST · строки 83–89

```
85 Возвращает f(*it) || f(*fusion::advance_c<1>(it)) || f(*fusion::advance_c<2>(it))
```

<a id="sym-1640784"></a>

## boost::fusion::detail::unrolled_any::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 97 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_any::call(It const & it,F f)
```

AST · строки 97–102

```
99 Возвращает f(*it) || f(*fusion::advance_c<1>(it))
```

<a id="sym-1640785"></a>

## boost::fusion::detail::unrolled_any::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 110 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_any::call(It const & it,F f)
```

Возвращает результат f с аргументами *it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает f(*it)
```

<a id="sym-1640786"></a>

## boost::fusion::detail::unrolled_any::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 121 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::unrolled_any::call(It const &,F)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-1640787"></a>

## boost::fusion::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/any.hpp, строка 130 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::any(Sequence const & seq,F f,random_access_traversal_tag)
```

AST · строки 130–136

```
132 Операция — typedef typename result_of::begin<Sequence>::type begin;
133 Операция — typedef typename result_of::end<Sequence>::type end;
134 Возвращает detail::unrolled_any<result_of::distance<begin, end>::type::value>::call( fusion::begin(seq), f)
```

<a id="sym-1640788"></a>

## boost::fusion::detail::compare_convertible::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count.hpp, строка 33 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::compare_convertible::call(T1 const & x,T2 const & y)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 33–36

```
35 Возвращает x == y
```

<a id="sym-1640789"></a>

## boost::fusion::detail::compare_convertible::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count.hpp, строка 46 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::compare_convertible::call(T1 const &,T2 const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1640790"></a>

## boost::fusion::detail::count_compare::count_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count.hpp, строка 57 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::detail::count_compare::count_compare(param in_x)
```

AST · строки 57–58

```
58 Инициализирует — : x(in_x)
58 Пустое тело функции.
```

<a id="sym-1640791"></a>

## boost::fusion::detail::count_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count.hpp, строка 63 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::detail::count_compare::operator ()(T2 const & y) const
```

AST · строки 63–72

```
65 Возвращает compare_convertible< mpl::or_< is_convertible<T1, T2> , is_convertible<T2, T1> >::value >::call(x, y)
```

<a id="sym-1640792"></a>

## boost::fusion::detail::linear_count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 29 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::linear_count_if(First const &,Last const &,F const &,mpl::true_)
```

AST · строки 29–32

```
31 Возвращает 0
```

<a id="sym-1640793"></a>

## boost::fusion::detail::linear_count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 37 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::linear_count_if(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 37–48

```
39 Объявляет — int n = detail::linear_count_if( fusion::next(first) , last , f , result_of::equal_to<typename result_of::next<First>::type, Last>());
45 Если (f(*first))
46   Операция — ++n
47 Возвращает n
```

<a id="sym-1640794"></a>

## boost::fusion::detail::count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 53 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::count_if(Sequence const & seq,F f,Tag)
```

AST · строки 53–62

```
55 Возвращает detail::linear_count_if( fusion::begin(seq) , fusion::end(seq) , f , result_of::equal_to< typename result_of::begin<Sequence>::type , typename result_of::end<Sequence>::type>())
```

<a id="sym-1640795"></a>

## boost::fusion::detail::unrolled_count_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 69 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::unrolled_count_if::call(I0 const & i0,F f)
```

AST · строки 69–92

```
71 Объявляет — int ct = unrolled_count_if<n-4>:: call(fusion::advance_c<4>(i0), f);
73 Если (f(*i0))
74   Операция — ++ct
76 Операция — typedef typename result_of::next<I0>::type I1;
77 Объявляет — I1 i1(fusion::next(i0));
78 Если (f(*i1))
79   Операция — ++ct
81 Операция — typedef typename result_of::next<I1>::type I2;
82 Объявляет — I2 i2(fusion::next(i1));
83 Если (f(*i2))
84   Операция — ++ct
86 Операция — typedef typename result_of::next<I2>::type I3;
87 Объявляет — I3 i3(fusion::next(i2));
88 Если (f(*i3))
89   Операция — ++ct
91 Возвращает ct
```

<a id="sym-1640796"></a>

## boost::fusion::detail::unrolled_count_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 100 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::unrolled_count_if::call(I0 const & i0,F f)
```

AST · строки 100–117

```
102 Объявляет — int ct = 0;
103 Если (f(*i0))
104   Операция — ++ct
106 Операция — typedef typename result_of::next<I0>::type I1;
107 Объявляет — I1 i1(fusion::next(i0));
108 Если (f(*i1))
109   Операция — ++ct
111 Операция — typedef typename result_of::next<I1>::type I2;
112 Объявляет — I2 i2(fusion::next(i1));
113 Если (f(*i2))
114   Операция — ++ct
116 Возвращает ct
```

<a id="sym-1640797"></a>

## boost::fusion::detail::unrolled_count_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 125 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::unrolled_count_if::call(I0 const & i0,F f)
```

AST · строки 125–138

```
127 Объявляет — int ct = 0;
129 Если (f(*i0))
130   Операция — ++ct
132 Операция — typedef typename result_of::next<I0>::type I1;
133 Объявляет — I1 i1(fusion::next(i0));
134 Если (f(*i1))
135   Операция — ++ct
137 Возвращает ct
```

<a id="sym-1640798"></a>

## boost::fusion::detail::unrolled_count_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 146 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::unrolled_count_if::call(I0 const & i0,F f)
```

AST · строки 146–152

```
148 Объявляет — int ct = 0;
149 Если (f(*i0))
150   Операция — ++ct
151 Возвращает ct
```

<a id="sym-1640799"></a>

## boost::fusion::detail::unrolled_count_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 161 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::unrolled_count_if::call(I0 const &,F)
```

AST · строки 161–164

```
163 Возвращает 0
```

<a id="sym-1640800"></a>

## boost::fusion::detail::count_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/count_if.hpp, строка 170 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED int boost::fusion::detail::count_if(Sequence const & seq,F f,random_access_traversal_tag)
```

AST · строки 170–176

```
172 Операция — typedef typename result_of::begin<Sequence>::type begin;
173 Операция — typedef typename result_of::end<Sequence>::type end;
174 Возвращает detail::unrolled_count_if<result_of::distance<begin, end>::type::value>:: call(fusion::begin(seq), f)
```

<a id="sym-1640801"></a>

## boost::fusion::detail::apply_filter::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 34 · prototype

```
boost::fusion::detail::apply_filter::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640802"></a>

## boost::fusion::detail::apply_offset_filter::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 90 · prototype

```
boost::fusion::detail::apply_offset_filter::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1640803"></a>

## boost::fusion::detail::static_find_if::recursive_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 188 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::static_find_if::recursive_call(Iterator const & iter,mpl::true_)
```

AST · строки 188–191

```
190 Возвращает iter
```

<a id="sym-1640804"></a>

## boost::fusion::detail::static_find_if::recursive_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 196 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::static_find_if::recursive_call(Iterator const & iter,mpl::false_)
```

AST · строки 196–199

```
198 Возвращает recursive_call(fusion::next(iter))
```

<a id="sym-1640805"></a>

## boost::fusion::detail::static_find_if::recursive_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 204 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::static_find_if::recursive_call(Iterator const & iter)
```

AST · строки 204–208

```
206 Операция — typedef result_of::equal_to<Iterator, type> found;
207 Возвращает recursive_call(iter, found())
```

<a id="sym-1640806"></a>

## boost::fusion::detail::static_find_if::iter_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 213 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename boost::disable_if<traits::is_random_access<Iterator>,type>::type boost::fusion::detail::static_find_if::iter_call(Iterator const & iter)
```

Возвращает результат recursive_call с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает recursive_call(iter)
```

<a id="sym-1640807"></a>

## boost::fusion::detail::static_find_if::iter_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 221 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename boost::enable_if<traits::is_random_access<Iterator>,type>::type boost::fusion::detail::static_find_if::iter_call(Iterator const & iter)
```

AST · строки 221–225

```
223 Операция — typedef typename result_of::distance<Iterator, type>::type N;
224 Возвращает fusion::advance<N>(iter)
```

<a id="sym-1640808"></a>

## boost::fusion::detail::static_find_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/find_if.hpp, строка 230 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::static_find_if::call(Sequence & seq)
```

AST · строки 230–233

```
232 Возвращает iter_call(fusion::begin(seq))
```

<a id="sym-1640809"></a>

## boost::fusion::detail::segmented_find_fun::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find.hpp, строка 49 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_fun::apply::call(Sequence & seq,State const & state,Context const & context,segmented_find_fun)
```

AST · строки 49–52

```
51 Возвращает call_impl(seq, state, context, continue_type())
```

<a id="sym-1640810"></a>

## boost::fusion::detail::segmented_find_fun::apply::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find.hpp, строка 55 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_fun::apply::call_impl(Sequence &,State const & state,Context const &,mpl::true_)
```

AST · строки 55–58

```
57 Возвращает state
```

<a id="sym-1640811"></a>

## boost::fusion::detail::segmented_find_fun::apply::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find.hpp, строка 61 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_fun::apply::call_impl(Sequence & seq,State const &,Context const & context,mpl::false_)
```

AST · строки 61–64

```
63 Возвращает fusion::make_segmented_iterator(fusion::find<T>(seq), context)
```

<a id="sym-1640812"></a>

## boost::fusion::detail::result_of_segmented_find::filter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find.hpp, строка 82 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::result_of_segmented_find::filter::call(Sequence & seq)
```

AST · строки 82–88

```
84 Возвращает fusion::segmented_fold_until( seq , fusion::end(seq) , detail::segmented_find_fun<T>())
```

<a id="sym-1640813"></a>

## boost::fusion::detail::segmented_find_if_fun::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find_if.hpp, строка 49 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_if_fun::apply::call(Sequence & seq,State const & state,Context const & context,segmented_find_if_fun)
```

AST · строки 49–52

```
51 Возвращает call_impl(seq, state, context, continue_type())
```

<a id="sym-1640814"></a>

## boost::fusion::detail::segmented_find_if_fun::apply::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find_if.hpp, строка 55 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_if_fun::apply::call_impl(Sequence &,State const & state,Context const &,mpl::true_)
```

AST · строки 55–58

```
57 Возвращает state
```

<a id="sym-1640815"></a>

## boost::fusion::detail::segmented_find_if_fun::apply::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find_if.hpp, строка 61 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::segmented_find_if_fun::apply::call_impl(Sequence & seq,State const &,Context const & context,mpl::false_)
```

AST · строки 61–64

```
63 Возвращает fusion::make_segmented_iterator(fusion::find_if<Pred>(seq), context)
```

<a id="sym-1640816"></a>

## boost::fusion::detail::result_of_segmented_find_if::filter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/detail/segmented_find_if.hpp, строка 82 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::detail::result_of_segmented_find_if::filter::call(Sequence & seq)
```

AST · строки 82–88

```
84 Возвращает fusion::segmented_fold_until( seq , fusion::end(seq) , segmented_find_if_fun<Pred>())
```

<a id="sym-1640817"></a>

## boost::fusion::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find.hpp, строка 56 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_disable_if<is_const<Sequence>,result_of::find<Sequence,T>>::type const boost::fusion::find(Sequence & seq)
```

AST · строки 56–60

```
58 Операция — typedef typename result_of::find<Sequence, T>::filter filter;
59 Возвращает filter::call(seq)
```

<a id="sym-1640818"></a>

## boost::fusion::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find.hpp, строка 65 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::find<Sequence const,T>::type const boost::fusion::find(Sequence const & seq)
```

AST · строки 65–69

```
67 Операция — typedef typename result_of::find<Sequence const, T>::filter filter;
68 Возвращает filter::call(seq)
```

<a id="sym-1640819"></a>

## boost::fusion::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_fwd.hpp, строка 29 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_disable_if<is_const<Sequence>,result_of::find<Sequence,T>>::type const boost::fusion::find(Sequence & seq)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640817)

<a id="sym-1640820"></a>

## boost::fusion::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_fwd.hpp, строка 34 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::find<Sequence const,T>::type const boost::fusion::find(Sequence const & seq)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640818)

<a id="sym-1640821"></a>

## boost::fusion::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_if.hpp, строка 51 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_disable_if<is_const<Sequence>,result_of::find_if<Sequence,Pred>>::type boost::fusion::find_if(Sequence & seq)
```

AST · строки 51–55

```
53 Операция — typedef typename result_of::find_if<Sequence, Pred>::filter filter;
54 Возвращает filter::call(seq)
```

<a id="sym-1640822"></a>

## boost::fusion::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_if.hpp, строка 60 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::find_if<Sequence const,Pred>::type const boost::fusion::find_if(Sequence const & seq)
```

AST · строки 60–64

```
62 Операция — typedef typename result_of::find_if<Sequence const, Pred>::filter filter;
63 Возвращает filter::call(seq)
```

<a id="sym-1640823"></a>

## boost::fusion::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_if_fwd.hpp, строка 30 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_disable_if<is_const<Sequence>,result_of::find_if<Sequence,Pred>>::type boost::fusion::find_if(Sequence & seq)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640821)

<a id="sym-1640824"></a>

## boost::fusion::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/find_if_fwd.hpp, строка 35 · prototype

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::find_if<Sequence const,Pred>::type const boost::fusion::find_if(Sequence const & seq)
```

[Разбор связанной реализации](symbols-1641.md#sym-1640822)

<a id="sym-1640825"></a>

## boost::fusion::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/query/none.hpp, строка 28 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED bool boost::fusion::none(Sequence const & seq,F f)
```

AST · строки 28–31

```
30 Возвращает !fusion::any(seq, f)
```

<a id="sym-1640826"></a>

## boost::fusion::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/clear.hpp, строка 27 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::clear<Sequence const>::type boost::fusion::clear(Sequence const &)
```

AST · строки 27–30

```
29 Возвращает vector0<>()
```

<a id="sym-1640827"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1>::type boost::fusion::zip(T0 const & t0,T1 const & t1)
```

AST с фрагментами · строки 33–39

```
35 Объявляет — fusion::vector<const T0& , const T1&> seqs( t0 , t1);
37 Возвращает typename result_of::zip<const T0 , const T1>::type( seqs)
```

<a id="sym-1640828"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2)
```

AST с фрагментами · строки 55–61

```
57 Объявляет — fusion::vector<const T0& , const T1& , const T2&> seqs( t0 , t1 , t2);
59 Возвращает typename result_of::zip<const T0 , const T1 , const T2>::type( seqs)
```

<a id="sym-1640829"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3&> seqs( t0 , t1 , t2 , t3);
81 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3>::type( seqs)
```

<a id="sym-1640830"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4)
```

AST с фрагментами · строки 99–105

```
101 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4&> seqs( t0 , t1 , t2 , t3 , t4);
103 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4>::type( seqs)
```

<a id="sym-1640831"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5)
```

AST с фрагментами · строки 121–127

```
123 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5&> seqs( t0 , t1 , t2 , t3 , t4 , t5);
125 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5>::type( seqs)
```

<a id="sym-1640832"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5,const T6>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6)
```

AST с фрагментами · строки 143–149

```
145 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6);
147 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6>::type( seqs)
```

<a id="sym-1640833"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 165 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7)
```

AST с фрагментами · строки 165–171

```
167 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7);
169 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7>::type( seqs)
```

<a id="sym-1640834"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 187 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8)
```

AST с фрагментами · строки 187–193

```
189 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8);
191 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8>::type( seqs)
```

<a id="sym-1640835"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip10.hpp, строка 209 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9)
```

AST с фрагментами · строки 209–215

```
211 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9);
213 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9>::type( seqs)
```

<a id="sym-1640836"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1>::type boost::fusion::zip(T0 const & t0,T1 const & t1)
```

AST с фрагментами · строки 33–39

```
35 Объявляет — fusion::vector<const T0& , const T1&> seqs( t0 , t1);
37 Возвращает typename result_of::zip<const T0 , const T1>::type( seqs)
```

<a id="sym-1640837"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2)
```

AST с фрагментами · строки 55–61

```
57 Объявляет — fusion::vector<const T0& , const T1& , const T2&> seqs( t0 , t1 , t2);
59 Возвращает typename result_of::zip<const T0 , const T1 , const T2>::type( seqs)
```

<a id="sym-1640838"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3&> seqs( t0 , t1 , t2 , t3);
81 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3>::type( seqs)
```

<a id="sym-1640839"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4)
```

AST с фрагментами · строки 99–105

```
101 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4&> seqs( t0 , t1 , t2 , t3 , t4);
103 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4>::type( seqs)
```

<a id="sym-1640840"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5)
```

AST с фрагментами · строки 121–127

```
123 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5&> seqs( t0 , t1 , t2 , t3 , t4 , t5);
125 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5>::type( seqs)
```

<a id="sym-1640841"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5,const T6>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6)
```

AST с фрагментами · строки 143–149

```
145 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6);
147 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6>::type( seqs)
```

<a id="sym-1640842"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 165 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7)
```

AST с фрагментами · строки 165–171

```
167 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7);
169 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7>::type( seqs)
```

<a id="sym-1640843"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 187 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8)
```

AST с фрагментами · строки 187–193

```
189 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8);
191 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8>::type( seqs)
```

<a id="sym-1640844"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 209 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9)
```

AST с фрагментами · строки 209–215

```
211 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9);
213 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9>::type( seqs)
```

<a id="sym-1640845"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 231 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10)
```

AST с фрагментами · строки 231–237

```
233 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10);
235 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10>::type( seqs)
```

<a id="sym-1640846"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 253 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11)
```

AST с фрагментами · строки 253–259

```
255 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11);
257 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11>::type( seqs)
```

<a id="sym-1640847"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 275 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12)
```

AST с фрагментами · строки 275–281

```
277 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12);
279 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12>::type( seqs)
```

<a id="sym-1640848"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 297 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13)
```

AST с фрагментами · строки 297–303

```
299 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13);
301 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13>::type( seqs)
```

<a id="sym-1640849"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 319 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14)
```

AST с фрагментами · строки 319–325

```
321 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14);
323 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14>::type( seqs)
```

<a id="sym-1640850"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 341 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15)
```

AST с фрагментами · строки 341–347

```
343 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15);
345 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15>::type( seqs)
```

<a id="sym-1640851"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 363 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16)
```

AST с фрагментами · строки 363–369

```
365 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16);
367 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16>::type( seqs)
```

<a id="sym-1640852"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 385 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17)
```

AST с фрагментами · строки 385–391

```
387 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17);
389 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17>::type( seqs)
```

<a id="sym-1640853"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 407 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18)
```

AST с фрагментами · строки 407–413

```
409 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18);
411 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18>::type( seqs)
```

<a id="sym-1640854"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip20.hpp, строка 429 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19)
```

AST с фрагментами · строки 429–435

```
431 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19);
433 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19>::type( seqs)
```

<a id="sym-1640855"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1>::type boost::fusion::zip(T0 const & t0,T1 const & t1)
```

AST с фрагментами · строки 33–39

```
35 Объявляет — fusion::vector<const T0& , const T1&> seqs( t0 , t1);
37 Возвращает typename result_of::zip<const T0 , const T1>::type( seqs)
```

<a id="sym-1640856"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2)
```

AST с фрагментами · строки 55–61

```
57 Объявляет — fusion::vector<const T0& , const T1& , const T2&> seqs( t0 , t1 , t2);
59 Возвращает typename result_of::zip<const T0 , const T1 , const T2>::type( seqs)
```

<a id="sym-1640857"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3&> seqs( t0 , t1 , t2 , t3);
81 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3>::type( seqs)
```

<a id="sym-1640858"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4)
```

AST с фрагментами · строки 99–105

```
101 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4&> seqs( t0 , t1 , t2 , t3 , t4);
103 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4>::type( seqs)
```

<a id="sym-1640859"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5)
```

AST с фрагментами · строки 121–127

```
123 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5&> seqs( t0 , t1 , t2 , t3 , t4 , t5);
125 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5>::type( seqs)
```

<a id="sym-1640860"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5,const T6>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6)
```

AST с фрагментами · строки 143–149

```
145 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6);
147 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6>::type( seqs)
```

<a id="sym-1640861"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 165 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7)
```

AST с фрагментами · строки 165–171

```
167 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7);
169 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7>::type( seqs)
```

<a id="sym-1640862"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 187 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8)
```

AST с фрагментами · строки 187–193

```
189 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8);
191 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8>::type( seqs)
```

<a id="sym-1640863"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 209 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9)
```

AST с фрагментами · строки 209–215

```
211 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9);
213 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9>::type( seqs)
```

<a id="sym-1640864"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 231 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10)
```

AST с фрагментами · строки 231–237

```
233 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10);
235 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10>::type( seqs)
```

<a id="sym-1640865"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 253 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11)
```

AST с фрагментами · строки 253–259

```
255 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11);
257 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11>::type( seqs)
```

<a id="sym-1640866"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 275 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12)
```

AST с фрагментами · строки 275–281

```
277 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12);
279 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12>::type( seqs)
```

<a id="sym-1640867"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 297 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13)
```

AST с фрагментами · строки 297–303

```
299 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13);
301 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13>::type( seqs)
```

<a id="sym-1640868"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 319 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14)
```

AST с фрагментами · строки 319–325

```
321 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14);
323 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14>::type( seqs)
```

<a id="sym-1640869"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 341 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15)
```

AST с фрагментами · строки 341–347

```
343 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15);
345 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15>::type( seqs)
```

<a id="sym-1640870"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 363 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16)
```

AST с фрагментами · строки 363–369

```
365 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16);
367 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16>::type( seqs)
```

<a id="sym-1640871"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 385 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17)
```

AST с фрагментами · строки 385–391

```
387 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17);
389 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17>::type( seqs)
```

<a id="sym-1640872"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 407 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18)
```

AST с фрагментами · строки 407–413

```
409 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18);
411 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18>::type( seqs)
```

<a id="sym-1640873"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 429 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19)
```

AST с фрагментами · строки 429–435

```
431 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19);
433 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19>::type( seqs)
```

<a id="sym-1640874"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 451 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20)
```

AST с фрагментами · строки 451–457

```
453 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20);
455 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20>::type( seqs)
```

<a id="sym-1640875"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 473 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21)
```

AST с фрагментами · строки 473–479

```
475 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21);
477 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21>::type( seqs)
```

<a id="sym-1640876"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 495 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22)
```

AST с фрагментами · строки 495–501

```
497 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22);
499 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22>::type( seqs)
```

<a id="sym-1640877"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 517 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23)
```

AST с фрагментами · строки 517–523

```
519 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23);
521 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23>::type( seqs)
```

<a id="sym-1640878"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 539 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24)
```

AST с фрагментами · строки 539–545

```
541 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24);
543 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24>::type( seqs)
```

<a id="sym-1640879"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 561 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25)
```

AST с фрагментами · строки 561–567

```
563 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25);
565 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25>::type( seqs)
```

<a id="sym-1640880"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 583 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26)
```

AST с фрагментами · строки 583–589

```
585 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26);
587 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26>::type( seqs)
```

<a id="sym-1640881"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 605 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27)
```

AST с фрагментами · строки 605–611

```
607 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27);
609 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27>::type( seqs)
```

<a id="sym-1640882"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 627 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28)
```

AST с фрагментами · строки 627–633

```
629 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28);
631 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28>::type( seqs)
```

<a id="sym-1640883"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip30.hpp, строка 649 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29)
```

AST с фрагментами · строки 649–655

```
651 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29);
653 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29>::type( seqs)
```

<a id="sym-1640884"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1>::type boost::fusion::zip(T0 const & t0,T1 const & t1)
```

AST с фрагментами · строки 33–39

```
35 Объявляет — fusion::vector<const T0& , const T1&> seqs( t0 , t1);
37 Возвращает typename result_of::zip<const T0 , const T1>::type( seqs)
```

<a id="sym-1640885"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2)
```

AST с фрагментами · строки 55–61

```
57 Объявляет — fusion::vector<const T0& , const T1& , const T2&> seqs( t0 , t1 , t2);
59 Возвращает typename result_of::zip<const T0 , const T1 , const T2>::type( seqs)
```

<a id="sym-1640886"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3&> seqs( t0 , t1 , t2 , t3);
81 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3>::type( seqs)
```

<a id="sym-1640887"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4)
```

AST с фрагментами · строки 99–105

```
101 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4&> seqs( t0 , t1 , t2 , t3 , t4);
103 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4>::type( seqs)
```

<a id="sym-1640888"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5)
```

AST с фрагментами · строки 121–127

```
123 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5&> seqs( t0 , t1 , t2 , t3 , t4 , t5);
125 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5>::type( seqs)
```

<a id="sym-1640889"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5,const T6>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6)
```

AST с фрагментами · строки 143–149

```
145 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6);
147 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6>::type( seqs)
```

<a id="sym-1640890"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 165 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7)
```

AST с фрагментами · строки 165–171

```
167 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7);
169 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7>::type( seqs)
```

<a id="sym-1640891"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 187 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8)
```

AST с фрагментами · строки 187–193

```
189 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8);
191 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8>::type( seqs)
```

<a id="sym-1640892"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 209 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9)
```

AST с фрагментами · строки 209–215

```
211 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9);
213 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9>::type( seqs)
```

<a id="sym-1640893"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 231 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10)
```

AST с фрагментами · строки 231–237

```
233 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10);
235 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10>::type( seqs)
```

<a id="sym-1640894"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 253 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11)
```

AST с фрагментами · строки 253–259

```
255 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11);
257 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11>::type( seqs)
```

<a id="sym-1640895"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 275 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12)
```

AST с фрагментами · строки 275–281

```
277 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12);
279 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12>::type( seqs)
```

<a id="sym-1640896"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 297 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13)
```

AST с фрагментами · строки 297–303

```
299 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13);
301 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13>::type( seqs)
```

<a id="sym-1640897"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 319 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14)
```

AST с фрагментами · строки 319–325

```
321 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14);
323 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14>::type( seqs)
```

<a id="sym-1640898"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 341 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15)
```

AST с фрагментами · строки 341–347

```
343 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15);
345 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15>::type( seqs)
```

<a id="sym-1640899"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 363 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16)
```

AST с фрагментами · строки 363–369

```
365 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16);
367 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16>::type( seqs)
```

<a id="sym-1640900"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 385 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17)
```

AST с фрагментами · строки 385–391

```
387 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17);
389 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17>::type( seqs)
```

<a id="sym-1640901"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 407 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18)
```

AST с фрагментами · строки 407–413

```
409 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18);
411 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18>::type( seqs)
```

<a id="sym-1640902"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 429 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19)
```

AST с фрагментами · строки 429–435

```
431 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19);
433 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19>::type( seqs)
```

<a id="sym-1640903"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 451 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20)
```

AST с фрагментами · строки 451–457

```
453 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20);
455 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20>::type( seqs)
```

<a id="sym-1640904"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 473 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21)
```

AST с фрагментами · строки 473–479

```
475 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21);
477 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21>::type( seqs)
```

<a id="sym-1640905"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 495 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22)
```

AST с фрагментами · строки 495–501

```
497 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22);
499 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22>::type( seqs)
```

<a id="sym-1640906"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 517 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23)
```

AST с фрагментами · строки 517–523

```
519 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23);
521 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23>::type( seqs)
```

<a id="sym-1640907"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 539 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24)
```

AST с фрагментами · строки 539–545

```
541 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24);
543 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24>::type( seqs)
```

<a id="sym-1640908"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 561 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25)
```

AST с фрагментами · строки 561–567

```
563 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25);
565 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25>::type( seqs)
```

<a id="sym-1640909"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 583 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26)
```

AST с фрагментами · строки 583–589

```
585 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26);
587 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26>::type( seqs)
```

<a id="sym-1640910"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 605 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27)
```

AST с фрагментами · строки 605–611

```
607 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27);
609 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27>::type( seqs)
```

<a id="sym-1640911"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 627 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28)
```

AST с фрагментами · строки 627–633

```
629 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28);
631 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28>::type( seqs)
```

<a id="sym-1640912"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 649 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29)
```

AST с фрагментами · строки 649–655

```
651 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29);
653 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29>::type( seqs)
```

<a id="sym-1640913"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 671 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30)
```

AST с фрагментами · строки 671–677

```
673 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30);
675 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30>::type( seqs)
```

<a id="sym-1640914"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 693 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31)
```

AST с фрагментами · строки 693–699

```
695 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31);
697 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31>::type( seqs)
```

<a id="sym-1640915"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 715 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32)
```

AST с фрагментами · строки 715–721

```
717 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32);
719 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32>::type( seqs)
```

<a id="sym-1640916"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 737 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33)
```

AST с фрагментами · строки 737–743

```
739 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33);
741 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33>::type( seqs)
```

<a id="sym-1640917"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 759 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34)
```

AST с фрагментами · строки 759–765

```
761 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34);
763 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34>::type( seqs)
```

<a id="sym-1640918"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 781 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35)
```

AST с фрагментами · строки 781–787

```
783 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35);
785 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35>::type( seqs)
```

<a id="sym-1640919"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 803 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36)
```

AST с фрагментами · строки 803–809

```
805 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36);
807 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36>::type( seqs)
```

<a id="sym-1640920"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 825 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37)
```

AST с фрагментами · строки 825–831

```
827 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37);
829 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37>::type( seqs)
```

<a id="sym-1640921"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 847 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38)
```

AST с фрагментами · строки 847–853

```
849 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38);
851 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38>::type( seqs)
```

<a id="sym-1640922"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip40.hpp, строка 869 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39)
```

AST с фрагментами · строки 869–875

```
871 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39);
873 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39>::type( seqs)
```

<a id="sym-1640923"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1>::type boost::fusion::zip(T0 const & t0,T1 const & t1)
```

AST с фрагментами · строки 33–39

```
35 Объявляет — fusion::vector<const T0& , const T1&> seqs( t0 , t1);
37 Возвращает typename result_of::zip<const T0 , const T1>::type( seqs)
```

<a id="sym-1640924"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 55 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2)
```

AST с фрагментами · строки 55–61

```
57 Объявляет — fusion::vector<const T0& , const T1& , const T2&> seqs( t0 , t1 , t2);
59 Возвращает typename result_of::zip<const T0 , const T1 , const T2>::type( seqs)
```

<a id="sym-1640925"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3&> seqs( t0 , t1 , t2 , t3);
81 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3>::type( seqs)
```

<a id="sym-1640926"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4)
```

AST с фрагментами · строки 99–105

```
101 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4&> seqs( t0 , t1 , t2 , t3 , t4);
103 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4>::type( seqs)
```

<a id="sym-1640927"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 121 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5)
```

AST с фрагментами · строки 121–127

```
123 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5&> seqs( t0 , t1 , t2 , t3 , t4 , t5);
125 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5>::type( seqs)
```

<a id="sym-1640928"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::zip<const T0,const T1,const T2,const T3,const T4,const T5,const T6>::type boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6)
```

AST с фрагментами · строки 143–149

```
145 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6);
147 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6>::type( seqs)
```

<a id="sym-1640929"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 165 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7)
```

AST с фрагментами · строки 165–171

```
167 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7);
169 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7>::type( seqs)
```

<a id="sym-1640930"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 187 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8)
```

AST с фрагментами · строки 187–193

```
189 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8);
191 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8>::type( seqs)
```

<a id="sym-1640931"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 209 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9)
```

AST с фрагментами · строки 209–215

```
211 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9);
213 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9>::type( seqs)
```

<a id="sym-1640932"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 231 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10)
```

AST с фрагментами · строки 231–237

```
233 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10);
235 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10>::type( seqs)
```

<a id="sym-1640933"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 253 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11)
```

AST с фрагментами · строки 253–259

```
255 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11);
257 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11>::type( seqs)
```

<a id="sym-1640934"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 275 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12)
```

AST с фрагментами · строки 275–281

```
277 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12);
279 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12>::type( seqs)
```

<a id="sym-1640935"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 297 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13)
```

AST с фрагментами · строки 297–303

```
299 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13);
301 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13>::type( seqs)
```

<a id="sym-1640936"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 319 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14)
```

AST с фрагментами · строки 319–325

```
321 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14);
323 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14>::type( seqs)
```

<a id="sym-1640937"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 341 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15)
```

AST с фрагментами · строки 341–347

```
343 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15);
345 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15>::type( seqs)
```

<a id="sym-1640938"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 363 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16)
```

AST с фрагментами · строки 363–369

```
365 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16);
367 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16>::type( seqs)
```

<a id="sym-1640939"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 385 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17)
```

AST с фрагментами · строки 385–391

```
387 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17);
389 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17>::type( seqs)
```

<a id="sym-1640940"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 407 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18)
```

AST с фрагментами · строки 407–413

```
409 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18);
411 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18>::type( seqs)
```

<a id="sym-1640941"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 429 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19)
```

AST с фрагментами · строки 429–435

```
431 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19);
433 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19>::type( seqs)
```

<a id="sym-1640942"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 451 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20)
```

AST с фрагментами · строки 451–457

```
453 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20);
455 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20>::type( seqs)
```

<a id="sym-1640943"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 473 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21)
```

AST с фрагментами · строки 473–479

```
475 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21);
477 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21>::type( seqs)
```

<a id="sym-1640944"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 495 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22)
```

AST с фрагментами · строки 495–501

```
497 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22);
499 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22>::type( seqs)
```

<a id="sym-1640945"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 517 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23)
```

AST с фрагментами · строки 517–523

```
519 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23);
521 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23>::type( seqs)
```

<a id="sym-1640946"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 539 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24)
```

AST с фрагментами · строки 539–545

```
541 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24);
543 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24>::type( seqs)
```

<a id="sym-1640947"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 561 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25)
```

AST с фрагментами · строки 561–567

```
563 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25);
565 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25>::type( seqs)
```

<a id="sym-1640948"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 583 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26)
```

AST с фрагментами · строки 583–589

```
585 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26);
587 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26>::type( seqs)
```

<a id="sym-1640949"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 605 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27)
```

AST с фрагментами · строки 605–611

```
607 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27);
609 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27>::type( seqs)
```

<a id="sym-1640950"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 627 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28)
```

AST с фрагментами · строки 627–633

```
629 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28);
631 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28>::type( seqs)
```

<a id="sym-1640951"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 649 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29)
```

AST с фрагментами · строки 649–655

```
651 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29);
653 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29>::type( seqs)
```

<a id="sym-1640952"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 671 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30)
```

AST с фрагментами · строки 671–677

```
673 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30);
675 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30>::type( seqs)
```

<a id="sym-1640953"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 693 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31)
```

AST с фрагментами · строки 693–699

```
695 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31);
697 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31>::type( seqs)
```

<a id="sym-1640954"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 715 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32)
```

AST с фрагментами · строки 715–721

```
717 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32);
719 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32>::type( seqs)
```

<a id="sym-1640955"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 737 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33)
```

AST с фрагментами · строки 737–743

```
739 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33);
741 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33>::type( seqs)
```

<a id="sym-1640956"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 759 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34)
```

AST с фрагментами · строки 759–765

```
761 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34);
763 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34>::type( seqs)
```

<a id="sym-1640957"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 781 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35)
```

AST с фрагментами · строки 781–787

```
783 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35);
785 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35>::type( seqs)
```

<a id="sym-1640958"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 803 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36)
```

AST с фрагментами · строки 803–809

```
805 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36);
807 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36>::type( seqs)
```

<a id="sym-1640959"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 825 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37)
```

AST с фрагментами · строки 825–831

```
827 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37);
829 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37>::type( seqs)
```

<a id="sym-1640960"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 847 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38)
```

AST с фрагментами · строки 847–853

```
849 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38);
851 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38>::type( seqs)
```

<a id="sym-1640961"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 869 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39)
```

AST с фрагментами · строки 869–875

```
871 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39);
873 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39>::type( seqs)
```

<a id="sym-1640962"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 891 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40)
```

AST с фрагментами · строки 891–897

```
893 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40);
895 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40>::type( seqs)
```

<a id="sym-1640963"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 913 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41)
```

AST с фрагментами · строки 913–919

```
915 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41);
917 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41>::type( seqs)
```

<a id="sym-1640964"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 935 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42)
```

AST с фрагментами · строки 935–941

```
937 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42);
939 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42>::type( seqs)
```

<a id="sym-1640965"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 957 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43)
```

AST с фрагментами · строки 957–963

```
959 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43);
961 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43>::type( seqs)
```

<a id="sym-1640966"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 979 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44)
```

AST с фрагментами · строки 979–985

```
981 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44);
983 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44>::type( seqs)
```

<a id="sym-1640967"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 1001 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44,T45 const & t45)
```

AST с фрагментами · строки 1001–1007

```
1003 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44& , const T45&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44 , t45);
1005 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44 , const T45>::type( seqs)
```

<a id="sym-1640968"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 1023 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44,T45 const & t45,T46 const & t46)
```

AST с фрагментами · строки 1023–1029

```
1025 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44& , const T45& , const T46&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44 , t45 , t46);
1027 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44 , const T45 , const T46>::type( seqs)
```

<a id="sym-1640969"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 1045 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44,T45 const & t45,T46 const & t46,T47 const & t47)
```

AST с фрагментами · строки 1045–1051

```
1047 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44& , const T45& , const T46& , const T47&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44 , t45 , t46 , t47);
1049 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44 , const T45 , const T46 , const T47>::type( seqs)
```

<a id="sym-1640970"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 1067 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44,T45 const & t45,T46 const & t46,T47 const & t47,T48 const & t48)
```

AST с фрагментами · строки 1067–1073

```
1069 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44& , const T45& , const T46& , const T47& , const T48&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44 , t45 , t46 , t47 , t48);
1071 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44 , const T45 , const T46 , const T47 , const T48>::type( seqs)
```

<a id="sym-1640971"></a>

## boost::fusion::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/preprocessed/zip50.hpp, строка 1089 · function

```
boost::fusion::zip(T0 const & t0,T1 const & t1,T2 const & t2,T3 const & t3,T4 const & t4,T5 const & t5,T6 const & t6,T7 const & t7,T8 const & t8,T9 const & t9,T10 const & t10,T11 const & t11,T12 const & t12,T13 const & t13,T14 const & t14,T15 const & t15,T16 const & t16,T17 const & t17,T18 const & t18,T19 const & t19,T20 const & t20,T21 const & t21,T22 const & t22,T23 const & t23,T24 const & t24,T25 const & t25,T26 const & t26,T27 const & t27,T28 const & t28,T29 const & t29,T30 const & t30,T31 const & t31,T32 const & t32,T33 const & t33,T34 const & t34,T35 const & t35,T36 const & t36,T37 const & t37,T38 const & t38,T39 const & t39,T40 const & t40,T41 const & t41,T42 const & t42,T43 const & t43,T44 const & t44,T45 const & t45,T46 const & t46,T47 const & t47,T48 const & t48,T49 const & t49)
```

AST с фрагментами · строки 1089–1095

```
1091 Объявляет — fusion::vector<const T0& , const T1& , const T2& , const T3& , const T4& , const T5& , const T6& , const T7& , const T8& , const T9& , const T10& , const T11& , const T12& , const T13& , const T14& , const T15& , const T16& , const T17& , const T18& , const T19& , const T20& , const T21& , const T22& , const T23& , const T24& , const T25& , const T26& , const T27& , const T28& , const T29& , const T30& , const T31& , const T32& , const T33& , const T34& , const T35& , const T36& , const T37& , const T38& , const T39& , const T40& , const T41& , const T42& , const T43& , const T44& , const T45& , const T46& , const T47& , const T48& , const T49&> seqs( t0 , t1 , t2 , t3 , t4 , t5 , t6 , t7 , t8 , t9 , t10 , t11 , t12 , t13 , t14 , t15 , t16 , t17 , t18 , t19 , t20 , t21 , t22 , t23 , t24 , t25 , t26 , t27 , t28 , t29 , t30 , t31 , t32 , t33 , t34 , t35 , t36 , t37 , t38 , t39 , t40 , t41 , t42 , t43 , t44 , t45 , t46 , t47 , t48 , t49);
1093 Возвращает typename result_of::zip<const T0 , const T1 , const T2 , const T3 , const T4 , const T5 , const T6 , const T7 , const T8 , const T9 , const T10 , const T11 , const T12 , const T13 , const T14 , const T15 , const T16 , const T17 , const T18 , const T19 , const T20 , const T21 , const T22 , const T23 , const T24 , const T25 , const T26 , const T27 , const T28 , const T29 , const T30 , const T31 , const T32 , const T33 , const T34 , const T35 , const T36 , const T37 , const T38 , const T39 , const T40 , const T41 , const T42 , const T43 , const T44 , const T45 , const T46 , const T47 , const T48 , const T49>::type( seqs)
```

<a id="sym-1640972"></a>

## boost::fusion::detail::replacer_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace.hpp, строка 26 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED U & boost::fusion::detail::replacer_helper::call(U & x,T const &,T const &)
```

AST · строки 26–29

```
28 Возвращает x
```

<a id="sym-1640973"></a>

## boost::fusion::detail::replacer_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED U boost::fusion::detail::replacer_helper::call(U & x,T const & old_value,T const & new_value)
```

AST · строки 38–41

```
40 Возвращает (x == old_value) ? new_value : x
```

<a id="sym-1640974"></a>

## boost::fusion::detail::replacer::replacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace.hpp, строка 48 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::detail::replacer::replacer(T const & in_old_value,T const & in_new_value)
```

AST · строки 48–49

```
49 Инициализирует — : old_value(in_old_value), new_value(in_new_value)
49 Пустое тело функции.
```

<a id="sym-1640975"></a>

## boost::fusion::detail::replacer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace.hpp, строка 66 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result<replacer (U)>::type boost::fusion::detail::replacer::operator ()(U const & x) const
```

AST · строки 66–70

```
68 Возвращает replacer_helper<is_convertible<T, U>::value>:: call(x, old_value, new_value)
```

<a id="sym-1640976"></a>

## boost::fusion::detail::replacer_if_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace_if.hpp, строка 26 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED U & boost::fusion::detail::replacer_if_helper::call(U & x,F &,T const &)
```

AST · строки 26–29

```
28 Возвращает x
```

<a id="sym-1640977"></a>

## boost::fusion::detail::replacer_if_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace_if.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED U boost::fusion::detail::replacer_if_helper::call(U & x,F & f,T const & new_value)
```

AST · строки 38–41

```
40 Возвращает f(x) ? new_value : x
```

<a id="sym-1640978"></a>

## boost::fusion::detail::replacer_if::replacer_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace_if.hpp, строка 48 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::detail::replacer_if::replacer_if(F in_f,T const & in_new_value)
```

AST · строки 48–49

```
49 Инициализирует — : f(in_f), new_value(in_new_value)
49 Пустое тело функции.
```

<a id="sym-1640979"></a>

## boost::fusion::detail::replacer_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/detail/replace_if.hpp, строка 66 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result<replacer_if (U)>::type boost::fusion::detail::replacer_if::operator ()(U const & x) const
```

AST · строки 66–70

```
68 Возвращает replacer_if_helper<is_convertible<T, U>::value>:: call(x, f, new_value)
```

<a id="sym-1640980"></a>

## boost::fusion::result_of::compute_erase_last::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase.hpp, строка 42 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::result_of::compute_erase_last::call(First const & first,mpl::false_)
```

AST · строки 42–45

```
44 Возвращает fusion::next(convert_iterator<First>::call(first))
```

<a id="sym-1640981"></a>

## boost::fusion::result_of::compute_erase_last::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase.hpp, строка 49 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::result_of::compute_erase_last::call(First const & first,mpl::true_)
```

AST · строки 49–52

```
51 Возвращает convert_iterator<First>::call(first)
```

<a id="sym-1640982"></a>

## boost::fusion::result_of::compute_erase_last::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase.hpp, строка 56 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::result_of::compute_erase_last::call(First const & first)
```

AST · строки 56–59

```
58 Возвращает call(first, result_of::equal_to<first_type, seq_last_type>())
```

<a id="sym-1640983"></a>

## boost::fusion::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase.hpp, строка 107 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if<traits::is_sequence<Sequence>,typename result_of::erase<Sequence const,First>>::type boost::fusion::erase(Sequence const & seq,First const & first)
```

AST · строки 107–121

```
109 Операция — typedef result_of::erase<Sequence const, First> result_of;
110 Операция — typedef typename result_of::left_type left_type;
111 Операция — typedef typename result_of::right_type right_type;
112 Операция — typedef typename result_of::type result_type;
114 Объявляет — left_type left( fusion::begin(seq) , convert_iterator<First>::call(first));
117 Объявляет — right_type right( fusion::result_of::compute_erase_last<Sequence const, First>::call(first) , fusion::end(seq));
120 Возвращает result_type(left, right)
```

<a id="sym-1640984"></a>

## boost::fusion::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase.hpp, строка 126 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::erase<Sequence const,First,Last>::type boost::fusion::erase(Sequence const & seq,First const & first,Last const & last)
```

AST · строки 126–136

```
128 Операция — typedef result_of::erase<Sequence const, First, Last> result_of;
129 Операция — typedef typename result_of::left_type left_type;
130 Операция — typedef typename result_of::right_type right_type;
131 Операция — typedef typename result_of::type result_type;
133 Объявляет — left_type left(fusion::begin(seq), first);
134 Объявляет — right_type right(last, fusion::end(seq));
135 Возвращает result_type(left, right)
```

<a id="sym-1640985"></a>

## boost::fusion::erase_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/erase_key.hpp, строка 29 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::erase_key<Sequence const,Key>::type boost::fusion::erase_key(Sequence const & seq)
```

AST · строки 29–32

```
31 Возвращает erase(seq, find<Key>(seq))
```

<a id="sym-1640986"></a>

## boost::fusion::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/filter.hpp, строка 29 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::filter<Sequence const,T>::type boost::fusion::filter(Sequence const & seq)
```

AST · строки 29–32

```
31 Возвращает filter_view<const Sequence, is_same<mpl::_, T> >(seq)
```

<a id="sym-1640987"></a>

## boost::fusion::filter_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/filter_if.hpp, строка 27 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::filter_if<Sequence const,Pred>::type boost::fusion::filter_if(Sequence const & seq)
```

AST · строки 27–30

```
29 Возвращает filter_view<Sequence const, Pred>(seq)
```

<a id="sym-1640988"></a>

## boost::fusion::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/flatten.hpp, строка 30 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::flatten<Sequence>::type boost::fusion::flatten(Sequence & view)
```

AST · строки 30–33

```
32 Возвращает flatten_view<Sequence>(view)
```

<a id="sym-1640989"></a>

## boost::fusion::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/flatten.hpp, строка 38 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::flatten<Sequence const>::type boost::fusion::flatten(Sequence const & view)
```

AST · строки 38–41

```
40 Возвращает flatten_view<Sequence const>(view)
```

<a id="sym-1640990"></a>

## boost::fusion::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/insert.hpp, строка 49 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if<traits::is_sequence<Sequence>,result_of::insert<Sequence const,Position,T>>::type boost::fusion::insert(Sequence const & seq,Position const & pos,T const & x)
```

AST · строки 49–65

```
51 Операция — typedef result_of::insert< Sequence const, Position, T> result_of;
54 Операция — typedef typename result_of::left_type left_type;
55 Операция — typedef typename result_of::right_type right_type;
56 Операция — typedef typename result_of::single_view single_view;
57 Операция — typedef typename result_of::left_insert_type left_insert_type;
58 Операция — typedef typename result_of::type result;
60 Объявляет — left_type left(fusion::begin(seq), convert_iterator<Position>::call(pos));
61 Объявляет — right_type right(convert_iterator<Position>::call(pos), fusion::end(seq));
62 Объявляет — single_view insert(x);
63 Объявляет — left_insert_type left_insert(left, insert);
64 Возвращает result(left_insert, right)
```

<a id="sym-1640991"></a>

## boost::fusion::insert_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/insert_range.hpp, строка 40 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::insert_range<Sequence const,Position,Range const>::type boost::fusion::insert_range(Sequence const & seq,Position const & pos,Range const & range)
```

AST · строки 40–52

```
42 Операция — typedef result_of::insert_range<Sequence const, Position, Range const> result_of;
43 Операция — typedef typename result_of::left_type left_type;
44 Операция — typedef typename result_of::right_type right_type;
45 Операция — typedef typename result_of::left_insert_type left_insert_type;
46 Операция — typedef typename result_of::type result;
48 Объявляет — left_type left(fusion::begin(seq), convert_iterator<Position>::call(pos));
49 Объявляет — right_type right(convert_iterator<Position>::call(pos), fusion::end(seq));
50 Объявляет — left_insert_type left_insert(left, range);
51 Возвращает result(left_insert, right)
```

<a id="sym-1640992"></a>

## boost::fusion::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/join.hpp, строка 28 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::join<LhSequence const,RhSequence const>::type boost::fusion::join(LhSequence const & lhs,RhSequence const & rhs)
```

AST с фрагментами · строки 28–32

```
30 Возвращает typename result_of::join<LhSequence const, RhSequence const>::type( lhs, rhs)
```

<a id="sym-1640993"></a>

## boost::fusion::pop_back_iterator::pop_back_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_back.hpp, строка 42 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED boost::fusion::pop_back_iterator::pop_back_iterator(Iterator_ const & iterator_base)
```

AST · строки 42–43

```
43 Инициализирует — : base_type(iterator_base)
43 Пустое тело функции.
```

<a id="sym-1640994"></a>

## boost::fusion::pop_back_iterator::make::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_back.hpp, строка 52 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::pop_back_iterator::make::call(BaseIterator const & i)
```

Возвращает результат type с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает type(i)
```

<a id="sym-1640995"></a>

## boost::fusion::pop_back_iterator::prior_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_back.hpp, строка 104 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::pop_back_iterator::prior_impl::call(Iterator const & i)
```

AST · строки 104–107

```
106 Возвращает type(fusion::prior(i.iterator_base))
```

<a id="sym-1640996"></a>

## boost::fusion::pop_back_iterator::prior_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_back.hpp, строка 126 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED type boost::fusion::pop_back_iterator::prior_impl::call(Iterator const & i)
```

AST · строки 126–130

```
128 Возвращает type(fusion::prior( fusion::prior(i.iterator_base)))
```

<a id="sym-1640997"></a>

## boost::fusion::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_back.hpp, строка 162 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::pop_back<Sequence const>::type boost::fusion::pop_back(Sequence const & seq)
```

AST · строки 162–173

```
164 Операция — typedef result_of::pop_back<Sequence const> comp;
165 Операция — typedef typename comp::begin_type begin_type;
166 Операция — typedef typename comp::end_type end_type;
167 Операция — typedef typename comp::type result;
169 Возвращает result( begin_type(fusion::begin(seq)) , end_type(fusion::end(seq)) )
```

<a id="sym-1640998"></a>

## boost::fusion::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/pop_front.hpp, строка 37 · function

```
BOOST_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename result_of::pop_front<Sequence const>::type boost::fusion::pop_front(Sequence const & seq)
```

AST · строки 37–41

```
39 Операция — typedef typename result_of::pop_front<Sequence const>::type result;
40 Возвращает result(fusion::next(fusion::begin(seq)), fusion::end(seq))
```

<a id="sym-1640999"></a>

## boost::fusion::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/push_back.hpp, строка 36 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if<traits::is_sequence<Sequence>,result_of::push_back<Sequence const,T>>::type boost::fusion::push_back(Sequence const & seq,T const & x)
```

AST · строки 36–43

```
38 Операция — typedef typename result_of::push_back<Sequence const, T> push_back;
39 Операция — typedef typename push_back::single_view single_view;
40 Операция — typedef typename push_back::type result;
41 Объявляет — single_view x_(x);
42 Возвращает result(seq, x_)
```

<a id="sym-1641000"></a>

## boost::fusion::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/fusion/algorithm/transformation/push_front.hpp, строка 36 · function

```
BOOST_CXX14_CONSTEXPR BOOST_FUSION_GPU_ENABLED typename lazy_enable_if<traits::is_sequence<Sequence>,result_of::push_front<Sequence const,T>>::type boost::fusion::push_front(Sequence const & seq,T const & x)
```

AST · строки 36–43

```
38 Операция — typedef typename result_of::push_front<Sequence const, T> push_front;
39 Операция — typedef typename push_front::single_view single_view;
40 Операция — typedef typename push_front::type result;
41 Объявляет — single_view x_(x);
42 Возвращает result(x_, seq)
```

