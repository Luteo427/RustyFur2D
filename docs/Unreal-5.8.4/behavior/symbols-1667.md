# Записи 1666001–1667000

[По модулям](README.md) · [Предыдущий том](symbols-1666.md) · [Следующий том](symbols-1668.md)

<a id="sym-1666001"></a>

## boost::hash2::detail::get_result_multiplier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 26 · function

```
std::enable_if<sizeof (R)<=4,std::uint32_t>::type boost::hash2::detail::get_result_multiplier()
```

AST · строки 26–29

```
28 Возвращает 0xBF3D6763u
```

<a id="sym-1666002"></a>

## boost::hash2::detail::get_result_multiplier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 34 · function

```
std::enable_if<sizeof (R)==8,std::uint64_t>::type boost::hash2::detail::get_result_multiplier()
```

AST · строки 34–37

```
36 Возвращает 0x99EBE72FE70129CBull
```

<a id="sym-1666003"></a>

## boost::hash2::get_integral_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 45 · function

```
std::enable_if<std::is_integral<R>::value && (sizeof (R)> sizeof (T)),T>::type boost::hash2::get_integral_result(Hash & h)
```

AST · строки 45–58

```
47 Операция — static_assert( std::is_integral<T>::value, "T must be integral" );
48 Операция — static_assert( !std::is_same<typename std::remove_cv<T>::type, bool>::value, "T must not be bool" );
50 Операция — static_assert( std::is_unsigned<R>::value, "Hash::result_type must be unsigned" );
52 Операция — typedef typename std::make_unsigned<T>::type U;
54 Объявляет — constexpr auto m = detail::get_result_multiplier<R>();
56 Объявляет — auto r = h.result();
57 Возвращает static_cast<T>( static_cast<U>( ( r * m ) >> ( std::numeric_limits<R>::digits - std::numeric_limits<U>::digits ) ) )
```

<a id="sym-1666004"></a>

## boost::hash2::get_integral_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 64 · function

```
std::enable_if<std::is_integral<R>::value && sizeof (R)==sizeof (T),T>::type boost::hash2::get_integral_result(Hash & h)
```

AST · строки 64–75

```
66 Операция — static_assert( std::is_integral<T>::value, "T must be integral" );
67 Операция — static_assert( !std::is_same<typename std::remove_cv<T>::type, bool>::value, "T must not be bool" );
69 Операция — static_assert( std::is_unsigned<R>::value, "Hash::result_type must be unsigned" );
71 Операция — typedef typename std::make_unsigned<T>::type U;
73 Объявляет — auto r = h.result();
74 Возвращает static_cast<T>( static_cast<U>( r ) )
```

<a id="sym-1666005"></a>

## boost::hash2::get_integral_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 81 · function

```
std::enable_if<std::is_integral<R>::value && (sizeof (R)<sizeof (T)),T>::type boost::hash2::get_integral_result(Hash & h)
```

AST · строки 81–102

```
83 Операция — static_assert( std::is_integral<T>::value, "T must be integral" );
84 Операция — static_assert( !std::is_same<typename std::remove_cv<T>::type, bool>::value, "T must not be bool" );
86 Операция — static_assert( std::is_unsigned<R>::value, "Hash::result_type must be unsigned" );
88 Операция — typedef typename std::make_unsigned<T>::type U;
90 Объявляет — constexpr auto rd = std::numeric_limits<R>::digits;
91 Объявляет — constexpr auto ud = std::numeric_limits<U>::digits;
93 Объявляет — U u = 0;
95 Цикл — for( int i = 0; i < ud; i += rd )
97   Объявляет — auto r = h.result();
98   Обновляет u операцией += с static_cast<U>( r ) << i
101 Возвращает static_cast<T>( u )
```

<a id="sym-1666006"></a>

## boost::hash2::get_integral_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/get_integral_result.hpp, строка 108 · function

```
std::enable_if<!std::is_integral<R>::value,T>::type boost::hash2::get_integral_result(Hash & h)
```

AST · строки 108–117

```
110 Операция — static_assert( std::is_integral<T>::value, "T must be integral" );
111 Операция — static_assert( !std::is_same<typename std::remove_cv<T>::type, bool>::value, "T must not be bool" );
113 Операция — static_assert( R().size() >= 8, "Array-like result type is too short" );
115 Объявляет — auto r = h.result();
116 Возвращает static_cast<T>( detail::read64le( r.data() ) )
```

<a id="sym-1666007"></a>

## boost::hash2::detail::hash_append_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 49 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_range_(Hash & h,Flavor const & f,It first,It last)
```

AST · строки 49–56

```
51 Цикл — for( ; first != last; ++first )
53   Объявляет — typename std::iterator_traits<It>::value_type const& v = *first;
54   Вызывает hash2::hash_append( h, f, v )
```

<a id="sym-1666008"></a>

## boost::hash2::detail::hash_append_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 58 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_range_(Hash & h,Flavor const &,unsigned char * first,unsigned char * last)
```

Передаёт управление h.update с аргументами  first, last - first . Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает h.update( first, last - first )
```

<a id="sym-1666009"></a>

## boost::hash2::detail::hash_append_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 63 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_range_(Hash & h,Flavor const &,unsigned char const * first,unsigned char const * last)
```

Передаёт управление h.update с аргументами  first, last - first . Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает h.update( first, last - first )
```

<a id="sym-1666010"></a>

## boost::hash2::detail::hash_append_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 73 · function

```
std::enable_if<is_contiguously_hashable<T,Flavor::byte_order>::value,void>::type boost::hash2::detail::hash_append_range_(Hash & h,Flavor const &,T * first,T * last)
```

AST · строки 73–76

```
75 Вызывает h.update( first, (last - first) * sizeof(T) )
```

<a id="sym-1666011"></a>

## boost::hash2::detail::hash_append_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 84 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<is_contiguously_hashable<T,Flavor::byte_order>::value,void>::type boost::hash2::detail::hash_append_range_(Hash & h,Flavor const & f,T * first,T * last)
```

AST · строки 84–97

```
86 Если ( !detail::is_constant_evaluated() )
88   Вызывает h.update( first, (last - first) * sizeof(T) )
90 Иначе
92   Цикл — for( ; first != last; ++first )
94     Вызывает hash2::hash_append( h, f, *first )
```

<a id="sym-1666012"></a>

## boost::hash2::hash_append_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 103 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_range(Hash & h,Flavor const & f,It first,It last)
```

Передаёт управление detail::hash_append_range_ с аргументами  h, f, first, last . Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает detail::hash_append_range_( h, f, first, last )
```

<a id="sym-1666013"></a>

## boost::hash2::hash_append_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 110 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_size(Hash & h,Flavor const & f,T const & v)
```

AST · строки 110–113

```
112 Вызывает hash2::hash_append( h, f, static_cast<typename Flavor::size_type>( v ) )
```

<a id="sym-1666014"></a>

## boost::hash2::detail::hash_append_range_and_size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 120 · function

```
void BOOST_CXX14_CONSTEXPR boost::hash2::detail::hash_append_range_and_size_(Hash & h,Flavor const & f,It first,It last,std::input_iterator_tag)
```

AST · строки 120–130

```
122 Объявляет — typename std::iterator_traits<It>::difference_type m = 0;
124 Цикл — for( ; first != last; ++first, ++m )
126   Вызывает hash2::hash_append( h, f, *first )
129 Вызывает hash2::hash_append_size( h, f, m )
```

<a id="sym-1666015"></a>

## boost::hash2::detail::hash_append_range_and_size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 132 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_range_and_size_(Hash & h,Flavor const & f,It first,It last,std::random_access_iterator_tag)
```

AST · строки 132–136

```
134 Вызывает hash2::hash_append_range( h, f, first, last )
135 Вызывает hash2::hash_append_size( h, f, last - first )
```

<a id="sym-1666016"></a>

## boost::hash2::hash_append_range_and_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 140 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_range_and_size(Hash & h,Flavor const & f,It first,It last)
```

AST с фрагментами · строки 140–143

```
142 Фрагмент с неоднозначным синтаксисом — detail::hash_append_range_and_size_( h, f, first, last, typename std::iterator_traits<It>::iterator_category() )
142 Операция — ;
```

<a id="sym-1666017"></a>

## boost::hash2::hash_append_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 147 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_unordered_range(Hash & h,Flavor const & f,It first,It last)
```

AST · строки 147–163

```
149 Объявляет — typename std::iterator_traits<It>::difference_type m = 0;
151 Объявляет — std::uint64_t w = 0;
153 Цикл — for( ; first != last; ++first, ++m )
155   Объявляет — Hash h2( h );
156   Вызывает hash2::hash_append( h2, f, *first )
158   Обновляет w операцией += с hash2::get_integral_result<std::uint64_t>( h2 )
161 Вызывает hash2::hash_append( h, f, w )
162 Вызывает hash2::hash_append_size( h, f, m )
```

<a id="sym-1666018"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 175 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_integral<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const &,T const & v)
```

AST · строки 175–183

```
177 Объявляет — constexpr auto N = sizeof(T);
179 Объявляет — unsigned char tmp[ N ] = {};
180 Вызывает detail::write( v, Flavor::byte_order, tmp )
182 Вызывает h.update( tmp, N )
```

<a id="sym-1666019"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 190 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_enum<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 190–193

```
192 Вызывает hash2::hash_append( h, f, static_cast<typename std::underlying_type<T>::type>( v ) )
```

<a id="sym-1666020"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 200 · function

```
std::enable_if<std::is_pointer<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 200–203

```
202 Вызывает hash2::hash_append( h, f, reinterpret_cast<std::uintptr_t>( v ) )
```

<a id="sym-1666021"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 210 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_floating_point<T>::value && sizeof (T)==4,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 210–213

```
212 Вызывает hash2::hash_append( h, f, detail::bit_cast<std::uint32_t>( v + 0 ) )
```

<a id="sym-1666022"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 218 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_floating_point<T>::value && sizeof (T)==8,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 218–221

```
220 Вызывает hash2::hash_append( h, f, detail::bit_cast<std::uint64_t>( v + 0 ) )
```

<a id="sym-1666023"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 228 · function

```
std::enable_if<std::is_same<T,std::nullptr_t>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 228–231

```
230 Вызывает hash2::hash_append( h, f, static_cast<void*>( v ) )
```

<a id="sym-1666024"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 235 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const (& v)[N])
```

Передаёт управление hash2::hash_append_range с аргументами  h, f, v + 0, v + N . Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает hash2::hash_append_range( h, f, v + 0, v + N )
```

<a id="sym-1666025"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 245 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<container_hash::is_contiguous_range<T>::value &&!has_constant_size<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 245–249

```
247 Вызывает hash2::hash_append_range( h, f, v.data(), v.data() + v.size() )
248 Вызывает hash2::hash_append_size( h, f, v.size() )
```

<a id="sym-1666026"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 256 · function

```
boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 256–259

```
258 Вызывает hash2::hash_append_range_and_size( h, f, v.begin(), v.end() )
```

<a id="sym-1666027"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 271 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<container_hash::is_contiguous_range<T>::value && has_constant_size<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 271–283

```
273 Если ( v.size() == 0 )
276   Вызывает hash2::hash_append( h, f, '\x00' )
278 Иначе
281   Вызывает hash2::hash_append_range( h, f, &v.front(), &v.front() + v.size() )
```

<a id="sym-1666028"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 290 · function

```
boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 290–301

```
292 Если ( v.begin() == v.end() )
295   Вызывает hash2::hash_append( h, f, '\x00' )
297 Иначе
299   Вызывает hash2::hash_append_range( h, f, v.begin(), v.end() )
```

<a id="sym-1666029"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 312 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<container_hash::is_unordered_range<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 312–315

```
314 Вызывает hash2::hash_append_unordered_range( h, f, v.begin(), v.end() )
```

<a id="sym-1666030"></a>

## boost::hash2::detail::hash_append_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 319 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_tuple(Hash & h,Flavor const & f,T const & v,mp11::integer_sequence<std::size_t,J...>)
```

AST · строки 319–324

```
321 Объявляет — using std::get;
322 Объявляет — int a[] = { ((void)hash2::hash_append( h, f, get<J>(v) ), 0)... };
323 Операция — (void)a
```

<a id="sym-1666031"></a>

## boost::hash2::detail::hash_append_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 326 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::hash_append_tuple(Hash & h,Flavor const & f,T const &,mp11::integer_sequence<std::size_t>)
```

Передаёт управление hash2::hash_append с аргументами  h, f, '\x00' . Сам вызов записан как отдельная инструкция.

AST · строки 326–330

```
329 Вызывает hash2::hash_append( h, f, '\x00' )
```

<a id="sym-1666032"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 335 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<!container_hash::is_range<T>::value && container_hash::is_tuple_like<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 335–339

```
337 Операция — using Seq = mp11::make_index_sequence<std::tuple_size<T>::value>;
338 Вызывает detail::hash_append_tuple( h, f, v, Seq() )
```

<a id="sym-1666033"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 353 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<container_hash::is_described_class<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 353–384

```
355 Операция — static_assert( !std::is_union<T>::value, "Described unions are not supported" );
357 Объявляет — std::size_t r = 0;
359 Операция — using Bd = describe::describe_bases<T, describe::mod_any_access>;
361 Вызывает mp11::mp_for_each<Bd>([&](auto D){ using B = typename decltype(D)::type; hash2::hash_append( h, f, (B const&)v ); ++r; })
369 Операция — using Md = describe::describe_members<T, describe::mod_any_access>;
371 Вызывает mp11::mp_for_each<Md>([&](auto D){ hash2::hash_append( h, f, v.*D.pointer ); ++r; })
380 Если ( r == 0 )
382   Вызывает hash2::hash_append( h, f, '\x00' )
```

<a id="sym-1666034"></a>

## boost::hash2::detail::do_hash_append::__anon90ca70800102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 361 · function

```
boost::hash2::detail::do_hash_append::__anon90ca70800102(auto D)
```

Лямбда AST · строки 361–367

```
361 Захват лямбды — [&]
363 Операция — using B = typename decltype(D)::type;
364 Вызывает hash2::hash_append( h, f, (B const&)v )
365 Операция — ++r
```

<a id="sym-1666035"></a>

## boost::hash2::detail::do_hash_append::__anon90ca70800202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 371 · function

```
boost::hash2::detail::do_hash_append::__anon90ca70800202(auto D)
```

Лямбда AST · строки 371–376

```
371 Захват лямбды — [&]
373 Вызывает hash2::hash_append( h, f, v.*D.pointer )
374 Операция — ++r
```

<a id="sym-1666036"></a>

## boost::hash2::hash_append_provider::hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 403 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_provider::hash_append(Hash & h,Flavor const & f,T const & v)
```

Передаёт управление hash2::hash_append с аргументами  h, f, v . Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает hash2::hash_append( h, f, v )
```

<a id="sym-1666037"></a>

## boost::hash2::hash_append_provider::hash_append_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 409 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_provider::hash_append_range(Hash & h,Flavor const & f,It first,It last)
```

Передаёт управление hash2::hash_append_range с аргументами  h, f, first, last . Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает hash2::hash_append_range( h, f, first, last )
```

<a id="sym-1666038"></a>

## boost::hash2::hash_append_provider::hash_append_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 415 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_provider::hash_append_size(Hash & h,Flavor const & f,T const & v)
```

Передаёт управление hash2::hash_append_size с аргументами  h, f, v . Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает hash2::hash_append_size( h, f, v )
```

<a id="sym-1666039"></a>

## boost::hash2::hash_append_provider::hash_append_range_and_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 421 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_provider::hash_append_range_and_size(Hash & h,Flavor const & f,It first,It last)
```

Передаёт управление hash2::hash_append_range_and_size с аргументами  h, f, first, last . Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает hash2::hash_append_range_and_size( h, f, first, last )
```

<a id="sym-1666040"></a>

## boost::hash2::hash_append_provider::hash_append_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 427 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_provider::hash_append_unordered_range(Hash & h,Flavor const & f,It first,It last)
```

Передаёт управление hash2::hash_append_unordered_range с аргументами  h, f, first, last . Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает hash2::hash_append_unordered_range( h, f, first, last )
```

<a id="sym-1666041"></a>

## boost::hash2::detail::do_hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 439 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<detail::has_tag_invoke<T>::value,void>::type boost::hash2::detail::do_hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 439–442

```
441 Вызывает tag_invoke( hash_append_tag(), hash_append_provider(), h, f, &v )
```

<a id="sym-1666042"></a>

## boost::hash2::hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append.hpp, строка 449 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append(Hash & h,Flavor const & f,T const & v)
```

AST · строки 449–459

```
451 Если ( !detail::is_constant_evaluated() && is_contiguously_hashable<T, Flavor::byte_order>::value )
453   Вызывает h.update( &v, sizeof(T) )
455 Иначе
457   Вызывает detail::do_hash_append( h, f, v )
```

<a id="sym-1666043"></a>

## boost::hash2::hash_append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append_fwd.hpp, строка 22 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append(Hash & h,Flavor const & f,T const & v)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666042)

<a id="sym-1666044"></a>

## boost::hash2::hash_append_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append_fwd.hpp, строка 23 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_range(Hash & h,Flavor const & f,It first,It last)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666012)

<a id="sym-1666045"></a>

## boost::hash2::hash_append_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append_fwd.hpp, строка 24 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_size(Hash & h,Flavor const & f,T const & v)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666013)

<a id="sym-1666046"></a>

## boost::hash2::hash_append_range_and_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append_fwd.hpp, строка 25 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_range_and_size(Hash & h,Flavor const & f,It first,It last)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666016)

<a id="sym-1666047"></a>

## boost::hash2::hash_append_unordered_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hash_append_fwd.hpp, строка 26 · prototype

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hash_append_unordered_range(Hash & h,Flavor const & f,It first,It last)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666017)

<a id="sym-1666048"></a>

## boost::hash2::hmac::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 52 · function

```
BOOST_HASH2_HMAC_CONSTEXPR void boost::hash2::hmac::init(unsigned char const * p,std::size_t n)
```

AST · строки 52–89

```
54 Объявляет — constexpr std::size_t m = block_size;
56 Объявляет — unsigned char key[ m ] = {};
58 Если ( n == 0 )
62 Иначе
62   Если ( n <= m )
64     Вызывает detail::memcpy( key, p, n )
66   Иначе
68     Объявляет — H h;
69     Вызывает h.update( p, n )
71     Объявляет — result_type r = h.result();
73     Вызывает detail::memcpy( key, &r[0], m < r.size()? m: r.size() )
76 Цикл — for( std::size_t i = 0; i < m; ++i )
78   Записывает в key[ i ] значение static_cast<unsigned char>( key[ i ] ^ 0x36 )
81 Вызывает inner_.update( key, m )
83 Цикл — for( std::size_t i = 0; i < m; ++i )
85   Записывает в key[ i ] значение static_cast<unsigned char>( key[ i ] ^ 0x36 ^ 0x5C )
88 Вызывает outer_.update( key, m )
```

<a id="sym-1666049"></a>

## boost::hash2::hmac::hmac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 93 · function

```
BOOST_HASH2_HMAC_CONSTEXPR boost::hash2::hmac::hmac()
```

Передаёт управление init с аргументами  0, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает init( 0, 0 )
```

<a id="sym-1666050"></a>

## boost::hash2::hmac::hmac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 98 · function

```
BOOST_HASH2_HMAC_CONSTEXPR boost::hash2::hmac::hmac(std::uint64_t seed)
```

AST · строки 98–111

```
100 Если ( seed == 0 )
102   Вызывает init( 0, 0 )
104 Иначе
106   Объявляет — unsigned char tmp[ 8 ] = {};
107   Вызывает detail::write64le( tmp, seed )
109   Вызывает init( tmp, 8 )
```

<a id="sym-1666051"></a>

## boost::hash2::hmac::hmac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 113 · function

```
BOOST_HASH2_HMAC_CONSTEXPR boost::hash2::hmac::hmac(unsigned char const * p,std::size_t n)
```

Передаёт управление init с аргументами  p, n . Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает init( p, n )
```

<a id="sym-1666052"></a>

## boost::hash2::hmac::hmac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 118 · function

```
boost::hash2::hmac::hmac(void const * p,std::size_t n)
```

AST · строки 118–121

```
120 Вызывает init( static_cast<unsigned char const*>( p ), n )
```

<a id="sym-1666053"></a>

## boost::hash2::hmac::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 123 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::hmac::update(unsigned char const * p,std::size_t n)
```

Передаёт управление inner_.update с аргументами  p, n . Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает inner_.update( p, n )
```

<a id="sym-1666054"></a>

## boost::hash2::hmac::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 128 · function

```
void boost::hash2::hmac::update(void const * pv,std::size_t n)
```

Передаёт управление inner_.update с аргументами  pv, n . Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает inner_.update( pv, n )
```

<a id="sym-1666055"></a>

## boost::hash2::hmac::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/hmac.hpp, строка 133 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::hmac::result()
```

AST · строки 133–140

```
135 Объявляет — result_type r = inner_.result();
137 Вызывает outer_.update( &r[0], r.size() )
139 Возвращает outer_.result()
```

<a id="sym-1666056"></a>

## boost::hash2::murmur3_32::mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 42 · function

```
BOOST_FORCEINLINE void boost::hash2::murmur3_32::mix(std::uint32_t & h,std::uint32_t k)
```

AST · строки 42–51

```
44 Обновляет k операцией *= с c1
45 Записывает в k значение detail::rotl( k, 15 )
46 Обновляет k операцией *= с c2
48 Обновляет h операцией ^= с k
49 Записывает в h значение detail::rotl( h, 13 )
50 Записывает в h значение h * 5 + 0xe6546b64
```

<a id="sym-1666057"></a>

## boost::hash2::murmur3_32::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 53 · function

```
void boost::hash2::murmur3_32::update_(unsigned char const * p,std::size_t m)
```

AST · строки 53–64

```
55 Объявляет — std::uint32_t h = h_;
57 Цикл — for( std::size_t i = 0; i < m; ++i, p += 4 )
59   Объявляет — std::uint32_t k = detail::read32le( p );
60   Вызывает mix( h, k )
63 Записывает в h_ значение h
```

<a id="sym-1666058"></a>

## boost::hash2::murmur3_32::murmur3_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 71 · function

```
boost::hash2::murmur3_32::murmur3_32(std::uint64_t seed=0)
```

AST · строки 71–81

```
71 Инициализирует — : m_( 0 ), n_( 0 )
73 Записывает в h_ значение static_cast<std::uint32_t>( seed )
75 Объявляет — std::uint32_t k = static_cast<std::uint32_t>( seed >> 32 );
77 Если ( k != 0 )
79   Вызывает mix( h_, k )
```

<a id="sym-1666059"></a>

## boost::hash2::murmur3_32::murmur3_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 83 · function

```
boost::hash2::murmur3_32::murmur3_32(unsigned char const * p,std::size_t n)
```

AST · строки 83–106

```
83 Инициализирует — : m_( 0 ), n_( 0 )
85 Если ( n == 0 )
87   Записывает в h_ значение 0
89 Иначе
89   Если ( n <= 4 )
91     Объявляет — unsigned char q[ 4 ] = {};
92     Вызывает std::memcpy( q, p, n )
94     Записывает в h_ значение detail::read32le( q )
96   Иначе
98     Записывает в h_ значение detail::read32le( p )
100     Обновляет p операцией += с 4
101     Обновляет n операцией -= с 4
103     Вызывает update( p, n )
104     Вызывает result()
```

<a id="sym-1666060"></a>

## boost::hash2::murmur3_32::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 108 · function

```
void boost::hash2::murmur3_32::update(void const * pv,std::size_t n)
```

AST · строки 108–161

```
110 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
112 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
114 Если ( n == 0 )
114   Завершает вызов без значения
116 Обновляет n_ операцией += с n
118 Если ( m_ > 0 )
120   Объявляет — std::size_t k = 4 - m_;
122   Если ( n < k )
124     Записывает в k значение n
127   Вызывает std::memcpy( buffer_ + m_, p, k )
129   Обновляет p операцией += с k
130   Обновляет n операцией -= с k
131   Обновляет m_ операцией += с k
133   Если ( m_ < 4 )
133     Завершает вызов без значения
135   Вызывает BOOST_ASSERT( m_ == 4 )
137   Вызывает update_( buffer_, 1 )
138   Записывает в m_ значение 0
141 Вызывает BOOST_ASSERT( m_ == 0 )
144 Объявляет — std::size_t k = n / 4;
146 Вызывает update_( p, k )
148 Обновляет p операцией += с 4 * k
149 Обновляет n операцией -= с 4 * k
152 Вызывает BOOST_ASSERT( n < 4 )
154 Если ( n > 0 )
156   Вызывает std::memcpy( buffer_, p, n )
157   Записывает в m_ значение n
160 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
```

<a id="sym-1666061"></a>

## boost::hash2::murmur3_32::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 163 · function

```
std::uint32_t boost::hash2::murmur3_32::result()
```

AST · строки 163–212

```
165 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
170 Объявляет — std::uint32_t k = 0;
172 Выбор ветви — switch( m_ )
174   Ветка 1
176     Записывает в k значение buffer_[0]
177     Выходит из ближайшего цикла или switch — break;
179   Ветка 2
181     Записывает в k значение buffer_[0] + (buffer_[1] << 8)
182     Выходит из ближайшего цикла или switch — break;
184   Ветка 3
186     Записывает в k значение buffer_[0] + (buffer_[1] << 8) + (buffer_[2] << 16)
187     Выходит из ближайшего цикла или switch — break;
190 Обновляет k операцией *= с c1
191 Записывает в k значение detail::rotl( k, 15 )
192 Обновляет k операцией *= с c2
194 Объявляет — std::uint32_t h = h_;
196 Обновляет h операцией ^= с k
197 Обновляет h операцией ^= с static_cast<std::uint32_t>( n_ )
199 Обновляет h операцией ^= с h >> 16
200 Обновляет h операцией *= с 0x85ebca6b
201 Обновляет h операцией ^= с h >> 13
202 Обновляет h операцией *= с 0xc2b2ae35
203 Обновляет h операцией ^= с h >> 16
205 Обновляет n_ операцией += с 4 - m_
206 Записывает в m_ значение 0
209 Вызывает std::memset( buffer_, 0, 4 )
211 Возвращает h
```

<a id="sym-1666062"></a>

## boost::hash2::murmur3_128::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 233 · function

```
void boost::hash2::murmur3_128::update_(unsigned char const * p,std::size_t k)
```

AST · строки 233–252

```
235 Объявляет — std::uint64_t h1 = h1_, h2 = h2_;
237 Цикл — for( std::size_t i = 0; i < k; ++i, p += 16 )
239   Объявляет — std::uint64_t k1 = detail::read64le( p + 0 );
240   Объявляет — std::uint64_t k2 = detail::read64le( p + 8 );
242   Обновляет k1 операцией *= с c1
242   Записывает в k1 значение detail::rotl( k1, 31 )
242   Обновляет k1 операцией *= с c2
242   Обновляет h1 операцией ^= с k1
244   Записывает в h1 значение detail::rotl( h1, 27 )
244   Обновляет h1 операцией += с h2
244   Записывает в h1 значение h1 * 5 + 0x52dce729
246   Обновляет k2 операцией *= с c2
246   Записывает в k2 значение detail::rotl( k2, 33 )
246   Обновляет k2 операцией *= с c1
246   Обновляет h2 операцией ^= с k2
248   Записывает в h2 значение detail::rotl( h2, 31 )
248   Обновляет h2 операцией += с h1
248   Записывает в h2 значение h2 * 5 + 0x38495ab5
251 Записывает в h1_ значение h1
251 Записывает в h2_ значение h2
```

<a id="sym-1666063"></a>

## boost::hash2::murmur3_128::fmix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 254 · function

```
std::uint64_t boost::hash2::murmur3_128::fmix(std::uint64_t k)
```

AST · строки 254–263

```
256 Обновляет k операцией ^= с k >> 33
257 Обновляет k операцией *= с 0xff51afd7ed558ccdull
258 Обновляет k операцией ^= с k >> 33
259 Обновляет k операцией *= с 0xc4ceb9fe1a85ec53ull
260 Обновляет k операцией ^= с k >> 33
262 Возвращает k
```

<a id="sym-1666064"></a>

## boost::hash2::murmur3_128::murmur3_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 270 · function

```
boost::hash2::murmur3_128::murmur3_128(std::uint64_t seed=0)
```

AST · строки 270–274

```
270 Инициализирует — : m_( 0 ), n_( 0 )
272 Записывает в h1_ значение seed
273 Записывает в h2_ значение seed
```

<a id="sym-1666065"></a>

## boost::hash2::murmur3_128::murmur3_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 276 · function

```
boost::hash2::murmur3_128::murmur3_128(std::uint64_t seed1,std::uint64_t seed2)
```

AST · строки 276–280

```
276 Инициализирует — : m_( 0 ), n_( 0 )
278 Записывает в h1_ значение seed1
279 Записывает в h2_ значение seed2
```

<a id="sym-1666066"></a>

## boost::hash2::murmur3_128::murmur3_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 282 · function

```
boost::hash2::murmur3_128::murmur3_128(unsigned char const * p,std::size_t n)
```

AST · строки 282–314

```
282 Инициализирует — : m_( 0 ), n_( 0 )
284 Если ( n == 0 )
286   Записывает в h1_ значение h2_ = 0
288 Иначе
288   Если ( n <= 8 )
290     Объявляет — unsigned char q[ 8 ] = {};
291     Вызывает std::memcpy( q, p, n )
293     Записывает в h1_ значение h2_ = detail::read64le( q )
295   Иначе
295     Если ( n <= 16 )
297       Объявляет — unsigned char q[ 18 ] = {};
298       Вызывает std::memcpy( q, p, n )
300       Записывает в h1_ значение detail::read64le( q + 0 )
301       Записывает в h2_ значение detail::read64le( q + 8 )
303     Иначе
305       Записывает в h1_ значение detail::read64le( p + 0 )
306       Записывает в h2_ значение detail::read64le( p + 8 )
308       Обновляет p операцией += с 16
309       Обновляет n операцией -= с 16
311       Вызывает update( p, n )
312       Вызывает result()
```

<a id="sym-1666067"></a>

## boost::hash2::murmur3_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 316 · function

```
void boost::hash2::murmur3_128::update(void const * pv,std::size_t n)
```

AST · строки 316–369

```
318 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
320 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
322 Если ( n == 0 )
322   Завершает вызов без значения
324 Обновляет n_ операцией += с n
326 Если ( m_ > 0 )
328   Объявляет — std::size_t k = 16 - m_;
330   Если ( n < k )
332     Записывает в k значение n
335   Вызывает std::memcpy( buffer_ + m_, p, k )
337   Обновляет p операцией += с k
338   Обновляет n операцией -= с k
339   Обновляет m_ операцией += с k
341   Если ( m_ < 16 )
341     Завершает вызов без значения
343   Вызывает BOOST_ASSERT( m_ == 16 )
345   Вызывает update_( buffer_, 1 )
346   Записывает в m_ значение 0
349 Вызывает BOOST_ASSERT( m_ == 0 )
352 Объявляет — std::size_t k = n / 16;
354 Вызывает update_( p, k )
356 Обновляет p операцией += с 16 * k
357 Обновляет n операцией -= с 16 * k
360 Вызывает BOOST_ASSERT( n < 16 )
362 Если ( n > 0 )
364   Вызывает std::memcpy( buffer_, p, n )
365   Записывает в m_ значение n
368 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
```

<a id="sym-1666068"></a>

## boost::hash2::murmur3_128::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/murmur3.hpp, строка 371 · function

```
result_type boost::hash2::murmur3_128::result()
```

AST · строки 371–409

```
373 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
375 Вызывает std::memset( buffer_ + m_, 0, 16 - m_ )
377 Объявляет — std::uint64_t h1 = h1_, h2 = h2_;
379 Объявляет — std::uint64_t k1 = detail::read64le( buffer_ + 0 );
380 Объявляет — std::uint64_t k2 = detail::read64le( buffer_ + 8 );
382 Обновляет k1 операцией *= с c1
382 Записывает в k1 значение detail::rotl( k1, 31 )
382 Обновляет k1 операцией *= с c2
382 Обновляет h1 операцией ^= с k1
383 Обновляет k2 операцией *= с c2
383 Записывает в k2 значение detail::rotl( k2, 33 )
383 Обновляет k2 операцией *= с c1
383 Обновляет h2 операцией ^= с k2
385 Обновляет h1 операцией ^= с n_
386 Обновляет h2 операцией ^= с n_
388 Обновляет h1 операцией += с h2
389 Обновляет h2 операцией += с h1
391 Записывает в h1 значение fmix( h1 )
392 Записывает в h2 значение fmix( h2 )
394 Обновляет h1 операцией += с h2
395 Обновляет h2 операцией += с h1
397 Обновляет n_ операцией += с 16 - m_
398 Записывает в m_ значение 0
401 Вызывает std::memset( buffer_, 0, 16 )
403 Объявляет — result_type r;
405 Вызывает detail::write64le( &r[ 0 ], h1 )
406 Вызывает detail::write64le( &r[ 8 ], h2 )
408 Возвращает r
```

<a id="sym-1666069"></a>

## boost::hash2::spooky2_128::short_mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 44 · function

```
void boost::hash2::spooky2_128::short_mix(std::uint64_t & h0,std::uint64_t & h1,std::uint64_t & h2,std::uint64_t & h3)
```

AST · строки 44–58

```
46 Записывает в h2 значение detail::rotl( h2, 50 )
46 Обновляет h2 операцией += с h3
46 Обновляет h0 операцией ^= с h2
47 Записывает в h3 значение detail::rotl( h3, 52 )
47 Обновляет h3 операцией += с h0
47 Обновляет h1 операцией ^= с h3
48 Записывает в h0 значение detail::rotl( h0, 30 )
48 Обновляет h0 операцией += с h1
48 Обновляет h2 операцией ^= с h0
49 Записывает в h1 значение detail::rotl( h1, 41 )
49 Обновляет h1 операцией += с h2
49 Обновляет h3 операцией ^= с h1
50 Записывает в h2 значение detail::rotl( h2, 54 )
50 Обновляет h2 операцией += с h3
50 Обновляет h0 операцией ^= с h2
51 Записывает в h3 значение detail::rotl( h3, 48 )
51 Обновляет h3 операцией += с h0
51 Обновляет h1 операцией ^= с h3
52 Записывает в h0 значение detail::rotl( h0, 38 )
52 Обновляет h0 операцией += с h1
52 Обновляет h2 операцией ^= с h0
53 Записывает в h1 значение detail::rotl( h1, 37 )
53 Обновляет h1 операцией += с h2
53 Обновляет h3 операцией ^= с h1
54 Записывает в h2 значение detail::rotl( h2, 62 )
54 Обновляет h2 операцией += с h3
54 Обновляет h0 операцией ^= с h2
55 Записывает в h3 значение detail::rotl( h3, 34 )
55 Обновляет h3 операцией += с h0
55 Обновляет h1 операцией ^= с h3
56 Записывает в h0 значение detail::rotl( h0, 5 )
56 Обновляет h0 операцией += с h1
56 Обновляет h2 операцией ^= с h0
57 Записывает в h1 значение detail::rotl( h1, 36 )
57 Обновляет h1 операцией += с h2
57 Обновляет h3 операцией ^= с h1
```

<a id="sym-1666070"></a>

## boost::hash2::spooky2_128::short_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 60 · function

```
void boost::hash2::spooky2_128::short_end(std::uint64_t & h0,std::uint64_t & h1,std::uint64_t & h2,std::uint64_t & h3)
```

AST · строки 60–73

```
62 Обновляет h3 операцией ^= с h2
62 Записывает в h2 значение detail::rotl( h2, 15 )
62 Обновляет h3 операцией += с h2
63 Обновляет h0 операцией ^= с h3
63 Записывает в h3 значение detail::rotl( h3, 52 )
63 Обновляет h0 операцией += с h3
64 Обновляет h1 операцией ^= с h0
64 Записывает в h0 значение detail::rotl( h0, 26 )
64 Обновляет h1 операцией += с h0
65 Обновляет h2 операцией ^= с h1
65 Записывает в h1 значение detail::rotl( h1, 51 )
65 Обновляет h2 операцией += с h1
66 Обновляет h3 операцией ^= с h2
66 Записывает в h2 значение detail::rotl( h2, 28 )
66 Обновляет h3 операцией += с h2
67 Обновляет h0 операцией ^= с h3
67 Записывает в h3 значение detail::rotl( h3, 9 )
67 Обновляет h0 операцией += с h3
68 Обновляет h1 операцией ^= с h0
68 Записывает в h0 значение detail::rotl( h0, 47 )
68 Обновляет h1 операцией += с h0
69 Обновляет h2 операцией ^= с h1
69 Записывает в h1 значение detail::rotl( h1, 54 )
69 Обновляет h2 операцией += с h1
70 Обновляет h3 операцией ^= с h2
70 Записывает в h2 значение detail::rotl( h2, 32 )
70 Обновляет h3 операцией += с h2
71 Обновляет h0 операцией ^= с h3
71 Записывает в h3 значение detail::rotl( h3, 25 )
71 Обновляет h0 операцией += с h3
72 Обновляет h1 операцией ^= с h0
72 Записывает в h0 значение detail::rotl( h0, 63 )
72 Обновляет h1 операцией += с h0
```

<a id="sym-1666071"></a>

## boost::hash2::spooky2_128::short_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 75 · function

```
void boost::hash2::spooky2_128::short_hash(unsigned char const * p,std::size_t n,std::uint64_t & hash1,std::uint64_t & hash2)
```

AST · строки 75–131

```
77 Объявляет — std::uint64_t a = hash1;
78 Объявляет — std::uint64_t b = hash2;
79 Объявляет — std::uint64_t c = sc_const;
80 Объявляет — std::uint64_t d = sc_const;
82 Объявляет — std::size_t m = n;
84 Цикл с условием — while( m >= 32 )
86   Обновляет c операцией += с detail::read64le( p + 0 )
87   Обновляет d операцией += с detail::read64le( p + 8 )
89   Вызывает short_mix( a, b, c, d )
91   Обновляет a операцией += с detail::read64le( p + 16 )
92   Обновляет b операцией += с detail::read64le( p + 24 )
94   Обновляет p операцией += с 32
95   Обновляет m операцией -= с 32
98 Если ( m >= 16 )
100   Обновляет c операцией += с detail::read64le( p + 0 )
101   Обновляет d операцией += с detail::read64le( p + 8 )
103   Вызывает short_mix( a, b, c, d )
105   Обновляет p операцией += с 16
106   Обновляет m операцией -= с 16
109 Если ( m == 0 )
111   Обновляет c операцией += с sc_const
112   Обновляет d операцией += с sc_const
114 Иначе
116   Вызывает BOOST_ASSERT( m < 16 )
118   Объявляет — unsigned char tmp[ 16 ] = { 0 };
119   Вызывает std::memcpy( tmp, p, m )
121   Обновляет c операцией += с detail::read64le( tmp + 0 )
122   Обновляет d операцией += с detail::read64le( tmp + 8 )
125 Обновляет d операцией += с static_cast<std::uint64_t>( n ) << 56
127 Вызывает short_end( a, b, c, d )
129 Записывает в hash1 значение a
130 Записывает в hash2 значение b
```

<a id="sym-1666072"></a>

## boost::hash2::spooky2_128::mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 135 · function

```
void boost::hash2::spooky2_128::mix(unsigned char const * p,std::uint64_t & s0,std::uint64_t & s1,std::uint64_t & s2,std::uint64_t & s3,std::uint64_t & s4,std::uint64_t & s5,std::uint64_t & s6,std::uint64_t & s7,std::uint64_t & s8,std::uint64_t & s9,std::uint64_t & s10,std::uint64_t & s11)
```

AST · строки 135–152

```
140 Обновляет s0 операцией += с detail::read64le( p + 0 )
140 Обновляет s2 операцией ^= с s10
140 Обновляет s11 операцией ^= с s0
140 Записывает в s0 значение detail::rotl( s0, 11 )
140 Обновляет s11 операцией += с s1
141 Обновляет s1 операцией += с detail::read64le( p + 8 )
141 Обновляет s3 операцией ^= с s11
141 Обновляет s0 операцией ^= с s1
141 Записывает в s1 значение detail::rotl( s1, 32 )
141 Обновляет s0 операцией += с s2
142 Обновляет s2 операцией += с detail::read64le( p + 16 )
142 Обновляет s4 операцией ^= с s0
142 Обновляет s1 операцией ^= с s2
142 Записывает в s2 значение detail::rotl( s2, 43 )
142 Обновляет s1 операцией += с s3
143 Обновляет s3 операцией += с detail::read64le( p + 24 )
143 Обновляет s5 операцией ^= с s1
143 Обновляет s2 операцией ^= с s3
143 Записывает в s3 значение detail::rotl( s3, 31 )
143 Обновляет s2 операцией += с s4
144 Обновляет s4 операцией += с detail::read64le( p + 32 )
144 Обновляет s6 операцией ^= с s2
144 Обновляет s3 операцией ^= с s4
144 Записывает в s4 значение detail::rotl( s4, 17 )
144 Обновляет s3 операцией += с s5
145 Обновляет s5 операцией += с detail::read64le( p + 40 )
145 Обновляет s7 операцией ^= с s3
145 Обновляет s4 операцией ^= с s5
145 Записывает в s5 значение detail::rotl( s5, 28 )
145 Обновляет s4 операцией += с s6
146 Обновляет s6 операцией += с detail::read64le( p + 48 )
146 Обновляет s8 операцией ^= с s4
146 Обновляет s5 операцией ^= с s6
146 Записывает в s6 значение detail::rotl( s6, 39 )
146 Обновляет s5 операцией += с s7
147 Обновляет s7 операцией += с detail::read64le( p + 56 )
147 Обновляет s9 операцией ^= с s5
147 Обновляет s6 операцией ^= с s7
147 Записывает в s7 значение detail::rotl( s7, 57 )
147 Обновляет s6 операцией += с s8
148 Обновляет s8 операцией += с detail::read64le( p + 64 )
148 Обновляет s10 операцией ^= с s6
148 Обновляет s7 операцией ^= с s8
148 Записывает в s8 значение detail::rotl( s8, 55 )
148 Обновляет s7 операцией += с s9
149 Обновляет s9 операцией += с detail::read64le( p + 72 )
149 Обновляет s11 операцией ^= с s7
149 Обновляет s8 операцией ^= с s9
149 Записывает в s9 значение detail::rotl( s9, 54 )
149 Обновляет s8 операцией += с s10
150 Обновляет s10 операцией += с detail::read64le( p + 80 )
150 Обновляет s0 операцией ^= с s8
150 Обновляет s9 операцией ^= с s10
150 Записывает в s10 значение detail::rotl( s10, 22 )
150 Обновляет s9 операцией += с s11
151 Обновляет s11 операцией += с detail::read64le( p + 88 )
151 Обновляет s1 операцией ^= с s9
151 Обновляет s10 операцией ^= с s11
151 Записывает в s11 значение detail::rotl( s11, 46 )
151 Обновляет s10 операцией += с s0
```

<a id="sym-1666073"></a>

## boost::hash2::spooky2_128::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 154 · function

```
void boost::hash2::spooky2_128::update_(unsigned char const * p,std::size_t k)
```

AST · строки 154–186

```
156 Объявляет — std::uint64_t h0 = v_[ 0];
157 Объявляет — std::uint64_t h1 = v_[ 1];
158 Объявляет — std::uint64_t h2 = v_[ 2];
159 Объявляет — std::uint64_t h3 = v_[ 3];
160 Объявляет — std::uint64_t h4 = v_[ 4];
161 Объявляет — std::uint64_t h5 = v_[ 5];
162 Объявляет — std::uint64_t h6 = v_[ 6];
163 Объявляет — std::uint64_t h7 = v_[ 7];
164 Объявляет — std::uint64_t h8 = v_[ 8];
165 Объявляет — std::uint64_t h9 = v_[ 9];
166 Объявляет — std::uint64_t h10 = v_[10];
167 Объявляет — std::uint64_t h11 = v_[11];
169 Цикл — for( std::size_t i = 0; i < k; ++i, p += 96 )
171   Вызывает mix( p, h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
174 Записывает в v_[ 0] значение h0
175 Записывает в v_[ 1] значение h1
176 Записывает в v_[ 2] значение h2
177 Записывает в v_[ 3] значение h3
178 Записывает в v_[ 4] значение h4
179 Записывает в v_[ 5] значение h5
180 Записывает в v_[ 6] значение h6
181 Записывает в v_[ 7] значение h7
182 Записывает в v_[ 8] значение h8
183 Записывает в v_[ 9] значение h9
184 Записывает в v_[10] значение h10
185 Записывает в v_[11] значение h11
```

<a id="sym-1666074"></a>

## boost::hash2::spooky2_128::end_partial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 188 · function

```
void boost::hash2::spooky2_128::end_partial(std::uint64_t & h0,std::uint64_t & h1,std::uint64_t & h2,std::uint64_t & h3,std::uint64_t & h4,std::uint64_t & h5,std::uint64_t & h6,std::uint64_t & h7,std::uint64_t & h8,std::uint64_t & h9,std::uint64_t & h10,std::uint64_t & h11)
```

AST · строки 188–205

```
193 Обновляет h11 операцией += с h1
193 Обновляет h2 операцией ^= с h11
193 Записывает в h1 значение detail::rotl( h1, 44 )
194 Обновляет h0 операцией += с h2
194 Обновляет h3 операцией ^= с h0
194 Записывает в h2 значение detail::rotl( h2, 15 )
195 Обновляет h1 операцией += с h3
195 Обновляет h4 операцией ^= с h1
195 Записывает в h3 значение detail::rotl( h3, 34 )
196 Обновляет h2 операцией += с h4
196 Обновляет h5 операцией ^= с h2
196 Записывает в h4 значение detail::rotl( h4, 21)
197 Обновляет h3 операцией += с h5
197 Обновляет h6 операцией ^= с h3
197 Записывает в h5 значение detail::rotl( h5, 38)
198 Обновляет h4 операцией += с h6
198 Обновляет h7 операцией ^= с h4
198 Записывает в h6 значение detail::rotl( h6, 33)
199 Обновляет h5 операцией += с h7
199 Обновляет h8 операцией ^= с h5
199 Записывает в h7 значение detail::rotl( h7, 10)
200 Обновляет h6 операцией += с h8
200 Обновляет h9 операцией ^= с h6
200 Записывает в h8 значение detail::rotl( h8, 13)
201 Обновляет h7 операцией += с h9
201 Обновляет h10 операцией ^= с h7
201 Записывает в h9 значение detail::rotl( h9, 38)
202 Обновляет h8 операцией += с h10
202 Обновляет h11 операцией ^= с h8
202 Записывает в h10 значение detail::rotl( h10, 53)
203 Обновляет h9 операцией += с h11
203 Обновляет h0 операцией ^= с h9
203 Записывает в h11 значение detail::rotl( h11, 42)
204 Обновляет h10 операцией += с h0
204 Обновляет h1 операцией ^= с h10
204 Записывает в h0 значение detail::rotl( h0, 54)
```

<a id="sym-1666075"></a>

## boost::hash2::spooky2_128::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 207 · function

```
void boost::hash2::spooky2_128::end(unsigned char const * p,std::uint64_t & h0,std::uint64_t & h1,std::uint64_t & h2,std::uint64_t & h3,std::uint64_t & h4,std::uint64_t & h5,std::uint64_t & h6,std::uint64_t & h7,std::uint64_t & h8,std::uint64_t & h9,std::uint64_t & h10,std::uint64_t & h11)
```

AST · строки 207–228

```
212 Обновляет h0 операцией += с detail::read64le( p + 0 )
213 Обновляет h1 операцией += с detail::read64le( p + 8 )
214 Обновляет h2 операцией += с detail::read64le( p + 16 )
215 Обновляет h3 операцией += с detail::read64le( p + 24 )
216 Обновляет h4 операцией += с detail::read64le( p + 32 )
217 Обновляет h5 операцией += с detail::read64le( p + 40 )
218 Обновляет h6 операцией += с detail::read64le( p + 48 )
219 Обновляет h7 операцией += с detail::read64le( p + 56 )
220 Обновляет h8 операцией += с detail::read64le( p + 64 )
221 Обновляет h9 операцией += с detail::read64le( p + 72 )
222 Обновляет h10 операцией += с detail::read64le( p + 80 )
223 Обновляет h11 операцией += с detail::read64le( p + 88 )
225 Вызывает end_partial( h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
226 Вызывает end_partial( h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
227 Вызывает end_partial( h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
```

<a id="sym-1666076"></a>

## boost::hash2::spooky2_128::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 230 · function

```
void boost::hash2::spooky2_128::init(std::uint64_t seed1,std::uint64_t seed2)
```

AST · строки 230–235

```
232 Записывает в v_[ 0 ] значение v_[ 3 ] = v_[ 6 ] = v_[ 9 ] = seed1
233 Записывает в v_[ 1 ] значение v_[ 4 ] = v_[ 7 ] = v_[ 10 ] = seed2
234 Записывает в v_[ 2 ] значение v_[ 5 ] = v_[ 8 ] = v_[ 11 ] = sc_const
```

<a id="sym-1666077"></a>

## boost::hash2::spooky2_128::spooky2_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 242 · function

```
boost::hash2::spooky2_128::spooky2_128(std::uint64_t seed1=0,std::uint64_t seed2=0)
```

AST · строки 242–245

```
242 Инициализирует — : m_( 0 ), n_( 0 )
244 Вызывает init( seed1, seed2 )
```

<a id="sym-1666078"></a>

## boost::hash2::spooky2_128::spooky2_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 247 · function

```
boost::hash2::spooky2_128::spooky2_128(unsigned char const * p,std::size_t n)
```

AST · строки 247–276

```
247 Инициализирует — : m_( 0 ), n_( 0 )
249 Если ( n == 0 )
251   Вызывает init( 0, 0 )
253 Иначе
253   Если ( n <= 16 )
255     Объявляет — unsigned char q[ 18 ] = {};
256     Вызывает std::memcpy( q, p, n )
258     Объявляет — std::uint64_t seed1 = detail::read64le( q + 0 );
259     Объявляет — std::uint64_t seed2 = detail::read64le( q + 8 );
261     Вызывает init( seed1, seed2 )
263   Иначе
265     Объявляет — std::uint64_t seed1 = detail::read64le( p + 0 );
266     Объявляет — std::uint64_t seed2 = detail::read64le( p + 8 );
268     Вызывает init( seed1, seed2 )
270     Обновляет p операцией += с 16
271     Обновляет n операцией -= с 16
273     Вызывает update( p, n )
274     Вызывает result()
```

<a id="sym-1666079"></a>

## boost::hash2::spooky2_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 278 · function

```
void boost::hash2::spooky2_128::update(void const * pv,std::size_t n)
```

AST · строки 278–331

```
280 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
282 Вызывает BOOST_ASSERT( m_ == n_ % N )
284 Если ( n == 0 )
284   Завершает вызов без значения
286 Обновляет n_ операцией += с n
288 Если ( m_ > 0 )
290   Объявляет — std::size_t k = N - m_;
292   Если ( n < k )
294     Записывает в k значение n
297   Вызывает std::memcpy( buffer_ + m_, p, k )
299   Обновляет p операцией += с k
300   Обновляет n операцией -= с k
301   Обновляет m_ операцией += с k
303   Если ( m_ < N )
303     Завершает вызов без значения
305   Вызывает BOOST_ASSERT( m_ == N )
307   Вызывает update_( buffer_, 2 )
308   Записывает в m_ значение 0
311 Вызывает BOOST_ASSERT( m_ == 0 )
314 Объявляет — std::size_t k = n / N;
316 Вызывает update_( p, k * 2 )
318 Обновляет p операцией += с k * N
319 Обновляет n операцией -= с k * N
322 Вызывает BOOST_ASSERT( n < N )
324 Если ( n > 0 )
326   Вызывает std::memcpy( buffer_, p, n )
327   Записывает в m_ значение n
330 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666080"></a>

## boost::hash2::spooky2_128::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/legacy/spooky2.hpp, строка 333 · function

```
result_type boost::hash2::spooky2_128::result()
```

AST · строки 333–405

```
335 Вызывает BOOST_ASSERT( m_ == n_ % N )
337 Объявляет — std::uint64_t h0 = v_[ 0 ];
338 Объявляет — std::uint64_t h1 = v_[ 1 ];
340 Если ( n_ < N )
342   Вызывает short_hash( buffer_, n_, h0, h1 )
344 Иначе
346   Объявляет — std::uint64_t h2 = v_[ 2 ];
347   Объявляет — std::uint64_t h3 = v_[ 3 ];
348   Объявляет — std::uint64_t h4 = v_[ 4 ];
349   Объявляет — std::uint64_t h5 = v_[ 5 ];
350   Объявляет — std::uint64_t h6 = v_[ 6 ];
351   Объявляет — std::uint64_t h7 = v_[ 7 ];
352   Объявляет — std::uint64_t h8 = v_[ 8 ];
353   Объявляет — std::uint64_t h9 = v_[ 9 ];
354   Объявляет — std::uint64_t h10 = v_[ 10 ];
355   Объявляет — std::uint64_t h11 = v_[ 11 ];
357   Объявляет — unsigned char * p = buffer_;
358   Объявляет — std::size_t m = m_;
360   Если ( m >= 96 )
362     Вызывает mix( p, h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
364     Обновляет p операцией += с 96
365     Обновляет m операцией -= с 96
368   Вызывает std::memset( p + m, 0, 96 - m )
369   Записывает в p[ 95 ] значение static_cast<unsigned char>( m & 0xFF )
371   Вызывает end( p, h0, h1, h2, h3, h4, h5, h6, h7, h8, h9, h10, h11 )
373   Записывает в v_[ 2 ] значение h2
374   Записывает в v_[ 3 ] значение h3
375   Записывает в v_[ 4 ] значение h4
376   Записывает в v_[ 5 ] значение h5
377   Записывает в v_[ 6 ] значение h6
378   Записывает в v_[ 7 ] значение h7
379   Записывает в v_[ 8 ] значение h8
380   Записывает в v_[ 9 ] значение h9
381   Записывает в v_[ 10 ] значение h10
382   Записывает в v_[ 11 ] значение h11
385 Записывает в v_[ 0 ] значение h0
386 Записывает в v_[ 1 ] значение h1
388 Обновляет n_ операцией += с N - m_
389 Записывает в m_ значение 0
391 Если ( n_ < N )
393   Записывает в n_ значение 0
397 Вызывает std::memset( buffer_, 0, N )
399 Объявляет — result_type r;
401 Вызывает detail::write64le( &r[ 0 ], h0 )
402 Вызывает detail::write64le( &r[ 8 ], h1 )
404 Возвращает r
```

<a id="sym-1666081"></a>

## boost::hash2::md5_128::F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 45 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::md5_128::F(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 45–48

```
47 Возвращает (x & y) | (~x & z)
```

<a id="sym-1666082"></a>

## boost::hash2::md5_128::G

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 50 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::md5_128::G(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 50–53

```
52 Возвращает (x & z) | (y & ~z)
```

<a id="sym-1666083"></a>

## boost::hash2::md5_128::H

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 55 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::md5_128::H(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 55–58

```
57 Возвращает x ^ y ^ z
```

<a id="sym-1666084"></a>

## boost::hash2::md5_128::I

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 60 · function

```
BOOST_FORCEINLINE std::uint32_t boost::hash2::md5_128::I(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 60–63

```
62 Возвращает y ^ (x | ~z)
```

<a id="sym-1666085"></a>

## boost::hash2::md5_128::FF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 65 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::FF(std::uint32_t & a,std::uint32_t b,std::uint32_t c,std::uint32_t d,std::uint32_t x,int s,std::uint32_t ac)
```

AST · строки 65–70

```
67 Обновляет a операцией += с F( b, c, d ) + x + ac
68 Записывает в a значение detail::rotl( a, s )
69 Обновляет a операцией += с b
```

<a id="sym-1666086"></a>

## boost::hash2::md5_128::GG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 72 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::GG(std::uint32_t & a,std::uint32_t b,std::uint32_t c,std::uint32_t d,std::uint32_t x,int s,std::uint32_t ac)
```

AST · строки 72–77

```
74 Обновляет a операцией += с G( b, c, d ) + x + ac
75 Записывает в a значение detail::rotl( a, s )
76 Обновляет a операцией += с b
```

<a id="sym-1666087"></a>

## boost::hash2::md5_128::HH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 79 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::HH(std::uint32_t & a,std::uint32_t b,std::uint32_t c,std::uint32_t d,std::uint32_t x,int s,std::uint32_t ac)
```

AST · строки 79–84

```
81 Обновляет a операцией += с H( b, c, d ) + x + ac
82 Записывает в a значение detail::rotl( a, s )
83 Обновляет a операцией += с b
```

<a id="sym-1666088"></a>

## boost::hash2::md5_128::II

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 86 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::II(std::uint32_t & a,std::uint32_t b,std::uint32_t c,std::uint32_t d,std::uint32_t x,int s,std::uint32_t ac)
```

AST · строки 86–91

```
88 Обновляет a операцией += с I( b, c, d ) + x + ac
89 Записывает в a значение detail::rotl( a, s )
90 Обновляет a операцией += с b
```

<a id="sym-1666089"></a>

## boost::hash2::md5_128::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 110 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::transform(unsigned char const block[64])
```

AST · строки 110–196

```
112 Объявляет — std::uint32_t a = state_[ 0 ];
113 Объявляет — std::uint32_t b = state_[ 1 ];
114 Объявляет — std::uint32_t c = state_[ 2 ];
115 Объявляет — std::uint32_t d = state_[ 3 ];
117 Объявляет — std::uint32_t x[ 16 ] = {};
119 Цикл — for( int i = 0; i < 16; ++i )
121   Записывает в x[ i ] значение detail::read32le( block + i * 4 )
124 Вызывает FF( a, b, c, d, x[ 0], S11, 0xd76aa478 )
125 Вызывает FF( d, a, b, c, x[ 1], S12, 0xe8c7b756 )
126 Вызывает FF( c, d, a, b, x[ 2], S13, 0x242070db )
127 Вызывает FF( b, c, d, a, x[ 3], S14, 0xc1bdceee )
128 Вызывает FF( a, b, c, d, x[ 4], S11, 0xf57c0faf )
129 Вызывает FF( d, a, b, c, x[ 5], S12, 0x4787c62a )
130 Вызывает FF( c, d, a, b, x[ 6], S13, 0xa8304613 )
131 Вызывает FF( b, c, d, a, x[ 7], S14, 0xfd469501 )
132 Вызывает FF( a, b, c, d, x[ 8], S11, 0x698098d8 )
133 Вызывает FF( d, a, b, c, x[ 9], S12, 0x8b44f7af )
134 Вызывает FF( c, d, a, b, x[10], S13, 0xffff5bb1 )
135 Вызывает FF( b, c, d, a, x[11], S14, 0x895cd7be )
136 Вызывает FF( a, b, c, d, x[12], S11, 0x6b901122 )
137 Вызывает FF( d, a, b, c, x[13], S12, 0xfd987193 )
138 Вызывает FF( c, d, a, b, x[14], S13, 0xa679438e )
139 Вызывает FF( b, c, d, a, x[15], S14, 0x49b40821 )
141 Вызывает GG( a, b, c, d, x[ 1], S21, 0xf61e2562 )
142 Вызывает GG( d, a, b, c, x[ 6], S22, 0xc040b340 )
143 Вызывает GG( c, d, a, b, x[11], S23, 0x265e5a51 )
144 Вызывает GG( b, c, d, a, x[ 0], S24, 0xe9b6c7aa )
145 Вызывает GG( a, b, c, d, x[ 5], S21, 0xd62f105d )
146 Вызывает GG( d, a, b, c, x[10], S22, 0x2441453 )
147 Вызывает GG( c, d, a, b, x[15], S23, 0xd8a1e681 )
148 Вызывает GG( b, c, d, a, x[ 4], S24, 0xe7d3fbc8 )
149 Вызывает GG( a, b, c, d, x[ 9], S21, 0x21e1cde6 )
150 Вызывает GG( d, a, b, c, x[14], S22, 0xc33707d6 )
151 Вызывает GG( c, d, a, b, x[ 3], S23, 0xf4d50d87 )
152 Вызывает GG( b, c, d, a, x[ 8], S24, 0x455a14ed )
153 Вызывает GG( a, b, c, d, x[13], S21, 0xa9e3e905 )
154 Вызывает GG( d, a, b, c, x[ 2], S22, 0xfcefa3f8 )
155 Вызывает GG( c, d, a, b, x[ 7], S23, 0x676f02d9 )
156 Вызывает GG( b, c, d, a, x[12], S24, 0x8d2a4c8a )
158 Вызывает HH( a, b, c, d, x[ 5], S31, 0xfffa3942 )
159 Вызывает HH( d, a, b, c, x[ 8], S32, 0x8771f681 )
160 Вызывает HH( c, d, a, b, x[11], S33, 0x6d9d6122 )
161 Вызывает HH( b, c, d, a, x[14], S34, 0xfde5380c )
162 Вызывает HH( a, b, c, d, x[ 1], S31, 0xa4beea44 )
163 Вызывает HH( d, a, b, c, x[ 4], S32, 0x4bdecfa9 )
164 Вызывает HH( c, d, a, b, x[ 7], S33, 0xf6bb4b60 )
165 Вызывает HH( b, c, d, a, x[10], S34, 0xbebfbc70 )
166 Вызывает HH( a, b, c, d, x[13], S31, 0x289b7ec6 )
167 Вызывает HH( d, a, b, c, x[ 0], S32, 0xeaa127fa )
168 Вызывает HH( c, d, a, b, x[ 3], S33, 0xd4ef3085 )
169 Вызывает HH( b, c, d, a, x[ 6], S34, 0x4881d05 )
170 Вызывает HH( a, b, c, d, x[ 9], S31, 0xd9d4d039 )
171 Вызывает HH( d, a, b, c, x[12], S32, 0xe6db99e5 )
172 Вызывает HH( c, d, a, b, x[15], S33, 0x1fa27cf8 )
173 Вызывает HH( b, c, d, a, x[ 2], S34, 0xc4ac5665 )
175 Вызывает II( a, b, c, d, x[ 0], S41, 0xf4292244 )
176 Вызывает II( d, a, b, c, x[ 7], S42, 0x432aff97 )
177 Вызывает II( c, d, a, b, x[14], S43, 0xab9423a7 )
178 Вызывает II( b, c, d, a, x[ 5], S44, 0xfc93a039 )
179 Вызывает II( a, b, c, d, x[12], S41, 0x655b59c3 )
180 Вызывает II( d, a, b, c, x[ 3], S42, 0x8f0ccc92 )
181 Вызывает II( c, d, a, b, x[10], S43, 0xffeff47d )
182 Вызывает II( b, c, d, a, x[ 1], S44, 0x85845dd1 )
183 Вызывает II( a, b, c, d, x[ 8], S41, 0x6fa87e4f )
184 Вызывает II( d, a, b, c, x[15], S42, 0xfe2ce6e0 )
185 Вызывает II( c, d, a, b, x[ 6], S43, 0xa3014314 )
186 Вызывает II( b, c, d, a, x[13], S44, 0x4e0811a1 )
187 Вызывает II( a, b, c, d, x[ 4], S41, 0xf7537e82 )
188 Вызывает II( d, a, b, c, x[11], S42, 0xbd3af235 )
189 Вызывает II( c, d, a, b, x[ 2], S43, 0x2ad7d2bb )
190 Вызывает II( b, c, d, a, x[ 9], S44, 0xeb86d391 )
192 Обновляет state_[ 0 ] операцией += с a
193 Обновляет state_[ 1 ] операцией += с b
194 Обновляет state_[ 2 ] операцией += с c
195 Обновляет state_[ 3 ] операцией += с d
```

<a id="sym-1666090"></a>

## boost::hash2::md5_128::md5_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 204 · prototype

```
boost::hash2::md5_128::md5_128()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666091"></a>

## boost::hash2::md5_128::md5_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 206 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::md5_128::md5_128(std::uint64_t seed)
```

AST · строки 206–216

```
208 Если ( seed != 0 )
210   Объявляет — unsigned char tmp[ 8 ] = {};
211   Вызывает detail::write64le( tmp, seed )
213   Вызывает update( tmp, 8 )
214   Вызывает result()
```

<a id="sym-1666092"></a>

## boost::hash2::md5_128::md5_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 218 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::md5_128::md5_128(unsigned char const * p,std::size_t n)
```

AST · строки 218–225

```
220 Если ( n != 0 )
222   Вызывает update( p, n )
223   Вызывает result()
```

<a id="sym-1666093"></a>

## boost::hash2::md5_128::md5_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 227 · function

```
boost::hash2::md5_128::md5_128(void const * p,std::size_t n)
```

AST · строки 227–229

```
227 Инициализирует — : md5_128( static_cast<unsigned char const*>( p ), n )
228 Пустое тело функции.
```

<a id="sym-1666094"></a>

## boost::hash2::md5_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 231 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::md5_128::update(unsigned char const * p,std::size_t n)
```

AST · строки 231–283

```
233 Вызывает BOOST_ASSERT( m_ == n_ % N )
235 Если ( n == 0 )
235   Завершает вызов без значения
237 Обновляет n_ операцией += с n
239 Если ( m_ > 0 )
241   Объявляет — std::size_t k = N - m_;
243   Если ( n < k )
245     Записывает в k значение n
248   Вызывает detail::memcpy( buffer_ + m_, p, k )
250   Обновляет p операцией += с k
251   Обновляет n операцией -= с k
252   Обновляет m_ операцией += с k
254   Если ( m_ < N )
254     Завершает вызов без значения
256   Вызывает BOOST_ASSERT( m_ == N )
258   Вызывает transform( buffer_ )
259   Записывает в m_ значение 0
261   Вызывает detail::memset( buffer_, 0, N )
264 Вызывает BOOST_ASSERT( m_ == 0 )
266 Цикл с условием — while( n >= N )
268   Вызывает transform( p )
270   Обновляет p операцией += с N
271   Обновляет n операцией -= с N
274 Вызывает BOOST_ASSERT( n < N )
276 Если ( n > 0 )
278   Вызывает detail::memcpy( buffer_, p, n )
279   Записывает в m_ значение n
282 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666095"></a>

## boost::hash2::md5_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 285 · function

```
void boost::hash2::md5_128::update(void const * pv,std::size_t n)
```

AST · строки 285–289

```
287 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
288 Вызывает update( p, n )
```

<a id="sym-1666096"></a>

## boost::hash2::md5_128::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/md5.hpp, строка 291 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::md5_128::result()
```

AST · строки 291–317

```
293 Вызывает BOOST_ASSERT( m_ == n_ % N )
295 Объявляет — unsigned char bits[ 8 ] = {};
297 Вызывает detail::write64le( bits, n_ * 8 )
299 Объявляет — std::size_t k = m_ < 56? 56 - m_: 120 - m_;
301 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
303 Вызывает update( padding, k )
305 Вызывает update( bits, 8 )
307 Вызывает BOOST_ASSERT( m_ == 0 )
309 Объявляет — result_type digest = {{}};
311 Цикл — for( int i = 0; i < 4; ++i )
313   Вызывает detail::write32le( digest.data() + i * 4, state_[ i ] )
316 Возвращает digest
```

<a id="sym-1666097"></a>

## boost::hash2::ripemd_128::F1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 48 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_128::F1(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 48–48

```
48 Возвращает x ^ y ^ z
```

<a id="sym-1666098"></a>

## boost::hash2::ripemd_128::F2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 49 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_128::F2(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 49–49

```
49 Возвращает (x & y) | (~x & z)
```

<a id="sym-1666099"></a>

## boost::hash2::ripemd_128::F3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 50 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_128::F3(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 50–50

```
50 Возвращает (x | ~y) ^ z
```

<a id="sym-1666100"></a>

## boost::hash2::ripemd_128::F4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 51 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_128::F4(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 51–51

```
51 Возвращает (x & z) | (y & ~z)
```

<a id="sym-1666101"></a>

## boost::hash2::ripemd_128::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 53 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::R1(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 53–57

```
55 Обновляет a операцией += с F1(b, c, d) + x
56 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666102"></a>

## boost::hash2::ripemd_128::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 59 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::R2(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 59–63

```
61 Обновляет a операцией += с F2(b, c, d) + x + 0x5a827999u
62 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666103"></a>

## boost::hash2::ripemd_128::R3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 65 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::R3(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 65–69

```
67 Обновляет a операцией += с F3(b, c, d) + x + 0x6ed9eba1u
68 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666104"></a>

## boost::hash2::ripemd_128::R4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 71 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::R4(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 71–75

```
73 Обновляет a операцией += с F4(b, c, d) + x + 0x8f1bbcdcu
74 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666105"></a>

## boost::hash2::ripemd_128::RR1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 77 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::RR1(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 77–81

```
79 Обновляет a операцией += с F4(b, c, d) + x + 0x50a28be6u
80 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666106"></a>

## boost::hash2::ripemd_128::RR2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 83 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::RR2(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 83–87

```
85 Обновляет a операцией += с F3(b, c, d) + x + 0x5c4dd124u
86 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666107"></a>

## boost::hash2::ripemd_128::RR3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 89 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::RR3(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 89–93

```
91 Обновляет a операцией += с F2(b, c, d) + x + 0x6d703ef3u
92 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666108"></a>

## boost::hash2::ripemd_128::RR4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 95 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::RR4(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t x,std::uint32_t s)
```

AST · строки 95–99

```
97 Обновляет a операцией += с F1(b, c, d) + x
98 Записывает в a значение detail::rotl(a, s)
```

<a id="sym-1666109"></a>

## boost::hash2::ripemd_128::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 101 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::transform(unsigned char const block[64])
```

AST · строки 101–262

```
103 Объявляет — std::uint32_t aa = state_[ 0 ];
104 Объявляет — std::uint32_t bb = state_[ 1 ];
105 Объявляет — std::uint32_t cc = state_[ 2 ];
106 Объявляет — std::uint32_t dd = state_[ 3 ];
108 Объявляет — std::uint32_t aaa = state_[ 0 ];
109 Объявляет — std::uint32_t bbb = state_[ 1 ];
110 Объявляет — std::uint32_t ccc = state_[ 2 ];
111 Объявляет — std::uint32_t ddd = state_[ 3 ];
113 Объявляет — std::uint32_t X[ 16 ] = {};
115 Цикл — for( int i = 0; i < 16; ++i )
117   Записывает в X[ i ] значение detail::read32le( block + i * 4 )
121 Вызывает R1(aa, bb, cc, dd, X[ 0], 11)
122 Вызывает R1(dd, aa, bb, cc, X[ 1], 14)
123 Вызывает R1(cc, dd, aa, bb, X[ 2], 15)
124 Вызывает R1(bb, cc, dd, aa, X[ 3], 12)
125 Вызывает R1(aa, bb, cc, dd, X[ 4], 5)
126 Вызывает R1(dd, aa, bb, cc, X[ 5], 8)
127 Вызывает R1(cc, dd, aa, bb, X[ 6], 7)
128 Вызывает R1(bb, cc, dd, aa, X[ 7], 9)
129 Вызывает R1(aa, bb, cc, dd, X[ 8], 11)
130 Вызывает R1(dd, aa, bb, cc, X[ 9], 13)
131 Вызывает R1(cc, dd, aa, bb, X[10], 14)
132 Вызывает R1(bb, cc, dd, aa, X[11], 15)
133 Вызывает R1(aa, bb, cc, dd, X[12], 6)
134 Вызывает R1(dd, aa, bb, cc, X[13], 7)
135 Вызывает R1(cc, dd, aa, bb, X[14], 9)
136 Вызывает R1(bb, cc, dd, aa, X[15], 8)
138 Вызывает RR1(aaa, bbb, ccc, ddd, X[ 5], 8)
139 Вызывает RR1(ddd, aaa, bbb, ccc, X[14], 9)
140 Вызывает RR1(ccc, ddd, aaa, bbb, X[ 7], 9)
141 Вызывает RR1(bbb, ccc, ddd, aaa, X[ 0], 11)
142 Вызывает RR1(aaa, bbb, ccc, ddd, X[ 9], 13)
143 Вызывает RR1(ddd, aaa, bbb, ccc, X[ 2], 15)
144 Вызывает RR1(ccc, ddd, aaa, bbb, X[11], 15)
145 Вызывает RR1(bbb, ccc, ddd, aaa, X[ 4], 5)
146 Вызывает RR1(aaa, bbb, ccc, ddd, X[13], 7)
147 Вызывает RR1(ddd, aaa, bbb, ccc, X[ 6], 7)
148 Вызывает RR1(ccc, ddd, aaa, bbb, X[15], 8)
149 Вызывает RR1(bbb, ccc, ddd, aaa, X[ 8], 11)
150 Вызывает RR1(aaa, bbb, ccc, ddd, X[ 1], 14)
151 Вызывает RR1(ddd, aaa, bbb, ccc, X[10], 14)
152 Вызывает RR1(ccc, ddd, aaa, bbb, X[ 3], 12)
153 Вызывает RR1(bbb, ccc, ddd, aaa, X[12], 6)
155 Вызывает R2(aa, bb, cc, dd, X[ 7], 7)
156 Вызывает R2(dd, aa, bb, cc, X[ 4], 6)
157 Вызывает R2(cc, dd, aa, bb, X[13], 8)
158 Вызывает R2(bb, cc, dd, aa, X[ 1], 13)
159 Вызывает R2(aa, bb, cc, dd, X[10], 11)
160 Вызывает R2(dd, aa, bb, cc, X[ 6], 9)
161 Вызывает R2(cc, dd, aa, bb, X[15], 7)
162 Вызывает R2(bb, cc, dd, aa, X[ 3], 15)
163 Вызывает R2(aa, bb, cc, dd, X[12], 7)
164 Вызывает R2(dd, aa, bb, cc, X[ 0], 12)
165 Вызывает R2(cc, dd, aa, bb, X[ 9], 15)
166 Вызывает R2(bb, cc, dd, aa, X[ 5], 9)
167 Вызывает R2(aa, bb, cc, dd, X[ 2], 11)
168 Вызывает R2(dd, aa, bb, cc, X[14], 7)
169 Вызывает R2(cc, dd, aa, bb, X[11], 13)
170 Вызывает R2(bb, cc, dd, aa, X[ 8], 12)
172 Вызывает RR2(aaa, bbb, ccc, ddd, X[ 6], 9)
173 Вызывает RR2(ddd, aaa, bbb, ccc, X[11], 13)
174 Вызывает RR2(ccc, ddd, aaa, bbb, X[ 3], 15)
175 Вызывает RR2(bbb, ccc, ddd, aaa, X[ 7], 7)
176 Вызывает RR2(aaa, bbb, ccc, ddd, X[ 0], 12)
177 Вызывает RR2(ddd, aaa, bbb, ccc, X[13], 8)
178 Вызывает RR2(ccc, ddd, aaa, bbb, X[ 5], 9)
179 Вызывает RR2(bbb, ccc, ddd, aaa, X[10], 11)
180 Вызывает RR2(aaa, bbb, ccc, ddd, X[14], 7)
181 Вызывает RR2(ddd, aaa, bbb, ccc, X[15], 7)
182 Вызывает RR2(ccc, ddd, aaa, bbb, X[ 8], 12)
183 Вызывает RR2(bbb, ccc, ddd, aaa, X[12], 7)
184 Вызывает RR2(aaa, bbb, ccc, ddd, X[ 4], 6)
185 Вызывает RR2(ddd, aaa, bbb, ccc, X[ 9], 15)
186 Вызывает RR2(ccc, ddd, aaa, bbb, X[ 1], 13)
187 Вызывает RR2(bbb, ccc, ddd, aaa, X[ 2], 11)
189 Вызывает R3(aa, bb, cc, dd, X[ 3], 11)
190 Вызывает R3(dd, aa, bb, cc, X[10], 13)
191 Вызывает R3(cc, dd, aa, bb, X[14], 6)
192 Вызывает R3(bb, cc, dd, aa, X[ 4], 7)
193 Вызывает R3(aa, bb, cc, dd, X[ 9], 14)
194 Вызывает R3(dd, aa, bb, cc, X[15], 9)
195 Вызывает R3(cc, dd, aa, bb, X[ 8], 13)
196 Вызывает R3(bb, cc, dd, aa, X[ 1], 15)
197 Вызывает R3(aa, bb, cc, dd, X[ 2], 14)
198 Вызывает R3(dd, aa, bb, cc, X[ 7], 8)
199 Вызывает R3(cc, dd, aa, bb, X[ 0], 13)
200 Вызывает R3(bb, cc, dd, aa, X[ 6], 6)
201 Вызывает R3(aa, bb, cc, dd, X[13], 5)
202 Вызывает R3(dd, aa, bb, cc, X[11], 12)
203 Вызывает R3(cc, dd, aa, bb, X[ 5], 7)
204 Вызывает R3(bb, cc, dd, aa, X[12], 5)
206 Вызывает RR3(aaa, bbb, ccc, ddd, X[15], 9)
207 Вызывает RR3(ddd, aaa, bbb, ccc, X[ 5], 7)
208 Вызывает RR3(ccc, ddd, aaa, bbb, X[ 1], 15)
209 Вызывает RR3(bbb, ccc, ddd, aaa, X[ 3], 11)
210 Вызывает RR3(aaa, bbb, ccc, ddd, X[ 7], 8)
211 Вызывает RR3(ddd, aaa, bbb, ccc, X[14], 6)
212 Вызывает RR3(ccc, ddd, aaa, bbb, X[ 6], 6)
213 Вызывает RR3(bbb, ccc, ddd, aaa, X[ 9], 14)
214 Вызывает RR3(aaa, bbb, ccc, ddd, X[11], 12)
215 Вызывает RR3(ddd, aaa, bbb, ccc, X[ 8], 13)
216 Вызывает RR3(ccc, ddd, aaa, bbb, X[12], 5)
217 Вызывает RR3(bbb, ccc, ddd, aaa, X[ 2], 14)
218 Вызывает RR3(aaa, bbb, ccc, ddd, X[10], 13)
219 Вызывает RR3(ddd, aaa, bbb, ccc, X[ 0], 13)
220 Вызывает RR3(ccc, ddd, aaa, bbb, X[ 4], 7)
221 Вызывает RR3(bbb, ccc, ddd, aaa, X[13], 5)
223 Вызывает R4(aa, bb, cc, dd, X[ 1], 11)
224 Вызывает R4(dd, aa, bb, cc, X[ 9], 12)
225 Вызывает R4(cc, dd, aa, bb, X[11], 14)
226 Вызывает R4(bb, cc, dd, aa, X[10], 15)
227 Вызывает R4(aa, bb, cc, dd, X[ 0], 14)
228 Вызывает R4(dd, aa, bb, cc, X[ 8], 15)
229 Вызывает R4(cc, dd, aa, bb, X[12], 9)
230 Вызывает R4(bb, cc, dd, aa, X[ 4], 8)
231 Вызывает R4(aa, bb, cc, dd, X[13], 9)
232 Вызывает R4(dd, aa, bb, cc, X[ 3], 14)
233 Вызывает R4(cc, dd, aa, bb, X[ 7], 5)
234 Вызывает R4(bb, cc, dd, aa, X[15], 6)
235 Вызывает R4(aa, bb, cc, dd, X[14], 8)
236 Вызывает R4(dd, aa, bb, cc, X[ 5], 6)
237 Вызывает R4(cc, dd, aa, bb, X[ 6], 5)
238 Вызывает R4(bb, cc, dd, aa, X[ 2], 12)
240 Вызывает RR4(aaa, bbb, ccc, ddd, X[ 8], 15)
241 Вызывает RR4(ddd, aaa, bbb, ccc, X[ 6], 5)
242 Вызывает RR4(ccc, ddd, aaa, bbb, X[ 4], 8)
243 Вызывает RR4(bbb, ccc, ddd, aaa, X[ 1], 11)
244 Вызывает RR4(aaa, bbb, ccc, ddd, X[ 3], 14)
245 Вызывает RR4(ddd, aaa, bbb, ccc, X[11], 14)
246 Вызывает RR4(ccc, ddd, aaa, bbb, X[15], 6)
247 Вызывает RR4(bbb, ccc, ddd, aaa, X[ 0], 14)
248 Вызывает RR4(aaa, bbb, ccc, ddd, X[ 5], 6)
249 Вызывает RR4(ddd, aaa, bbb, ccc, X[12], 9)
250 Вызывает RR4(ccc, ddd, aaa, bbb, X[ 2], 12)
251 Вызывает RR4(bbb, ccc, ddd, aaa, X[13], 9)
252 Вызывает RR4(aaa, bbb, ccc, ddd, X[ 9], 12)
253 Вызывает RR4(ddd, aaa, bbb, ccc, X[ 7], 5)
254 Вызывает RR4(ccc, ddd, aaa, bbb, X[10], 15)
255 Вызывает RR4(bbb, ccc, ddd, aaa, X[14], 8)
257 Обновляет ddd операцией += с cc + state_[ 1 ]
258 Записывает в state_[ 1 ] значение state_[ 2 ] + dd + aaa
259 Записывает в state_[ 2 ] значение state_[ 3 ] + aa + bbb
260 Записывает в state_[ 3 ] значение state_[ 0 ] + bb + ccc
261 Записывает в state_[ 0 ] значение ddd
```

<a id="sym-1666110"></a>

## boost::hash2::ripemd_128::ripemd_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 270 · prototype

```
boost::hash2::ripemd_128::ripemd_128()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666111"></a>

## boost::hash2::ripemd_128::ripemd_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 272 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::ripemd_128::ripemd_128(std::uint64_t seed)
```

AST · строки 272–282

```
274 Если ( seed != 0 )
276   Объявляет — unsigned char tmp[ 8 ] = {};
277   Вызывает detail::write64le( tmp, seed )
279   Вызывает update( tmp, 8 )
280   Вызывает result()
```

<a id="sym-1666112"></a>

## boost::hash2::ripemd_128::ripemd_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 284 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::ripemd_128::ripemd_128(unsigned char const * p,std::size_t n)
```

AST · строки 284–291

```
286 Если ( n != 0 )
288   Вызывает update( p, n )
289   Вызывает result()
```

<a id="sym-1666113"></a>

## boost::hash2::ripemd_128::ripemd_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 293 · function

```
boost::hash2::ripemd_128::ripemd_128(void const * p,std::size_t n)
```

AST · строки 293–295

```
293 Инициализирует — : ripemd_128( static_cast<unsigned char const*>( p ), n )
294 Пустое тело функции.
```

<a id="sym-1666114"></a>

## boost::hash2::ripemd_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 297 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_128::update(unsigned char const * p,std::size_t n)
```

AST · строки 297–349

```
299 Вызывает BOOST_ASSERT( m_ == n_ % N )
301 Если ( n == 0 )
301   Завершает вызов без значения
303 Обновляет n_ операцией += с n
305 Если ( m_ > 0 )
307   Объявляет — std::size_t k = N - m_;
309   Если ( n < k )
311     Записывает в k значение n
314   Вызывает detail::memcpy( buffer_ + m_, p, k )
316   Обновляет p операцией += с k
317   Обновляет n операцией -= с k
318   Обновляет m_ операцией += с k
320   Если ( m_ < N )
320     Завершает вызов без значения
322   Вызывает BOOST_ASSERT( m_ == N )
324   Вызывает transform( buffer_ )
325   Записывает в m_ значение 0
327   Вызывает detail::memset( buffer_, 0, N )
330 Вызывает BOOST_ASSERT( m_ == 0 )
332 Цикл с условием — while( n >= N )
334   Вызывает transform( p )
336   Обновляет p операцией += с N
337   Обновляет n операцией -= с N
340 Вызывает BOOST_ASSERT( n < N )
342 Если ( n > 0 )
344   Вызывает detail::memcpy( buffer_, p, n )
345   Записывает в m_ значение n
348 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666115"></a>

## boost::hash2::ripemd_128::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 351 · function

```
void boost::hash2::ripemd_128::update(void const * pv,std::size_t n)
```

AST · строки 351–355

```
353 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
354 Вызывает update( p, n )
```

<a id="sym-1666116"></a>

## boost::hash2::ripemd_128::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 357 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::ripemd_128::result()
```

AST · строки 357–383

```
359 Вызывает BOOST_ASSERT( m_ == n_ % N )
361 Объявляет — unsigned char bits[ 8 ] = {};
363 Вызывает detail::write64le( bits, n_ * 8 )
365 Объявляет — std::size_t k = m_ < 56? 56 - m_: 120 - m_;
367 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
369 Вызывает update( padding, k )
371 Вызывает update( bits, 8 )
373 Вызывает BOOST_ASSERT( m_ == 0 )
375 Объявляет — result_type digest;
377 Цикл — for( int i = 0; i < 4; ++i )
379   Вызывает detail::write32le( &digest[ i * 4 ], state_[ i ] )
382 Возвращает digest
```

<a id="sym-1666117"></a>

## boost::hash2::ripemd_160::F1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 401 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_160::F1(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 401–401

```
401 Возвращает x ^ y ^ z
```

<a id="sym-1666118"></a>

## boost::hash2::ripemd_160::F2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 402 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_160::F2(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 402–402

```
402 Возвращает (x & y) | (~x & z)
```

<a id="sym-1666119"></a>

## boost::hash2::ripemd_160::F3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 403 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_160::F3(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 403–403

```
403 Возвращает (x | ~y) ^ z
```

<a id="sym-1666120"></a>

## boost::hash2::ripemd_160::F4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 404 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_160::F4(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 404–404

```
404 Возвращает (x & z) | (y & ~z)
```

<a id="sym-1666121"></a>

## boost::hash2::ripemd_160::F5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 405 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::ripemd_160::F5(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 405–405

```
405 Возвращает x ^ (y | ~z)
```

<a id="sym-1666122"></a>

## boost::hash2::ripemd_160::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 407 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::R1(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 407–412

```
409 Обновляет a операцией += с F1(b, c, d) + x
410 Записывает в a значение detail::rotl(a, s) + e
411 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666123"></a>

## boost::hash2::ripemd_160::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 414 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::R2(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 414–419

```
416 Обновляет a операцией += с F2(b, c, d) + x + 0x5a827999u
417 Записывает в a значение detail::rotl(a, s) + e
418 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666124"></a>

## boost::hash2::ripemd_160::R3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 421 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::R3(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 421–426

```
423 Обновляет a операцией += с F3(b, c, d) + x + 0x6ed9eba1u
424 Записывает в a значение detail::rotl(a, s) + e
425 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666125"></a>

## boost::hash2::ripemd_160::R4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 428 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::R4(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 428–433

```
430 Обновляет a операцией += с F4(b, c, d) + x + 0x8f1bbcdcu
431 Записывает в a значение detail::rotl(a, s) + e
432 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666126"></a>

## boost::hash2::ripemd_160::R5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 435 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::R5(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 435–440

```
437 Обновляет a операцией += с F5(b, c, d) + x + 0xa953fd4eu
438 Записывает в a значение detail::rotl(a, s) + e
439 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666127"></a>

## boost::hash2::ripemd_160::RR1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 442 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::RR1(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 442–447

```
444 Обновляет a операцией += с F5(b, c, d) + x + 0x50a28be6u
445 Записывает в a значение detail::rotl(a, s) + e
446 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666128"></a>

## boost::hash2::ripemd_160::RR2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 449 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::RR2(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 449–454

```
451 Обновляет a операцией += с F4(b, c, d) + x + 0x5c4dd124u
452 Записывает в a значение detail::rotl(a, s) + e
453 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666129"></a>

## boost::hash2::ripemd_160::RR3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 456 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::RR3(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 456–461

```
458 Обновляет a операцией += с F3(b, c, d) + x + 0x6d703ef3u
459 Записывает в a значение detail::rotl(a, s) + e
460 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666130"></a>

## boost::hash2::ripemd_160::RR4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 463 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::RR4(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 463–468

```
465 Обновляет a операцией += с F2(b, c, d) + x + 0x7a6d76e9u
466 Записывает в a значение detail::rotl(a, s) + e
467 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666131"></a>

## boost::hash2::ripemd_160::RR5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 470 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::RR5(std::uint32_t & a,std::uint32_t b,std::uint32_t & c,std::uint32_t d,std::uint32_t e,std::uint32_t x,std::uint32_t s)
```

AST · строки 470–475

```
472 Обновляет a операцией += с F1(b, c, d) + x
473 Записывает в a значение detail::rotl(a, s) + e
474 Записывает в c значение detail::rotl(c, 10)
```

<a id="sym-1666132"></a>

## boost::hash2::ripemd_160::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 477 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::transform(unsigned char const block[64])
```

AST · строки 477–686

```
479 Объявляет — std::uint32_t aa = state_[ 0 ];
480 Объявляет — std::uint32_t bb = state_[ 1 ];
481 Объявляет — std::uint32_t cc = state_[ 2 ];
482 Объявляет — std::uint32_t dd = state_[ 3 ];
483 Объявляет — std::uint32_t ee = state_[ 4 ];
485 Объявляет — std::uint32_t aaa = state_[ 0 ];
486 Объявляет — std::uint32_t bbb = state_[ 1 ];
487 Объявляет — std::uint32_t ccc = state_[ 2 ];
488 Объявляет — std::uint32_t ddd = state_[ 3 ];
489 Объявляет — std::uint32_t eee = state_[ 4 ];
491 Объявляет — std::uint32_t X[ 16 ] = {};
493 Цикл — for( int i = 0; i < 16; ++i )
495   Записывает в X[ i ] значение detail::read32le( block + i * 4 )
510 Вызывает R1(aa, bb, cc, dd, ee, X[ 0], 11)
511 Вызывает R1(ee, aa, bb, cc, dd, X[ 1], 14)
512 Вызывает R1(dd, ee, aa, bb, cc, X[ 2], 15)
513 Вызывает R1(cc, dd, ee, aa, bb, X[ 3], 12)
514 Вызывает R1(bb, cc, dd, ee, aa, X[ 4], 5)
515 Вызывает R1(aa, bb, cc, dd, ee, X[ 5], 8)
516 Вызывает R1(ee, aa, bb, cc, dd, X[ 6], 7)
517 Вызывает R1(dd, ee, aa, bb, cc, X[ 7], 9)
518 Вызывает R1(cc, dd, ee, aa, bb, X[ 8], 11)
519 Вызывает R1(bb, cc, dd, ee, aa, X[ 9], 13)
520 Вызывает R1(aa, bb, cc, dd, ee, X[10], 14)
521 Вызывает R1(ee, aa, bb, cc, dd, X[11], 15)
522 Вызывает R1(dd, ee, aa, bb, cc, X[12], 6)
523 Вызывает R1(cc, dd, ee, aa, bb, X[13], 7)
524 Вызывает R1(bb, cc, dd, ee, aa, X[14], 9)
525 Вызывает R1(aa, bb, cc, dd, ee, X[15], 8)
527 Вызывает RR1(aaa, bbb, ccc, ddd, eee, X[ 5], 8)
528 Вызывает RR1(eee, aaa, bbb, ccc, ddd, X[14], 9)
529 Вызывает RR1(ddd, eee, aaa, bbb, ccc, X[ 7], 9)
530 Вызывает RR1(ccc, ddd, eee, aaa, bbb, X[ 0], 11)
531 Вызывает RR1(bbb, ccc, ddd, eee, aaa, X[ 9], 13)
532 Вызывает RR1(aaa, bbb, ccc, ddd, eee, X[ 2], 15)
533 Вызывает RR1(eee, aaa, bbb, ccc, ddd, X[11], 15)
534 Вызывает RR1(ddd, eee, aaa, bbb, ccc, X[ 4], 5)
535 Вызывает RR1(ccc, ddd, eee, aaa, bbb, X[13], 7)
536 Вызывает RR1(bbb, ccc, ddd, eee, aaa, X[ 6], 7)
537 Вызывает RR1(aaa, bbb, ccc, ddd, eee, X[15], 8)
538 Вызывает RR1(eee, aaa, bbb, ccc, ddd, X[ 8], 11)
539 Вызывает RR1(ddd, eee, aaa, bbb, ccc, X[ 1], 14)
540 Вызывает RR1(ccc, ddd, eee, aaa, bbb, X[10], 14)
541 Вызывает RR1(bbb, ccc, ddd, eee, aaa, X[ 3], 12)
542 Вызывает RR1(aaa, bbb, ccc, ddd, eee, X[12], 6)
544 Вызывает R2(ee, aa, bb, cc, dd, X[ 7], 7)
545 Вызывает R2(dd, ee, aa, bb, cc, X[ 4], 6)
546 Вызывает R2(cc, dd, ee, aa, bb, X[13], 8)
547 Вызывает R2(bb, cc, dd, ee, aa, X[ 1], 13)
548 Вызывает R2(aa, bb, cc, dd, ee, X[10], 11)
549 Вызывает R2(ee, aa, bb, cc, dd, X[ 6], 9)
550 Вызывает R2(dd, ee, aa, bb, cc, X[15], 7)
551 Вызывает R2(cc, dd, ee, aa, bb, X[ 3], 15)
552 Вызывает R2(bb, cc, dd, ee, aa, X[12], 7)
553 Вызывает R2(aa, bb, cc, dd, ee, X[ 0], 12)
554 Вызывает R2(ee, aa, bb, cc, dd, X[ 9], 15)
555 Вызывает R2(dd, ee, aa, bb, cc, X[ 5], 9)
556 Вызывает R2(cc, dd, ee, aa, bb, X[ 2], 11)
557 Вызывает R2(bb, cc, dd, ee, aa, X[14], 7)
558 Вызывает R2(aa, bb, cc, dd, ee, X[11], 13)
559 Вызывает R2(ee, aa, bb, cc, dd, X[ 8], 12)
561 Вызывает RR2(eee, aaa, bbb, ccc, ddd, X[ 6], 9)
562 Вызывает RR2(ddd, eee, aaa, bbb, ccc, X[11], 13)
563 Вызывает RR2(ccc, ddd, eee, aaa, bbb, X[ 3], 15)
564 Вызывает RR2(bbb, ccc, ddd, eee, aaa, X[ 7], 7)
565 Вызывает RR2(aaa, bbb, ccc, ddd, eee, X[ 0], 12)
566 Вызывает RR2(eee, aaa, bbb, ccc, ddd, X[13], 8)
567 Вызывает RR2(ddd, eee, aaa, bbb, ccc, X[ 5], 9)
568 Вызывает RR2(ccc, ddd, eee, aaa, bbb, X[10], 11)
569 Вызывает RR2(bbb, ccc, ddd, eee, aaa, X[14], 7)
570 Вызывает RR2(aaa, bbb, ccc, ddd, eee, X[15], 7)
571 Вызывает RR2(eee, aaa, bbb, ccc, ddd, X[ 8], 12)
572 Вызывает RR2(ddd, eee, aaa, bbb, ccc, X[12], 7)
573 Вызывает RR2(ccc, ddd, eee, aaa, bbb, X[ 4], 6)
574 Вызывает RR2(bbb, ccc, ddd, eee, aaa, X[ 9], 15)
575 Вызывает RR2(aaa, bbb, ccc, ddd, eee, X[ 1], 13)
576 Вызывает RR2(eee, aaa, bbb, ccc, ddd, X[ 2], 11)
578 Вызывает R3(dd, ee, aa, bb, cc, X[ 3], 11)
579 Вызывает R3(cc, dd, ee, aa, bb, X[10], 13)
580 Вызывает R3(bb, cc, dd, ee, aa, X[14], 6)
581 Вызывает R3(aa, bb, cc, dd, ee, X[ 4], 7)
582 Вызывает R3(ee, aa, bb, cc, dd, X[ 9], 14)
583 Вызывает R3(dd, ee, aa, bb, cc, X[15], 9)
584 Вызывает R3(cc, dd, ee, aa, bb, X[ 8], 13)
585 Вызывает R3(bb, cc, dd, ee, aa, X[ 1], 15)
586 Вызывает R3(aa, bb, cc, dd, ee, X[ 2], 14)
587 Вызывает R3(ee, aa, bb, cc, dd, X[ 7], 8)
588 Вызывает R3(dd, ee, aa, bb, cc, X[ 0], 13)
589 Вызывает R3(cc, dd, ee, aa, bb, X[ 6], 6)
590 Вызывает R3(bb, cc, dd, ee, aa, X[13], 5)
591 Вызывает R3(aa, bb, cc, dd, ee, X[11], 12)
592 Вызывает R3(ee, aa, bb, cc, dd, X[ 5], 7)
593 Вызывает R3(dd, ee, aa, bb, cc, X[12], 5)
595 Вызывает RR3(ddd, eee, aaa, bbb, ccc, X[15], 9)
596 Вызывает RR3(ccc, ddd, eee, aaa, bbb, X[ 5], 7)
597 Вызывает RR3(bbb, ccc, ddd, eee, aaa, X[ 1], 15)
598 Вызывает RR3(aaa, bbb, ccc, ddd, eee, X[ 3], 11)
599 Вызывает RR3(eee, aaa, bbb, ccc, ddd, X[ 7], 8)
600 Вызывает RR3(ddd, eee, aaa, bbb, ccc, X[14], 6)
601 Вызывает RR3(ccc, ddd, eee, aaa, bbb, X[ 6], 6)
602 Вызывает RR3(bbb, ccc, ddd, eee, aaa, X[ 9], 14)
603 Вызывает RR3(aaa, bbb, ccc, ddd, eee, X[11], 12)
604 Вызывает RR3(eee, aaa, bbb, ccc, ddd, X[ 8], 13)
605 Вызывает RR3(ddd, eee, aaa, bbb, ccc, X[12], 5)
606 Вызывает RR3(ccc, ddd, eee, aaa, bbb, X[ 2], 14)
607 Вызывает RR3(bbb, ccc, ddd, eee, aaa, X[10], 13)
608 Вызывает RR3(aaa, bbb, ccc, ddd, eee, X[ 0], 13)
609 Вызывает RR3(eee, aaa, bbb, ccc, ddd, X[ 4], 7)
610 Вызывает RR3(ddd, eee, aaa, bbb, ccc, X[13], 5)
612 Вызывает R4(cc, dd, ee, aa, bb, X[ 1], 11)
613 Вызывает R4(bb, cc, dd, ee, aa, X[ 9], 12)
614 Вызывает R4(aa, bb, cc, dd, ee, X[11], 14)
615 Вызывает R4(ee, aa, bb, cc, dd, X[10], 15)
616 Вызывает R4(dd, ee, aa, bb, cc, X[ 0], 14)
617 Вызывает R4(cc, dd, ee, aa, bb, X[ 8], 15)
618 Вызывает R4(bb, cc, dd, ee, aa, X[12], 9)
619 Вызывает R4(aa, bb, cc, dd, ee, X[ 4], 8)
620 Вызывает R4(ee, aa, bb, cc, dd, X[13], 9)
621 Вызывает R4(dd, ee, aa, bb, cc, X[ 3], 14)
622 Вызывает R4(cc, dd, ee, aa, bb, X[ 7], 5)
623 Вызывает R4(bb, cc, dd, ee, aa, X[15], 6)
624 Вызывает R4(aa, bb, cc, dd, ee, X[14], 8)
625 Вызывает R4(ee, aa, bb, cc, dd, X[ 5], 6)
626 Вызывает R4(dd, ee, aa, bb, cc, X[ 6], 5)
627 Вызывает R4(cc, dd, ee, aa, bb, X[ 2], 12)
629 Вызывает RR4(ccc, ddd, eee, aaa, bbb, X[ 8], 15)
630 Вызывает RR4(bbb, ccc, ddd, eee, aaa, X[ 6], 5)
631 Вызывает RR4(aaa, bbb, ccc, ddd, eee, X[ 4], 8)
632 Вызывает RR4(eee, aaa, bbb, ccc, ddd, X[ 1], 11)
633 Вызывает RR4(ddd, eee, aaa, bbb, ccc, X[ 3], 14)
634 Вызывает RR4(ccc, ddd, eee, aaa, bbb, X[11], 14)
635 Вызывает RR4(bbb, ccc, ddd, eee, aaa, X[15], 6)
636 Вызывает RR4(aaa, bbb, ccc, ddd, eee, X[ 0], 14)
637 Вызывает RR4(eee, aaa, bbb, ccc, ddd, X[ 5], 6)
638 Вызывает RR4(ddd, eee, aaa, bbb, ccc, X[12], 9)
639 Вызывает RR4(ccc, ddd, eee, aaa, bbb, X[ 2], 12)
640 Вызывает RR4(bbb, ccc, ddd, eee, aaa, X[13], 9)
641 Вызывает RR4(aaa, bbb, ccc, ddd, eee, X[ 9], 12)
642 Вызывает RR4(eee, aaa, bbb, ccc, ddd, X[ 7], 5)
643 Вызывает RR4(ddd, eee, aaa, bbb, ccc, X[10], 15)
644 Вызывает RR4(ccc, ddd, eee, aaa, bbb, X[14], 8)
646 Вызывает R5(bb, cc, dd, ee, aa, X[ 4], 9)
647 Вызывает R5(aa, bb, cc, dd, ee, X[ 0], 15)
648 Вызывает R5(ee, aa, bb, cc, dd, X[ 5], 5)
649 Вызывает R5(dd, ee, aa, bb, cc, X[ 9], 11)
650 Вызывает R5(cc, dd, ee, aa, bb, X[ 7], 6)
651 Вызывает R5(bb, cc, dd, ee, aa, X[12], 8)
652 Вызывает R5(aa, bb, cc, dd, ee, X[ 2], 13)
653 Вызывает R5(ee, aa, bb, cc, dd, X[10], 12)
654 Вызывает R5(dd, ee, aa, bb, cc, X[14], 5)
655 Вызывает R5(cc, dd, ee, aa, bb, X[ 1], 12)
656 Вызывает R5(bb, cc, dd, ee, aa, X[ 3], 13)
657 Вызывает R5(aa, bb, cc, dd, ee, X[ 8], 14)
658 Вызывает R5(ee, aa, bb, cc, dd, X[11], 11)
659 Вызывает R5(dd, ee, aa, bb, cc, X[ 6], 8)
660 Вызывает R5(cc, dd, ee, aa, bb, X[15], 5)
661 Вызывает R5(bb, cc, dd, ee, aa, X[13], 6)
663 Вызывает RR5(bbb, ccc, ddd, eee, aaa, X[12] , 8)
664 Вызывает RR5(aaa, bbb, ccc, ddd, eee, X[15] , 5)
665 Вызывает RR5(eee, aaa, bbb, ccc, ddd, X[10] , 12)
666 Вызывает RR5(ddd, eee, aaa, bbb, ccc, X[ 4] , 9)
667 Вызывает RR5(ccc, ddd, eee, aaa, bbb, X[ 1] , 12)
668 Вызывает RR5(bbb, ccc, ddd, eee, aaa, X[ 5] , 5)
669 Вызывает RR5(aaa, bbb, ccc, ddd, eee, X[ 8] , 14)
670 Вызывает RR5(eee, aaa, bbb, ccc, ddd, X[ 7] , 6)
671 Вызывает RR5(ddd, eee, aaa, bbb, ccc, X[ 6] , 8)
672 Вызывает RR5(ccc, ddd, eee, aaa, bbb, X[ 2] , 13)
673 Вызывает RR5(bbb, ccc, ddd, eee, aaa, X[13] , 6)
674 Вызывает RR5(aaa, bbb, ccc, ddd, eee, X[14] , 5)
675 Вызывает RR5(eee, aaa, bbb, ccc, ddd, X[ 0] , 15)
676 Вызывает RR5(ddd, eee, aaa, bbb, ccc, X[ 3] , 13)
677 Вызывает RR5(ccc, ddd, eee, aaa, bbb, X[ 9] , 11)
678 Вызывает RR5(bbb, ccc, ddd, eee, aaa, X[11] , 11)
680 Обновляет ddd операцией += с cc + state_[ 1 ]
681 Записывает в state_[ 1 ] значение state_[ 2 ] + dd + eee
682 Записывает в state_[ 2 ] значение state_[ 3 ] + ee + aaa
683 Записывает в state_[ 3 ] значение state_[ 4 ] + aa + bbb
684 Записывает в state_[ 4 ] значение state_[ 0 ] + bb + ccc
685 Записывает в state_[ 0 ] значение ddd
```

<a id="sym-1666133"></a>

## boost::hash2::ripemd_160::ripemd_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 694 · prototype

```
boost::hash2::ripemd_160::ripemd_160()
```

Явное объявление · строки 694–694

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666134"></a>

## boost::hash2::ripemd_160::ripemd_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 696 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::ripemd_160::ripemd_160(std::uint64_t seed)
```

AST · строки 696–706

```
698 Если ( seed != 0 )
700   Объявляет — unsigned char tmp[ 8 ] = {};
701   Вызывает detail::write64le( tmp, seed )
703   Вызывает update( tmp, 8 )
704   Вызывает result()
```

<a id="sym-1666135"></a>

## boost::hash2::ripemd_160::ripemd_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 708 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::ripemd_160::ripemd_160(unsigned char const * p,std::size_t n)
```

AST · строки 708–715

```
710 Если ( n != 0 )
712   Вызывает update( p, n )
713   Вызывает result()
```

<a id="sym-1666136"></a>

## boost::hash2::ripemd_160::ripemd_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 717 · function

```
boost::hash2::ripemd_160::ripemd_160(void const * p,std::size_t n)
```

AST · строки 717–719

```
717 Инициализирует — : ripemd_160( static_cast<unsigned char const*>( p ), n )
718 Пустое тело функции.
```

<a id="sym-1666137"></a>

## boost::hash2::ripemd_160::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 721 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::ripemd_160::update(unsigned char const * p,std::size_t n)
```

AST · строки 721–773

```
723 Вызывает BOOST_ASSERT( m_ == n_ % N )
725 Если ( n == 0 )
725   Завершает вызов без значения
727 Обновляет n_ операцией += с n
729 Если ( m_ > 0 )
731   Объявляет — std::size_t k = N - m_;
733   Если ( n < k )
735     Записывает в k значение n
738   Вызывает detail::memcpy( buffer_ + m_, p, k )
740   Обновляет p операцией += с k
741   Обновляет n операцией -= с k
742   Обновляет m_ операцией += с k
744   Если ( m_ < N )
744     Завершает вызов без значения
746   Вызывает BOOST_ASSERT( m_ == N )
748   Вызывает transform( buffer_ )
749   Записывает в m_ значение 0
751   Вызывает detail::memset( buffer_, 0, N )
754 Вызывает BOOST_ASSERT( m_ == 0 )
756 Цикл с условием — while( n >= N )
758   Вызывает transform( p )
760   Обновляет p операцией += с N
761   Обновляет n операцией -= с N
764 Вызывает BOOST_ASSERT( n < N )
766 Если ( n > 0 )
768   Вызывает detail::memcpy( buffer_, p, n )
769   Записывает в m_ значение n
772 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666138"></a>

## boost::hash2::ripemd_160::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 775 · function

```
void boost::hash2::ripemd_160::update(void const * pv,std::size_t n)
```

AST · строки 775–779

```
777 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
778 Вызывает update( p, n )
```

<a id="sym-1666139"></a>

## boost::hash2::ripemd_160::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/ripemd.hpp, строка 781 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::ripemd_160::result()
```

AST · строки 781–807

```
783 Вызывает BOOST_ASSERT( m_ == n_ % N )
785 Объявляет — unsigned char bits[ 8 ] = {};
787 Вызывает detail::write64le( bits, n_ * 8 )
789 Объявляет — std::size_t k = m_ < 56? 56 - m_: 120 - m_;
791 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
793 Вызывает update( padding, k )
795 Вызывает update( bits, 8 )
797 Вызывает BOOST_ASSERT( m_ == 0 )
799 Объявляет — result_type digest;
801 Цикл — for( int i = 0; i < 5; ++i )
803   Вызывает detail::write32le( &digest[ i * 4 ], state_[ i ] )
806 Возвращает digest
```

<a id="sym-1666140"></a>

## boost::hash2::sha1_160::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 44 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::R1(std::uint32_t a,std::uint32_t & b,std::uint32_t c,std::uint32_t d,std::uint32_t & e,std::uint32_t w[],unsigned char const block[64],int i)
```

AST · строки 44–52

```
46 Записывает в w[ i ] значение detail::read32be( block + i * 4 )
48 Объявляет — std::uint32_t f = (b & c) | (~b & d);
50 Обновляет e операцией += с detail::rotl( a, 5 ) + f + 0x5A827999 + w[ i ]
51 Записывает в b значение detail::rotl( b, 30 )
```

<a id="sym-1666141"></a>

## boost::hash2::sha1_160::W

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 54 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::sha1_160::W(std::uint32_t w[],int i)
```

Границы Ctags · строки 54–57

```
56 Возвращает w[ i ] = detail::rotl( w[ i - 3 ] ^ w[ i - 8 ] ^ w[ i - 14 ] ^ w[ i - 16 ], 1 )
```

<a id="sym-1666142"></a>

## boost::hash2::sha1_160::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 59 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::R2(std::uint32_t a,std::uint32_t & b,std::uint32_t c,std::uint32_t d,std::uint32_t & e,std::uint32_t w[],int i)
```

AST · строки 59–65

```
61 Объявляет — std::uint32_t f = (b & c) | (~b & d);
63 Обновляет e операцией += с detail::rotl( a, 5 ) + f + 0x5A827999 + W( w, i )
64 Записывает в b значение detail::rotl( b, 30 )
```

<a id="sym-1666143"></a>

## boost::hash2::sha1_160::R3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 67 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::R3(std::uint32_t a,std::uint32_t & b,std::uint32_t c,std::uint32_t d,std::uint32_t & e,std::uint32_t w[],int i)
```

AST · строки 67–73

```
69 Объявляет — std::uint32_t f = b ^ c ^ d;
71 Обновляет e операцией += с detail::rotl( a, 5 ) + f + 0x6ED9EBA1 + W( w, i )
72 Записывает в b значение detail::rotl( b, 30 )
```

<a id="sym-1666144"></a>

## boost::hash2::sha1_160::R4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 75 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::R4(std::uint32_t a,std::uint32_t & b,std::uint32_t c,std::uint32_t d,std::uint32_t & e,std::uint32_t w[],int i)
```

AST · строки 75–81

```
77 Объявляет — std::uint32_t f = (b & c) | (b & d) | (c & d);
79 Обновляет e операцией += с detail::rotl( a, 5 ) + f + 0x8F1BBCDC + W( w, i )
80 Записывает в b значение detail::rotl( b, 30 )
```

<a id="sym-1666145"></a>

## boost::hash2::sha1_160::R5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 83 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::R5(std::uint32_t a,std::uint32_t & b,std::uint32_t c,std::uint32_t d,std::uint32_t & e,std::uint32_t w[],int i)
```

AST · строки 83–89

```
85 Объявляет — std::uint32_t f = b ^ c ^ d;
87 Обновляет e операцией += с detail::rotl( a, 5 ) + f + 0xCA62C1D6 + W( w, i )
88 Записывает в b значение detail::rotl( b, 30 )
```

<a id="sym-1666146"></a>

## boost::hash2::sha1_160::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 91 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::transform(unsigned char const block[64])
```

AST · строки 91–191

```
93 Объявляет — std::uint32_t a = state_[ 0 ];
94 Объявляет — std::uint32_t b = state_[ 1 ];
95 Объявляет — std::uint32_t c = state_[ 2 ];
96 Объявляет — std::uint32_t d = state_[ 3 ];
97 Объявляет — std::uint32_t e = state_[ 4 ];
99 Объявляет — std::uint32_t w[ 80 ] = {};
101 Вызывает R1( a, b, c, d, e, w, block, 0 )
102 Вызывает R1( e, a, b, c, d, w, block, 1 )
103 Вызывает R1( d, e, a, b, c, w, block, 2 )
104 Вызывает R1( c, d, e, a, b, w, block, 3 )
105 Вызывает R1( b, c, d, e, a, w, block, 4 )
106 Вызывает R1( a, b, c, d, e, w, block, 5 )
107 Вызывает R1( e, a, b, c, d, w, block, 6 )
108 Вызывает R1( d, e, a, b, c, w, block, 7 )
109 Вызывает R1( c, d, e, a, b, w, block, 8 )
110 Вызывает R1( b, c, d, e, a, w, block, 9 )
111 Вызывает R1( a, b, c, d, e, w, block, 10 )
112 Вызывает R1( e, a, b, c, d, w, block, 11 )
113 Вызывает R1( d, e, a, b, c, w, block, 12 )
114 Вызывает R1( c, d, e, a, b, w, block, 13 )
115 Вызывает R1( b, c, d, e, a, w, block, 14 )
116 Вызывает R1( a, b, c, d, e, w, block, 15 )
118 Вызывает R2( e, a, b, c, d, w, 16 )
119 Вызывает R2( d, e, a, b, c, w, 17 )
120 Вызывает R2( c, d, e, a, b, w, 18 )
121 Вызывает R2( b, c, d, e, a, w, 19 )
123 Вызывает R3( a, b, c, d, e, w, 20 )
124 Вызывает R3( e, a, b, c, d, w, 21 )
125 Вызывает R3( d, e, a, b, c, w, 22 )
126 Вызывает R3( c, d, e, a, b, w, 23 )
127 Вызывает R3( b, c, d, e, a, w, 24 )
128 Вызывает R3( a, b, c, d, e, w, 25 )
129 Вызывает R3( e, a, b, c, d, w, 26 )
130 Вызывает R3( d, e, a, b, c, w, 27 )
131 Вызывает R3( c, d, e, a, b, w, 28 )
132 Вызывает R3( b, c, d, e, a, w, 29 )
133 Вызывает R3( a, b, c, d, e, w, 30 )
134 Вызывает R3( e, a, b, c, d, w, 31 )
135 Вызывает R3( d, e, a, b, c, w, 32 )
136 Вызывает R3( c, d, e, a, b, w, 33 )
137 Вызывает R3( b, c, d, e, a, w, 34 )
138 Вызывает R3( a, b, c, d, e, w, 35 )
139 Вызывает R3( e, a, b, c, d, w, 36 )
140 Вызывает R3( d, e, a, b, c, w, 37 )
141 Вызывает R3( c, d, e, a, b, w, 38 )
142 Вызывает R3( b, c, d, e, a, w, 39 )
144 Вызывает R4( a, b, c, d, e, w, 40 )
145 Вызывает R4( e, a, b, c, d, w, 41 )
146 Вызывает R4( d, e, a, b, c, w, 42 )
147 Вызывает R4( c, d, e, a, b, w, 43 )
148 Вызывает R4( b, c, d, e, a, w, 44 )
149 Вызывает R4( a, b, c, d, e, w, 45 )
150 Вызывает R4( e, a, b, c, d, w, 46 )
151 Вызывает R4( d, e, a, b, c, w, 47 )
152 Вызывает R4( c, d, e, a, b, w, 48 )
153 Вызывает R4( b, c, d, e, a, w, 49 )
154 Вызывает R4( a, b, c, d, e, w, 50 )
155 Вызывает R4( e, a, b, c, d, w, 51 )
156 Вызывает R4( d, e, a, b, c, w, 52 )
157 Вызывает R4( c, d, e, a, b, w, 53 )
158 Вызывает R4( b, c, d, e, a, w, 54 )
159 Вызывает R4( a, b, c, d, e, w, 55 )
160 Вызывает R4( e, a, b, c, d, w, 56 )
161 Вызывает R4( d, e, a, b, c, w, 57 )
162 Вызывает R4( c, d, e, a, b, w, 58 )
163 Вызывает R4( b, c, d, e, a, w, 59 )
165 Вызывает R5( a, b, c, d, e, w, 60 )
166 Вызывает R5( e, a, b, c, d, w, 61 )
167 Вызывает R5( d, e, a, b, c, w, 62 )
168 Вызывает R5( c, d, e, a, b, w, 63 )
169 Вызывает R5( b, c, d, e, a, w, 64 )
170 Вызывает R5( a, b, c, d, e, w, 65 )
171 Вызывает R5( e, a, b, c, d, w, 66 )
172 Вызывает R5( d, e, a, b, c, w, 67 )
173 Вызывает R5( c, d, e, a, b, w, 68 )
174 Вызывает R5( b, c, d, e, a, w, 69 )
175 Вызывает R5( a, b, c, d, e, w, 70 )
176 Вызывает R5( e, a, b, c, d, w, 71 )
177 Вызывает R5( d, e, a, b, c, w, 72 )
178 Вызывает R5( c, d, e, a, b, w, 73 )
179 Вызывает R5( b, c, d, e, a, w, 74 )
180 Вызывает R5( a, b, c, d, e, w, 75 )
181 Вызывает R5( e, a, b, c, d, w, 76 )
182 Вызывает R5( d, e, a, b, c, w, 77 )
183 Вызывает R5( c, d, e, a, b, w, 78 )
184 Вызывает R5( b, c, d, e, a, w, 79 )
186 Обновляет state_[ 0 ] операцией += с a
187 Обновляет state_[ 1 ] операцией += с b
188 Обновляет state_[ 2 ] операцией += с c
189 Обновляет state_[ 3 ] операцией += с d
190 Обновляет state_[ 4 ] операцией += с e
```

<a id="sym-1666147"></a>

## boost::hash2::sha1_160::sha1_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 199 · prototype

```
boost::hash2::sha1_160::sha1_160()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666148"></a>

## boost::hash2::sha1_160::sha1_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 201 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha1_160::sha1_160(std::uint64_t seed)
```

AST · строки 201–211

```
203 Если ( seed != 0 )
205   Объявляет — unsigned char tmp[ 8 ] = {};
206   Вызывает detail::write64le( tmp, seed )
208   Вызывает update( tmp, 8 )
209   Вызывает result()
```

<a id="sym-1666149"></a>

## boost::hash2::sha1_160::sha1_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 213 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha1_160::sha1_160(unsigned char const * p,std::size_t n)
```

AST · строки 213–220

```
215 Если ( n != 0 )
217   Вызывает update( p, n )
218   Вызывает result()
```

<a id="sym-1666150"></a>

## boost::hash2::sha1_160::sha1_160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 222 · function

```
boost::hash2::sha1_160::sha1_160(void const * p,std::size_t n)
```

AST · строки 222–224

```
222 Инициализирует — : sha1_160( static_cast<unsigned char const*>( p ), n )
223 Пустое тело функции.
```

<a id="sym-1666151"></a>

## boost::hash2::sha1_160::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 226 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha1_160::update(unsigned char const * p,std::size_t n)
```

AST · строки 226–278

```
228 Вызывает BOOST_ASSERT( m_ == n_ % N )
230 Если ( n == 0 )
230   Завершает вызов без значения
232 Обновляет n_ операцией += с n
234 Если ( m_ > 0 )
236   Объявляет — std::size_t k = N - m_;
238   Если ( n < k )
240     Записывает в k значение n
243   Вызывает detail::memcpy( buffer_ + m_, p, k )
245   Обновляет p операцией += с k
246   Обновляет n операцией -= с k
247   Обновляет m_ операцией += с k
249   Если ( m_ < N )
249     Завершает вызов без значения
251   Вызывает BOOST_ASSERT( m_ == N )
253   Вызывает transform( buffer_ )
254   Записывает в m_ значение 0
256   Вызывает detail::memset( buffer_, 0, N )
259 Вызывает BOOST_ASSERT( m_ == 0 )
261 Цикл с условием — while( n >= N )
263   Вызывает transform( p )
265   Обновляет p операцией += с N
266   Обновляет n операцией -= с N
269 Вызывает BOOST_ASSERT( n < N )
271 Если ( n > 0 )
273   Вызывает detail::memcpy( buffer_, p, n )
274   Записывает в m_ значение n
277 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666152"></a>

## boost::hash2::sha1_160::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 280 · function

```
void boost::hash2::sha1_160::update(void const * pv,std::size_t n)
```

AST · строки 280–284

```
282 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
283 Вызывает update( p, n )
```

<a id="sym-1666153"></a>

## boost::hash2::sha1_160::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha1.hpp, строка 286 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha1_160::result()
```

AST · строки 286–312

```
288 Вызывает BOOST_ASSERT( m_ == n_ % N )
290 Объявляет — unsigned char bits[ 8 ] = {};
292 Вызывает detail::write64be( bits, n_ * 8 )
294 Объявляет — std::size_t k = m_ < 56? 56 - m_: 120 - m_;
296 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
298 Вызывает update( padding, k )
300 Вызывает update( bits, 8 )
302 Вызывает BOOST_ASSERT( m_ == 0 )
304 Объявляет — result_type digest;
306 Цикл — for( int i = 0; i < 5; ++i )
308   Вызывает detail::write32be( digest.data() + i * 4, state_[ i ] )
311 Возвращает digest
```

<a id="sym-1666154"></a>

## boost::hash2::detail::sha2_base::sha2_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 44 · prototype

```
boost::hash2::detail::sha2_base::sha2_base()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666155"></a>

## boost::hash2::detail::sha2_base::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 46 · function

```
void boost::hash2::detail::sha2_base::update(void const * pv,std::size_t n)
```

AST · строки 46–50

```
48 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
49 Вызывает update( p, n )
```

<a id="sym-1666156"></a>

## boost::hash2::detail::sha2_base::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 52 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_base::update(unsigned char const * p,std::size_t n)
```

AST · строки 52–103

```
55 Вызывает BOOST_ASSERT( m_ == n_ % N )
57 Обновляет n_ операцией += с n
59 Если ( m_ > 0 )
61   Объявляет — std::size_t k = N - m_;
63   Если ( n < k )
65     Записывает в k значение n
68   Вызывает detail::memcpy( buffer_ + m_, p, k )
70   Обновляет p операцией += с k
71   Обновляет n операцией -= с k
72   Обновляет m_ операцией += с k
74   Если ( m_ < N )
74     Завершает вызов без значения
76   Вызывает BOOST_ASSERT( m_ == N )
78   Вызывает Algo::transform( buffer_, state_ )
79   Записывает в m_ значение 0
81   Вызывает detail::memset( buffer_, 0, N )
84 Вызывает BOOST_ASSERT( m_ == 0 )
86 Цикл с условием — while( n >= N )
88   Вызывает Algo::transform( p, state_ )
90   Обновляет p операцией += с N
91   Обновляет n операцией -= с N
94 Вызывает BOOST_ASSERT( n < N )
96 Если ( n > 0 )
98   Вызывает detail::memcpy( buffer_, p, n )
99   Записывает в m_ значение n
102 Вызывает BOOST_ASSERT( m_ == n_ % N )
```

<a id="sym-1666157"></a>

## boost::hash2::detail::sha2_256_base::Sigma0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 169 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::Sigma0(std::uint32_t x)
```

Границы Ctags · строки 169–172

```
171 Возвращает detail::rotr( x, 2 ) ^ detail::rotr( x, 13 ) ^ detail::rotr( x, 22 )
```

<a id="sym-1666158"></a>

## boost::hash2::detail::sha2_256_base::Sigma1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 174 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::Sigma1(std::uint32_t x)
```

Границы Ctags · строки 174–177

```
176 Возвращает detail::rotr( x, 6 ) ^ detail::rotr( x, 11 ) ^ detail::rotr( x, 25 )
```

<a id="sym-1666159"></a>

## boost::hash2::detail::sha2_256_base::sigma0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 179 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::sigma0(std::uint32_t x)
```

Границы Ctags · строки 179–182

```
181 Возвращает detail::rotr( x, 7 ) ^ detail::rotr( x, 18 ) ^ ( x >> 3 )
```

<a id="sym-1666160"></a>

## boost::hash2::detail::sha2_256_base::sigma1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 184 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::sigma1(std::uint32_t x)
```

Границы Ctags · строки 184–187

```
186 Возвращает detail::rotr( x, 17 ) ^ detail::rotr( x, 19 ) ^ ( x >> 10 )
```

<a id="sym-1666161"></a>

## boost::hash2::detail::sha2_256_base::Ch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 189 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::Ch(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 189–192

```
191 Возвращает ( x & y ) ^ ( ~x & z )
```

<a id="sym-1666162"></a>

## boost::hash2::detail::sha2_256_base::Maj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 194 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::Maj(std::uint32_t x,std::uint32_t y,std::uint32_t z)
```

Границы Ctags · строки 194–197

```
196 Возвращает ( x & y ) ^ ( x & z ) ^ ( y & z )
```

<a id="sym-1666163"></a>

## boost::hash2::detail::sha2_256_base::W

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 199 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::detail::sha2_256_base::W(std::uint32_t w[],int t)
```

Границы Ctags · строки 199–202

```
201 Возвращает w[ t ] = ( sigma1( w[ t - 2 ] ) + w[ t - 7] + sigma0( w[ t - 15 ] ) + w[ t - 16 ] )
```

<a id="sym-1666164"></a>

## boost::hash2::detail::sha2_256_base::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 204 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_256_base::R1(std::uint32_t a,std::uint32_t b,std::uint32_t c,std::uint32_t & d,std::uint32_t e,std::uint32_t f,std::uint32_t g,std::uint32_t & h,unsigned char const block[64],std::uint32_t const * K,std::uint32_t w[],int t)
```

AST · строки 204–214

```
208 Записывает в w[ t ] значение detail::read32be( block + t * 4)
209 Объявляет — std::uint32_t T1 = h + Sigma1( e ) + Ch( e, f, g ) + K[ t ] + w[ t ];
210 Объявляет — std::uint32_t T2 = Sigma0( a ) + Maj( a, b, c );
212 Обновляет d операцией += с T1
213 Записывает в h значение T1 + T2
```

<a id="sym-1666165"></a>

## boost::hash2::detail::sha2_256_base::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 216 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_256_base::R2(std::uint32_t a,std::uint32_t b,std::uint32_t c,std::uint32_t & d,std::uint32_t e,std::uint32_t f,std::uint32_t g,std::uint32_t & h,unsigned char const block[64],std::uint32_t const * K,std::uint32_t w[],int t)
```

AST · строки 216–227

```
220 Операция — (void)block
222 Объявляет — std::uint32_t T1 = h + Sigma1( e ) + Ch( e, f, g ) + K[ t ] + W( w, t );
223 Объявляет — std::uint32_t T2 = Sigma0( a ) + Maj( a, b, c );
225 Обновляет d операцией += с T1
226 Записывает в h значение T1 + T2
```

<a id="sym-1666166"></a>

## boost::hash2::detail::sha2_256_base::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 230 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_256_base::transform(unsigned char const block[64],std::uint32_t state[8])
```

AST · строки 230–325

```
232 Объявляет — auto K = sha2_256_constants<>::K;
234 Объявляет — std::uint32_t w[ 64 ] = {};
236 Объявляет — std::uint32_t a = state[ 0 ];
237 Объявляет — std::uint32_t b = state[ 1 ];
238 Объявляет — std::uint32_t c = state[ 2 ];
239 Объявляет — std::uint32_t d = state[ 3 ];
240 Объявляет — std::uint32_t e = state[ 4 ];
241 Объявляет — std::uint32_t f = state[ 5 ];
242 Объявляет — std::uint32_t g = state[ 6 ];
243 Объявляет — std::uint32_t h = state[ 7 ];
245 Вызывает R1( a, b, c, d, e, f, g, h, block, K, w, 0 )
246 Вызывает R1( h, a, b, c, d, e, f, g, block, K, w, 1 )
247 Вызывает R1( g, h, a, b, c, d, e, f, block, K, w, 2 )
248 Вызывает R1( f, g, h, a, b, c, d, e, block, K, w, 3 )
249 Вызывает R1( e, f, g, h, a, b, c, d, block, K, w, 4 )
250 Вызывает R1( d, e, f, g, h, a, b, c, block, K, w, 5 )
251 Вызывает R1( c, d, e, f, g, h, a, b, block, K, w, 6 )
252 Вызывает R1( b, c, d, e, f, g, h, a, block, K, w, 7 )
254 Вызывает R1( a, b, c, d, e, f, g, h, block, K, w, 8 )
255 Вызывает R1( h, a, b, c, d, e, f, g, block, K, w, 9 )
256 Вызывает R1( g, h, a, b, c, d, e, f, block, K, w, 10 )
257 Вызывает R1( f, g, h, a, b, c, d, e, block, K, w, 11 )
258 Вызывает R1( e, f, g, h, a, b, c, d, block, K, w, 12 )
259 Вызывает R1( d, e, f, g, h, a, b, c, block, K, w, 13 )
260 Вызывает R1( c, d, e, f, g, h, a, b, block, K, w, 14 )
261 Вызывает R1( b, c, d, e, f, g, h, a, block, K, w, 15 )
263 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 16 )
264 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 17 )
265 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 18 )
266 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 19 )
267 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 20 )
268 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 21 )
269 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 22 )
270 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 23 )
272 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 24 )
273 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 25 )
274 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 26 )
275 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 27 )
276 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 28 )
277 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 29 )
278 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 30 )
279 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 31 )
281 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 32 )
282 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 33 )
283 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 34 )
284 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 35 )
285 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 36 )
286 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 37 )
287 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 38 )
288 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 39 )
290 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 40 )
291 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 41 )
292 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 42 )
293 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 43 )
294 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 44 )
295 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 45 )
296 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 46 )
297 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 47 )
299 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 48 )
300 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 49 )
301 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 50 )
302 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 51 )
303 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 52 )
304 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 53 )
305 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 54 )
306 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 55 )
308 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 56 )
309 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 57 )
310 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 58 )
311 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 59 )
312 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 60 )
313 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 61 )
314 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 62 )
315 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 63 )
317 Обновляет state[0] операцией += с a
318 Обновляет state[1] операцией += с b
319 Обновляет state[2] операцией += с c
320 Обновляет state[3] операцией += с d
321 Обновляет state[4] операцией += с e
322 Обновляет state[5] операцией += с f
323 Обновляет state[6] операцией += с g
324 Обновляет state[7] операцией += с h
```

<a id="sym-1666167"></a>

## boost::hash2::detail::sha2_512_base::Ch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 330 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::Ch(std::uint64_t x,std::uint64_t y,std::uint64_t z)
```

Границы Ctags · строки 330–333

```
332 Возвращает ( x & y ) ^ ( ~x & z )
```

<a id="sym-1666168"></a>

## boost::hash2::detail::sha2_512_base::Maj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 335 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::Maj(std::uint64_t x,std::uint64_t y,std::uint64_t z)
```

Границы Ctags · строки 335–338

```
337 Возвращает ( x & y ) ^ ( x & z ) ^ ( y & z )
```

<a id="sym-1666169"></a>

## boost::hash2::detail::sha2_512_base::Sigma0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 340 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::Sigma0(std::uint64_t x)
```

Границы Ctags · строки 340–343

```
342 Возвращает detail::rotr( x, 28 ) ^ detail::rotr( x, 34 ) ^ detail::rotr( x, 39 )
```

<a id="sym-1666170"></a>

## boost::hash2::detail::sha2_512_base::Sigma1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 345 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::Sigma1(std::uint64_t x)
```

Границы Ctags · строки 345–348

```
347 Возвращает detail::rotr( x, 14 ) ^ detail::rotr( x, 18 ) ^ detail::rotr( x, 41 )
```

<a id="sym-1666171"></a>

## boost::hash2::detail::sha2_512_base::sigma0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 350 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::sigma0(std::uint64_t x)
```

Границы Ctags · строки 350–353

```
352 Возвращает detail::rotr( x, 1 ) ^ detail::rotr( x, 8 ) ^ ( x >> 7 )
```

<a id="sym-1666172"></a>

## boost::hash2::detail::sha2_512_base::sigma1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 355 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::sigma1(std::uint64_t x)
```

Границы Ctags · строки 355–358

```
357 Возвращает detail::rotr( x, 19 ) ^ detail::rotr( x, 61 ) ^ ( x >> 6 )
```

<a id="sym-1666173"></a>

## boost::hash2::detail::sha2_512_base::W

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 360 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::detail::sha2_512_base::W(std::uint64_t w[],int t)
```

Границы Ctags · строки 360–363

```
362 Возвращает w[ t ] = ( sigma1( w[ t - 2 ] ) + w[ t - 7] + sigma0( w[ t - 15 ] ) + w[ t - 16 ] )
```

<a id="sym-1666174"></a>

## boost::hash2::detail::sha2_512_base::R1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 365 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_512_base::R1(std::uint64_t a,std::uint64_t b,std::uint64_t c,std::uint64_t & d,std::uint64_t e,std::uint64_t f,std::uint64_t g,std::uint64_t & h,unsigned char const block[64],std::uint64_t const * K,std::uint64_t w[],int t)
```

AST · строки 365–375

```
369 Записывает в w[ t ] значение detail::read64be( block + t * 8 )
370 Объявляет — std::uint64_t T1 = h + Sigma1( e ) + Ch( e, f, g ) + K[ t ] + w[ t ];
371 Объявляет — std::uint64_t T2 = Sigma0( a ) + Maj( a, b, c );
373 Обновляет d операцией += с T1
374 Записывает в h значение T1 + T2
```

<a id="sym-1666175"></a>

## boost::hash2::detail::sha2_512_base::R2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 377 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_512_base::R2(std::uint64_t a,std::uint64_t b,std::uint64_t c,std::uint64_t & d,std::uint64_t e,std::uint64_t f,std::uint64_t g,std::uint64_t & h,unsigned char const block[64],std::uint64_t const * K,std::uint64_t w[],int t)
```

AST · строки 377–388

```
381 Операция — (void)block
383 Объявляет — std::uint64_t T1 = h + Sigma1( e ) + Ch( e, f, g ) + K[ t ] + W( w, t );
384 Объявляет — std::uint64_t T2 = Sigma0( a ) + Maj( a, b, c );
386 Обновляет d операцией += с T1
387 Записывает в h значение T1 + T2
```

<a id="sym-1666176"></a>

## boost::hash2::detail::sha2_512_base::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 390 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::detail::sha2_512_base::transform(unsigned char const block[128],std::uint64_t state[8])
```

AST · строки 390–503

```
392 Объявляет — auto K = sha2_512_constants<>::K;
394 Объявляет — std::uint64_t w[ 80 ] = {};
396 Объявляет — std::uint64_t a = state[ 0 ];
397 Объявляет — std::uint64_t b = state[ 1 ];
398 Объявляет — std::uint64_t c = state[ 2 ];
399 Объявляет — std::uint64_t d = state[ 3 ];
400 Объявляет — std::uint64_t e = state[ 4 ];
401 Объявляет — std::uint64_t f = state[ 5 ];
402 Объявляет — std::uint64_t g = state[ 6 ];
403 Объявляет — std::uint64_t h = state[ 7 ];
405 Вызывает R1( a, b, c, d, e, f, g, h, block, K, w, 0 )
406 Вызывает R1( h, a, b, c, d, e, f, g, block, K, w, 1 )
407 Вызывает R1( g, h, a, b, c, d, e, f, block, K, w, 2 )
408 Вызывает R1( f, g, h, a, b, c, d, e, block, K, w, 3 )
409 Вызывает R1( e, f, g, h, a, b, c, d, block, K, w, 4 )
410 Вызывает R1( d, e, f, g, h, a, b, c, block, K, w, 5 )
411 Вызывает R1( c, d, e, f, g, h, a, b, block, K, w, 6 )
412 Вызывает R1( b, c, d, e, f, g, h, a, block, K, w, 7 )
414 Вызывает R1( a, b, c, d, e, f, g, h, block, K, w, 8 )
415 Вызывает R1( h, a, b, c, d, e, f, g, block, K, w, 9 )
416 Вызывает R1( g, h, a, b, c, d, e, f, block, K, w, 10 )
417 Вызывает R1( f, g, h, a, b, c, d, e, block, K, w, 11 )
418 Вызывает R1( e, f, g, h, a, b, c, d, block, K, w, 12 )
419 Вызывает R1( d, e, f, g, h, a, b, c, block, K, w, 13 )
420 Вызывает R1( c, d, e, f, g, h, a, b, block, K, w, 14 )
421 Вызывает R1( b, c, d, e, f, g, h, a, block, K, w, 15 )
423 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 16 )
424 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 17 )
425 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 18 )
426 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 19 )
427 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 20 )
428 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 21 )
429 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 22 )
430 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 23 )
432 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 24 )
433 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 25 )
434 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 26 )
435 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 27 )
436 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 28 )
437 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 29 )
438 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 30 )
439 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 31 )
441 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 32 )
442 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 33 )
443 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 34 )
444 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 35 )
445 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 36 )
446 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 37 )
447 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 38 )
448 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 39 )
450 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 40 )
451 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 41 )
452 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 42 )
453 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 43 )
454 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 44 )
455 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 45 )
456 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 46 )
457 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 47 )
459 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 48 )
460 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 49 )
461 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 50 )
462 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 51 )
463 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 52 )
464 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 53 )
465 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 54 )
466 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 55 )
468 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 56 )
469 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 57 )
470 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 58 )
471 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 59 )
472 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 60 )
473 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 61 )
474 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 62 )
475 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 63 )
477 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 64 )
478 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 65 )
479 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 66 )
480 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 67 )
481 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 68 )
482 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 69 )
483 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 70 )
484 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 71 )
486 Вызывает R2( a, b, c, d, e, f, g, h, block, K, w, 72 )
487 Вызывает R2( h, a, b, c, d, e, f, g, block, K, w, 73 )
488 Вызывает R2( g, h, a, b, c, d, e, f, block, K, w, 74 )
489 Вызывает R2( f, g, h, a, b, c, d, e, block, K, w, 75 )
490 Вызывает R2( e, f, g, h, a, b, c, d, block, K, w, 76 )
491 Вызывает R2( d, e, f, g, h, a, b, c, block, K, w, 77 )
492 Вызывает R2( c, d, e, f, g, h, a, b, block, K, w, 78 )
493 Вызывает R2( b, c, d, e, f, g, h, a, block, K, w, 79 )
495 Обновляет state[ 0 ] операцией += с a
496 Обновляет state[ 1 ] операцией += с b
497 Обновляет state[ 2 ] операцией += с c
498 Обновляет state[ 3 ] операцией += с d
499 Обновляет state[ 4 ] операцией += с e
500 Обновляет state[ 5 ] операцией += с f
501 Обновляет state[ 6 ] операцией += с g
502 Обновляет state[ 7 ] операцией += с h
```

<a id="sym-1666177"></a>

## boost::hash2::sha2_256::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 512 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_256::init()
```

AST · строки 512–522

```
514 Записывает в state_[ 0 ] значение 0x6a09e667
515 Записывает в state_[ 1 ] значение 0xbb67ae85
516 Записывает в state_[ 2 ] значение 0x3c6ef372
517 Записывает в state_[ 3 ] значение 0xa54ff53a
518 Записывает в state_[ 4 ] значение 0x510e527f
519 Записывает в state_[ 5 ] значение 0x9b05688c
520 Записывает в state_[ 6 ] значение 0x1f83d9ab
521 Записывает в state_[ 7 ] значение 0x5be0cd19
```

<a id="sym-1666178"></a>

## boost::hash2::sha2_256::sha2_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 530 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_256::sha2_256()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает init()
```

<a id="sym-1666179"></a>

## boost::hash2::sha2_256::sha2_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 535 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_256::sha2_256(std::uint64_t seed)
```

AST · строки 535–547

```
537 Вызывает init()
539 Если ( seed != 0 )
541   Объявляет — unsigned char tmp[ 8 ] = {};
542   Вызывает detail::write64le( tmp, seed )
544   Вызывает update( tmp, 8 )
545   Вызывает result()
```

<a id="sym-1666180"></a>

## boost::hash2::sha2_256::sha2_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 549 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_256::sha2_256(unsigned char const * p,std::size_t n)
```

AST · строки 549–558

```
551 Вызывает init()
553 Если ( n != 0 )
555   Вызывает update( p, n )
556   Вызывает result()
```

<a id="sym-1666181"></a>

## boost::hash2::sha2_256::sha2_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 560 · function

```
boost::hash2::sha2_256::sha2_256(void const * p,std::size_t n)
```

AST · строки 560–562

```
560 Инициализирует — : sha2_256( static_cast<unsigned char const*>( p ), n )
561 Пустое тело функции.
```

<a id="sym-1666182"></a>

## boost::hash2::sha2_256::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 566 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_256::result()
```

AST · строки 566–585

```
568 Объявляет — unsigned char bits[ 8 ] = {};
569 Вызывает detail::write64be( bits, n_ * 8 )
571 Объявляет — std::size_t k = m_ < 56 ? 56 - m_ : 64 + 56 - m_;
572 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
574 Вызывает update( padding, k )
575 Вызывает update( bits, 8 )
576 Вызывает BOOST_ASSERT( m_ == 0 )
578 Объявляет — result_type digest;
579 Цикл — for( int i = 0; i < 8; ++i )
581   Вызывает detail::write32be( &digest[ i * 4 ], state_[ i ] )
584 Возвращает digest
```

<a id="sym-1666183"></a>

## boost::hash2::sha2_224::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 592 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_224::init()
```

AST · строки 592–602

```
594 Записывает в state_[ 0 ] значение 0xc1059ed8
595 Записывает в state_[ 1 ] значение 0x367cd507
596 Записывает в state_[ 2 ] значение 0x3070dd17
597 Записывает в state_[ 3 ] значение 0xf70e5939
598 Записывает в state_[ 4 ] значение 0xffc00b31
599 Записывает в state_[ 5 ] значение 0x68581511
600 Записывает в state_[ 6 ] значение 0x64f98fa7
601 Записывает в state_[ 7 ] значение 0xbefa4fa4
```

<a id="sym-1666184"></a>

## boost::hash2::sha2_224::sha2_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 610 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_224::sha2_224()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает init()
```

<a id="sym-1666185"></a>

## boost::hash2::sha2_224::sha2_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 615 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_224::sha2_224(std::uint64_t seed)
```

AST · строки 615–627

```
617 Вызывает init()
619 Если ( seed != 0 )
621   Объявляет — unsigned char tmp[ 8 ] = {};
622   Вызывает detail::write64le( tmp, seed )
624   Вызывает update( tmp, 8 )
625   Вызывает result()
```

<a id="sym-1666186"></a>

## boost::hash2::sha2_224::sha2_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 629 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_224::sha2_224(unsigned char const * p,std::size_t n)
```

AST · строки 629–638

```
631 Вызывает init()
633 Если ( n != 0 )
635   Вызывает update( p, n )
636   Вызывает result()
```

<a id="sym-1666187"></a>

## boost::hash2::sha2_224::sha2_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 641 · function

```
boost::hash2::sha2_224::sha2_224(void const * p,std::size_t n)
```

AST · строки 641–643

```
641 Инициализирует — : sha2_224( static_cast<unsigned char const*>( p ), n )
642 Пустое тело функции.
```

<a id="sym-1666188"></a>

## boost::hash2::sha2_224::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 647 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_224::result()
```

AST · строки 647–665

```
649 Объявляет — unsigned char bits[ 8 ] = {};
650 Вызывает detail::write64be( bits, n_ * 8 )
652 Объявляет — std::size_t k = m_ < 56 ? 56 - m_ : 64 + 56 - m_;
653 Объявляет — unsigned char padding[ 64 ] = { 0x80 };
655 Вызывает update( padding, k )
656 Вызывает update( bits, 8 )
657 Вызывает BOOST_ASSERT( m_ == 0 )
659 Объявляет — result_type digest;
660 Цикл — for( int i = 0; i < 7; ++i )
661   Вызывает detail::write32be( &digest[ i * 4 ], state_[ i ] )
664 Возвращает digest
```

<a id="sym-1666189"></a>

## boost::hash2::sha2_512::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 672 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_512::init()
```

AST · строки 672–682

```
674 Записывает в state_[ 0 ] значение 0x6a09e667f3bcc908
675 Записывает в state_[ 1 ] значение 0xbb67ae8584caa73b
676 Записывает в state_[ 2 ] значение 0x3c6ef372fe94f82b
677 Записывает в state_[ 3 ] значение 0xa54ff53a5f1d36f1
678 Записывает в state_[ 4 ] значение 0x510e527fade682d1
679 Записывает в state_[ 5 ] значение 0x9b05688c2b3e6c1f
680 Записывает в state_[ 6 ] значение 0x1f83d9abfb41bd6b
681 Записывает в state_[ 7 ] значение 0x5be0cd19137e2179
```

<a id="sym-1666190"></a>

## boost::hash2::sha2_512::sha2_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 692 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512::sha2_512()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает init()
```

<a id="sym-1666191"></a>

## boost::hash2::sha2_512::sha2_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 697 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512::sha2_512(std::uint64_t seed)
```

AST · строки 697–709

```
699 Вызывает init()
701 Если ( seed != 0 )
703   Объявляет — unsigned char tmp[ 8 ] = {};
704   Вызывает detail::write64le( tmp, seed )
706   Вызывает update( tmp, 8 )
707   Вызывает result()
```

<a id="sym-1666192"></a>

## boost::hash2::sha2_512::sha2_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 711 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512::sha2_512(unsigned char const * p,std::size_t n)
```

AST · строки 711–720

```
713 Вызывает init()
715 Если ( n != 0 )
717   Вызывает update( p, n )
718   Вызывает result()
```

<a id="sym-1666193"></a>

## boost::hash2::sha2_512::sha2_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 722 · function

```
boost::hash2::sha2_512::sha2_512(void const * p,std::size_t n)
```

AST · строки 722–724

```
722 Инициализирует — : sha2_512( static_cast<unsigned char const*>( p ), n )
723 Пустое тело функции.
```

<a id="sym-1666194"></a>

## boost::hash2::sha2_512::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 726 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_512::result()
```

AST · строки 726–745

```
728 Объявляет — unsigned char bits[ 16 ] = { 0 };
729 Вызывает detail::write64be( bits + 8, n_ * 8 )
731 Объявляет — std::size_t k = m_ < 112 ? 112 - m_ : 128 + 112 - m_;
732 Объявляет — unsigned char padding[ 128 ] = { 0x80 };
734 Вызывает update( padding, k )
735 Вызывает update( bits, 16 )
736 Вызывает BOOST_ASSERT( m_ == 0 )
738 Объявляет — result_type digest;
739 Цикл — for( int i = 0; i < 8; ++i )
741   Вызывает detail::write64be( &digest[ i * 8 ], state_[ i ] )
744 Возвращает digest
```

<a id="sym-1666195"></a>

## boost::hash2::sha2_384::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 752 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_384::init()
```

AST · строки 752–762

```
754 Записывает в state_[ 0 ] значение 0xcbbb9d5dc1059ed8
755 Записывает в state_[ 1 ] значение 0x629a292a367cd507
756 Записывает в state_[ 2 ] значение 0x9159015a3070dd17
757 Записывает в state_[ 3 ] значение 0x152fecd8f70e5939
758 Записывает в state_[ 4 ] значение 0x67332667ffc00b31
759 Записывает в state_[ 5 ] значение 0x8eb44a8768581511
760 Записывает в state_[ 6 ] значение 0xdb0c2e0d64f98fa7
761 Записывает в state_[ 7 ] значение 0x47b5481dbefa4fa4
```

<a id="sym-1666196"></a>

## boost::hash2::sha2_384::sha2_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 772 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_384::sha2_384()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 772–775

```
774 Вызывает init()
```

<a id="sym-1666197"></a>

## boost::hash2::sha2_384::sha2_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 777 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_384::sha2_384(std::uint64_t seed)
```

AST · строки 777–789

```
779 Вызывает init()
781 Если ( seed != 0 )
783   Объявляет — unsigned char tmp[ 8 ] = {};
784   Вызывает detail::write64le( tmp, seed )
786   Вызывает update( tmp, 8 )
787   Вызывает result()
```

<a id="sym-1666198"></a>

## boost::hash2::sha2_384::sha2_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 791 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_384::sha2_384(unsigned char const * p,std::size_t n)
```

AST · строки 791–800

```
793 Вызывает init()
795 Если ( n != 0 )
797   Вызывает update( p, n )
798   Вызывает result()
```

<a id="sym-1666199"></a>

## boost::hash2::sha2_384::sha2_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 802 · function

```
boost::hash2::sha2_384::sha2_384(void const * p,std::size_t n)
```

AST · строки 802–804

```
802 Инициализирует — : sha2_384( static_cast<unsigned char const*>( p ), n )
803 Пустое тело функции.
```

<a id="sym-1666200"></a>

## boost::hash2::sha2_384::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 806 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_384::result()
```

AST · строки 806–825

```
808 Объявляет — unsigned char bits[ 16 ] = { 0 };
809 Вызывает detail::write64be( bits + 8, n_ * 8 )
811 Объявляет — std::size_t k = m_ < 112 ? 112 - m_ : 128 + 112 - m_;
812 Объявляет — unsigned char padding[ 128 ] = { 0x80 };
814 Вызывает update( padding, k )
815 Вызывает update( bits, 16 )
816 Вызывает BOOST_ASSERT( m_ == 0 )
818 Объявляет — result_type digest;
819 Цикл — for( int i = 0; i < 6; ++i )
821   Вызывает detail::write64be( &digest[ i * 8 ], state_[ i ] )
824 Возвращает digest
```

<a id="sym-1666201"></a>

## boost::hash2::sha2_512_224::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 832 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_512_224::init()
```

AST · строки 832–842

```
834 Записывает в state_[ 0 ] значение 0x8c3d37c819544da2
835 Записывает в state_[ 1 ] значение 0x73e1996689dcd4d6
836 Записывает в state_[ 2 ] значение 0x1dfab7ae32ff9c82
837 Записывает в state_[ 3 ] значение 0x679dd514582f9fcf
838 Записывает в state_[ 4 ] значение 0x0f6d2b697bd44da8
839 Записывает в state_[ 5 ] значение 0x77e36f7304c48942
840 Записывает в state_[ 6 ] значение 0x3f9d85a86a1d36c8
841 Записывает в state_[ 7 ] значение 0x1112e6ad91d692a1
```

<a id="sym-1666202"></a>

## boost::hash2::sha2_512_224::sha2_512_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 852 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_224::sha2_512_224()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 852–855

```
854 Вызывает init()
```

<a id="sym-1666203"></a>

## boost::hash2::sha2_512_224::sha2_512_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 857 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_224::sha2_512_224(std::uint64_t seed)
```

AST · строки 857–869

```
859 Вызывает init()
861 Если ( seed != 0 )
863   Объявляет — unsigned char tmp[ 8 ] = {};
864   Вызывает detail::write64le( tmp, seed )
866   Вызывает update( tmp, 8 )
867   Вызывает result()
```

<a id="sym-1666204"></a>

## boost::hash2::sha2_512_224::sha2_512_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 871 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_224::sha2_512_224(unsigned char const * p,std::size_t n)
```

AST · строки 871–880

```
873 Вызывает init()
875 Если ( n != 0 )
877   Вызывает update( p, n )
878   Вызывает result()
```

<a id="sym-1666205"></a>

## boost::hash2::sha2_512_224::sha2_512_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 883 · function

```
boost::hash2::sha2_512_224::sha2_512_224(void const * p,std::size_t n)
```

AST · строки 883–885

```
883 Инициализирует — : sha2_512_224( static_cast<unsigned char const*>( p ), n )
884 Пустое тело функции.
```

<a id="sym-1666206"></a>

## boost::hash2::sha2_512_224::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 887 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_512_224::result()
```

AST · строки 887–907

```
889 Объявляет — unsigned char bits[ 16 ] = { 0 };
890 Вызывает detail::write64be( bits + 8, n_ * 8 )
892 Объявляет — std::size_t k = m_ < 112 ? 112 - m_ : 128 + 112 - m_;
893 Объявляет — unsigned char padding[ 128 ] = { 0x80 };
895 Вызывает update( padding, k )
896 Вызывает update( bits, 16 )
897 Вызывает BOOST_ASSERT( m_ == 0 )
899 Объявляет — result_type digest;
900 Цикл — for( int i = 0; i < 3; ++i )
902   Вызывает detail::write64be( &digest[ i * 8 ], state_[ i ] )
904 Вызывает detail::write32be( &digest[ 3 * 8 ], state_[ 3 ] >> 32 )
906 Возвращает digest
```

<a id="sym-1666207"></a>

## boost::hash2::sha2_512_256::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 914 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::sha2_512_256::init()
```

AST · строки 914–924

```
916 Записывает в state_[ 0 ] значение 0x22312194fc2bf72c
917 Записывает в state_[ 1 ] значение 0x9f555fa3c84c64c2
918 Записывает в state_[ 2 ] значение 0x2393b86b6f53b151
919 Записывает в state_[ 3 ] значение 0x963877195940eabd
920 Записывает в state_[ 4 ] значение 0x96283ee2a88effe3
921 Записывает в state_[ 5 ] значение 0xbe5e1e2553863992
922 Записывает в state_[ 6 ] значение 0x2b0199fc2c85b8aa
923 Записывает в state_[ 7 ] значение 0x0eb72ddc81c52ca2
```

<a id="sym-1666208"></a>

## boost::hash2::sha2_512_256::sha2_512_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 934 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_256::sha2_512_256()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает init()
```

<a id="sym-1666209"></a>

## boost::hash2::sha2_512_256::sha2_512_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 939 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_256::sha2_512_256(std::uint64_t seed)
```

AST · строки 939–951

```
941 Вызывает init()
943 Если ( seed != 0 )
945   Объявляет — unsigned char tmp[ 8 ] = {};
946   Вызывает detail::write64le( tmp, seed )
948   Вызывает update( tmp, 8 )
949   Вызывает result()
```

<a id="sym-1666210"></a>

## boost::hash2::sha2_512_256::sha2_512_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 953 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::sha2_512_256::sha2_512_256(unsigned char const * p,std::size_t n)
```

AST · строки 953–962

```
955 Вызывает init()
957 Если ( n != 0 )
959   Вызывает update( p, n )
960   Вызывает result()
```

<a id="sym-1666211"></a>

## boost::hash2::sha2_512_256::sha2_512_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 964 · function

```
boost::hash2::sha2_512_256::sha2_512_256(void const * p,std::size_t n)
```

AST · строки 964–966

```
964 Инициализирует — : sha2_512_256( static_cast<unsigned char const*>( p ), n )
965 Пустое тело функции.
```

<a id="sym-1666212"></a>

## boost::hash2::sha2_512_256::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha2.hpp, строка 968 · function

```
BOOST_CXX14_CONSTEXPR result_type boost::hash2::sha2_512_256::result()
```

AST · строки 968–987

```
970 Объявляет — unsigned char bits[ 16 ] = { 0 };
971 Вызывает detail::write64be( bits + 8, n_ * 8 )
973 Объявляет — std::size_t k = m_ < 112 ? 112 - m_ : 128 + 112 - m_;
974 Объявляет — unsigned char padding[ 128 ] = { 0x80 };
976 Вызывает update( padding, k )
977 Вызывает update( bits, 16 )
978 Вызывает BOOST_ASSERT( m_ == 0 )
980 Объявляет — result_type digest;
981 Цикл — for( int i = 0; i < 4; ++i )
983   Вызывает detail::write64be( &digest[ i * 8 ], state_[ i ] )
986 Возвращает digest
```

<a id="sym-1666213"></a>

## boost::hash2::detail::keccak_base::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 44 · function

```
void boost::hash2::detail::keccak_base::update(void const * pv,std::size_t n)
```

AST · строки 44–48

```
46 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
47 Вызывает update( p, n )
```

<a id="sym-1666214"></a>

## boost::hash2::detail::keccak_base::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 50 · function

```
BOOST_HASH2_SHA3_CONSTEXPR void boost::hash2::detail::keccak_base::update(unsigned char const * p,std::size_t n)
```

AST · строки 50–108

```
52 Записывает в finalized_ значение false
54 Объявляет — auto const block_len = R / 8;
56 Если ( m_ > 0 )
58   Объявляет — std::size_t k = block_len - m_;
60   Если ( n < k )
62     Записывает в k значение n
65   Цикл — for( std::size_t i = 0; i < k; ++i )
67     Обновляет state_[ m_ + i ] операцией ^= с p[ i ]
70   Обновляет p операцией += с k
71   Обновляет n операцией -= с k
72   Обновляет m_ операцией += с k
74   Если ( m_ < block_len )
74     Завершает вызов без значения
76   Вызывает BOOST_ASSERT( m_ == block_len )
78   Вызывает keccak_permute( state_ )
79   Записывает в m_ значение 0
82 Цикл с условием — while( n >= block_len )
84   Цикл — for( int i = 0; i < block_len; ++i )
86     Обновляет state_[ i ] операцией ^= с p[ i ]
89   Вызывает keccak_permute( state_ )
91   Обновляет p операцией += с block_len
92   Обновляет n операцией -= с block_len
95 Вызывает BOOST_ASSERT( n < block_len )
97 Если ( n > 0 )
99   Цикл — for( std::size_t i = 0; i < n; ++i )
101     Обновляет state_[ i ] операцией ^= с p[ i ]
104   Записывает в m_ значение n
107 Вызывает BOOST_ASSERT( m_ == n % block_len )
```

<a id="sym-1666215"></a>

## boost::hash2::detail::keccak_base::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 110 · function

```
BOOST_HASH2_SHA3_CONSTEXPR result_type boost::hash2::detail::keccak_base::result()
```

AST · строки 110–127

```
112 Объявляет — result_type digest;
114 Если ( !finalized_ )
116   Обновляет state_[ m_ ] операцией ^= с PaddingDelim
117   Обновляет state_[ R / 8 - 1 ] операцией ^= с 0x80
119   Записывает в m_ значение 0
120   Записывает в finalized_ значение true
123 Вызывает keccak_permute( state_ )
124 Вызывает detail::memcpy( digest.data(), state_, digest.size() )
126 Возвращает digest
```

<a id="sym-1666216"></a>

## boost::hash2::sha3_224::sha3_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 143 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_224::sha3_224()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1666217"></a>

## boost::hash2::sha3_224::sha3_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 147 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_224::sha3_224(std::uint64_t seed)
```

AST · строки 147–159

```
149 Если ( seed != 0 )
151   Объявляет — unsigned char tmp[ 8 ] = {};
153   Вызывает detail::write64le( tmp, seed )
154   Вызывает update( tmp, 8 )
156   Вызывает result()
157   Вызывает update( tmp, 0 )
```

<a id="sym-1666218"></a>

## boost::hash2::sha3_224::sha3_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 161 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_224::sha3_224(unsigned char const * p,std::size_t n)
```

AST · строки 161–169

```
163 Если ( n != 0 )
165   Вызывает update( p, n )
166   Вызывает result()
167   Вызывает update( p, 0 )
```

<a id="sym-1666219"></a>

## boost::hash2::sha3_224::sha3_224

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 171 · function

```
boost::hash2::sha3_224::sha3_224(void const * p,std::size_t n)
```

AST · строки 171–173

```
171 Инициализирует — : sha3_224( static_cast<unsigned char const*>( p ), n )
172 Пустое тело функции.
```

<a id="sym-1666220"></a>

## boost::hash2::sha3_256::sha3_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 180 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_256::sha3_256()
```

AST · строки 180–182

```
181 Пустое тело функции.
```

<a id="sym-1666221"></a>

## boost::hash2::sha3_256::sha3_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 184 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_256::sha3_256(std::uint64_t seed)
```

AST · строки 184–196

```
186 Если ( seed != 0 )
188   Объявляет — unsigned char tmp[ 8 ] = {};
190   Вызывает detail::write64le( tmp, seed )
191   Вызывает update( tmp, 8 )
193   Вызывает result()
194   Вызывает update( tmp, 0 )
```

<a id="sym-1666222"></a>

## boost::hash2::sha3_256::sha3_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 198 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_256::sha3_256(unsigned char const * p,std::size_t n)
```

AST · строки 198–206

```
200 Если ( n != 0 )
202   Вызывает update( p, n )
203   Вызывает result()
204   Вызывает update( p, 0 )
```

<a id="sym-1666223"></a>

## boost::hash2::sha3_256::sha3_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 208 · function

```
boost::hash2::sha3_256::sha3_256(void const * p,std::size_t n)
```

AST · строки 208–210

```
208 Инициализирует — : sha3_256( static_cast<unsigned char const*>( p ), n )
209 Пустое тело функции.
```

<a id="sym-1666224"></a>

## boost::hash2::sha3_384::sha3_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 217 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_384::sha3_384()
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-1666225"></a>

## boost::hash2::sha3_384::sha3_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 221 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_384::sha3_384(std::uint64_t seed)
```

AST · строки 221–233

```
223 Если ( seed != 0 )
225   Объявляет — unsigned char tmp[ 8 ] = {};
227   Вызывает detail::write64le( tmp, seed )
228   Вызывает update( tmp, 8 )
230   Вызывает result()
231   Вызывает update( tmp, 0 )
```

<a id="sym-1666226"></a>

## boost::hash2::sha3_384::sha3_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 235 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_384::sha3_384(unsigned char const * p,std::size_t n)
```

AST · строки 235–243

```
237 Если ( n != 0 )
239   Вызывает update( p, n )
240   Вызывает result()
241   Вызывает update( p, 0 )
```

<a id="sym-1666227"></a>

## boost::hash2::sha3_384::sha3_384

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 245 · function

```
boost::hash2::sha3_384::sha3_384(void const * p,std::size_t n)
```

AST · строки 245–247

```
245 Инициализирует — : sha3_384( static_cast<unsigned char const*>( p ), n )
246 Пустое тело функции.
```

<a id="sym-1666228"></a>

## boost::hash2::sha3_512::sha3_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 254 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_512::sha3_512()
```

AST · строки 254–256

```
255 Пустое тело функции.
```

<a id="sym-1666229"></a>

## boost::hash2::sha3_512::sha3_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 258 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_512::sha3_512(std::uint64_t seed)
```

AST · строки 258–270

```
260 Если ( seed != 0 )
262   Объявляет — unsigned char tmp[ 8 ] = {};
264   Вызывает detail::write64le( tmp, seed )
265   Вызывает update( tmp, 8 )
267   Вызывает result()
268   Вызывает update( tmp, 0 )
```

<a id="sym-1666230"></a>

## boost::hash2::sha3_512::sha3_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 272 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::sha3_512::sha3_512(unsigned char const * p,std::size_t n)
```

AST · строки 272–280

```
274 Если ( n != 0 )
276   Вызывает update( p, n )
277   Вызывает result()
278   Вызывает update( p, 0 )
```

<a id="sym-1666231"></a>

## boost::hash2::sha3_512::sha3_512

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 282 · function

```
boost::hash2::sha3_512::sha3_512(void const * p,std::size_t n)
```

AST · строки 282–284

```
282 Инициализирует — : sha3_512( static_cast<unsigned char const*>( p ), n )
283 Пустое тело функции.
```

<a id="sym-1666232"></a>

## boost::hash2::shake_128::shake_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 291 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_128::shake_128()
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-1666233"></a>

## boost::hash2::shake_128::shake_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 295 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_128::shake_128(std::uint64_t seed)
```

AST · строки 295–307

```
297 Если ( seed != 0 )
299   Объявляет — unsigned char tmp[ 8 ] = {};
301   Вызывает detail::write64le( tmp, seed )
302   Вызывает update( tmp, 8 )
304   Вызывает result()
305   Вызывает update( tmp, 0 )
```

<a id="sym-1666234"></a>

## boost::hash2::shake_128::shake_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 309 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_128::shake_128(unsigned char const * p,std::size_t n)
```

AST · строки 309–317

```
311 Если ( n != 0 )
313   Вызывает update( p, n )
314   Вызывает result()
315   Вызывает update( p, 0 )
```

<a id="sym-1666235"></a>

## boost::hash2::shake_128::shake_128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 319 · function

```
boost::hash2::shake_128::shake_128(void const * p,std::size_t n)
```

AST · строки 319–321

```
319 Инициализирует — : shake_128( static_cast<unsigned char const*>( p ), n )
320 Пустое тело функции.
```

<a id="sym-1666236"></a>

## boost::hash2::shake_256::shake_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 328 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_256::shake_256()
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-1666237"></a>

## boost::hash2::shake_256::shake_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 332 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_256::shake_256(std::uint64_t seed)
```

AST · строки 332–344

```
334 Если ( seed != 0 )
336   Объявляет — unsigned char tmp[ 8 ] = {};
338   Вызывает detail::write64le( tmp, seed )
339   Вызывает update( tmp, 8 )
341   Вызывает result()
342   Вызывает update( tmp, 0 )
```

<a id="sym-1666238"></a>

## boost::hash2::shake_256::shake_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 346 · function

```
BOOST_HASH2_SHA3_CONSTEXPR boost::hash2::shake_256::shake_256(unsigned char const * p,std::size_t n)
```

AST · строки 346–354

```
348 Если ( n != 0 )
350   Вызывает update( p, n )
351   Вызывает result()
352   Вызывает update( p, 0 )
```

<a id="sym-1666239"></a>

## boost::hash2::shake_256::shake_256

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/sha3.hpp, строка 356 · function

```
boost::hash2::shake_256::shake_256(void const * p,std::size_t n)
```

AST · строки 356–358

```
356 Инициализирует — : shake_256( static_cast<unsigned char const*>( p ), n )
357 Пустое тело функции.
```

<a id="sym-1666240"></a>

## boost::hash2::siphash_64::sipround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 41 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_64::sipround()
```

AST · строки 41–57

```
43 Обновляет v0 операцией += с v1
44 Записывает в v1 значение detail::rotl(v1, 13)
45 Обновляет v1 операцией ^= с v0
46 Записывает в v0 значение detail::rotl(v0, 32)
47 Обновляет v2 операцией += с v3
48 Записывает в v3 значение detail::rotl(v3, 16)
49 Обновляет v3 операцией ^= с v2
50 Обновляет v0 операцией += с v3
51 Записывает в v3 значение detail::rotl(v3, 21)
52 Обновляет v3 операцией ^= с v0
53 Обновляет v2 операцией += с v1
54 Записывает в v1 значение detail::rotl(v1, 17)
55 Обновляет v1 операцией ^= с v2
56 Записывает в v2 значение detail::rotl(v2, 32)
```

<a id="sym-1666241"></a>

## boost::hash2::siphash_64::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 59 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_64::update_(unsigned char const * p)
```

AST · строки 59–69

```
61 Объявляет — std::uint64_t m = detail::read64le( p );
63 Обновляет v3 операцией ^= с m
65 Вызывает sipround()
66 Вызывает sipround()
68 Обновляет v0 операцией ^= с m
```

<a id="sym-1666242"></a>

## boost::hash2::siphash_64::siphash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 75 · prototype

```
boost::hash2::siphash_64::siphash_64()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666243"></a>

## boost::hash2::siphash_64::siphash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::siphash_64::siphash_64(std::uint64_t seed)
```

AST · строки 77–81

```
79 Обновляет v0 операцией ^= с seed
80 Обновляет v2 операцией ^= с seed
```

<a id="sym-1666244"></a>

## boost::hash2::siphash_64::siphash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 83 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::siphash_64::siphash_64(unsigned char const * p,std::size_t n)
```

AST · строки 83–100

```
85 Если ( n == 16 )
87   Объявляет — std::uint64_t k0 = detail::read64le( p + 0 );
88   Объявляет — std::uint64_t k1 = detail::read64le( p + 8 );
90   Обновляет v0 операцией ^= с k0
91   Обновляет v1 операцией ^= с k1
92   Обновляет v2 операцией ^= с k0
93   Обновляет v3 операцией ^= с k1
95 Иначе
95   Если ( n != 0 )
97     Вызывает update( p, n )
98     Вызывает result()
```

<a id="sym-1666245"></a>

## boost::hash2::siphash_64::siphash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 102 · function

```
boost::hash2::siphash_64::siphash_64(void const * p,std::size_t n)
```

AST · строки 102–104

```
102 Инициализирует — : siphash_64( static_cast<unsigned char const*>( p ), n )
103 Пустое тело функции.
```

<a id="sym-1666246"></a>

## boost::hash2::siphash_64::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 106 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_64::update(unsigned char const * p,std::size_t n)
```

AST · строки 106–159

```
108 Вызывает BOOST_ASSERT( m_ == n_ % 8 )
110 Если ( n == 0 )
110   Завершает вызов без значения
112 Обновляет n_ операцией += с n
114 Если ( m_ > 0 )
116   Объявляет — std::size_t k = 8 - m_;
118   Если ( n < k )
120     Записывает в k значение n
123   Вызывает detail::memcpy( buffer_ + m_, p, k )
125   Обновляет p операцией += с k
126   Обновляет n операцией -= с k
127   Обновляет m_ операцией += с k
129   Если ( m_ < 8 )
129     Завершает вызов без значения
131   Вызывает BOOST_ASSERT( m_ == 8 )
133   Вызывает update_( buffer_ )
134   Записывает в m_ значение 0
137   Вызывает detail::memset( buffer_, 0, 8 )
140 Вызывает BOOST_ASSERT( m_ == 0 )
142 Цикл с условием — while( n >= 8 )
144   Вызывает update_( p )
146   Обновляет p операцией += с 8
147   Обновляет n операцией -= с 8
150 Вызывает BOOST_ASSERT( n < 8 )
152 Если ( n > 0 )
154   Вызывает detail::memcpy( buffer_, p, n )
155   Записывает в m_ значение n
158 Вызывает BOOST_ASSERT( m_ == n_ % 8 )
```

<a id="sym-1666247"></a>

## boost::hash2::siphash_64::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 161 · function

```
void boost::hash2::siphash_64::update(void const * pv,std::size_t n)
```

AST · строки 161–165

```
163 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
164 Вызывает update( p, n )
```

<a id="sym-1666248"></a>

## boost::hash2::siphash_64::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 167 · function

```
BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::siphash_64::result()
```

Границы Ctags · строки 167–191

```
169 Вызывает BOOST_ASSERT( m_ == n_ % 8 )
171 Вызывает detail::memset( buffer_ + m_, 0, 8 - m_ )
173 Записывает в buffer_[ 7 ] значение static_cast<unsigned char>( n_ & 0xFF )
175 Вызывает update_( buffer_ )
177 Обновляет v2 операцией ^= с 0xFF
179 Вызывает sipround()
180 Вызывает sipround()
181 Вызывает sipround()
182 Вызывает sipround()
184 Обновляет n_ операцией += с 8 - m_
185 Записывает в m_ значение 0
188 Вызывает detail::memset( buffer_, 0, 8 )
190 Возвращает v0 ^ v1 ^ v2 ^ v3
```

<a id="sym-1666249"></a>

## boost::hash2::siphash_32::sipround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 210 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_32::sipround()
```

AST · строки 210–226

```
212 Обновляет v0 операцией += с v1
213 Записывает в v1 значение detail::rotl(v1, 5)
214 Обновляет v1 операцией ^= с v0
215 Записывает в v0 значение detail::rotl(v0, 16)
216 Обновляет v2 операцией += с v3
217 Записывает в v3 значение detail::rotl(v3, 8)
218 Обновляет v3 операцией ^= с v2
219 Обновляет v0 операцией += с v3
220 Записывает в v3 значение detail::rotl(v3, 7)
221 Обновляет v3 операцией ^= с v0
222 Обновляет v2 операцией += с v1
223 Записывает в v1 значение detail::rotl(v1, 13)
224 Обновляет v1 операцией ^= с v2
225 Записывает в v2 значение detail::rotl(v2, 16)
```

<a id="sym-1666250"></a>

## boost::hash2::siphash_32::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 228 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_32::update_(unsigned char const * p)
```

AST · строки 228–238

```
230 Объявляет — std::uint32_t m = detail::read32le( p );
232 Обновляет v3 операцией ^= с m
234 Вызывает sipround()
235 Вызывает sipround()
237 Обновляет v0 операцией ^= с m
```

<a id="sym-1666251"></a>

## boost::hash2::siphash_32::siphash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 244 · prototype

```
boost::hash2::siphash_32::siphash_32()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666252"></a>

## boost::hash2::siphash_32::siphash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 246 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::siphash_32::siphash_32(std::uint64_t seed)
```

AST · строки 246–255

```
248 Объявляет — std::uint32_t k0 = static_cast<std::uint32_t>( seed );
249 Объявляет — std::uint32_t k1 = static_cast<std::uint32_t>( seed >> 32 );
251 Обновляет v0 операцией ^= с k0
252 Обновляет v1 операцией ^= с k1
253 Обновляет v2 операцией ^= с k0
254 Обновляет v3 операцией ^= с k1
```

<a id="sym-1666253"></a>

## boost::hash2::siphash_32::siphash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 257 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::siphash_32::siphash_32(unsigned char const * p,std::size_t n)
```

AST · строки 257–274

```
259 Если ( n == 8 )
261   Объявляет — std::uint32_t k0 = detail::read32le( p + 0 );
262   Объявляет — std::uint32_t k1 = detail::read32le( p + 4 );
264   Обновляет v0 операцией ^= с k0
265   Обновляет v1 операцией ^= с k1
266   Обновляет v2 операцией ^= с k0
267   Обновляет v3 операцией ^= с k1
269 Иначе
269   Если ( n != 0 )
271     Вызывает update( p, n )
272     Вызывает result()
```

<a id="sym-1666254"></a>

## boost::hash2::siphash_32::siphash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 276 · function

```
boost::hash2::siphash_32::siphash_32(void const * p,std::size_t n)
```

AST · строки 276–278

```
276 Инициализирует — : siphash_32( static_cast<unsigned char const*>( p ), n )
277 Пустое тело функции.
```

<a id="sym-1666255"></a>

## boost::hash2::siphash_32::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 280 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::siphash_32::update(unsigned char const * p,std::size_t n)
```

AST · строки 280–333

```
282 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
284 Если ( n == 0 )
284   Завершает вызов без значения
286 Обновляет n_ операцией += с static_cast<std::uint32_t>( n )
288 Если ( m_ > 0 )
290   Объявляет — std::uint32_t k = 4 - m_;
292   Если ( n < k )
294     Записывает в k значение static_cast<std::uint32_t>( n )
297   Вызывает detail::memcpy( buffer_ + m_, p, k )
299   Обновляет p операцией += с k
300   Обновляет n операцией -= с k
301   Обновляет m_ операцией += с k
303   Если ( m_ < 4 )
303     Завершает вызов без значения
305   Вызывает BOOST_ASSERT( m_ == 4 )
307   Вызывает update_( buffer_ )
308   Записывает в m_ значение 0
311   Вызывает detail::memset( buffer_, 0, 4 )
314 Вызывает BOOST_ASSERT( m_ == 0 )
316 Цикл с условием — while( n >= 4 )
318   Вызывает update_( p )
320   Обновляет p операцией += с 4
321   Обновляет n операцией -= с 4
324 Вызывает BOOST_ASSERT( n < 4 )
326 Если ( n > 0 )
328   Вызывает detail::memcpy( buffer_, p, n )
329   Записывает в m_ значение static_cast<std::uint32_t>( n )
332 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
```

<a id="sym-1666256"></a>

## boost::hash2::siphash_32::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 335 · function

```
void boost::hash2::siphash_32::update(void const * pv,std::size_t n)
```

AST · строки 335–339

```
337 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
338 Вызывает update( p, n )
```

<a id="sym-1666257"></a>

## boost::hash2::siphash_32::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/siphash.hpp, строка 341 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::siphash_32::result()
```

Границы Ctags · строки 341–365

```
343 Вызывает BOOST_ASSERT( m_ == n_ % 4 )
345 Вызывает detail::memset( buffer_ + m_, 0, 4 - m_ )
347 Записывает в buffer_[ 3 ] значение static_cast<unsigned char>( n_ & 0xFF )
349 Вызывает update_( buffer_ )
351 Обновляет v2 операцией ^= с 0xFF
353 Вызывает sipround()
354 Вызывает sipround()
355 Вызывает sipround()
356 Вызывает sipround()
358 Обновляет n_ операцией += с 4 - m_
359 Записывает в m_ значение 0
362 Вызывает detail::memset( buffer_, 0, 4 )
364 Возвращает v1 ^ v3
```

<a id="sym-1666258"></a>

## boost::hash2::xxhash_32::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 54 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_32::init(std::uint32_t seed)
```

AST · строки 54–60

```
56 Записывает в v1_ значение seed + P1 + P2
57 Записывает в v2_ значение seed + P2
58 Записывает в v3_ значение seed
59 Записывает в v4_ значение seed - P1
```

<a id="sym-1666259"></a>

## boost::hash2::xxhash_32::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 62 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::xxhash_32::round(std::uint32_t seed,std::uint32_t input)
```

Границы Ctags · строки 62–68

```
64 Обновляет seed операцией += с input * P2
65 Записывает в seed значение detail::rotl( seed, 13 )
66 Обновляет seed операцией *= с P1
67 Возвращает seed
```

<a id="sym-1666260"></a>

## boost::hash2::xxhash_32::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 70 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_32::update_(unsigned char const * p,std::size_t k)
```

AST · строки 70–89

```
72 Объявляет — std::uint32_t v1 = v1_;
73 Объявляет — std::uint32_t v2 = v2_;
74 Объявляет — std::uint32_t v3 = v3_;
75 Объявляет — std::uint32_t v4 = v4_;
77 Цикл — for( std::size_t i = 0; i < k; ++i, p += 16 )
79   Записывает в v1 значение round( v1, detail::read32le( p + 0 ) )
80   Записывает в v2 значение round( v2, detail::read32le( p + 4 ) )
81   Записывает в v3 значение round( v3, detail::read32le( p + 8 ) )
82   Записывает в v4 значение round( v4, detail::read32le( p + 12 ) )
85 Записывает в v1_ значение v1
86 Записывает в v2_ значение v2
87 Записывает в v3_ значение v3
88 Записывает в v4_ значение v4
```

<a id="sym-1666261"></a>

## boost::hash2::xxhash_32::xxhash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 95 · prototype

```
boost::hash2::xxhash_32::xxhash_32()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666262"></a>

## boost::hash2::xxhash_32::xxhash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 97 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::xxhash_32::xxhash_32(std::uint64_t seed)
```

AST · строки 97–111

```
99 Объявляет — std::uint32_t s0 = static_cast<std::uint32_t>( seed );
100 Объявляет — std::uint32_t s1 = static_cast<std::uint32_t>( seed >> 32 );
102 Вызывает init( s0 )
104 Если ( s1 != 0 )
106   Записывает в v1_ значение round( v1_, s1 )
107   Записывает в v2_ значение round( v2_, s1 )
108   Записывает в v3_ значение round( v3_, s1 )
109   Записывает в v4_ значение round( v4_, s1 )
```

<a id="sym-1666263"></a>

## boost::hash2::xxhash_32::xxhash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 113 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::xxhash_32::xxhash_32(unsigned char const * p,std::size_t n)
```

AST · строки 113–120

```
115 Если ( n != 0 )
117   Вызывает update( p, n )
118   Вызывает result()
```

<a id="sym-1666264"></a>

## boost::hash2::xxhash_32::xxhash_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 122 · function

```
boost::hash2::xxhash_32::xxhash_32(void const * p,std::size_t n)
```

AST · строки 122–124

```
122 Инициализирует — : xxhash_32( static_cast<unsigned char const*>( p ), n )
123 Пустое тело функции.
```

<a id="sym-1666265"></a>

## boost::hash2::xxhash_32::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 126 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_32::update(unsigned char const * p,std::size_t n)
```

AST · строки 126–177

```
128 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
130 Если ( n == 0 )
130   Завершает вызов без значения
132 Обновляет n_ операцией += с n
134 Если ( m_ > 0 )
136   Объявляет — std::size_t k = 16 - m_;
138   Если ( n < k )
140     Записывает в k значение n
143   Вызывает detail::memcpy( buffer_ + m_, p, k )
145   Обновляет p операцией += с k
146   Обновляет n операцией -= с k
147   Обновляет m_ операцией += с k
149   Если ( m_ < 16 )
149     Завершает вызов без значения
151   Вызывает BOOST_ASSERT( m_ == 16 )
153   Вызывает update_( buffer_, 1 )
154   Записывает в m_ значение 0
157 Вызывает BOOST_ASSERT( m_ == 0 )
160 Объявляет — std::size_t k = n / 16;
162 Вызывает update_( p, k )
164 Обновляет p операцией += с 16 * k
165 Обновляет n операцией -= с 16 * k
168 Вызывает BOOST_ASSERT( n < 16 )
170 Если ( n > 0 )
172   Вызывает detail::memcpy( buffer_, p, n )
173   Записывает в m_ значение n
176 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
```

<a id="sym-1666266"></a>

## boost::hash2::xxhash_32::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 179 · function

```
void boost::hash2::xxhash_32::update(void const * pv,std::size_t n)
```

AST · строки 179–183

```
181 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
182 Вызывает update( p, n )
```

<a id="sym-1666267"></a>

## boost::hash2::xxhash_32::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 185 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::hash2::xxhash_32::result()
```

Границы Ctags · строки 185–244

```
187 Вызывает BOOST_ASSERT( m_ == n_ % 16 )
189 Объявляет — std::uint32_t h = 0;
191 Если ( n_ >= 16 )
193   Записывает в h значение detail::rotl( v1_, 1 ) + detail::rotl( v2_, 7 ) + detail::rotl( v3_, 12 ) + detail::rotl( v4_, 18 )
195 Иначе
197   Записывает в h значение v3_ + P5
200 Обновляет h операцией += с static_cast<std::uint32_t>( n_ )
202 Объявляет — unsigned char const * p = buffer_;
204 Объявляет — std::size_t m = m_;
206 Цикл с условием — while( m >= 4 )
208   Обновляет h операцией += с detail::read32le( p ) * P3
209   Записывает в h значение detail::rotl( h, 17 ) * P4
211   Обновляет p операцией += с 4
212   Обновляет m операцией -= с 4
215 Цикл с условием — while( m > 0 )
217   Обновляет h операцией += с p[0] * P5
218   Записывает в h значение detail::rotl( h, 11 ) * P1
220   Операция — ++p
221   Операция — --m
224 Обновляет n_ операцией += с 16 - m_
225 Записывает в m_ значение 0
228 Вызывает detail::memset( buffer_, 0, 16 )
231 Обновляет v1_ операцией += с h
232 Обновляет v2_ операцией += с h
233 Обновляет v3_ операцией -= с h
234 Обновляет v4_ операцией -= с h
237 Обновляет h операцией ^= с h >> 15
238 Обновляет h операцией *= с P2
239 Обновляет h операцией ^= с h >> 13
240 Обновляет h операцией *= с P3
241 Обновляет h операцией ^= с h >> 16
243 Возвращает h
```

<a id="sym-1666268"></a>

## boost::hash2::xxhash_64::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 271 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_64::init(std::uint64_t seed)
```

AST · строки 271–277

```
273 Записывает в v1_ значение seed + P1 + P2
274 Записывает в v2_ значение seed + P2
275 Записывает в v3_ значение seed
276 Записывает в v4_ значение seed - P1
```

<a id="sym-1666269"></a>

## boost::hash2::xxhash_64::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 279 · function

```
BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::xxhash_64::round(std::uint64_t seed,std::uint64_t input)
```

Границы Ctags · строки 279–285

```
281 Обновляет seed операцией += с input * P2
282 Записывает в seed значение detail::rotl( seed, 31 )
283 Обновляет seed операцией *= с P1
284 Возвращает seed
```

<a id="sym-1666270"></a>

## boost::hash2::xxhash_64::merge_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 287 · function

```
BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::xxhash_64::merge_round(std::uint64_t acc,std::uint64_t val)
```

Границы Ctags · строки 287–293

```
289 Записывает в val значение round( 0, val )
290 Обновляет acc операцией ^= с val
291 Записывает в acc значение acc * P1 + P4
292 Возвращает acc
```

<a id="sym-1666271"></a>

## boost::hash2::xxhash_64::update_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 295 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_64::update_(unsigned char const * p,std::size_t k)
```

AST · строки 295–314

```
297 Объявляет — std::uint64_t v1 = v1_;
298 Объявляет — std::uint64_t v2 = v2_;
299 Объявляет — std::uint64_t v3 = v3_;
300 Объявляет — std::uint64_t v4 = v4_;
302 Цикл — for( std::size_t i = 0; i < k; ++i, p += 32 )
304   Записывает в v1 значение round( v1, detail::read64le( p + 0 ) )
305   Записывает в v2 значение round( v2, detail::read64le( p + 8 ) )
306   Записывает в v3 значение round( v3, detail::read64le( p + 16 ) )
307   Записывает в v4 значение round( v4, detail::read64le( p + 24 ) )
310 Записывает в v1_ значение v1
311 Записывает в v2_ значение v2
312 Записывает в v3_ значение v3
313 Записывает в v4_ значение v4
```

<a id="sym-1666272"></a>

## boost::hash2::xxhash_64::xxhash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 320 · prototype

```
boost::hash2::xxhash_64::xxhash_64()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666273"></a>

## boost::hash2::xxhash_64::xxhash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 322 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::xxhash_64::xxhash_64(std::uint64_t seed)
```

Передаёт управление init с аргументами  seed . Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает init( seed )
```

<a id="sym-1666274"></a>

## boost::hash2::xxhash_64::xxhash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 327 · function

```
BOOST_CXX14_CONSTEXPR boost::hash2::xxhash_64::xxhash_64(unsigned char const * p,std::size_t n)
```

AST · строки 327–334

```
329 Если ( n != 0 )
331   Вызывает update( p, n )
332   Вызывает result()
```

<a id="sym-1666275"></a>

## boost::hash2::xxhash_64::xxhash_64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 336 · function

```
boost::hash2::xxhash_64::xxhash_64(void const * p,std::size_t n)
```

AST · строки 336–338

```
336 Инициализирует — : xxhash_64( static_cast<unsigned char const*>( p ), n )
337 Пустое тело функции.
```

<a id="sym-1666276"></a>

## boost::hash2::xxhash_64::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 340 · function

```
BOOST_CXX14_CONSTEXPR void boost::hash2::xxhash_64::update(unsigned char const * p,std::size_t n)
```

AST · строки 340–391

```
342 Вызывает BOOST_ASSERT( m_ == n_ % 32 )
344 Если ( n == 0 )
344   Завершает вызов без значения
346 Обновляет n_ операцией += с n
348 Если ( m_ > 0 )
350   Объявляет — std::size_t k = 32 - m_;
352   Если ( n < k )
354     Записывает в k значение n
357   Вызывает detail::memcpy( buffer_ + m_, p, k )
359   Обновляет p операцией += с k
360   Обновляет n операцией -= с k
361   Обновляет m_ операцией += с k
363   Если ( m_ < 32 )
363     Завершает вызов без значения
365   Вызывает BOOST_ASSERT( m_ == 32 )
367   Вызывает update_( buffer_, 1 )
368   Записывает в m_ значение 0
371 Вызывает BOOST_ASSERT( m_ == 0 )
374 Объявляет — std::size_t k = n / 32;
376 Вызывает update_( p, k )
378 Обновляет p операцией += с 32 * k
379 Обновляет n операцией -= с 32 * k
382 Вызывает BOOST_ASSERT( n < 32 )
384 Если ( n > 0 )
386   Вызывает detail::memcpy( buffer_, p, n )
387   Записывает в m_ значение n
390 Вызывает BOOST_ASSERT( m_ == n_ % 32 )
```

<a id="sym-1666277"></a>

## boost::hash2::xxhash_64::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 393 · function

```
void boost::hash2::xxhash_64::update(void const * pv,std::size_t n)
```

AST · строки 393–397

```
395 Объявляет — unsigned char const* p = static_cast<unsigned char const*>( pv );
396 Вызывает update( p, n )
```

<a id="sym-1666278"></a>

## boost::hash2::xxhash_64::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hash2/xxhash.hpp, строка 399 · function

```
BOOST_CXX14_CONSTEXPR std::uint64_t boost::hash2::xxhash_64::result()
```

Границы Ctags · строки 399–474

```
401 Вызывает BOOST_ASSERT( m_ == n_ % 32 )
403 Объявляет — std::uint64_t h = 0;
405 Если ( n_ >= 32 )
407   Записывает в h значение detail::rotl( v1_, 1 ) + detail::rotl( v2_, 7 ) + detail::rotl( v3_, 12 ) + detail::rotl( v4_, 18 )
409   Записывает в h значение merge_round( h, v1_ )
410   Записывает в h значение merge_round( h, v2_ )
411   Записывает в h значение merge_round( h, v3_ )
412   Записывает в h значение merge_round( h, v4_ )
414 Иначе
416   Записывает в h значение v3_ + P5
419 Обновляет h операцией += с n_
421 Объявляет — unsigned char const * p = buffer_;
423 Объявляет — std::size_t m = m_;
425 Цикл с условием — while( m >= 8 )
427   Объявляет — std::uint64_t k1 = round( 0, detail::read64le( p ) );
429   Обновляет h операцией ^= с k1
430   Записывает в h значение detail::rotl( h, 27 ) * P1 + P4
432   Обновляет p операцией += с 8
433   Обновляет m операцией -= с 8
436 Цикл с условием — while( m >= 4 )
438   Обновляет h операцией ^= с static_cast<std::uint64_t>( detail::read32le( p ) ) * P1
439   Записывает в h значение detail::rotl( h, 23 ) * P2 + P3
441   Обновляет p операцией += с 4
442   Обновляет m операцией -= с 4
445 Цикл с условием — while( m > 0 )
447   Обновляет h операцией ^= с p[0] * P5
448   Записывает в h значение detail::rotl( h, 11 ) * P1
450   Операция — ++p
451   Операция — --m
454 Обновляет n_ операцией += с 32 - m_
455 Записывает в m_ значение 0
458 Вызывает detail::memset( buffer_, 0, 32 )
461 Обновляет v1_ операцией += с h
462 Обновляет v2_ операцией += с h
463 Обновляет v3_ операцией -= с h
464 Обновляет v4_ операцией -= с h
467 Обновляет h операцией ^= с h >> 33
468 Обновляет h операцией *= с P2
469 Обновляет h операцией ^= с h >> 29
470 Обновляет h операцией *= с P3
471 Обновляет h операцией ^= с h >> 32
473 Возвращает h
```

<a id="sym-1666279"></a>

## boost::heap::detail::make_binomial_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 61 · function

```
boost::heap::detail::make_binomial_heap_base::type::type(compare_argument const & arg)
```

AST · строки 61–63

```
61 Инициализирует — : base_type( arg )
63 Пустое тело функции.
```

<a id="sym-1666280"></a>

## boost::heap::detail::make_binomial_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 65 · function

```
boost::heap::detail::make_binomial_heap_base::type::type(allocator_type const & alloc)
```

AST · строки 65–67

```
65 Инициализирует — : allocator_type( alloc )
67 Пустое тело функции.
```

<a id="sym-1666281"></a>

## boost::heap::detail::make_binomial_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 69 · function

```
boost::heap::detail::make_binomial_heap_base::type::type(type const & rhs)
```

AST · строки 69–72

```
69 Инициализирует — : base_type( rhs ), allocator_type( rhs )
72 Пустое тело функции.
```

<a id="sym-1666282"></a>

## boost::heap::detail::make_binomial_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 74 · function

```
boost::heap::detail::make_binomial_heap_base::type::type(type && rhs)
```

AST · строки 74–77

```
74 Инициализирует — : base_type( std::move( static_cast< base_type& >( rhs ) ) ), allocator_type( std::move( static_cast< allocator_type& >( rhs ) ) )
77 Пустое тело функции.
```

<a id="sym-1666283"></a>

## boost::heap::detail::make_binomial_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 79 · function

```
type & boost::heap::detail::make_binomial_heap_base::type::operator =(type && rhs)
```

Границы Ctags · строки 79–84

```
81 Вызывает base_type::operator=( std::move( static_cast< base_type& >( rhs ) ) )
82 Вызывает allocator_type::operator=( std::move( static_cast< allocator_type& >( rhs ) ) )
83 Возвращает *this
```

<a id="sym-1666284"></a>

## boost::heap::detail::make_binomial_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 86 · function

```
type & boost::heap::detail::make_binomial_heap_base::type::operator =(type const & rhs)
```

Границы Ctags · строки 86–91

```
88 Вызывает base_type::operator=( static_cast< base_type const& >( rhs ) )
89 Вызывает allocator_type::operator=( static_cast< allocator_type const& >( rhs ) )
90 Возвращает *this
```

<a id="sym-1666285"></a>

## boost::heap::binomial_heap::binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 219 · function

```
boost::heap::binomial_heap::binomial_heap(value_compare const & cmp=value_compare ())
```

AST · строки 219–222

```
219 Инициализирует — : super_t( cmp ), top_element( 0 )
222 Пустое тело функции.
```

<a id="sym-1666286"></a>

## boost::heap::binomial_heap::binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 225 · function

```
boost::heap::binomial_heap::binomial_heap(allocator_type const & alloc)
```

AST · строки 225–228

```
225 Инициализирует — : super_t( alloc ), top_element( 0 )
228 Пустое тело функции.
```

<a id="sym-1666287"></a>

## boost::heap::binomial_heap::binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 231 · function

```
boost::heap::binomial_heap::binomial_heap(binomial_heap const & rhs)
```

AST · строки 231–240

```
231 Инициализирует — : super_t( rhs ), top_element( 0 )
235 Если ( rhs.empty() )
236   Завершает вызов без значения
238 Вызывает clone_forest( rhs )
239 Вызывает size_holder::set_size( rhs.get_size() )
```

<a id="sym-1666288"></a>

## boost::heap::binomial_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 243 · function

```
binomial_heap & boost::heap::binomial_heap::operator =(binomial_heap const & rhs)
```

Границы Ctags · строки 243–254

```
245 Вызывает clear()
246 Вызывает size_holder::set_size( rhs.get_size() )
247 Записывает в static_cast< super_t& >( *this ) значение rhs
249 Если ( rhs.empty() )
250   Записывает в top_element значение nullptr
251 Иначе
252   Вызывает clone_forest( rhs )
253 Возвращает *this
```

<a id="sym-1666289"></a>

## boost::heap::binomial_heap::binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 257 · function

```
boost::heap::binomial_heap::binomial_heap(binomial_heap && rhs)
```

AST · строки 257–263

```
257 Инициализирует — : super_t( std::move( rhs ) ), top_element( rhs.top_element )
261 Вызывает trees.splice( trees.begin(), rhs.trees )
262 Записывает в rhs.top_element значение nullptr
```

<a id="sym-1666290"></a>

## boost::heap::binomial_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 266 · function

```
binomial_heap & boost::heap::binomial_heap::operator =(binomial_heap && rhs)
```

Границы Ctags · строки 266–274

```
268 Вызывает clear()
269 Вызывает super_t::operator=( std::move( rhs ) )
270 Вызывает trees.splice( trees.begin(), rhs.trees )
271 Записывает в top_element значение rhs.top_element
272 Записывает в rhs.top_element значение nullptr
273 Возвращает *this
```

<a id="sym-1666291"></a>

## boost::heap::binomial_heap::~binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 276 · function

```
boost::heap::binomial_heap::~binomial_heap(void)
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает clear()
```

<a id="sym-1666292"></a>

## boost::heap::binomial_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 282 · function

```
bool boost::heap::binomial_heap::empty(void) const
```

Результат определяет оператор == для левого операнда top_element и правого операнда nullptr.

AST · строки 282–285

```
284 Возвращает top_element == nullptr
```

<a id="sym-1666293"></a>

## boost::heap::binomial_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 293 · function

```
size_type boost::heap::binomial_heap::size(void) const
```

AST · строки 293–302

```
295 Если ( constant_time_size )
296   Возвращает size_holder::get_size()
298 Если ( empty() )
299   Возвращает 0
300 Иначе
301   Возвращает detail::count_list_nodes< node_type, node_list_type >( trees )
```

<a id="sym-1666294"></a>

## boost::heap::binomial_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 305 · function

```
size_type boost::heap::binomial_heap::max_size(void) const
```

AST · строки 305–309

```
307 Объявляет — const allocator_type& alloc = *this;
308 Возвращает boost::allocator_max_size( alloc )
```

<a id="sym-1666295"></a>

## boost::heap::binomial_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 312 · function

```
void boost::heap::binomial_heap::clear(void)
```

AST · строки 312–319

```
314 Операция — typedef detail::node_disposer< node_type, typename node_list_type::value_type, allocator_type > disposer;
315 Вызывает trees.clear_and_dispose( disposer( *this ) )
317 Вызывает size_holder::set_size( 0 )
318 Записывает в top_element значение nullptr
```

<a id="sym-1666296"></a>

## boost::heap::binomial_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 322 · function

```
allocator_type boost::heap::binomial_heap::get_allocator(void) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 322–325

```
324 Возвращает *this
```

<a id="sym-1666297"></a>

## boost::heap::binomial_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 328 · function

```
void boost::heap::binomial_heap::swap(binomial_heap & rhs)
```

AST · строки 328–333

```
330 Вызывает super_t::swap( rhs )
331 Вызывает std::swap( top_element, rhs.top_element )
332 Вызывает trees.swap( rhs.trees )
```

<a id="sym-1666298"></a>

## boost::heap::binomial_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 336 · function

```
const_reference boost::heap::binomial_heap::top(void) const
```

AST · строки 336–341

```
338 Вызывает BOOST_ASSERT( !empty() )
340 Возвращает super_t::get_value( top_element->value )
```

<a id="sym-1666299"></a>

## boost::heap::binomial_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 349 · function

```
handle_type boost::heap::binomial_heap::push(value_type const & v)
```

AST · строки 349–362

```
351 Объявляет — allocator_type& alloc = *this;
352 Объявляет — node_pointer n = alloc.allocate( 1 );
353 Операция — new ( n ) node_type( super_t::make_node( v ) )
354 Вызывает insert_node( trees.begin(), n )
356 Если ( !top_element || super_t::operator()( top_element->value, n->value ) )
357   Записывает в top_element значение n
359 Вызывает size_holder::increment()
360 Вызывает sanity_check()
361 Возвращает handle_type( n )
```

<a id="sym-1666300"></a>

## boost::heap::binomial_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 372 · function

```
handle_type boost::heap::binomial_heap::emplace(Args &&...args)
```

AST · строки 372–385

```
374 Объявляет — allocator_type& alloc = *this;
375 Объявляет — node_pointer n = alloc.allocate( 1 );
376 Операция — new ( n ) node_type( super_t::make_node( std::forward< Args >( args )... ) )
377 Вызывает insert_node( trees.begin(), n )
379 Если ( !top_element || super_t::operator()( top_element->value, n->value ) )
380   Записывает в top_element значение n
382 Вызывает size_holder::increment()
383 Вызывает sanity_check()
384 Возвращает handle_type( n )
```

<a id="sym-1666301"></a>

## boost::heap::binomial_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 393 · function

```
void boost::heap::binomial_heap::pop(void)
```

AST · строки 393–427

```
395 Вызывает BOOST_ASSERT( !empty() )
397 Объявляет — node_pointer element = top_element;
399 Вызывает trees.erase( node_list_type::s_iterator_to( *element ) )
400 Вызывает size_holder::decrement()
402 Если ( element->child_count() )
403   Объявляет — size_type sz = ( 1 << element->child_count() ) - 1;
405   Объявляет — binomial_heap children( value_comp(), element->children, sz );
406   Если ( trees.empty() )
407     Объявляет — stability_counter_type stability_count = super_t::get_stability_count();
408     Объявляет — size_t size = constant_time_size ? size_holder::get_size() : 0;
409     Вызывает swap( children )
410     Вызывает super_t::set_stability_count( stability_count )
412     Если ( constant_time_size )
413       Вызывает size_holder::set_size( size )
414   Иначе
415     Вызывает merge_and_clear_nodes( children )
418 Если ( trees.empty() )
419   Записывает в top_element значение nullptr
420 Иначе
421   Вызывает update_top_element()
423 Вызывает element->~node_type()
424 Объявляет — allocator_type& alloc = *this;
425 Вызывает alloc.deallocate( element, 1 )
426 Вызывает sanity_check()
```

<a id="sym-1666302"></a>

## boost::heap::binomial_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 435 · function

```
void boost::heap::binomial_heap::update(handle_type handle,const_reference v)
```

AST · строки 435–441

```
437 Если ( super_t::operator()( super_t::get_value( handle.node_->value ), v ) )
438   Вызывает increase( handle, v )
439 Иначе
440   Вызывает decrease( handle, v )
```

<a id="sym-1666303"></a>

## boost::heap::binomial_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 450 · function

```
void boost::heap::binomial_heap::update(handle_type handle)
```

AST · строки 450–462

```
452 Объявляет — node_pointer this_node = handle.node_;
454 Если ( this_node->parent )
455   Если ( super_t::operator()( super_t::get_value( this_node->parent->value ), super_t::get_value( this_node->value ) ) )
457     Вызывает increase( handle )
458   Иначе
459     Вызывает decrease( handle )
460 Иначе
461   Вызывает decrease( handle )
```

<a id="sym-1666304"></a>

## boost::heap::binomial_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 471 · function

```
void boost::heap::binomial_heap::increase(handle_type handle,const_reference v)
```

AST · строки 471–475

```
473 Записывает в handle.node_->value значение super_t::make_node( v )
474 Вызывает increase( handle )
```

<a id="sym-1666305"></a>

## boost::heap::binomial_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 484 · function

```
void boost::heap::binomial_heap::increase(handle_type handle)
```

AST · строки 484–491

```
486 Объявляет — node_pointer n = handle.node_;
487 Вызывает siftup( n, *this )
489 Вызывает update_top_element()
490 Вызывает sanity_check()
```

<a id="sym-1666306"></a>

## boost::heap::binomial_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 500 · function

```
void boost::heap::binomial_heap::decrease(handle_type handle,const_reference v)
```

AST · строки 500–504

```
502 Записывает в handle.node_->value значение super_t::make_node( v )
503 Вызывает decrease( handle )
```

<a id="sym-1666307"></a>

## boost::heap::binomial_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 514 · function

```
void boost::heap::binomial_heap::decrease(handle_type handle)
```

AST · строки 514–521

```
516 Объявляет — node_pointer n = handle.node_;
518 Вызывает siftdown( n )
520 Вызывает update_top_element()
```

<a id="sym-1666308"></a>

## boost::heap::binomial_heap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 529 · function

```
void boost::heap::binomial_heap::merge(binomial_heap & rhs)
```

AST · строки 529–548

```
531 Если ( rhs.empty() )
532   Завершает вызов без значения
534 Если ( empty() )
535   Вызывает swap( rhs )
536   Завершает вызов без значения
539 Объявляет — size_type new_size = size_holder::get_size() + rhs.get_size();
540 Вызывает merge_and_clear_nodes( rhs )
542 Вызывает size_holder::set_size( new_size )
543 Вызывает rhs.set_size( 0 )
544 Записывает в rhs.top_element значение nullptr
546 Вызывает super_t::set_stability_count( ( std::max )( super_t::get_stability_count(), rhs.get_stability_count() ) )
547 Вызывает rhs.set_stability_count( 0 )
```

<a id="sym-1666309"></a>

## boost::heap::binomial_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 552 · function

```
iterator boost::heap::binomial_heap::begin(void) const
```

AST · строки 552–555

```
554 Возвращает iterator( trees.begin() )
```

<a id="sym-1666310"></a>

## boost::heap::binomial_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 558 · function

```
iterator boost::heap::binomial_heap::end(void) const
```

AST · строки 558–561

```
560 Возвращает iterator( trees.end() )
```

<a id="sym-1666311"></a>

## boost::heap::binomial_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 564 · function

```
ordered_iterator boost::heap::binomial_heap::ordered_begin(void) const
```

AST · строки 564–567

```
566 Возвращает ordered_iterator( trees.begin(), trees.end(), top_element, super_t::value_comp() )
```

<a id="sym-1666312"></a>

## boost::heap::binomial_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 570 · function

```
ordered_iterator boost::heap::binomial_heap::ordered_end(void) const
```

AST · строки 570–573

```
572 Возвращает ordered_iterator( nullptr, super_t::value_comp() )
```

<a id="sym-1666313"></a>

## boost::heap::binomial_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 580 · function

```
void boost::heap::binomial_heap::erase(handle_type handle)
```

AST · строки 580–586

```
582 Объявляет — node_pointer n = handle.node_;
583 Вызывает siftup( n, force_inf() )
584 Записывает в top_element значение n
585 Вызывает pop()
```

<a id="sym-1666314"></a>

## boost::heap::binomial_heap::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 589 · function

```
handle_type boost::heap::binomial_heap::s_handle_from_iterator(iterator const & it)
```

AST · строки 589–593

```
591 Объявляет — node_type* ptr = const_cast< node_type* >( it.get_node() );
592 Возвращает handle_type( ptr )
```

<a id="sym-1666315"></a>

## boost::heap::binomial_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 596 · function

```
value_compare const & boost::heap::binomial_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 596–599

```
598 Возвращает super_t::value_comp()
```

<a id="sym-1666316"></a>

## boost::heap::binomial_heap::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 603 · function

```
bool boost::heap::binomial_heap::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666317"></a>

## boost::heap::binomial_heap::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 610 · function

```
bool boost::heap::binomial_heap::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666318"></a>

## boost::heap::binomial_heap::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 617 · function

```
bool boost::heap::binomial_heap::operator >=(HeapType const & rhs) const
```

AST · строки 617–620

```
619 Возвращает !operator<( rhs )
```

<a id="sym-1666319"></a>

## boost::heap::binomial_heap::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 624 · function

```
bool boost::heap::binomial_heap::operator <=(HeapType const & rhs) const
```

AST · строки 624–627

```
626 Возвращает !operator>( rhs )
```

<a id="sym-1666320"></a>

## boost::heap::binomial_heap::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 631 · function

```
bool boost::heap::binomial_heap::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666321"></a>

## boost::heap::binomial_heap::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 638 · function

```
bool boost::heap::binomial_heap::operator !=(HeapType const & rhs) const
```

AST · строки 638–641

```
640 Возвращает !( *this == rhs )
```

<a id="sym-1666322"></a>

## boost::heap::binomial_heap::merge_and_clear_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 645 · function

```
void boost::heap::binomial_heap::merge_and_clear_nodes(binomial_heap & rhs)
```

AST · строки 645–751

```
647 Вызывает BOOST_HEAP_ASSERT( !empty() )
648 Вызывает BOOST_HEAP_ASSERT( !rhs.empty() )
650 Объявляет — node_list_iterator this_iterator = trees.begin();
651 Объявляет — node_pointer carry_node = nullptr;
653 Цикл с условием — while ( !rhs.trees.empty() )
654   Объявляет — node_pointer rhs_node = static_cast< node_pointer >( &rhs.trees.front() );
655   Объявляет — size_type rhs_degree = rhs_node->child_count();
657   Если ( super_t::operator()( top_element->value, rhs_node->value ) )
658     Записывает в top_element значение rhs_node
660   Операция — try_again: node_pointer this_node = static_cast< node_pointer >( &*this_iterator );
662   Объявляет — size_type this_degree = this_node->child_count();
663   Вызывает sorted_by_degree()
664   Вызывает rhs.sorted_by_degree()
666   Если ( this_degree == rhs_degree )
667     Если ( carry_node )
668       Если ( carry_node->child_count() < this_degree )
669         Вызывает trees.insert( this_iterator, *carry_node )
670         Записывает в carry_node значение nullptr
671       Иначе
672         Вызывает rhs.trees.pop_front()
673         Записывает в carry_node значение merge_trees( carry_node, rhs_node )
675       Операция — ++this_iterator
676     Иначе
677       Записывает в this_iterator значение trees.erase( this_iterator )
678       Вызывает rhs.trees.pop_front()
679       Записывает в carry_node значение merge_trees( this_node, rhs_node )
682     Если ( this_iterator == trees.end() )
683       Выходит из ближайшего цикла или switch — break;
684     Иначе
685       Переходит к следующей итерации — continue;
688   Если ( this_degree < rhs_degree )
689     Если ( carry_node )
690       Если ( carry_node->child_count() < this_degree )
691         Вызывает trees.insert( this_iterator, *carry_node )
692         Записывает в carry_node значение nullptr
693         Операция — ++this_iterator
694       Иначе
694         Если ( carry_node->child_count() == rhs_degree )
695           Вызывает rhs.trees.pop_front()
696           Записывает в carry_node значение merge_trees( carry_node, rhs_node )
697           Переходит к следующей итерации — continue;
698         Иначе
699           Записывает в this_iterator значение trees.erase( this_iterator )
700           Записывает в carry_node значение merge_trees( this_node, carry_node )
702       Переходит к метке — goto try_again;
703     Иначе
704       Операция — ++this_iterator
705       Если ( this_iterator == trees.end() )
706         Выходит из ближайшего цикла или switch — break;
707       Переходит к метке — goto try_again;
710     Если ( this_iterator == trees.end() )
711       Выходит из ближайшего цикла или switch — break;
712     Иначе
713       Переходит к следующей итерации — continue;
716   Если ( this_degree > rhs_degree )
717     Вызывает rhs.trees.pop_front()
718     Если ( carry_node )
719       Если ( carry_node->child_count() < rhs_degree )
720         Вызывает trees.insert( this_iterator, *carry_node )
721         Вызывает trees.insert( this_iterator, *rhs_node )
722         Записывает в carry_node значение nullptr
723       Иначе
724         Записывает в carry_node значение merge_trees( rhs_node, carry_node )
725     Иначе
726       Вызывает trees.insert( this_iterator, *rhs_node )
730 Если ( !rhs.trees.empty() )
731   Если ( carry_node )
732     Объявляет — node_list_iterator rhs_it = rhs.trees.begin();
733     Цикл с условием — while ( static_cast< node_pointer >( &*rhs_it )->child_count() < carry_node->child_count() )
734       Операция — ++rhs_it
735     Вызывает rhs.insert_node( rhs_it, carry_node )
736     Вызывает rhs.increment()
737     Вызывает sorted_by_degree()
738     Вызывает rhs.sorted_by_degree()
739     Если ( trees.empty() )
740       Вызывает trees.splice( trees.end(), rhs.trees, rhs.trees.begin(), rhs.trees.end() )
741       Вызывает update_top_element()
742     Иначе
743       Вызывает merge_and_clear_nodes( rhs )
744   Иначе
745     Вызывает trees.splice( trees.end(), rhs.trees, rhs.trees.begin(), rhs.trees.end() )
746   Завершает вызов без значения
749 Если ( carry_node )
750   Вызывает insert_node( this_iterator, carry_node )
```

<a id="sym-1666323"></a>

## boost::heap::binomial_heap::clone_forest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 753 · function

```
void boost::heap::binomial_heap::clone_forest(binomial_heap const & rhs)
```

AST · строки 753–760

```
755 Вызывает BOOST_HEAP_ASSERT( trees.empty() )
756 Операция — typedef typename node_type::template node_cloner< allocator_type > node_cloner;
757 Вызывает trees.clone_from( rhs.trees, node_cloner( *this, nullptr ), detail::nop_disposer() )
759 Вызывает update_top_element()
```

<a id="sym-1666324"></a>

## boost::heap::binomial_heap::force_inf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 765 · function

```
bool boost::heap::binomial_heap::force_inf::operator ()(X const &,X const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 765–768

```
767 Возвращает false
```

<a id="sym-1666325"></a>

## boost::heap::binomial_heap::siftup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 772 · function

```
void boost::heap::binomial_heap::siftup(node_pointer n,Compare const & cmp)
```

AST · строки 772–795

```
774 Цикл с условием — while ( n->parent )
775   Объявляет — node_pointer parent = n->parent;
776   Объявляет — node_pointer grand_parent = parent->parent;
777   Если ( cmp( n->value, parent->value ) )
778     Завершает вызов без значения
780   Вызывает n->remove_from_parent()
782   Вызывает n->swap_children( parent )
783   Вызывает n->update_children()
784   Вызывает parent->update_children()
786   Если ( grand_parent )
787     Вызывает parent->remove_from_parent()
788     Вызывает grand_parent->add_child( n )
789   Иначе
790     Объявляет — node_list_iterator it = trees.erase( node_list_type::s_iterator_to( *parent ) );
791     Вызывает trees.insert( it, *n )
793   Вызывает n->add_child( parent )
```

<a id="sym-1666326"></a>

## boost::heap::binomial_heap::siftdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 797 · function

```
void boost::heap::binomial_heap::siftdown(node_pointer n)
```

AST · строки 797–824

```
799 Цикл с условием — while ( n->child_count() )
800   Объявляет — node_pointer max_child = detail::find_max_child< node_list_type, node_type, internal_compare >( n->children, super_t::get_internal_cmp() );
804   Если ( super_t::operator()( max_child->value, n->value ) )
805     Завершает вызов без значения
807   Вызывает max_child->remove_from_parent()
809   Вызывает n->swap_children( max_child )
810   Вызывает n->update_children()
811   Вызывает max_child->update_children()
813   Объявляет — node_pointer parent = n->parent;
814   Если ( parent )
815     Вызывает n->remove_from_parent()
816     Вызывает max_child->add_child( n )
817     Вызывает parent->add_child( max_child )
818   Иначе
819     Объявляет — node_list_iterator position = trees.erase( node_list_type::s_iterator_to( *n ) );
820     Вызывает max_child->add_child( n )
821     Вызывает trees.insert( position, *max_child )
```

<a id="sym-1666327"></a>

## boost::heap::binomial_heap::insert_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 826 · function

```
void boost::heap::binomial_heap::insert_node(node_list_iterator it,node_pointer n)
```

AST · строки 826–848

```
828 Если ( it != trees.end() )
829   Вызывает BOOST_HEAP_ASSERT( static_cast< node_pointer >( &*it )->child_count() >= n->child_count() )
831 Цикл с условием — while ( true )
832   Вызывает BOOST_HEAP_ASSERT( !n->is_linked() )
833   Если ( it == trees.end() )
834     Выходит из ближайшего цикла или switch — break;
836   Объявляет — node_pointer this_node = static_cast< node_pointer >( &*it );
837   Объявляет — size_type this_degree = this_node->child_count();
838   Объявляет — size_type n_degree = n->child_count();
839   Если ( this_degree == n_degree )
840     Вызывает BOOST_HEAP_ASSERT( it->is_linked() )
841     Записывает в it значение trees.erase( it )
843     Записывает в n значение merge_trees( n, this_node )
844   Иначе
845     Выходит из ближайшего цикла или switch — break;
847 Вызывает trees.insert( it, *n )
```

<a id="sym-1666328"></a>

## boost::heap::binomial_heap::binomial_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 851 · function

```
boost::heap::binomial_heap::binomial_heap(value_compare const & cmp,node_list_type & child_list,size_type size)
```

AST · строки 851–868

```
851 Инициализирует — : super_t( cmp )
854 Вызывает size_holder::set_size( size )
855 Если ( size )
856   Записывает в top_element значение static_cast< node_pointer >( &*child_list.begin() )
857 Иначе
858   Записывает в top_element значение nullptr
860 Цикл — for ( node_list_iterator it = child_list.begin(); it != child_list.end(); ++it )
861   Объявляет — node_pointer n = static_cast< node_pointer >( &*it );
862   Записывает в n->parent значение nullptr
865 Вызывает trees.splice( trees.end(), child_list, child_list.begin(), child_list.end() )
867 Вызывает trees.sort( detail::cmp_by_degree< node_type >() )
```

<a id="sym-1666329"></a>

## boost::heap::binomial_heap::merge_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 870 · function

```
node_pointer boost::heap::binomial_heap::merge_trees(node_pointer node1,node_pointer node2)
```

AST · строки 870–882

```
872 Вызывает BOOST_HEAP_ASSERT( node1->child_count() == node2->child_count() )
874 Если ( super_t::operator()( node1->value, node2->value ) )
875   Вызывает std::swap( node1, node2 )
877 Если ( node2->parent )
878   Вызывает node2->remove_from_parent()
880 Вызывает node1->add_child( node2 )
881 Возвращает node1
```

<a id="sym-1666330"></a>

## boost::heap::binomial_heap::update_top_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 884 · function

```
void boost::heap::binomial_heap::update_top_element(void)
```

AST · строки 884–889

```
886 Записывает в top_element значение detail::find_max_child< node_list_type, node_type, internal_compare >( trees, super_t::get_internal_cmp() )
```

<a id="sym-1666331"></a>

## boost::heap::binomial_heap::sorted_by_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 891 · function

```
void boost::heap::binomial_heap::sorted_by_degree(void) const
```

AST · строки 891–908

```
893 Ветка препроцессора — # ifdef BOOST_HEAP_SANITYCHECKS
894   Объявляет — int degree = -1;
896   Цикл — for ( node_list_const_iterator it = trees.begin(); it != trees.end(); ++it )
897     Объявляет — const_node_pointer n = static_cast< const_node_pointer >( &*it );
898     Вызывает BOOST_HEAP_ASSERT( int( n->child_count() ) > degree )
899     Записывает в degree значение n->child_count()
901     Вызывает BOOST_HEAP_ASSERT( ( detail::is_heap< node_type, super_t >( n, *this ) ) )
903     Объявляет — size_type child_nodes = detail::count_nodes< node_type >( n );
904     Вызывает BOOST_HEAP_ASSERT( child_nodes == size_type( 1 << static_cast< const_node_pointer >( &*it )->child_count() ) )
```

<a id="sym-1666332"></a>

## boost::heap::binomial_heap::sanity_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/binomial_heap.hpp, строка 910 · function

```
void boost::heap::binomial_heap::sanity_check(void)
```

AST · строки 910–928

```
912 Ветка препроцессора — # ifdef BOOST_HEAP_SANITYCHECKS
913   Вызывает sorted_by_degree()
915   Если ( !empty() )
916     Объявляет — node_pointer found_top = detail::find_max_child< node_list_type, node_type, internal_compare >( trees, super_t::get_internal_cmp() );
919     Вызывает BOOST_HEAP_ASSERT( top_element == found_top )
922   Если ( constant_time_size )
923     Объявляет — size_t counted = detail::count_list_nodes< node_type, node_list_type >( trees );
924     Объявляет — size_t stored = size_holder::get_size();
925     Вызывает BOOST_HEAP_ASSERT( counted == stored )
```

<a id="sym-1666333"></a>

## boost::heap::detail::nop_index_updater::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 42 · function

```
void boost::heap::detail::nop_index_updater::run(T &,std::size_t)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-1666334"></a>

## boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::max_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 89 · function

```
size_type boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::max_index(const d_ary_heap * heap)
```

AST · строки 89–92

```
91 Возвращает heap->q_.size() - 1
```

<a id="sym-1666335"></a>

## boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::is_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 94 · function

```
bool boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::is_leaf(const d_ary_heap * heap,size_type index)
```

AST · строки 94–97

```
96 Возвращает !heap->not_leaf( index )
```

<a id="sym-1666336"></a>

## boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_child_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 99 · function

```
std::pair<size_type,size_type> boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_child_nodes(const d_ary_heap * heap,size_type index)
```

AST · строки 99–103

```
101 Вызывает BOOST_HEAP_ASSERT( !is_leaf( heap, index ) )
102 Возвращает std::make_pair( d_ary_heap::first_child_index( index ), heap->last_child_index( index ) )
```

<a id="sym-1666337"></a>

## boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_internal_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 105 · function

```
internal_type const & boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_internal_value(const d_ary_heap * heap,size_type index)
```

Границы Ctags · строки 105–108

```
107 Возвращает heap->q_[ index ]
```

<a id="sym-1666338"></a>

## boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 110 · function

```
value_type const & boost::heap::detail::d_ary_heap::implementation_defined::ordered_iterator_dispatcher::get_value(internal_type const & arg)
```

Возвращает результат super_t::get_value с аргументами  arg . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–113

```
112 Возвращает super_t::get_value( arg )
```

<a id="sym-1666339"></a>

## boost::heap::detail::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 149 · function

```
boost::heap::detail::d_ary_heap::d_ary_heap(value_compare const & cmp=value_compare ())
```

AST · строки 149–151

```
149 Инициализирует — : super_t( cmp )
151 Пустое тело функции.
```

<a id="sym-1666340"></a>

## boost::heap::detail::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 153 · function

```
boost::heap::detail::d_ary_heap::d_ary_heap(d_ary_heap const & rhs)
```

AST · строки 153–156

```
153 Инициализирует — : super_t( rhs ), q_( rhs.q_ )
156 Пустое тело функции.
```

<a id="sym-1666341"></a>

## boost::heap::detail::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 158 · function

```
boost::heap::detail::d_ary_heap::d_ary_heap(d_ary_heap && rhs)
```

AST · строки 158–161

```
158 Инициализирует — : super_t( std::move( rhs ) ), q_( std::move( rhs.q_ ) )
161 Пустое тело функции.
```

<a id="sym-1666342"></a>

## boost::heap::detail::d_ary_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 163 · function

```
d_ary_heap & boost::heap::detail::d_ary_heap::operator =(d_ary_heap && rhs)
```

Границы Ctags · строки 163–168

```
165 Вызывает super_t::operator=( std::move( rhs ) )
166 Записывает в q_ значение std::move( rhs.q_ )
167 Возвращает *this
```

<a id="sym-1666343"></a>

## boost::heap::detail::d_ary_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 170 · function

```
d_ary_heap & boost::heap::detail::d_ary_heap::operator =(d_ary_heap const & rhs)
```

Границы Ctags · строки 170–175

```
172 Записывает в static_cast< super_t& >( *this ) значение static_cast< super_t const& >( rhs )
173 Записывает в q_ значение rhs.q_
174 Возвращает *this
```

<a id="sym-1666344"></a>

## boost::heap::detail::d_ary_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 177 · function

```
bool boost::heap::detail::d_ary_heap::empty(void) const
```

Возвращает результат q_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает q_.empty()
```

<a id="sym-1666345"></a>

## boost::heap::detail::d_ary_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 182 · function

```
size_type boost::heap::detail::d_ary_heap::size(void) const
```

Возвращает результат q_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает q_.size()
```

<a id="sym-1666346"></a>

## boost::heap::detail::d_ary_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 187 · function

```
size_type boost::heap::detail::d_ary_heap::max_size(void) const
```

Возвращает результат q_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает q_.max_size()
```

<a id="sym-1666347"></a>

## boost::heap::detail::d_ary_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 192 · function

```
void boost::heap::detail::d_ary_heap::clear(void)
```

Передаёт управление q_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает q_.clear()
```

<a id="sym-1666348"></a>

## boost::heap::detail::d_ary_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 197 · function

```
allocator_type boost::heap::detail::d_ary_heap::get_allocator(void) const
```

Возвращает результат q_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает q_.get_allocator()
```

<a id="sym-1666349"></a>

## boost::heap::detail::d_ary_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 202 · function

```
value_type const & boost::heap::detail::d_ary_heap::top(void) const
```

Границы Ctags · строки 202–206

```
204 Вызывает BOOST_ASSERT( !empty() )
205 Возвращает super_t::get_value( q_.front() )
```

<a id="sym-1666350"></a>

## boost::heap::detail::d_ary_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 208 · function

```
void boost::heap::detail::d_ary_heap::push(value_type const & v)
```

AST · строки 208–213

```
210 Вызывает q_.push_back( super_t::make_node( v ) )
211 Вызывает reset_index( size() - 1, size() - 1 )
212 Вызывает siftup( q_.size() - 1 )
```

<a id="sym-1666351"></a>

## boost::heap::detail::d_ary_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 216 · function

```
void boost::heap::detail::d_ary_heap::emplace(Args &&...args)
```

AST · строки 216–221

```
218 Вызывает q_.emplace_back( super_t::make_node( std::forward< Args >( args )... ) )
219 Вызывает reset_index( size() - 1, size() - 1 )
220 Вызывает siftup( q_.size() - 1 )
```

<a id="sym-1666352"></a>

## boost::heap::detail::d_ary_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 223 · function

```
void boost::heap::detail::d_ary_heap::pop(void)
```

AST · строки 223–234

```
225 Вызывает BOOST_ASSERT( !empty() )
226 Вызывает std::swap( q_.front(), q_.back() )
227 Вызывает q_.pop_back()
229 Если ( q_.empty() )
230   Завершает вызов без значения
232 Вызывает reset_index( 0, 0 )
233 Вызывает siftdown( 0 )
```

<a id="sym-1666353"></a>

## boost::heap::detail::d_ary_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 236 · function

```
void boost::heap::detail::d_ary_heap::swap(d_ary_heap & rhs)
```

AST · строки 236–240

```
238 Вызывает super_t::swap( rhs )
239 Вызывает q_.swap( rhs.q_ )
```

<a id="sym-1666354"></a>

## boost::heap::detail::d_ary_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 242 · function

```
iterator boost::heap::detail::d_ary_heap::begin(void) const
```

AST · строки 242–245

```
244 Возвращает iterator( q_.begin() )
```

<a id="sym-1666355"></a>

## boost::heap::detail::d_ary_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 247 · function

```
iterator boost::heap::detail::d_ary_heap::end(void) const
```

AST · строки 247–250

```
249 Возвращает iterator( q_.end() )
```

<a id="sym-1666356"></a>

## boost::heap::detail::d_ary_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 252 · function

```
ordered_iterator boost::heap::detail::d_ary_heap::ordered_begin(void) const
```

AST · строки 252–255

```
254 Возвращает ordered_iterator( 0, this, super_t::get_internal_cmp() )
```

<a id="sym-1666357"></a>

## boost::heap::detail::d_ary_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 257 · function

```
ordered_iterator boost::heap::detail::d_ary_heap::ordered_end(void) const
```

AST · строки 257–260

```
259 Возвращает ordered_iterator( size(), this, super_t::get_internal_cmp() )
```

<a id="sym-1666358"></a>

## boost::heap::detail::d_ary_heap::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 262 · function

```
void boost::heap::detail::d_ary_heap::reserve(size_type element_count)
```

Передаёт управление q_.reserve с аргументами  element_count . Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает q_.reserve( element_count )
```

<a id="sym-1666359"></a>

## boost::heap::detail::d_ary_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 267 · function

```
value_compare const & boost::heap::detail::d_ary_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–270

```
269 Возвращает super_t::value_comp()
```

<a id="sym-1666360"></a>

## boost::heap::detail::d_ary_heap::reset_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 273 · function

```
void boost::heap::detail::d_ary_heap::reset_index(size_type index,size_type new_index)
```

AST · строки 273–277

```
275 Вызывает BOOST_HEAP_ASSERT( index < q_.size() )
276 Вызывает index_updater::run( q_[ index ], new_index )
```

<a id="sym-1666361"></a>

## boost::heap::detail::d_ary_heap::siftdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 279 · function

```
void boost::heap::detail::d_ary_heap::siftdown(size_type index)
```

AST · строки 279–291

```
281 Цикл с условием — while ( not_leaf( index ) )
282   Объявляет — size_type max_child_index = top_child_index( index );
283   Если ( !super_t::operator()( q_[ max_child_index ], q_[ index ] ) )
284     Вызывает reset_index( index, max_child_index )
285     Вызывает reset_index( max_child_index, index )
286     Вызывает std::swap( q_[ max_child_index ], q_[ index ] )
287     Записывает в index значение max_child_index
288   Иначе
289     Завершает вызов без значения
```

<a id="sym-1666362"></a>

## boost::heap::detail::d_ary_heap::siftup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 294 · function

```
void boost::heap::detail::d_ary_heap::siftup(size_type index)
```

AST · строки 294–307

```
296 Цикл с условием — while ( index != 0 )
297   Объявляет — size_type parent = parent_index( index );
299   Если ( super_t::operator()( q_[ parent ], q_[ index ] ) )
300     Вызывает reset_index( index, parent )
301     Вызывает reset_index( parent, index )
302     Вызывает std::swap( q_[ parent ], q_[ index ] )
303     Записывает в index значение parent
304   Иначе
305     Завершает вызов без значения
```

<a id="sym-1666363"></a>

## boost::heap::detail::d_ary_heap::not_leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 309 · function

```
bool boost::heap::detail::d_ary_heap::not_leaf(size_type index) const
```

AST · строки 309–313

```
311 Объявляет — const size_t first_child = first_child_index( index );
312 Возвращает first_child < q_.size()
```

<a id="sym-1666364"></a>

## boost::heap::detail::d_ary_heap::top_child_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 315 · function

```
size_type boost::heap::detail::d_ary_heap::top_child_index(size_type index) const
```

AST · строки 315–333

```
319 Объявляет — const size_t first_index = first_child_index( index );
320 Операция — typedef typename container_type::const_iterator container_iterator;
322 Объявляет — const container_iterator first_child = q_.begin() + first_index;
323 Объявляет — const container_iterator end = q_.end();
325 Объявляет — const size_type max_elements = std::distance( first_child, end );
327 Объявляет — const container_iterator last_child = ( max_elements > D ) ? first_child + D : end;
329 Объявляет — const container_iterator min_element = std::max_element( first_child, last_child, static_cast< super_t const& >( *this ) );
332 Возвращает min_element - q_.begin()
```

<a id="sym-1666365"></a>

## boost::heap::detail::d_ary_heap::parent_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 335 · function

```
size_type boost::heap::detail::d_ary_heap::parent_index(size_type index)
```

AST · строки 335–338

```
337 Возвращает ( index - 1 ) / D
```

<a id="sym-1666366"></a>

## boost::heap::detail::d_ary_heap::first_child_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 340 · function

```
size_type boost::heap::detail::d_ary_heap::first_child_index(size_type index)
```

AST · строки 340–343

```
342 Возвращает index * D + 1
```

<a id="sym-1666367"></a>

## boost::heap::detail::d_ary_heap::last_child_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 345 · function

```
size_type boost::heap::detail::d_ary_heap::last_child_index(size_type index) const
```

AST · строки 345–351

```
347 Объявляет — const size_t first_index = first_child_index( index );
348 Объявляет — const size_type last_index = ( std::min )( first_index + D - 1, size() - 1 );
350 Возвращает last_index
```

<a id="sym-1666368"></a>

## boost::heap::detail::d_ary_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 370 · function

```
void boost::heap::detail::d_ary_heap::update(size_type index)
```

AST · строки 370–382

```
372 Если ( index == 0 )
373   Вызывает siftdown( index )
374   Завершает вызов без значения
376 Объявляет — size_type parent = parent_index( index );
378 Если ( super_t::operator()( q_[ parent ], q_[ index ] ) )
379   Вызывает siftup( index )
380 Иначе
381   Вызывает siftdown( index )
```

<a id="sym-1666369"></a>

## boost::heap::detail::d_ary_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 384 · function

```
void boost::heap::detail::d_ary_heap::erase(size_type index)
```

AST · строки 384–395

```
386 Цикл с условием — while ( index != 0 )
387   Объявляет — size_type parent = parent_index( index );
389   Вызывает reset_index( index, parent )
390   Вызывает reset_index( parent, index )
391   Вызывает std::swap( q_[ parent ], q_[ index ] )
392   Записывает в index значение parent
394 Вызывает pop()
```

<a id="sym-1666370"></a>

## boost::heap::detail::d_ary_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 397 · function

```
void boost::heap::detail::d_ary_heap::increase(size_type index)
```

Передаёт управление siftup с аргументами  index . Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает siftup( index )
```

<a id="sym-1666371"></a>

## boost::heap::detail::d_ary_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 402 · function

```
void boost::heap::detail::d_ary_heap::decrease(size_type index)
```

Передаёт управление siftdown с аргументами  index . Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает siftdown( index )
```

<a id="sym-1666372"></a>

## boost::heap::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 507 · function

```
boost::heap::d_ary_heap::d_ary_heap(value_compare const & cmp=value_compare ())
```

AST · строки 507–509

```
507 Инициализирует — : super_t( cmp )
509 Пустое тело функции.
```

<a id="sym-1666373"></a>

## boost::heap::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 512 · function

```
boost::heap::d_ary_heap::d_ary_heap(d_ary_heap const & rhs)
```

AST · строки 512–514

```
512 Инициализирует — : super_t( rhs )
514 Пустое тело функции.
```

<a id="sym-1666374"></a>

## boost::heap::d_ary_heap::d_ary_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 517 · function

```
boost::heap::d_ary_heap::d_ary_heap(d_ary_heap && rhs)
```

AST · строки 517–519

```
517 Инициализирует — : super_t( std::move( rhs ) )
519 Пустое тело функции.
```

<a id="sym-1666375"></a>

## boost::heap::d_ary_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 522 · function

```
d_ary_heap & boost::heap::d_ary_heap::operator =(d_ary_heap && rhs)
```

Границы Ctags · строки 522–526

```
524 Вызывает super_t::operator=( std::move( rhs ) )
525 Возвращает *this
```

<a id="sym-1666376"></a>

## boost::heap::d_ary_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 529 · function

```
d_ary_heap & boost::heap::d_ary_heap::operator =(d_ary_heap const & rhs)
```

Границы Ctags · строки 529–533

```
531 Вызывает super_t::operator=( rhs )
532 Возвращает *this
```

<a id="sym-1666377"></a>

## boost::heap::d_ary_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 536 · function

```
bool boost::heap::d_ary_heap::empty(void) const
```

Возвращает результат super_t::empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает super_t::empty()
```

<a id="sym-1666378"></a>

## boost::heap::d_ary_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 542 · function

```
size_type boost::heap::d_ary_heap::size(void) const
```

Возвращает результат super_t::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает super_t::size()
```

<a id="sym-1666379"></a>

## boost::heap::d_ary_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 548 · function

```
size_type boost::heap::d_ary_heap::max_size(void) const
```

Возвращает результат super_t::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает super_t::max_size()
```

<a id="sym-1666380"></a>

## boost::heap::d_ary_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 554 · function

```
void boost::heap::d_ary_heap::clear(void)
```

Передаёт управление super_t::clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает super_t::clear()
```

<a id="sym-1666381"></a>

## boost::heap::d_ary_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 560 · function

```
allocator_type boost::heap::d_ary_heap::get_allocator(void) const
```

Возвращает результат super_t::get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает super_t::get_allocator()
```

<a id="sym-1666382"></a>

## boost::heap::d_ary_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 566 · function

```
value_type const & boost::heap::d_ary_heap::top(void) const
```

Возвращает результат super_t::top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 566–569

```
568 Возвращает super_t::top()
```

<a id="sym-1666383"></a>

## boost::heap::d_ary_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 572 · function

```
std::conditional<is_mutable,handle_type,void>::type boost::heap::d_ary_heap::push(value_type const & v)
```

Возвращает результат super_t::push с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает super_t::push( v )
```

<a id="sym-1666384"></a>

## boost::heap::d_ary_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 579 · function

```
std::conditional<is_mutable,handle_type,void>::type boost::heap::d_ary_heap::emplace(Args &&...args)
```

AST · строки 579–582

```
581 Возвращает super_t::emplace( std::forward< Args >( args )... )
```

<a id="sym-1666385"></a>

## boost::heap::d_ary_heap::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 586 · function

```
bool boost::heap::d_ary_heap::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666386"></a>

## boost::heap::d_ary_heap::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 593 · function

```
bool boost::heap::d_ary_heap::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666387"></a>

## boost::heap::d_ary_heap::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 600 · function

```
bool boost::heap::d_ary_heap::operator >=(HeapType const & rhs) const
```

AST · строки 600–603

```
602 Возвращает !operator<( rhs )
```

<a id="sym-1666388"></a>

## boost::heap::d_ary_heap::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 607 · function

```
bool boost::heap::d_ary_heap::operator <=(HeapType const & rhs) const
```

AST · строки 607–610

```
609 Возвращает !operator>( rhs )
```

<a id="sym-1666389"></a>

## boost::heap::d_ary_heap::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 614 · function

```
bool boost::heap::d_ary_heap::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666390"></a>

## boost::heap::d_ary_heap::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 621 · function

```
bool boost::heap::d_ary_heap::operator !=(HeapType const & rhs) const
```

AST · строки 621–624

```
623 Возвращает !( *this == rhs )
```

<a id="sym-1666391"></a>

## boost::heap::d_ary_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 633 · function

```
void boost::heap::d_ary_heap::update(handle_type handle,const_reference v)
```

AST · строки 633–637

```
635 Вызывает BOOST_STATIC_ASSERT( is_mutable )
636 Вызывает super_t::update( handle, v )
```

<a id="sym-1666392"></a>

## boost::heap::d_ary_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 648 · function

```
void boost::heap::d_ary_heap::update(handle_type handle)
```

AST · строки 648–652

```
650 Вызывает BOOST_STATIC_ASSERT( is_mutable )
651 Вызывает super_t::update( handle )
```

<a id="sym-1666393"></a>

## boost::heap::d_ary_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 663 · function

```
void boost::heap::d_ary_heap::increase(handle_type handle,const_reference v)
```

AST · строки 663–667

```
665 Вызывает BOOST_STATIC_ASSERT( is_mutable )
666 Вызывает super_t::increase( handle, v )
```

<a id="sym-1666394"></a>

## boost::heap::d_ary_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 679 · function

```
void boost::heap::d_ary_heap::increase(handle_type handle)
```

AST · строки 679–683

```
681 Вызывает BOOST_STATIC_ASSERT( is_mutable )
682 Вызывает super_t::increase( handle )
```

<a id="sym-1666395"></a>

## boost::heap::d_ary_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 694 · function

```
void boost::heap::d_ary_heap::decrease(handle_type handle,const_reference v)
```

AST · строки 694–698

```
696 Вызывает BOOST_STATIC_ASSERT( is_mutable )
697 Вызывает super_t::decrease( handle, v )
```

<a id="sym-1666396"></a>

## boost::heap::d_ary_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 710 · function

```
void boost::heap::d_ary_heap::decrease(handle_type handle)
```

AST · строки 710–714

```
712 Вызывает BOOST_STATIC_ASSERT( is_mutable )
713 Вызывает super_t::decrease( handle )
```

<a id="sym-1666397"></a>

## boost::heap::d_ary_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 723 · function

```
void boost::heap::d_ary_heap::erase(handle_type handle)
```

AST · строки 723–727

```
725 Вызывает BOOST_STATIC_ASSERT( is_mutable )
726 Вызывает super_t::erase( handle )
```

<a id="sym-1666398"></a>

## boost::heap::d_ary_heap::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 736 · function

```
handle_type boost::heap::d_ary_heap::s_handle_from_iterator(iterator const & it)
```

AST · строки 736–740

```
738 Вызывает BOOST_STATIC_ASSERT( is_mutable )
739 Возвращает super_t::s_handle_from_iterator( it )
```

<a id="sym-1666399"></a>

## boost::heap::d_ary_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 743 · function

```
void boost::heap::d_ary_heap::pop(void)
```

Передаёт управление super_t::pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает super_t::pop()
```

<a id="sym-1666400"></a>

## boost::heap::d_ary_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 749 · function

```
void boost::heap::d_ary_heap::swap(d_ary_heap & rhs)
```

Передаёт управление super_t::swap с аргументами  rhs . Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает super_t::swap( rhs )
```

<a id="sym-1666401"></a>

## boost::heap::d_ary_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 755 · function

```
const_iterator boost::heap::d_ary_heap::begin(void) const
```

Возвращает результат super_t::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает super_t::begin()
```

<a id="sym-1666402"></a>

## boost::heap::d_ary_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 761 · function

```
iterator boost::heap::d_ary_heap::begin(void)
```

Возвращает результат super_t::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает super_t::begin()
```

<a id="sym-1666403"></a>

## boost::heap::d_ary_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 767 · function

```
iterator boost::heap::d_ary_heap::end(void)
```

Возвращает результат super_t::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает super_t::end()
```

<a id="sym-1666404"></a>

## boost::heap::d_ary_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 773 · function

```
const_iterator boost::heap::d_ary_heap::end(void) const
```

Возвращает результат super_t::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает super_t::end()
```

<a id="sym-1666405"></a>

## boost::heap::d_ary_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 779 · function

```
ordered_iterator boost::heap::d_ary_heap::ordered_begin(void) const
```

Возвращает результат super_t::ordered_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает super_t::ordered_begin()
```

<a id="sym-1666406"></a>

## boost::heap::d_ary_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 785 · function

```
ordered_iterator boost::heap::d_ary_heap::ordered_end(void) const
```

Возвращает результат super_t::ordered_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает super_t::ordered_end()
```

<a id="sym-1666407"></a>

## boost::heap::d_ary_heap::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 791 · function

```
void boost::heap::d_ary_heap::reserve(size_type element_count)
```

Передаёт управление super_t::reserve с аргументами  element_count . Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает super_t::reserve( element_count )
```

<a id="sym-1666408"></a>

## boost::heap::d_ary_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/d_ary_heap.hpp, строка 797 · function

```
value_compare const & boost::heap::d_ary_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 797–800

```
799 Возвращает super_t::value_comp()
```

<a id="sym-1666409"></a>

## boost::heap::detail::value_equality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 27 · function

```
bool boost::heap::detail::value_equality(Heap1 const & lhs,Heap2 const & rhs,typename Heap1::value_type lval,typename Heap2::value_type rval)
```

AST · строки 27–37

```
29 Операция — (void)rhs
30 Объявляет — typename Heap1::value_compare const& cmp = lhs.value_comp();
31 Объявляет — bool ret = !( cmp( lval, rval ) ) && !( cmp( rval, lval ) );
34 Вызывает BOOST_ASSERT( ( ret == ( !( rhs.value_comp()( lval, rval ) ) && !( rhs.value_comp()( rval, lval ) ) ) ) )
36 Возвращает ret
```

<a id="sym-1666410"></a>

## boost::heap::detail::value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 40 · function

```
bool boost::heap::detail::value_compare(Heap1 const & lhs,Heap2 const & rhs,typename Heap1::value_type lval,typename Heap2::value_type rval)
```

AST · строки 40–49

```
42 Операция — (void)rhs
43 Объявляет — typename Heap1::value_compare const& cmp = lhs.value_comp();
44 Объявляет — bool ret = cmp( lval, rval );
47 Вызывает BOOST_ASSERT( ( ret == rhs.value_comp()( lval, rval ) ) )
48 Возвращает ret
```

<a id="sym-1666411"></a>

## boost::heap::detail::heap_equivalence_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 54 · function

```
bool boost::heap::detail::heap_equivalence_copy::operator ()(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 54–88

```
56 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap1 >))
57 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap2 >))
60 Вызывает BOOST_STATIC_ASSERT( ( std::is_same< typename Heap1::value_compare, typename Heap2::value_compare >::value ) )
62 Если ( Heap1::constant_time_size && Heap2::constant_time_size )
63   Если ( lhs.size() != rhs.size() )
64     Возвращает false
66 Если ( lhs.empty() && rhs.empty() )
67   Возвращает true
69 Объявляет — Heap1 lhs_copy( lhs );
70 Объявляет — Heap2 rhs_copy( rhs );
72 Цикл с условием — while ( true )
73   Если ( !value_equality( lhs_copy, rhs_copy, lhs_copy.top(), rhs_copy.top() ) )
74     Возвращает false
76   Вызывает lhs_copy.pop()
77   Вызывает rhs_copy.pop()
79   Если ( lhs_copy.empty() && rhs_copy.empty() )
80     Возвращает true
82   Если ( lhs_copy.empty() )
83     Возвращает false
85   Если ( rhs_copy.empty() )
86     Возвращает false
```

<a id="sym-1666412"></a>

## boost::heap::detail::heap_equivalence_iteration::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 95 · function

```
bool boost::heap::detail::heap_equivalence_iteration::operator ()(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 95–127

```
97 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap1 >))
98 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap2 >))
101 Вызывает BOOST_STATIC_ASSERT( ( std::is_same< typename Heap1::value_compare, typename Heap2::value_compare >::value ) )
103 Если ( Heap1::constant_time_size && Heap2::constant_time_size )
104   Если ( lhs.size() != rhs.size() )
105     Возвращает false
107 Если ( lhs.empty() && rhs.empty() )
108   Возвращает true
110 Объявляет — typename Heap1::ordered_iterator it1 = lhs.ordered_begin();
111 Объявляет — typename Heap1::ordered_iterator it1_end = lhs.ordered_end();
112 Объявляет — typename Heap1::ordered_iterator it2 = rhs.ordered_begin();
113 Объявляет — typename Heap1::ordered_iterator it2_end = rhs.ordered_end();
114 Цикл с условием — while ( true )
115   Если ( !value_equality( lhs, rhs, *it1, *it2 ) )
116     Возвращает false
118   Операция — ++it1
119   Операция — ++it2
121   Если ( it1 == it1_end && it2 == it2_end )
122     Возвращает true
124   Если ( it1 == it1_end || it2 == it2_end )
125     Возвращает false
```

<a id="sym-1666413"></a>

## boost::heap::detail::heap_equality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 132 · function

```
bool boost::heap::detail::heap_equality(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 132–141

```
134 Объявляет — const bool use_ordered_iterators = Heap1::has_ordered_iterators && Heap2::has_ordered_iterators;
136 Операция — typedef typename std::conditional< use_ordered_iterators, heap_equivalence_iteration, heap_equivalence_copy >::type equivalence_check;
139 Объявляет — equivalence_check eq_check;
140 Возвращает eq_check( lhs, rhs )
```

<a id="sym-1666414"></a>

## boost::heap::detail::heap_compare_iteration::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 147 · function

```
bool boost::heap::detail::heap_compare_iteration::operator ()(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 147–177

```
149 Объявляет — typename Heap1::size_type left_size = lhs.size();
150 Объявляет — typename Heap2::size_type right_size = rhs.size();
151 Если ( left_size < right_size )
152   Возвращает true
154 Если ( left_size > right_size )
155   Возвращает false
157 Объявляет — typename Heap1::ordered_iterator it1 = lhs.ordered_begin();
158 Объявляет — typename Heap1::ordered_iterator it1_end = lhs.ordered_end();
159 Объявляет — typename Heap1::ordered_iterator it2 = rhs.ordered_begin();
160 Объявляет — typename Heap1::ordered_iterator it2_end = rhs.ordered_end();
161 Цикл с условием — while ( true )
162   Если ( value_compare( lhs, rhs, *it1, *it2 ) )
163     Возвращает true
165   Если ( value_compare( lhs, rhs, *it2, *it1 ) )
166     Возвращает false
168   Операция — ++it1
169   Операция — ++it2
171   Если ( it1 == it1_end && it2 == it2_end )
172     Возвращает true
174   Если ( it1 == it1_end || it2 == it2_end )
175     Возвращает false
```

<a id="sym-1666415"></a>

## boost::heap::detail::heap_compare_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 183 · function

```
bool boost::heap::detail::heap_compare_copy::operator ()(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 183–209

```
185 Объявляет — typename Heap1::size_type left_size = lhs.size();
186 Объявляет — typename Heap2::size_type right_size = rhs.size();
187 Если ( left_size < right_size )
188   Возвращает true
190 Если ( left_size > right_size )
191   Возвращает false
193 Объявляет — Heap1 lhs_copy( lhs );
194 Объявляет — Heap2 rhs_copy( rhs );
196 Цикл с условием — while ( true )
197   Если ( value_compare( lhs_copy, rhs_copy, lhs_copy.top(), rhs_copy.top() ) )
198     Возвращает true
200   Если ( value_compare( lhs_copy, rhs_copy, rhs_copy.top(), lhs_copy.top() ) )
201     Возвращает false
203   Вызывает lhs_copy.pop()
204   Вызывает rhs_copy.pop()
206   Если ( lhs_copy.empty() && rhs_copy.empty() )
207     Возвращает false
```

<a id="sym-1666416"></a>

## boost::heap::detail::heap_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_comparison.hpp, строка 213 · function

```
bool boost::heap::detail::heap_compare(Heap1 const & lhs,Heap2 const & rhs)
```

AST · строки 213–222

```
215 Объявляет — const bool use_ordered_iterators = Heap1::has_ordered_iterators && Heap2::has_ordered_iterators;
217 Операция — typedef typename std::conditional< use_ordered_iterators, heap_compare_iteration, heap_compare_copy >::type compare_check;
220 Объявляет — compare_check check_object;
221 Возвращает check_object( lhs, rhs )
```

<a id="sym-1666417"></a>

## boost::heap::detail::nop_disposer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 40 · function

```
void boost::heap::detail::nop_disposer::operator ()(T *)
```

Передаёт управление BOOST_HEAP_ASSERT с аргументами  false . Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает BOOST_HEAP_ASSERT( false )
```

<a id="sym-1666418"></a>

## boost::heap::detail::is_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 47 · function

```
bool boost::heap::detail::is_heap(const Node * n,typename HeapBase::value_compare const & cmp)
```

AST · строки 47–58

```
49 Цикл — for ( typename Node::const_child_iterator it = n->children.begin(); it != n->children.end(); ++it )
50   Объявляет — Node const& this_node = static_cast< Node const& >( *it );
51   Объявляет — const Node* child = static_cast< const Node* >( &this_node );
53   Если ( cmp( HeapBase::get_value( n->value ), HeapBase::get_value( child->value ) ) || !is_heap< Node, HeapBase >( child, cmp ) )
55     Возвращает false
57 Возвращает true
```

<a id="sym-1666419"></a>

## boost::heap::detail::count_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 61 · prototype

```
std::size_t boost::heap::detail::count_nodes(const Node * n)
```

[Разбор связанной реализации](symbols-1667.md#sym-1666421)

<a id="sym-1666420"></a>

## boost::heap::detail::count_list_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 64 · function

```
std::size_t boost::heap::detail::count_list_nodes(List const & node_list)
```

AST · строки 64–73

```
66 Объявляет — std::size_t ret = 0;
68 Цикл — for ( typename List::const_iterator it = node_list.begin(); it != node_list.end(); ++it )
69   Объявляет — const Node* child = static_cast< const Node* >( &*it );
70   Обновляет ret операцией += с count_nodes< Node >( child )
72 Возвращает ret
```

<a id="sym-1666421"></a>

## boost::heap::detail::count_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 76 · function

```
std::size_t boost::heap::detail::count_nodes(const Node * n)
```

AST · строки 76–79

```
78 Возвращает 1 + count_list_nodes< Node, typename Node::child_list >( n->children )
```

<a id="sym-1666422"></a>

## boost::heap::detail::destroy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 82 · function

```
void boost::heap::detail::destroy_node(Node & node)
```

AST · строки 82–85

```
84 Вызывает node.~Node()
```

<a id="sym-1666423"></a>

## boost::heap::detail::node_cloner::node_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 101 · function

```
boost::heap::detail::node_cloner::node_cloner(Alloc & allocator)
```

AST · строки 101–103

```
101 Инициализирует — : allocator( allocator )
103 Пустое тело функции.
```

<a id="sym-1666424"></a>

## boost::heap::detail::node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 105 · function

```
Node * boost::heap::detail::node_cloner::operator ()(NodeBase const & node)
```

AST · строки 105–110

```
107 Объявляет — Node* ret = allocator.allocate( 1 );
108 Операция — new ( ret ) Node( static_cast< Node const& >( node ), allocator )
109 Возвращает ret
```

<a id="sym-1666425"></a>

## boost::heap::detail::node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 112 · function

```
Node * boost::heap::detail::node_cloner::operator ()(NodeBase const & node,Node * parent)
```

AST · строки 112–117

```
114 Объявляет — Node* ret = allocator.allocate( 1 );
115 Операция — new ( ret ) Node( static_cast< Node const& >( node ), allocator, parent )
116 Возвращает ret
```

<a id="sym-1666426"></a>

## boost::heap::detail::node_disposer::node_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 134 · function

```
boost::heap::detail::node_disposer::node_disposer(Alloc & alloc)
```

AST · строки 134–136

```
134 Инициализирует — : alloc_( alloc )
136 Пустое тело функции.
```

<a id="sym-1666427"></a>

## boost::heap::detail::node_disposer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 138 · function

```
void boost::heap::detail::node_disposer::operator ()(NodeBase * base)
```

AST · строки 138–144

```
140 Объявляет — node_pointer n = static_cast< node_pointer >( base );
141 Вызывает n->clear_subtree( alloc_ )
142 Вызывает boost::heap::detail::destroy_node( *n )
143 Вызывает alloc_.deallocate( n, 1 )
```

<a id="sym-1666428"></a>

## boost::heap::detail::heap_node::heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 164 · function

```
boost::heap::detail::heap_node::heap_node(ValueType const & v)
```

AST · строки 164–166

```
164 Инициализирует — : value( v )
166 Пустое тело функции.
```

<a id="sym-1666429"></a>

## boost::heap::detail::heap_node::heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 169 · function

```
boost::heap::detail::heap_node::heap_node(Args &&...args)
```

AST · строки 169–171

```
169 Инициализирует — : value( std::forward< Args >( args )... )
171 Пустое тело функции.
```

<a id="sym-1666430"></a>

## boost::heap::detail::heap_node::heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 174 · function

```
boost::heap::detail::heap_node::heap_node(heap_node const & rhs)
```

AST · строки 174–178

```
174 Инициализирует — : value( rhs.value )
176 Пустое тело функции.
```

<a id="sym-1666431"></a>

## boost::heap::detail::heap_node::heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 182 · function

```
boost::heap::detail::heap_node::heap_node(heap_node const & rhs,Alloc & allocator)
```

AST · строки 182–186

```
182 Инициализирует — : value( rhs.value )
185 Вызывает children.clone_from( rhs.children, node_cloner< heap_node, node_base, Alloc >( allocator ), nop_disposer() )
```

<a id="sym-1666432"></a>

## boost::heap::detail::heap_node::child_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 188 · function

```
size_type boost::heap::detail::heap_node::child_count(void) const
```

AST · строки 188–192

```
190 Вызывает BOOST_STATIC_ASSERT( constant_time_child_size )
191 Возвращает children.size()
```

<a id="sym-1666433"></a>

## boost::heap::detail::heap_node::add_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 194 · function

```
void boost::heap::detail::heap_node::add_child(heap_node * n)
```

Передаёт управление children.push_back с аргументами  *n . Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает children.push_back( *n )
```

<a id="sym-1666434"></a>

## boost::heap::detail::heap_node::clear_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 200 · function

```
void boost::heap::detail::heap_node::clear_subtree(Alloc & alloc)
```

AST · строки 200–203

```
202 Вызывает children.clear_and_dispose( node_disposer< heap_node, node_base, Alloc >( alloc ) )
```

<a id="sym-1666435"></a>

## boost::heap::detail::heap_node::swap_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 205 · function

```
void boost::heap::detail::heap_node::swap_children(heap_node * rhs)
```

Передаёт управление children.swap с аргументами  rhs->children . Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает children.swap( rhs->children )
```

<a id="sym-1666436"></a>

## boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 219 · function

```
boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node(value_type const & v)
```

AST · строки 219–222

```
219 Инициализирует — : super_t( v ), parent( nullptr )
222 Пустое тело функции.
```

<a id="sym-1666437"></a>

## boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 225 · function

```
boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node(Args &&...args)
```

AST · строки 225–228

```
225 Инициализирует — : super_t( std::forward< Args >( args )... ), parent( nullptr )
228 Пустое тело функции.
```

<a id="sym-1666438"></a>

## boost::heap::detail::parent_pointing_heap_node::node_cloner::node_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 233 · function

```
boost::heap::detail::parent_pointing_heap_node::node_cloner::node_cloner(Alloc & allocator,parent_pointing_heap_node * parent)
```

AST · строки 233–236

```
233 Инициализирует — : allocator( allocator ), parent_( parent )
236 Пустое тело функции.
```

<a id="sym-1666439"></a>

## boost::heap::detail::parent_pointing_heap_node::node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 238 · function

```
parent_pointing_heap_node * boost::heap::detail::parent_pointing_heap_node::node_cloner::operator ()(typename super_t::node_base const & node)
```

AST · строки 238–244

```
240 Объявляет — parent_pointing_heap_node* ret = allocator.allocate( 1 );
241 Операция — new ( ret ) parent_pointing_heap_node( static_cast< parent_pointing_heap_node const& >( node ), allocator, parent_ )
243 Возвращает ret
```

<a id="sym-1666440"></a>

## boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 252 · function

```
boost::heap::detail::parent_pointing_heap_node::parent_pointing_heap_node(parent_pointing_heap_node const & rhs,Alloc & allocator,parent_pointing_heap_node * parent)
```

AST · строки 252–259

```
254 Инициализирует — : super_t( static_cast< super_t const& >( rhs ) ), parent( parent )
258 Вызывает super_t::children.clone_from( rhs.children, node_cloner< Alloc >( allocator, this ), nop_disposer() )
```

<a id="sym-1666441"></a>

## boost::heap::detail::parent_pointing_heap_node::update_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 261 · function

```
void boost::heap::detail::parent_pointing_heap_node::update_children(void)
```

AST · строки 261–268

```
263 Операция — typedef heap_node_list::iterator node_list_iterator;
264 Цикл — for ( node_list_iterator it = super_t::children.begin(); it != super_t::children.end(); ++it )
265   Объявляет — parent_pointing_heap_node* child = static_cast< parent_pointing_heap_node* >( &*it );
266   Записывает в child->parent значение this
```

<a id="sym-1666442"></a>

## boost::heap::detail::parent_pointing_heap_node::remove_from_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 270 · function

```
void boost::heap::detail::parent_pointing_heap_node::remove_from_parent(void)
```

AST · строки 270–275

```
272 Вызывает BOOST_HEAP_ASSERT( parent )
273 Вызывает parent->children.erase( heap_node_list::s_iterator_to( *this ) )
274 Записывает в parent значение nullptr
```

<a id="sym-1666443"></a>

## boost::heap::detail::parent_pointing_heap_node::add_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 277 · function

```
void boost::heap::detail::parent_pointing_heap_node::add_child(parent_pointing_heap_node * n)
```

AST · строки 277–282

```
279 Вызывает BOOST_HEAP_ASSERT( n->parent == nullptr )
280 Записывает в n->parent значение this
281 Вызывает super_t::add_child( n )
```

<a id="sym-1666444"></a>

## boost::heap::detail::parent_pointing_heap_node::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 284 · function

```
parent_pointing_heap_node * boost::heap::detail::parent_pointing_heap_node::get_parent(void)
```

AST · строки 284–287

```
286 Возвращает parent
```

<a id="sym-1666445"></a>

## boost::heap::detail::parent_pointing_heap_node::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 289 · function

```
const parent_pointing_heap_node * boost::heap::detail::parent_pointing_heap_node::get_parent(void) const
```

AST · строки 289–292

```
291 Возвращает parent
```

<a id="sym-1666446"></a>

## boost::heap::detail::marked_heap_node::marked_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 303 · function

```
boost::heap::detail::marked_heap_node::marked_heap_node(value_type const & v)
```

AST · строки 303–306

```
303 Инициализирует — : super_t( v ), mark( false )
306 Пустое тело функции.
```

<a id="sym-1666447"></a>

## boost::heap::detail::marked_heap_node::marked_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 309 · function

```
boost::heap::detail::marked_heap_node::marked_heap_node(Args &&...args)
```

AST · строки 309–312

```
309 Инициализирует — : super_t( std::forward< Args >( args )... ), mark( false )
312 Пустое тело функции.
```

<a id="sym-1666448"></a>

## boost::heap::detail::marked_heap_node::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 314 · function

```
marked_heap_node * boost::heap::detail::marked_heap_node::get_parent(void)
```

AST · строки 314–317

```
316 Возвращает static_cast< marked_heap_node* >( super_t::parent )
```

<a id="sym-1666449"></a>

## boost::heap::detail::marked_heap_node::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 319 · function

```
const marked_heap_node * boost::heap::detail::marked_heap_node::get_parent(void) const
```

AST · строки 319–322

```
321 Возвращает static_cast< marked_heap_node* >( super_t::parent )
```

<a id="sym-1666450"></a>

## boost::heap::detail::cmp_by_degree::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 332 · function

```
bool boost::heap::detail::cmp_by_degree::operator ()(NodeBase const & left,NodeBase const & right)
```

AST · строки 332–335

```
334 Возвращает static_cast< const Node* >( &left )->child_count() < static_cast< const Node* >( &right )->child_count()
```

<a id="sym-1666451"></a>

## boost::heap::detail::find_max_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/heap_node.hpp, строка 339 · function

```
Node * boost::heap::detail::find_max_child(List const & list,Cmp const & cmp)
```

AST · строки 339–352

```
341 Вызывает BOOST_HEAP_ASSERT( !list.empty() )
343 Объявляет — const Node* ret = static_cast< const Node* >( &list.front() );
344 Цикл — for ( typename List::const_iterator it = list.begin(); it != list.end(); ++it )
345   Объявляет — const Node* current = static_cast< const Node* >( &*it );
347   Если ( cmp( ret->value, current->value ) )
348     Записывает в ret значение current
351 Возвращает const_cast< Node* >( ret )
```

<a id="sym-1666452"></a>

## boost::heap::detail::log2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ilog2.hpp, строка 19 · function

```
IntType boost::heap::detail::log2::operator ()(IntType value)
```

AST · строки 19–25

```
21 Объявляет — IntType l = 0;
22 Цикл с условием — while ( ( value >> l ) > 1 )
23   Операция — ++l
24 Возвращает l
```

<a id="sym-1666453"></a>

## boost::heap::detail::log2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ilog2.hpp, строка 32 · function

```
unsigned int boost::heap::detail::log2::operator ()(unsigned int value)
```

AST · строки 32–35

```
34 Возвращает sizeof( unsigned int ) * 8 - __builtin_clz( value - 1 )
```

<a id="sym-1666454"></a>

## boost::heap::detail::log2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ilog2.hpp, строка 41 · function

```
unsigned long boost::heap::detail::log2::operator ()(unsigned long value)
```

AST · строки 41–44

```
43 Возвращает sizeof( unsigned long ) * 8 - __builtin_clzl( value - 1 )
```

<a id="sym-1666455"></a>

## boost::heap::log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ilog2.hpp, строка 53 · function

```
IntType boost::heap::log2(IntType value)
```

AST · строки 53–57

```
55 Объявляет — detail::log2< IntType > fn;
56 Возвращает fn( value )
```

<a id="sym-1666456"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::get_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 58 · function

```
stability_counter_type boost::heap::detail::priority_queue_mutable_wrapper::get_stability_count(void) const
```

Возвращает результат q_.get_stability_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает q_.get_stability_count()
```

<a id="sym-1666457"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::set_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 63 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::set_stability_count(stability_counter_type new_count)
```

Передаёт управление q_.set_stability_count с аргументами  new_count . Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает q_.set_stability_count( new_count )
```

<a id="sym-1666458"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::index_updater::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 71 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::index_updater::run(It & it,size_type new_index)
```

AST · строки 71–74

```
73 Записывает в q_type::get_value( it )->second значение new_index
```

<a id="sym-1666459"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 80 · function

```
value_type & boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator *() const
```

Границы Ctags · строки 80–83

```
82 Возвращает iterator->first
```

<a id="sym-1666460"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 85 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type(void)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-1666461"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 88 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type(handle_type const & rhs)
```

AST · строки 88–90

```
88 Инициализирует — : iterator( rhs.iterator )
90 Пустое тело функции.
```

<a id="sym-1666462"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 92 · function

```
handle_type & boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator =(handle_type const & rhs)
```

Границы Ctags · строки 92–96

```
94 Записывает в iterator значение rhs.iterator
95 Возвращает *this
```

<a id="sym-1666463"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 98 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator ==(handle_type const & rhs) const
```

Результат определяет оператор == для левого операнда iterator и правого операнда rhs.iterator.

AST · строки 98–101

```
100 Возвращает iterator == rhs.iterator
```

<a id="sym-1666464"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 103 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::handle_type::operator !=(handle_type const & rhs) const
```

Результат определяет оператор != для левого операнда iterator и правого операнда rhs.iterator.

AST · строки 103–106

```
105 Возвращает iterator != rhs.iterator
```

<a id="sym-1666465"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 109 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::handle_type::handle_type(list_iterator const & it)
```

AST · строки 109–111

```
109 Инициализирует — : iterator( it )
111 Пустое тело функции.
```

<a id="sym-1666466"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::indirect_cmp::indirect_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 121 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::indirect_cmp::indirect_cmp(value_compare const & cmp=value_compare ())
```

AST · строки 121–123

```
121 Инициализирует — : value_compare( cmp )
123 Пустое тело функции.
```

<a id="sym-1666467"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::indirect_cmp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 125 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::indirect_cmp::operator ()(const_list_iterator const & lhs,const_list_iterator const & rhs) const
```

AST · строки 125–128

```
127 Возвращает value_compare::operator()( lhs->first, rhs->first )
```

<a id="sym-1666468"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 140 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper(value_compare const & cmp=value_compare ())
```

AST · строки 140–142

```
140 Инициализирует — : q_( cmp )
142 Пустое тело функции.
```

<a id="sym-1666469"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 144 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper(priority_queue_mutable_wrapper const & rhs)
```

AST · строки 144–150

```
144 Инициализирует — : q_( rhs.q_ ), objects( rhs.objects )
148 Цикл — for ( typename object_list::iterator it = objects.begin(); it != objects.end(); ++it )
149   Вызывает q_.push( it )
```

<a id="sym-1666470"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 152 · function

```
priority_queue_mutable_wrapper & boost::heap::detail::priority_queue_mutable_wrapper::operator =(priority_queue_mutable_wrapper const & rhs)
```

Границы Ctags · строки 152–160

```
154 Записывает в q_ значение rhs.q_
155 Записывает в objects значение rhs.objects
156 Вызывает q_.clear()
157 Цикл — for ( typename object_list::iterator it = objects.begin(); it != objects.end(); ++it )
158   Вызывает q_.push( it )
159 Возвращает *this
```

<a id="sym-1666471"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 162 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::priority_queue_mutable_wrapper(priority_queue_mutable_wrapper && rhs)
```

AST · строки 162–167

```
162 Инициализирует — : q_( std::move( rhs.q_ ) )
166 Вызывает std::swap( objects, rhs.objects )
```

<a id="sym-1666472"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 169 · function

```
priority_queue_mutable_wrapper & boost::heap::detail::priority_queue_mutable_wrapper::operator =(priority_queue_mutable_wrapper && rhs)
```

Границы Ctags · строки 169–175

```
171 Записывает в q_ значение std::move( rhs.q_ )
172 Вызывает objects.clear()
173 Вызывает std::swap( objects, rhs.objects )
174 Возвращает *this
```

<a id="sym-1666473"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 194 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::iterator_base(void)
```

AST · строки 194–196

```
194 Инициализирует — : super_t( 0 )
196 Пустое тело функции.
```

<a id="sym-1666474"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 199 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::iterator_base(T const & it)
```

AST · строки 199–201

```
199 Инициализирует — : super_t( it )
201 Пустое тело функции.
```

<a id="sym-1666475"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 203 · function

```
value_type const & boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::dereference() const
```

Границы Ctags · строки 203–206

```
205 Возвращает super_t::base()->first
```

<a id="sym-1666476"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::get_list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 208 · function

```
iterator_type boost::heap::detail::priority_queue_mutable_wrapper::iterator_base::get_list_iterator() const
```

Возвращает результат super_t::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает super_t::base_reference()
```

<a id="sym-1666477"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 232 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator(void)
```

AST · строки 232–236

```
232 Инициализирует — : adaptor_type( 0 ), unvisited_nodes( indirect_cmp() ), q_( nullptr )
236 Пустое тело функции.
```

<a id="sym-1666478"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 238 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator(const priority_queue_mutable_wrapper * q,indirect_cmp const & cmp)
```

AST · строки 238–242

```
238 Инициализирует — : adaptor_type( 0 ), unvisited_nodes( cmp ), q_( q )
242 Пустое тело функции.
```

<a id="sym-1666479"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 244 · function

```
boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::ordered_iterator(const_list_iterator it,const priority_queue_mutable_wrapper * q,indirect_cmp const & cmp)
```

AST · строки 244–251

```
244 Инициализирует — : adaptor_type( it ), unvisited_nodes( cmp ), q_( q )
249 Если ( it != q->objects.end() )
250   Вызывает discover_nodes( it )
```

<a id="sym-1666480"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 253 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::operator !=(ordered_iterator const & rhs) const
```

AST · строки 253–256

```
255 Возвращает adaptor_type::base() != rhs.base()
```

<a id="sym-1666481"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 258 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::operator ==(ordered_iterator const & rhs) const
```

AST · строки 258–261

```
260 Возвращает !operator!=( rhs )
```

<a id="sym-1666482"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 264 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::increment(void)
```

AST · строки 264–274

```
266 Если ( unvisited_nodes.empty() )
267   Записывает в adaptor_type::base_reference() значение q_->objects.end()
268 Иначе
269   Объявляет — iterator next = unvisited_nodes.top();
270   Вызывает unvisited_nodes.pop()
271   Вызывает discover_nodes( next )
272   Записывает в adaptor_type::base_reference() значение next
```

<a id="sym-1666483"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 276 · function

```
value_type const & boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::dereference() const
```

Границы Ctags · строки 276–279

```
278 Возвращает adaptor_type::base()->first
```

<a id="sym-1666484"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::discover_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 281 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::ordered_iterator::discover_nodes(iterator current)
```

AST · строки 281–299

```
283 Объявляет — size_type current_index = current->second;
284 Объявляет — const q_type* q = &( q_->q_ );
286 Если ( ordered_iterator_dispatcher::is_leaf( q, current_index ) )
287   Завершает вызов без значения
289 Объявляет — std::pair< size_type, size_type > child_range = ordered_iterator_dispatcher::get_child_nodes( q, current_index );
292 Цикл — for ( size_type i = child_range.first; i <= child_range.second; ++i )
293   Объявляет — typename q_type::internal_type const& internal_value_at_index = ordered_iterator_dispatcher::get_internal_value( q, i );
295   Объявляет — typename q_type::value_type const& value_at_index = q_->q_.get_value( internal_value_at_index );
297   Вызывает unvisited_nodes.push( value_at_index )
```

<a id="sym-1666485"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 308 · function

```
bool boost::heap::detail::priority_queue_mutable_wrapper::empty(void) const
```

Возвращает результат q_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает q_.empty()
```

<a id="sym-1666486"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 313 · function

```
size_type boost::heap::detail::priority_queue_mutable_wrapper::size(void) const
```

Возвращает результат q_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает q_.size()
```

<a id="sym-1666487"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 318 · function

```
size_type boost::heap::detail::priority_queue_mutable_wrapper::max_size(void) const
```

Возвращает результат objects.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает objects.max_size()
```

<a id="sym-1666488"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 323 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::clear(void)
```

AST · строки 323–327

```
325 Вызывает q_.clear()
326 Вызывает objects.clear()
```

<a id="sym-1666489"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 329 · function

```
allocator_type boost::heap::detail::priority_queue_mutable_wrapper::get_allocator(void) const
```

Возвращает результат q_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает q_.get_allocator()
```

<a id="sym-1666490"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 334 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::swap(priority_queue_mutable_wrapper & rhs)
```

AST · строки 334–338

```
336 Вызывает objects.swap( rhs.objects )
337 Вызывает q_.swap( rhs.q_ )
```

<a id="sym-1666491"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 340 · function

```
const_reference boost::heap::detail::priority_queue_mutable_wrapper::top(void) const
```

AST · строки 340–344

```
342 Вызывает BOOST_ASSERT( !empty() )
343 Возвращает q_.top()->first
```

<a id="sym-1666492"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 346 · function

```
handle_type boost::heap::detail::priority_queue_mutable_wrapper::push(value_type const & v)
```

AST · строки 346–352

```
348 Вызывает objects.push_front( std::make_pair( v, 0 ) )
349 Объявляет — list_iterator ret = objects.begin();
350 Вызывает q_.push( ret )
351 Возвращает handle_type( ret )
```

<a id="sym-1666493"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 355 · function

```
handle_type boost::heap::detail::priority_queue_mutable_wrapper::emplace(Args &&...args)
```

AST · строки 355–361

```
357 Вызывает objects.push_front( std::make_pair( std::forward< Args >( args )..., 0 ) )
358 Объявляет — list_iterator ret = objects.begin();
359 Вызывает q_.push( ret )
360 Возвращает handle_type( ret )
```

<a id="sym-1666494"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 363 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::pop(void)
```

AST · строки 363–369

```
365 Вызывает BOOST_ASSERT( !empty() )
366 Объявляет — list_iterator q_top = q_.top();
367 Вызывает q_.pop()
368 Вызывает objects.erase( q_top )
```

<a id="sym-1666495"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 377 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::update(handle_type handle,const_reference v)
```

AST · строки 377–386

```
379 Объявляет — list_iterator it = handle.iterator;
380 Объявляет — value_type const& current_value = it->first;
381 Объявляет — value_compare const& cmp = q_.value_comp();
382 Если ( cmp( v, current_value ) )
383   Вызывает decrease( handle, v )
384 Иначе
385   Вызывает increase( handle, v )
```

<a id="sym-1666496"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 395 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::update(handle_type handle)
```

AST · строки 395–400

```
397 Объявляет — list_iterator it = handle.iterator;
398 Объявляет — size_type index = it->second;
399 Вызывает q_.update( index )
```

<a id="sym-1666497"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 409 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::increase(handle_type handle,const_reference v)
```

AST · строки 409–414

```
411 Вызывает BOOST_ASSERT( !value_comp()( v, handle.iterator->first ) )
412 Записывает в handle.iterator->first значение v
413 Вызывает increase( handle )
```

<a id="sym-1666498"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 424 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::increase(handle_type handle)
```

AST · строки 424–429

```
426 Объявляет — list_iterator it = handle.iterator;
427 Объявляет — size_type index = it->second;
428 Вызывает q_.increase( index )
```

<a id="sym-1666499"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 438 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::decrease(handle_type handle,const_reference v)
```

AST · строки 438–443

```
440 Вызывает BOOST_ASSERT( !value_comp()( handle.iterator->first, v ) )
441 Записывает в handle.iterator->first значение v
442 Вызывает decrease( handle )
```

<a id="sym-1666500"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 453 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::decrease(handle_type handle)
```

AST · строки 453–458

```
455 Объявляет — list_iterator it = handle.iterator;
456 Объявляет — size_type index = it->second;
457 Вызывает q_.decrease( index )
```

<a id="sym-1666501"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 465 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::erase(handle_type handle)
```

AST · строки 465–471

```
467 Объявляет — list_iterator it = handle.iterator;
468 Объявляет — size_type index = it->second;
469 Вызывает q_.erase( index )
470 Вызывает objects.erase( it )
```

<a id="sym-1666502"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 473 · function

```
const_iterator boost::heap::detail::priority_queue_mutable_wrapper::begin(void) const
```

AST · строки 473–476

```
475 Возвращает const_iterator( objects.begin() )
```

<a id="sym-1666503"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 478 · function

```
const_iterator boost::heap::detail::priority_queue_mutable_wrapper::end(void) const
```

AST · строки 478–481

```
480 Возвращает const_iterator( objects.end() )
```

<a id="sym-1666504"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 483 · function

```
iterator boost::heap::detail::priority_queue_mutable_wrapper::begin(void)
```

AST · строки 483–486

```
485 Возвращает iterator( objects.begin() )
```

<a id="sym-1666505"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 488 · function

```
iterator boost::heap::detail::priority_queue_mutable_wrapper::end(void)
```

AST · строки 488–491

```
490 Возвращает iterator( objects.end() )
```

<a id="sym-1666506"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 493 · function

```
ordered_iterator boost::heap::detail::priority_queue_mutable_wrapper::ordered_begin(void) const
```

AST · строки 493–499

```
495 Если ( !empty() )
496   Возвращает ordered_iterator( q_.top(), this, indirect_cmp( q_.value_comp() ) )
497 Иначе
498   Возвращает ordered_end()
```

<a id="sym-1666507"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 501 · function

```
ordered_iterator boost::heap::detail::priority_queue_mutable_wrapper::ordered_end(void) const
```

AST · строки 501–504

```
503 Возвращает ordered_iterator( objects.end(), this, indirect_cmp( q_.value_comp() ) )
```

<a id="sym-1666508"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 506 · function

```
handle_type boost::heap::detail::priority_queue_mutable_wrapper::s_handle_from_iterator(iterator const & it)
```

AST · строки 506–509

```
508 Возвращает handle_type( it.get_list_iterator() )
```

<a id="sym-1666509"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 511 · function

```
value_compare const & boost::heap::detail::priority_queue_mutable_wrapper::value_comp(void) const
```

Возвращает результат q_.value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 511–514

```
513 Возвращает q_.value_comp()
```

<a id="sym-1666510"></a>

## boost::heap::detail::priority_queue_mutable_wrapper::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/mutable_heap.hpp, строка 516 · function

```
void boost::heap::detail::priority_queue_mutable_wrapper::reserve(size_type element_count)
```

Передаёт управление q_.reserve с аргументами  element_count . Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает q_.reserve( element_count )
```

<a id="sym-1666511"></a>

## boost::heap::detail::ordered_adaptor_iterator::compare_by_heap_value::compare_by_heap_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 49 · function

```
boost::heap::detail::ordered_adaptor_iterator::compare_by_heap_value::compare_by_heap_value(const ContainerType * container,ValueCompare const & cmp)
```

AST · строки 49–52

```
49 Инициализирует — : ValueCompare( cmp ), container( container )
52 Пустое тело функции.
```

<a id="sym-1666512"></a>

## boost::heap::detail::ordered_adaptor_iterator::compare_by_heap_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 54 · function

```
bool boost::heap::detail::ordered_adaptor_iterator::compare_by_heap_value::operator ()(size_t lhs,size_t rhs)
```

AST · строки 54–60

```
56 Вызывает BOOST_ASSERT( lhs <= Dispatcher::max_index( container ) )
57 Вызывает BOOST_ASSERT( rhs <= Dispatcher::max_index( container ) )
58 Возвращает ValueCompare::operator()( Dispatcher::get_internal_value( container, lhs ), Dispatcher::get_internal_value( container, rhs ) )
```

<a id="sym-1666513"></a>

## boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 67 · function

```
boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator(void)
```

AST · строки 67–71

```
67 Инициализирует — : container( nullptr ), current_index( ( std::numeric_limits< size_t >::max )() ), unvisited_nodes( compare_by_heap_value( nullptr, ValueCompare() ) )
71 Пустое тело функции.
```

<a id="sym-1666514"></a>

## boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 73 · function

```
boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator(const ContainerType * container,ValueCompare const & cmp)
```

AST · строки 73–77

```
73 Инициализирует — : container( container ), current_index( container->size() ), unvisited_nodes( compare_by_heap_value( container, ValueCompare() ) )
77 Пустое тело функции.
```

<a id="sym-1666515"></a>

## boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 79 · function

```
boost::heap::detail::ordered_adaptor_iterator::ordered_adaptor_iterator(size_t initial_index,const ContainerType * container,ValueCompare const & cmp)
```

AST · строки 79–85

```
79 Инициализирует — : container( container ), current_index( initial_index ), unvisited_nodes( compare_by_heap_value( container, cmp ) )
84 Вызывает discover_nodes( initial_index )
```

<a id="sym-1666516"></a>

## boost::heap::detail::ordered_adaptor_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 88 · function

```
bool boost::heap::detail::ordered_adaptor_iterator::equal(ordered_adaptor_iterator const & rhs) const
```

AST · строки 88–97

```
90 Если ( current_index != rhs.current_index )
91   Возвращает false
93 Если ( container != rhs.container )
94   Возвращает false
96 Возвращает true
```

<a id="sym-1666517"></a>

## boost::heap::detail::ordered_adaptor_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 99 · function

```
void boost::heap::detail::ordered_adaptor_iterator::increment(void)
```

AST · строки 99–108

```
101 Если ( unvisited_nodes.empty() )
102   Записывает в current_index значение Dispatcher::max_index( container ) + 1
103 Иначе
104   Записывает в current_index значение unvisited_nodes.top()
105   Вызывает unvisited_nodes.pop()
106   Вызывает discover_nodes( current_index )
```

<a id="sym-1666518"></a>

## boost::heap::detail::ordered_adaptor_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 110 · function

```
ValueType const & boost::heap::detail::ordered_adaptor_iterator::dereference() const
```

Границы Ctags · строки 110–114

```
112 Вызывает BOOST_ASSERT( current_index <= Dispatcher::max_index( container ) )
113 Возвращает Dispatcher::get_value( Dispatcher::get_internal_value( container, current_index ) )
```

<a id="sym-1666519"></a>

## boost::heap::detail::ordered_adaptor_iterator::discover_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/ordered_adaptor_iterator.hpp, строка 116 · function

```
void boost::heap::detail::ordered_adaptor_iterator::discover_nodes(size_t index)
```

AST · строки 116–125

```
118 Если ( Dispatcher::is_leaf( container, index ) )
119   Завершает вызов без значения
121 Объявляет — std::pair< size_t, size_t > child_range = Dispatcher::get_child_nodes( container, index );
123 Цикл — for ( size_t i = child_range.first; i <= child_range.second; ++i )
124   Вызывает unvisited_nodes.push( i )
```

<a id="sym-1666520"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 33 · function

```
boost::heap::detail::size_holder::size_holder(void)
```

AST · строки 33–35

```
33 Инициализирует — : size_( 0 )
35 Пустое тело функции.
```

<a id="sym-1666521"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 37 · function

```
boost::heap::detail::size_holder::size_holder(size_holder && rhs)
```

AST · строки 37–41

```
37 Инициализирует — : size_( rhs.size_ )
40 Записывает в rhs.size_ значение 0
```

<a id="sym-1666522"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 43 · function

```
boost::heap::detail::size_holder::size_holder(size_holder const & rhs)
```

AST · строки 43–45

```
43 Инициализирует — : size_( rhs.size_ )
45 Пустое тело функции.
```

<a id="sym-1666523"></a>

## boost::heap::detail::size_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 47 · function

```
size_holder & boost::heap::detail::size_holder::operator =(size_holder && rhs)
```

Границы Ctags · строки 47–52

```
49 Записывает в size_ значение rhs.size_
50 Записывает в rhs.size_ значение 0
51 Возвращает *this
```

<a id="sym-1666524"></a>

## boost::heap::detail::size_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 54 · function

```
size_holder & boost::heap::detail::size_holder::operator =(size_holder const & rhs)
```

Границы Ctags · строки 54–58

```
56 Записывает в size_ значение rhs.size_
57 Возвращает *this
```

<a id="sym-1666525"></a>

## boost::heap::detail::size_holder::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 60 · function

```
SizeType boost::heap::detail::size_holder::get_size() const
```

AST · строки 60–63

```
62 Возвращает size_
```

<a id="sym-1666526"></a>

## boost::heap::detail::size_holder::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 65 · function

```
void boost::heap::detail::size_holder::set_size(SizeType size)
```

Выполняет присваивание size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в size_ значение size
```

<a id="sym-1666527"></a>

## boost::heap::detail::size_holder::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 70 · function

```
void boost::heap::detail::size_holder::decrement()
```

AST · строки 70–73

```
72 Операция — --size_
```

<a id="sym-1666528"></a>

## boost::heap::detail::size_holder::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 75 · function

```
void boost::heap::detail::size_holder::increment()
```

AST · строки 75–78

```
77 Операция — ++size_
```

<a id="sym-1666529"></a>

## boost::heap::detail::size_holder::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 80 · function

```
void boost::heap::detail::size_holder::add(SizeType value)
```

AST · строки 80–83

```
82 Обновляет size_ операцией += с value
```

<a id="sym-1666530"></a>

## boost::heap::detail::size_holder::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 85 · function

```
void boost::heap::detail::size_holder::sub(SizeType value)
```

AST · строки 85–88

```
87 Обновляет size_ операцией -= с value
```

<a id="sym-1666531"></a>

## boost::heap::detail::size_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 90 · function

```
void boost::heap::detail::size_holder::swap(size_holder & rhs)
```

Передаёт управление std::swap с аргументами  size_, rhs.size_ . Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает std::swap( size_, rhs.size_ )
```

<a id="sym-1666532"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 104 · function

```
boost::heap::detail::size_holder::size_holder(void)
```

AST · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-1666533"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 107 · function

```
boost::heap::detail::size_holder::size_holder(size_holder &&)
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1666534"></a>

## boost::heap::detail::size_holder::size_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 110 · function

```
boost::heap::detail::size_holder::size_holder(size_holder const &)
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-1666535"></a>

## boost::heap::detail::size_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 113 · function

```
size_holder & boost::heap::detail::size_holder::operator =(size_holder &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 113–116

```
115 Возвращает *this
```

<a id="sym-1666536"></a>

## boost::heap::detail::size_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 118 · function

```
size_holder & boost::heap::detail::size_holder::operator =(size_holder const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 118–121

```
120 Возвращает *this
```

<a id="sym-1666537"></a>

## boost::heap::detail::size_holder::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 123 · function

```
size_type boost::heap::detail::size_holder::get_size() const
```

AST · строки 123–126

```
125 Возвращает 0
```

<a id="sym-1666538"></a>

## boost::heap::detail::size_holder::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 128 · function

```
void boost::heap::detail::size_holder::set_size(size_type)
```

AST · строки 128–129

```
129 Пустое тело функции.
```

<a id="sym-1666539"></a>

## boost::heap::detail::size_holder::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 131 · function

```
void boost::heap::detail::size_holder::decrement()
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-1666540"></a>

## boost::heap::detail::size_holder::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 134 · function

```
void boost::heap::detail::size_holder::increment()
```

AST · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-1666541"></a>

## boost::heap::detail::size_holder::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 137 · function

```
void boost::heap::detail::size_holder::add(SizeType)
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-1666542"></a>

## boost::heap::detail::size_holder::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 140 · function

```
void boost::heap::detail::size_holder::sub(SizeType)
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1666543"></a>

## boost::heap::detail::size_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 143 · function

```
void boost::heap::detail::size_holder::swap(size_holder &)
```

AST · строки 143–144

```
144 Пустое тело функции.
```

<a id="sym-1666544"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 168 · function

```
boost::heap::detail::heap_base::heap_base(Cmp const & cmp=Cmp ())
```

Границы Ctags · строки 168–174

```
174 Пустое тело функции.
```

<a id="sym-1666545"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 176 · function

```
boost::heap::detail::heap_base::heap_base(heap_base && rhs)
```

Границы Ctags · строки 176–185

```
185 Пустое тело функции.
```

<a id="sym-1666546"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 187 · function

```
boost::heap::detail::heap_base::heap_base(heap_base const & rhs)
```

Границы Ctags · строки 187–196

```
196 Пустое тело функции.
```

<a id="sym-1666547"></a>

## boost::heap::detail::heap_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 198 · function

```
heap_base & boost::heap::detail::heap_base::operator =(heap_base && rhs)
```

Границы Ctags с фрагментами · строки 198–203

```
200 Вызывает value_comp_ref().operator=( std::move( rhs.value_comp_ref() ) )
201 Вызывает size_holder_type::operator=( std::move( static_cast< size_holder_type& >( rhs ) ) )
202 Возвращает *this
```

<a id="sym-1666548"></a>

## boost::heap::detail::heap_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 205 · function

```
heap_base & boost::heap::detail::heap_base::operator =(heap_base const & rhs)
```

Границы Ctags с фрагментами · строки 205–210

```
207 Вызывает value_comp_ref().operator=( rhs.value_comp() )
208 Вызывает size_holder_type::operator=( static_cast< size_holder_type const& >( rhs ) )
209 Возвращает *this
```

<a id="sym-1666549"></a>

## boost::heap::detail::heap_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 212 · function

```
bool boost::heap::detail::heap_base::operator ()(internal_type const & lhs,internal_type const & rhs) const
```

AST с фрагментами · строки 212–215

```
214 Возвращает value_comp().operator()( lhs, rhs )
```

<a id="sym-1666550"></a>

## boost::heap::detail::heap_base::make_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 217 · function

```
internal_type boost::heap::detail::heap_base::make_node(T const & val)
```

AST · строки 217–220

```
219 Возвращает val
```

<a id="sym-1666551"></a>

## boost::heap::detail::heap_base::make_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 222 · function

```
T && boost::heap::detail::heap_base::make_node(T && val)
```

Границы Ctags · строки 222–225

```
224 Возвращает std::forward< T >( val )
```

<a id="sym-1666552"></a>

## boost::heap::detail::heap_base::make_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 228 · function

```
internal_type boost::heap::detail::heap_base::make_node(Args &&...val)
```

AST · строки 228–231

```
230 Возвращает internal_type( std::forward< Args >( val )... )
```

<a id="sym-1666553"></a>

## boost::heap::detail::heap_base::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 233 · function

```
T & boost::heap::detail::heap_base::get_value(internal_type & val)
```

Границы Ctags · строки 233–236

```
235 Возвращает val
```

<a id="sym-1666554"></a>

## boost::heap::detail::heap_base::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 238 · function

```
T const & boost::heap::detail::heap_base::get_value(internal_type const & val)
```

Границы Ctags · строки 238–241

```
240 Возвращает val
```

<a id="sym-1666555"></a>

## boost::heap::detail::heap_base::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 243 · function

```
Cmp const & boost::heap::detail::heap_base::value_comp(void) const
```

Границы Ctags · строки 243–250

```
245 Ветка препроцессора — #ifndef BOOST_MSVC
246   Возвращает *this
247   Ветка препроцессора — #else
248     Возвращает cmp_
```

<a id="sym-1666556"></a>

## boost::heap::detail::heap_base::get_internal_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 252 · function

```
Cmp const & boost::heap::detail::heap_base::get_internal_cmp(void) const
```

Возвращает результат value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–255

```
254 Возвращает value_comp()
```

<a id="sym-1666557"></a>

## boost::heap::detail::heap_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 257 · function

```
void boost::heap::detail::heap_base::swap(heap_base & rhs)
```

AST · строки 257–262

```
260 Вызывает std::swap( value_comp_ref(), rhs.value_comp_ref() )
261 Вызывает size_holder< constant_time_size, size_t >::swap( rhs )
```

<a id="sym-1666558"></a>

## boost::heap::detail::heap_base::get_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 264 · function

```
stability_counter_type boost::heap::detail::heap_base::get_stability_count(void) const
```

AST · строки 264–267

```
266 Возвращает 0
```

<a id="sym-1666559"></a>

## boost::heap::detail::heap_base::set_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 269 · function

```
void boost::heap::detail::heap_base::set_stability_count(stability_counter_type)
```

AST · строки 269–270

```
270 Пустое тело функции.
```

<a id="sym-1666560"></a>

## boost::heap::detail::heap_base::value_comp_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 276 · function

```
Cmp & boost::heap::detail::heap_base::value_comp_ref(void)
```

Границы Ctags · строки 276–283

```
278 Ветка препроцессора — #ifndef BOOST_MSVC
279   Возвращает *this
280   Ветка препроцессора — #else
281     Возвращает cmp_
```

<a id="sym-1666561"></a>

## boost::heap::detail::heap_base::internal_type::internal_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 300 · function

```
boost::heap::detail::heap_base::internal_type::internal_type(stability_counter_type cnt,Args &&...args)
```

AST · строки 300–303

```
300 Инициализирует — : first( std::forward< Args >( args )... ), second( cnt )
303 Пустое тело функции.
```

<a id="sym-1666562"></a>

## boost::heap::detail::heap_base::internal_type::internal_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 305 · function

```
boost::heap::detail::heap_base::internal_type::internal_type(stability_counter_type const & cnt,T const & value)
```

AST · строки 305–308

```
305 Инициализирует — : first( value ), second( cnt )
308 Пустое тело функции.
```

<a id="sym-1666563"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 321 · function

```
boost::heap::detail::heap_base::heap_base(Cmp const & cmp=Cmp ())
```

Границы Ctags · строки 321–328

```
328 Пустое тело функции.
```

<a id="sym-1666564"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 330 · function

```
boost::heap::detail::heap_base::heap_base(heap_base && rhs)
```

Выполняет присваивание rhs.counter_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 330–340

```
339 Записывает в rhs.counter_ значение 0
```

<a id="sym-1666565"></a>

## boost::heap::detail::heap_base::heap_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 342 · function

```
boost::heap::detail::heap_base::heap_base(heap_base const & rhs)
```

Границы Ctags · строки 342–350

```
350 Пустое тело функции.
```

<a id="sym-1666566"></a>

## boost::heap::detail::heap_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 352 · function

```
heap_base & boost::heap::detail::heap_base::operator =(heap_base && rhs)
```

Границы Ctags с фрагментами · строки 352–360

```
354 Вызывает value_comp_ref().operator=( std::move( rhs.value_comp_ref() ) )
355 Вызывает size_holder_type::operator=( std::move( static_cast< size_holder_type& >( rhs ) ) )
357 Записывает в counter_ значение rhs.counter_
358 Записывает в rhs.counter_ значение 0
359 Возвращает *this
```

<a id="sym-1666567"></a>

## boost::heap::detail::heap_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 362 · function

```
heap_base & boost::heap::detail::heap_base::operator =(heap_base const & rhs)
```

Границы Ctags с фрагментами · строки 362–369

```
364 Вызывает value_comp_ref().operator=( rhs.value_comp() )
365 Вызывает size_holder_type::operator=( static_cast< size_holder_type const& >( rhs ) )
367 Записывает в counter_ значение rhs.counter_
368 Возвращает *this
```

<a id="sym-1666568"></a>

## boost::heap::detail::heap_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 371 · function

```
bool boost::heap::detail::heap_base::operator ()(internal_type const & lhs,internal_type const & rhs) const
```

AST · строки 371–374

```
373 Возвращает get_internal_cmp()( lhs, rhs )
```

<a id="sym-1666569"></a>

## boost::heap::detail::heap_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 376 · function

```
bool boost::heap::detail::heap_base::operator ()(T const & lhs,T const & rhs) const
```

AST · строки 376–379

```
378 Возвращает value_comp()( lhs, rhs )
```

<a id="sym-1666570"></a>

## boost::heap::detail::heap_base::make_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 381 · function

```
internal_type boost::heap::detail::heap_base::make_node(T const & val)
```

AST · строки 381–387

```
383 Объявляет — stability_counter_type count = ++counter_;
384 Если ( counter_ == ( std::numeric_limits< stability_counter_type >::max )() )
385   Вызывает BOOST_THROW_EXCEPTION( std::runtime_error( "boost::heap counter overflow" ) )
386 Возвращает internal_type( count, val )
```

<a id="sym-1666571"></a>

## boost::heap::detail::heap_base::make_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 390 · function

```
internal_type boost::heap::detail::heap_base::make_node(Args &&...args)
```

AST · строки 390–396

```
392 Объявляет — stability_counter_type count = ++counter_;
393 Если ( counter_ == ( std::numeric_limits< stability_counter_type >::max )() )
394   Вызывает BOOST_THROW_EXCEPTION( std::runtime_error( "boost::heap counter overflow" ) )
395 Возвращает internal_type( count, std::forward< Args >( args )... )
```

<a id="sym-1666572"></a>

## boost::heap::detail::heap_base::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 398 · function

```
T & boost::heap::detail::heap_base::get_value(internal_type & val)
```

Границы Ctags · строки 398–401

```
400 Возвращает val.first
```

<a id="sym-1666573"></a>

## boost::heap::detail::heap_base::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 403 · function

```
T const & boost::heap::detail::heap_base::get_value(internal_type const & val)
```

Границы Ctags · строки 403–406

```
405 Возвращает val.first
```

<a id="sym-1666574"></a>

## boost::heap::detail::heap_base::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 408 · function

```
Cmp const & boost::heap::detail::heap_base::value_comp(void) const
```

Границы Ctags · строки 408–415

```
410 Ветка препроцессора — #ifndef BOOST_MSVC
411   Возвращает *this
412   Ветка препроцессора — #else
413     Возвращает cmp_
```

<a id="sym-1666575"></a>

## boost::heap::detail::heap_base::internal_compare::internal_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 419 · function

```
boost::heap::detail::heap_base::internal_compare::internal_compare(Cmp const & cmp=Cmp ())
```

AST · строки 419–421

```
419 Инициализирует — : Cmp( cmp )
421 Пустое тело функции.
```

<a id="sym-1666576"></a>

## boost::heap::detail::heap_base::internal_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 423 · function

```
bool boost::heap::detail::heap_base::internal_compare::operator ()(internal_type const & lhs,internal_type const & rhs) const
```

AST · строки 423–432

```
425 Если ( Cmp::operator()( lhs.first, rhs.first ) )
426   Возвращает true
428 Если ( Cmp::operator()( rhs.first, lhs.first ) )
429   Возвращает false
431 Возвращает lhs.second > rhs.second
```

<a id="sym-1666577"></a>

## boost::heap::detail::heap_base::get_internal_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 435 · function

```
internal_compare boost::heap::detail::heap_base::get_internal_cmp(void) const
```

AST · строки 435–438

```
437 Возвращает internal_compare( value_comp() )
```

<a id="sym-1666578"></a>

## boost::heap::detail::heap_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 440 · function

```
void boost::heap::detail::heap_base::swap(heap_base & rhs)
```

AST · строки 440–450

```
443 Ветка препроцессора — #ifndef BOOST_MSVC
444   Вызывает std::swap( static_cast< Cmp& >( *this ), static_cast< Cmp& >( rhs ) )
445   Ветка препроцессора — #else
446     Вызывает std::swap( cmp_, rhs.cmp_ )
448 Вызывает std::swap( counter_, rhs.counter_ )
449 Вызывает size_holder< constant_time_size, size_t >::swap( rhs )
```

<a id="sym-1666579"></a>

## boost::heap::detail::heap_base::get_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 452 · function

```
stability_counter_type boost::heap::detail::heap_base::get_stability_count(void) const
```

AST · строки 452–455

```
454 Возвращает counter_
```

<a id="sym-1666580"></a>

## boost::heap::detail::heap_base::set_stability_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 457 · function

```
void boost::heap::detail::heap_base::set_stability_count(stability_counter_type new_count)
```

Выполняет присваивание counter_ из new_count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 457–460

```
459 Записывает в counter_ значение new_count
```

<a id="sym-1666581"></a>

## boost::heap::detail::heap_base::value_comp_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 466 · function

```
Cmp & boost::heap::detail::heap_base::value_comp_ref(void)
```

Границы Ctags · строки 466–473

```
468 Ветка препроцессора — #ifndef BOOST_MSVC
469   Возвращает *this
470   Ветка препроцессора — #else
471     Возвращает cmp_
```

<a id="sym-1666582"></a>

## boost::heap::detail::node_handle::node_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 481 · function

```
boost::heap::detail::node_handle::node_handle(node_pointer n=0)
```

AST · строки 481–483

```
481 Инициализирует — : node_( n )
483 Пустое тело функции.
```

<a id="sym-1666583"></a>

## boost::heap::detail::node_handle::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 485 · function

```
reference boost::heap::detail::node_handle::operator *() const
```

Возвращает результат extractor::get_value с аргументами  node_->value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает extractor::get_value( node_->value )
```

<a id="sym-1666584"></a>

## boost::heap::detail::node_handle::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 490 · function

```
bool boost::heap::detail::node_handle::operator ==(node_handle const & rhs) const
```

Результат определяет оператор == для левого операнда node_ и правого операнда rhs.node_.

AST · строки 490–493

```
492 Возвращает node_ == rhs.node_
```

<a id="sym-1666585"></a>

## boost::heap::detail::node_handle::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 495 · function

```
bool boost::heap::detail::node_handle::operator !=(node_handle const & rhs) const
```

Результат определяет оператор != для левого операнда node_ и правого операнда rhs.node_.

AST · строки 495–498

```
497 Возвращает node_ != rhs.node_
```

<a id="sym-1666586"></a>

## boost::heap::detail::value_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 506 · function

```
value_type const & boost::heap::detail::value_extractor::operator ()(internal_type const & data) const
```

Возвращает результат extractor::get_value с аргументами  data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 506–509

```
508 Возвращает extractor::get_value( data )
```

<a id="sym-1666587"></a>

## boost::heap::detail::stable_heap_iterator::stable_heap_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 523 · function

```
boost::heap::detail::stable_heap_iterator::stable_heap_iterator(void)
```

AST · строки 523–525

```
523 Инициализирует — : super_t( 0 )
525 Пустое тело функции.
```

<a id="sym-1666588"></a>

## boost::heap::detail::stable_heap_iterator::stable_heap_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 527 · function

```
boost::heap::detail::stable_heap_iterator::stable_heap_iterator(ContainerIterator const & it)
```

AST · строки 527–529

```
527 Инициализирует — : super_t( it )
529 Пустое тело функции.
```

<a id="sym-1666589"></a>

## boost::heap::detail::stable_heap_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/stable_heap.hpp, строка 534 · function

```
T const & boost::heap::detail::stable_heap_iterator::dereference() const
```

Границы Ctags · строки 534–537

```
536 Возвращает Extractor::get_value( *super_t::base() )
```

<a id="sym-1666590"></a>

## boost::heap::detail::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 26 · function

```
type & boost::heap::detail::identity::operator ()(type & x) const
```

Границы Ctags · строки 26–29

```
28 Возвращает x
```

<a id="sym-1666591"></a>

## boost::heap::detail::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 31 · function

```
const type & boost::heap::detail::identity::operator ()(const type & x) const
```

Границы Ctags · строки 31–34

```
33 Возвращает x
```

<a id="sym-1666592"></a>

## boost::heap::detail::dereferencer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 41 · function

```
Node * boost::heap::detail::dereferencer::operator ()(Iterator const & it)
```

AST · строки 41–44

```
43 Возвращает static_cast< Node* >( *it )
```

<a id="sym-1666593"></a>

## boost::heap::detail::pointer_to_reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 51 · function

```
const Node * boost::heap::detail::pointer_to_reference::operator ()(Iterator const & it)
```

AST · строки 51–54

```
53 Возвращает static_cast< const Node* >( &*it )
```

<a id="sym-1666594"></a>

## boost::heap::detail::unordered_tree_iterator_storage::unordered_tree_iterator_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 61 · function

```
boost::heap::detail::unordered_tree_iterator_storage::unordered_tree_iterator_storage(ValueCompare const &)
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1666595"></a>

## boost::heap::detail::unordered_tree_iterator_storage::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 64 · function

```
void boost::heap::detail::unordered_tree_iterator_storage::push(HandleType h)
```

Передаёт управление data_.push_back с аргументами  h . Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает data_.push_back( h )
```

<a id="sym-1666596"></a>

## boost::heap::detail::unordered_tree_iterator_storage::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 69 · function

```
HandleType const & boost::heap::detail::unordered_tree_iterator_storage::top(void)
```

Возвращает результат data_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает data_.back()
```

<a id="sym-1666597"></a>

## boost::heap::detail::unordered_tree_iterator_storage::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 74 · function

```
void boost::heap::detail::unordered_tree_iterator_storage::pop(void)
```

Передаёт управление data_.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает data_.pop_back()
```

<a id="sym-1666598"></a>

## boost::heap::detail::unordered_tree_iterator_storage::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 79 · function

```
bool boost::heap::detail::unordered_tree_iterator_storage::empty(void) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает data_.empty()
```

<a id="sym-1666599"></a>

## boost::heap::detail::ordered_tree_iterator_storage::compare_values_by_handle::compare_values_by_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 92 · function

```
boost::heap::detail::ordered_tree_iterator_storage::compare_values_by_handle::compare_values_by_handle(ValueCompare const & cmp)
```

AST · строки 92–94

```
92 Инициализирует — : ValueCompare( cmp )
94 Пустое тело функции.
```

<a id="sym-1666600"></a>

## boost::heap::detail::ordered_tree_iterator_storage::compare_values_by_handle::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 96 · function

```
bool boost::heap::detail::ordered_tree_iterator_storage::compare_values_by_handle::operator ()(HandleType const & lhs,HandleType const & rhs) const
```

AST · строки 96–101

```
98 Объявляет — ValueType const& lhs_value = ValueExtractor::operator()( lhs->value );
99 Объявляет — ValueType const& rhs_value = ValueExtractor::operator()( rhs->value );
100 Возвращает ValueCompare::operator()( lhs_value, rhs_value )
```

<a id="sym-1666601"></a>

## boost::heap::detail::ordered_tree_iterator_storage::ordered_tree_iterator_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 104 · function

```
boost::heap::detail::ordered_tree_iterator_storage::ordered_tree_iterator_storage(ValueCompare const & cmp)
```

AST · строки 104–106

```
104 Инициализирует — : data_( compare_values_by_handle( cmp ) )
106 Пустое тело функции.
```

<a id="sym-1666602"></a>

## boost::heap::detail::ordered_tree_iterator_storage::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 108 · function

```
void boost::heap::detail::ordered_tree_iterator_storage::push(HandleType h)
```

Передаёт управление data_.push с аргументами  h . Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает data_.push( h )
```

<a id="sym-1666603"></a>

## boost::heap::detail::ordered_tree_iterator_storage::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 113 · function

```
void boost::heap::detail::ordered_tree_iterator_storage::pop(void)
```

Передаёт управление data_.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает data_.pop()
```

<a id="sym-1666604"></a>

## boost::heap::detail::ordered_tree_iterator_storage::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 118 · function

```
HandleType const & boost::heap::detail::ordered_tree_iterator_storage::top(void)
```

Возвращает результат data_.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает data_.top()
```

<a id="sym-1666605"></a>

## boost::heap::detail::ordered_tree_iterator_storage::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 123 · function

```
bool boost::heap::detail::ordered_tree_iterator_storage::empty(void) const
```

Возвращает результат data_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает data_.empty()
```

<a id="sym-1666606"></a>

## boost::heap::detail::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 174 · function

```
boost::heap::detail::tree_iterator::tree_iterator(void)
```

AST · строки 174–177

```
174 Инициализирует — : adaptor_type( 0 ), unvisited_nodes( ValueCompare() )
177 Пустое тело функции.
```

<a id="sym-1666607"></a>

## boost::heap::detail::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 179 · function

```
boost::heap::detail::tree_iterator::tree_iterator(ValueCompare const & cmp)
```

AST · строки 179–182

```
179 Инициализирует — : adaptor_type( 0 ), unvisited_nodes( cmp )
182 Пустое тело функции.
```

<a id="sym-1666608"></a>

## boost::heap::detail::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 184 · function

```
boost::heap::detail::tree_iterator::tree_iterator(const Node * it,ValueCompare const & cmp)
```

AST · строки 184–190

```
184 Инициализирует — : adaptor_type( it ), unvisited_nodes( cmp )
188 Если ( it )
189   Вызывает discover_nodes( it )
```

<a id="sym-1666609"></a>

## boost::heap::detail::tree_iterator::tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 194 · function

```
boost::heap::detail::tree_iterator::tree_iterator(NodePointerIterator begin,NodePointerIterator end,const Node * top_node,ValueCompare const & cmp)
```

AST · строки 194–210

```
194 Инициализирует — : adaptor_type( 0 ), unvisited_nodes( cmp )
198 Вызывает BOOST_STATIC_ASSERT( ordered_iterator )
199 Если ( begin == end )
200   Завершает вызов без значения
202 Записывает в adaptor_type::base_reference() значение top_node
203 Вызывает discover_nodes( top_node )
205 Цикл — for ( NodePointerIterator it = begin; it != end; ++it )
206   Объявляет — const Node* current_node = static_cast< const Node* >( &*it );
207   Если ( current_node != top_node )
208     Вызывает unvisited_nodes.push( current_node )
```

<a id="sym-1666610"></a>

## boost::heap::detail::tree_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 212 · function

```
bool boost::heap::detail::tree_iterator::operator !=(tree_iterator const & rhs) const
```

AST · строки 212–215

```
214 Возвращает adaptor_type::base() != rhs.base()
```

<a id="sym-1666611"></a>

## boost::heap::detail::tree_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 217 · function

```
bool boost::heap::detail::tree_iterator::operator ==(tree_iterator const & rhs) const
```

AST · строки 217–220

```
219 Возвращает !operator!=( rhs )
```

<a id="sym-1666612"></a>

## boost::heap::detail::tree_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 222 · function

```
const Node * boost::heap::detail::tree_iterator::get_node() const
```

Возвращает результат adaptor_type::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает adaptor_type::base_reference()
```

<a id="sym-1666613"></a>

## boost::heap::detail::tree_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 228 · function

```
void boost::heap::detail::tree_iterator::increment(void)
```

AST · строки 228–238

```
230 Если ( unvisited_nodes.empty() )
231   Записывает в adaptor_type::base_reference() значение 0
232 Иначе
233   Объявляет — const Node* next = unvisited_nodes.top();
234   Вызывает unvisited_nodes.pop()
235   Вызывает discover_nodes( next )
236   Записывает в adaptor_type::base_reference() значение next
```

<a id="sym-1666614"></a>

## boost::heap::detail::tree_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 240 · function

```
ValueType const & boost::heap::detail::tree_iterator::dereference() const
```

Границы Ctags · строки 240–243

```
242 Возвращает ValueExtractor::operator()( adaptor_type::base_reference()->value )
```

<a id="sym-1666615"></a>

## boost::heap::detail::tree_iterator::discover_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 245 · function

```
void boost::heap::detail::tree_iterator::discover_nodes(const Node * n)
```

AST · строки 245–253

```
247 Цикл — for ( typename Node::const_child_iterator it = n->children.begin(); it != n->children.end(); ++it )
248   Объявляет — const Node* n = PointerExtractor::operator()( it );
249   Если ( check_null_pointer && n == nullptr )
250     Переходит к следующей итерации — continue;
251   Вызывает unvisited_nodes.push( n )
```

<a id="sym-1666616"></a>

## boost::heap::detail::list_iterator_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 261 · function

```
NodeList::const_iterator boost::heap::detail::list_iterator_converter::operator ()(const Node * node)
```

Возвращает результат NodeList::s_iterator_to с аргументами  *node . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает NodeList::s_iterator_to( *node )
```

<a id="sym-1666617"></a>

## boost::heap::detail::list_iterator_converter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 266 · function

```
Node * boost::heap::detail::list_iterator_converter::operator ()(typename NodeList::const_iterator it)
```

AST · строки 266–269

```
268 Возвращает const_cast< Node* >( static_cast< const Node* >( &*it ) )
```

<a id="sym-1666618"></a>

## boost::heap::detail::recursive_tree_iterator::recursive_tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 296 · function

```
boost::heap::detail::recursive_tree_iterator::recursive_tree_iterator(void)
```

AST · строки 296–298

```
296 Инициализирует — : adaptor_type( 0 )
298 Пустое тело функции.
```

<a id="sym-1666619"></a>

## boost::heap::detail::recursive_tree_iterator::recursive_tree_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 300 · function

```
boost::heap::detail::recursive_tree_iterator::recursive_tree_iterator(NodeIterator const & it)
```

AST · строки 300–302

```
300 Инициализирует — : adaptor_type( it )
302 Пустое тело функции.
```

<a id="sym-1666620"></a>

## boost::heap::detail::recursive_tree_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 304 · function

```
void boost::heap::detail::recursive_tree_iterator::increment(void)
```

AST · строки 304–327

```
306 Объявляет — NodeIterator next = adaptor_type::base_reference();
308 Объявляет — const Node* n = get_node( next );
309 Если ( n->children.empty() )
310   Объявляет — const Node* parent = get_node( next )->get_parent();
312   Операция — ++next
314   Цикл с условием — while ( true )
315     Если ( parent == nullptr || next != parent->children.end() )
316       Выходит из ближайшего цикла или switch — break;
318     Записывает в next значение IteratorCoverter::operator()( parent )
319     Записывает в parent значение get_node( next )->get_parent()
320     Операция — ++next
322 Иначе
323   Записывает в next значение n->children.begin()
325 Записывает в adaptor_type::base_reference() значение next
326 Завершает вызов без значения
```

<a id="sym-1666621"></a>

## boost::heap::detail::recursive_tree_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 329 · function

```
ValueType const & boost::heap::detail::recursive_tree_iterator::dereference() const
```

Границы Ctags · строки 329–332

```
331 Возвращает ValueExtractor::operator()( get_node( adaptor_type::base_reference() )->value )
```

<a id="sym-1666622"></a>

## boost::heap::detail::recursive_tree_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 334 · function

```
const Node * boost::heap::detail::recursive_tree_iterator::get_node(NodeIterator const & it)
```

AST · строки 334–337

```
336 Возвращает static_cast< const Node* >( &*it )
```

<a id="sym-1666623"></a>

## boost::heap::detail::recursive_tree_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/detail/tree_iterator.hpp, строка 339 · function

```
const Node * boost::heap::detail::recursive_tree_iterator::get_node() const
```

AST · строки 339–342

```
341 Возвращает get_node( adaptor_type::base_reference() )
```

<a id="sym-1666624"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 63 · function

```
boost::heap::detail::make_fibonacci_heap_base::type::type(compare_argument const & arg)
```

AST · строки 63–65

```
63 Инициализирует — : base_type( arg )
65 Пустое тело функции.
```

<a id="sym-1666625"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 67 · function

```
boost::heap::detail::make_fibonacci_heap_base::type::type(allocator_type const & arg)
```

AST · строки 67–69

```
67 Инициализирует — : allocator_type( arg )
69 Пустое тело функции.
```

<a id="sym-1666626"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 71 · function

```
boost::heap::detail::make_fibonacci_heap_base::type::type(type const & rhs)
```

AST · строки 71–74

```
71 Инициализирует — : base_type( static_cast< base_type const& >( rhs ) ), allocator_type( static_cast< allocator_type const& >( rhs ) )
74 Пустое тело функции.
```

<a id="sym-1666627"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 76 · function

```
type & boost::heap::detail::make_fibonacci_heap_base::type::operator =(type const & rhs)
```

Границы Ctags · строки 76–81

```
78 Вызывает base_type::operator=( static_cast< base_type const& >( rhs ) )
79 Вызывает allocator_type::operator=( static_cast< allocator_type const& >( rhs ) )
80 Возвращает *this
```

<a id="sym-1666628"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 83 · function

```
boost::heap::detail::make_fibonacci_heap_base::type::type(type && rhs)
```

AST · строки 83–86

```
83 Инициализирует — : base_type( std::move( static_cast< base_type& >( rhs ) ) ), allocator_type( std::move( static_cast< allocator_type& >( rhs ) ) )
86 Пустое тело функции.
```

<a id="sym-1666629"></a>

## boost::heap::detail::make_fibonacci_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 88 · function

```
type & boost::heap::detail::make_fibonacci_heap_base::type::operator =(type && rhs)
```

Границы Ctags · строки 88–93

```
90 Вызывает base_type::operator=( std::move( static_cast< base_type& >( rhs ) ) )
91 Вызывает allocator_type::operator=( std::move( static_cast< allocator_type& >( rhs ) ) )
92 Возвращает *this
```

<a id="sym-1666630"></a>

## boost::heap::fibonacci_heap::fibonacci_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 216 · function

```
boost::heap::fibonacci_heap::fibonacci_heap(value_compare const & cmp=value_compare ())
```

AST · строки 216–219

```
216 Инициализирует — : super_t( cmp ), top_element( 0 )
219 Пустое тело функции.
```

<a id="sym-1666631"></a>

## boost::heap::fibonacci_heap::fibonacci_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 222 · function

```
boost::heap::fibonacci_heap::fibonacci_heap(allocator_type const & alloc)
```

AST · строки 222–225

```
222 Инициализирует — : super_t( alloc ), top_element( 0 )
225 Пустое тело функции.
```

<a id="sym-1666632"></a>

## boost::heap::fibonacci_heap::fibonacci_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 228 · function

```
boost::heap::fibonacci_heap::fibonacci_heap(fibonacci_heap const & rhs)
```

AST · строки 228–237

```
228 Инициализирует — : super_t( rhs ), top_element( 0 )
232 Если ( rhs.empty() )
233   Завершает вызов без значения
235 Вызывает clone_forest( rhs )
236 Вызывает size_holder::set_size( rhs.size() )
```

<a id="sym-1666633"></a>

## boost::heap::fibonacci_heap::fibonacci_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 240 · function

```
boost::heap::fibonacci_heap::fibonacci_heap(fibonacci_heap && rhs)
```

AST · строки 240–246

```
240 Инициализирует — : super_t( std::move( rhs ) ), top_element( rhs.top_element )
244 Вызывает roots.splice( roots.begin(), rhs.roots )
245 Записывает в rhs.top_element значение nullptr
```

<a id="sym-1666634"></a>

## boost::heap::fibonacci_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 249 · function

```
fibonacci_heap & boost::heap::fibonacci_heap::operator =(fibonacci_heap && rhs)
```

Границы Ctags · строки 249–258

```
251 Вызывает clear()
253 Вызывает super_t::operator=( std::move( rhs ) )
254 Вызывает roots.splice( roots.begin(), rhs.roots )
255 Записывает в top_element значение rhs.top_element
256 Записывает в rhs.top_element значение nullptr
257 Возвращает *this
```

<a id="sym-1666635"></a>

## boost::heap::fibonacci_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 261 · function

```
fibonacci_heap & boost::heap::fibonacci_heap::operator =(fibonacci_heap const & rhs)
```

Границы Ctags · строки 261–272

```
263 Вызывает clear()
264 Вызывает size_holder::set_size( rhs.size() )
265 Записывает в static_cast< super_t& >( *this ) значение rhs
267 Если ( rhs.empty() )
268   Записывает в top_element значение nullptr
269 Иначе
270   Вызывает clone_forest( rhs )
271 Возвращает *this
```

<a id="sym-1666636"></a>

## boost::heap::fibonacci_heap::~fibonacci_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 274 · function

```
boost::heap::fibonacci_heap::~fibonacci_heap(void)
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает clear()
```

<a id="sym-1666637"></a>

## boost::heap::fibonacci_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 280 · function

```
bool boost::heap::fibonacci_heap::empty(void) const
```

AST · строки 280–286

```
282 Если ( constant_time_size )
283   Возвращает size() == 0
284 Иначе
285   Возвращает roots.empty()
```

<a id="sym-1666638"></a>

## boost::heap::fibonacci_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 289 · function

```
size_type boost::heap::fibonacci_heap::size(void) const
```

AST · строки 289–298

```
291 Если ( constant_time_size )
292   Возвращает size_holder::get_size()
294 Если ( empty() )
295   Возвращает 0
296 Иначе
297   Возвращает detail::count_list_nodes< node, node_list_type >( roots )
```

<a id="sym-1666639"></a>

## boost::heap::fibonacci_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 301 · function

```
size_type boost::heap::fibonacci_heap::max_size(void) const
```

AST · строки 301–305

```
303 Объявляет — const allocator_type& alloc = *this;
304 Возвращает boost::allocator_max_size( alloc )
```

<a id="sym-1666640"></a>

## boost::heap::fibonacci_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 308 · function

```
void boost::heap::fibonacci_heap::clear(void)
```

AST · строки 308–315

```
310 Операция — typedef detail::node_disposer< node, typename node_list_type::value_type, allocator_type > disposer;
311 Вызывает roots.clear_and_dispose( disposer( *this ) )
313 Вызывает size_holder::set_size( 0 )
314 Записывает в top_element значение nullptr
```

<a id="sym-1666641"></a>

## boost::heap::fibonacci_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 318 · function

```
allocator_type boost::heap::fibonacci_heap::get_allocator(void) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 318–321

```
320 Возвращает *this
```

<a id="sym-1666642"></a>

## boost::heap::fibonacci_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 324 · function

```
void boost::heap::fibonacci_heap::swap(fibonacci_heap & rhs)
```

AST · строки 324–329

```
326 Вызывает super_t::swap( rhs )
327 Вызывает std::swap( top_element, rhs.top_element )
328 Вызывает roots.swap( rhs.roots )
```

<a id="sym-1666643"></a>

## boost::heap::fibonacci_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 333 · function

```
value_type const & boost::heap::fibonacci_heap::top(void) const
```

Границы Ctags · строки 333–338

```
335 Вызывает BOOST_ASSERT( !empty() )
337 Возвращает super_t::get_value( top_element->value )
```

<a id="sym-1666644"></a>

## boost::heap::fibonacci_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 348 · function

```
handle_type boost::heap::fibonacci_heap::push(value_type const & v)
```

AST · строки 348–360

```
350 Вызывает size_holder::increment()
352 Объявляет — allocator_type& alloc = *this;
353 Объявляет — node_pointer n = alloc.allocate( 1 );
354 Операция — new ( n ) node( super_t::make_node( v ) )
355 Вызывает roots.push_front( *n )
357 Если ( !top_element || super_t::operator()( top_element->value, n->value ) )
358   Записывает в top_element значение n
359 Возвращает handle_type( n )
```

<a id="sym-1666645"></a>

## boost::heap::fibonacci_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 372 · function

```
handle_type boost::heap::fibonacci_heap::emplace(Args &&...args)
```

AST · строки 372–384

```
374 Вызывает size_holder::increment()
376 Объявляет — allocator_type& alloc = *this;
377 Объявляет — node_pointer n = alloc.allocate( 1 );
378 Операция — new ( n ) node( super_t::make_node( std::forward< Args >( args )... ) )
379 Вызывает roots.push_front( *n )
381 Если ( !top_element || super_t::operator()( top_element->value, n->value ) )
382   Записывает в top_element значение n
383 Возвращает handle_type( n )
```

<a id="sym-1666646"></a>

## boost::heap::fibonacci_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 392 · function

```
void boost::heap::fibonacci_heap::pop(void)
```

AST · строки 392–400

```
394 Вызывает BOOST_ASSERT( !empty() )
396 Объявляет — node_pointer element = top_element;
397 Вызывает roots.erase( node_list_type::s_iterator_to( *element ) )
399 Вызывает finish_erase_or_pop( element )
```

<a id="sym-1666647"></a>

## boost::heap::fibonacci_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 408 · function

```
void boost::heap::fibonacci_heap::update(handle_type handle,const_reference v)
```

AST · строки 408–414

```
410 Если ( super_t::operator()( super_t::get_value( handle.node_->value ), v ) )
411   Вызывает increase( handle, v )
412 Иначе
413   Вызывает decrease( handle, v )
```

<a id="sym-1666648"></a>

## boost::heap::fibonacci_heap::update_lazy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 421 · function

```
void boost::heap::fibonacci_heap::update_lazy(handle_type handle,const_reference v)
```

AST · строки 421–425

```
423 Записывает в handle.node_->value значение super_t::make_node( v )
424 Вызывает update_lazy( handle )
```

<a id="sym-1666649"></a>

## boost::heap::fibonacci_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 434 · function

```
void boost::heap::fibonacci_heap::update(handle_type handle)
```

AST · строки 434–438

```
436 Вызывает update_lazy( handle )
437 Вызывает consolidate()
```

<a id="sym-1666650"></a>

## boost::heap::fibonacci_heap::update_lazy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 445 · function

```
void boost::heap::fibonacci_heap::update_lazy(handle_type handle)
```

AST · строки 445–458

```
447 Объявляет — node_pointer n = handle.node_;
448 Объявляет — node_pointer parent = n->get_parent();
450 Если ( parent )
451   Записывает в n->parent значение nullptr
452   Вызывает roots.splice( roots.begin(), parent->children, node_list_type::s_iterator_to( *n ) )
454 Вызывает add_children_to_root( n )
456 Если ( super_t::operator()( top_element->value, n->value ) )
457   Записывает в top_element значение n
```

<a id="sym-1666651"></a>

## boost::heap::fibonacci_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 468 · function

```
void boost::heap::fibonacci_heap::increase(handle_type handle,const_reference v)
```

AST · строки 468–472

```
470 Записывает в handle.node_->value значение super_t::make_node( v )
471 Вызывает increase( handle )
```

<a id="sym-1666652"></a>

## boost::heap::fibonacci_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 481 · function

```
void boost::heap::fibonacci_heap::increase(handle_type handle)
```

AST · строки 481–497

```
483 Объявляет — node_pointer n = handle.node_;
485 Если ( n->parent )
486   Если ( super_t::operator()( n->get_parent()->value, n->value ) )
487     Объявляет — node_pointer parent = n->get_parent();
488     Вызывает cut( n )
489     Вызывает cascading_cut( parent )
493 Если ( super_t::operator()( top_element->value, n->value ) )
494   Записывает в top_element значение n
495   Завершает вызов без значения
```

<a id="sym-1666653"></a>

## boost::heap::fibonacci_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 506 · function

```
void boost::heap::fibonacci_heap::decrease(handle_type handle,const_reference v)
```

AST · строки 506–510

```
508 Записывает в handle.node_->value значение super_t::make_node( v )
509 Вызывает decrease( handle )
```

<a id="sym-1666654"></a>

## boost::heap::fibonacci_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 520 · function

```
void boost::heap::fibonacci_heap::decrease(handle_type handle)
```

Передаёт управление update с аргументами  handle . Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает update( handle )
```

<a id="sym-1666655"></a>

## boost::heap::fibonacci_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 530 · function

```
void boost::heap::fibonacci_heap::erase(handle_type const & handle)
```

AST · строки 530–541

```
532 Объявляет — node_pointer element = handle.node_;
533 Объявляет — node_pointer parent = element->get_parent();
535 Если ( parent )
536   Вызывает parent->children.erase( node_list_type::s_iterator_to( *element ) )
537 Иначе
538   Вызывает roots.erase( node_list_type::s_iterator_to( *element ) )
540 Вызывает finish_erase_or_pop( element )
```

<a id="sym-1666656"></a>

## boost::heap::fibonacci_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 544 · function

```
iterator boost::heap::fibonacci_heap::begin(void) const
```

AST · строки 544–547

```
546 Возвращает iterator( roots.begin() )
```

<a id="sym-1666657"></a>

## boost::heap::fibonacci_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 550 · function

```
iterator boost::heap::fibonacci_heap::end(void) const
```

AST · строки 550–553

```
552 Возвращает iterator( roots.end() )
```

<a id="sym-1666658"></a>

## boost::heap::fibonacci_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 561 · function

```
ordered_iterator boost::heap::fibonacci_heap::ordered_begin(void) const
```

AST · строки 561–564

```
563 Возвращает ordered_iterator( roots.begin(), roots.end(), top_element, super_t::value_comp() )
```

<a id="sym-1666659"></a>

## boost::heap::fibonacci_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 571 · function

```
ordered_iterator boost::heap::fibonacci_heap::ordered_end(void) const
```

AST · строки 571–574

```
573 Возвращает ordered_iterator( nullptr, super_t::value_comp() )
```

<a id="sym-1666660"></a>

## boost::heap::fibonacci_heap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 582 · function

```
void boost::heap::fibonacci_heap::merge(fibonacci_heap & rhs)
```

AST · строки 582–596

```
584 Вызывает size_holder::add( rhs.get_size() )
586 Если ( !top_element || ( rhs.top_element && super_t::operator()( top_element->value, rhs.top_element->value ) ) )
587   Записывает в top_element значение rhs.top_element
589 Вызывает roots.splice( roots.end(), rhs.roots )
591 Записывает в rhs.top_element значение nullptr
592 Вызывает rhs.set_size( 0 )
594 Вызывает super_t::set_stability_count( ( std::max )( super_t::get_stability_count(), rhs.get_stability_count() ) )
595 Вызывает rhs.set_stability_count( 0 )
```

<a id="sym-1666661"></a>

## boost::heap::fibonacci_heap::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 599 · function

```
handle_type boost::heap::fibonacci_heap::s_handle_from_iterator(iterator const & it)
```

AST · строки 599–603

```
601 Объявляет — node* ptr = const_cast< node* >( it.get_node() );
602 Возвращает handle_type( ptr )
```

<a id="sym-1666662"></a>

## boost::heap::fibonacci_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 606 · function

```
value_compare const & boost::heap::fibonacci_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 606–609

```
608 Возвращает super_t::value_comp()
```

<a id="sym-1666663"></a>

## boost::heap::fibonacci_heap::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 613 · function

```
bool boost::heap::fibonacci_heap::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666664"></a>

## boost::heap::fibonacci_heap::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 620 · function

```
bool boost::heap::fibonacci_heap::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666665"></a>

## boost::heap::fibonacci_heap::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 627 · function

```
bool boost::heap::fibonacci_heap::operator >=(HeapType const & rhs) const
```

AST · строки 627–630

```
629 Возвращает !operator<( rhs )
```

<a id="sym-1666666"></a>

## boost::heap::fibonacci_heap::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 634 · function

```
bool boost::heap::fibonacci_heap::operator <=(HeapType const & rhs) const
```

AST · строки 634–637

```
636 Возвращает !operator>( rhs )
```

<a id="sym-1666667"></a>

## boost::heap::fibonacci_heap::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 641 · function

```
bool boost::heap::fibonacci_heap::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666668"></a>

## boost::heap::fibonacci_heap::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 648 · function

```
bool boost::heap::fibonacci_heap::operator !=(HeapType const & rhs) const
```

AST · строки 648–651

```
650 Возвращает !( *this == rhs )
```

<a id="sym-1666669"></a>

## boost::heap::fibonacci_heap::clone_forest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 655 · function

```
void boost::heap::fibonacci_heap::clone_forest(fibonacci_heap const & rhs)
```

AST · строки 655–663

```
657 Вызывает BOOST_HEAP_ASSERT( roots.empty() )
658 Операция — typedef typename node::template node_cloner< allocator_type > node_cloner;
659 Вызывает roots.clone_from( rhs.roots, node_cloner( *this, nullptr ), detail::nop_disposer() )
661 Записывает в top_element значение detail::find_max_child< node_list_type, node, internal_compare >( roots, super_t::get_internal_cmp() )
```

<a id="sym-1666670"></a>

## boost::heap::fibonacci_heap::cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 665 · function

```
void boost::heap::fibonacci_heap::cut(node_pointer n)
```

AST · строки 665–671

```
667 Объявляет — node_pointer parent = n->get_parent();
668 Вызывает roots.splice( roots.begin(), parent->children, node_list_type::s_iterator_to( *n ) )
669 Записывает в n->parent значение 0
670 Записывает в n->mark значение false
```

<a id="sym-1666671"></a>

## boost::heap::fibonacci_heap::cascading_cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 673 · function

```
void boost::heap::fibonacci_heap::cascading_cut(node_pointer n)
```

AST · строки 673–685

```
675 Объявляет — node_pointer parent = n->get_parent();
677 Если ( parent )
678   Если ( !parent->mark )
679     Записывает в parent->mark значение true
680   Иначе
681     Вызывает cut( n )
682     Вызывает cascading_cut( parent )
```

<a id="sym-1666672"></a>

## boost::heap::fibonacci_heap::add_children_to_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 687 · function

```
void boost::heap::fibonacci_heap::add_children_to_root(node_pointer n)
```

AST · строки 687–695

```
689 Цикл — for ( node_list_iterator it = n->children.begin(); it != n->children.end(); ++it )
690   Объявляет — node_pointer child = static_cast< node_pointer >( &*it );
691   Записывает в child->parent значение 0
694 Вызывает roots.splice( roots.end(), n->children )
```

<a id="sym-1666673"></a>

## boost::heap::fibonacci_heap::consolidate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 697 · function

```
void boost::heap::fibonacci_heap::consolidate(void)
```

AST · строки 697–739

```
699 Если ( roots.empty() )
700   Завершает вызов без значения
702 Объявляет — static const size_type max_log2 = sizeof( size_type ) * 8;
703 Объявляет — std::array< node_pointer, max_log2 > aux {};
705 Объявляет — node_list_iterator it = roots.begin();
706 Записывает в top_element значение static_cast< node_pointer >( &*it )
708 Тело цикла — do
709   Объявляет — node_pointer n = static_cast< node_pointer >( &*it );
710   Операция — ++it
711   Объявляет — size_type node_rank = n->child_count();
713   Если ( aux[ node_rank ] == nullptr )
714     Записывает в aux[ node_rank ] значение n
715   Иначе
716     Тело цикла — do
717       Объявляет — node_pointer other = aux[ node_rank ];
718       Если ( super_t::operator()( n->value, other->value ) )
719         Вызывает std::swap( n, other )
721       Если ( other->parent )
722         Вызывает n->children.splice( n->children.end(), other->parent->children, node_list_type::s_iterator_to( *other ) )
725       Иначе
726         Вызывает n->children.splice( n->children.end(), roots, node_list_type::s_iterator_to( *other ) )
728       Записывает в other->parent значение n
730       Записывает в aux[ node_rank ] значение nullptr
731       Записывает в node_rank значение n->child_count()
716     Условие продолжения — ( aux[ node_rank ] != nullptr )
733     Записывает в aux[ node_rank ] значение n
736   Если ( !super_t::operator()( n->value, top_element->value ) )
737     Записывает в top_element значение n
708 Условие продолжения — ( it != roots.end() )
```

<a id="sym-1666674"></a>

## boost::heap::fibonacci_heap::finish_erase_or_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/fibonacci_heap.hpp, строка 741 · function

```
void boost::heap::fibonacci_heap::finish_erase_or_pop(node_pointer erased_node)
```

AST · строки 741–754

```
743 Вызывает add_children_to_root( erased_node )
745 Вызывает erased_node->~node()
746 Объявляет — allocator_type& alloc = *this;
747 Вызывает alloc.deallocate( erased_node, 1 )
749 Вызывает size_holder::decrement()
750 Если ( !empty() )
751   Вызывает consolidate()
752 Иначе
753   Записывает в top_element значение nullptr
```

<a id="sym-1666675"></a>

## boost::heap::PriorityQueue::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_concepts.hpp, строка 28 · function

```
boost::heap::PriorityQueue::BOOST_CONCEPT_USAGE(PriorityQueue)
```

AST · строки 28–53

```
30 Вызывает BOOST_CONCEPT_ASSERT( (boost::Assignable< value_type >))
31 Вызывает BOOST_CONCEPT_ASSERT( (boost::Container< C >))
32 Вызывает BOOST_CONCEPT_ASSERT( (boost::EqualityComparable< C >))
33 Вызывает BOOST_CONCEPT_ASSERT( (boost::Comparable< C >))
35 Вызывает BOOST_CONCEPT_ASSERT( (boost::Const_BinaryPredicate< value_compare, value_type, value_type >))
37 Вызывает c.swap( c2 )
38 Вызывает c.clear()
39 Записывает в a значение c.get_allocator()
41 Объявляет — typename PriorityQueue::value_type v;
42 Вызывает c.push( v )
44 Записывает в v значение c.top()
45 Вызывает c.pop()
47 Записывает в cmp значение c.value_comp()
50 Записывает в has_ordered_iterators значение C::has_ordered_iterators
51 Записывает в is_mergable значение C::is_mergable
52 Записывает в is_stable значение C::is_stable
```

<a id="sym-1666676"></a>

## boost::heap::MergablePriorityQueue::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_concepts.hpp, строка 66 · function

```
boost::heap::MergablePriorityQueue::BOOST_CONCEPT_USAGE(MergablePriorityQueue)
```

AST · строки 66–70

```
68 Объявляет — C c, c2;
69 Вызывает c.merge( c2 )
```

<a id="sym-1666677"></a>

## boost::heap::MutablePriorityQueue::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_concepts.hpp, строка 79 · function

```
boost::heap::MutablePriorityQueue::BOOST_CONCEPT_USAGE(MutablePriorityQueue)
```

AST · строки 79–98

```
81 Вызывает BOOST_CONCEPT_ASSERT( (boost::Assignable< typename MutablePriorityQueue::handle_type >))
83 Объявляет — typename MutablePriorityQueue::value_type v;
84 Объявляет — typename MutablePriorityQueue::handle_type h = c.push( v );
85 Объявляет — typename MutablePriorityQueue::handle_type h2 = c.push( v );
86 Вызывает c.update( h, v )
87 Вызывает c.increase( h, v )
88 Вызывает c.decrease( h, v )
90 Вызывает c.update( h )
91 Вызывает c.increase( h )
92 Вызывает c.decrease( h )
94 Записывает в equal значение ( h == h2 )
95 Записывает в not_equal значение ( h != h2 )
97 Записывает в h2 значение h
```

<a id="sym-1666678"></a>

## boost::heap::detail::heap_merge_emulate::dummy_reserver::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 31 · function

```
void boost::heap::detail::heap_merge_emulate::dummy_reserver::reserve(Heap1 &,std::size_t)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1666679"></a>

## boost::heap::detail::heap_merge_emulate::reserver::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 37 · function

```
void boost::heap::detail::heap_merge_emulate::reserver::reserve(Heap1 & lhs,std::size_t required_size)
```

Передаёт управление lhs.reserve с аргументами  required_size . Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает lhs.reserve( required_size )
```

<a id="sym-1666680"></a>

## boost::heap::detail::heap_merge_emulate::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 45 · function

```
void boost::heap::detail::heap_merge_emulate::merge(Heap1 & lhs,Heap2 & rhs)
```

AST · строки 45–66

```
47 Если ( Heap1::constant_time_size && Heap2::constant_time_size )
48   Если ( Heap1::has_reserve )
49     Объявляет — std::size_t required_size = lhs.size() + rhs.size();
50     Вызывает space_reserver::reserve( lhs, required_size )
59 Цикл с условием — while ( !rhs.empty() )
60   Вызывает lhs.push( rhs.top() )
61   Вызывает rhs.pop()
64 Вызывает lhs.set_stability_count( ( std::max )( lhs.get_stability_count(), rhs.get_stability_count() ) )
65 Вызывает rhs.set_stability_count( 0 )
```

<a id="sym-1666681"></a>

## boost::heap::detail::heap_merge_same_mergable::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 73 · function

```
void boost::heap::detail::heap_merge_same_mergable::merge(Heap & lhs,Heap & rhs)
```

Передаёт управление lhs.merge с аргументами  rhs . Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает lhs.merge( rhs )
```

<a id="sym-1666682"></a>

## boost::heap::detail::heap_merge_same::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 88 · function

```
void boost::heap::detail::heap_merge_same::merge(Heap & lhs,Heap & rhs)
```

Передаёт управление heap_merger::merge с аргументами  lhs, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает heap_merger::merge( lhs, rhs )
```

<a id="sym-1666683"></a>

## boost::heap::heap_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/heap_merge.hpp, строка 103 · function

```
void boost::heap::heap_merge(Heap1 & lhs,Heap2 & rhs)
```

AST · строки 103–118

```
105 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap1 >))
106 Вызывает BOOST_CONCEPT_ASSERT( (boost::heap::PriorityQueue< Heap2 >))
109 Вызывает BOOST_STATIC_ASSERT( ( std::is_same< typename Heap1::value_compare, typename Heap2::value_compare >::value ) )
111 Объявляет — const bool same_heaps = std::is_same< Heap1, Heap2 >::value;
113 Операция — typedef typename std::conditional< same_heaps, detail::heap_merge_same< Heap1 >, detail::heap_merge_emulate< Heap1, Heap2 > >::type heap_merger;
117 Вызывает heap_merger::merge( lhs, rhs )
```

<a id="sym-1666684"></a>

## boost::heap::detail::make_pairing_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 62 · function

```
boost::heap::detail::make_pairing_heap_base::type::type(compare_argument const & arg)
```

AST · строки 62–64

```
62 Инициализирует — : base_type( arg )
64 Пустое тело функции.
```

<a id="sym-1666685"></a>

## boost::heap::detail::make_pairing_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 66 · function

```
boost::heap::detail::make_pairing_heap_base::type::type(allocator_type const & arg)
```

AST · строки 66–68

```
66 Инициализирует — : allocator_type( arg )
68 Пустое тело функции.
```

<a id="sym-1666686"></a>

## boost::heap::detail::make_pairing_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 70 · function

```
boost::heap::detail::make_pairing_heap_base::type::type(type const & rhs)
```

AST · строки 70–73

```
70 Инициализирует — : base_type( rhs ), allocator_type( rhs )
73 Пустое тело функции.
```

<a id="sym-1666687"></a>

## boost::heap::detail::make_pairing_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 75 · function

```
boost::heap::detail::make_pairing_heap_base::type::type(type && rhs)
```

AST · строки 75–78

```
75 Инициализирует — : base_type( std::move( static_cast< base_type& >( rhs ) ) ), allocator_type( std::move( static_cast< allocator_type& >( rhs ) ) )
78 Пустое тело функции.
```

<a id="sym-1666688"></a>

## boost::heap::detail::make_pairing_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 80 · function

```
type & boost::heap::detail::make_pairing_heap_base::type::operator =(type && rhs)
```

Границы Ctags · строки 80–85

```
82 Вызывает base_type::operator=( std::move( static_cast< base_type& >( rhs ) ) )
83 Вызывает allocator_type::operator=( std::move( static_cast< allocator_type& >( rhs ) ) )
84 Возвращает *this
```

<a id="sym-1666689"></a>

## boost::heap::detail::make_pairing_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 87 · function

```
type & boost::heap::detail::make_pairing_heap_base::type::operator =(type const & rhs)
```

Границы Ctags · строки 87–92

```
89 Вызывает base_type::operator=( static_cast< base_type const& >( rhs ) )
90 Вызывает allocator_type::operator=( static_cast< const allocator_type& >( rhs ) )
91 Возвращает *this
```

<a id="sym-1666690"></a>

## boost::heap::pairing_heap::pairing_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 227 · function

```
boost::heap::pairing_heap::pairing_heap(value_compare const & cmp=value_compare ())
```

AST · строки 227–230

```
227 Инициализирует — : super_t( cmp ), root( nullptr )
230 Пустое тело функции.
```

<a id="sym-1666691"></a>

## boost::heap::pairing_heap::pairing_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 233 · function

```
boost::heap::pairing_heap::pairing_heap(allocator_type const & alloc)
```

AST · строки 233–236

```
233 Инициализирует — : super_t( alloc ), root( nullptr )
236 Пустое тело функции.
```

<a id="sym-1666692"></a>

## boost::heap::pairing_heap::pairing_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 239 · function

```
boost::heap::pairing_heap::pairing_heap(pairing_heap const & rhs)
```

AST · строки 239–248

```
239 Инициализирует — : super_t( rhs ), root( nullptr )
243 Если ( rhs.empty() )
244   Завершает вызов без значения
246 Вызывает clone_tree( rhs )
247 Вызывает size_holder::set_size( rhs.get_size() )
```

<a id="sym-1666693"></a>

## boost::heap::pairing_heap::pairing_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 251 · function

```
boost::heap::pairing_heap::pairing_heap(pairing_heap && rhs)
```

AST · строки 251–256

```
251 Инициализирует — : super_t( std::move( rhs ) ), root( rhs.root )
255 Записывает в rhs.root значение nullptr
```

<a id="sym-1666694"></a>

## boost::heap::pairing_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 259 · function

```
pairing_heap & boost::heap::pairing_heap::operator =(pairing_heap && rhs)
```

Границы Ctags · строки 259–265

```
261 Вызывает super_t::operator=( std::move( rhs ) )
262 Записывает в root значение rhs.root
263 Записывает в rhs.root значение nullptr
264 Возвращает *this
```

<a id="sym-1666695"></a>

## boost::heap::pairing_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 268 · function

```
pairing_heap & boost::heap::pairing_heap::operator =(pairing_heap const & rhs)
```

Границы Ctags · строки 268–276

```
270 Вызывает clear()
271 Вызывает size_holder::set_size( rhs.get_size() )
272 Записывает в static_cast< super_t& >( *this ) значение rhs
274 Вызывает clone_tree( rhs )
275 Возвращает *this
```

<a id="sym-1666696"></a>

## boost::heap::pairing_heap::~pairing_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 278 · function

```
boost::heap::pairing_heap::~pairing_heap(void)
```

AST · строки 278–282

```
280 Цикл с условием — while ( !empty() )
281   Вызывает pop()
```

<a id="sym-1666697"></a>

## boost::heap::pairing_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 285 · function

```
bool boost::heap::pairing_heap::empty(void) const
```

Результат определяет оператор == для левого операнда root и правого операнда nullptr.

AST · строки 285–288

```
287 Возвращает root == nullptr
```

<a id="sym-1666698"></a>

## boost::heap::pairing_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 291 · function

```
size_type boost::heap::pairing_heap::size(void) const
```

AST · строки 291–300

```
293 Если ( constant_time_size )
294   Возвращает size_holder::get_size()
296 Если ( root == nullptr )
297   Возвращает 0
298 Иначе
299   Возвращает detail::count_nodes( root )
```

<a id="sym-1666699"></a>

## boost::heap::pairing_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 303 · function

```
size_type boost::heap::pairing_heap::max_size(void) const
```

AST · строки 303–307

```
305 Объявляет — const allocator_type& alloc = *this;
306 Возвращает boost::allocator_max_size( alloc )
```

<a id="sym-1666700"></a>

## boost::heap::pairing_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 310 · function

```
void boost::heap::pairing_heap::clear(void)
```

AST · строки 310–321

```
312 Если ( empty() )
313   Завершает вызов без значения
315 Вызывает root->template clear_subtree< allocator_type >( *this )
316 Вызывает root->~node()
317 Объявляет — allocator_type& alloc = *this;
318 Вызывает alloc.deallocate( root, 1 )
319 Записывает в root значение nullptr
320 Вызывает size_holder::set_size( 0 )
```

<a id="sym-1666701"></a>

## boost::heap::pairing_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 324 · function

```
allocator_type boost::heap::pairing_heap::get_allocator(void) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 324–327

```
326 Возвращает *this
```

<a id="sym-1666702"></a>

## boost::heap::pairing_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 330 · function

```
void boost::heap::pairing_heap::swap(pairing_heap & rhs)
```

AST · строки 330–334

```
332 Вызывает super_t::swap( rhs )
333 Вызывает std::swap( root, rhs.root )
```

<a id="sym-1666703"></a>

## boost::heap::pairing_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 338 · function

```
const_reference boost::heap::pairing_heap::top(void) const
```

AST · строки 338–343

```
340 Вызывает BOOST_ASSERT( !empty() )
342 Возвращает super_t::get_value( root->value )
```

<a id="sym-1666704"></a>

## boost::heap::pairing_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 355 · function

```
handle_type boost::heap::pairing_heap::push(value_type const & v)
```

AST · строки 355–364

```
357 Вызывает size_holder::increment()
359 Объявляет — allocator_type& alloc = *this;
360 Объявляет — node_pointer n = alloc.allocate( 1 );
361 Операция — new ( n ) node( super_t::make_node( v ) )
362 Вызывает merge_node( n )
363 Возвращает handle_type( n )
```

<a id="sym-1666705"></a>

## boost::heap::pairing_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 378 · function

```
handle_type boost::heap::pairing_heap::emplace(Args &&...args)
```

AST · строки 378–387

```
380 Вызывает size_holder::increment()
382 Объявляет — allocator_type& alloc = *this;
383 Объявляет — node_pointer n = alloc.allocate( 1 );
384 Операция — new ( n ) node( super_t::make_node( std::forward< Args >( args )... ) )
385 Вызывает merge_node( n )
386 Возвращает handle_type( n )
```

<a id="sym-1666706"></a>

## boost::heap::pairing_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 395 · function

```
void boost::heap::pairing_heap::pop(void)
```

AST · строки 395–400

```
397 Вызывает BOOST_ASSERT( !empty() )
399 Вызывает erase( handle_type( root ) )
```

<a id="sym-1666707"></a>

## boost::heap::pairing_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 412 · function

```
void boost::heap::pairing_heap::update(handle_type handle,const_reference v)
```

AST · строки 412–416

```
414 Записывает в handle.node_->value значение super_t::make_node( v )
415 Вызывает update( handle )
```

<a id="sym-1666708"></a>

## boost::heap::pairing_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 429 · function

```
void boost::heap::pairing_heap::update(handle_type handle)
```

AST · строки 429–439

```
431 Объявляет — node_pointer n = handle.node_;
433 Вызывает n->unlink()
434 Если ( !n->children.empty() )
435   Записывает в n значение merge_nodes( n, merge_node_list( n->children ) )
437 Если ( n != root )
438   Вызывает merge_node( n )
```

<a id="sym-1666709"></a>

## boost::heap::pairing_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 452 · function

```
void boost::heap::pairing_heap::increase(handle_type handle,const_reference v)
```

Передаёт управление update с аргументами  handle, v . Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает update( handle, v )
```

<a id="sym-1666710"></a>

## boost::heap::pairing_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 468 · function

```
void boost::heap::pairing_heap::increase(handle_type handle)
```

Передаёт управление update с аргументами  handle . Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает update( handle )
```

<a id="sym-1666711"></a>

## boost::heap::pairing_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 484 · function

```
void boost::heap::pairing_heap::decrease(handle_type handle,const_reference v)
```

Передаёт управление update с аргументами  handle, v . Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает update( handle, v )
```

<a id="sym-1666712"></a>

## boost::heap::pairing_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 501 · function

```
void boost::heap::pairing_heap::decrease(handle_type handle)
```

Передаёт управление update с аргументами  handle . Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает update( handle )
```

<a id="sym-1666713"></a>

## boost::heap::pairing_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 515 · function

```
void boost::heap::pairing_heap::erase(handle_type handle)
```

AST · строки 515–533

```
517 Объявляет — node_pointer n = handle.node_;
518 Если ( n != root )
519   Вызывает n->unlink()
520   Если ( !n->children.empty() )
521     Вызывает merge_node( merge_node_list( n->children ) )
522 Иначе
523   Если ( !n->children.empty() )
524     Записывает в root значение merge_node_list( n->children )
525   Иначе
526     Записывает в root значение nullptr
529 Вызывает size_holder::decrement()
530 Вызывает n->~node()
531 Объявляет — allocator_type& alloc = *this;
532 Вызывает alloc.deallocate( n, 1 )
```

<a id="sym-1666714"></a>

## boost::heap::pairing_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 536 · function

```
iterator boost::heap::pairing_heap::begin(void) const
```

AST · строки 536–539

```
538 Возвращает iterator( root, super_t::value_comp() )
```

<a id="sym-1666715"></a>

## boost::heap::pairing_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 542 · function

```
iterator boost::heap::pairing_heap::end(void) const
```

AST · строки 542–545

```
544 Возвращает iterator( super_t::value_comp() )
```

<a id="sym-1666716"></a>

## boost::heap::pairing_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 548 · function

```
ordered_iterator boost::heap::pairing_heap::ordered_begin(void) const
```

AST · строки 548–551

```
550 Возвращает ordered_iterator( root, super_t::value_comp() )
```

<a id="sym-1666717"></a>

## boost::heap::pairing_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 554 · function

```
ordered_iterator boost::heap::pairing_heap::ordered_end(void) const
```

AST · строки 554–557

```
556 Возвращает ordered_iterator( nullptr, super_t::value_comp() )
```

<a id="sym-1666718"></a>

## boost::heap::pairing_heap::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 561 · function

```
handle_type boost::heap::pairing_heap::s_handle_from_iterator(iterator const & it)
```

AST · строки 561–565

```
563 Объявляет — node* ptr = const_cast< node* >( it.get_node() );
564 Возвращает handle_type( ptr )
```

<a id="sym-1666719"></a>

## boost::heap::pairing_heap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 577 · function

```
void boost::heap::pairing_heap::merge(pairing_heap & rhs)
```

AST · строки 577–590

```
579 Если ( rhs.empty() )
580   Завершает вызов без значения
582 Вызывает merge_node( rhs.root )
584 Вызывает size_holder::add( rhs.get_size() )
585 Вызывает rhs.set_size( 0 )
586 Записывает в rhs.root значение nullptr
588 Вызывает super_t::set_stability_count( ( std::max )( super_t::get_stability_count(), rhs.get_stability_count() ) )
589 Вызывает rhs.set_stability_count( 0 )
```

<a id="sym-1666720"></a>

## boost::heap::pairing_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 593 · function

```
value_compare const & boost::heap::pairing_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 593–596

```
595 Возвращает super_t::value_comp()
```

<a id="sym-1666721"></a>

## boost::heap::pairing_heap::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 600 · function

```
bool boost::heap::pairing_heap::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666722"></a>

## boost::heap::pairing_heap::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 607 · function

```
bool boost::heap::pairing_heap::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666723"></a>

## boost::heap::pairing_heap::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 614 · function

```
bool boost::heap::pairing_heap::operator >=(HeapType const & rhs) const
```

AST · строки 614–617

```
616 Возвращает !operator<( rhs )
```

<a id="sym-1666724"></a>

## boost::heap::pairing_heap::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 621 · function

```
bool boost::heap::pairing_heap::operator <=(HeapType const & rhs) const
```

AST · строки 621–624

```
623 Возвращает !operator>( rhs )
```

<a id="sym-1666725"></a>

## boost::heap::pairing_heap::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 628 · function

```
bool boost::heap::pairing_heap::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666726"></a>

## boost::heap::pairing_heap::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 635 · function

```
bool boost::heap::pairing_heap::operator !=(HeapType const & rhs) const
```

AST · строки 635–638

```
637 Возвращает !( *this == rhs )
```

<a id="sym-1666727"></a>

## boost::heap::pairing_heap::clone_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 642 · function

```
void boost::heap::pairing_heap::clone_tree(pairing_heap const & rhs)
```

AST · строки 642–651

```
644 Вызывает BOOST_HEAP_ASSERT( root == nullptr )
645 Если ( rhs.empty() )
646   Завершает вызов без значения
648 Записывает в root значение allocator_type::allocate( 1 )
650 Операция — new ( root ) node( static_cast< node const& >( *rhs.root ), static_cast< allocator_type& >( *this ) )
```

<a id="sym-1666728"></a>

## boost::heap::pairing_heap::merge_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 653 · function

```
void boost::heap::pairing_heap::merge_node(node_pointer other)
```

AST · строки 653–660

```
655 Вызывает BOOST_HEAP_ASSERT( other )
656 Если ( root != nullptr )
657   Записывает в root значение merge_nodes( root, other )
658 Иначе
659   Записывает в root значение other
```

<a id="sym-1666729"></a>

## boost::heap::pairing_heap::merge_node_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 662 · function

```
node_pointer boost::heap::pairing_heap::merge_node_list(node_child_list & children)
```

AST · строки 662–678

```
664 Вызывает BOOST_HEAP_ASSERT( !children.empty() )
665 Объявляет — node_pointer merged = merge_first_pair( children );
666 Если ( children.empty() )
667   Возвращает merged
669 Объявляет — node_child_list node_list;
670 Вызывает node_list.push_back( *merged )
672 Тело цикла — do
673   Объявляет — node_pointer next_merged = merge_first_pair( children );
674   Вызывает node_list.push_back( *next_merged )
672 Условие продолжения — ( !children.empty() )
677 Возвращает merge_node_list( node_list )
```

<a id="sym-1666730"></a>

## boost::heap::pairing_heap::merge_first_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 680 · function

```
node_pointer boost::heap::pairing_heap::merge_first_pair(node_child_list & children)
```

AST · строки 680–692

```
682 Вызывает BOOST_HEAP_ASSERT( !children.empty() )
683 Объявляет — node_pointer first_child = static_cast< node_pointer >( &children.front() );
684 Вызывает children.pop_front()
685 Если ( children.empty() )
686   Возвращает first_child
688 Объявляет — node_pointer second_child = static_cast< node_pointer >( &children.front() );
689 Вызывает children.pop_front()
691 Возвращает merge_nodes( first_child, second_child )
```

<a id="sym-1666731"></a>

## boost::heap::pairing_heap::merge_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/pairing_heap.hpp, строка 694 · function

```
node_pointer boost::heap::pairing_heap::merge_nodes(node_pointer node1,node_pointer node2)
```

AST · строки 694–702

```
696 Если ( super_t::operator()( node1->value, node2->value ) )
697   Вызывает std::swap( node1, node2 )
699 Вызывает node2->unlink()
700 Вызывает node1->children.push_front( *node2 )
701 Возвращает node1
```

<a id="sym-1666732"></a>

## boost::heap::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 115 · function

```
boost::heap::priority_queue::priority_queue(value_compare const & cmp=value_compare ())
```

AST · строки 115–117

```
115 Инициализирует — : super_t( cmp )
117 Пустое тело функции.
```

<a id="sym-1666733"></a>

## boost::heap::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 125 · function

```
boost::heap::priority_queue::priority_queue(allocator_type const & alloc)
```

AST · строки 125–127

```
125 Инициализирует — : q_( alloc )
127 Пустое тело функции.
```

<a id="sym-1666734"></a>

## boost::heap::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 135 · function

```
boost::heap::priority_queue::priority_queue(priority_queue const & rhs)
```

AST · строки 135–138

```
135 Инициализирует — : super_t( rhs ), q_( rhs.q_ )
138 Пустое тело функции.
```

<a id="sym-1666735"></a>

## boost::heap::priority_queue::priority_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 146 · function

```
boost::heap::priority_queue::priority_queue(priority_queue && rhs)
```

AST · строки 146–149

```
146 Инициализирует — : super_t( std::move( rhs ) ), q_( std::move( rhs.q_ ) )
149 Пустое тело функции.
```

<a id="sym-1666736"></a>

## boost::heap::priority_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 157 · function

```
priority_queue & boost::heap::priority_queue::operator =(priority_queue && rhs)
```

Границы Ctags · строки 157–162

```
159 Вызывает super_t::operator=( std::move( rhs ) )
160 Записывает в q_ значение std::move( rhs.q_ )
161 Возвращает *this
```

<a id="sym-1666737"></a>

## boost::heap::priority_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 170 · function

```
priority_queue & boost::heap::priority_queue::operator =(priority_queue const & rhs)
```

Границы Ctags · строки 170–175

```
172 Записывает в static_cast< super_t& >( *this ) значение static_cast< super_t const& >( rhs )
173 Записывает в q_ значение rhs.q_
174 Возвращает *this
```

<a id="sym-1666738"></a>

## boost::heap::priority_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 183 · function

```
bool boost::heap::priority_queue::empty(void) const
```

Возвращает результат q_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает q_.empty()
```

<a id="sym-1666739"></a>

## boost::heap::priority_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 194 · function

```
size_type boost::heap::priority_queue::size(void) const
```

Возвращает результат q_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает q_.size()
```

<a id="sym-1666740"></a>

## boost::heap::priority_queue::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 205 · function

```
size_type boost::heap::priority_queue::max_size(void) const
```

Возвращает результат q_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает q_.max_size()
```

<a id="sym-1666741"></a>

## boost::heap::priority_queue::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 216 · function

```
void boost::heap::priority_queue::clear(void)
```

Передаёт управление q_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает q_.clear()
```

<a id="sym-1666742"></a>

## boost::heap::priority_queue::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 227 · function

```
allocator_type boost::heap::priority_queue::get_allocator(void) const
```

Возвращает результат q_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает q_.get_allocator()
```

<a id="sym-1666743"></a>

## boost::heap::priority_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 238 · function

```
const_reference boost::heap::priority_queue::top(void) const
```

AST · строки 238–242

```
240 Вызывает BOOST_ASSERT( !empty() )
241 Возвращает super_t::get_value( q_.front() )
```

<a id="sym-1666744"></a>

## boost::heap::priority_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 250 · function

```
void boost::heap::priority_queue::push(value_type const & v)
```

AST · строки 250–254

```
252 Вызывает q_.push_back( super_t::make_node( v ) )
253 Вызывает std::push_heap( q_.begin(), q_.end(), static_cast< super_t const& >( *this ) )
```

<a id="sym-1666745"></a>

## boost::heap::priority_queue::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 263 · function

```
void boost::heap::priority_queue::emplace(Args &&...args)
```

AST · строки 263–267

```
265 Вызывает q_.emplace_back( super_t::make_node( std::forward< Args >( args )... ) )
266 Вызывает std::push_heap( q_.begin(), q_.end(), static_cast< super_t const& >( *this ) )
```

<a id="sym-1666746"></a>

## boost::heap::priority_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 275 · function

```
void boost::heap::priority_queue::pop(void)
```

AST · строки 275–280

```
277 Вызывает BOOST_ASSERT( !empty() )
278 Вызывает std::pop_heap( q_.begin(), q_.end(), static_cast< super_t const& >( *this ) )
279 Вызывает q_.pop_back()
```

<a id="sym-1666747"></a>

## boost::heap::priority_queue::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 288 · function

```
void boost::heap::priority_queue::swap(priority_queue & rhs)
```

AST · строки 288–293

```
291 Вызывает super_t::swap( rhs )
292 Вызывает q_.swap( rhs.q_ )
```

<a id="sym-1666748"></a>

## boost::heap::priority_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 301 · function

```
iterator boost::heap::priority_queue::begin(void) const
```

AST · строки 301–304

```
303 Возвращает iterator( q_.begin() )
```

<a id="sym-1666749"></a>

## boost::heap::priority_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 312 · function

```
iterator boost::heap::priority_queue::end(void) const
```

AST · строки 312–315

```
314 Возвращает iterator( q_.end() )
```

<a id="sym-1666750"></a>

## boost::heap::priority_queue::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 325 · function

```
void boost::heap::priority_queue::reserve(size_type element_count)
```

Передаёт управление q_.reserve с аргументами  element_count . Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает q_.reserve( element_count )
```

<a id="sym-1666751"></a>

## boost::heap::priority_queue::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 334 · function

```
value_compare const & boost::heap::priority_queue::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–337

```
336 Возвращает super_t::value_comp()
```

<a id="sym-1666752"></a>

## boost::heap::priority_queue::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 346 · function

```
bool boost::heap::priority_queue::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666753"></a>

## boost::heap::priority_queue::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 358 · function

```
bool boost::heap::priority_queue::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666754"></a>

## boost::heap::priority_queue::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 370 · function

```
bool boost::heap::priority_queue::operator >=(HeapType const & rhs) const
```

AST · строки 370–373

```
372 Возвращает !operator<( rhs )
```

<a id="sym-1666755"></a>

## boost::heap::priority_queue::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 382 · function

```
bool boost::heap::priority_queue::operator <=(HeapType const & rhs) const
```

AST · строки 382–385

```
384 Возвращает !operator>( rhs )
```

<a id="sym-1666756"></a>

## boost::heap::priority_queue::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 394 · function

```
bool boost::heap::priority_queue::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666757"></a>

## boost::heap::priority_queue::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/priority_queue.hpp, строка 406 · function

```
bool boost::heap::priority_queue::operator !=(HeapType const & rhs) const
```

AST · строки 406–409

```
408 Возвращает !( *this == rhs )
```

<a id="sym-1666758"></a>

## boost::heap::detail::parent_holder::parent_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 42 · function

```
boost::heap::detail::parent_holder::parent_holder(void)
```

AST · строки 42–44

```
42 Инициализирует — : parent_( nullptr )
44 Пустое тело функции.
```

<a id="sym-1666759"></a>

## boost::heap::detail::parent_holder::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 46 · function

```
void boost::heap::detail::parent_holder::set_parent(node_pointer parent)
```

AST · строки 46–50

```
48 Вызывает BOOST_HEAP_ASSERT( static_cast< node_pointer >( this ) != parent )
49 Записывает в parent_ значение parent
```

<a id="sym-1666760"></a>

## boost::heap::detail::parent_holder::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 52 · function

```
node_pointer boost::heap::detail::parent_holder::get_parent(void) const
```

AST · строки 52–55

```
54 Возвращает parent_
```

<a id="sym-1666761"></a>

## boost::heap::detail::parent_holder::set_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 63 · function

```
void boost::heap::detail::parent_holder::set_parent(node_pointer)
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1666762"></a>

## boost::heap::detail::parent_holder::get_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 66 · function

```
node_pointer boost::heap::detail::parent_holder::get_parent(void) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–69

```
68 Возвращает nullptr
```

<a id="sym-1666763"></a>

## boost::heap::detail::skew_heap_node::skew_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 82 · function

```
boost::heap::detail::skew_heap_node::skew_heap_node(value_type const & v)
```

AST · строки 82–86

```
82 Инициализирует — : value( v )
85 Вызывает children.fill( 0 )
```

<a id="sym-1666764"></a>

## boost::heap::detail::skew_heap_node::skew_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 88 · function

```
boost::heap::detail::skew_heap_node::skew_heap_node(value_type && v)
```

AST · строки 88–92

```
88 Инициализирует — : value( v )
91 Вызывает children.fill( 0 )
```

<a id="sym-1666765"></a>

## boost::heap::detail::skew_heap_node::skew_heap_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 95 · function

```
boost::heap::detail::skew_heap_node::skew_heap_node(skew_heap_node const & rhs,Alloc & allocator,skew_heap_node * parent)
```

AST · строки 95–102

```
95 Инициализирует — : value( rhs.value )
98 Вызывает super_t::set_parent( parent )
99 Объявляет — node_cloner< skew_heap_node, skew_heap_node, Alloc > cloner( allocator );
100 Вызывает clone_child( 0, rhs, cloner )
101 Вызывает clone_child( 1, rhs, cloner )
```

<a id="sym-1666766"></a>

## boost::heap::detail::skew_heap_node::clone_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 105 · function

```
void boost::heap::detail::skew_heap_node::clone_child(int index,skew_heap_node const & rhs,Cloner & cloner)
```

AST · строки 105–111

```
107 Если ( rhs.children[ index ] )
108   Записывает в children[ index ] значение cloner( *rhs.children[ index ], this )
109 Иначе
110   Записывает в children[ index ] значение nullptr
```

<a id="sym-1666767"></a>

## boost::heap::detail::skew_heap_node::clear_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 114 · function

```
void boost::heap::detail::skew_heap_node::clear_subtree(Alloc & alloc)
```

AST · строки 114–119

```
116 Объявляет — node_disposer< skew_heap_node, skew_heap_node, Alloc > disposer( alloc );
117 Вызывает dispose_child( children[ 0 ], disposer )
118 Вызывает dispose_child( children[ 1 ], disposer )
```

<a id="sym-1666768"></a>

## boost::heap::detail::skew_heap_node::dispose_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 122 · function

```
void boost::heap::detail::skew_heap_node::dispose_child(skew_heap_node * node,Disposer & disposer)
```

AST · строки 122–126

```
124 Если ( node )
125   Вызывает disposer( node )
```

<a id="sym-1666769"></a>

## boost::heap::detail::skew_heap_node::count_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 128 · function

```
std::size_t boost::heap::detail::skew_heap_node::count_children(void) const
```

AST · строки 128–137

```
130 Объявляет — size_t ret = 1;
131 Если ( children[ 0 ] )
132   Обновляет ret операцией += с children[ 0 ]->count_children()
133 Если ( children[ 1 ] )
134   Обновляет ret операцией += с children[ 1 ]->count_children()
136 Возвращает ret
```

<a id="sym-1666770"></a>

## boost::heap::detail::skew_heap_node::is_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 140 · function

```
bool boost::heap::detail::skew_heap_node::is_heap(typename HeapBase::value_compare const & cmp) const
```

AST · строки 140–156

```
142 Цикл — for ( const_child_iterator it = children.begin(); it != children.end(); ++it )
143   Объявляет — const skew_heap_node* child = *it;
145   Если ( child == nullptr )
146     Переходит к следующей итерации — continue;
148   Если ( store_parent_pointer )
149     Вызывает BOOST_HEAP_ASSERT( child->get_parent() == this )
151   Если ( cmp( HeapBase::get_value( value ), HeapBase::get_value( child->value ) ) || !child->is_heap< HeapBase >( cmp ) )
153     Возвращает false
155 Возвращает true
```

<a id="sym-1666771"></a>

## boost::heap::detail::make_skew_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 192 · function

```
boost::heap::detail::make_skew_heap_base::type::type(compare_argument const & arg)
```

AST · строки 192–194

```
192 Инициализирует — : base_type( arg )
194 Пустое тело функции.
```

<a id="sym-1666772"></a>

## boost::heap::detail::make_skew_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 196 · function

```
boost::heap::detail::make_skew_heap_base::type::type(allocator_type const & arg)
```

AST · строки 196–198

```
196 Инициализирует — : allocator_type( arg )
198 Пустое тело функции.
```

<a id="sym-1666773"></a>

## boost::heap::detail::make_skew_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 200 · function

```
boost::heap::detail::make_skew_heap_base::type::type(type && rhs)
```

AST · строки 200–203

```
200 Инициализирует — : base_type( std::move( static_cast< base_type& >( rhs ) ) ), allocator_type( std::move( static_cast< allocator_type& >( rhs ) ) )
203 Пустое тело функции.
```

<a id="sym-1666774"></a>

## boost::heap::detail::make_skew_heap_base::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 205 · function

```
boost::heap::detail::make_skew_heap_base::type::type(type const & rhs)
```

AST · строки 205–208

```
205 Инициализирует — : base_type( rhs ), allocator_type( rhs )
208 Пустое тело функции.
```

<a id="sym-1666775"></a>

## boost::heap::detail::make_skew_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 210 · function

```
type & boost::heap::detail::make_skew_heap_base::type::operator =(type && rhs)
```

Границы Ctags · строки 210–215

```
212 Вызывает base_type::operator=( std::move( static_cast< base_type& >( rhs ) ) )
213 Вызывает allocator_type::operator=( std::move( static_cast< allocator_type& >( rhs ) ) )
214 Возвращает *this
```

<a id="sym-1666776"></a>

## boost::heap::detail::make_skew_heap_base::type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 217 · function

```
type & boost::heap::detail::make_skew_heap_base::type::operator =(type const & rhs)
```

Границы Ctags · строки 217–222

```
219 Вызывает base_type::operator=( static_cast< base_type const& >( rhs ) )
220 Вызывает allocator_type::operator=( static_cast< allocator_type const& >( rhs ) )
221 Возвращает *this
```

<a id="sym-1666777"></a>

## boost::heap::skew_heap::skew_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 348 · function

```
boost::heap::skew_heap::skew_heap(value_compare const & cmp=value_compare ())
```

AST · строки 348–351

```
348 Инициализирует — : super_t( cmp ), root( nullptr )
351 Пустое тело функции.
```

<a id="sym-1666778"></a>

## boost::heap::skew_heap::skew_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 354 · function

```
boost::heap::skew_heap::skew_heap(allocator_type const & alloc)
```

AST · строки 354–357

```
354 Инициализирует — : super_t( alloc ), root( 0 )
357 Пустое тело функции.
```

<a id="sym-1666779"></a>

## boost::heap::skew_heap::skew_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 360 · function

```
boost::heap::skew_heap::skew_heap(skew_heap const & rhs)
```

AST · строки 360–369

```
360 Инициализирует — : super_t( rhs ), root( 0 )
364 Если ( rhs.empty() )
365   Завершает вызов без значения
367 Вызывает clone_tree( rhs )
368 Вызывает size_holder::set_size( rhs.get_size() )
```

<a id="sym-1666780"></a>

## boost::heap::skew_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 372 · function

```
skew_heap & boost::heap::skew_heap::operator =(skew_heap const & rhs)
```

Границы Ctags · строки 372–380

```
374 Вызывает clear()
375 Вызывает size_holder::set_size( rhs.get_size() )
376 Записывает в static_cast< super_t& >( *this ) значение rhs
378 Вызывает clone_tree( rhs )
379 Возвращает *this
```

<a id="sym-1666781"></a>

## boost::heap::skew_heap::skew_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 383 · function

```
boost::heap::skew_heap::skew_heap(skew_heap && rhs)
```

AST · строки 383–388

```
383 Инициализирует — : super_t( std::move( rhs ) ), root( rhs.root )
387 Записывает в rhs.root значение nullptr
```

<a id="sym-1666782"></a>

## boost::heap::skew_heap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 391 · function

```
skew_heap & boost::heap::skew_heap::operator =(skew_heap && rhs)
```

Границы Ctags · строки 391–397

```
393 Вызывает super_t::operator=( std::move( rhs ) )
394 Записывает в root значение rhs.root
395 Записывает в rhs.root значение nullptr
396 Возвращает *this
```

<a id="sym-1666783"></a>

## boost::heap::skew_heap::~skew_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 399 · function

```
boost::heap::skew_heap::~skew_heap(void)
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает clear()
```

<a id="sym-1666784"></a>

## boost::heap::skew_heap::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 410 · function

```
std::conditional<is_mutable,handle_type,void>::type boost::heap::skew_heap::push(value_type const & v)
```

AST · строки 410–414

```
412 Операция — typedef typename std::conditional< is_mutable, push_handle, push_void >::type push_helper;
413 Возвращает push_helper::push( this, v )
```

<a id="sym-1666785"></a>

## boost::heap::skew_heap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 423 · function

```
std::conditional<is_mutable,handle_type,void>::type boost::heap::skew_heap::emplace(Args &&...args)
```

AST · строки 423–427

```
425 Операция — typedef typename std::conditional< is_mutable, push_handle, push_void >::type push_helper;
426 Возвращает push_helper::emplace( this, std::forward< Args >( args )... )
```

<a id="sym-1666786"></a>

## boost::heap::skew_heap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 430 · function

```
bool boost::heap::skew_heap::empty(void) const
```

Результат определяет оператор == для левого операнда root и правого операнда nullptr.

AST · строки 430–433

```
432 Возвращает root == nullptr
```

<a id="sym-1666787"></a>

## boost::heap::skew_heap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 436 · function

```
size_type boost::heap::skew_heap::size(void) const
```

AST · строки 436–445

```
438 Если ( constant_time_size )
439   Возвращает size_holder::get_size()
441 Если ( root == nullptr )
442   Возвращает 0
443 Иначе
444   Возвращает root->count_children()
```

<a id="sym-1666788"></a>

## boost::heap::skew_heap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 448 · function

```
size_type boost::heap::skew_heap::max_size(void) const
```

AST · строки 448–452

```
450 Объявляет — const allocator_type& alloc = *this;
451 Возвращает boost::allocator_max_size( alloc )
```

<a id="sym-1666789"></a>

## boost::heap::skew_heap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 455 · function

```
void boost::heap::skew_heap::clear(void)
```

AST · строки 455–466

```
457 Если ( empty() )
458   Завершает вызов без значения
460 Вызывает root->template clear_subtree< allocator_type >( *this )
461 Вызывает root->~node()
462 Объявляет — allocator_type& alloc = *this;
463 Вызывает alloc.deallocate( root, 1 )
464 Записывает в root значение nullptr
465 Вызывает size_holder::set_size( 0 )
```

<a id="sym-1666790"></a>

## boost::heap::skew_heap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 469 · function

```
allocator_type boost::heap::skew_heap::get_allocator(void) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 469–472

```
471 Возвращает *this
```

<a id="sym-1666791"></a>

## boost::heap::skew_heap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 475 · function

```
void boost::heap::skew_heap::swap(skew_heap & rhs)
```

AST · строки 475–479

```
477 Вызывает super_t::swap( rhs )
478 Вызывает std::swap( root, rhs.root )
```

<a id="sym-1666792"></a>

## boost::heap::skew_heap::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 482 · function

```
const_reference boost::heap::skew_heap::top(void) const
```

AST · строки 482–487

```
484 Вызывает BOOST_ASSERT( !empty() )
486 Возвращает super_t::get_value( root->value )
```

<a id="sym-1666793"></a>

## boost::heap::skew_heap::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 495 · function

```
void boost::heap::skew_heap::pop(void)
```

AST · строки 495–513

```
497 Вызывает BOOST_ASSERT( !empty() )
499 Объявляет — node_pointer top = root;
501 Записывает в root значение merge_children( root )
502 Вызывает size_holder::decrement()
504 Если ( root )
505   Вызывает BOOST_HEAP_ASSERT( root->get_parent() == nullptr )
506 Иначе
507   Вызывает BOOST_HEAP_ASSERT( size_holder::get_size() == 0 )
509 Вызывает top->~node()
510 Объявляет — allocator_type& alloc = *this;
511 Вызывает alloc.deallocate( top, 1 )
512 Вызывает sanity_check()
```

<a id="sym-1666794"></a>

## boost::heap::skew_heap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 516 · function

```
iterator boost::heap::skew_heap::begin(void) const
```

AST · строки 516–519

```
518 Возвращает iterator( root, super_t::value_comp() )
```

<a id="sym-1666795"></a>

## boost::heap::skew_heap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 522 · function

```
iterator boost::heap::skew_heap::end(void) const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает iterator()
```

<a id="sym-1666796"></a>

## boost::heap::skew_heap::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 528 · function

```
ordered_iterator boost::heap::skew_heap::ordered_begin(void) const
```

AST · строки 528–531

```
530 Возвращает ordered_iterator( root, super_t::value_comp() )
```

<a id="sym-1666797"></a>

## boost::heap::skew_heap::ordered_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 534 · function

```
ordered_iterator boost::heap::skew_heap::ordered_end(void) const
```

AST · строки 534–537

```
536 Возвращает ordered_iterator( 0, super_t::value_comp() )
```

<a id="sym-1666798"></a>

## boost::heap::skew_heap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 545 · function

```
void boost::heap::skew_heap::merge(skew_heap & rhs)
```

AST · строки 545–559

```
547 Если ( rhs.empty() )
548   Завершает вызов без значения
550 Вызывает merge_node( rhs.root )
552 Вызывает size_holder::add( rhs.get_size() )
553 Вызывает rhs.set_size( 0 )
554 Записывает в rhs.root значение nullptr
555 Вызывает sanity_check()
557 Вызывает super_t::set_stability_count( ( std::max )( super_t::get_stability_count(), rhs.get_stability_count() ) )
558 Вызывает rhs.set_stability_count( 0 )
```

<a id="sym-1666799"></a>

## boost::heap::skew_heap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 562 · function

```
value_compare const & boost::heap::skew_heap::value_comp(void) const
```

Возвращает результат super_t::value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–565

```
564 Возвращает super_t::value_comp()
```

<a id="sym-1666800"></a>

## boost::heap::skew_heap::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 569 · function

```
bool boost::heap::skew_heap::operator <(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает detail::heap_compare( *this, rhs )
```

<a id="sym-1666801"></a>

## boost::heap::skew_heap::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 576 · function

```
bool boost::heap::skew_heap::operator >(HeapType const & rhs) const
```

Возвращает результат detail::heap_compare с аргументами  rhs, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает detail::heap_compare( rhs, *this )
```

<a id="sym-1666802"></a>

## boost::heap::skew_heap::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 583 · function

```
bool boost::heap::skew_heap::operator >=(HeapType const & rhs) const
```

AST · строки 583–586

```
585 Возвращает !operator<( rhs )
```

<a id="sym-1666803"></a>

## boost::heap::skew_heap::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 590 · function

```
bool boost::heap::skew_heap::operator <=(HeapType const & rhs) const
```

AST · строки 590–593

```
592 Возвращает !operator>( rhs )
```

<a id="sym-1666804"></a>

## boost::heap::skew_heap::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 597 · function

```
bool boost::heap::skew_heap::operator ==(HeapType const & rhs) const
```

Возвращает результат detail::heap_equality с аргументами  *this, rhs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает detail::heap_equality( *this, rhs )
```

<a id="sym-1666805"></a>

## boost::heap::skew_heap::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 604 · function

```
bool boost::heap::skew_heap::operator !=(HeapType const & rhs) const
```

AST · строки 604–607

```
606 Возвращает !( *this == rhs )
```

<a id="sym-1666806"></a>

## boost::heap::skew_heap::s_handle_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 611 · function

```
handle_type boost::heap::skew_heap::s_handle_from_iterator(iterator const & it)
```

AST · строки 611–615

```
613 Объявляет — node* ptr = const_cast< node* >( it.get_node() );
614 Возвращает handle_type( ptr )
```

<a id="sym-1666807"></a>

## boost::heap::skew_heap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 622 · function

```
void boost::heap::skew_heap::erase(handle_type object)
```

AST · строки 622–634

```
624 Вызывает BOOST_STATIC_ASSERT( is_mutable )
625 Объявляет — node_pointer this_node = object.node_;
627 Вызывает unlink_node( this_node )
628 Вызывает size_holder::decrement()
630 Вызывает sanity_check()
631 Вызывает this_node->~node()
632 Объявляет — allocator_type& alloc = *this;
633 Вызывает alloc.deallocate( this_node, 1 )
```

<a id="sym-1666808"></a>

## boost::heap::skew_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 642 · function

```
void boost::heap::skew_heap::update(handle_type handle,const_reference v)
```

AST · строки 642–649

```
644 Вызывает BOOST_STATIC_ASSERT( is_mutable )
645 Если ( super_t::operator()( super_t::get_value( handle.node_->value ), v ) )
646   Вызывает increase( handle, v )
647 Иначе
648   Вызывает decrease( handle, v )
```

<a id="sym-1666809"></a>

## boost::heap::skew_heap::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 658 · function

```
void boost::heap::skew_heap::update(handle_type handle)
```

AST · строки 658–671

```
660 Вызывает BOOST_STATIC_ASSERT( is_mutable )
661 Объявляет — node_pointer this_node = handle.node_;
663 Если ( this_node->get_parent() )
664   Если ( super_t::operator()( super_t::get_value( this_node->get_parent()->value ), super_t::get_value( this_node->value ) ) )
666     Вызывает increase( handle )
667   Иначе
668     Вызывает decrease( handle )
669 Иначе
670   Вызывает decrease( handle )
```

<a id="sym-1666810"></a>

## boost::heap::skew_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 680 · function

```
void boost::heap::skew_heap::increase(handle_type handle,const_reference v)
```

AST · строки 680–685

```
682 Вызывает BOOST_STATIC_ASSERT( is_mutable )
683 Записывает в handle.node_->value значение super_t::make_node( v )
684 Вызывает increase( handle )
```

<a id="sym-1666811"></a>

## boost::heap::skew_heap::increase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 694 · function

```
void boost::heap::skew_heap::increase(handle_type handle)
```

AST · строки 694–711

```
696 Вызывает BOOST_STATIC_ASSERT( is_mutable )
697 Объявляет — node_pointer this_node = handle.node_;
699 Если ( this_node == root )
700   Завершает вызов без значения
702 Объявляет — node_pointer parent = this_node->get_parent();
704 Если ( this_node == parent->children[ 0 ] )
705   Записывает в parent->children[ 0 ] значение nullptr
706 Иначе
707   Записывает в parent->children[ 1 ] значение nullptr
709 Вызывает this_node->set_parent( nullptr )
710 Вызывает merge_node( this_node )
```

<a id="sym-1666812"></a>

## boost::heap::skew_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 720 · function

```
void boost::heap::skew_heap::decrease(handle_type handle,const_reference v)
```

AST · строки 720–725

```
722 Вызывает BOOST_STATIC_ASSERT( is_mutable )
723 Записывает в handle.node_->value значение super_t::make_node( v )
724 Вызывает decrease( handle )
```

<a id="sym-1666813"></a>

## boost::heap::skew_heap::decrease

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 735 · function

```
void boost::heap::skew_heap::decrease(handle_type handle)
```

AST · строки 735–744

```
737 Вызывает BOOST_STATIC_ASSERT( is_mutable )
738 Объявляет — node_pointer this_node = handle.node_;
740 Вызывает unlink_node( this_node )
741 Вызывает this_node->children.fill( 0 )
742 Вызывает this_node->set_parent( nullptr )
743 Вызывает merge_node( this_node )
```

<a id="sym-1666814"></a>

## boost::heap::skew_heap::push_void::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 750 · function

```
void boost::heap::skew_heap::push_void::push(skew_heap * self,const_reference v)
```

Передаёт управление self->push_internal с аргументами  v . Сам вызов записан как отдельная инструкция.

AST · строки 750–753

```
752 Вызывает self->push_internal( v )
```

<a id="sym-1666815"></a>

## boost::heap::skew_heap::push_void::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 756 · function

```
void boost::heap::skew_heap::push_void::emplace(skew_heap * self,Args &&...args)
```

AST · строки 756–759

```
758 Вызывает self->emplace_internal( std::forward< Args >( args )... )
```

<a id="sym-1666816"></a>

## boost::heap::skew_heap::push_handle::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 764 · function

```
handle_type boost::heap::skew_heap::push_handle::push(skew_heap * self,const_reference v)
```

AST · строки 764–767

```
766 Возвращает handle_type( self->push_internal( v ) )
```

<a id="sym-1666817"></a>

## boost::heap::skew_heap::push_handle::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 770 · function

```
handle_type boost::heap::skew_heap::push_handle::emplace(skew_heap * self,Args &&...args)
```

AST · строки 770–773

```
772 Возвращает handle_type( self->emplace_internal( std::forward< Args >( args )... ) )
```

<a id="sym-1666818"></a>

## boost::heap::skew_heap::push_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 776 · function

```
node_pointer boost::heap::skew_heap::push_internal(const_reference v)
```

AST · строки 776–785

```
778 Вызывает size_holder::increment()
780 Объявляет — allocator_type& alloc = *this;
781 Объявляет — node_pointer n = alloc.allocate( 1 );
782 Операция — new ( n ) node( super_t::make_node( v ) )
783 Вызывает merge_node( n )
784 Возвращает n
```

<a id="sym-1666819"></a>

## boost::heap::skew_heap::emplace_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 788 · function

```
node_pointer boost::heap::skew_heap::emplace_internal(Args &&...args)
```

AST · строки 788–797

```
790 Вызывает size_holder::increment()
792 Объявляет — allocator_type& alloc = *this;
793 Объявляет — node_pointer n = alloc.allocate( 1 );
794 Операция — new ( n ) node( super_t::make_node( std::forward< Args >( args )... ) )
795 Вызывает merge_node( n )
796 Возвращает n
```

<a id="sym-1666820"></a>

## boost::heap::skew_heap::unlink_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 799 · function

```
void boost::heap::skew_heap::unlink_node(node_pointer node)
```

AST · строки 799–811

```
801 Объявляет — node_pointer parent = node->get_parent();
802 Объявляет — node_pointer merged_children = merge_children( node );
804 Если ( parent )
805   Если ( node == parent->children[ 0 ] )
806     Записывает в parent->children[ 0 ] значение merged_children
807   Иначе
808     Записывает в parent->children[ 1 ] значение merged_children
809 Иначе
810   Записывает в root значение merged_children
```

<a id="sym-1666821"></a>

## boost::heap::skew_heap::clone_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 813 · function

```
void boost::heap::skew_heap::clone_tree(skew_heap const & rhs)
```

AST · строки 813–822

```
815 Вызывает BOOST_HEAP_ASSERT( root == nullptr )
816 Если ( rhs.empty() )
817   Завершает вызов без значения
819 Объявляет — allocator_type& alloc = *this;
820 Записывает в root значение alloc.allocate( 1 )
821 Операция — new ( root ) node( *rhs.root, alloc, nullptr )
```

<a id="sym-1666822"></a>

## boost::heap::skew_heap::merge_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 824 · function

```
void boost::heap::skew_heap::merge_node(node_pointer other)
```

AST · строки 824–831

```
826 Вызывает BOOST_HEAP_ASSERT( other )
827 Если ( root != nullptr )
828   Записывает в root значение merge_nodes( root, other, nullptr )
829 Иначе
830   Записывает в root значение other
```

<a id="sym-1666823"></a>

## boost::heap::skew_heap::merge_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 833 · function

```
node_pointer boost::heap::skew_heap::merge_nodes(node_pointer node1,node_pointer node2,node_pointer new_parent)
```

AST · строки 833–847

```
835 Если ( node1 == nullptr )
836   Если ( node2 )
837     Вызывает node2->set_parent( new_parent )
838   Возвращает node2
840 Если ( node2 == nullptr )
841   Вызывает node1->set_parent( new_parent )
842   Возвращает node1
845 Объявляет — node_pointer merged = merge_nodes_recursive( node1, node2, new_parent );
846 Возвращает merged
```

<a id="sym-1666824"></a>

## boost::heap::skew_heap::merge_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 849 · function

```
node_pointer boost::heap::skew_heap::merge_children(node_pointer node)
```

AST · строки 849–855

```
851 Объявляет — node_pointer parent = node->get_parent();
852 Объявляет — node_pointer merged_children = merge_nodes( node->children[ 0 ], node->children[ 1 ], parent );
854 Возвращает merged_children
```

<a id="sym-1666825"></a>

## boost::heap::skew_heap::merge_nodes_recursive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 857 · function

```
node_pointer boost::heap::skew_heap::merge_nodes_recursive(node_pointer node1,node_pointer node2,node_pointer new_parent)
```

AST · строки 857–878

```
859 Если ( super_t::operator()( node1->value, node2->value ) )
860   Вызывает std::swap( node1, node2 )
862 Объявляет — node* parent = node1;
863 Объявляет — node* child = node2;
865 Если ( parent->children[ 1 ] )
866   Объявляет — node* merged = merge_nodes( parent->children[ 1 ], child, parent );
867   Записывает в parent->children[ 1 ] значение merged
868   Вызывает merged->set_parent( parent )
869 Иначе
870   Записывает в parent->children[ 1 ] значение child
871   Вызывает child->set_parent( parent )
875 Вызывает std::swap( parent->children[ 0 ], parent->children[ 1 ] )
876 Вызывает parent->set_parent( new_parent )
877 Возвращает parent
```

<a id="sym-1666826"></a>

## boost::heap::skew_heap::sanity_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/heap/skew_heap.hpp, строка 880 · function

```
void boost::heap::skew_heap::sanity_check(void)
```

AST · строки 880–898

```
882 Ветка препроцессора — # ifdef BOOST_HEAP_SANITYCHECKS
883   Если ( root )
884     Вызывает BOOST_HEAP_ASSERT( root->template is_heap< super_t >( super_t::value_comp() ) )
886   Если ( constant_time_size )
887     Объявляет — size_type stored_size = size_holder::get_size();
889     Объявляет — size_type counted_size;
890     Если ( root == nullptr )
891       Записывает в counted_size значение 0
892     Иначе
893       Записывает в counted_size значение root->count_children()
895     Вызывает BOOST_HEAP_ASSERT( counted_size == stored_size )
```

<a id="sym-1666827"></a>

## boost::histogram::accumulators::count::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 50 · prototype

```
boost::histogram::accumulators::count::count()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666828"></a>

## boost::histogram::accumulators::count::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 53 · function

```
boost::histogram::accumulators::count::count(const_reference value)
```

AST · строки 53–53

```
53 Инициализирует — : value_{value}
53 Пустое тело функции.
```

<a id="sym-1666829"></a>

## boost::histogram::accumulators::count::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 57 · function

```
boost::histogram::accumulators::count::count(const count<T,B> & c)
```

AST · строки 57–57

```
57 Инициализирует — : count{c.value()}
57 Пустое тело функции.
```

<a id="sym-1666830"></a>

## boost::histogram::accumulators::count::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 60 · function

```
count & boost::histogram::accumulators::count::operator ++()
```

Границы Ctags · строки 60–63

```
61 Операция — ++value_
62 Возвращает *this
```

<a id="sym-1666831"></a>

## boost::histogram::accumulators::count::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 66 · function

```
count & boost::histogram::accumulators::count::operator +=(const_reference value)
```

Границы Ctags · строки 66–69

```
67 Обновляет value_ операцией += с value
68 Возвращает *this
```

<a id="sym-1666832"></a>

## boost::histogram::accumulators::count::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 72 · function

```
count & boost::histogram::accumulators::count::operator +=(const count & s)
```

Границы Ctags · строки 72–75

```
73 Обновляет value_ операцией += с s.value_
74 Возвращает *this
```

<a id="sym-1666833"></a>

## boost::histogram::accumulators::count::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 78 · function

```
count & boost::histogram::accumulators::count::operator *=(const_reference value)
```

Границы Ctags · строки 78–81

```
79 Обновляет value_ операцией *= с value
80 Возвращает *this
```

<a id="sym-1666834"></a>

## boost::histogram::accumulators::count::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 83 · function

```
bool boost::histogram::accumulators::count::operator ==(const count & rhs) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда rhs.value_.

AST · строки 83–83

```
83 Возвращает value_ == rhs.value_
```

<a id="sym-1666835"></a>

## boost::histogram::accumulators::count::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 85 · function

```
bool boost::histogram::accumulators::count::operator !=(const count & rhs) const
```

AST · строки 85–85

```
85 Возвращает !operator==(rhs)
```

<a id="sym-1666836"></a>

## boost::histogram::accumulators::count::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 88 · function

```
value_type boost::histogram::accumulators::count::value() const
```

AST · строки 88–88

```
88 Возвращает value_
```

<a id="sym-1666837"></a>

## boost::histogram::accumulators::count::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 91 · function

```
boost::histogram::accumulators::count::operator value_type() const
```

Границы Ctags · строки 91–91

```
91 Возвращает value_
```

<a id="sym-1666838"></a>

## boost::histogram::accumulators::count::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 94 · function

```
void boost::histogram::accumulators::count::serialize(Archive & ar,unsigned)
```

AST · строки 94–98

```
95 Объявляет — auto v = value();
96 Операция — ar& make_nvp("value", v)
97 Записывает в value_ значение v
```

<a id="sym-1666839"></a>

## boost::histogram::accumulators::count::thread_safe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 100 · function

```
bool boost::histogram::accumulators::count::thread_safe()
```

AST · строки 100–100

```
100 Возвращает ThreadSafe
```

<a id="sym-1666840"></a>

## boost::histogram::accumulators::count::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 104 · function

```
count & boost::histogram::accumulators::count::operator *=(const count & rhs)
```

Границы Ctags · строки 104–107

```
105 Обновляет value_ операцией *= с rhs.value_
106 Возвращает *this
```

<a id="sym-1666841"></a>

## boost::histogram::accumulators::count::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 109 · function

```
count boost::histogram::accumulators::count::operator *(const count & rhs) const
```

AST · строки 109–113

```
110 Объявляет — count x = *this;
111 Обновляет x операцией *= с rhs
112 Возвращает x
```

<a id="sym-1666842"></a>

## boost::histogram::accumulators::count::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 115 · function

```
count & boost::histogram::accumulators::count::operator /=(const count & rhs)
```

Границы Ctags · строки 115–118

```
116 Обновляет value_ операцией /= с rhs.value_
117 Возвращает *this
```

<a id="sym-1666843"></a>

## boost::histogram::accumulators::count::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 120 · function

```
count boost::histogram::accumulators::count::operator /(const count & rhs) const
```

AST · строки 120–124

```
121 Объявляет — count x = *this;
122 Обновляет x операцией /= с rhs
123 Возвращает x
```

<a id="sym-1666844"></a>

## boost::histogram::accumulators::count::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 126 · function

```
bool boost::histogram::accumulators::count::operator <(const count & rhs) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда rhs.value_.

AST · строки 126–126

```
126 Возвращает value_ < rhs.value_
```

<a id="sym-1666845"></a>

## boost::histogram::accumulators::count::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 128 · function

```
bool boost::histogram::accumulators::count::operator >(const count & rhs) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда rhs.value_.

AST · строки 128–128

```
128 Возвращает value_ > rhs.value_
```

<a id="sym-1666846"></a>

## boost::histogram::accumulators::count::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 130 · function

```
bool boost::histogram::accumulators::count::operator <=(const count & rhs) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда rhs.value_.

AST · строки 130–130

```
130 Возвращает value_ <= rhs.value_
```

<a id="sym-1666847"></a>

## boost::histogram::accumulators::count::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 132 · function

```
bool boost::histogram::accumulators::count::operator >=(const count & rhs) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда rhs.value_.

AST · строки 132–132

```
132 Возвращает value_ >= rhs.value_
```

<a id="sym-1666848"></a>

## boost::histogram::accumulators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 134 · function

```
bool boost::histogram::accumulators::operator ==(const_reference x,const count & rhs)
```

Результат определяет оператор == для левого операнда x и правого операнда rhs.value_.

AST · строки 134–136

```
135 Возвращает x == rhs.value_
```

<a id="sym-1666849"></a>

## boost::histogram::accumulators::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 138 · function

```
bool boost::histogram::accumulators::operator !=(const_reference x,const count & rhs)
```

Результат определяет оператор != для левого операнда x и правого операнда rhs.value_.

AST · строки 138–140

```
139 Возвращает x != rhs.value_
```

<a id="sym-1666850"></a>

## boost::histogram::accumulators::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 142 · function

```
bool boost::histogram::accumulators::operator <(const_reference x,const count & rhs)
```

Результат определяет оператор < для левого операнда x и правого операнда rhs.value_.

AST · строки 142–144

```
143 Возвращает x < rhs.value_
```

<a id="sym-1666851"></a>

## boost::histogram::accumulators::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 146 · function

```
bool boost::histogram::accumulators::operator >(const_reference x,const count & rhs)
```

Результат определяет оператор > для левого операнда x и правого операнда rhs.value_.

AST · строки 146–148

```
147 Возвращает x > rhs.value_
```

<a id="sym-1666852"></a>

## boost::histogram::accumulators::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 150 · function

```
bool boost::histogram::accumulators::operator <=(const_reference x,const count & rhs)
```

Результат определяет оператор <= для левого операнда x и правого операнда rhs.value_.

AST · строки 150–152

```
151 Возвращает x <= rhs.value_
```

<a id="sym-1666853"></a>

## boost::histogram::accumulators::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/count.hpp, строка 153 · function

```
bool boost::histogram::accumulators::operator >=(const_reference x,const count & rhs)
```

Результат определяет оператор >= для левого операнда x и правого операнда rhs.value_.

AST · строки 153–155

```
154 Возвращает x >= rhs.value_
```

<a id="sym-1666854"></a>

## boost::histogram::accumulators::fraction::fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 41 · prototype

```
boost::histogram::accumulators::fraction::fraction()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666855"></a>

## boost::histogram::accumulators::fraction::fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 44 · function

```
boost::histogram::accumulators::fraction::fraction(const_reference successes,const_reference failures)
```

AST · строки 44–45

```
45 Инициализирует — : succ_(successes), fail_(failures)
45 Пустое тело функции.
```

<a id="sym-1666856"></a>

## boost::histogram::accumulators::fraction::fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 49 · function

```
boost::histogram::accumulators::fraction::fraction(const fraction<T> & e)
```

AST · строки 49–51

```
50 Инициализирует — : fraction{static_cast<value_type>(e.successes()), static_cast<value_type>(e.failures())}
51 Пустое тело функции.
```

<a id="sym-1666857"></a>

## boost::histogram::accumulators::fraction::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 54 · function

```
void boost::histogram::accumulators::fraction::operator ()(bool x)
```

AST · строки 54–59

```
55 Если (x)
56   Операция — ++succ_
57 Иначе
58   Операция — ++fail_
```

<a id="sym-1666858"></a>

## boost::histogram::accumulators::fraction::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 62 · function

```
fraction & boost::histogram::accumulators::fraction::operator +=(const fraction & rhs)
```

Границы Ctags · строки 62–66

```
63 Обновляет succ_ операцией += с rhs.succ_
64 Обновляет fail_ операцией += с rhs.fail_
65 Возвращает *this
```

<a id="sym-1666859"></a>

## boost::histogram::accumulators::fraction::successes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 69 · function

```
const_reference boost::histogram::accumulators::fraction::successes() const
```

AST · строки 69–69

```
69 Возвращает succ_
```

<a id="sym-1666860"></a>

## boost::histogram::accumulators::fraction::failures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 72 · function

```
const_reference boost::histogram::accumulators::fraction::failures() const
```

AST · строки 72–72

```
72 Возвращает fail_
```

<a id="sym-1666861"></a>

## boost::histogram::accumulators::fraction::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 75 · function

```
value_type boost::histogram::accumulators::fraction::count() const
```

AST · строки 75–75

```
75 Возвращает succ_ + fail_
```

<a id="sym-1666862"></a>

## boost::histogram::accumulators::fraction::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 78 · function

```
real_type boost::histogram::accumulators::fraction::value() const
```

AST · строки 78–78

```
78 Возвращает static_cast<real_type>(succ_) / count()
```

<a id="sym-1666863"></a>

## boost::histogram::accumulators::fraction::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 81 · function

```
real_type boost::histogram::accumulators::fraction::variance() const
```

AST · строки 81–88

```
86 Объявляет — const real_type p = value();
87 Возвращает p * (1 - p) / count()
```

<a id="sym-1666864"></a>

## boost::histogram::accumulators::fraction::confidence_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 91 · function

```
interval_type boost::histogram::accumulators::fraction::confidence_interval() const
```

AST · строки 91–94

```
92 Возвращает utility::wilson_interval<real_type>()(static_cast<real_type>(successes()), static_cast<real_type>(failures()))
```

<a id="sym-1666865"></a>

## boost::histogram::accumulators::fraction::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 96 · function

```
bool boost::histogram::accumulators::fraction::operator ==(const fraction & rhs) const
```

AST · строки 96–98

```
97 Возвращает succ_ == rhs.succ_ && fail_ == rhs.fail_
```

<a id="sym-1666866"></a>

## boost::histogram::accumulators::fraction::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 100 · function

```
bool boost::histogram::accumulators::fraction::operator !=(const fraction & rhs) const
```

AST · строки 100–100

```
100 Возвращает !operator==(rhs)
```

<a id="sym-1666867"></a>

## boost::histogram::accumulators::fraction::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/fraction.hpp, строка 103 · function

```
void boost::histogram::accumulators::fraction::serialize(Archive & ar,unsigned)
```

AST · строки 103–106

```
104 Операция — ar& make_nvp("successes", succ_)
105 Операция — ar& make_nvp("failures", fail_)
```

<a id="sym-1666868"></a>

## boost::histogram::detail::is_thread_safe_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/is_thread_safe.hpp, строка 19 · function

```
bool boost::histogram::detail::is_thread_safe_impl(priority<0>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–21

```
20 Возвращает false
```

<a id="sym-1666869"></a>

## boost::histogram::detail::is_thread_safe_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/is_thread_safe.hpp, строка 24 · function

```
decltype(T::thread_safe ()) boost::histogram::detail::is_thread_safe_impl(priority<1>)
```

Возвращает результат T::thread_safe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает T::thread_safe()
```

<a id="sym-1666870"></a>

## boost::histogram::accumulators::mean::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 30 · prototype

```
boost::histogram::accumulators::mean::mean()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666871"></a>

## boost::histogram::accumulators::mean::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 34 · function

```
boost::histogram::accumulators::mean::mean(const mean<T> & o)
```

AST · строки 34–35

```
35 Инициализирует — : sum_{o.sum_}, mean_{o.mean_}, sum_of_deltas_squared_{o.sum_of_deltas_squared_}
35 Пустое тело функции.
```

<a id="sym-1666872"></a>

## boost::histogram::accumulators::mean::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 38 · function

```
boost::histogram::accumulators::mean::mean(const_reference n,const_reference mean,const_reference variance)
```

AST · строки 38–39

```
39 Инициализирует — : sum_(n), mean_(mean), sum_of_deltas_squared_(variance * (n - 1))
39 Пустое тело функции.
```

<a id="sym-1666873"></a>

## boost::histogram::accumulators::mean::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 42 · function

```
void boost::histogram::accumulators::mean::operator ()(const_reference x)
```

AST · строки 42–47

```
43 Обновляет sum_ операцией += с static_cast<value_type>(1)
44 Объявляет — const auto delta = x - mean_;
45 Обновляет mean_ операцией += с delta / sum_
46 Обновляет sum_of_deltas_squared_ операцией += с delta * (x - mean_)
```

<a id="sym-1666874"></a>

## boost::histogram::accumulators::mean::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 50 · function

```
void boost::histogram::accumulators::mean::operator ()(const weight_type<value_type> & w,const_reference x)
```

AST · строки 50–55

```
51 Обновляет sum_ операцией += с w.value
52 Объявляет — const auto delta = x - mean_;
53 Обновляет mean_ операцией += с w.value * delta / sum_
54 Обновляет sum_of_deltas_squared_ операцией += с w.value * delta * (x - mean_)
```

<a id="sym-1666875"></a>

## boost::histogram::accumulators::mean::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 58 · function

```
mean & boost::histogram::accumulators::mean::operator +=(const mean & rhs)
```

Границы Ctags · строки 58–91

```
59 Если (rhs.sum_ == 0)
59   Возвращает *this
79 Объявляет — const auto n1 = sum_;
80 Объявляет — const auto mu1 = mean_;
81 Объявляет — const auto n2 = rhs.sum_;
82 Объявляет — const auto mu2 = rhs.mean_;
84 Обновляет sum_ операцией += с rhs.sum_
85 Записывает в mean_ значение (n1 * mu1 + n2 * mu2) / sum_
86 Обновляет sum_of_deltas_squared_ операцией += с rhs.sum_of_deltas_squared_
87 Обновляет sum_of_deltas_squared_ операцией += с n1 * detail::square(mean_ - mu1)
88 Обновляет sum_of_deltas_squared_ операцией += с n2 * detail::square(mean_ - mu2)
90 Возвращает *this
```

<a id="sym-1666876"></a>

## boost::histogram::accumulators::mean::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 97 · function

```
mean & boost::histogram::accumulators::mean::operator *=(const_reference s)
```

Границы Ctags · строки 97–101

```
98 Обновляет mean_ операцией *= с s
99 Обновляет sum_of_deltas_squared_ операцией *= с s * s
100 Возвращает *this
```

<a id="sym-1666877"></a>

## boost::histogram::accumulators::mean::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 103 · function

```
bool boost::histogram::accumulators::mean::operator ==(const mean & rhs) const
```

AST · строки 103–106

```
104 Возвращает sum_ == rhs.sum_ && mean_ == rhs.mean_ && sum_of_deltas_squared_ == rhs.sum_of_deltas_squared_
```

<a id="sym-1666878"></a>

## boost::histogram::accumulators::mean::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 108 · function

```
bool boost::histogram::accumulators::mean::operator !=(const mean & rhs) const
```

AST · строки 108–108

```
108 Возвращает !operator==(rhs)
```

<a id="sym-1666879"></a>

## boost::histogram::accumulators::mean::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 116 · function

```
const_reference boost::histogram::accumulators::mean::count() const
```

AST · строки 116–116

```
116 Возвращает sum_
```

<a id="sym-1666880"></a>

## boost::histogram::accumulators::mean::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 122 · function

```
const_reference boost::histogram::accumulators::mean::value() const
```

AST · строки 122–122

```
122 Возвращает mean_
```

<a id="sym-1666881"></a>

## boost::histogram::accumulators::mean::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 128 · function

```
value_type boost::histogram::accumulators::mean::variance() const
```

AST · строки 128–128

```
128 Возвращает sum_of_deltas_squared_ / (sum_ - 1)
```

<a id="sym-1666882"></a>

## boost::histogram::accumulators::mean::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/mean.hpp, строка 131 · function

```
void boost::histogram::accumulators::mean::serialize(Archive & ar,unsigned version)
```

AST · строки 131–142

```
132 Если (version == 0)
134   Объявляет — std::size_t sum;
135   Операция — ar& make_nvp("sum", sum)
136   Записывает в sum_ значение static_cast<value_type>(sum)
137 Иначе
138   Операция — ar& make_nvp("sum", sum_)
140 Операция — ar& make_nvp("mean", mean_)
141 Операция — ar& make_nvp("sum_of_deltas_squared", sum_of_deltas_squared_)
```

<a id="sym-1666883"></a>

## boost::histogram::detail::handle_nonzero_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 34 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::detail::handle_nonzero_width(std::basic_ostream<CharT,Traits> & os,const T & x)
```

Границы Ctags · строки 34–51

```
36 Объявляет — const auto w = os.width();
37 Вызывает os.width(0)
38 Объявляет — std::streamsize count = 0;
40 Объявляет — auto g = make_count_guard(os, count);
41 Операция — os << x
43 Если (os.flags() & std::ios::left)
44   Операция — os << x
45   Цикл — for (auto i = count; i < w; ++i)
45     Операция — os << os.fill()
46 Иначе
47   Цикл — for (auto i = count; i < w; ++i)
47     Операция — os << os.fill()
48   Операция — os << x
50 Возвращает os
```

<a id="sym-1666884"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 58 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const count<U,B> & x)
```

Границы Ctags · строки 58–61

```
60 Возвращает os << x.value()
```

<a id="sym-1666885"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 64 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const sum<U> & x)
```

Границы Ctags · строки 64–69

```
66 Если (os.width() == 0)
67   Возвращает os << "sum(" << x.large_part() << " + " << x.small_part() << ")"
68 Возвращает detail::handle_nonzero_width(os, x)
```

<a id="sym-1666886"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 72 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const weighted_sum<U> & x)
```

Границы Ctags · строки 72–77

```
74 Если (os.width() == 0)
75   Возвращает os << "weighted_sum(" << x.value() << ", " << x.variance() << ")"
76 Возвращает detail::handle_nonzero_width(os, x)
```

<a id="sym-1666887"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 80 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const mean<U> & x)
```

Границы Ctags · строки 80–85

```
82 Если (os.width() == 0)
83   Возвращает os << "mean(" << x.count() << ", " << x.value() << ", " << x.variance() << ")"
84 Возвращает detail::handle_nonzero_width(os, x)
```

<a id="sym-1666888"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 88 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const weighted_mean<U> & x)
```

Границы Ctags · строки 88–94

```
90 Если (os.width() == 0)
91   Возвращает os << "weighted_mean(" << x.sum_of_weights() << ", " << x.value() << ", " << x.variance() << ")"
93 Возвращает detail::handle_nonzero_width(os, x)
```

<a id="sym-1666889"></a>

## boost::histogram::accumulators::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/ostream.hpp, строка 97 · function

```
std::basic_ostream<CharT,Traits> & boost::histogram::accumulators::operator <<(std::basic_ostream<CharT,Traits> & os,const fraction<U> & x)
```

Границы Ctags · строки 97–102

```
99 Если (os.width() == 0)
100   Возвращает os << "fraction(" << x.successes() << ", " << x.failures() << ")"
101 Возвращает detail::handle_nonzero_width(os, x)
```

<a id="sym-1666890"></a>

## boost::histogram::accumulators::sum::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 39 · prototype

```
boost::histogram::accumulators::sum::sum()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666891"></a>

## boost::histogram::accumulators::sum::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 42 · function

```
boost::histogram::accumulators::sum::sum(const_reference value)
```

AST · строки 42–42

```
42 Инициализирует — : sum(value, 0)
42 Пустое тело функции.
```

<a id="sym-1666892"></a>

## boost::histogram::accumulators::sum::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 46 · function

```
boost::histogram::accumulators::sum::sum(const sum<T> & s)
```

AST · строки 46–46

```
46 Инициализирует — : sum(s.large_part(), s.small_part())
46 Пустое тело функции.
```

<a id="sym-1666893"></a>

## boost::histogram::accumulators::sum::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 49 · function

```
boost::histogram::accumulators::sum::sum(const_reference large_part,const_reference small_part)
```

AST · строки 49–50

```
50 Инициализирует — : large_(large_part), small_(small_part)
50 Пустое тело функции.
```

<a id="sym-1666894"></a>

## boost::histogram::accumulators::sum::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 53 · function

```
sum & boost::histogram::accumulators::sum::operator ++()
```

Границы Ctags · строки 53–53

```
53 Возвращает operator+=(1)
```

<a id="sym-1666895"></a>

## boost::histogram::accumulators::sum::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 56 · function

```
sum & boost::histogram::accumulators::sum::operator +=(const_reference value)
```

Границы Ctags · строки 56–73

```
59 Объявляет — volatile value_type l;
60 Объявляет — value_type s;
61 Если (std::abs(large_) >= std::abs(value))
62   Записывает в l значение large_
63   Записывает в s значение value
64 Иначе
65   Записывает в l значение value
66   Записывает в s значение large_
68 Обновляет large_ операцией += с value
69 Записывает в l значение l - large_
70 Записывает в l значение l + s
71 Обновляет small_ операцией += с l
72 Возвращает *this
```

<a id="sym-1666896"></a>

## boost::histogram::accumulators::sum::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 76 · function

```
sum & boost::histogram::accumulators::sum::operator +=(const sum & s)
```

Границы Ctags с фрагментами · строки 76–80

```
77 Фрагмент с неоднозначным синтаксисом — operator+=(s.large_)
77 Операция — ;
78 Обновляет small_ операцией += с s.small_
79 Возвращает *this
```

<a id="sym-1666897"></a>

## boost::histogram::accumulators::sum::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 83 · function

```
sum & boost::histogram::accumulators::sum::operator *=(const_reference value)
```

Границы Ctags · строки 83–87

```
84 Обновляет large_ операцией *= с value
85 Обновляет small_ операцией *= с value
86 Возвращает *this
```

<a id="sym-1666898"></a>

## boost::histogram::accumulators::sum::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 89 · function

```
bool boost::histogram::accumulators::sum::operator ==(const sum & rhs) const
```

AST · строки 89–91

```
90 Возвращает large_ + small_ == rhs.large_ + rhs.small_
```

<a id="sym-1666899"></a>

## boost::histogram::accumulators::sum::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 93 · function

```
bool boost::histogram::accumulators::sum::operator !=(const sum & rhs) const
```

AST · строки 93–93

```
93 Возвращает !operator==(rhs)
```

<a id="sym-1666900"></a>

## boost::histogram::accumulators::sum::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 96 · function

```
value_type boost::histogram::accumulators::sum::value() const
```

AST · строки 96–96

```
96 Возвращает large_ + small_
```

<a id="sym-1666901"></a>

## boost::histogram::accumulators::sum::large_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 99 · function

```
const_reference boost::histogram::accumulators::sum::large_part() const
```

AST · строки 99–99

```
99 Возвращает large_
```

<a id="sym-1666902"></a>

## boost::histogram::accumulators::sum::small_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 102 · function

```
const_reference boost::histogram::accumulators::sum::small_part() const
```

AST · строки 102–102

```
102 Возвращает small_
```

<a id="sym-1666903"></a>

## boost::histogram::accumulators::sum::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 106 · function

```
boost::histogram::accumulators::sum::operator value_type() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает value()
```

<a id="sym-1666904"></a>

## boost::histogram::accumulators::sum::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 109 · function

```
void boost::histogram::accumulators::sum::serialize(Archive & ar,unsigned)
```

AST · строки 109–112

```
110 Операция — ar& make_nvp("large", large_)
111 Операция — ar& make_nvp("small", small_)
```

<a id="sym-1666905"></a>

## boost::histogram::accumulators::sum::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 116 · function

```
sum & boost::histogram::accumulators::sum::operator *=(const sum & rhs)
```

Границы Ctags · строки 116–121

```
117 Объявляет — const auto scale = static_cast<value_type>(rhs);
118 Обновляет large_ операцией *= с scale
119 Обновляет small_ операцией *= с scale
120 Возвращает *this
```

<a id="sym-1666906"></a>

## boost::histogram::accumulators::sum::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 123 · function

```
sum boost::histogram::accumulators::sum::operator *(const sum & rhs) const
```

AST · строки 123–127

```
124 Объявляет — sum s = *this;
125 Обновляет s операцией *= с rhs
126 Возвращает s
```

<a id="sym-1666907"></a>

## boost::histogram::accumulators::sum::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 129 · function

```
sum & boost::histogram::accumulators::sum::operator /=(const sum & rhs)
```

Границы Ctags · строки 129–134

```
130 Объявляет — const auto scale = 1.0 / static_cast<value_type>(rhs);
131 Обновляет large_ операцией *= с scale
132 Обновляет small_ операцией *= с scale
133 Возвращает *this
```

<a id="sym-1666908"></a>

## boost::histogram::accumulators::sum::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 136 · function

```
sum boost::histogram::accumulators::sum::operator /(const sum & rhs) const
```

AST · строки 136–140

```
137 Объявляет — sum s = *this;
138 Обновляет s операцией /= с rhs
139 Возвращает s
```

<a id="sym-1666909"></a>

## boost::histogram::accumulators::sum::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 142 · function

```
bool boost::histogram::accumulators::sum::operator <(const sum & rhs) const
```

AST с фрагментами · строки 142–144

```
143 Возвращает operator value_type() < rhs.operator value_type()
```

<a id="sym-1666910"></a>

## boost::histogram::accumulators::sum::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 146 · function

```
bool boost::histogram::accumulators::sum::operator >(const sum & rhs) const
```

AST с фрагментами · строки 146–148

```
147 Возвращает operator value_type() > rhs.operator value_type()
```

<a id="sym-1666911"></a>

## boost::histogram::accumulators::sum::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 150 · function

```
bool boost::histogram::accumulators::sum::operator <=(const sum & rhs) const
```

AST с фрагментами · строки 150–152

```
151 Возвращает operator value_type() <= rhs.operator value_type()
```

<a id="sym-1666912"></a>

## boost::histogram::accumulators::sum::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/sum.hpp, строка 154 · function

```
bool boost::histogram::accumulators::sum::operator >=(const sum & rhs) const
```

AST с фрагментами · строки 154–156

```
155 Возвращает operator value_type() >= rhs.operator value_type()
```

<a id="sym-1666913"></a>

## boost::histogram::accumulators::weighted_mean::weighted_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 33 · prototype

```
boost::histogram::accumulators::weighted_mean::weighted_mean()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666914"></a>

## boost::histogram::accumulators::weighted_mean::weighted_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 37 · function

```
boost::histogram::accumulators::weighted_mean::weighted_mean(const weighted_mean<T> & o)
```

AST · строки 37–41

```
38 Инициализирует — : sum_of_weights_{o.sum_of_weights_} , sum_of_weights_squared_{o.sum_of_weights_squared_} , weighted_mean_{o.weighted_mean_} , sum_of_weighted_deltas_squared_{o.sum_of_weighted_deltas_squared_}
41 Пустое тело функции.
```

<a id="sym-1666915"></a>

## boost::histogram::accumulators::weighted_mean::weighted_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 44 · function

```
boost::histogram::accumulators::weighted_mean::weighted_mean(const_reference wsum,const_reference wsum2,const_reference mean,const_reference variance)
```

AST · строки 44–50

```
46 Инициализирует — : sum_of_weights_(wsum) , sum_of_weights_squared_(wsum2) , weighted_mean_(mean) , sum_of_weighted_deltas_squared_( variance * (sum_of_weights_ - sum_of_weights_squared_ / sum_of_weights_))
50 Пустое тело функции.
```

<a id="sym-1666916"></a>

## boost::histogram::accumulators::weighted_mean::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 53 · function

```
void boost::histogram::accumulators::weighted_mean::operator ()(const_reference x)
```

AST с фрагментами · строки 53–53

```
53 Фрагмент с неоднозначным синтаксисом — operator()(weight(1), x)
53 Операция — ;
```

<a id="sym-1666917"></a>

## boost::histogram::accumulators::weighted_mean::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 56 · function

```
void boost::histogram::accumulators::weighted_mean::operator ()(const weight_type<value_type> & w,const_reference x)
```

AST · строки 56–62

```
57 Обновляет sum_of_weights_ операцией += с w.value
58 Обновляет sum_of_weights_squared_ операцией += с w.value * w.value
59 Объявляет — const auto delta = x - weighted_mean_;
60 Обновляет weighted_mean_ операцией += с w.value * delta / sum_of_weights_
61 Обновляет sum_of_weighted_deltas_squared_ операцией += с w.value * delta * (x - weighted_mean_)
```

<a id="sym-1666918"></a>

## boost::histogram::accumulators::weighted_mean::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 65 · function

```
weighted_mean & boost::histogram::accumulators::weighted_mean::operator +=(const weighted_mean & rhs)
```

Границы Ctags · строки 65–84

```
66 Если (rhs.sum_of_weights_ == 0)
66   Возвращает *this
70 Объявляет — const auto n1 = sum_of_weights_;
71 Объявляет — const auto mu1 = weighted_mean_;
72 Объявляет — const auto n2 = rhs.sum_of_weights_;
73 Объявляет — const auto mu2 = rhs.weighted_mean_;
75 Обновляет sum_of_weights_ операцией += с rhs.sum_of_weights_
76 Обновляет sum_of_weights_squared_ операцией += с rhs.sum_of_weights_squared_
77 Записывает в weighted_mean_ значение (n1 * mu1 + n2 * mu2) / sum_of_weights_
79 Обновляет sum_of_weighted_deltas_squared_ операцией += с rhs.sum_of_weighted_deltas_squared_
80 Обновляет sum_of_weighted_deltas_squared_ операцией += с n1 * detail::square(weighted_mean_ - mu1)
81 Обновляет sum_of_weighted_deltas_squared_ операцией += с n2 * detail::square(weighted_mean_ - mu2)
83 Возвращает *this
```

<a id="sym-1666919"></a>

## boost::histogram::accumulators::weighted_mean::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 90 · function

```
weighted_mean & boost::histogram::accumulators::weighted_mean::operator *=(const_reference s)
```

Границы Ctags · строки 90–94

```
91 Обновляет weighted_mean_ операцией *= с s
92 Обновляет sum_of_weighted_deltas_squared_ операцией *= с s * s
93 Возвращает *this
```

<a id="sym-1666920"></a>

## boost::histogram::accumulators::weighted_mean::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 96 · function

```
bool boost::histogram::accumulators::weighted_mean::operator ==(const weighted_mean & rhs) const
```

AST · строки 96–101

```
97 Возвращает sum_of_weights_ == rhs.sum_of_weights_ && sum_of_weights_squared_ == rhs.sum_of_weights_squared_ && weighted_mean_ == rhs.weighted_mean_ && sum_of_weighted_deltas_squared_ == rhs.sum_of_weighted_deltas_squared_
```

<a id="sym-1666921"></a>

## boost::histogram::accumulators::weighted_mean::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 103 · function

```
bool boost::histogram::accumulators::weighted_mean::operator !=(const weighted_mean & rhs) const
```

AST · строки 103–103

```
103 Возвращает !operator==(rhs)
```

<a id="sym-1666922"></a>

## boost::histogram::accumulators::weighted_mean::sum_of_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 106 · function

```
const_reference boost::histogram::accumulators::weighted_mean::sum_of_weights() const
```

AST · строки 106–106

```
106 Возвращает sum_of_weights_
```

<a id="sym-1666923"></a>

## boost::histogram::accumulators::weighted_mean::sum_of_weights_squared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 109 · function

```
const_reference boost::histogram::accumulators::weighted_mean::sum_of_weights_squared() const
```

AST · строки 109–111

```
110 Возвращает sum_of_weights_squared_
```

<a id="sym-1666924"></a>

## boost::histogram::accumulators::weighted_mean::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 121 · function

```
value_type boost::histogram::accumulators::weighted_mean::count() const
```

AST · строки 121–124

```
123 Возвращает detail::square(sum_of_weights_) / sum_of_weights_squared_
```

<a id="sym-1666925"></a>

## boost::histogram::accumulators::weighted_mean::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 130 · function

```
const_reference boost::histogram::accumulators::weighted_mean::value() const
```

AST · строки 130–130

```
130 Возвращает weighted_mean_
```

<a id="sym-1666926"></a>

## boost::histogram::accumulators::weighted_mean::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 136 · function

```
value_type boost::histogram::accumulators::weighted_mean::variance() const
```

AST · строки 136–140

```
138 Возвращает sum_of_weighted_deltas_squared_ / (sum_of_weights_ - sum_of_weights_squared_ / sum_of_weights_)
```

<a id="sym-1666927"></a>

## boost::histogram::accumulators::weighted_mean::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_mean.hpp, строка 143 · function

```
void boost::histogram::accumulators::weighted_mean::serialize(Archive & ar,unsigned)
```

AST · строки 143–148

```
144 Операция — ar& make_nvp("sum_of_weights", sum_of_weights_)
145 Операция — ar& make_nvp("sum_of_weights_squared", sum_of_weights_squared_)
146 Операция — ar& make_nvp("weighted_mean", weighted_mean_)
147 Операция — ar& make_nvp("sum_of_weighted_deltas_squared", sum_of_weighted_deltas_squared_)
```

<a id="sym-1666928"></a>

## boost::histogram::accumulators::weighted_sum::weighted_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 26 · prototype

```
boost::histogram::accumulators::weighted_sum::weighted_sum()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666929"></a>

## boost::histogram::accumulators::weighted_sum::weighted_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 29 · function

```
boost::histogram::accumulators::weighted_sum::weighted_sum(const_reference value)
```

AST · строки 29–29

```
29 Инициализирует — : weighted_sum(value, value)
29 Пустое тело функции.
```

<a id="sym-1666930"></a>

## boost::histogram::accumulators::weighted_sum::weighted_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 33 · function

```
boost::histogram::accumulators::weighted_sum::weighted_sum(const weighted_sum<T> & s)
```

AST · строки 33–34

```
34 Инициализирует — : weighted_sum(s.value(), s.variance())
34 Пустое тело функции.
```

<a id="sym-1666931"></a>

## boost::histogram::accumulators::weighted_sum::weighted_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 37 · function

```
boost::histogram::accumulators::weighted_sum::weighted_sum(const_reference value,const_reference variance)
```

AST · строки 37–38

```
38 Инициализирует — : sum_of_weights_(value), sum_of_weights_squared_(variance)
38 Пустое тело функции.
```

<a id="sym-1666932"></a>

## boost::histogram::accumulators::weighted_sum::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 41 · function

```
weighted_sum & boost::histogram::accumulators::weighted_sum::operator ++()
```

Границы Ctags · строки 41–45

```
42 Операция — ++sum_of_weights_
43 Операция — ++sum_of_weights_squared_
44 Возвращает *this
```

<a id="sym-1666933"></a>

## boost::histogram::accumulators::weighted_sum::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 48 · function

```
weighted_sum & boost::histogram::accumulators::weighted_sum::operator +=(const weight_type<value_type> & w)
```

Границы Ctags · строки 48–52

```
49 Обновляет sum_of_weights_ операцией += с w.value
50 Обновляет sum_of_weights_squared_ операцией += с detail::square(w.value)
51 Возвращает *this
```

<a id="sym-1666934"></a>

## boost::histogram::accumulators::weighted_sum::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 55 · function

```
weighted_sum & boost::histogram::accumulators::weighted_sum::operator +=(const weighted_sum & rhs)
```

Границы Ctags · строки 55–59

```
56 Обновляет sum_of_weights_ операцией += с rhs.sum_of_weights_
57 Обновляет sum_of_weights_squared_ операцией += с rhs.sum_of_weights_squared_
58 Возвращает *this
```

<a id="sym-1666935"></a>

## boost::histogram::accumulators::weighted_sum::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 62 · function

```
weighted_sum & boost::histogram::accumulators::weighted_sum::operator /=(const weighted_sum & rhs)
```

Границы Ctags · строки 62–73

```
63 Объявляет — const auto v = sum_of_weights_;
64 Объявляет — const auto w = sum_of_weights_squared_;
65 Объявляет — const auto rv = rhs.sum_of_weights_;
66 Объявляет — const auto rw = rhs.sum_of_weights_squared_;
67 Обновляет sum_of_weights_ операцией /= с rv
70 Объявляет — using detail::square;
71 Записывает в sum_of_weights_squared_ значение (w / square(v) + rw / square(rv)) * square(sum_of_weights_)
72 Возвращает *this
```

<a id="sym-1666936"></a>

## boost::histogram::accumulators::weighted_sum::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 76 · function

```
weighted_sum & boost::histogram::accumulators::weighted_sum::operator *=(const_reference x)
```

Границы Ctags · строки 76–80

```
77 Обновляет sum_of_weights_ операцией *= с x
78 Обновляет sum_of_weights_squared_ операцией *= с x * x
79 Возвращает *this
```

<a id="sym-1666937"></a>

## boost::histogram::accumulators::weighted_sum::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 82 · function

```
bool boost::histogram::accumulators::weighted_sum::operator ==(const weighted_sum & rhs) const
```

AST · строки 82–85

```
83 Возвращает sum_of_weights_ == rhs.sum_of_weights_ && sum_of_weights_squared_ == rhs.sum_of_weights_squared_
```

<a id="sym-1666938"></a>

## boost::histogram::accumulators::weighted_sum::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 87 · function

```
bool boost::histogram::accumulators::weighted_sum::operator !=(const weighted_sum & rhs) const
```

AST · строки 87–87

```
87 Возвращает !operator==(rhs)
```

<a id="sym-1666939"></a>

## boost::histogram::accumulators::weighted_sum::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 90 · function

```
const_reference boost::histogram::accumulators::weighted_sum::value() const
```

AST · строки 90–90

```
90 Возвращает sum_of_weights_
```

<a id="sym-1666940"></a>

## boost::histogram::accumulators::weighted_sum::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 93 · function

```
const_reference boost::histogram::accumulators::weighted_sum::variance() const
```

AST · строки 93–93

```
93 Возвращает sum_of_weights_squared_
```

<a id="sym-1666941"></a>

## boost::histogram::accumulators::weighted_sum::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 96 · function

```
boost::histogram::accumulators::weighted_sum::operator const_reference() const
```

Границы Ctags · строки 96–96

```
96 Возвращает sum_of_weights_
```

<a id="sym-1666942"></a>

## boost::histogram::accumulators::weighted_sum::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/accumulators/weighted_sum.hpp, строка 99 · function

```
void boost::histogram::accumulators::weighted_sum::serialize(Archive & ar,unsigned)
```

AST · строки 99–102

```
100 Операция — ar& make_nvp("sum_of_weights", sum_of_weights_)
101 Операция — ar& make_nvp("sum_of_weights_squared", sum_of_weights_squared_)
```

<a id="sym-1666943"></a>

## boost::histogram::algorithm::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/empty.hpp, строка 24 · function

```
auto boost::histogram::algorithm::empty(const histogram<A,S> & h,coverage cov)
```

AST · строки 24–31

```
25 Операция — using value_type = typename histogram<A, S>::value_type;
26 Объявляет — const value_type default_value = value_type();
27 Перебор — for (auto&& ind : indexed(h, cov))
28   Если (*ind != default_value)
28     Возвращает false
30 Возвращает true
```

<a id="sym-1666944"></a>

## boost::histogram::algorithm::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/project.hpp, строка 38 · function

```
auto boost::histogram::algorithm::project(const histogram<A,S> & h,std::integral_constant<unsigned,N>,Ns...)
```

AST · строки 38–62

```
39 Операция — using LN = mp11::mp_list<std::integral_constant<unsigned, N>, Ns...>;
40 Операция — static_assert(mp11::mp_is_set<LN>::value, "indices must be unique");
42 Объявляет — const auto& old_axes = unsafe_access::axes(h);
43 Объявляет — auto axes = detail::static_if<detail::is_tuple<A>>( [&](const auto& old_axes) { return std::make_tuple(std::get<N>(old_axes), std::get<Ns::value>(old_axes)...); }, [&](const auto& old_axes) { return std::decay_t<decltype(old_axes)>({old_axes[N], old_axes[Ns::value]...}); }, old_axes);
52 Объявляет — const auto& old_storage = unsafe_access::storage(h);
53 Операция — using A2 = decltype(axes);
54 Объявляет — auto result = histogram<A2, S>(std::move(axes), detail::make_default(old_storage));
55 Объявляет — auto idx = detail::make_stack_buffer<int>(unsafe_access::axes(result));
56 Перебор — for (auto&& x : indexed(h, coverage::all))
57   Объявляет — auto i = idx.begin();
58   Вызывает mp11::mp_for_each<LN>([&i, &x](auto J) { *i++ = x.index(J); })
59   Обновляет result.at(idx) операцией += с *x
61 Возвращает result
```

<a id="sym-1666945"></a>

## boost::histogram::algorithm::project::__anondbd5722a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/project.hpp, строка 44 · function

```
boost::histogram::algorithm::project::__anondbd5722a0102(const auto& old_axes)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — [&]
45 Возвращает std::make_tuple(std::get<N>(old_axes), std::get<Ns::value>(old_axes)...)
```

<a id="sym-1666946"></a>

## boost::histogram::algorithm::project::__anondbd5722a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/project.hpp, строка 47 · function

```
boost::histogram::algorithm::project::__anondbd5722a0202(const auto& old_axes)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — [&]
48 Возвращает std::decay_t<decltype(old_axes)>({old_axes[N], old_axes[Ns::value]...})
```

<a id="sym-1666947"></a>

## boost::histogram::algorithm::project::__anondbd5722a0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/project.hpp, строка 58 · function

```
boost::histogram::algorithm::project::__anondbd5722a0302(auto J)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&i, &x]
58 Записывает в *i++ значение x.index(J)
```

<a id="sym-1666948"></a>

## boost::histogram::algorithm::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/project.hpp, строка 71 · function

```
auto boost::histogram::algorithm::project(const histogram<A,S> & h,const Iterable & c)
```

AST · строки 71–98

```
72 Объявляет — using namespace boost::mp11;
73 Объявляет — const auto& old_axes = unsafe_access::axes(h);
76 Объявляет — auto axes = detail::make_empty_dynamic_axes(old_axes);
77 Вызывает axes.reserve(c.size())
78 Объявляет — auto seen = detail::make_stack_buffer(old_axes, false);
79 Перебор — for (auto d : c)
80   Если (static_cast<unsigned>(d) >= h.rank())
81     Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("invalid axis index"))
82   Если (seen[d])
82     Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("indices are not unique"))
83   Записывает в seen[d] значение true
84   Вызывает axes.emplace_back(detail::axis_get(old_axes, d))
87 Объявляет — const auto& old_storage = unsafe_access::storage(h);
88 Объявляет — auto result = histogram<decltype(axes), S>(std::move(axes), detail::make_default(old_storage));
90 Объявляет — auto idx = detail::make_stack_buffer<int>(unsafe_access::axes(result));
91 Перебор — for (auto&& x : indexed(h, coverage::all))
92   Объявляет — auto i = idx.begin();
93   Перебор — for (auto d : c)
93     Записывает в *i++ значение x.index(d)
94   Обновляет result.at(idx) операцией += с *x
97 Возвращает result
```

<a id="sym-1666949"></a>

## boost::histogram::algorithm::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 54 · function

```
reduce_command boost::histogram::algorithm::shrink(unsigned iaxis,double lower,double upper)
```

AST · строки 54–65

```
55 Если (lower == upper)
56   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("lower != upper required"))
57 Объявляет — reduce_command r;
58 Записывает в r.iaxis значение iaxis
59 Записывает в r.range значение reduce_command::range_t::values
60 Записывает в r.begin.value значение lower
61 Записывает в r.end.value значение upper
62 Записывает в r.merge значение 1
63 Записывает в r.crop значение false
64 Возвращает r
```

<a id="sym-1666950"></a>

## boost::histogram::algorithm::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 84 · function

```
reduce_command boost::histogram::algorithm::shrink(double lower,double upper)
```

Возвращает результат shrink с аргументами reduce_command::unset, lower, upper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает shrink(reduce_command::unset, lower, upper)
```

<a id="sym-1666951"></a>

## boost::histogram::algorithm::crop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 100 · function

```
reduce_command boost::histogram::algorithm::crop(unsigned iaxis,double lower,double upper)
```

AST · строки 100–104

```
101 Объявляет — reduce_command r = shrink(iaxis, lower, upper);
102 Записывает в r.crop значение true
103 Возвращает r
```

<a id="sym-1666952"></a>

## boost::histogram::algorithm::crop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 124 · function

```
reduce_command boost::histogram::algorithm::crop(double lower,double upper)
```

Возвращает результат crop с аргументами reduce_command::unset, lower, upper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает crop(reduce_command::unset, lower, upper)
```

<a id="sym-1666953"></a>

## boost::histogram::algorithm::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 142 · function

```
reduce_command boost::histogram::algorithm::slice(unsigned iaxis,axis::index_type begin,axis::index_type end,slice_mode mode=slice_mode::shrink)
```

AST · строки 142–155

```
144 Если (!(begin < end))
145   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("begin < end required"))
147 Объявляет — reduce_command r;
148 Записывает в r.iaxis значение iaxis
149 Записывает в r.range значение reduce_command::range_t::indices
150 Записывает в r.begin.index значение begin
151 Записывает в r.end.index значение end
152 Записывает в r.merge значение 1
153 Записывает в r.crop значение mode == slice_mode::crop
154 Возвращает r
```

<a id="sym-1666954"></a>

## boost::histogram::algorithm::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 167 · function

```
reduce_command boost::histogram::algorithm::slice(axis::index_type begin,axis::index_type end,slice_mode mode=slice_mode::shrink)
```

Возвращает результат slice с аргументами reduce_command::unset, begin, end, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает slice(reduce_command::unset, begin, end, mode)
```

<a id="sym-1666955"></a>

## boost::histogram::algorithm::rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 183 · function

```
reduce_command boost::histogram::algorithm::rebin(unsigned iaxis,unsigned merge)
```

AST · строки 183–191

```
184 Если (merge == 0)
184   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("merge > 0 required"))
185 Объявляет — reduce_command r;
186 Записывает в r.iaxis значение iaxis
187 Записывает в r.merge значение merge
188 Записывает в r.range значение reduce_command::range_t::none
189 Записывает в r.crop значение false
190 Возвращает r
```

<a id="sym-1666956"></a>

## boost::histogram::algorithm::rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 203 · function

```
reduce_command boost::histogram::algorithm::rebin(unsigned merge)
```

Возвращает результат rebin с аргументами reduce_command::unset, merge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает rebin(reduce_command::unset, merge)
```

<a id="sym-1666957"></a>

## boost::histogram::algorithm::shrink_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 221 · function

```
reduce_command boost::histogram::algorithm::shrink_and_rebin(unsigned iaxis,double lower,double upper,unsigned merge)
```

AST · строки 221–226

```
223 Объявляет — reduce_command r = shrink(iaxis, lower, upper);
224 Записывает в r.merge значение rebin(merge).merge
225 Возвращает r
```

<a id="sym-1666958"></a>

## boost::histogram::algorithm::shrink_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 240 · function

```
reduce_command boost::histogram::algorithm::shrink_and_rebin(double lower,double upper,unsigned merge)
```

Возвращает результат shrink_and_rebin с аргументами reduce_command::unset, lower, upper, merge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает shrink_and_rebin(reduce_command::unset, lower, upper, merge)
```

<a id="sym-1666959"></a>

## boost::histogram::algorithm::crop_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 257 · function

```
reduce_command boost::histogram::algorithm::crop_and_rebin(unsigned iaxis,double lower,double upper,unsigned merge)
```

AST · строки 257–262

```
259 Объявляет — reduce_command r = crop(iaxis, lower, upper);
260 Записывает в r.merge значение rebin(merge).merge
261 Возвращает r
```

<a id="sym-1666960"></a>

## boost::histogram::algorithm::crop_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 276 · function

```
reduce_command boost::histogram::algorithm::crop_and_rebin(double lower,double upper,unsigned merge)
```

Возвращает результат crop_and_rebin с аргументами reduce_command::unset, lower, upper, merge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает crop_and_rebin(reduce_command::unset, lower, upper, merge)
```

<a id="sym-1666961"></a>

## boost::histogram::algorithm::slice_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 293 · function

```
reduce_command boost::histogram::algorithm::slice_and_rebin(unsigned iaxis,axis::index_type begin,axis::index_type end,unsigned merge,slice_mode mode=slice_mode::shrink)
```

AST · строки 293–299

```
296 Объявляет — reduce_command r = slice(iaxis, begin, end, mode);
297 Записывает в r.merge значение rebin(merge).merge
298 Возвращает r
```

<a id="sym-1666962"></a>

## boost::histogram::algorithm::slice_and_rebin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 313 · function

```
reduce_command boost::histogram::algorithm::slice_and_rebin(axis::index_type begin,axis::index_type end,unsigned merge,slice_mode mode=slice_mode::shrink)
```

Возвращает результат slice_and_rebin с аргументами reduce_command::unset, begin, end, merge, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–317

```
316 Возвращает slice_and_rebin(reduce_command::unset, begin, end, merge, mode)
```

<a id="sym-1666963"></a>

## boost::histogram::algorithm::__anon66b5734b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 346 · function

```
boost::histogram::algorithm::__anon66b5734b0102(std::size_t iaxis, const auto& a_in)
```

Лямбда AST · строки 346–403

```
346 Захват лямбды — [&opts]
347 Операция — using A = std::decay_t<decltype(a_in)>;
348 Операция — using AO = axis::traits::get_options<A>;
349 Объявляет — auto& o = opts[iaxis];
350 Записывает в o.is_ordered значение axis::traits::ordered(a_in)
351 Если (o.merge > 0)
352   Записывает в o.use_underflow_bin значение AO::test(axis::option::underflow)
353   Записывает в o.use_overflow_bin значение AO::test(axis::option::overflow)
354   Возвращает detail::static_if_c<axis::traits::is_reducible<A>::value>( [&o](const auto& a_in) { if (o.range == reduce_command::range_t::none) { // no range restriction, pure rebin o.begin.index = 0; o.end.index = a_in.size(); } else { // range striction, convert values to indices as needed if (o.range == reduce_command::range_t::values) { const auto end_value = o.end.value; o.begin.index = axis::traits::index(a_in, o.begin.value); o.end.index = axis::traits::index(a_in, o.end.value); // end = index + 1, unless end_value equal to upper bin edge if (axis::traits::value_as<double>(a_in, o.end.index) != end_value) ++o.end.index; } // crop flow bins if index range does not include them if (o.crop) { o.use_underflow_bin &= o.begin.index < 0; o.use_overflow_bin &= o.end.index > a_in.size(); } // now limit [begin, end] to [0, size()] if (o.begin.index < 0) o.begin.index = 0; if (o.end.index > a_in.size()) o.end.index = a_in.size(); } // shorten the index range to a multiple of o.merge; // example [1, 4] with merge = 2 is reduced to [1, 3] o.end.index -= (o.end.index - o.begin.index) % static_cast<index_type>(o.merge); using A = std::decay_t<decltype(a_in)>; return A(a_in, o.begin.index, o.end.index, o.merge); }, [iaxis](const auto& a_in) { return BOOST_THROW_EXCEPTION(std::invalid_argument( "axis " + std::to_string(iaxis) + " is not reducible")), a_in; }, a_in)
394 Иначе
396   Записывает в o.use_underflow_bin значение AO::test(axis::option::underflow)
397   Записывает в o.use_overflow_bin значение AO::test(axis::option::overflow)
398   Записывает в o.merge значение 1
399   Записывает в o.begin.index значение 0
400   Записывает в o.end.index значение a_in.size()
401   Возвращает a_in
```

<a id="sym-1666964"></a>

## boost::histogram::algorithm::__anon66b5734b0102::__anon66b5734b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 355 · function

```
boost::histogram::algorithm::__anon66b5734b0102::__anon66b5734b0202(const auto& a_in)
```

Лямбда AST · строки 355–387

```
355 Захват лямбды — [&o]
356 Если (o.range == reduce_command::range_t::none)
358   Записывает в o.begin.index значение 0
359   Записывает в o.end.index значение a_in.size()
360 Иначе
362   Если (o.range == reduce_command::range_t::values)
363     Объявляет — const auto end_value = o.end.value;
364     Записывает в o.begin.index значение axis::traits::index(a_in, o.begin.value)
365     Записывает в o.end.index значение axis::traits::index(a_in, o.end.value)
367     Если (axis::traits::value_as<double>(a_in, o.end.index) != end_value)
368       Операция — ++o.end.index
372   Если (o.crop)
373     Обновляет o.use_underflow_bin операцией &= с o.begin.index < 0
374     Обновляет o.use_overflow_bin операцией &= с o.end.index > a_in.size()
378   Если (o.begin.index < 0)
378     Записывает в o.begin.index значение 0
379   Если (o.end.index > a_in.size())
379     Записывает в o.end.index значение a_in.size()
383 Обновляет o.end.index операцией -= с (o.end.index - o.begin.index) % static_cast<index_type>(o.merge)
385 Операция — using A = std::decay_t<decltype(a_in)>;
386 Возвращает A(a_in, o.begin.index, o.end.index, o.merge)
```

<a id="sym-1666965"></a>

## boost::histogram::algorithm::__anon66b5734b0102::__anon66b5734b0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 388 · function

```
boost::histogram::algorithm::__anon66b5734b0102::__anon66b5734b0302(const auto& a_in)
```

Лямбда AST · строки 388–392

```
388 Захват лямбды — [iaxis]
389 Возвращает BOOST_THROW_EXCEPTION(std::invalid_argument( "axis " + std::to_string(iaxis) + " is not reducible")), a_in
```

<a id="sym-1666966"></a>

## boost::histogram::algorithm::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/reduce.hpp, строка 461 · function

```
Histogram boost::histogram::algorithm::reduce(const Histogram & hist,const reduce_command & opt,const Ts &...opts)
```

Возвращает результат reduce с аргументами hist, std::initializer_list<reduce_command>{opt, opts...}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает reduce(hist, std::initializer_list<reduce_command>{opt, opts...})
```

<a id="sym-1666967"></a>

## boost::histogram::algorithm::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/algorithm/sum.hpp, строка 50 · function

```
auto boost::histogram::algorithm::sum(const histogram<A,S> & hist,const coverage cov=coverage::all)
```

AST · строки 50–62

```
51 Операция — using T = typename histogram<A, S>::value_type;
53 Операция — using sum_type = mp11::mp_if<std::is_arithmetic<T>, accumulators::sum<double>, T>;
54 Объявляет — sum_type sum;
55 Если (cov == coverage::all)
56   Перебор — for (auto&& x : hist)
56     Обновляет sum операцией += с x
57 Иначе
59   Перебор — for (auto&& x : indexed(hist))
59     Обновляет sum операцией += с *x
60 Операция — using R = mp11::mp_if<std::is_arithmetic<T>, double, T>;
61 Возвращает static_cast<R>(sum)
```

<a id="sym-1666968"></a>

## boost::histogram::axis::boolean::boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 47 · function

```
boost::histogram::axis::boolean::boolean(metadata_type meta={})
```

AST · строки 47–49

```
49 Инициализирует — : metadata_base(std::move(meta))
49 Пустое тело функции.
```

<a id="sym-1666969"></a>

## boost::histogram::axis::boolean::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 52 · function

```
index_type boost::histogram::axis::boolean::index(value_type x) const
```

AST · строки 52–52

```
52 Возвращает static_cast<index_type>(x)
```

<a id="sym-1666970"></a>

## boost::histogram::axis::boolean::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 55 · function

```
value_type boost::histogram::axis::boolean::value(index_type i) const
```

AST · строки 55–55

```
55 Возвращает static_cast<value_type>(i)
```

<a id="sym-1666971"></a>

## boost::histogram::axis::boolean::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 58 · function

```
value_type boost::histogram::axis::boolean::bin(index_type i) const
```

Возвращает результат value с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает value(i)
```

<a id="sym-1666972"></a>

## boost::histogram::axis::boolean::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 61 · function

```
index_type boost::histogram::axis::boolean::size() const
```

AST · строки 61–61

```
61 Возвращает 2
```

<a id="sym-1666973"></a>

## boost::histogram::axis::boolean::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 64 · function

```
bool boost::histogram::axis::boolean::inclusive()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1666974"></a>

## boost::histogram::axis::boolean::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 67 · function

```
unsigned boost::histogram::axis::boolean::options()
```

AST · строки 67–67

```
67 Возвращает option::none_t::value
```

<a id="sym-1666975"></a>

## boost::histogram::axis::boolean::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 70 · function

```
bool boost::histogram::axis::boolean::operator ==(const boolean<M> & o) const
```

AST · строки 70–72

```
71 Возвращает detail::relaxed_equal{}(this->metadata(), o.metadata())
```

<a id="sym-1666976"></a>

## boost::histogram::axis::boolean::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 75 · function

```
bool boost::histogram::axis::boolean::operator !=(const boolean<M> & o) const
```

AST · строки 75–77

```
76 Возвращает !operator==(o)
```

<a id="sym-1666977"></a>

## boost::histogram::axis::boolean::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 80 · function

```
void boost::histogram::axis::boolean::serialize(Archive & ar,unsigned)
```

AST · строки 80–82

```
81 Операция — ar& make_nvp("meta", this->metadata())
```

<a id="sym-1666978"></a>

## boost::histogram::axis::boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 91 · prototype

```
boost::histogram::axis::boolean()
```

Реализация для этой записи пока не установлена.

<a id="sym-1666979"></a>

## boost::histogram::axis::boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/boolean.hpp, строка 94 · prototype

```
boost::histogram::axis::boolean(M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1666980"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 56 · prototype

```
boost::histogram::axis::category::category()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1666981"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 57 · function

```
boost::histogram::axis::category::category(allocator_type alloc)
```

AST · строки 57–57

```
57 Инициализирует — : vec_(alloc)
57 Пустое тело функции.
```

<a id="sym-1666982"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 75 · function

```
boost::histogram::axis::category::category(It begin,It end,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 75–89

```
77 Инициализирует — : metadata_base(std::move(meta)), vec_(alloc)
79 Операция — static_assert(!options.test(option::underflow), "category axis cannot have underflow");
81 Операция — static_assert(!options.test(option::circular), "category axis cannot be circular");
82 Операция — static_assert(!(options.test(option::growth) && options.test(option::overflow)), "growing category axis cannot have entries in overflow bin");
84 Если (std::distance(begin, end) < 0)
85   Вызывает BOOST_THROW_EXCEPTION( std::invalid_argument("end must be reachable by incrementing begin"))
87 Вызывает vec_.reserve(std::distance(begin, end))
88 Цикл с условием — while (begin != end)
88   Вызывает vec_.emplace_back(*begin++)
```

<a id="sym-1666983"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 95 · function

```
boost::histogram::axis::category::category(It begin,It end,metadata_type meta,A alloc)
```

AST · строки 95–96

```
96 Инициализирует — : category(begin, end, std::move(meta), {}, std::move(alloc))
96 Пустое тело функции.
```

<a id="sym-1666984"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 106 · function

```
boost::histogram::axis::category::category(const C & iterable,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 106–109

```
108 Инициализирует — : category(std::begin(iterable), std::end(iterable), std::move(meta), options, std::move(alloc))
109 Пустое тело функции.
```

<a id="sym-1666985"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 115 · function

```
boost::histogram::axis::category::category(const C & iterable,metadata_type meta,A alloc)
```

AST · строки 115–117

```
116 Инициализирует — : category(std::begin(iterable), std::end(iterable), std::move(meta), {}, std::move(alloc))
117 Пустое тело функции.
```

<a id="sym-1666986"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 127 · function

```
boost::histogram::axis::category::category(std::initializer_list<U> list,metadata_type meta={},options_type options={},allocator_type alloc={})
```

AST · строки 127–129

```
129 Инициализирует — : category(list.begin(), list.end(), std::move(meta), options, std::move(alloc))
129 Пустое тело функции.
```

<a id="sym-1666987"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 134 · function

```
boost::histogram::axis::category::category(std::initializer_list<U> list,metadata_type meta,A alloc)
```

AST · строки 134–135

```
135 Инициализирует — : category(list.begin(), list.end(), std::move(meta), {}, std::move(alloc))
135 Пустое тело функции.
```

<a id="sym-1666988"></a>

## boost::histogram::axis::category::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 138 · function

```
boost::histogram::axis::category::category(const category & src,index_type begin,index_type end,unsigned merge)
```

AST · строки 138–146

```
140 Инициализирует — : category(src.vec_.begin() + begin, src.vec_.begin() + end, src.metadata(), {}, src.get_allocator())
144 Если (merge > 1)
145   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("cannot merge bins for category axis"))
```

<a id="sym-1666989"></a>

## boost::histogram::axis::category::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 149 · function

```
index_type boost::histogram::axis::category::index(const value_type & x) const
```

AST · строки 149–153

```
150 Объявляет — const auto beg = vec_.begin();
151 Объявляет — const auto end = vec_.end();
152 Возвращает static_cast<index_type>(std::distance(beg, std::find(beg, end, x)))
```

<a id="sym-1666990"></a>

## boost::histogram::axis::category::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 156 · function

```
std::pair<index_type,index_type> boost::histogram::axis::category::update(const value_type & x)
```

AST · строки 156–161

```
157 Объявляет — const auto i = index(x);
158 Если (i < size())
158   Возвращает {i, 0}
159 Вызывает vec_.emplace_back(x)
160 Возвращает {i, -1}
```

<a id="sym-1666991"></a>

## boost::histogram::axis::category::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 165 · function

```
std::conditional_t<std::is_scalar<value_type>::value,value_type,const value_type &> boost::histogram::axis::category::value(index_type idx) const
```

AST · строки 165–171

```
168 Если (idx < 0 || idx >= size())
169   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("category index out of range"))
170 Возвращает vec_[idx]
```

<a id="sym-1666992"></a>

## boost::histogram::axis::category::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 174 · function

```
decltype(auto) boost::histogram::axis::category::bin(index_type idx) const
```

Возвращает результат value с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает value(idx)
```

<a id="sym-1666993"></a>

## boost::histogram::axis::category::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 177 · function

```
index_type boost::histogram::axis::category::size() const
```

AST · строки 177–177

```
177 Возвращает static_cast<index_type>(vec_.size())
```

<a id="sym-1666994"></a>

## boost::histogram::axis::category::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 180 · function

```
unsigned boost::histogram::axis::category::options()
```

AST · строки 180–180

```
180 Возвращает options_type::value
```

<a id="sym-1666995"></a>

## boost::histogram::axis::category::inclusive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 183 · function

```
bool boost::histogram::axis::category::inclusive()
```

AST · строки 183–185

```
184 Возвращает options() & (option::overflow | option::growth)
```

<a id="sym-1666996"></a>

## boost::histogram::axis::category::ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 188 · function

```
bool boost::histogram::axis::category::ordered()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-1666997"></a>

## boost::histogram::axis::category::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 191 · function

```
bool boost::histogram::axis::category::operator ==(const category<V,M,O,A> & o) const
```

AST · строки 191–196

```
192 Объявляет — const auto& a = vec_;
193 Объявляет — const auto& b = o.vec_;
194 Возвращает std::equal(a.begin(), a.end(), b.begin(), b.end(), detail::relaxed_equal{}) && detail::relaxed_equal{}(this->metadata(), o.metadata())
```

<a id="sym-1666998"></a>

## boost::histogram::axis::category::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 199 · function

```
bool boost::histogram::axis::category::operator !=(const category<V,M,O,A> & o) const
```

AST · строки 199–201

```
200 Возвращает !operator==(o)
```

<a id="sym-1666999"></a>

## boost::histogram::axis::category::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 203 · function

```
allocator_type boost::histogram::axis::category::get_allocator() const
```

Возвращает результат vec_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает vec_.get_allocator()
```

<a id="sym-1667000"></a>

## boost::histogram::axis::category::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/axis/category.hpp, строка 206 · function

```
void boost::histogram::axis::category::serialize(Archive & ar,unsigned)
```

AST · строки 206–209

```
207 Операция — ar& make_nvp("seq", vec_)
208 Операция — ar& make_nvp("meta", this->metadata())
```

