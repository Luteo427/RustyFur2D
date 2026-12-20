# Записи 1768001–1769000

[По модулям](README.md) · [Предыдущий том](symbols-1768.md) · [Следующий том](symbols-1770.md)

<a id="sym-1768001"></a>

## boost::variant2::detail::visit_L4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2265 · function

```
Vret<R,F,V1,V2,V3,V4> boost::variant2::detail::visit_L4::operator ()(I) const
```

AST · строки 2265–2269

```
2267 Объявляет — auto f2 = bind_front( std::forward<F>(f), unsafe_get<I::value>( std::forward<V1>(v1) ) );
2268 Возвращает visit<R>( f2, std::forward<V2>(v2), std::forward<V3>(v3), std::forward<V4>(v4) )
```

<a id="sym-1768002"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2274 · function

```
detail::Vret<R,F,V1,V2,V3,V4> boost::variant2::visit(F && f,V1 && v1,V2 && v2,V3 && v3,V4 && v4)
```

AST · строки 2274–2277

```
2276 Возвращает mp11::mp_with_index<detail::variant_base_size<V1>>( v1.index(), detail::visit_L4<R, F, V1, V2, V3, V4>{ std::forward<F>(f), std::forward<V1>(v1), std::forward<V2>(v2), std::forward<V3>(v3), std::forward<V4>(v4) } )
```

<a id="sym-1768003"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2281 · function

```
detail::Vret<R,F,V1,V2,V...> boost::variant2::visit(F && f,V1 && v1,V2 && v2,V &&...v)
```

AST · строки 2281–2289

```
2283 Возвращает mp11::mp_with_index<detail::variant_base_size<V1>>( v1.index(), [&]( auto I ){ auto f2 = [&]( auto&&... a ){ return std::forward<F>(f)( unsafe_get<I.value>( std::forward<V1>(v1) ), std::forward<decltype(a)>(a)... ); }; return visit<R>( f2, std::forward<V2>(v2), std::forward<V>(v)... ); })
```

<a id="sym-1768004"></a>

## boost::variant2::visit::__anone5a09c8b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2283 · function

```
boost::variant2::visit::__anone5a09c8b0102( auto I )
```

Лямбда AST · строки 2283–2288

```
2283 Захват лямбды — [&]
2285 Объявляет — auto f2 = [&]( auto&&... a ){ return std::forward<F>(f)( unsafe_get<I.value>( std::forward<V1>(v1) ), std::forward<decltype(a)>(a)... ); };
2286 Возвращает visit<R>( f2, std::forward<V2>(v2), std::forward<V>(v)... )
```

<a id="sym-1768005"></a>

## boost::variant2::visit::__anone5a09c8b0102::__anone5a09c8b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2285 · function

```
boost::variant2::visit::__anone5a09c8b0102::__anone5a09c8b0202( auto&&... a )
```

Лямбда AST · строки 2285–2285

```
2285 Захват лямбды — [&]
2285 Возвращает std::forward<F>(f)( unsafe_get<I.value>( std::forward<V1>(v1) ), std::forward<decltype(a)>(a)... )
```

<a id="sym-1768006"></a>

## boost::variant2::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2296 · function

```
void boost::variant2::swap(variant<T...> & v,variant<T...> & w)
```

Передаёт управление v.swap с аргументами  w . Сам вызов записан как отдельная инструкция.

AST · строки 2296–2300

```
2299 Вызывает v.swap( w )
```

<a id="sym-1768007"></a>

## boost::variant2::detail::visit_by_index_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2314 · function

```
detail::Vret2<R,V,F...> boost::variant2::detail::visit_by_index_L::operator ()(I) const
```

AST · строки 2314–2317

```
2316 Возвращает std::get<I::value>( std::move(tp) )( unsafe_get<I::value>( std::forward<V>(v) ) )
```

<a id="sym-1768008"></a>

## boost::variant2::visit_by_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2322 · function

```
detail::Vret2<R,V,F...> boost::variant2::visit_by_index(V && v,F &&...f)
```

AST · строки 2322–2328

```
2324 Операция — static_assert( variant_size<V>::value == sizeof...(F), "Incorrect number of function objects" );
2326 Возвращает mp11::mp_with_index<variant_size<V>::value>( v.index(), detail::visit_by_index_L<R, V, F...>{ std::forward<V>(v), std::tuple<F&&...>( std::forward<F>(f)... ) } )
```

<a id="sym-1768009"></a>

## boost::variant2::detail::ostream_insert_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2340 · function

```
std::basic_ostream<Ch,Tr> & boost::variant2::detail::ostream_insert_L::operator ()(I) const
```

Границы Ctags · строки 2340–2343

```
2342 Возвращает os << unsafe_get<I::value>( v )
```

<a id="sym-1768010"></a>

## boost::variant2::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2357 · function

```
std::basic_ostream<Ch,Tr> & boost::variant2::operator <<(std::basic_ostream<Ch,Tr> & os,monostate const &)
```

Границы Ctags · строки 2357–2361

```
2359 Операция — os << "monostate"
2360 Возвращает os
```

<a id="sym-1768011"></a>

## boost::variant2::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2365 · function

```
std::basic_ostream<Ch,Tr> & boost::variant2::operator <<(std::basic_ostream<Ch,Tr> & os,variant<T1,T...> const & v)
```

Границы Ctags · строки 2365–2369

```
2367 Возвращает mp11::mp_with_index<1 + sizeof...(T)>( v.index(), detail::ostream_insert_L<Ch, Tr, T1, T...>{ os, v } )
```

<a id="sym-1768012"></a>

## boost::variant2::detail::hash_value_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2376 · function

```
std::size_t boost::variant2::detail::hash_value_impl_(mp11::mp_true,std::size_t index,std::size_t value)
```

AST · строки 2376–2388

```
2378 Объявляет — unsigned long long hv = 0xCBF29CE484222325ull;
2379 Объявляет — unsigned long long const prime = 0x100000001B3ull;
2381 Обновляет hv операцией ^= с index
2382 Обновляет hv операцией *= с prime
2384 Обновляет hv операцией ^= с value
2385 Обновляет hv операцией *= с prime
2387 Возвращает static_cast<std::size_t>( hv )
```

<a id="sym-1768013"></a>

## boost::variant2::detail::hash_value_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2390 · function

```
std::size_t boost::variant2::detail::hash_value_impl_(mp11::mp_false,std::size_t index,std::size_t value)
```

AST · строки 2390–2402

```
2392 Объявляет — std::size_t hv = 0x811C9DC5;
2393 Объявляет — std::size_t const prime = 0x01000193;
2395 Обновляет hv операцией ^= с index
2396 Обновляет hv операцией *= с prime
2398 Обновляет hv операцией ^= с value
2399 Обновляет hv операцией *= с prime
2401 Возвращает hv
```

<a id="sym-1768014"></a>

## boost::variant2::detail::hash_value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2404 · function

```
std::size_t boost::variant2::detail::hash_value_impl(std::size_t index,std::size_t value)
```

AST · строки 2404–2407

```
2406 Возвращает hash_value_impl_( mp11::mp_bool< (SIZE_MAX > UINT32_MAX) >(), index, value )
```

<a id="sym-1768015"></a>

## boost::variant2::detail::hash_value_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2413 · function

```
std::size_t boost::variant2::detail::hash_value_L::operator ()(I) const
```

AST · строки 2413–2421

```
2415 Объявляет — auto const & t = unsafe_get<I::value>( v );
2417 Объявляет — std::size_t index = I::value;
2418 Объявляет — std::size_t value = H<remove_cv_ref_t<decltype(t)>>()( t );
2420 Возвращает hash_value_impl( index, value )
```

<a id="sym-1768016"></a>

## boost::variant2::detail::hash_value_std

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2424 · function

```
std::size_t boost::variant2::detail::hash_value_std(variant<T...> const & v)
```

AST · строки 2424–2427

```
2426 Возвращает mp11::mp_with_index<sizeof...(T)>( v.index(), detail::hash_value_L< std::hash, variant<T...> >{ v } )
```

<a id="sym-1768017"></a>

## boost::variant2::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2431 · function

```
std::size_t boost::variant2::hash_value(monostate const &)
```

AST · строки 2431–2434

```
2433 Возвращает 0xA7EE4757u
```

<a id="sym-1768018"></a>

## boost::variant2::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2436 · function

```
std::size_t boost::variant2::hash_value(variant<T...> const & v)
```

AST · строки 2436–2439

```
2438 Возвращает mp11::mp_with_index<sizeof...(T)>( v.index(), detail::hash_value_L< boost::hash, variant<T...> >{ v } )
```

<a id="sym-1768019"></a>

## boost::variant2::detail::std_hash_impl::std_hash_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2450 · prototype

```
boost::variant2::detail::std_hash_impl::std_hash_impl()
```

Явное объявление · строки 2450–2450

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1768020"></a>

## boost::variant2::detail::std_hash_impl::std_hash_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2451 · prototype

```
boost::variant2::detail::std_hash_impl::std_hash_impl(std_hash_impl const &)
```

Явное объявление · строки 2451–2451

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1768021"></a>

## boost::variant2::detail::std_hash_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2452 · prototype

```
std_hash_impl & boost::variant2::detail::std_hash_impl::operator =(std_hash_impl const &)
```

Явное объявление · строки 2452–2452

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1768022"></a>

## boost::variant2::detail::std_hash_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2457 · function

```
std::size_t boost::variant2::detail::std_hash_impl::operator ()(V const & v) const
```

Возвращает результат detail::hash_value_std с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2457–2460

```
2459 Возвращает detail::hash_value_std( v )
```

<a id="sym-1768023"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2477 · function

```
std::size_t std::hash::operator ()(::boost::variant2::monostate const & v) const
```

Возвращает результат hash_value с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2477–2480

```
2479 Возвращает hash_value( v )
```

<a id="sym-1768024"></a>

## boost::json::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2497 · prototype

```
void boost::json::value_from(T && t,value & jv)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680772)

<a id="sym-1768025"></a>

## boost::json::try_value_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2507 · prototype

```
result_for<T,value>::type boost::json::try_value_to(value const & jv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768026"></a>

## boost::json::result_from_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2511 · prototype

```
result_for<T,value>::type boost::json::result_from_errno(int e,boost::source_location const * loc)
```

[Разбор связанной реализации](symbols-1681.md#sym-1680351)

<a id="sym-1768027"></a>

## boost::variant2::detail::tag_invoke_L1::tag_invoke_L1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2531 · function

```
boost::variant2::detail::tag_invoke_L1::tag_invoke_L1(boost::json::value & v_)
```

AST · строки 2531–2531

```
2531 Инициализирует — : v( v_ )
2531 Пустое тело функции.
```

<a id="sym-1768028"></a>

## boost::variant2::detail::tag_invoke_L1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2534 · function

```
void boost::variant2::detail::tag_invoke_L1::operator ()(T const & t) const
```

Передаёт управление boost::json::value_from с аргументами  t, v . Сам вызов записан как отдельная инструкция.

AST · строки 2534–2537

```
2536 Вызывает boost::json::value_from( t, v )
```

<a id="sym-1768029"></a>

## boost::variant2::tag_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2543 · function

```
void boost::variant2::tag_invoke(boost::json::value_from_tag const &,boost::json::value & v,variant<T...> const & w)
```

Передаёт управление visit с аргументами  detail::tag_invoke_L1{ v }, w . Сам вызов записан как отдельная инструкция.

AST · строки 2543–2546

```
2545 Вызывает visit( detail::tag_invoke_L1{ v }, w )
```

<a id="sym-1768030"></a>

## boost::variant2::detail::tag_invoke_L2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2556 · function

```
void boost::variant2::detail::tag_invoke_L2::operator ()(I) const
```

AST · строки 2556–2568

```
2558 Если ( !r )
2560   Операция — using Ti = mp11::mp_at_c<V, I::value>;
2561   Объявляет — auto r2 = boost::json::try_value_to<Ti>( v );
2563   Если ( r2 )
2565     Вызывает r.emplace( in_place_index_t<I::value>{}, std::move( *r2 ) )
```

<a id="sym-1768031"></a>

## boost::variant2::tag_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2575 · function

```
boost::json::result_for<variant<T...>,boost::json::value>::type boost::variant2::tag_invoke(boost::json::try_value_to_tag<variant<T...>> const &,boost::json::value const & v)
```

AST · строки 2575–2583

```
2577 Объявляет — static constexpr boost::source_location loc = BOOST_CURRENT_LOCATION;
2578 Объявляет — auto r = boost::json::result_from_errno< variant<T...> >( EINVAL, &loc );
2580 Вызывает mp11::mp_for_each<mp11::mp_iota_c<sizeof...(T)>>( detail::tag_invoke_L2< variant<T...> >{ v, r } )
2582 Возвращает r
```

<a id="sym-1768032"></a>

## boost::visit_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/visit_each.hpp, строка 15 · function

```
void boost::visit_each(Visitor & visitor,const T & t,long)
```

Передаёт управление visitor с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает visitor(t)
```

<a id="sym-1768033"></a>

## boost::visit_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/visit_each.hpp, строка 21 · function

```
void boost::visit_each(Visitor & visitor,const T & t)
```

Передаёт управление visit_each с аргументами visitor, t, 0. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает visit_each(visitor, t, 0)
```

<a id="sym-1768034"></a>

## boost::wave::context::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 101 · prototype

```
boost::wave::context::BOOST_CLASS_REQUIRE(IteratorT,boost,ForwardIteratorConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

Комментарий исходника

```
concept checks
the given iterator should be at least a forward iterator type
```

<a id="sym-1768035"></a>

## boost::wave::context::this_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 128 · function

```
context * boost::wave::context::this_()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 128–128

```
128 Возвращает this
```

<a id="sym-1768036"></a>

## boost::wave::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 131 · function

```
boost::wave::context::context(target_iterator_type const & first_,target_iterator_type const & last_,char const * fname="<Unknown>",HooksT const & hooks_=HooksT ())
```

AST · строки 131–155

```
133 Инициализирует — : first(first_), last(last_), filename(fname) , has_been_initialized(false) #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0 , current_filename(fname) #endif , current_relative_filename(fname) , macros(*this_()) , language(language_support( support_cpp | support_option_convert_trigraphs | support_option_emit_line_directives #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0 | support_option_include_guard_detection #endif #if BOOST_WAVE_EMIT_PRAGMA_DIRECTIVES != 0 | support_option_emit_pragma_directives #endif | support_option_insert_whitespace )) , hooks(hooks_)
154 Вызывает macros.init_predefined_macros(fname)
```

<a id="sym-1768037"></a>

## boost::wave::context::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 162 · function

```
iterator_type boost::wave::context::begin()
```

AST · строки 162–171

```
164 Объявляет — std::string fname(filename);
165 Если (filename != "<Unknown>" && filename != "<stdin>")
166   Объявляет — using namespace boost::filesystem;
167   Объявляет — path fpath(util::complete_path(path(filename)));
168   Записывает в fname значение fpath.string()
170 Возвращает iterator_type(*this, first, last, position_type(fname.c_str()))
```

<a id="sym-1768038"></a>

## boost::wave::context::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 172 · function

```
iterator_type boost::wave::context::begin(target_iterator_type const & first_,target_iterator_type const & last_)
```

AST · строки 172–183

```
176 Объявляет — std::string fname(filename);
177 Если (filename != "<Unknown>" && filename != "<stdin>")
178   Объявляет — using namespace boost::filesystem;
179   Объявляет — path fpath(util::complete_path(path(filename)));
180   Записывает в fname значение fpath.string()
182 Возвращает iterator_type(*this, first_, last_, position_type(fname.c_str()))
```

<a id="sym-1768039"></a>

## boost::wave::context::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 184 · function

```
iterator_type boost::wave::context::end() const
```

Возвращает результат iterator_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–185

```
185 Возвращает iterator_type()
```

<a id="sym-1768040"></a>

## boost::wave::context::add_include_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 188 · function

```
bool boost::wave::context::add_include_path(char const * path_)
```

Возвращает результат includes.add_include_path с аргументами path_, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–189

```
189 Возвращает includes.add_include_path(path_, false)
```

<a id="sym-1768041"></a>

## boost::wave::context::add_sysinclude_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 190 · function

```
bool boost::wave::context::add_sysinclude_path(char const * path_)
```

Возвращает результат includes.add_include_path с аргументами path_, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–191

```
191 Возвращает includes.add_include_path(path_, true)
```

<a id="sym-1768042"></a>

## boost::wave::context::set_sysinclude_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 192 · function

```
void boost::wave::context::set_sysinclude_delimiter()
```

Передаёт управление includes.set_sys_include_delimiter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает includes.set_sys_include_delimiter()
```

<a id="sym-1768043"></a>

## boost::wave::context::get_iteration_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 193 · function

```
iteration_context_stack_type::size_type boost::wave::context::get_iteration_depth() const
```

Возвращает результат iter_ctxs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–194

```
194 Возвращает iter_ctxs.size()
```

<a id="sym-1768044"></a>

## boost::wave::context::add_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 199 · function

```
bool boost::wave::context::add_macro_definition(StringT macrostring,bool is_predefined=false)
```

AST · строки 199–204

```
201 Возвращает boost::wave::util::add_macro_definition(*this, util::to_string<std::string>(macrostring), is_predefined, get_language())
```

<a id="sym-1768045"></a>

## boost::wave::context::add_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 208 · function

```
bool boost::wave::context::add_macro_definition(StringT const & name,position_type const & pos,bool has_params,std::vector<token_type> & parameters,token_sequence_type & definition,bool is_predefined=false)
```

AST · строки 208–215

```
212 Возвращает macros.add_macro( token_type(T_IDENTIFIER, util::to_string<string_type>(name), pos), has_params, parameters, definition, is_predefined)
```

<a id="sym-1768046"></a>

## boost::wave::context::is_defined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 217 · function

```
bool boost::wave::context::is_defined_macro(StringT const & str) const
```

AST · строки 217–220

```
219 Возвращает macros.is_defined(util::to_string<string_type>(str))
```

<a id="sym-1768047"></a>

## boost::wave::context::get_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 222 · function

```
bool boost::wave::context::get_macro_definition(StringT const & name,bool & has_params,bool & is_predefined,position_type & pos,std::vector<token_type> & parameters,token_sequence_type & definition) const
```

AST · строки 222–229

```
227 Возвращает macros.get_macro(util::to_string<string_type>(name), has_params, is_predefined, pos, parameters, definition)
```

<a id="sym-1768048"></a>

## boost::wave::context::remove_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 231 · function

```
bool boost::wave::context::remove_macro_definition(StringT const & undefname,bool even_predefined=false)
```

AST · строки 231–247

```
234 Объявляет — string_type name = util::to_string<string_type>(undefname);
235 Объявляет — typename string_type::size_type pos = name.find_first_not_of(" \t");
236 Если (pos != string_type::npos)
237   Объявляет — typename string_type::size_type endpos = name.find_last_not_of(" \t");
238   Записывает в name значение name.substr(pos, endpos-pos+1)
241 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
243   Вызывает includes.remove_pragma_once_header( util::to_string<std::string>(name))
246 Возвращает macros.remove_macro(name, macros.get_main_pos(), even_predefined)
```

<a id="sym-1768049"></a>

## boost::wave::context::reset_macro_definitions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 248 · function

```
void boost::wave::context::reset_macro_definitions()
```

AST · строки 248–249

```
249 Вызывает macros.reset_macromap()
249 Вызывает macros.init_predefined_macros()
```

<a id="sym-1768050"></a>

## boost::wave::context::macro_names_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 256 · function

```
name_iterator boost::wave::context::macro_names_begin()
```

Возвращает результат macros.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает macros.begin()
```

<a id="sym-1768051"></a>

## boost::wave::context::macro_names_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 257 · function

```
name_iterator boost::wave::context::macro_names_end()
```

Возвращает результат macros.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает macros.end()
```

<a id="sym-1768052"></a>

## boost::wave::context::macro_names_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 258 · function

```
const_name_iterator boost::wave::context::macro_names_begin() const
```

Возвращает результат macros.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает macros.begin()
```

<a id="sym-1768053"></a>

## boost::wave::context::macro_names_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 259 · function

```
const_name_iterator boost::wave::context::macro_names_end() const
```

Возвращает результат macros.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает macros.end()
```

<a id="sym-1768054"></a>

## boost::wave::context::add_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 263 · function

```
bool boost::wave::context::add_macro_definition(token_type const & name,bool has_params,std::vector<token_type> & parameters,token_sequence_type & definition,bool is_predefined=false)
```

Возвращает результат macros.add_macro с аргументами name, has_params, parameters, definition, is_predefined. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–269

```
267 Возвращает macros.add_macro(name, has_params, parameters, definition, is_predefined)
```

<a id="sym-1768055"></a>

## boost::wave::context::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 272 · function

```
std::string boost::wave::context::get_version()
```

AST · строки 272–276

```
274 Объявляет — boost::wave::util::predefined_macros p;
275 Возвращает util::to_string<std::string>(p.get_fullversion())
```

<a id="sym-1768056"></a>

## boost::wave::context::get_version_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 277 · function

```
std::string boost::wave::context::get_version_string()
```

AST · строки 277–281

```
279 Объявляет — boost::wave::util::predefined_macros p;
280 Возвращает util::to_string<std::string>(p.get_versionstr())
```

<a id="sym-1768057"></a>

## boost::wave::context::set_language

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 284 · function

```
void boost::wave::context::set_language(boost::wave::language_support language_,bool reset_macros=true)
```

AST · строки 284–290

```
287 Записывает в language значение language_
288 Если (reset_macros)
289   Вызывает reset_macro_definitions()
```

<a id="sym-1768058"></a>

## boost::wave::context::get_language

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 291 · function

```
boost::wave::language_support boost::wave::context::get_language() const
```

AST · строки 291–291

```
291 Возвращает language
```

<a id="sym-1768059"></a>

## boost::wave::context::get_main_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 293 · function

```
position_type & boost::wave::context::get_main_pos()
```

Возвращает результат macros.get_main_pos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–293

```
293 Возвращает macros.get_main_pos()
```

<a id="sym-1768060"></a>

## boost::wave::context::get_main_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 294 · function

```
position_type const & boost::wave::context::get_main_pos() const
```

Возвращает результат macros.get_main_pos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–294

```
294 Возвращает macros.get_main_pos()
```

<a id="sym-1768061"></a>

## boost::wave::context::set_max_include_nesting_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 297 · function

```
void boost::wave::context::set_max_include_nesting_depth(iter_size_type new_depth)
```

Передаёт управление iter_ctxs.set_max_include_nesting_depth с аргументами new_depth. Сам вызов записан как отдельная инструкция.

AST · строки 297–298

```
298 Вызывает iter_ctxs.set_max_include_nesting_depth(new_depth)
```

<a id="sym-1768062"></a>

## boost::wave::context::get_max_include_nesting_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 299 · function

```
iter_size_type boost::wave::context::get_max_include_nesting_depth() const
```

Возвращает результат iter_ctxs.get_max_include_nesting_depth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–300

```
300 Возвращает iter_ctxs.get_max_include_nesting_depth()
```

<a id="sym-1768063"></a>

## boost::wave::context::get_hooks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 303 · function

```
hook_policy_type & boost::wave::context::get_hooks()
```

Границы Ctags · строки 303–303

```
303 Возвращает hooks
```

<a id="sym-1768064"></a>

## boost::wave::context::get_hooks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 304 · function

```
hook_policy_type const & boost::wave::context::get_hooks() const
```

Границы Ctags · строки 304–304

```
304 Возвращает hooks
```

<a id="sym-1768065"></a>

## boost::wave::context::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 307 · function

```
actual_context_type & boost::wave::context::derived()
```

Границы Ctags · строки 307–308

```
308 Возвращает *static_cast<actual_context_type*>(this)
```

<a id="sym-1768066"></a>

## boost::wave::context::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 309 · function

```
actual_context_type const & boost::wave::context::derived() const
```

Границы Ctags · строки 309–310

```
310 Возвращает *static_cast<actual_context_type const*>(this)
```

<a id="sym-1768067"></a>

## boost::wave::context::get_current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 313 · function

```
boost::filesystem::path boost::wave::context::get_current_directory() const
```

Возвращает результат includes.get_current_directory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–314

```
314 Возвращает includes.get_current_directory()
```

<a id="sym-1768068"></a>

## boost::wave::context::init_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 324 · function

```
void boost::wave::context::init_context()
```

AST · строки 324–336

```
326 Если (!has_been_initialized)
327   Объявляет — std::string fname(filename);
328   Если (filename != "<Unknown>" && filename != "<stdin>")
329     Объявляет — using namespace boost::filesystem;
330     Объявляет — path fpath(util::complete_path(path(filename)));
331     Записывает в fname значение fpath.string()
332     Вызывает includes.set_current_directory(fname.c_str())
334   Записывает в has_been_initialized значение true
```

<a id="sym-1768069"></a>

## boost::wave::context::is_defined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 339 · function

```
bool boost::wave::context::is_defined_macro(IteratorT2 const & begin,IteratorT2 const & end) const
```

Возвращает результат macros.is_defined с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–340

```
340 Возвращает macros.is_defined(begin, end)
```

<a id="sym-1768070"></a>

## boost::wave::context::set_current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 343 · function

```
void boost::wave::context::set_current_directory(char const * path_)
```

Передаёт управление includes.set_current_directory с аргументами path_. Сам вызов записан как отдельная инструкция.

AST · строки 343–344

```
344 Вызывает includes.set_current_directory(path_)
```

<a id="sym-1768071"></a>

## boost::wave::context::get_if_block_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 347 · function

```
bool boost::wave::context::get_if_block_status() const
```

Возвращает результат ifblocks.get_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает ifblocks.get_status()
```

<a id="sym-1768072"></a>

## boost::wave::context::get_if_block_some_part_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 348 · function

```
bool boost::wave::context::get_if_block_some_part_status() const
```

Возвращает результат ifblocks.get_some_part_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–349

```
349 Возвращает ifblocks.get_some_part_status()
```

<a id="sym-1768073"></a>

## boost::wave::context::get_enclosing_if_block_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 350 · function

```
bool boost::wave::context::get_enclosing_if_block_status() const
```

Возвращает результат ifblocks.get_enclosing_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–351

```
351 Возвращает ifblocks.get_enclosing_status()
```

<a id="sym-1768074"></a>

## boost::wave::context::enter_if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 352 · function

```
void boost::wave::context::enter_if_block(bool new_status)
```

Передаёт управление ifblocks.enter_if_block с аргументами new_status. Сам вызов записан как отдельная инструкция.

AST · строки 352–353

```
353 Вызывает ifblocks.enter_if_block(new_status)
```

<a id="sym-1768075"></a>

## boost::wave::context::enter_elif_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 354 · function

```
bool boost::wave::context::enter_elif_block(bool new_status)
```

Возвращает результат ifblocks.enter_elif_block с аргументами new_status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–355

```
355 Возвращает ifblocks.enter_elif_block(new_status)
```

<a id="sym-1768076"></a>

## boost::wave::context::enter_else_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 356 · function

```
bool boost::wave::context::enter_else_block()
```

Возвращает результат ifblocks.enter_else_block без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает ifblocks.enter_else_block()
```

<a id="sym-1768077"></a>

## boost::wave::context::exit_if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 357 · function

```
bool boost::wave::context::exit_if_block()
```

Возвращает результат ifblocks.exit_if_block без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает ifblocks.exit_if_block()
```

<a id="sym-1768078"></a>

## boost::wave::context::get_if_block_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 358 · function

```
boost::wave::util::if_block_stack::size_type boost::wave::context::get_if_block_depth() const
```

Возвращает результат ifblocks.get_if_block_depth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–359

```
359 Возвращает ifblocks.get_if_block_depth()
```

<a id="sym-1768079"></a>

## boost::wave::context::pop_iteration_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 362 · function

```
iteration_ptr_type boost::wave::context::pop_iteration_context()
```

AST · строки 362–363

```
363 Объявляет — iteration_ptr_type top = iter_ctxs.top();
363 Вызывает iter_ctxs.pop()
363 Возвращает top
```

<a id="sym-1768080"></a>

## boost::wave::context::push_iteration_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 364 · function

```
void boost::wave::context::push_iteration_context(position_type const & act_pos,iteration_ptr_type iter_ctx)
```

Передаёт управление iter_ctxs.push с аргументами *this, act_pos, iter_ctx. Сам вызов записан как отдельная инструкция.

AST · строки 364–365

```
365 Вызывает iter_ctxs.push(*this, act_pos, iter_ctx)
```

<a id="sym-1768081"></a>

## boost::wave::context::expand_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 379 · function

```
token_type boost::wave::context::expand_tokensequence(IteratorT2 & first_,IteratorT2 const & last_,token_sequence_type & pending,token_sequence_type & expanded,bool & seen_newline,bool expand_defined=false,bool expand_has_include=false)
```

Возвращает результат macros.expand_tokensequence с аргументами first_, last_, pending, expanded, seen_newline, expand_defined, expand_has_include. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–386

```
384 Возвращает macros.expand_tokensequence(first_, last_, pending, expanded, seen_newline, expand_defined, expand_has_include)
```

<a id="sym-1768082"></a>

## boost::wave::context::expand_whole_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 389 · function

```
void boost::wave::context::expand_whole_tokensequence(IteratorT2 & first_,IteratorT2 const & last_,token_sequence_type & expanded,bool expand_defined=true,bool expand_has_include=true)
```

AST · строки 389–399

```
393 Вызывает macros.expand_whole_tokensequence( expanded, first_, last_, expand_defined, expand_has_include)
398 Вызывает boost::wave::util::impl::remove_placeholders(expanded)
```

<a id="sym-1768083"></a>

## boost::wave::context::set_current_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 405 · function

```
void boost::wave::context::set_current_filename(char const * real_name)
```

Выполняет присваивание current_filename из real_name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–406

```
406 Записывает в current_filename значение real_name
```

<a id="sym-1768084"></a>

## boost::wave::context::get_current_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 407 · function

```
std::string const & boost::wave::context::get_current_filename() const
```

Границы Ctags · строки 407–408

```
408 Возвращает current_filename
```

<a id="sym-1768085"></a>

## boost::wave::context::has_pragma_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 411 · function

```
bool boost::wave::context::has_pragma_once(std::string const & filename_)
```

Возвращает результат includes.has_pragma_once с аргументами filename_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–412

```
412 Возвращает includes.has_pragma_once(filename_)
```

<a id="sym-1768086"></a>

## boost::wave::context::add_pragma_once_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 413 · function

```
bool boost::wave::context::add_pragma_once_header(std::string const & filename_,std::string const & guard_name)
```

AST · строки 413–418

```
416 Вызывает get_hooks().detected_include_guard(derived(), filename_, guard_name)
417 Возвращает includes.add_pragma_once_header(filename_, guard_name)
```

<a id="sym-1768087"></a>

## boost::wave::context::add_pragma_once_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 419 · function

```
bool boost::wave::context::add_pragma_once_header(token_type const & pragma_,std::string const & filename_)
```

AST · строки 419–425

```
422 Вызывает get_hooks().detected_pragma_once(derived(), pragma_, filename_)
423 Возвращает includes.add_pragma_once_header(filename_, "__BOOST_WAVE_PRAGMA_ONCE__")
```

<a id="sym-1768088"></a>

## boost::wave::context::set_current_relative_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 428 · function

```
void boost::wave::context::set_current_relative_filename(char const * real_name)
```

Выполняет присваивание current_relative_filename из real_name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–429

```
429 Записывает в current_relative_filename значение real_name
```

<a id="sym-1768089"></a>

## boost::wave::context::get_current_relative_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 430 · function

```
std::string const & boost::wave::context::get_current_relative_filename() const
```

Границы Ctags · строки 430–431

```
431 Возвращает current_relative_filename
```

<a id="sym-1768090"></a>

## boost::wave::context::find_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 433 · function

```
bool boost::wave::context::find_include_file(std::string & s,std::string & d,bool is_system,char const * current_file) const
```

Возвращает результат includes.find_include_file с аргументами s, d, is_system, current_file. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–435

```
435 Возвращает includes.find_include_file(s, d, is_system, current_file)
```

<a id="sym-1768091"></a>

## boost::wave::context::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 439 · prototype

```
boost::wave::context::BOOST_STATIC_CONSTANT(unsigned int,version=0x10)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768092"></a>

## boost::wave::context::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 440 · prototype

```
boost::wave::context::BOOST_STATIC_CONSTANT(unsigned int,version_mask=0x0f)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768093"></a>

## boost::wave::context::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 445 · function

```
void boost::wave::context::save(Archive & ar,const unsigned int version) const
```

AST · строки 445–459

```
447 Объявляет — using namespace boost::serialization;
449 Объявляет — string_type cfg(BOOST_PP_STRINGIZE(BOOST_WAVE_CONFIG));
450 Объявляет — string_type kwd(BOOST_WAVE_PRAGMA_KEYWORD);
451 Объявляет — string_type strtype(BOOST_PP_STRINGIZE((BOOST_WAVE_STRINGTYPE)));
452 Операция — ar & make_nvp("config", cfg)
453 Операция — ar & make_nvp("pragma_keyword", kwd)
454 Операция — ar & make_nvp("string_type", strtype)
456 Операция — ar & make_nvp("language_options", language)
457 Операция — ar & make_nvp("macro_definitions", macros)
458 Операция — ar & make_nvp("include_settings", includes)
```

<a id="sym-1768094"></a>

## boost::wave::context::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 461 · function

```
void boost::wave::context::load(Archive & ar,const unsigned int loaded_version)
```

AST · строки 461–509

```
463 Объявляет — using namespace boost::serialization;
464 Если (version != (loaded_version & ~version_mask))
465   Вызывает BOOST_WAVE_THROW_CTX((*this), preprocess_exception, incompatible_config, "cpp_context state version", get_main_pos())
468   Завершает вызов без значения
472 Объявляет — string_type config, pragma_keyword, string_type_str;
475 Операция — ar & make_nvp("config", config)
476 Если (config != BOOST_PP_STRINGIZE(BOOST_WAVE_CONFIG))
477   Вызывает BOOST_WAVE_THROW_CTX((*this), preprocess_exception, incompatible_config, "BOOST_WAVE_CONFIG", get_main_pos())
479   Завершает вызов без значения
483 Операция — ar & make_nvp("pragma_keyword", pragma_keyword)
484 Если (pragma_keyword != BOOST_WAVE_PRAGMA_KEYWORD)
485   Вызывает BOOST_WAVE_THROW_CTX((*this), preprocess_exception, incompatible_config, "BOOST_WAVE_PRAGMA_KEYWORD", get_main_pos())
488   Завершает вызов без значения
492 Операция — ar & make_nvp("string_type", string_type_str)
493 Если (string_type_str != BOOST_PP_STRINGIZE((BOOST_WAVE_STRINGTYPE)))
494   Вызывает BOOST_WAVE_THROW_CTX((*this), preprocess_exception, incompatible_config, "BOOST_WAVE_STRINGTYPE", get_main_pos())
496   Завершает вызов без значения
499 Защищённый блок — try
501   Операция — ar & make_nvp("language_options", language)
502   Операция — ar & make_nvp("macro_definitions", macros)
503   Операция — ar & make_nvp("include_settings", includes)
505   Обработчик исключения — catch (boost::wave::preprocess_exception const& e)
507     Вызывает get_hooks().throw_exception(derived(), e)
```

<a id="sym-1768095"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 547 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=tracking_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768096"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_context.hpp, строка 563 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(unsigned int,value=version::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768097"></a>

## boost::wave::util::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 47 · function

```
char const * boost::wave::util::get_severity(int level)
```

AST · строки 47–60

```
49 Объявляет — static char const *severity_text[] = { "remark", // severity_remark "warning", // severity_warning "error", // severity_error "fatal error", // severity_fatal "command line error" // severity_commandline_error };
57 Вызывает BOOST_ASSERT(severity_remark <= level && level <= last_severity_code)
59 Возвращает severity_text[level]
```

<a id="sym-1768098"></a>

## boost::wave::cpp_exception::cpp_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 69 · function

```
boost::wave::cpp_exception::cpp_exception(std::size_t line_,std::size_t column_,char const * filename_)
```

AST · строки 69–76

```
70 Инициализирует — : line(line_), column(column_)
72 Объявляет — unsigned int off = 0;
73 Цикл с условием — while (off < sizeof(filename)-1 && *filename_)
74   Записывает в filename[off++] значение *filename_++
75 Записывает в filename[off] значение 0
```

<a id="sym-1768099"></a>

## boost::wave::cpp_exception::~cpp_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 77 · function

```
boost::wave::cpp_exception::~cpp_exception()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1768100"></a>

## boost::wave::cpp_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 79 · prototype

```
char const * boost::wave::cpp_exception::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768101"></a>

## boost::wave::cpp_exception::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 80 · prototype

```
char const * boost::wave::cpp_exception::description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768102"></a>

## boost::wave::cpp_exception::get_errorcode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 81 · prototype

```
int boost::wave::cpp_exception::get_errorcode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768103"></a>

## boost::wave::cpp_exception::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 82 · prototype

```
int boost::wave::cpp_exception::get_severity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768104"></a>

## boost::wave::cpp_exception::get_related_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 83 · prototype

```
char const * boost::wave::cpp_exception::get_related_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768105"></a>

## boost::wave::cpp_exception::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 84 · prototype

```
bool boost::wave::cpp_exception::is_recoverable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768106"></a>

## boost::wave::cpp_exception::line_no

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 86 · function

```
std::size_t boost::wave::cpp_exception::line_no() const
```

AST · строки 86–86

```
86 Возвращает line
```

<a id="sym-1768107"></a>

## boost::wave::cpp_exception::column_no

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 87 · function

```
std::size_t boost::wave::cpp_exception::column_no() const
```

AST · строки 87–87

```
87 Возвращает column
```

<a id="sym-1768108"></a>

## boost::wave::cpp_exception::file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 88 · function

```
char const * boost::wave::cpp_exception::file_name() const
```

AST · строки 88–88

```
88 Возвращает filename
```

<a id="sym-1768109"></a>

## boost::wave::preprocess_exception::preprocess_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 156 · function

```
boost::wave::preprocess_exception::preprocess_exception(char const * what_,error_code code,std::size_t line_,std::size_t column_,char const * filename_)
```

AST · строки 156–165

```
158 Инициализирует — : cpp_exception(line_, column_, filename_), code(code)
161 Объявляет — unsigned int off = 0;
162 Цикл с условием — while (off < sizeof(buffer) - 1 && *what_)
163   Записывает в buffer[off++] значение *what_++
164 Записывает в buffer[off] значение 0
```

<a id="sym-1768110"></a>

## boost::wave::preprocess_exception::~preprocess_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 166 · function

```
boost::wave::preprocess_exception::~preprocess_exception()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1768111"></a>

## boost::wave::preprocess_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 168 · function

```
char const * boost::wave::preprocess_exception::what() const
```

AST · строки 168–171

```
170 Возвращает "boost::wave::preprocess_exception"
```

<a id="sym-1768112"></a>

## boost::wave::preprocess_exception::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 172 · function

```
char const * boost::wave::preprocess_exception::description() const
```

AST · строки 172–175

```
174 Возвращает buffer
```

<a id="sym-1768113"></a>

## boost::wave::preprocess_exception::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 176 · function

```
int boost::wave::preprocess_exception::get_severity() const
```

Возвращает результат severity_level с аргументами code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает severity_level(code)
```

<a id="sym-1768114"></a>

## boost::wave::preprocess_exception::get_errorcode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 180 · function

```
int boost::wave::preprocess_exception::get_errorcode() const
```

AST · строки 180–183

```
182 Возвращает code
```

<a id="sym-1768115"></a>

## boost::wave::preprocess_exception::get_related_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 184 · function

```
char const * boost::wave::preprocess_exception::get_related_name() const
```

AST · строки 184–187

```
186 Возвращает "<unknown>"
```

<a id="sym-1768116"></a>

## boost::wave::preprocess_exception::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 188 · function

```
bool boost::wave::preprocess_exception::is_recoverable() const
```

AST · строки 188–244

```
190 Выбор ветви — switch (get_errorcode())
193   Ветка preprocess_exception::no_error
194   Ветка preprocess_exception::macro_redefinition
195   Ветка preprocess_exception::macro_insertion_error
196   Ветка preprocess_exception::bad_macro_definition
197   Ветка preprocess_exception::illegal_redefinition
198   Ветка preprocess_exception::duplicate_parameter_name
199   Ветка preprocess_exception::invalid_macroname
200   Ветка preprocess_exception::bad_include_file
201   Ветка preprocess_exception::bad_include_statement
202   Ветка preprocess_exception::bad_has_include_expression
203   Ветка preprocess_exception::ill_formed_directive
204   Ветка preprocess_exception::error_directive
205   Ветка preprocess_exception::warning_directive
206   Ветка preprocess_exception::ill_formed_expression
207   Ветка preprocess_exception::missing_matching_if
208   Ветка preprocess_exception::missing_matching_endif
209   Ветка preprocess_exception::unbalanced_if_endif
210   Ветка preprocess_exception::bad_define_statement
211   Ветка preprocess_exception::bad_define_statement_va_args
212   Ветка preprocess_exception::bad_define_statement_va_opt
213   Ветка preprocess_exception::bad_define_statement_va_opt_parens
214   Ветка preprocess_exception::bad_define_statement_va_opt_recurse
215   Ветка preprocess_exception::bad_line_statement
216   Ветка preprocess_exception::bad_line_number
217   Ветка preprocess_exception::bad_line_filename
218   Ветка preprocess_exception::bad_undefine_statement
219   Ветка preprocess_exception::division_by_zero
220   Ветка preprocess_exception::integer_overflow
221   Ветка preprocess_exception::ill_formed_integer_literal
222   Ветка preprocess_exception::ill_formed_character_literal
223   Ветка preprocess_exception::character_literal_out_of_range
224   Ветка preprocess_exception::last_line_not_terminated
225   Ветка preprocess_exception::include_nesting_too_deep
226   Ветка preprocess_exception::illegal_operator_redefinition
227   Ветка preprocess_exception::incompatible_config
228   Ветка preprocess_exception::ill_formed_pragma_option
229   Ветка preprocess_exception::ill_formed_pragma_message
230   Ветка preprocess_exception::pragma_message_directive
231     Возвращает true
233   Ветка preprocess_exception::unexpected_error
234   Ветка preprocess_exception::ill_formed_operator
235   Ветка preprocess_exception::too_few_macroarguments
236   Ветка preprocess_exception::too_many_macroarguments
237   Ветка preprocess_exception::empty_macroarguments
238   Ветка preprocess_exception::improperly_terminated_macro
239   Ветка preprocess_exception::invalid_concat
240   Ветка preprocess_exception::could_not_open_output_file
241     Выходит из ближайшего цикла или switch — break;
243 Возвращает false
```

<a id="sym-1768117"></a>

## boost::wave::preprocess_exception::error_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 246 · function

```
char const * boost::wave::preprocess_exception::error_text(int code)
```

AST · строки 246–316

```
250 Объявляет — static char const *preprocess_exception_errors[] = { "no error", // no_error "unexpected error (should not happen)", // unexpected_error "illegal macro redefinition", // macro_redefinition "macro definition failed (out of memory?)", // macro_insertion_error "could not find include file", // bad_include_file "ill formed #include directive", // bad_include_statement "ill formed __has_include expression", // bad_has_include_expression "ill formed preprocessor directive", // ill_formed_directive "encountered #error directive or #pragma wave stop()", // error_directive "encountered #warning directive", // warning_directive "ill formed preprocessor expression", // ill_formed_expression "the #if for this directive is missing", // missing_matching_if "detected at least one missing #endif directive", // missing_matching_endif "ill formed preprocessing operator", // ill_formed_operator "ill formed #define directive", // bad_define_statement "__VA_ARGS__ can only appear in the " "expansion of a C99 variadic macro", // bad_define_statement_va_args "__VA_OPT__ can only appear in the " "expansion of a C++20 variadic macro", // bad_define_statement_va_opt "__VA_OPT__ must be followed by a left " "paren in a C++20 variadic macro", // bad_define_statement_va_opt_parens "__VA_OPT__() may not contain __VA_OPT__", // bad_define_statement_va_opt_recurse "too few macro arguments", // too_few_macroarguments "too many macro arguments", // too_many_macroarguments "empty macro arguments are not supported in pure C++ mode, " "use variadics mode to allow these", // empty_macroarguments "improperly terminated macro invocation " "or replacement-list terminates in partial " "macro expansion (not supported yet)", // improperly_terminated_macro "ill formed #line directive", // bad_line_statement "line number argument of #line directive " "should consist out of decimal digits " "only and must be in range of [1..INT_MAX]", // bad_line_number "filename argument of #line directive should " "be a narrow string literal", // bad_line_filename "#undef may not be used on this predefined name", // bad_undefine_statement "invalid macro definition", // bad_macro_definition "this predefined name may not be redefined", // illegal_redefinition "duplicate macro parameter name", // duplicate_parameter_name "pasting the following two tokens does not " "give a valid preprocessing token", // invalid_concat "last line of file ends without a newline", // last_line_not_terminated "unknown or illformed pragma option", // ill_formed_pragma_option "include files nested too deep", // include_nesting_too_deep "misplaced operator defined()", // misplaced_operator "the name is already used in this scope as " "a macro or scope name", // alreadydefined_name "undefined macro or scope name may not be imported", // undefined_macroname "ill formed macro name", // invalid_macroname "qualified names are supported in C++11 mode only", // unexpected_qualified_name "division by zero in preprocessor expression", // division_by_zero "integer overflow in preprocessor expression", // integer_overflow "this cannot be used as a macro name as it is " "an operator in C++", // illegal_operator_redefinition "ill formed integer literal or integer constant too large", // ill_formed_integer_literal "ill formed character literal", // ill_formed_character_literal "unbalanced #if/#endif in include file", // unbalanced_if_endif "expression contains out of range character literal", // character_literal_out_of_range "could not open output file", // could_not_open_output_file "incompatible state information", // incompatible_config "illformed pragma message", // ill_formed_pragma_message "encountered #pragma message directive" // pragma_message_directive };
314 Вызывает BOOST_ASSERT(no_error <= code && code <= last_error_number)
315 Возвращает preprocess_exception_errors[code]
```

<a id="sym-1768118"></a>

## boost::wave::preprocess_exception::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 318 · function

```
util::severity boost::wave::preprocess_exception::severity_level(int code)
```

AST · строки 318–374

```
320 Объявляет — static util::severity preprocess_exception_severity[] = { util::severity_remark, // no_error util::severity_fatal, // unexpected_error util::severity_warning, // macro_redefinition util::severity_fatal, // macro_insertion_error util::severity_error, // bad_include_file util::severity_error, // bad_include_statement util::severity_error, // bad_has_include_expression util::severity_error, // ill_formed_directive util::severity_fatal, // error_directive util::severity_warning, // warning_directive util::severity_error, // ill_formed_expression util::severity_error, // missing_matching_if util::severity_error, // missing_matching_endif util::severity_error, // ill_formed_operator util::severity_error, // bad_define_statement util::severity_error, // bad_define_statement_va_args util::severity_error, // bad_define_statement_va_opt util::severity_error, // bad_define_statement_va_opt_parens util::severity_error, // bad_define_statement_va_opt_recurse util::severity_warning, // too_few_macroarguments util::severity_warning, // too_many_macroarguments util::severity_warning, // empty_macroarguments util::severity_error, // improperly_terminated_macro util::severity_warning, // bad_line_statement util::severity_warning, // bad_line_number util::severity_warning, // bad_line_filename util::severity_warning, // bad_undefine_statement util::severity_commandline_error, // bad_macro_definition util::severity_warning, // illegal_redefinition util::severity_error, // duplicate_parameter_name util::severity_error, // invalid_concat util::severity_warning, // last_line_not_terminated util::severity_warning, // ill_formed_pragma_option util::severity_fatal, // include_nesting_too_deep util::severity_error, // misplaced_operator util::severity_error, // alreadydefined_name util::severity_error, // undefined_macroname util::severity_error, // invalid_macroname util::severity_error, // unexpected_qualified_name util::severity_fatal, // division_by_zero util::severity_error, // integer_overflow util::severity_error, // illegal_operator_redefinition util::severity_error, // ill_formed_integer_literal util::severity_error, // ill_formed_character_literal util::severity_warning, // unbalanced_if_endif util::severity_warning, // character_literal_out_of_range util::severity_error, // could_not_open_output_file util::severity_remark, // incompatible_config util::severity_warning, // ill_formed_pragma_message util::severity_remark, // pragma_message_directive };
372 Вызывает BOOST_ASSERT(no_error <= code && code <= last_error_number)
373 Возвращает preprocess_exception_severity[code]
```

<a id="sym-1768119"></a>

## boost::wave::preprocess_exception::severity_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 375 · function

```
char const * boost::wave::preprocess_exception::severity_text(int code)
```

AST · строки 375–378

```
377 Возвращает util::get_severity(severity_level(code))
```

<a id="sym-1768120"></a>

## boost::wave::macro_handling_exception::macro_handling_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 391 · function

```
boost::wave::macro_handling_exception::macro_handling_exception(char const * what_,error_code code,std::size_t line_,std::size_t column_,char const * filename_,char const * macroname)
```

AST · строки 391–399

```
393 Инициализирует — : preprocess_exception(what_, code, line_, column_, filename_)
395 Объявляет — unsigned int off = 0;
396 Цикл с условием — while (off < sizeof(name) - 1 && *macroname)
397   Записывает в name[off++] значение *macroname++
398 Записывает в name[off] значение 0
```

<a id="sym-1768121"></a>

## boost::wave::macro_handling_exception::~macro_handling_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 400 · function

```
boost::wave::macro_handling_exception::~macro_handling_exception()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1768122"></a>

## boost::wave::macro_handling_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 402 · function

```
char const * boost::wave::macro_handling_exception::what() const
```

AST · строки 402–405

```
404 Возвращает "boost::wave::macro_handling_exception"
```

<a id="sym-1768123"></a>

## boost::wave::macro_handling_exception::get_related_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 406 · function

```
char const * boost::wave::macro_handling_exception::get_related_name() const
```

AST · строки 406–409

```
408 Возвращает name
```

<a id="sym-1768124"></a>

## boost::wave::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_exceptions.hpp, строка 425 · function

```
bool boost::wave::is_recoverable(cpp_exception const & e)
```

Возвращает результат e.is_recoverable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает e.is_recoverable()
```

<a id="sym-1768125"></a>

## boost::wave::iteration_context_policies::load_file_to_string::inner::init_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_iteration_context.hpp, строка 61 · function

```
void boost::wave::iteration_context_policies::load_file_to_string::inner::init_iterators(IterContextT & iter_ctx,PositionT const & act_pos,language_support language)
```

AST · строки 61–83

```
64 Операция — typedef typename IterContextT::iterator_type iterator_type;
67 Объявляет — boost::filesystem::ifstream instream(iter_ctx.filename.c_str());
68 Если (!instream.is_open())
69   Вызывает BOOST_WAVE_THROW_CTX(iter_ctx.ctx, preprocess_exception, bad_include_file, iter_ctx.filename.c_str(), act_pos)
71   Завершает вызов без значения
73 Вызывает instream.unsetf(std::ios::skipws)
75 Вызывает iter_ctx.instring.assign( std::istreambuf_iterator<char>(instream.rdbuf()), std::istreambuf_iterator<char>())
79 Записывает в iter_ctx.first значение iterator_type( iter_ctx.instring.begin(), iter_ctx.instring.end(), PositionT(iter_ctx.filename), language)
82 Записывает в iter_ctx.last значение iterator_type()
```

<a id="sym-1768126"></a>

## boost::wave::base_iteration_context::base_iteration_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_iteration_context.hpp, строка 105 · function

```
boost::wave::base_iteration_context::base_iteration_context(ContextT & ctx_,BOOST_WAVE_STRINGTYPE const & fname,std::size_t if_block_depth=0)
```

AST · строки 105–110

```
107 Инициализирует — : real_filename(fname), real_relative_filename(fname), filename(fname), line(1), emitted_lines(0), if_block_depth(if_block_depth), ctx(ctx_), type(main_file)
110 Пустое тело функции.
```

<a id="sym-1768127"></a>

## boost::wave::base_iteration_context::base_iteration_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_iteration_context.hpp, строка 111 · function

```
boost::wave::base_iteration_context::base_iteration_context(ContextT & ctx_,IteratorT const & first_,IteratorT const & last_,BOOST_WAVE_STRINGTYPE const & fname,std::size_t if_block_depth=0,file_type type_=main_file)
```

AST · строки 111–119

```
115 Инициализирует — : first(first_), last(last_), real_filename(fname), real_relative_filename(fname), filename(fname), line(1), emitted_lines(0), if_block_depth(if_block_depth), ctx(ctx_), type(type_)
119 Пустое тело функции.
```

<a id="sym-1768128"></a>

## boost::wave::iteration_context::iteration_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_iteration_context.hpp, строка 151 · function

```
boost::wave::iteration_context::iteration_context(ContextT & ctx,BOOST_WAVE_STRINGTYPE const & fname,position_type const & act_pos,boost::wave::language_support language_,typename base_type::file_type type=base_type::main_file)
```

AST · строки 151–159

```
155 Инициализирует — : base_iteration_context<ContextT, IteratorT>(ctx, fname, type)
157 Вызывает InputPolicyT::template inner<self_type>::init_iterators( *this, act_pos, language_)
```

<a id="sym-1768129"></a>

## boost::wave::util::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_throw.hpp, строка 27 · function

```
void boost::wave::util::throw_(typename Exception::error_code code,S1 msg,Pos const & pos)
```

AST · строки 27–38

```
29 Объявляет — std::strstream stream;
30 Операция — stream << Exception::severity_text(code) << ": " << Exception::error_text(code)
32 Если (msg[0] != 0)
33   Операция — stream << ": " << msg
34 Операция — stream << std::ends
35 Объявляет — std::string throwmsg = stream.str();
35 Вызывает stream.freeze(false)
36 Вызывает boost::throw_exception(Exception(throwmsg.c_str(), code, pos.get_line(), pos.get_column(), pos.get_file().c_str()))
```

<a id="sym-1768130"></a>

## boost::wave::util::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_throw.hpp, строка 41 · function

```
void boost::wave::util::throw_(Context & ctx,typename Exception::error_code code,S1 msg,Pos const & pos)
```

AST · строки 41–54

```
44 Объявляет — std::strstream stream;
45 Операция — stream << Exception::severity_text(code) << ": " << Exception::error_text(code)
47 Если (msg[0] != 0)
48   Операция — stream << ": " << msg
49 Операция — stream << std::ends
50 Объявляет — std::string throwmsg = stream.str();
50 Вызывает stream.freeze(false)
51 Вызывает ctx.get_hooks().throw_exception(ctx.derived(), Exception(throwmsg.c_str(), code, pos.get_line(), pos.get_column(), pos.get_file().c_str()))
```

<a id="sym-1768131"></a>

## boost::wave::util::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_throw.hpp, строка 57 · function

```
void boost::wave::util::throw_(typename Exception::error_code code,S1 msg,Pos const & pos,S2 name)
```

AST · строки 57–69

```
60 Объявляет — std::strstream stream;
61 Операция — stream << Exception::severity_text(code) << ": " << Exception::error_text(code)
63 Если (msg[0] != 0)
64   Операция — stream << ": " << msg
65 Операция — stream << std::ends
66 Объявляет — std::string throwmsg = stream.str();
66 Вызывает stream.freeze(false)
67 Вызывает boost::throw_exception(Exception(throwmsg.c_str(), code, pos.get_line(), pos.get_column(), pos.get_file().c_str(), name))
```

<a id="sym-1768132"></a>

## boost::wave::util::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpp_throw.hpp, строка 73 · function

```
void boost::wave::util::throw_(Context & ctx,typename Exception::error_code code,S1 msg,Pos const & pos,S2 name)
```

AST · строки 73–86

```
76 Объявляет — std::strstream stream;
77 Операция — stream << Exception::severity_text(code) << ": " << Exception::error_text(code)
79 Если (msg[0] != 0)
80   Операция — stream << ": " << msg
81 Операция — stream << std::ends
82 Объявляет — std::string throwmsg = stream.str();
82 Вызывает stream.freeze(false)
83 Вызывает ctx.get_hooks().throw_exception(ctx.derived(), Exception(throwmsg.c_str(), code, pos.get_line(), pos.get_column(), pos.get_file().c_str(), name))
```

<a id="sym-1768133"></a>

## boost::wave::cpplexer::impl::is_trigraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/convert_trigraphs.hpp, строка 36 · function

```
bool boost::wave::cpplexer::impl::is_trigraph(StringT const & trigraph)
```

AST · строки 36–52

```
38 Если (trigraph.size() < 3 || '?' != trigraph[0] || '?' != trigraph[1])
39   Возвращает false
41 Выбор ветви — switch (trigraph[2])
42   Ветка '\''
42   Ветка '='
42   Ветка '/'
42   Ветка '('
43   Ветка ')'
43   Ветка '<'
43   Ветка '>'
43   Ветка '!'
44   Ветка '-'
45     Выходит из ближайшего цикла или switch — break;
47   Ветка default
48     Возвращает false
51 Возвращает true
```

<a id="sym-1768134"></a>

## boost::wave::cpplexer::impl::convert_trigraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/convert_trigraphs.hpp, строка 67 · function

```
StringT boost::wave::cpplexer::impl::convert_trigraph(StringT const & trigraph)
```

AST · строки 67–85

```
69 Объявляет — StringT result (trigraph);
71 Если (is_trigraph(trigraph))
72   Выбор ветви — switch (trigraph[2])
73     Ветка '\''
73       Записывает в result значение "^"
73       Выходит из ближайшего цикла или switch — break;
74     Ветка '='
74       Записывает в result значение "#"
74       Выходит из ближайшего цикла или switch — break;
75     Ветка '/'
75       Записывает в result значение "\\"
75       Выходит из ближайшего цикла или switch — break;
76     Ветка '('
76       Записывает в result значение "["
76       Выходит из ближайшего цикла или switch — break;
77     Ветка ')'
77       Записывает в result значение "]"
77       Выходит из ближайшего цикла или switch — break;
78     Ветка '<'
78       Записывает в result значение "{"
78       Выходит из ближайшего цикла или switch — break;
79     Ветка '>'
79       Записывает в result значение "}"
79       Выходит из ближайшего цикла или switch — break;
80     Ветка '!'
80       Записывает в result значение "|"
80       Выходит из ближайшего цикла или switch — break;
81     Ветка '-'
81       Записывает в result значение "~"
81       Выходит из ближайшего цикла или switch — break;
84 Возвращает result
```

<a id="sym-1768135"></a>

## boost::wave::cpplexer::impl::convert_trigraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/convert_trigraphs.hpp, строка 100 · function

```
StringT boost::wave::cpplexer::impl::convert_trigraphs(StringT const & value)
```

AST · строки 100–124

```
102 Объявляет — StringT result;
103 Объявляет — typename StringT::size_type pos = 0;
104 Объявляет — typename StringT::size_type pos1 = value.find_first_of ("?", 0);
105 Если (StringT::npos != pos1)
106   Тело цикла — do
107     Обновляет result операцией += с value.substr(pos, pos1-pos)
108     Объявляет — StringT trigraph (value.substr(pos1));
109     Если (is_trigraph(trigraph))
110       Обновляет result операцией += с convert_trigraph(trigraph)
111       Записывает в pos1 значение value.find_first_of ("?", pos = pos1+3)
113     Иначе
114       Обновляет result операцией += с value[pos1]
115       Записывает в pos1 значение value.find_first_of ("?", pos = pos1+1)
106   Условие продолжения — (StringT::npos != pos1)
118   Обновляет result операцией += с value.substr(pos)
120 Иначе
121   Записывает в result значение value
123 Возвращает result
```

<a id="sym-1768136"></a>

## boost::wave::cpplexer::lex_input_interface::lex_input_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface.hpp, строка 49 · function

```
boost::wave::cpplexer::lex_input_interface::lex_input_interface()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1768137"></a>

## boost::wave::cpplexer::lex_input_interface::~lex_input_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface.hpp, строка 50 · function

```
boost::wave::cpplexer::lex_input_interface::~lex_input_interface()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1768138"></a>

## boost::wave::cpplexer::lex_input_interface::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface.hpp, строка 52 · prototype

```
TokenT & boost::wave::cpplexer::lex_input_interface::get(TokenT &)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1768139"></a>

## boost::wave::cpplexer::lex_input_interface::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface.hpp, строка 53 · prototype

```
void boost::wave::cpplexer::lex_input_interface::set_position(position_type const & pos)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1768140"></a>

## boost::wave::cpplexer::lex_input_interface::has_include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface.hpp, строка 55 · prototype

```
bool boost::wave::cpplexer::lex_input_interface::has_include_guards(std::string & guard_name) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1768141"></a>

## boost::wave::cpplexer::new_lexer_gen::new_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface_generator.hpp, строка 60 · prototype

```
lex_input_interface<TokenT> * boost::wave::cpplexer::new_lexer_gen::new_lexer(IteratorT const & first,IteratorT const & last,PositionT const & pos,boost::wave::language_support language)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768142"></a>

## boost::wave::cpplexer::lex_input_interface_generator::lex_input_interface_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface_generator.hpp, строка 80 · function

```
boost::wave::cpplexer::lex_input_interface_generator::lex_input_interface_generator()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1768143"></a>

## boost::wave::cpplexer::lex_input_interface_generator::~lex_input_interface_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface_generator.hpp, строка 81 · function

```
boost::wave::cpplexer::lex_input_interface_generator::~lex_input_interface_generator()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1768144"></a>

## boost::wave::cpplexer::lex_input_interface_generator::new_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_interface_generator.hpp, строка 88 · function

```
lex_input_interface<TokenT> * boost::wave::cpplexer::lex_input_interface_generator::new_lexer(IteratorT const & first,IteratorT const & last,position_type const & pos,boost::wave::language_support language)
```

AST · строки 88–93

```
91 Возвращает new_lexer_gen<IteratorT, position_type, TokenT>::new_lexer ( first, last, pos, language)
```

<a id="sym-1768145"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::lex_iterator_functor_shim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 59 · function

```
boost::wave::cpplexer::impl::lex_iterator_functor_shim::lex_iterator_functor_shim()
```

Границы Ctags · строки 59–63

```
63 Пустое тело функции.
```

<a id="sym-1768146"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 66 · function

```
lex_iterator_functor_shim & boost::wave::cpplexer::impl::lex_iterator_functor_shim::operator =(lex_iterator_functor_shim const & rhs)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 66–67

```
67 Возвращает *this
```

<a id="sym-1768147"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 78 · function

```
result_type & boost::wave::cpplexer::impl::lex_iterator_functor_shim::get_next(MultiPass & mp,result_type & result)
```

Границы Ctags · строки 78–81

```
80 Возвращает mp.shared()->ftor->get(result)
```

<a id="sym-1768148"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 86 · function

```
void boost::wave::cpplexer::impl::lex_iterator_functor_shim::destroy(MultiPass & mp)
```

AST · строки 86–89

```
88 Операция — delete mp.shared()->ftor
```

<a id="sym-1768149"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 92 · function

```
void boost::wave::cpplexer::impl::lex_iterator_functor_shim::set_position(MultiPass & mp,position_type const & pos)
```

AST · строки 92–95

```
94 Вызывает mp.shared()->ftor->set_position(pos)
```

<a id="sym-1768150"></a>

## boost::wave::cpplexer::impl::lex_iterator_functor_shim::has_include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 98 · function

```
bool boost::wave::cpplexer::impl::lex_iterator_functor_shim::has_include_guards(MultiPass & mp,std::string & guard_name)
```

AST · строки 98–101

```
100 Возвращает mp.shared()->ftor->has_include_guards(guard_name)
```

<a id="sym-1768151"></a>

## boost::wave::cpplexer::lex_iterator::lex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 183 · function

```
boost::wave::cpplexer::lex_iterator::lex_iterator()
```

AST · строки 183–184

```
184 Пустое тело функции.
```

<a id="sym-1768152"></a>

## boost::wave::cpplexer::lex_iterator::lex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 187 · function

```
boost::wave::cpplexer::lex_iterator::lex_iterator(IteratorT const & first,IteratorT const & last,typename TokenT::position_type const & pos,boost::wave::language_support language)
```

AST · строки 187–197

```
190 Инициализирует — : base_type( functor_data_type( unique_functor_type(), lex_input_interface_generator<TokenT> ::new_lexer(first, last, pos, language) ) )
197 Пустое тело функции.
```

<a id="sym-1768153"></a>

## boost::wave::cpplexer::lex_iterator::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 199 · function

```
void boost::wave::cpplexer::lex_iterator::set_position(typename TokenT::position_type const & pos)
```

AST · строки 199–218

```
201 Операция — typedef typename TokenT::position_type position_type;
204 Объявляет — token_type const& currtoken = this->base_type::dereference(*this);
205 Объявляет — position_type currpos = currtoken.get_position();
207 Вызывает currpos.set_file(pos.get_file())
208 Вызывает currpos.set_line(pos.get_line())
209 Вызывает const_cast<token_type&>(currtoken).set_position(currpos)
212 Если (token_type::string_type::npos != currtoken.get_value().find_first_of('\n'))
215   Вызывает currpos.set_line(pos.get_line() + 1)
217 Вызывает unique_functor_type::set_position(*this, currpos)
```

<a id="sym-1768154"></a>

## boost::wave::cpplexer::lex_iterator::has_include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_iterator.hpp, строка 224 · function

```
bool boost::wave::cpplexer::lex_iterator::has_include_guards(std::string & guard_name) const
```

Возвращает результат unique_functor_type::has_include_guards с аргументами *this, guard_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает unique_functor_type::has_include_guards(*this, guard_name)
```

<a id="sym-1768155"></a>

## boost::wave::cpplexer::impl::token_data::token_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 49 · function

```
boost::wave::cpplexer::impl::token_data::token_data()
```

AST · строки 49–51

```
50 Инициализирует — : id(T_EOI), refcnt(1)
51 Пустое тело функции.
```

<a id="sym-1768156"></a>

## boost::wave::cpplexer::impl::token_data::token_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 54 · function

```
boost::wave::cpplexer::impl::token_data::token_data(int)
```

AST · строки 54–56

```
55 Инициализирует — : id(T_UNKNOWN), refcnt(1)
56 Пустое тело функции.
```

<a id="sym-1768157"></a>

## boost::wave::cpplexer::impl::token_data::token_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 58 · function

```
boost::wave::cpplexer::impl::token_data::token_data(token_id id_,string_type const & value_,position_type const & pos_,optional<position_type> const & expand_pos_=boost::none)
```

AST · строки 58–62

```
61 Инициализирует — : id(id_), value(value_), pos(pos_), expand_pos(expand_pos_), refcnt(1)
62 Пустое тело функции.
```

<a id="sym-1768158"></a>

## boost::wave::cpplexer::impl::token_data::token_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 64 · function

```
boost::wave::cpplexer::impl::token_data::token_data(token_data const & rhs)
```

AST · строки 64–66

```
65 Инициализирует — : id(rhs.id), value(rhs.value), pos(rhs.pos), expand_pos(rhs.expand_pos), refcnt(1)
66 Пустое тело функции.
```

<a id="sym-1768159"></a>

## boost::wave::cpplexer::impl::token_data::~token_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 68 · function

```
boost::wave::cpplexer::impl::token_data::~token_data()
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1768160"></a>

## boost::wave::cpplexer::impl::token_data::addref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 71 · function

```
std::size_t boost::wave::cpplexer::impl::token_data::addref()
```

AST · строки 71–71

```
71 Возвращает ++refcnt
```

<a id="sym-1768161"></a>

## boost::wave::cpplexer::impl::token_data::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 72 · function

```
std::size_t boost::wave::cpplexer::impl::token_data::release()
```

AST · строки 72–72

```
72 Возвращает --refcnt
```

<a id="sym-1768162"></a>

## boost::wave::cpplexer::impl::token_data::get_refcnt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 73 · function

```
std::size_t boost::wave::cpplexer::impl::token_data::get_refcnt() const
```

AST · строки 73–73

```
73 Возвращает refcnt
```

<a id="sym-1768163"></a>

## boost::wave::cpplexer::impl::token_data::operator token_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 76 · function

```
boost::wave::cpplexer::impl::token_data::operator token_id() const
```

Границы Ctags · строки 76–76

```
76 Возвращает id
```

<a id="sym-1768164"></a>

## boost::wave::cpplexer::impl::token_data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 77 · function

```
string_type const & boost::wave::cpplexer::impl::token_data::get_value() const
```

Границы Ctags · строки 77–77

```
77 Возвращает value
```

<a id="sym-1768165"></a>

## boost::wave::cpplexer::impl::token_data::get_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 78 · function

```
position_type const & boost::wave::cpplexer::impl::token_data::get_position() const
```

Границы Ctags · строки 78–78

```
78 Возвращает pos
```

<a id="sym-1768166"></a>

## boost::wave::cpplexer::impl::token_data::get_expand_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 79 · function

```
position_type const & boost::wave::cpplexer::impl::token_data::get_expand_position() const
```

Границы Ctags · строки 79–85

```
81 Если (expand_pos)
82   Возвращает *expand_pos
83 Иначе
84   Возвращает pos
```

<a id="sym-1768167"></a>

## boost::wave::cpplexer::impl::token_data::set_token_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 87 · function

```
void boost::wave::cpplexer::impl::token_data::set_token_id(token_id id_)
```

Выполняет присваивание id из id_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в id значение id_
```

<a id="sym-1768168"></a>

## boost::wave::cpplexer::impl::token_data::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 88 · function

```
void boost::wave::cpplexer::impl::token_data::set_value(string_type const & value_)
```

Выполняет присваивание value из value_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в value значение value_
```

<a id="sym-1768169"></a>

## boost::wave::cpplexer::impl::token_data::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 89 · function

```
void boost::wave::cpplexer::impl::token_data::set_position(position_type const & pos_)
```

Выполняет присваивание pos из pos_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в pos значение pos_
```

<a id="sym-1768170"></a>

## boost::wave::cpplexer::impl::token_data::set_expand_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 90 · function

```
void boost::wave::cpplexer::impl::token_data::set_expand_position(position_type const & pos_)
```

Выполняет присваивание expand_pos из pos_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в expand_pos значение pos_
```

<a id="sym-1768171"></a>

## boost::wave::cpplexer::impl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 92 · function

```
bool boost::wave::cpplexer::impl::operator ==(token_data const & lhs,token_data const & rhs)
```

AST · строки 92–97

```
96 Возвращает (lhs.id == rhs.id && lhs.value == rhs.value) ? true : false
```

<a id="sym-1768172"></a>

## boost::wave::cpplexer::impl::token_data::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 99 · function

```
void boost::wave::cpplexer::impl::token_data::init(token_id id_,string_type const & value_,position_type const & pos_)
```

AST · строки 99–105

```
101 Вызывает BOOST_ASSERT(refcnt == 1)
102 Записывает в id значение id_
103 Записывает в value значение value_
104 Записывает в pos значение pos_
```

<a id="sym-1768173"></a>

## boost::wave::cpplexer::impl::token_data::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 107 · function

```
void boost::wave::cpplexer::impl::token_data::init(token_data const & rhs)
```

AST · строки 107–113

```
109 Вызывает BOOST_ASSERT(refcnt == 1)
110 Записывает в id значение rhs.id
111 Записывает в value значение rhs.value
112 Записывает в pos значение rhs.pos
```

<a id="sym-1768174"></a>

## boost::wave::cpplexer::impl::token_data::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 115 · prototype

```
void * boost::wave::cpplexer::impl::token_data::operator new(std::size_t size)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768178)

<a id="sym-1768175"></a>

## boost::wave::cpplexer::impl::token_data::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 116 · prototype

```
void boost::wave::cpplexer::impl::token_data::operator delete(void * p,std::size_t size)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768179)

<a id="sym-1768176"></a>

## boost::wave::cpplexer::impl::token_data::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 120 · function

```
void boost::wave::cpplexer::impl::token_data::print(std::ostream & stream) const
```

AST · строки 120–133

```
122 Операция — stream << get_token_name(id) << "("
123 Цикл — for (std::size_t i = 0; i < value.size(); ++i)
124   Выбор ветви — switch (value[i])
125     Ветка '\r'
125       Операция — stream << "\\r"
125       Выходит из ближайшего цикла или switch — break;
126     Ветка '\n'
126       Операция — stream << "\\n"
126       Выходит из ближайшего цикла или switch — break;
127     Ветка default
128       Операция — stream << value[i]
129       Выходит из ближайшего цикла или switch — break;
132 Операция — stream << ")"
```

<a id="sym-1768177"></a>

## boost::wave::cpplexer::impl::token_data::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 139 · function

```
void boost::wave::cpplexer::impl::token_data::serialize(Archive & ar,const unsigned int version)
```

AST · строки 139–145

```
141 Объявляет — using namespace boost::serialization;
142 Операция — ar & make_nvp("id", id)
143 Операция — ar & make_nvp("value", value)
144 Операция — ar & make_nvp("position", pos)
```

<a id="sym-1768178"></a>

## boost::wave::cpplexer::impl::token_data::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 161 · function

```
void * boost::wave::cpplexer::impl::token_data::operator new(std::size_t size)
```

AST · строки 161–172

```
163 Вызывает BOOST_ASSERT(sizeof(token_data<StringTypeT, PositionT>) == size)
164 Операция — typedef boost::singleton_pool< token_data_tag, sizeof(token_data<StringTypeT, PositionT>) > pool_type;
168 Объявляет — void *ret = pool_type::malloc();
169 Если (0 == ret)
170   Вызывает boost::throw_exception(std::bad_alloc())
171 Возвращает ret
```

<a id="sym-1768179"></a>

## boost::wave::cpplexer::impl::token_data::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 176 · function

```
void boost::wave::cpplexer::impl::token_data::operator delete(void * p,std::size_t size)
```

AST · строки 176–185

```
178 Вызывает BOOST_ASSERT(sizeof(token_data<StringTypeT, PositionT>) == size)
179 Операция — typedef boost::singleton_pool< token_data_tag, sizeof(token_data<StringTypeT, PositionT>) > pool_type;
183 Если (0 != p)
184   Вызывает pool_type::free(p)
```

<a id="sym-1768180"></a>

## boost::wave::cpplexer::lex_token::lex_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 212 · function

```
boost::wave::cpplexer::lex_token::lex_token()
```

AST · строки 212–214

```
213 Инициализирует — : data(0)
214 Пустое тело функции.
```

<a id="sym-1768181"></a>

## boost::wave::cpplexer::lex_token::lex_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 217 · function

```
boost::wave::cpplexer::lex_token::lex_token(int)
```

AST · строки 217–219

```
218 Инициализирует — : data(new data_type(0))
219 Пустое тело функции.
```

<a id="sym-1768182"></a>

## boost::wave::cpplexer::lex_token::lex_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 221 · function

```
boost::wave::cpplexer::lex_token::lex_token(lex_token const & rhs)
```

AST · строки 221–226

```
222 Инициализирует — : data(rhs.data)
224 Если (0 != data)
225   Вызывает data->addref()
```

<a id="sym-1768183"></a>

## boost::wave::cpplexer::lex_token::lex_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 228 · function

```
boost::wave::cpplexer::lex_token::lex_token(token_id id_,string_type const & value_,PositionT const & pos_)
```

AST · строки 228–230

```
229 Инициализирует — : data(new data_type(id_, value_, pos_))
230 Пустое тело функции.
```

<a id="sym-1768184"></a>

## boost::wave::cpplexer::lex_token::~lex_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 232 · function

```
boost::wave::cpplexer::lex_token::~lex_token()
```

AST · строки 232–237

```
234 Если (0 != data && 0 == data->release())
235   Операция — delete data
236 Записывает в data значение 0
```

<a id="sym-1768185"></a>

## boost::wave::cpplexer::lex_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 239 · function

```
lex_token & boost::wave::cpplexer::lex_token::operator =(lex_token const & rhs)
```

Границы Ctags · строки 239–250

```
241 Если (&rhs != this)
242   Если (0 != data && 0 == data->release())
243     Операция — delete data
245   Записывает в data значение rhs.data
246   Если (0 != data)
247     Вызывает data->addref()
249 Возвращает *this
```

<a id="sym-1768186"></a>

## boost::wave::cpplexer::lex_token::operator token_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 253 · function

```
boost::wave::cpplexer::lex_token::operator token_id() const
```

Границы Ctags · строки 253–253

```
253 Возвращает 0 != data ? token_id(*data) : T_EOI
```

<a id="sym-1768187"></a>

## boost::wave::cpplexer::lex_token::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 254 · function

```
string_type const & boost::wave::cpplexer::lex_token::get_value() const
```

Возвращает результат data->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–254

```
254 Возвращает data->get_value()
```

<a id="sym-1768188"></a>

## boost::wave::cpplexer::lex_token::get_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 255 · function

```
position_type const & boost::wave::cpplexer::lex_token::get_position() const
```

Возвращает результат data->get_position без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает data->get_position()
```

<a id="sym-1768189"></a>

## boost::wave::cpplexer::lex_token::get_expand_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 256 · function

```
position_type const & boost::wave::cpplexer::lex_token::get_expand_position() const
```

Возвращает результат data->get_expand_position без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–256

```
256 Возвращает data->get_expand_position()
```

<a id="sym-1768190"></a>

## boost::wave::cpplexer::lex_token::is_eoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 257 · function

```
bool boost::wave::cpplexer::lex_token::is_eoi() const
```

AST · строки 257–257

```
257 Возвращает 0 == data || token_id(*data) == T_EOI
```

<a id="sym-1768191"></a>

## boost::wave::cpplexer::lex_token::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 258 · function

```
bool boost::wave::cpplexer::lex_token::is_valid() const
```

AST · строки 258–258

```
258 Возвращает 0 != data && token_id(*data) != T_UNKNOWN
```

<a id="sym-1768192"></a>

## boost::wave::cpplexer::lex_token::set_token_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 260 · function

```
void boost::wave::cpplexer::lex_token::set_token_id(token_id id_)
```

AST · строки 260–260

```
260 Вызывает make_unique()
260 Вызывает data->set_token_id(id_)
```

<a id="sym-1768193"></a>

## boost::wave::cpplexer::lex_token::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 261 · function

```
void boost::wave::cpplexer::lex_token::set_value(string_type const & value_)
```

AST · строки 261–261

```
261 Вызывает make_unique()
261 Вызывает data->set_value(value_)
```

<a id="sym-1768194"></a>

## boost::wave::cpplexer::lex_token::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 262 · function

```
void boost::wave::cpplexer::lex_token::set_position(position_type const & pos_)
```

AST · строки 262–262

```
262 Вызывает make_unique()
262 Вызывает data->set_position(pos_)
```

<a id="sym-1768195"></a>

## boost::wave::cpplexer::lex_token::set_expand_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 263 · function

```
void boost::wave::cpplexer::lex_token::set_expand_position(position_type const & pos_)
```

AST · строки 263–263

```
263 Вызывает make_unique()
263 Вызывает data->set_expand_position(pos_)
```

<a id="sym-1768196"></a>

## boost::wave::cpplexer::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 265 · function

```
bool boost::wave::cpplexer::operator ==(lex_token const & lhs,lex_token const & rhs)
```

AST · строки 265–272

```
267 Если (0 == rhs.data)
268   Возвращает 0 == lhs.data
269 Если (0 == lhs.data)
270   Возвращает false
271 Возвращает *(lhs.data) == *(rhs.data)
```

<a id="sym-1768197"></a>

## boost::wave::cpplexer::lex_token::get_token_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 277 · function

```
int boost::wave::cpplexer::lex_token::get_token_id(lex_token const & t)
```

Возвращает результат token_id с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–278

```
278 Возвращает token_id(t)
```

<a id="sym-1768198"></a>

## boost::wave::cpplexer::lex_token::get_token_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 279 · function

```
string_type boost::wave::cpplexer::lex_token::get_token_value(lex_token const & t)
```

Возвращает результат t.get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–280

```
280 Возвращает t.get_value()
```

<a id="sym-1768199"></a>

## boost::wave::cpplexer::lex_token::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 285 · function

```
void boost::wave::cpplexer::lex_token::print(std::ostream & stream) const
```

Передаёт управление data->print с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает data->print(stream)
```

<a id="sym-1768200"></a>

## boost::wave::cpplexer::lex_token::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 295 · function

```
void boost::wave::cpplexer::lex_token::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление data->serialize с аргументами ar, version. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает data->serialize(ar, version)
```

<a id="sym-1768201"></a>

## boost::wave::cpplexer::lex_token::make_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 302 · function

```
void boost::wave::cpplexer::lex_token::make_unique()
```

AST · строки 302–311

```
304 Если (1 == data->get_refcnt())
305   Завершает вызов без значения
307 Объявляет — data_type* newdata = new data_type(*data) ;
309 Вызывает data->release()
310 Записывает в data значение newdata
```

<a id="sym-1768202"></a>

## boost::wave::cpplexer::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 323 · function

```
bool boost::wave::cpplexer::token_is_valid(lex_token<Position> const & t)
```

Возвращает результат t.is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает t.is_valid()
```

<a id="sym-1768203"></a>

## boost::wave::cpplexer::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpp_lex_token.hpp, строка 332 · function

```
std::ostream & boost::wave::cpplexer::operator <<(std::ostream & stream,lex_token<PositionT> const & object)
```

AST · строки 332–336

```
334 Вызывает object.print(stream)
335 Возвращает stream
```

<a id="sym-1768204"></a>

## boost::wave::cpplexer::util::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 115 · function

```
char const * boost::wave::cpplexer::util::get_severity(severity level)
```

AST · строки 115–126

```
117 Объявляет — static char const *severity_text[] = { "remark", // severity_remark "warning", // severity_warning "error", // severity_error "fatal error" // severity_fatal };
124 Вызывает BOOST_ASSERT(severity_remark <= level && level <= severity_fatal)
125 Возвращает severity_text[level]
```

<a id="sym-1768205"></a>

## boost::wave::cpplexer::cpplexer_exception::cpplexer_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 135 · function

```
boost::wave::cpplexer::cpplexer_exception::cpplexer_exception(std::size_t line_,std::size_t column_,char const * filename_)
```

AST · строки 135–142

```
136 Инициализирует — : line(line_), column(column_)
138 Объявляет — unsigned int off = 0;
139 Цикл с условием — while (off < sizeof(filename)-1 && *filename_)
140   Записывает в filename[off++] значение *filename_++
141 Записывает в filename[off] значение 0
```

<a id="sym-1768206"></a>

## boost::wave::cpplexer::cpplexer_exception::~cpplexer_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 143 · function

```
boost::wave::cpplexer::cpplexer_exception::~cpplexer_exception()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1768207"></a>

## boost::wave::cpplexer::cpplexer_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 145 · prototype

```
char const * boost::wave::cpplexer::cpplexer_exception::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768208"></a>

## boost::wave::cpplexer::cpplexer_exception::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 146 · prototype

```
char const * boost::wave::cpplexer::cpplexer_exception::description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768209"></a>

## boost::wave::cpplexer::cpplexer_exception::get_errorcode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 147 · prototype

```
int boost::wave::cpplexer::cpplexer_exception::get_errorcode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768210"></a>

## boost::wave::cpplexer::cpplexer_exception::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 148 · prototype

```
int boost::wave::cpplexer::cpplexer_exception::get_severity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768211"></a>

## boost::wave::cpplexer::cpplexer_exception::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 149 · prototype

```
bool boost::wave::cpplexer::cpplexer_exception::is_recoverable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768212"></a>

## boost::wave::cpplexer::cpplexer_exception::line_no

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 151 · function

```
std::size_t boost::wave::cpplexer::cpplexer_exception::line_no() const
```

AST · строки 151–151

```
151 Возвращает line
```

<a id="sym-1768213"></a>

## boost::wave::cpplexer::cpplexer_exception::column_no

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 152 · function

```
std::size_t boost::wave::cpplexer::cpplexer_exception::column_no() const
```

AST · строки 152–152

```
152 Возвращает column
```

<a id="sym-1768214"></a>

## boost::wave::cpplexer::cpplexer_exception::file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 153 · function

```
char const * boost::wave::cpplexer::cpplexer_exception::file_name() const
```

AST · строки 153–153

```
153 Возвращает filename
```

<a id="sym-1768215"></a>

## boost::wave::cpplexer::lexing_exception::lexing_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 177 · function

```
boost::wave::cpplexer::lexing_exception::lexing_exception(char const * what_,error_code code,std::size_t line_,std::size_t column_,char const * filename_)
```

AST · строки 177–186

```
179 Инициализирует — : cpplexer_exception(line_, column_, filename_), level(severity_level(code)), code(code)
182 Объявляет — unsigned int off = 0;
183 Цикл с условием — while (off < sizeof(buffer)-1 && *what_)
184   Записывает в buffer[off++] значение *what_++
185 Записывает в buffer[off] значение 0
```

<a id="sym-1768216"></a>

## boost::wave::cpplexer::lexing_exception::~lexing_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 187 · function

```
boost::wave::cpplexer::lexing_exception::~lexing_exception()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1768217"></a>

## boost::wave::cpplexer::lexing_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 189 · function

```
char const * boost::wave::cpplexer::lexing_exception::what() const
```

AST · строки 189–192

```
191 Возвращает "boost::wave::lexing_exception"
```

<a id="sym-1768218"></a>

## boost::wave::cpplexer::lexing_exception::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 193 · function

```
char const * boost::wave::cpplexer::lexing_exception::description() const
```

AST · строки 193–196

```
195 Возвращает buffer
```

<a id="sym-1768219"></a>

## boost::wave::cpplexer::lexing_exception::get_severity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 197 · function

```
int boost::wave::cpplexer::lexing_exception::get_severity() const
```

AST · строки 197–200

```
199 Возвращает level
```

<a id="sym-1768220"></a>

## boost::wave::cpplexer::lexing_exception::get_errorcode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 201 · function

```
int boost::wave::cpplexer::lexing_exception::get_errorcode() const
```

AST · строки 201–204

```
203 Возвращает code
```

<a id="sym-1768221"></a>

## boost::wave::cpplexer::lexing_exception::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 205 · function

```
bool boost::wave::cpplexer::lexing_exception::is_recoverable() const
```

AST · строки 205–221

```
207 Выбор ветви — switch (get_errorcode())
208   Ветка lexing_exception::universal_char_invalid
209   Ветка lexing_exception::universal_char_base_charset
210   Ветка lexing_exception::universal_char_not_allowed
211   Ветка lexing_exception::invalid_long_long_literal
212   Ветка lexing_exception::generic_lexing_warning
213   Ветка lexing_exception::generic_lexing_error
214     Возвращает true
216   Ветка lexing_exception::unexpected_error
217   Ветка default
218     Выходит из ближайшего цикла или switch — break;
220 Возвращает false
```

<a id="sym-1768222"></a>

## boost::wave::cpplexer::lexing_exception::error_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 223 · function

```
char const * boost::wave::cpplexer::lexing_exception::error_text(int code)
```

AST · строки 223–239

```
227 Объявляет — static char const *preprocess_exception_errors[] = { "unexpected error (should not happen)", // unexpected_error "universal character name specifies an invalid character", // universal_char_invalid "a universal character name cannot designate a character in the " "basic character set", // universal_char_base_charset "this universal character is not allowed in an identifier", // universal_char_not_allowed "long long suffixes are not allowed in pure C++ mode, " "enable long_long mode to allow these", // invalid_long_long_literal "generic lexer error", // generic_lexing_error "generic lexer warning" // generic_lexing_warning };
238 Возвращает preprocess_exception_errors[code]
```

<a id="sym-1768223"></a>

## boost::wave::cpplexer::lexing_exception::severity_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 241 · function

```
util::severity boost::wave::cpplexer::lexing_exception::severity_level(int code)
```

AST · строки 241–253

```
243 Объявляет — static util::severity preprocess_exception_severity[] = { util::severity_fatal, // unexpected_error util::severity_error, // universal_char_invalid util::severity_error, // universal_char_base_charset util::severity_error, // universal_char_not_allowed util::severity_warning, // invalid_long_long_literal util::severity_error, // generic_lexing_error util::severity_warning // invalid_long_long_literal };
252 Возвращает preprocess_exception_severity[code]
```

<a id="sym-1768224"></a>

## boost::wave::cpplexer::lexing_exception::severity_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 254 · function

```
char const * boost::wave::cpplexer::lexing_exception::severity_text(int code)
```

AST · строки 254–257

```
256 Возвращает util::get_severity(severity_level(code))
```

<a id="sym-1768225"></a>

## boost::wave::cpplexer::is_recoverable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/cpplexer_exceptions.hpp, строка 275 · function

```
bool boost::wave::cpplexer::is_recoverable(lexing_exception const & e)
```

Возвращает результат e.is_recoverable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает e.is_recoverable()
```

<a id="sym-1768226"></a>

## boost::wave::cpplexer::include_guards::include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 49 · function

```
boost::wave::cpplexer::include_guards::include_guards()
```

AST · строки 49–52

```
50 Инициализирует — : state(&include_guards::state_0), detected_guards(false), current_state(true), if_depth(0)
52 Пустое тело функции.
```

<a id="sym-1768227"></a>

## boost::wave::cpplexer::include_guards::detect_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 54 · function

```
Token & boost::wave::cpplexer::include_guards::detect_guard(Token & t)
```

Границы Ctags с фрагментами · строки 54–55

```
55 Возвращает current_state ? (this->*state)(t) : t
```

<a id="sym-1768228"></a>

## boost::wave::cpplexer::include_guards::detected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 56 · function

```
bool boost::wave::cpplexer::include_guards::detected(std::string & guard_name_) const
```

AST · строки 56–63

```
58 Если (detected_guards)
59   Записывает в guard_name_ значение guard_name.c_str()
60   Возвращает true
62 Возвращает false
```

<a id="sym-1768229"></a>

## boost::wave::cpplexer::include_guards::is_skippable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 77 · function

```
bool boost::wave::cpplexer::include_guards::is_skippable(token_id id) const
```

AST · строки 77–82

```
79 Возвращает (T_POUND == BASE_TOKEN(id) || IS_CATEGORY(id, WhiteSpaceTokenType) || IS_CATEGORY(id, EOLTokenType))
```

<a id="sym-1768230"></a>

## boost::wave::cpplexer::include_guards::state_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 89 · function

```
Token & boost::wave::cpplexer::include_guards::state_0(Token & t)
```

AST · строки 89–99

```
91 Объявляет — token_id id = token_id(t);
92 Если (T_PP_IFNDEF == id)
93   Записывает в state значение &include_guards::state_1
94 Иначе
94   Если (T_PP_IF == id)
95     Записывает в state значение &include_guards::state_1a
96   Иначе
96     Если (!is_skippable(id))
97       Записывает в current_state значение false
98 Возвращает t
```

<a id="sym-1768231"></a>

## boost::wave::cpplexer::include_guards::state_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 105 · function

```
Token & boost::wave::cpplexer::include_guards::state_1(Token & t)
```

AST · строки 105–115

```
107 Объявляет — token_id id = token_id(t);
108 Если (T_IDENTIFIER == id)
109   Записывает в guard_name значение t.get_value()
110   Записывает в state значение &include_guards::state_2
112 Иначе
112   Если (!is_skippable(id))
113     Записывает в current_state значение false
114 Возвращает t
```

<a id="sym-1768232"></a>

## boost::wave::cpplexer::include_guards::state_1a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 121 · function

```
Token & boost::wave::cpplexer::include_guards::state_1a(Token & t)
```

AST · строки 121–129

```
123 Объявляет — token_id id = token_id(t);
124 Если (T_NOT == BASE_TOKEN(id))
125   Записывает в state значение &include_guards::state_1b
126 Иначе
126   Если (!is_skippable(id))
127     Записывает в current_state значение false
128 Возвращает t
```

<a id="sym-1768233"></a>

## boost::wave::cpplexer::include_guards::state_1b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 135 · function

```
Token & boost::wave::cpplexer::include_guards::state_1b(Token & t)
```

AST · строки 135–143

```
137 Объявляет — token_id id = token_id(t);
138 Если (T_IDENTIFIER == id && t.get_value() == "defined")
139   Записывает в state значение &include_guards::state_1c
140 Иначе
140   Если (!is_skippable(id))
141     Записывает в current_state значение false
142 Возвращает t
```

<a id="sym-1768234"></a>

## boost::wave::cpplexer::include_guards::state_1c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 149 · function

```
Token & boost::wave::cpplexer::include_guards::state_1c(Token & t)
```

AST · строки 149–161

```
151 Объявляет — token_id id = token_id(t);
152 Если (T_LEFTPAREN == id)
153   Записывает в state значение &include_guards::state_1d
154 Иначе
154   Если (T_IDENTIFIER == id)
155     Записывает в guard_name значение t.get_value()
156     Записывает в state значение &include_guards::state_2
158   Иначе
158     Если (!is_skippable(id))
159       Записывает в current_state значение false
160 Возвращает t
```

<a id="sym-1768235"></a>

## boost::wave::cpplexer::include_guards::state_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 167 · function

```
Token & boost::wave::cpplexer::include_guards::state_1d(Token & t)
```

AST · строки 167–177

```
169 Объявляет — token_id id = token_id(t);
170 Если (T_IDENTIFIER == id)
171   Записывает в guard_name значение t.get_value()
172   Записывает в state значение &include_guards::state_1e
174 Иначе
174   Если (!is_skippable(id))
175     Записывает в current_state значение false
176 Возвращает t
```

<a id="sym-1768236"></a>

## boost::wave::cpplexer::include_guards::state_1e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 183 · function

```
Token & boost::wave::cpplexer::include_guards::state_1e(Token & t)
```

AST · строки 183–191

```
185 Объявляет — token_id id = token_id(t);
186 Если (T_RIGHTPAREN == id)
187   Записывает в state значение &include_guards::state_2
188 Иначе
188   Если (!is_skippable(id))
189     Записывает в current_state значение false
190 Возвращает t
```

<a id="sym-1768237"></a>

## boost::wave::cpplexer::include_guards::state_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 197 · function

```
Token & boost::wave::cpplexer::include_guards::state_2(Token & t)
```

AST · строки 197–205

```
199 Объявляет — token_id id = token_id(t);
200 Если (T_PP_DEFINE == id)
201   Записывает в state значение &include_guards::state_3
202 Иначе
202   Если (!is_skippable(id))
203     Записывает в current_state значение false
204 Возвращает t
```

<a id="sym-1768238"></a>

## boost::wave::cpplexer::include_guards::state_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 211 · function

```
Token & boost::wave::cpplexer::include_guards::state_3(Token & t)
```

AST · строки 211–219

```
213 Объявляет — token_id id = token_id(t);
214 Если (T_IDENTIFIER == id && t.get_value() == guard_name)
215   Записывает в state значение &include_guards::state_4
216 Иначе
216   Если (!is_skippable(id))
217     Записывает в current_state значение false
218 Возвращает t
```

<a id="sym-1768239"></a>

## boost::wave::cpplexer::include_guards::state_4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 225 · function

```
Token & boost::wave::cpplexer::include_guards::state_4(Token & t)
```

AST · строки 225–237

```
227 Объявляет — token_id id = token_id(t);
228 Если (T_PP_IF == id || T_PP_IFDEF == id || T_PP_IFNDEF == id)
229   Операция — ++if_depth
230 Иначе
230   Если (T_PP_ENDIF == id)
231     Если (if_depth > 0)
232       Операция — --if_depth
233     Иначе
234       Записывает в state значение &include_guards::state_5
236 Возвращает t
```

<a id="sym-1768240"></a>

## boost::wave::cpplexer::include_guards::state_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/detect_include_guards.hpp, строка 243 · function

```
Token & boost::wave::cpplexer::include_guards::state_5(Token & t)
```

AST · строки 243–251

```
245 Объявляет — token_id id = token_id(t);
246 Если (T_EOF == id)
247   Записывает в detected_guards значение current_state
248 Иначе
248   Если (!is_skippable(id))
249     Записывает в current_state значение false
250 Возвращает t
```

<a id="sym-1768241"></a>

## boost::wave::cpplexer::re2clex::aq_enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 42 · prototype

```
BOOST_WAVE_DECL int boost::wave::cpplexer::re2clex::aq_enqueue(aq_queue q,aq_stdelement e)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 256](symbols-1769.md#sym-1768255)

<a id="sym-1768242"></a>

## boost::wave::cpplexer::re2clex::aq_enqueue_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 43 · prototype

```
int boost::wave::cpplexer::re2clex::aq_enqueue_front(aq_queue q,aq_stdelement e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768243"></a>

## boost::wave::cpplexer::re2clex::aq_serve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 44 · prototype

```
int boost::wave::cpplexer::re2clex::aq_serve(aq_queue q,aq_stdelement * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768244"></a>

## boost::wave::cpplexer::re2clex::aq_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 45 · prototype

```
BOOST_WAVE_DECL int boost::wave::cpplexer::re2clex::aq_pop(aq_queue q)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-1769.md#sym-1768253)

<a id="sym-1768245"></a>

## boost::wave::cpplexer::re2clex::aq_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 48 · prototype

```
int boost::wave::cpplexer::re2clex::aq_grow(aq_queue q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768246"></a>

## boost::wave::cpplexer::re2clex::aq_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 50 · prototype

```
BOOST_WAVE_DECL aq_queue boost::wave::cpplexer::re2clex::aq_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768247"></a>

## boost::wave::cpplexer::re2clex::aq_terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/aq.hpp, строка 51 · prototype

```
BOOST_WAVE_DECL void boost::wave::cpplexer::re2clex::aq_terminate(aq_queue q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768248"></a>

## boost::wave::cpplexer::re2clex::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 86 · prototype

```
BOOST_WAVE_DECL boost::wave::token_id boost::wave::cpplexer::re2clex::scan(Scanner<Iterator> * s)
```

Комментарий исходника

```

The scanner function to call whenever a new token is requested
```

<a id="sym-1768249"></a>

## boost::wave::cpplexer::re2clex::get_one_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 95 · function

```
int boost::wave::cpplexer::re2clex::get_one_char(Scanner<Iterator> * s)
```

AST · строки 95–101

```
97 Вызывает RE2C_ASSERT(s->first <= s->act && s->act <= s->last)
98 Если (s->act < s->last)
99   Возвращает *(s->act)++
100 Возвращает -1
```

<a id="sym-1768250"></a>

## boost::wave::cpplexer::re2clex::rewind_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 104 · function

```
std::ptrdiff_t boost::wave::cpplexer::re2clex::rewind_stream(Scanner<Iterator> * s,int cnt)
```

AST · строки 104–109

```
106 Вызывает std::advance(s->act, cnt)
107 Вызывает RE2C_ASSERT(s->first <= s->act && s->act <= s->last)
108 Возвращает std::distance(s->first, s->act)
```

<a id="sym-1768251"></a>

## boost::wave::cpplexer::re2clex::get_first_eol_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 112 · function

```
std::size_t boost::wave::cpplexer::re2clex::get_first_eol_offset(Scanner<Iterator> * s)
```

AST · строки 112–122

```
114 Если (!AQ_EMPTY(s->eol_offsets))
116   Возвращает s->eol_offsets->queue[s->eol_offsets->head]
118 Иначе
120   Возвращает (unsigned int)-1
```

<a id="sym-1768252"></a>

## boost::wave::cpplexer::re2clex::adjust_eol_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 125 · function

```
void boost::wave::cpplexer::re2clex::adjust_eol_offsets(Scanner<Iterator> * s,std::size_t adjustment)
```

AST · строки 125–153

```
127 Объявляет — aq_queue q;
128 Объявляет — std::size_t i;
130 Если (!s->eol_offsets)
131   Записывает в s->eol_offsets значение aq_create()
133 Записывает в q значение s->eol_offsets
135 Если (AQ_EMPTY(q))
136   Завершает вызов без значения
138 Записывает в i значение q->head
139 Цикл с условием — while (i != q->tail)
141   Если (adjustment > q->queue[i])
142     Записывает в q->queue[i] значение 0
143   Иначе
144     Обновляет q->queue[i] операцией -= с adjustment
145   Операция — ++i
146   Если (i == q->max_size)
147     Записывает в i значение 0
149 Если (adjustment > q->queue[i])
150   Записывает в q->queue[i] значение 0
151 Иначе
152   Обновляет q->queue[i] операцией -= с adjustment
```

<a id="sym-1768253"></a>

## boost::wave::cpplexer::re2clex::count_backslash_newlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 156 · function

```
int boost::wave::cpplexer::re2clex::count_backslash_newlines(Scanner<Iterator> * s,uchar * cursor)
```

AST · строки 156–171

```
158 Объявляет — std::size_t diff, offset;
159 Объявляет — int skipped = 0;
162 Записывает в diff значение cursor - s->bot
163 Записывает в offset значение get_first_eol_offset(s)
164 Цикл с условием — while (offset <= diff && offset != (unsigned int)-1)
166   Операция — skipped++
167   Вызывает aq_pop(s->eol_offsets)
168   Записывает в offset значение get_first_eol_offset(s)
170 Возвращает skipped
```

<a id="sym-1768254"></a>

## boost::wave::cpplexer::re2clex::is_backslash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 173 · prototype

```
BOOST_WAVE_DECL bool boost::wave::cpplexer::re2clex::is_backslash(uchar * p,uchar * end,int & len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768255"></a>

## boost::wave::cpplexer::re2clex::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 177 · function

```
uchar * boost::wave::cpplexer::re2clex::fill(Scanner<Iterator> * s,uchar * cursor)
```

AST · строки 177–351

```
179 Объявляет — using namespace std;
180 Если (!s->eof)
182   Объявляет — uchar* p;
183   Объявляет — std::ptrdiff_t cnt = s->tok - s->bot;
184   Если (cnt)
186     Если (NULL == s->lim)
187       Записывает в s->lim значение s->top
188     Объявляет — size_t length = s->lim - s->tok;
189     Если (length > 0)
190       Вызывает memmove(s->bot, s->tok, length)
192     Записывает в s->tok значение s->cur = s->bot
193     Обновляет s->ptr операцией -= с cnt
194     Обновляет cursor операцией -= с cnt
195     Обновляет s->lim операцией -= с cnt
196     Вызывает adjust_eol_offsets(s, cnt)
199   Если ((s->top - s->lim) < BOOST_WAVE_BSIZE)
201     Объявляет — uchar *buf = (uchar*) malloc(((s->lim - s->bot) + BOOST_WAVE_BSIZE)*sizeof(uchar));
202     Если (buf == 0)
204       Вызывает (*s->error_proc)(s, lexing_exception::unexpected_error, "Out of memory!")
208       Записывает в *cursor значение 0
209       Возвращает cursor
212     Объявляет — size_t length = s->lim - s->tok;
213     Если (length > 0)
214       Вызывает memmove(buf, s->tok, length)
216     Записывает в s->tok значение s->cur = buf
217     Записывает в s->ptr значение &buf[s->ptr - s->bot]
218     Записывает в cursor значение &buf[cursor - s->bot]
219     Записывает в s->lim значение &buf[s->lim - s->bot]
220     Записывает в s->top значение &s->lim[BOOST_WAVE_BSIZE]
221     Вызывает free(s->bot)
222     Записывает в s->bot значение buf
225   Записывает в cnt значение std::distance(s->act, s->last)
226   Если (cnt > BOOST_WAVE_BSIZE)
227     Записывает в cnt значение BOOST_WAVE_BSIZE
228   Объявляет — uchar * dst = s->lim;
229   Цикл — for (std::ptrdiff_t idx = 0; idx < cnt; ++idx)
231     Записывает в *dst++ значение *s->act++
234   Если (cnt != BOOST_WAVE_BSIZE)
236     Записывает в s->eof значение &s->lim[cnt]
236     Записывает в *(s->eof)++ значение '\0'
244   Цикл — for (p = (std::max)(s->lim - 3, s->cur); p < s->lim + cnt - 2; ++p)
246     Объявляет — int len = 0;
248     Если (is_backslash(p, s->lim + cnt, len) && ((p + len) < (s->lim + cnt)))
250       Если (*(p+len) == '\n')
252         Объявляет — int offset = len + 1;
253         Вызывает memmove(p, p + offset, s->lim + cnt - p - offset)
254         Обновляет cnt операцией -= с offset
255         Операция — --p
256         Вызывает aq_enqueue(s->eol_offsets, p - s->bot + 1)
258       Иначе
258         Если (*(p+len) == '\r')
261           Если (((p + len + 1) < s->lim + cnt) && (*(p+len+1) == '\n'))
263             Объявляет — int offset = len + 2;
264             Вызывает memmove(p, p + offset, s->lim + cnt - p - offset)
265             Обновляет cnt операцией -= с offset
266             Операция — --p
268           Иначе
270             Объявляет — int offset = len + 1;
271             Вызывает memmove(p, p + offset, s->lim + cnt - p - offset)
272             Обновляет cnt операцией -= с offset
273             Операция — --p
275           Вызывает aq_enqueue(s->eol_offsets, p - s->bot + 1)
284   Если (cnt >= 2)
286     Объявляет — uchar last = s->lim[cnt-1];
287     Объявляет — uchar last2 = s->lim[cnt-2];
289     Если (last == '\\')
291       Объявляет — int next = get_one_char(s);
293       Если (next == '\n')
295         Операция — --cnt
296         Вызывает aq_enqueue(s->eol_offsets, cnt + (s->lim - s->bot))
298       Иначе
298         Если (next == '\r')
300           Объявляет — int next2 = get_one_char(s);
301           Если (next2 == '\n')
303             Операция — --cnt
305           Иначе
308             Вызывает rewind_stream(s, -1)
309             Операция — --cnt
311           Вызывает aq_enqueue(s->eol_offsets, cnt + (s->lim - s->bot))
313         Иначе
313           Если (next != -1)
316             Вызывает rewind_stream(s, -1)
320     Иначе
320       Если (last == '\r' && last2 == '\\')
322         Объявляет — int next = get_one_char(s);
323         Если (next == '\n')
325           Обновляет cnt операцией -= с 2
327         Иначе
330           Вызывает rewind_stream(s, -1)
331           Обновляет cnt операцией -= с 2
333         Вызывает aq_enqueue(s->eol_offsets, cnt + (s->lim - s->bot))
336       Иначе
336         Если (last == '\n' && last2 == '\\')
338           Обновляет cnt операцией -= с 2
339           Вызывает aq_enqueue(s->eol_offsets, cnt + (s->lim - s->bot))
343   Обновляет s->lim операцией += с cnt
344   Если (s->eof)
346     Записывает в s->eof значение s->lim
347     Записывает в *(s->eof)++ значение '\0'
350 Возвращает cursor
```

<a id="sym-1768256"></a>

## boost::wave::cpplexer::re2clex::uchar_wrapper::uchar_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 357 · prototype

```
boost::wave::cpplexer::re2clex::uchar_wrapper::uchar_wrapper(uchar * base_cursor,std::size_t column=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768257"></a>

## boost::wave::cpplexer::re2clex::uchar_wrapper::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 359 · prototype

```
uchar_wrapper & boost::wave::cpplexer::re2clex::uchar_wrapper::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1768258"></a>

## boost::wave::cpplexer::re2clex::uchar_wrapper::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 361 · prototype

```
uchar_wrapper & boost::wave::cpplexer::re2clex::uchar_wrapper::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-1768259"></a>

## boost::wave::cpplexer::re2clex::uchar_wrapper::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 363 · prototype

```
uchar boost::wave::cpplexer::re2clex::uchar_wrapper::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768260"></a>

## boost::wave::cpplexer::re2clex::uchar_wrapper::operator uchar*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 365 · prototype

```
boost::wave::cpplexer::re2clex::uchar_wrapper::operator uchar*() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1768261"></a>

## boost::wave::cpplexer::re2clex::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re.hpp, строка 377 · function

```
boost::wave::token_id boost::wave::cpplexer::re2clex::scan(Scanner<Iterator> * s)
```

AST · строки 377–398

```
379 Вызывает BOOST_ASSERT(0 != s->error_proc)
381 Объявляет — uchar_wrapper cursor (s->tok = s->cur, s->column = s->curr_column);
382 Объявляет — uchar_wrapper marker (s->ptr);
383 Объявляет — uchar_wrapper limit (s->lim);
385 Операция — typedef BOOST_WAVE_STRINGTYPE string_type;
386 Объявляет — string_type rawstringdelim;
389 Ветка препроцессора — #if (defined (__FreeBSD__) || defined (__DragonFly__) || defined (__OpenBSD__)) && defined (T_DIVIDE)
390   Операция — #undef T_DIVIDE
392 Ветка препроцессора — #if BOOST_WAVE_USE_STRICT_LEXER != 0
393   Операция — #include "strict_cpp_re.inc"
394   Ветка препроцессора — #else
395     Операция — #include "cpp_re.inc"
```

<a id="sym-1768262"></a>

## boost::wave::cpplexer::re2clex::lexer::lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 70 · prototype

```
boost::wave::cpplexer::re2clex::lexer::lexer(IteratorT const & first,IteratorT const & last,PositionT const & pos,boost::wave::language_support language_)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768268)

<a id="sym-1768263"></a>

## boost::wave::cpplexer::re2clex::lexer::~lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 72 · prototype

```
boost::wave::cpplexer::re2clex::lexer::~lexer()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768269)

<a id="sym-1768264"></a>

## boost::wave::cpplexer::re2clex::lexer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 74 · prototype

```
token_type & boost::wave::cpplexer::re2clex::lexer::get(token_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768265"></a>

## boost::wave::cpplexer::re2clex::lexer::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 75 · function

```
void boost::wave::cpplexer::re2clex::lexer::set_position(PositionT const & pos)
```

AST · строки 75–82

```
78 Записывает в filename значение pos.get_file()
79 Записывает в scanner.line значение pos.get_line()
81 Записывает в scanner.file_name значение filename.c_str()
```

<a id="sym-1768266"></a>

## boost::wave::cpplexer::re2clex::lexer::has_include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 84 · function

```
bool boost::wave::cpplexer::re2clex::lexer::has_include_guards(std::string & guard_name) const
```

Возвращает результат guards.detected с аргументами guard_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает guards.detected(guard_name)
```

<a id="sym-1768267"></a>

## boost::wave::cpplexer::re2clex::lexer::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 91 · prototype

```
int boost::wave::cpplexer::re2clex::lexer::report_error(Scanner<IteratorT> const * s,int code,char const *,...)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768271)

Комментарий исходника

```
error reporting from the re2c generated lexer
```

<a id="sym-1768268"></a>

## boost::wave::cpplexer::re2clex::lexer::lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 116 · function

```
boost::wave::cpplexer::re2clex::lexer::lexer(IteratorT const & first,IteratorT const & last,PositionT const & pos,boost::wave::language_support language_)
```

AST · строки 116–163

```
119 Инициализирует — : scanner(first, last), filename(pos.get_file()), at_eof(false), language(language_) #if BOOST_WAVE_SUPPORT_THREADING != 0 , cache()
125 Объявляет — using namespace std;
126 Записывает в scanner.line значение pos.get_line()
127 Записывает в scanner.column значение scanner.curr_column = pos.get_column()
128 Записывает в scanner.error_proc значение report_error
129 Записывает в scanner.file_name значение filename.c_str()
131 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
132   Записывает в scanner.enable_ms_extensions значение true
133   Ветка препроцессора — #else
134     Записывает в scanner.enable_ms_extensions значение false
137 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
138   Записывает в scanner.act_in_c99_mode значение boost::wave::need_c99(language_)
141 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_IMPORT_KEYWORD != 0
142   Записывает в scanner.enable_import_keyword значение !boost::wave::need_c99(language_)
143   Ветка препроцессора — #else
144     Записывает в scanner.enable_import_keyword значение false
147 Записывает в scanner.detect_pp_numbers значение boost::wave::need_prefer_pp_numbers(language_)
148 Записывает в scanner.single_line_only значение boost::wave::need_single_line(language_)
150 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP0X != 0
151   Записывает в scanner.act_in_cpp0x_mode значение boost::wave::need_cpp0x(language_)
152   Ветка препроцессора — #else
153     Записывает в scanner.act_in_cpp0x_mode значение false
156 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A != 0
157   Записывает в scanner.act_in_cpp2a_mode значение boost::wave::need_cpp2a(language_)
158   Записывает в scanner.act_in_cpp0x_mode значение boost::wave::need_cpp2a(language_) || boost::wave::need_cpp0x(language_)
160   Ветка препроцессора — #else
161     Записывает в scanner.act_in_cpp2a_mode значение false
```

<a id="sym-1768269"></a>

## boost::wave::cpplexer::re2clex::lexer::~lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 167 · function

```
boost::wave::cpplexer::re2clex::lexer::~lexer()
```

AST · строки 167–171

```
169 Объявляет — using namespace std;
170 Вызывает free(scanner.bot)
```

<a id="sym-1768270"></a>

## boost::wave::cpplexer::re2clex::lexer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 177 · function

```
TokenT & boost::wave::cpplexer::re2clex::lexer::get(TokenT & result)
```

AST · строки 177–308

```
179 Если (at_eof)
180   Возвращает result = token_type()
182 Объявляет — std::size_t actline = scanner.line;
183 Объявляет — token_id id = token_id(scan(&scanner));
185 Выбор ветви — switch (id)
186   Ветка T_IDENTIFIER
188     Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
190     Если (!boost::wave::need_no_character_validation(language))
191       Вызывает impl::validate_identifier_name(value, actline, scanner.column, filename)
192     Выходит из ближайшего цикла или switch — break;
194   Ветка T_STRINGLIT
195   Ветка T_CHARLIT
196   Ветка T_RAWSTRINGLIT
198     Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
200     Если (boost::wave::need_convert_trigraphs(language))
201       Записывает в value значение impl::convert_trigraphs(value)
202     Если (!boost::wave::need_no_character_validation(language))
203       Вызывает impl::validate_literal(value, actline, scanner.column, filename)
204     Выходит из ближайшего цикла или switch — break;
206   Ветка T_PP_HHEADER
207   Ветка T_PP_QHEADER
208   Ветка T_PP_INCLUDE
211     Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
214     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
216       Объявляет — typename string_type::size_type start = value.find("include");
217       Если (value.compare(start, 12, "include_next", 12) == 0)
218         Записывает в id значение token_id(id | AltTokenType)
220     Выходит из ближайшего цикла или switch — break;
223   Ветка T_LONGINTLIT
224     Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
226     Если (!boost::wave::need_long_long(language))
228       Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, invalid_long_long_literal, value.c_str(), actline, scanner.column, filename.c_str())
231     Выходит из ближайшего цикла или switch — break;
233   Ветка T_OCTALINT
234   Ветка T_DECIMALINT
235   Ветка T_HEXAINT
236   Ветка T_INTLIT
237   Ветка T_FLOATLIT
238   Ветка T_FIXEDPOINTLIT
239   Ветка T_CCOMMENT
240   Ветка T_CPPCOMMENT
241   Ветка T_SPACE
242   Ветка T_SPACE2
243   Ветка T_ANY
244   Ветка T_PP_NUMBER
245     Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
247     Выходит из ближайшего цикла или switch — break;
249   Ветка T_EOF
252     Записывает в at_eof значение true
253     Вызывает value.clear()
254     Выходит из ближайшего цикла или switch — break;
256   Ветка T_OR_TRIGRAPH
257   Ветка T_XOR_TRIGRAPH
258   Ветка T_LEFTBRACE_TRIGRAPH
259   Ветка T_RIGHTBRACE_TRIGRAPH
260   Ветка T_LEFTBRACKET_TRIGRAPH
261   Ветка T_RIGHTBRACKET_TRIGRAPH
262   Ветка T_COMPL_TRIGRAPH
263   Ветка T_POUND_TRIGRAPH
264     Если (boost::wave::need_convert_trigraphs(language))
265       Записывает в value значение cache.get_token_value(BASEID_FROM_TOKEN(id))
267     Иначе
268       Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
271     Выходит из ближайшего цикла или switch — break;
273   Ветка T_ANY_TRIGRAPH
274     Если (boost::wave::need_convert_trigraphs(language))
275       Записывает в value значение impl::convert_trigraph( string_type((char const *)scanner.tok, scanner.cur-scanner.tok))
279     Иначе
280       Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
283     Выходит из ближайшего цикла или switch — break;
285   Ветка default
286     Если (CATEGORY_FROM_TOKEN(id) != EXTCATEGORY_FROM_TOKEN(id) || IS_CATEGORY(id, UnknownTokenType))
289       Записывает в value значение string_type((char const *)scanner.tok, scanner.cur-scanner.tok)
292     Иначе
293       Записывает в value значение cache.get_token_value(id)
295     Выходит из ближайшего цикла или switch — break;
301 Записывает в result значение token_type(id, value, PositionT(filename, actline, scanner.column))
303 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
304   Возвращает guards.detect_guard(result)
305   Ветка препроцессора — #else
306     Возвращает result
```

<a id="sym-1768271"></a>

## boost::wave::cpplexer::re2clex::lexer::report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 312 · function

```
int boost::wave::cpplexer::re2clex::lexer::report_error(Scanner<IteratorT> const * s,int errcode,char const * msg,...)
```

AST · строки 312–331

```
315 Вызывает BOOST_ASSERT(0 != s)
316 Вызывает BOOST_ASSERT(0 != msg)
318 Объявляет — using namespace std;
320 Объявляет — constexpr std::size_t bufsize = 200;
321 Объявляет — char buffer[bufsize];
322 Объявляет — va_list params;
323 Вызывает va_start(params, msg)
324 Вызывает vsnprintf(buffer, bufsize, msg, params)
325 Вызывает va_end(params)
327 Вызывает BOOST_WAVE_LEXER_THROW_VAR(lexing_exception, errcode, buffer, s->line, s->column, s->file_name)
330 Возвращает 0
```

<a id="sym-1768272"></a>

## boost::wave::cpplexer::re2clex::lex_functor::lex_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 348 · function

```
boost::wave::cpplexer::re2clex::lex_functor::lex_functor(IteratorT const & first,IteratorT const & last,PositionT const & pos,boost::wave::language_support language)
```

AST · строки 348–351

```
350 Инициализирует — : re2c_lexer(first, last, pos, language)
351 Пустое тело функции.
```

<a id="sym-1768273"></a>

## boost::wave::cpplexer::re2clex::lex_functor::~lex_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 352 · function

```
boost::wave::cpplexer::re2clex::lex_functor::~lex_functor()
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-1768274"></a>

## boost::wave::cpplexer::re2clex::lex_functor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 355 · function

```
token_type & boost::wave::cpplexer::re2clex::lex_functor::get(token_type & result)
```

Возвращает результат re2c_lexer.get с аргументами result. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–355

```
355 Возвращает re2c_lexer.get(result)
```

<a id="sym-1768275"></a>

## boost::wave::cpplexer::re2clex::lex_functor::set_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 356 · function

```
void boost::wave::cpplexer::re2clex::lex_functor::set_position(PositionT const & pos)
```

Передаёт управление re2c_lexer.set_position с аргументами pos. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает re2c_lexer.set_position(pos)
```

<a id="sym-1768276"></a>

## boost::wave::cpplexer::re2clex::lex_functor::has_include_guards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 358 · function

```
bool boost::wave::cpplexer::re2clex::lex_functor::has_include_guards(std::string & guard_name) const
```

Возвращает результат re2c_lexer.has_include_guards с аргументами guard_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–359

```
359 Возвращает re2c_lexer.has_include_guards(guard_name)
```

<a id="sym-1768277"></a>

## boost::wave::cpplexer::new_lexer_gen::new_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/cpp_re2c_lexer.hpp, строка 412 · function

```
BOOST_WAVE_RE2C_NEW_LEXER_INLINE lex_input_interface<TokenT> * boost::wave::cpplexer::new_lexer_gen::new_lexer(IteratorT const & first,IteratorT const & last,PositionT const & pos,boost::wave::language_support language)
```

AST · строки 412–418

```
416 Объявляет — using re2clex::lex_functor;
417 Возвращает new lex_functor<IteratorT, PositionT, TokenT>(first, last, pos, language)
```

<a id="sym-1768278"></a>

## boost::wave::cpplexer::re2clex::Scanner::Scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/scanner.hpp, строка 39 · function

```
boost::wave::cpplexer::re2clex::Scanner::Scanner(Iterator const & f,Iterator const & l)
```

AST · строки 39–44

```
40 Инициализирует — : first(f), act(f), last(l), bot(0), top(0), eof(0), tok(0), ptr(0), cur(0), lim(0), eol_offsets(aq_create())
44 Пустое тело функции.
```

<a id="sym-1768279"></a>

## boost::wave::cpplexer::re2clex::Scanner::~Scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/re2clex/scanner.hpp, строка 46 · function

```
boost::wave::cpplexer::re2clex::Scanner::~Scanner()
```

Передаёт управление aq_terminate с аргументами eol_offsets. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает aq_terminate(eol_offsets)
```

<a id="sym-1768280"></a>

## boost::wave::cpplexer::token_cache::token_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/token_cache.hpp, строка 43 · function

```
boost::wave::cpplexer::token_cache::token_cache()
```

AST · строки 43–51

```
44 Инициализирует — : cache(T_LAST_TOKEN - T_FIRST_TOKEN)
46 Объявляет — typename std::vector<StringT>::iterator it = cache.begin();
47 Цикл — for (unsigned int i = T_FIRST_TOKEN; i < T_LAST_TOKEN; ++i, ++it)
49   Записывает в *it значение StringT(boost::wave::get_token_value(token_id(i)))
```

<a id="sym-1768281"></a>

## boost::wave::cpplexer::token_cache::get_token_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/token_cache.hpp, строка 53 · function

```
StringT const & boost::wave::cpplexer::token_cache::get_token_value(token_id id) const
```

Границы Ctags · строки 53–56

```
55 Возвращает cache[BASEID_FROM_TOKEN(id) - T_FIRST_TOKEN]
```

<a id="sym-1768282"></a>

## boost::wave::cpplexer::impl::in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/validate_universal_char.hpp, строка 46 · function

```
bool boost::wave::cpplexer::impl::in_range(unsigned long ch,unsigned long l,unsigned long u)
```

AST · строки 46–49

```
48 Возвращает (l <= ch && ch <= u)
```

<a id="sym-1768283"></a>

## boost::wave::cpplexer::impl::classify_universal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/validate_universal_char.hpp, строка 73 · function

```
universal_char_type boost::wave::cpplexer::impl::classify_universal_char(unsigned long ch)
```

AST · строки 73–205

```
76 Если (ch <= 0x0020 || in_range(ch, 0x007f, 0x009f))
77   Возвращает universal_char_type_invalid
80 Если (in_range(ch, 0x0021, 0x005f) || in_range(ch, 0x0061, 0x007e))
81   Возвращает universal_char_type_base_charset
84 Если (in_range(ch, 0x00c0, 0x00d6) || in_range(ch, 0x00d8, 0x00f6) || in_range(ch, 0x00f8, 0x01f5) || in_range(ch, 0x01fa, 0x0217) || in_range(ch, 0x0250, 0x02a8) || in_range(ch, 0x1e00, 0x1e9a) || in_range(ch, 0x1ea0, 0x1ef9))
89   Возвращает universal_char_type_valid
92 Если (0x0384 == ch || in_range(ch, 0x0388, 0x038a) || 0x038c == ch || in_range(ch, 0x038e, 0x03a1) || in_range(ch, 0x03a3, 0x03ce) || in_range(ch, 0x03d0, 0x03d6) || 0x03da == ch || 0x03dc == ch || 0x03de == ch || 0x03e0 == ch || in_range(ch, 0x03e2, 0x03f3) || in_range(ch, 0x1f00, 0x1f15) || in_range(ch, 0x1f18, 0x1f1d) || in_range(ch, 0x1f20, 0x1f45) || in_range(ch, 0x1f48, 0x1f4d) || in_range(ch, 0x1f50, 0x1f57) || 0x1f59 == ch || 0x1f5b == ch || 0x1f5d == ch || in_range(ch, 0x1f5f, 0x1f7d) || in_range(ch, 0x1f80, 0x1fb4) || in_range(ch, 0x1fb6, 0x1fbc) || in_range(ch, 0x1fc2, 0x1fc4) || in_range(ch, 0x1fc6, 0x1fcc) || in_range(ch, 0x1fd0, 0x1fd3) || in_range(ch, 0x1fd6, 0x1fdb) || in_range(ch, 0x1fe0, 0x1fec) || in_range(ch, 0x1ff2, 0x1ff4) || in_range(ch, 0x1ff6, 0x1ffc))
106   Возвращает universal_char_type_valid
109 Если (in_range(ch, 0x0401, 0x040d) || in_range(ch, 0x040f, 0x044f) || in_range(ch, 0x0451, 0x045c) || in_range(ch, 0x045e, 0x0481) || in_range(ch, 0x0490, 0x04c4) || in_range(ch, 0x04c7, 0x04c8) || in_range(ch, 0x04cb, 0x04cc) || in_range(ch, 0x04d0, 0x04eb) || in_range(ch, 0x04ee, 0x04f5) || in_range(ch, 0x04f8, 0x04f9))
115   Возвращает universal_char_type_valid
118 Если (in_range(ch, 0x0531, 0x0556) || in_range(ch, 0x0561, 0x0587))
119   Возвращает universal_char_type_valid
121 Если (in_range(ch, 0x05d0, 0x05ea) || in_range(ch, 0x05f0, 0x05f4))
122   Возвращает universal_char_type_valid
124 Если (in_range(ch, 0x0621, 0x063a) || in_range(ch, 0x0640, 0x0652) || in_range(ch, 0x0670, 0x06b7) || in_range(ch, 0x06ba, 0x06be) || in_range(ch, 0x06c0, 0x06ce) || in_range(ch, 0x06e5, 0x06e7))
128   Возвращает universal_char_type_valid
131 Если (in_range(ch, 0x0905, 0x0939) || in_range(ch, 0x0958, 0x0962))
132   Возвращает universal_char_type_valid
134 Если (in_range(ch, 0x0985, 0x098c) || in_range(ch, 0x098f, 0x0990) || in_range(ch, 0x0993, 0x09a8) || in_range(ch, 0x09aa, 0x09b0) || 0x09b2 == ch || in_range(ch, 0x09b6, 0x09b9) || in_range(ch, 0x09dc, 0x09dd) || in_range(ch, 0x09df, 0x09e1) || in_range(ch, 0x09f0, 0x09f1))
140   Возвращает universal_char_type_valid
143 Если (in_range(ch, 0x0a05, 0x0a0a) || in_range(ch, 0x0a0f, 0x0a10) || in_range(ch, 0x0a13, 0x0a28) || in_range(ch, 0x0a2a, 0x0a30) || in_range(ch, 0x0a32, 0x0a33) || in_range(ch, 0x0a35, 0x0a36) || in_range(ch, 0x0a38, 0x0a39) || in_range(ch, 0x0a59, 0x0a5c) || 0x0a5e == ch)
149   Возвращает universal_char_type_valid
152 Если (in_range(ch, 0x0a85, 0x0a8b) || 0x0a8d == ch || in_range(ch, 0x0a8f, 0x0a91) || in_range(ch, 0x0a93, 0x0aa8) || in_range(ch, 0x0aaa, 0x0ab0) || in_range(ch, 0x0ab2, 0x0ab3) || in_range(ch, 0x0ab5, 0x0ab9) || 0x0ae0 == ch)
157   Возвращает universal_char_type_valid
160 Если (in_range(ch, 0x0b05, 0x0b0c) || in_range(ch, 0x0b0f, 0x0b10) || in_range(ch, 0x0b13, 0x0b28) || in_range(ch, 0x0b2a, 0x0b30) || in_range(ch, 0x0b32, 0x0b33) || in_range(ch, 0x0b36, 0x0b39) || in_range(ch, 0x0b5c, 0x0b5d) || in_range(ch, 0x0b5f, 0x0b61))
165   Возвращает universal_char_type_valid
168 Если (in_range(ch, 0x0b85, 0x0b8a) || in_range(ch, 0x0b8e, 0x0b90) || in_range(ch, 0x0b92, 0x0b95) || in_range(ch, 0x0b99, 0x0b9a) || 0x0b9c == ch || in_range(ch, 0x0b9e, 0x0b9f) || in_range(ch, 0x0ba3, 0x0ba4) || in_range(ch, 0x0ba8, 0x0baa) || in_range(ch, 0x0bae, 0x0bb5) || in_range(ch, 0x0bb7, 0x0bb9))
174   Возвращает universal_char_type_valid
177 Если (in_range(ch, 0x0c05, 0x0c0c) || in_range(ch, 0x0c0e, 0x0c10) || in_range(ch, 0x0c12, 0x0c28) || in_range(ch, 0x0c2a, 0x0c33) || in_range(ch, 0x0c35, 0x0c39) || in_range(ch, 0x0c60, 0x0c61))
181   Возвращает universal_char_type_valid
184 Если (in_range(ch, 0x0c85, 0x0c8c) || in_range(ch, 0x0c8e, 0x0c90) || in_range(ch, 0x0c92, 0x0ca8) || in_range(ch, 0x0caa, 0x0cb3) || in_range(ch, 0x0cb5, 0x0cb9) || in_range(ch, 0x0ce0, 0x0ce1))
188   Возвращает universal_char_type_valid
191 Если (in_range(ch, 0x0d05, 0x0d0c) || in_range(ch, 0x0d0e, 0x0d10) || in_range(ch, 0x0d12, 0x0d28) || in_range(ch, 0x0d2a, 0x0d39) || in_range(ch, 0x0d60, 0x0d61))
195   Возвращает universal_char_type_valid
198 Если (in_range(ch, 0x0e01, 0x0e30) || in_range(ch, 0x0e32, 0x0e33) || in_range(ch, 0x0e40, 0x0e46) || in_range(ch, 0x0e4f, 0x0e5b))
201   Возвращает universal_char_type_valid
204 Возвращает universal_char_type_not_allowed_for_identifiers
```

<a id="sym-1768284"></a>

## boost::wave::cpplexer::impl::validate_identifier_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/validate_universal_char.hpp, строка 222 · function

```
void boost::wave::cpplexer::impl::validate_identifier_name(StringT const & name,std::size_t line,std::size_t column,StringT const & file_name)
```

AST · строки 222–258

```
225 Объявляет — using namespace std;
227 Объявляет — typename StringT::size_type pos = name.find_first_of('\\');
229 Цикл с условием — while (StringT::npos != pos)
231   Вызывает BOOST_ASSERT('u' == name[pos+1] || 'U' == name[pos+1])
233   Объявляет — StringT uchar_val(name.substr(pos + 2, ('u' == name[pos + 1]) ? 4 : 8));
234   Объявляет — universal_char_type type = classify_universal_char(strtoul(uchar_val.c_str(), 0, 16));
237   Если (universal_char_type_valid != type)
239     Объявляет — StringT error_uchar(name.substr(pos, ('u' == name[pos + 1]) ? 6 : 10));
241     Если (universal_char_type_invalid == type)
242       Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, universal_char_invalid, error_uchar, line, column, file_name.c_str())
245     Иначе
245       Если (universal_char_type_base_charset == type)
246         Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, universal_char_base_charset, error_uchar, line, column, file_name.c_str())
249       Иначе
250         Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, universal_char_not_allowed, error_uchar, line, column, file_name.c_str())
256   Записывает в pos значение name.find_first_of('\\', pos+2)
```

<a id="sym-1768285"></a>

## boost::wave::cpplexer::impl::validate_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/cpplexer/validate_universal_char.hpp, строка 275 · function

```
void boost::wave::cpplexer::impl::validate_literal(StringT const & name,std::size_t line,std::size_t column,StringT const & file_name)
```

AST · строки 275–309

```
278 Объявляет — using namespace std;
280 Объявляет — typename StringT::size_type pos = name.find_first_of('\\');
282 Цикл с условием — while (StringT::npos != pos)
284   Если ('u' == name[pos+1] || 'U' == name[pos+1])
285     Объявляет — StringT uchar_val(name.substr(pos + 2, ('u' == name[pos + 1]) ? 4 : 8));
286     Объявляет — universal_char_type type = classify_universal_char(strtoul(uchar_val.c_str(), 0, 16));
289     Если (universal_char_type_valid != type && universal_char_type_not_allowed_for_identifiers != type)
293       Объявляет — StringT error_uchar(name.substr(pos, ('u' == name[pos + 1]) ? 6 : 10));
295       Если (universal_char_type_invalid == type)
296         Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, universal_char_invalid, error_uchar, line, column, file_name.c_str())
299       Иначе
300         Вызывает BOOST_WAVE_LEXER_THROW(lexing_exception, universal_char_base_charset, error_uchar, line, column, file_name.c_str())
307   Записывает в pos значение name.find_first_of('\\', pos+2)
```

<a id="sym-1768286"></a>

## boost::wave::grammars::impl::compose_character_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 81 · function

```
void boost::wave::grammars::impl::compose_character_literal::operator ()(boost::uint32_t & value,bool long_lit,bool & overflow,boost::uint32_t character) const
```

AST · строки 81–118

```
85 Вызывает BOOST_STATIC_ASSERT(sizeof(wchar_t) <= 4)
87 Объявляет — static boost::uint32_t masks[] = { 0x000000ff, 0x0000ffff, 0x00ffffff, 0xffffffff };
90 Объявляет — static boost::uint32_t overflow_masks[] = { 0xff000000, 0xffff0000, 0xffffff00, 0xffffffff };
94 Если (long_lit)
96   Если ((value & overflow_masks[sizeof(wchar_t)-1]) != 0)
97     Обновляет overflow операцией |= с true
99   Иначе
102     Обновляет value операцией <<= с CHAR_BIT * (sizeof(wchar_t)-1)
103     Обновляет value операцией <<= с CHAR_BIT
104     Обновляет value операцией |= с character & masks[sizeof(wchar_t)-1]
107 Иначе
109   Если ((value & overflow_masks[sizeof(char)-1]) != 0)
110     Обновляет overflow операцией |= с true
112   Иначе
114     Обновляет value операцией <<= с CHAR_BIT * sizeof(char)
115     Обновляет value операцией |= с character & masks[sizeof(char)-1]
```

<a id="sym-1768287"></a>

## boost::wave::grammars::chlit_grammar::chlit_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 134 · function

```
boost::wave::grammars::chlit_grammar::chlit_grammar()
```

AST · строки 134–139

```
135 Инициализирует — : overflow(false)
137 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "chlit_grammar", TRACE_CHLIT_GRAMMAR)
```

<a id="sym-1768288"></a>

## boost::wave::grammars::chlit_grammar::chlit_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 142 · prototype

```
boost::wave::grammars::chlit_grammar::chlit_grammar(chlit_grammar const &)
```

Комментарий исходника

```
no need for copy constructor/assignment operator
```

<a id="sym-1768289"></a>

## boost::wave::grammars::chlit_grammar::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 143 · prototype

```
chlit_grammar & boost::wave::grammars::chlit_grammar::operator =(chlit_grammar const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768290"></a>

## boost::wave::grammars::chlit_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 154 · function

```
boost::wave::grammars::chlit_grammar::definition::definition(chlit_grammar const & self)
```

AST с фрагментами · строки 154–280

```
156 Объявляет — using namespace boost::spirit::classic;
157 Операция — namespace phx = phoenix;
160 Операция — typedef uint_parser< unsigned int, 16, 1, 2 * sizeof(char) > hex_char_parser_type;
163 Операция — typedef uint_parser< unsigned int, 16, 1, 2 * sizeof(wchar_t) > hex_wchar_parser_type;
168 Записывает в ch_lit значение eps_p[(self.value = phx::val(0), self.long_lit = phx::val(false))] >> !ch_p('L')[self.long_lit = phx::val(true)] >> ch_p('\'') >> +( ( ch_p('\\') >> ( ch_p('a') // BEL [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x07)) ] | ch_p('b') // BS [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x08)) ] | ch_p('t') // HT [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x09)) ] | ch_p('n') // NL [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x0a)) ] | ch_p('v') // VT [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x0b)) ] | (ch_p('e') | ch_p('E')) // ESC [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x1b)) ] | ch_p('f') // FF [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x0c)) ] | ch_p('r') // CR [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val(0x0d)) ] | ch_p('?') [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val('?')) ] | ch_p('\'') [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val('\'')) ] | ch_p('\"') [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val('\"')) ] | ch_p('\\') [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::val('\\')) ] | ch_p('x') >> if_p(self.long_lit) [ hex_wchar_parser_type() [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] ] .else_p [ hex_char_parser_type() [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] ] | ch_p('u') >> uint_parser<unsigned int, 16, 4, 4>() [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] | ch_p('U') >> uint_parser<unsigned int, 16, 8, 8>() [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] | uint_parser<unsigned int, 8, 1, 3>() [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] ) ) | ~eps_p(ch_p('\'')) >> anychar_p [ impl::compose(self.value, self.long_lit, phx::var(self.overflow), phx::arg1) ] ) >> ch_p('\'')
279 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ch_lit, TRACE_CHLIT_GRAMMAR)
```

<a id="sym-1768291"></a>

## boost::wave::grammars::chlit_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 283 · function

```
rule_t const & boost::wave::grammars::chlit_grammar::definition::start() const
```

Границы Ctags · строки 283–284

```
284 Возвращает ch_lit
```

<a id="sym-1768292"></a>

## boost::wave::grammars::chlit_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_chlit_grammar.hpp, строка 309 · function

```
BOOST_WAVE_CHLITGRAMMAR_GEN_INLINE IntegralResult boost::wave::grammars::chlit_grammar_gen::evaluate(TokenT const & token,value_error & status)
```

AST · строки 309–345

```
311 Объявляет — using namespace boost::spirit::classic;
313 Объявляет — chlit_grammar g;
314 Объявляет — IntegralResult result = 0;
315 Объявляет — typename TokenT::string_type const &token_val = token.get_value();
316 Объявляет — parse_info<typename TokenT::string_type::const_iterator> hit = parse(token_val.begin(), token_val.end(), g[spirit_assign_actor(result)]);
319 Если (!hit.hit)
320   Вызывает BOOST_WAVE_THROW(preprocess_exception, ill_formed_character_literal, token_val.c_str(), token.get_position())
323 Иначе
325   Если ('L' == token_val[0])
327     Если (g.overflow || result > (IntegralResult)(std::numeric_limits<wchar_t>::max)())
331       Записывает в status значение error_character_overflow
334   Иначе
336     Если (g.overflow || result > (IntegralResult)(std::numeric_limits<unsigned char>::max)())
340       Записывает в status значение error_character_overflow
344 Возвращает result
```

<a id="sym-1768293"></a>

## boost::wave::grammars::defined_grammar::defined_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar.hpp, строка 51 · function

```
boost::wave::grammars::defined_grammar::defined_grammar(ContainerT & result_seq_)
```

AST · строки 51–56

```
52 Инициализирует — : result_seq(result_seq_)
54 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "defined_grammar", TRACE_CPP_DEFINED_GRAMMAR)
```

<a id="sym-1768294"></a>

## boost::wave::grammars::defined_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar.hpp, строка 66 · function

```
boost::wave::grammars::defined_grammar::definition::definition(defined_grammar const & self)
```

AST · строки 66–105

```
68 Объявляет — using namespace boost::spirit::classic;
69 Объявляет — using namespace boost::wave;
70 Объявляет — using namespace boost::wave::util;
72 Обновляет defined_op операцией // parens not required, see C++ standard 16.1.1 = с ch_p(T_IDENTIFIER) // token contains 'defined' >> ( ( ch_p(T_LEFTPAREN) >> identifier >> ch_p(T_RIGHTPAREN) ) | identifier )
83 Записывает в identifier значение ch_p(T_IDENTIFIER) [ spirit_append_actor(self.result_seq) ] | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) [ spirit_append_actor(self.result_seq) ] | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) [ spirit_append_actor(self.result_seq) ] | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) [ spirit_append_actor(self.result_seq) ]
103 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(defined_op, TRACE_CPP_DEFINED_GRAMMAR)
104 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(identifier, TRACE_CPP_DEFINED_GRAMMAR)
```

<a id="sym-1768295"></a>

## boost::wave::grammars::defined_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar.hpp, строка 108 · function

```
rule_t const & boost::wave::grammars::defined_grammar::definition::start() const
```

Границы Ctags · строки 108–109

```
109 Возвращает defined_op
```

<a id="sym-1768296"></a>

## boost::wave::grammars::defined_grammar_gen::parse_operator_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar.hpp, строка 144 · function

```
BOOST_WAVE_DEFINED_GRAMMAR_GEN_INLINE boost::spirit::classic::parse_info<typename defined_grammar_gen<LexIteratorT>::iterator1_type> boost::wave::grammars::defined_grammar_gen::parse_operator_defined(iterator1_type const & first,iterator1_type const & last,token_sequence_type & found_qualified_name)
```

AST · строки 144–154

```
148 Объявляет — using namespace boost::spirit::classic;
149 Объявляет — using namespace boost::wave;
151 Объявляет — defined_grammar<token_sequence_type> g(found_qualified_name);
152 Возвращает boost::spirit::classic::parse ( first, last, g, ch_p(T_SPACE) | ch_p(T_CCOMMENT))
```

<a id="sym-1768297"></a>

## boost::wave::grammars::defined_grammar_gen::parse_operator_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar.hpp, строка 161 · function

```
BOOST_WAVE_DEFINED_GRAMMAR_GEN_INLINE boost::spirit::classic::parse_info<typename defined_grammar_gen<LexIteratorT>::iterator2_type> boost::wave::grammars::defined_grammar_gen::parse_operator_defined(iterator2_type const & first,iterator2_type const & last,token_sequence_type & found_qualified_name)
```

AST · строки 161–171

```
165 Объявляет — using namespace boost::spirit::classic;
166 Объявляет — using namespace boost::wave;
168 Объявляет — defined_grammar<token_sequence_type> g(found_qualified_name);
169 Возвращает boost::spirit::classic::parse ( first, last, g, ch_p(T_SPACE) | ch_p(T_CCOMMENT))
```

<a id="sym-1768298"></a>

## boost::wave::grammars::defined_grammar_gen::parse_operator_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar_gen.hpp, строка 63 · prototype

```
boost::spirit::classic::parse_info<iterator1_type> boost::wave::grammars::defined_grammar_gen::parse_operator_defined(iterator1_type const & first,iterator1_type const & last,token_sequence_type & found_qualified_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768299"></a>

## boost::wave::grammars::defined_grammar_gen::parse_operator_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_defined_grammar_gen.hpp, строка 67 · prototype

```
boost::spirit::classic::parse_info<iterator2_type> boost::wave::grammars::defined_grammar_gen::parse_operator_defined(iterator2_type const & first,iterator2_type const & last,token_sequence_type & found_qualified_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768300"></a>

## boost::wave::grammars::impl::convert_intlit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 93 · function

```
boost::wave::grammars::closures::closure_value boost::wave::grammars::impl::convert_intlit::operator ()(TokenT const & token) const
```

AST · строки 93–102

```
95 Операция — typedef boost::wave::grammars::closures::closure_value return_type;
96 Объявляет — bool is_unsigned = false;
97 Объявляет — uint_literal_type ul = intlit_grammar_gen<TokenT>::evaluate(token, is_unsigned);
100 Возвращает is_unsigned ? return_type(ul) : return_type(static_cast<int_literal_type>(ul))
```

<a id="sym-1768301"></a>

## boost::wave::grammars::impl::convert_chlit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 121 · function

```
boost::wave::grammars::closures::closure_value boost::wave::grammars::impl::convert_chlit::operator ()(TokenT const & token) const
```

AST · строки 121–145

```
123 Операция — typedef boost::wave::grammars::closures::closure_value return_type;
124 Объявляет — value_error status = error_noerror;
129 Ветка препроцессора — #if BOOST_WAVE_WCHAR_T_SIGNEDNESS == BOOST_WAVE_WCHAR_T_AUTOSELECT
130   Если ('L' == token.get_value()[0] && std::numeric_limits<wchar_t>::is_signed)
132     Объявляет — int value = chlit_grammar_gen<int, TokenT>::evaluate(token, status);
133     Возвращает return_type(value, status)
135   Ветка препроцессора — #elif BOOST_WAVE_WCHAR_T_SIGNEDNESS == BOOST_WAVE_WCHAR_T_FORCE_SIGNED
136     Если ('L' == token.get_value()[0])
138       Объявляет — int value = chlit_grammar_gen<int, TokenT>::evaluate(token, status);
139       Возвращает return_type(value, status)
143 Объявляет — unsigned int value = chlit_grammar_gen<unsigned int, TokenT>::evaluate(token, status);
144 Возвращает return_type(value, status)
```

<a id="sym-1768302"></a>

## boost::wave::grammars::impl::operator_questionmark::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 164 · function

```
boost::wave::grammars::closures::closure_value boost::wave::grammars::impl::operator_questionmark::operator ()(CondT const & cond,Arg1T & val1,Arg2T const & val2) const
```

Возвращает результат val1.handle_questionmark с аргументами cond, val2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает val1.handle_questionmark(cond, val2)
```

<a id="sym-1768303"></a>

## boost::wave::grammars::impl::operator_to_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 186 · function

```
boost::wave::grammars::closures::closure_value boost::wave::grammars::impl::operator_to_bool::operator ()(ArgT & val) const
```

AST · строки 186–191

```
188 Операция — typedef boost::wave::grammars::closures::closure_value return_type;
189 Возвращает return_type( boost::wave::grammars::closures::as_bool(val), val.is_valid())
```

<a id="sym-1768304"></a>

## boost::wave::grammars::impl::operator_as_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 210 · function

```
bool boost::wave::grammars::impl::operator_as_bool::operator ()(ArgT & val) const
```

Возвращает результат boost::wave::grammars::closures::as_bool с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает boost::wave::grammars::closures::as_bool(val)
```

<a id="sym-1768305"></a>

## boost::wave::grammars::expression_grammar::expression_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 295 · function

```
boost::wave::grammars::expression_grammar::expression_grammar()
```

Передаёт управление BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME с аргументами *this, "expression_grammar", TRACE_CPP_EXPR_GRAMMAR. Сам вызов записан как отдельная инструкция.

AST · строки 295–299

```
297 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "expression_grammar", TRACE_CPP_EXPR_GRAMMAR)
```

<a id="sym-1768306"></a>

## boost::wave::grammars::expression_grammar::expression_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 302 · prototype

```
boost::wave::grammars::expression_grammar::expression_grammar(expression_grammar const &)
```

Комментарий исходника

```
no need for copy constructor/assignment operator
```

<a id="sym-1768307"></a>

## boost::wave::grammars::expression_grammar::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 303 · prototype

```
expression_grammar & boost::wave::grammars::expression_grammar::operator =(expression_grammar const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768308"></a>

## boost::wave::grammars::expression_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 332 · function

```
boost::wave::grammars::expression_grammar::definition::definition(expression_grammar const & self)
```

AST · строки 332–736

```
334 Объявляет — using namespace boost::spirit::classic;
335 Объявляет — using namespace phoenix;
336 Объявляет — using namespace boost::wave;
337 Объявляет — using boost::wave::util::pattern_p;
339 Записывает в pp_expression значение const_exp[self.val = arg1]
343 Записывает в const_exp значение logical_or_exp[const_exp.val = arg1] >> !(const_exp_subrule = ch_p(T_QUESTION_MARK) >> const_exp [ const_exp_subrule.val = arg1 ] >> ch_p(T_COLON) >> const_exp [ const_exp_subrule.val = impl::questionmark(const_exp.val, const_exp_subrule.val, arg1) ] )[const_exp.val = arg1]
361 Записывает в logical_or_exp значение logical_and_exp[logical_or_exp.val = arg1] >> *( if_p(impl::as_bool(logical_or_exp.val)) [ // if one of the || operators is true, no more // evaluation is required pattern_p(T_OROR, MainTokenMask) >> logical_and_exp_nocalc [ logical_or_exp.val = impl::to_bool(logical_or_exp.val) ] ] .else_p [ pattern_p(T_OROR, MainTokenMask) >> logical_and_exp [ logical_or_exp.val = impl::binary_or(logical_or_exp.val, arg1) ] ] )
386 Записывает в logical_and_exp значение inclusive_or_exp[logical_and_exp.val = arg1] >> *( if_p(impl::as_bool(logical_and_exp.val)) [ pattern_p(T_ANDAND, MainTokenMask) >> inclusive_or_exp [ logical_and_exp.val = impl::binary_and(logical_and_exp.val, arg1) ] ] .else_p [ // if one of the && operators is false, no more // evaluation is required pattern_p(T_ANDAND, MainTokenMask) >> inclusive_or_exp_nocalc [ logical_and_exp.val = impl::to_bool(logical_and_exp.val) ] ] )
411 Записывает в inclusive_or_exp значение exclusive_or_exp[inclusive_or_exp.val = arg1] >> *( pattern_p(T_OR, MainTokenMask) >> exclusive_or_exp [ inclusive_or_exp.val = impl::binary_bitor(inclusive_or_exp.val, arg1) ] )
422 Записывает в exclusive_or_exp значение and_exp[exclusive_or_exp.val = arg1] >> *( pattern_p(T_XOR, MainTokenMask) >> and_exp [ exclusive_or_exp.val = impl::binary_bitxor(exclusive_or_exp.val, arg1) ] )
433 Записывает в and_exp значение cmp_equality[and_exp.val = arg1] >> *( pattern_p(T_AND, MainTokenMask) >> cmp_equality [ and_exp.val = impl::binary_bitand(and_exp.val, arg1) ] )
444 Записывает в cmp_equality значение cmp_relational[cmp_equality.val = arg1] >> *( ch_p(T_EQUAL) >> cmp_relational [ cmp_equality.val = impl::binary_eq(cmp_equality.val, arg1) ] | pattern_p(T_NOTEQUAL, MainTokenMask) >> cmp_relational [ cmp_equality.val = impl::binary_ne(cmp_equality.val, arg1) ] )
461 Записывает в cmp_relational значение shift_exp[cmp_relational.val = arg1] >> *( ch_p(T_LESSEQUAL) >> shift_exp [ cmp_relational.val = impl::binary_lesseq(cmp_relational.val, arg1) ] | ch_p(T_GREATEREQUAL) >> shift_exp [ cmp_relational.val = impl::binary_greateq(cmp_relational.val, arg1) ] | ch_p(T_LESS) >> shift_exp [ cmp_relational.val = impl::binary_less(cmp_relational.val, arg1) ] | ch_p(T_GREATER) >> shift_exp [ cmp_relational.val = impl::binary_greater(cmp_relational.val, arg1) ] )
490 Записывает в shift_exp значение add_exp[shift_exp.val = arg1] >> *( ch_p(T_SHIFTLEFT) >> add_exp [ shift_exp.val <<= arg1 ] | ch_p(T_SHIFTRIGHT) >> add_exp [ shift_exp.val >>= arg1 ] )
505 Записывает в add_exp значение multiply_exp[add_exp.val = arg1] >> *( ch_p(T_PLUS) >> multiply_exp [ add_exp.val += arg1 ] | ch_p(T_MINUS) >> multiply_exp [ add_exp.val -= arg1 ] )
520 Записывает в multiply_exp значение unary_exp[multiply_exp.val = arg1] >> *( ch_p(T_STAR) >> unary_exp [ multiply_exp.val *= arg1 ] | ch_p(T_DIVIDE) >> unary_exp [ multiply_exp.val /= arg1 ] | ch_p(T_PERCENT) >> unary_exp [ multiply_exp.val %= arg1 ] )
540 Записывает в unary_exp значение primary_exp[unary_exp.val = arg1] | ch_p(T_PLUS) >> unary_exp [ unary_exp.val = arg1 ] | ch_p(T_MINUS) >> unary_exp [ unary_exp.val = -arg1 ] | pattern_p(T_COMPL, MainTokenMask) >> unary_exp [ unary_exp.val = ~arg1 ] | pattern_p(T_NOT, MainTokenMask) >> unary_exp [ unary_exp.val = impl::unary_neg(arg1) ]
560 Записывает в primary_exp значение constant[primary_exp.val = arg1] | ch_p(T_LEFTPAREN) >> const_exp[primary_exp.val = arg1] >> ch_p(T_RIGHTPAREN)
567 Записывает в constant значение ch_p(T_PP_NUMBER) [ constant.val = impl::as_intlit(arg1) ] | ch_p(T_INTLIT) [ constant.val = impl::as_intlit(arg1) ] | ch_p(T_LONGINTLIT) [ constant.val = impl::as_intlit(arg1) ] | ch_p(T_CHARLIT) [ constant.val = impl::as_chlit(arg1) ]
588 Записывает в const_exp_nocalc значение logical_or_exp_nocalc >> !( ch_p(T_QUESTION_MARK) >> const_exp_nocalc >> ch_p(T_COLON) >> const_exp_nocalc )
597 Записывает в logical_or_exp_nocalc значение logical_and_exp_nocalc >> *( pattern_p(T_OROR, MainTokenMask) >> logical_and_exp_nocalc )
604 Записывает в logical_and_exp_nocalc значение inclusive_or_exp_nocalc >> *( pattern_p(T_ANDAND, MainTokenMask) >> inclusive_or_exp_nocalc )
611 Записывает в inclusive_or_exp_nocalc значение exclusive_or_exp_nocalc >> *( pattern_p(T_OR, MainTokenMask) >> exclusive_or_exp_nocalc )
618 Записывает в exclusive_or_exp_nocalc значение and_exp_nocalc >> *( pattern_p(T_XOR, MainTokenMask) >> and_exp_nocalc )
625 Записывает в and_exp_nocalc значение cmp_equality_nocalc >> *( pattern_p(T_AND, MainTokenMask) >> cmp_equality_nocalc )
632 Записывает в cmp_equality_nocalc значение cmp_relational_nocalc >> *( ch_p(T_EQUAL) >> cmp_relational_nocalc | pattern_p(T_NOTEQUAL, MainTokenMask) >> cmp_relational_nocalc )
641 Записывает в cmp_relational_nocalc значение shift_exp_nocalc >> *( ch_p(T_LESSEQUAL) >> shift_exp_nocalc | ch_p(T_GREATEREQUAL) >> shift_exp_nocalc | ch_p(T_LESS) >> shift_exp_nocalc | ch_p(T_GREATER) >> shift_exp_nocalc )
654 Записывает в shift_exp_nocalc значение add_exp_nocalc >> *( ch_p(T_SHIFTLEFT) >> add_exp_nocalc | ch_p(T_SHIFTRIGHT) >> add_exp_nocalc )
663 Записывает в add_exp_nocalc значение multiply_exp_nocalc >> *( ch_p(T_PLUS) >> multiply_exp_nocalc | ch_p(T_MINUS) >> multiply_exp_nocalc )
672 Записывает в multiply_exp_nocalc значение unary_exp_nocalc >> *( ch_p(T_STAR) >> unary_exp_nocalc | ch_p(T_DIVIDE) >> unary_exp_nocalc | ch_p(T_PERCENT) >> unary_exp_nocalc )
683 Записывает в unary_exp_nocalc значение primary_exp_nocalc | ch_p(T_PLUS) >> unary_exp_nocalc | ch_p(T_MINUS) >> unary_exp_nocalc | pattern_p(T_COMPL, MainTokenMask) >> unary_exp_nocalc | pattern_p(T_NOT, MainTokenMask) >> unary_exp_nocalc
691 Записывает в primary_exp_nocalc значение constant_nocalc | ch_p(T_LEFTPAREN) >> const_exp_nocalc >> ch_p(T_RIGHTPAREN)
698 Записывает в constant_nocalc значение ch_p(T_PP_NUMBER) | ch_p(T_INTLIT) | ch_p(T_LONGINTLIT) | ch_p(T_CHARLIT)
705 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(pp_expression, TRACE_CPP_EXPR_GRAMMAR)
706 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(const_exp, TRACE_CPP_EXPR_GRAMMAR)
707 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(logical_or_exp, TRACE_CPP_EXPR_GRAMMAR)
708 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(logical_and_exp, TRACE_CPP_EXPR_GRAMMAR)
709 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(inclusive_or_exp, TRACE_CPP_EXPR_GRAMMAR)
710 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(exclusive_or_exp, TRACE_CPP_EXPR_GRAMMAR)
711 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(and_exp, TRACE_CPP_EXPR_GRAMMAR)
712 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(cmp_equality, TRACE_CPP_EXPR_GRAMMAR)
713 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(cmp_relational, TRACE_CPP_EXPR_GRAMMAR)
714 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(shift_exp, TRACE_CPP_EXPR_GRAMMAR)
715 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(add_exp, TRACE_CPP_EXPR_GRAMMAR)
716 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(multiply_exp, TRACE_CPP_EXPR_GRAMMAR)
717 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(unary_exp, TRACE_CPP_EXPR_GRAMMAR)
718 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(primary_exp, TRACE_CPP_EXPR_GRAMMAR)
719 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(constant, TRACE_CPP_EXPR_GRAMMAR)
720 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(const_exp_subrule, TRACE_CPP_EXPR_GRAMMAR)
722 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(const_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
723 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(logical_or_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
724 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(logical_and_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
725 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(inclusive_or_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
726 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(exclusive_or_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
727 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(and_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
728 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(cmp_equality_nocalc, TRACE_CPP_EXPR_GRAMMAR)
729 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(cmp_relational_nocalc, TRACE_CPP_EXPR_GRAMMAR)
730 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(shift_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
731 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(add_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
732 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(multiply_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
733 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(unary_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
734 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(primary_exp_nocalc, TRACE_CPP_EXPR_GRAMMAR)
735 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(constant_nocalc, TRACE_CPP_EXPR_GRAMMAR)
```

<a id="sym-1768309"></a>

## boost::wave::grammars::expression_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 739 · function

```
simple_rule_t const & boost::wave::grammars::expression_grammar::definition::start() const
```

Границы Ctags · строки 739–740

```
740 Возвращает pp_expression
```

<a id="sym-1768310"></a>

## boost::wave::grammars::expression_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar.hpp, строка 763 · function

```
BOOST_WAVE_EXPRGRAMMAR_GEN_INLINE bool boost::wave::grammars::expression_grammar_gen::evaluate(typename token_sequence_type::const_iterator const & first,typename token_sequence_type::const_iterator const & last,typename token_type::position_type const & act_pos,bool if_block_status,value_error & status)
```

AST с фрагментами · строки 763–861

```
769 Объявляет — using namespace boost::spirit::classic;
770 Объявляет — using namespace boost::wave;
771 Объявляет — using namespace boost::wave::grammars::closures;
773 Объявляет — using boost::wave::util::impl::as_string;
775 Операция — typedef typename token_sequence_type::const_iterator iterator_type;
776 Операция — typedef typename token_sequence_type::value_type::string_type string_type;
778 Объявляет — parse_info<iterator_type> hit(first);
779 Объявляет — closure_value result;
781 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
782   Фрагмент с неоднозначным синтаксисом — try
785 Объявляет — expression_grammar g;
786 Записывает в hit значение parse (first, last, g[spirit_assign_actor(result)], ch_p(T_SPACE) | ch_p(T_CCOMMENT) | ch_p(T_CPPCOMMENT))
789 Если (!hit.hit)
791   Если (if_block_status)
792     Объявляет — string_type expression = as_string<string_type>(first, last);
793     Если (0 == expression.size())
794       Записывает в expression значение "<empty expression>"
795     Вызывает BOOST_WAVE_THROW(preprocess_exception, ill_formed_expression, expression.c_str(), act_pos)
797     Возвращает false
799   Иначе
801     Возвращает false
805 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
806   Вложенное определение — catch (boost::wave::preprocess_exception const& e) {
819 Если (!hit.full)
823   Объявляет — iterator_type next = hit.stop;
825   Цикл с условием — while (next != last)
826     Выбор ветви — switch (token_id(*next))
827       Ветка T_SPACE
828       Ветка T_SPACE2
829       Ветка T_CCOMMENT
830         Выходит из ближайшего цикла или switch — break;
832       Ветка T_NEWLINE
833       Ветка T_EOF
834       Ветка T_CPPCOMMENT
835         Возвращает as_bool(result)
837       Ветка default
839         Если (if_block_status)
840           Объявляет — string_type expression = as_string<string_type>(first, last);
841           Если (0 == expression.size())
842             Записывает в expression значение "<empty expression>"
843           Вызывает BOOST_WAVE_THROW(preprocess_exception, ill_formed_expression, expression.c_str(), act_pos)
845           Возвращает false
847         Иначе
849           Возвращает false
852     Операция — ++next
856 Если (error_noerror != result.is_valid())
857   Записывает в status значение result.is_valid()
860 Возвращает as_bool(result)
```

<a id="sym-1768311"></a>

## boost::wave::grammars::expression_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_grammar_gen.hpp, строка 54 · prototype

```
bool boost::wave::grammars::expression_grammar_gen::evaluate(typename token_sequence_type::const_iterator const & first,typename token_sequence_type::const_iterator const & last,typename token_type::position_type const & tok,bool if_block_status,value_error & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768312"></a>

## boost::wave::grammars::closures::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 35 · prototype

```
bool boost::wave::grammars::closures::as_bool(closure_value const & v)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768325)

<a id="sym-1768313"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 55 · function

```
boost::wave::grammars::closures::closure_value::closure_value(value_error valid_=error_noerror)
```

AST · строки 55–57

```
56 Инициализирует — : type(is_int), valid(valid_)
57 Записывает в value.i значение 0
```

<a id="sym-1768314"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 58 · function

```
boost::wave::grammars::closures::closure_value::closure_value(int i,value_error valid_=error_noerror)
```

AST · строки 58–60

```
59 Инициализирует — : type(is_int), valid(valid_)
60 Записывает в value.i значение i
```

<a id="sym-1768315"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 61 · function

```
boost::wave::grammars::closures::closure_value::closure_value(unsigned int ui,value_error valid_=error_noerror)
```

AST · строки 61–63

```
62 Инициализирует — : type(is_uint), valid(valid_)
63 Записывает в value.ui значение ui
```

<a id="sym-1768316"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 64 · function

```
boost::wave::grammars::closures::closure_value::closure_value(int_literal_type i,value_error valid_=error_noerror)
```

AST · строки 64–66

```
65 Инициализирует — : type(is_int), valid(valid_)
66 Записывает в value.i значение i
```

<a id="sym-1768317"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 67 · function

```
boost::wave::grammars::closures::closure_value::closure_value(uint_literal_type ui,value_error valid_=error_noerror)
```

AST · строки 67–69

```
68 Инициализирует — : type(is_uint), valid(valid_)
69 Записывает в value.ui значение ui
```

<a id="sym-1768318"></a>

## boost::wave::grammars::closures::closure_value::closure_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 70 · function

```
boost::wave::grammars::closures::closure_value::closure_value(bool b,value_error valid_=error_noerror)
```

AST · строки 70–72

```
71 Инициализирует — : type(is_bool), valid(valid_)
72 Записывает в value.b значение b
```

<a id="sym-1768319"></a>

## boost::wave::grammars::closures::closure_value::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 74 · function

```
value_type boost::wave::grammars::closures::closure_value::get_type() const
```

AST · строки 74–74

```
74 Возвращает type
```

<a id="sym-1768320"></a>

## boost::wave::grammars::closures::closure_value::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 75 · function

```
value_error boost::wave::grammars::closures::closure_value::is_valid() const
```

AST · строки 75–75

```
75 Возвращает valid
```

<a id="sym-1768321"></a>

## boost::wave::grammars::closures::as_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 78 · function

```
int_literal_type boost::wave::grammars::closures::as_int(closure_value const & v)
```

AST · строки 78–86

```
80 Выбор ветви — switch (v.type)
81   Ветка is_uint
81     Возвращает v.value.ui
82   Ветка is_bool
82     Возвращает v.value.b ? 1 : 0
83   Ветка is_int
83     Выходит из ближайшего цикла или switch — break;
85 Возвращает v.value.i
```

<a id="sym-1768322"></a>

## boost::wave::grammars::closures::as_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 87 · function

```
uint_literal_type boost::wave::grammars::closures::as_uint(closure_value const & v)
```

AST · строки 87–95

```
89 Выбор ветви — switch (v.type)
90   Ветка is_uint
90     Возвращает v.value.ui
91   Ветка is_bool
91     Возвращает v.value.b ? 1 : 0
92   Ветка is_int
92     Выходит из ближайшего цикла или switch — break;
94 Возвращает v.value.i
```

<a id="sym-1768323"></a>

## boost::wave::grammars::closures::as_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 96 · function

```
int_literal_type boost::wave::grammars::closures::as_long(closure_value const & v)
```

AST · строки 96–104

```
98 Выбор ветви — switch (v.type)
99   Ветка is_uint
99     Возвращает v.value.ui
100   Ветка is_bool
100     Возвращает v.value.b ? 1 : 0
101   Ветка is_int
101     Выходит из ближайшего цикла или switch — break;
103 Возвращает v.value.i
```

<a id="sym-1768324"></a>

## boost::wave::grammars::closures::as_ulong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 105 · function

```
uint_literal_type boost::wave::grammars::closures::as_ulong(closure_value const & v)
```

AST · строки 105–113

```
107 Выбор ветви — switch (v.type)
108   Ветка is_uint
108     Возвращает v.value.ui
109   Ветка is_bool
109     Возвращает v.value.b ? 1 : 0
110   Ветка is_int
110     Выходит из ближайшего цикла или switch — break;
112 Возвращает v.value.i
```

<a id="sym-1768325"></a>

## boost::wave::grammars::closures::as_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 114 · function

```
bool boost::wave::grammars::closures::as_bool(closure_value const & v)
```

AST · строки 114–122

```
116 Выбор ветви — switch (v.type)
117   Ветка is_uint
117     Возвращает v.value.ui != 0
118   Ветка is_bool
118     Возвращает v.value.b
119   Ветка is_int
119     Выходит из ближайшего цикла или switch — break;
121 Возвращает v.value.i != 0.0
```

<a id="sym-1768326"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 125 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(closure_value const & rhs)
```

Границы Ctags · строки 125–145

```
127 Выбор ветви — switch (rhs.get_type())
128   Ветка is_int
129     Записывает в value.i значение as_long(rhs)
130     Записывает в type значение is_int
131     Выходит из ближайшего цикла или switch — break;
133   Ветка is_uint
134     Записывает в value.ui значение as_ulong(rhs)
135     Записывает в type значение is_uint
136     Выходит из ближайшего цикла или switch — break;
138   Ветка is_bool
139     Записывает в value.b значение as_bool(rhs)
140     Записывает в type значение is_bool
141     Выходит из ближайшего цикла или switch — break;
143 Записывает в valid значение rhs.valid
144 Возвращает *this
```

<a id="sym-1768327"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 146 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(int rhs)
```

Границы Ctags · строки 146–152

```
148 Записывает в type значение is_int
149 Записывает в value.i значение rhs
150 Записывает в valid значение error_noerror
151 Возвращает *this
```

<a id="sym-1768328"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 153 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(unsigned int rhs)
```

Границы Ctags · строки 153–159

```
155 Записывает в type значение is_uint
156 Записывает в value.ui значение rhs
157 Записывает в valid значение error_noerror
158 Возвращает *this
```

<a id="sym-1768329"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 160 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(int_literal_type rhs)
```

Границы Ctags · строки 160–166

```
162 Записывает в type значение is_int
163 Записывает в value.i значение rhs
164 Записывает в valid значение error_noerror
165 Возвращает *this
```

<a id="sym-1768330"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 167 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(uint_literal_type rhs)
```

Границы Ctags · строки 167–173

```
169 Записывает в type значение is_uint
170 Записывает в value.ui значение rhs
171 Записывает в valid значение error_noerror
172 Возвращает *this
```

<a id="sym-1768331"></a>

## boost::wave::grammars::closures::closure_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 174 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator =(bool rhs)
```

Границы Ctags · строки 174–180

```
176 Записывает в type значение is_bool
177 Записывает в value.b значение rhs
178 Записывает в valid значение error_noerror
179 Возвращает *this
```

<a id="sym-1768332"></a>

## boost::wave::grammars::closures::closure_value::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 183 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator +=(closure_value const & rhs)
```

Границы Ctags · строки 183–251

```
185 Выбор ветви — switch (type)
186   Ветка is_int
187     Выбор ветви — switch(rhs.type)
188       Ветка is_bool
191         Если (((std::numeric_limits<int_literal_type>::max)() - as_long(rhs)) < value.i)
194           Записывает в valid значение error_integer_overflow
196         Иначе
197           Обновляет value.i операцией += с as_long(rhs)
200         Выходит из ближайшего цикла или switch — break;
202       Ветка is_int
204         Если (((rhs.value.i > 0) && (((std::numeric_limits<int_literal_type>::max)() - rhs.value.i) < value.i)) || ((rhs.value.i < 0) && (((std::numeric_limits<int_literal_type>::min)() - rhs.value.i) > value.i)))
210           Записывает в valid значение error_integer_overflow
212         Иначе
213           Обновляет value.i операцией += с rhs.value.i
216         Выходит из ближайшего цикла или switch — break;
218       Ветка is_uint
220         Объявляет — uint_literal_type result = value.ui + rhs.value.ui;
221         Если (result < value.ui)
222           Записывает в valid значение error_integer_overflow
224         Иначе
225           Записывает в value.ui значение result
226           Записывает в type значение is_uint
229         Выходит из ближайшего цикла или switch — break;
231     Выходит из ближайшего цикла или switch — break;
233   Ветка is_uint
235     Объявляет — uint_literal_type result = value.ui + as_ulong(rhs);
236     Если (result < value.ui)
237       Записывает в valid значение error_integer_overflow
239     Иначе
240       Записывает в value.ui значение result
243     Выходит из ближайшего цикла или switch — break;
245   Ветка is_bool
246     Записывает в value.i значение value.b + as_bool(rhs)
247     Записывает в type значение is_int
249 Записывает в valid значение (value_error)(valid | rhs.valid)
250 Возвращает *this
```

<a id="sym-1768333"></a>

## boost::wave::grammars::closures::closure_value::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 252 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator -=(closure_value const & rhs)
```

Границы Ctags · строки 252–350

```
254 Выбор ветви — switch (type)
255   Ветка is_int
256     Выбор ветви — switch(rhs.type)
257       Ветка is_bool
259         Если (((std::numeric_limits<int_literal_type>::min)() + as_long(rhs)) > value.i)
262           Записывает в valid значение error_integer_overflow
264         Иначе
265           Обновляет value.i операцией -= с as_long(rhs)
268         Выходит из ближайшего цикла или switch — break;
270       Ветка is_int
272         Если (((rhs.value.i < 0) && (((std::numeric_limits<int_literal_type>::max)() + rhs.value.i) < value.i)) || ((rhs.value.i > 0) && (((std::numeric_limits<int_literal_type>::min)() + rhs.value.i) > value.i)))
278           Записывает в valid значение error_integer_overflow
280         Иначе
281           Обновляет value.i операцией -= с rhs.value.i
284         Выходит из ближайшего цикла или switch — break;
286       Ветка is_uint
288         Объявляет — uint_literal_type result = value.ui - rhs.value.ui;
289         Если (result > value.ui)
290           Записывает в valid значение error_integer_overflow
292         Иначе
293           Записывает в value.ui значение result
294           Записывает в type значение is_uint
297         Выходит из ближайшего цикла или switch — break;
299     Выходит из ближайшего цикла или switch — break;
301   Ветка is_uint
302     Выбор ветви — switch(rhs.type)
303       Ветка is_bool
305         Объявляет — uint_literal_type result = value.ui - as_ulong(rhs);
306         Если (result > value.ui)
308           Записывает в valid значение error_integer_overflow
310         Иначе
311           Записывает в value.ui значение result
314         Выходит из ближайшего цикла или switch — break;
316       Ветка is_int
318         Объявляет — uint_literal_type result = value.ui - rhs.value.i;
319         Если ((rhs.value.i > 0L && result > value.ui) || (rhs.value.i < 0L && result < value.ui))
322           Записывает в valid значение error_integer_overflow
324         Иначе
325           Записывает в value.ui значение result
328         Выходит из ближайшего цикла или switch — break;
330       Ветка is_uint
332         Объявляет — uint_literal_type result = value.ui - rhs.value.ui;
333         Если (result > value.ui)
334           Записывает в valid значение error_integer_overflow
336         Иначе
337           Записывает в value.ui значение result
340         Выходит из ближайшего цикла или switch — break;
342     Выходит из ближайшего цикла или switch — break;
344   Ветка is_bool
345     Записывает в value.i значение value.b - as_bool(rhs)
346     Записывает в type значение is_int
348 Записывает в valid значение (value_error)(valid | rhs.valid)
349 Возвращает *this
```

<a id="sym-1768334"></a>

## boost::wave::grammars::closures::closure_value::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 351 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator *=(closure_value const & rhs)
```

Границы Ctags · строки 351–435

```
353 Выбор ветви — switch (type)
354   Ветка is_int
355     Выбор ветви — switch(rhs.type)
356       Ветка is_bool
356         Обновляет value.i операцией *= с as_long(rhs)
356         Выходит из ближайшего цикла или switch — break;
357       Ветка is_int
361         Объявляет — int_literal_type mx = (std::numeric_limits<int_literal_type>::max)();
362         Объявляет — int_literal_type mn = (std::numeric_limits<int_literal_type>::min)();
364         Объявляет — bool ovflw = (value.i > 0) ? ((rhs.value.i > 0) ? (value.i > (mx / rhs.value.i)) : (rhs.value.i < (mn / value.i))) : ((rhs.value.i > 0) ? (value.i < (mn / rhs.value.i)) : ((value.i != 0) && (rhs.value.i < (mx / value.i))));
369         Если (ovflw)
371           Записывает в valid значение error_integer_overflow
373         Иначе
374           Обновляет value.i операцией *= с rhs.value.i
377         Выходит из ближайшего цикла или switch — break;
379       Ветка is_uint
381         Объявляет — uint_literal_type result = value.ui * rhs.value.ui;
382         Если (0 != value.ui && 0 != rhs.value.ui && (result / value.ui != rhs.value.ui || result / rhs.value.ui != value.ui) )
387           Записывает в valid значение error_integer_overflow
389         Иначе
390           Записывает в value.ui значение result
391           Записывает в type значение is_uint
394         Выходит из ближайшего цикла или switch — break;
396     Выходит из ближайшего цикла или switch — break;
398   Ветка is_uint
400     Объявляет — uint_literal_type rhs_val = as_ulong(rhs);
401     Объявляет — uint_literal_type result = value.ui * rhs_val;
402     Если (0 != value.ui && 0 != rhs_val && (result / value.ui != rhs_val || result / rhs_val != value.ui) )
407       Записывает в valid значение error_integer_overflow
409     Иначе
410       Записывает в value.ui значение result
411       Записывает в type значение is_uint
414     Выходит из ближайшего цикла или switch — break;
416   Ветка is_bool
417     Выбор ветви — switch (rhs.type)
418       Ветка is_int
419         Записывает в value.i значение (value.b ? 1 : 0) * rhs.value.i
420         Записывает в type значение is_int
421         Выходит из ближайшего цикла или switch — break;
423       Ветка is_uint
424         Записывает в value.ui значение (value.b ? 1 : 0) * rhs.value.ui
425         Записывает в type значение is_uint
426         Выходит из ближайшего цикла или switch — break;
428       Ветка is_bool
429         Записывает в value.b значение 0 != ((value.b ? 1 : 0) * (rhs.value.b ? 1 : 0))
430         Выходит из ближайшего цикла или switch — break;
433 Записывает в valid значение (value_error)(valid | rhs.valid)
434 Возвращает *this
```

<a id="sym-1768335"></a>

## boost::wave::grammars::closures::closure_value::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 436 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator /=(closure_value const & rhs)
```

Границы Ctags · строки 436–499

```
438 Выбор ветви — switch (type)
439   Ветка is_int
440     Выбор ветви — switch(rhs.type)
441       Ветка is_bool
442       Ветка is_int
443         Если (as_long(rhs) != 0)
444           Если (std::numeric_limits<int_literal_type>::min() == value.i && -1 == rhs.value.i)
447             Записывает в valid значение error_integer_overflow
449           Иначе
450             Обновляет value.i операцией /= с as_long(rhs)
453         Иначе
454           Записывает в valid значение error_division_by_zero
456         Выходит из ближайшего цикла или switch — break;
458       Ветка is_uint
459         Если (rhs.value.ui != 0)
460           Обновляет value.ui операцией /= с rhs.value.ui
461           Записывает в type значение is_uint
463         Иначе
464           Записывает в valid значение error_division_by_zero
466         Выходит из ближайшего цикла или switch — break;
468     Выходит из ближайшего цикла или switch — break;
470   Ветка is_uint
471     Если (as_ulong(rhs) != 0)
472       Обновляет value.ui операцией /= с as_ulong(rhs)
473     Иначе
474       Записывает в valid значение error_division_by_zero
475     Выходит из ближайшего цикла или switch — break;
477   Ветка is_bool
478     Если (as_bool(rhs))
479       Выбор ветви — switch(rhs.type)
480         Ветка is_int
481           Записывает в value.i значение (value.b ? 1 : 0) / rhs.value.i
482           Записывает в type значение is_int
483           Выходит из ближайшего цикла или switch — break;
485         Ветка is_uint
486           Записывает в value.i значение (value.b ? 1 : 0) / rhs.value.ui
487           Записывает в type значение is_int
488           Выходит из ближайшего цикла или switch — break;
490         Ветка is_bool
491           Выходит из ближайшего цикла или switch — break;
494     Иначе
495       Записывает в valid значение error_division_by_zero
498 Возвращает *this
```

<a id="sym-1768336"></a>

## boost::wave::grammars::closures::closure_value::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 500 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator %=(closure_value const & rhs)
```

Границы Ctags · строки 500–562

```
502 Выбор ветви — switch (type)
503   Ветка is_int
504     Выбор ветви — switch(rhs.type)
505       Ветка is_bool
506       Ветка is_int
507         Если (as_long(rhs) != 0)
508           Если (value.i == -value.i && -1 == rhs.value.i)
510             Записывает в valid значение error_integer_overflow
512           Иначе
513             Обновляет value.i операцией %= с as_long(rhs)
516         Иначе
517           Записывает в valid значение error_division_by_zero
519         Выходит из ближайшего цикла или switch — break;
521       Ветка is_uint
522         Если (rhs.value.ui != 0)
523           Обновляет value.ui операцией %= с rhs.value.ui
524           Записывает в type значение is_uint
526         Иначе
527           Записывает в valid значение error_division_by_zero
529         Выходит из ближайшего цикла или switch — break;
531     Выходит из ближайшего цикла или switch — break;
533   Ветка is_uint
534     Если (as_ulong(rhs) != 0)
535       Обновляет value.ui операцией %= с as_ulong(rhs)
536     Иначе
537       Записывает в valid значение error_division_by_zero
538     Выходит из ближайшего цикла или switch — break;
540   Ветка is_bool
541     Если (as_bool(rhs))
542       Выбор ветви — switch(rhs.type)
543         Ветка is_int
544           Записывает в value.i значение (value.b ? 1 : 0) % rhs.value.i
545           Записывает в type значение is_int
546           Выходит из ближайшего цикла или switch — break;
548         Ветка is_uint
549           Записывает в value.i значение (value.b ? 1 : 0) % rhs.value.ui
550           Записывает в type значение is_int
551           Выходит из ближайшего цикла или switch — break;
553         Ветка is_bool
554           Выходит из ближайшего цикла или switch — break;
557     Иначе
558       Записывает в valid значение error_division_by_zero
561 Возвращает *this
```

<a id="sym-1768337"></a>

## boost::wave::grammars::closures::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 565 · function

```
closure_value boost::wave::grammars::closures::operator -(closure_value const & rhs)
```

AST · строки 565–584

```
567 Выбор ветви — switch (rhs.type)
568   Ветка is_int
570     Объявляет — int_literal_type value = as_long(rhs);
571     Если (value != 0 && value == -value)
572       Возвращает closure_value(-value, error_integer_overflow)
573     Возвращает closure_value(-value, rhs.valid)
576   Ветка is_bool
576     Возвращает closure_value(-as_long(rhs), rhs.valid)
577   Ветка is_uint
577     Выходит из ближайшего цикла или switch — break;
580 Объявляет — int_literal_type value = as_ulong(rhs);
581 Если (value != 0 && value == -value)
582   Возвращает closure_value(-value, error_integer_overflow)
583 Возвращает closure_value(-value, rhs.valid)
```

<a id="sym-1768338"></a>

## boost::wave::grammars::closures::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 586 · function

```
closure_value boost::wave::grammars::closures::operator ~(closure_value const & rhs)
```

AST · строки 586–589

```
588 Возвращает closure_value(~as_ulong(rhs), rhs.valid)
```

<a id="sym-1768339"></a>

## boost::wave::grammars::closures::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 591 · function

```
closure_value boost::wave::grammars::closures::operator !(closure_value const & rhs)
```

AST · строки 591–599

```
593 Выбор ветви — switch (rhs.type)
594   Ветка is_int
594     Возвращает closure_value(!as_long(rhs), rhs.valid)
595   Ветка is_bool
595     Возвращает closure_value(!as_bool(rhs), rhs.valid)
596   Ветка is_uint
596     Выходит из ближайшего цикла или switch — break;
598 Возвращает closure_value(!as_ulong(rhs), rhs.valid)
```

<a id="sym-1768340"></a>

## boost::wave::grammars::closures::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 603 · function

```
closure_value boost::wave::grammars::closures::operator ==(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 603–619

```
605 Объявляет — bool cmp = false;
606 Выбор ветви — switch (lhs.type)
607   Ветка is_int
608     Выбор ветви — switch(rhs.type)
609       Ветка is_bool
609         Записывает в cmp значение as_bool(lhs) == rhs.value.b
609         Выходит из ближайшего цикла или switch — break;
610       Ветка is_int
610         Записывает в cmp значение lhs.value.i == rhs.value.i
610         Выходит из ближайшего цикла или switch — break;
611       Ветка is_uint
611         Записывает в cmp значение lhs.value.ui == rhs.value.ui
611         Выходит из ближайшего цикла или switch — break;
613     Выходит из ближайшего цикла или switch — break;
615   Ветка is_uint
615     Записывает в cmp значение lhs.value.ui == as_ulong(rhs)
615     Выходит из ближайшего цикла или switch — break;
616   Ветка is_bool
616     Записывает в cmp значение lhs.value.b == as_bool(rhs)
616     Выходит из ближайшего цикла или switch — break;
618 Возвращает closure_value(cmp, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768341"></a>

## boost::wave::grammars::closures::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 621 · function

```
closure_value boost::wave::grammars::closures::operator !=(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 621–624

```
623 Возвращает closure_value(!as_bool(lhs == rhs), (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768342"></a>

## boost::wave::grammars::closures::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 626 · function

```
closure_value boost::wave::grammars::closures::operator >(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 626–642

```
628 Объявляет — bool cmp = false;
629 Выбор ветви — switch (lhs.type)
630   Ветка is_int
631     Выбор ветви — switch(rhs.type)
632       Ветка is_bool
632         Записывает в cmp значение lhs.value.i > as_long(rhs)
632         Выходит из ближайшего цикла или switch — break;
633       Ветка is_int
633         Записывает в cmp значение lhs.value.i > rhs.value.i
633         Выходит из ближайшего цикла или switch — break;
634       Ветка is_uint
634         Записывает в cmp значение lhs.value.ui > rhs.value.ui
634         Выходит из ближайшего цикла или switch — break;
636     Выходит из ближайшего цикла или switch — break;
638   Ветка is_uint
638     Записывает в cmp значение lhs.value.ui > as_ulong(rhs)
638     Выходит из ближайшего цикла или switch — break;
639   Ветка is_bool
639     Записывает в cmp значение lhs.value.b > as_bool(rhs)
639     Выходит из ближайшего цикла или switch — break;
641 Возвращает closure_value(cmp, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768343"></a>

## boost::wave::grammars::closures::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 644 · function

```
closure_value boost::wave::grammars::closures::operator <(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 644–660

```
646 Объявляет — bool cmp = false;
647 Выбор ветви — switch (lhs.type)
648   Ветка is_int
649     Выбор ветви — switch(rhs.type)
650       Ветка is_bool
650         Записывает в cmp значение lhs.value.i < as_long(rhs)
650         Выходит из ближайшего цикла или switch — break;
651       Ветка is_int
651         Записывает в cmp значение lhs.value.i < rhs.value.i
651         Выходит из ближайшего цикла или switch — break;
652       Ветка is_uint
652         Записывает в cmp значение lhs.value.ui < rhs.value.ui
652         Выходит из ближайшего цикла или switch — break;
654     Выходит из ближайшего цикла или switch — break;
656   Ветка is_uint
656     Записывает в cmp значение lhs.value.ui < as_ulong(rhs)
656     Выходит из ближайшего цикла или switch — break;
657   Ветка is_bool
657     Записывает в cmp значение as_bool(lhs) < as_bool(rhs)
657     Выходит из ближайшего цикла или switch — break;
659 Возвращает closure_value(cmp, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768344"></a>

## boost::wave::grammars::closures::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 662 · function

```
closure_value boost::wave::grammars::closures::operator <=(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 662–665

```
664 Возвращает closure_value(!as_bool(lhs > rhs), (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768345"></a>

## boost::wave::grammars::closures::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 667 · function

```
closure_value boost::wave::grammars::closures::operator >=(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 667–670

```
669 Возвращает closure_value(!as_bool(lhs < rhs), (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768346"></a>

## boost::wave::grammars::closures::closure_value::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 673 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator <<=(closure_value const & rhs)
```

AST · строки 673–735

```
675 Выбор ветви — switch (type)
676   Ветка is_bool
677   Ветка is_int
678     Выбор ветви — switch (rhs.type)
679       Ветка is_bool
680       Ветка is_int
682         Объявляет — int_literal_type shift_by = as_long(rhs);
684         Если (shift_by > 64)
685           Записывает в shift_by значение 64
686         Иначе
686           Если (shift_by < -64)
687             Записывает в shift_by значение -64
688         Обновляет value.i операцией <<= с shift_by
690         Выходит из ближайшего цикла или switch — break;
692       Ветка is_uint
694         Объявляет — uint_literal_type shift_by = as_ulong(rhs);
696         Если (shift_by > 64)
697           Записывает в shift_by значение 64
698         Обновляет value.ui операцией <<= с shift_by
703         Выходит из ближайшего цикла или switch — break;
705     Выходит из ближайшего цикла или switch — break;
707   Ветка is_uint
708     Выбор ветви — switch (rhs.type)
709       Ветка is_bool
710       Ветка is_int
712         Объявляет — int_literal_type shift_by = as_long(rhs);
714         Если (shift_by > 64)
715           Записывает в shift_by значение 64
716         Иначе
716           Если (shift_by < -64)
717             Записывает в shift_by значение -64
718         Обновляет value.ui операцией <<= с shift_by
720         Выходит из ближайшего цикла или switch — break;
722       Ветка is_uint
724         Объявляет — uint_literal_type shift_by = as_ulong(rhs);
726         Если (shift_by > 64)
727           Записывает в shift_by значение 64
728         Обновляет value.ui операцией <<= с shift_by
730         Выходит из ближайшего цикла или switch — break;
733 Записывает в valid значение (value_error)(valid | rhs.valid)
734 Возвращает *this
```

<a id="sym-1768347"></a>

## boost::wave::grammars::closures::closure_value::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 738 · function

```
closure_value & boost::wave::grammars::closures::closure_value::operator >>=(closure_value const & rhs)
```

AST · строки 738–801

```
740 Выбор ветви — switch (type)
741   Ветка is_bool
742   Ветка is_int
743     Выбор ветви — switch (rhs.type)
744       Ветка is_bool
745       Ветка is_int
747         Объявляет — int_literal_type shift_by = as_long(rhs);
749         Если (shift_by > 64)
750           Записывает в shift_by значение 64
751         Иначе
751           Если (shift_by < -64)
752             Записывает в shift_by значение -64
753         Обновляет value.i операцией >>= с shift_by
755         Выходит из ближайшего цикла или switch — break;
757       Ветка is_uint
759         Объявляет — uint_literal_type shift_by = as_ulong(rhs);
761         Если (shift_by > 64)
762           Записывает в shift_by значение 64
763         Обновляет value.ui операцией >>= с shift_by
768         Выходит из ближайшего цикла или switch — break;
770     Выходит из ближайшего цикла или switch — break;
772   Ветка is_uint
773     Выбор ветви — switch (rhs.type)
774       Ветка is_bool
775       Ветка is_int
777         Объявляет — int_literal_type shift_by = as_long(rhs);
779         Если (shift_by > 64)
780           Записывает в shift_by значение 64
781         Иначе
781           Если (shift_by < -64)
782             Записывает в shift_by значение -64
783         Обновляет value.ui операцией >>= с shift_by
785         Выходит из ближайшего цикла или switch — break;
787       Ветка is_uint
789         Объявляет — uint_literal_type shift_by = as_ulong(rhs);
791         Если (shift_by > 64)
792           Записывает в shift_by значение 64
793         Обновляет value.ui операцией >>= с shift_by
795         Выходит из ближайшего цикла или switch — break;
797     Выходит из ближайшего цикла или switch — break;
799 Записывает в valid значение (value_error)(valid | rhs.valid)
800 Возвращает *this
```

<a id="sym-1768348"></a>

## boost::wave::grammars::closures::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 804 · function

```
closure_value boost::wave::grammars::closures::operator ||(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 804–808

```
806 Объявляет — bool result = as_bool(lhs) || as_bool(rhs);
807 Возвращает closure_value(result, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768349"></a>

## boost::wave::grammars::closures::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 811 · function

```
closure_value boost::wave::grammars::closures::operator &&(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 811–815

```
813 Объявляет — bool result = as_bool(lhs) && as_bool(rhs);
814 Возвращает closure_value(result, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768350"></a>

## boost::wave::grammars::closures::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 818 · function

```
closure_value boost::wave::grammars::closures::operator |(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 818–822

```
820 Объявляет — uint_literal_type result = as_ulong(lhs) | as_ulong(rhs);
821 Возвращает closure_value(result, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768351"></a>

## boost::wave::grammars::closures::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 825 · function

```
closure_value boost::wave::grammars::closures::operator &(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 825–829

```
827 Объявляет — uint_literal_type result = as_ulong(lhs) & as_ulong(rhs);
828 Возвращает closure_value(result, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768352"></a>

## boost::wave::grammars::closures::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 832 · function

```
closure_value boost::wave::grammars::closures::operator ^(closure_value const & lhs,closure_value const & rhs)
```

AST · строки 832–836

```
834 Объявляет — uint_literal_type result = as_ulong(lhs) ^ as_ulong(rhs);
835 Возвращает closure_value(result, (value_error)(lhs.valid | rhs.valid))
```

<a id="sym-1768353"></a>

## boost::wave::grammars::closures::closure_value::handle_questionmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 840 · function

```
closure_value & boost::wave::grammars::closures::closure_value::handle_questionmark(closure_value const & cond,closure_value const & val2)
```

AST · строки 840–859

```
842 Выбор ветви — switch (type)
843   Ветка is_int
844     Выбор ветви — switch (val2.type)
845       Ветка is_bool
845         Записывает в value.b значение as_bool(cond) ? value.b : as_bool(val2)
845         Выходит из ближайшего цикла или switch — break;
846       Ветка is_int
846         Записывает в value.i значение as_bool(cond) ? value.i : as_long(val2)
846         Выходит из ближайшего цикла или switch — break;
847       Ветка is_uint
848         Записывает в value.ui значение as_bool(cond) ? value.ui : as_ulong(val2)
849         Записывает в type значение is_uint
850         Выходит из ближайшего цикла или switch — break;
852     Выходит из ближайшего цикла или switch — break;
854   Ветка is_uint
854     Записывает в value.ui значение as_bool(cond) ? value.ui : as_ulong(val2)
854     Выходит из ближайшего цикла или switch — break;
855   Ветка is_bool
855     Записывает в value.b значение as_bool(cond) ? value.b : as_bool(val2)
855     Выходит из ближайшего цикла или switch — break;
857 Записывает в valid значение as_bool(cond) ? valid : val2.valid
858 Возвращает *this
```

<a id="sym-1768354"></a>

## boost::wave::grammars::closures::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_expression_value.hpp, строка 863 · function

```
std::ostream & boost::wave::grammars::closures::operator <<(std::ostream & o,closure_value const & val)
```

AST · строки 863–871

```
865 Выбор ветви — switch (val.type)
866   Ветка is_int
866     Операция — o << "int(" << as_long(val) << ")"
866     Выходит из ближайшего цикла или switch — break;
867   Ветка is_uint
867     Операция — o << "unsigned int(" << as_ulong(val) << ")"
867     Выходит из ближайшего цикла или switch — break;
868   Ветка is_bool
868     Операция — o << "bool(" << as_bool(val) << ")"
868     Выходит из ближайшего цикла или switch — break;
870 Возвращает o
```

<a id="sym-1768355"></a>

## boost::wave::grammars::impl::store_found_eof::store_found_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 57 · function

```
boost::wave::grammars::impl::store_found_eof::store_found_eof(bool & found_eof_)
```

AST · строки 57–57

```
57 Инициализирует — : found_eof(found_eof_)
57 Пустое тело функции.
```

<a id="sym-1768356"></a>

## boost::wave::grammars::impl::store_found_eof::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 60 · function

```
void boost::wave::grammars::impl::store_found_eof::operator ()(TokenT const &) const
```

Выполняет присваивание found_eof из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в found_eof значение true
```

<a id="sym-1768357"></a>

## boost::wave::grammars::impl::store_found_directive::store_found_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 80 · function

```
boost::wave::grammars::impl::store_found_directive::store_found_directive(TokenT & found_directive_)
```

AST · строки 80–81

```
81 Инициализирует — : found_directive(found_directive_)
81 Пустое тело функции.
```

<a id="sym-1768358"></a>

## boost::wave::grammars::impl::store_found_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 83 · function

```
void boost::wave::grammars::impl::store_found_directive::operator ()(TokenT const & token) const
```

Выполняет присваивание found_directive из token. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в found_directive значение token
```

<a id="sym-1768359"></a>

## boost::wave::grammars::impl::store_found_eoltokens::store_found_eoltokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 103 · function

```
boost::wave::grammars::impl::store_found_eoltokens::store_found_eoltokens(ContainerT & found_eoltokens_)
```

AST · строки 103–104

```
104 Инициализирует — : found_eoltokens(found_eoltokens_)
104 Пустое тело функции.
```

<a id="sym-1768360"></a>

## boost::wave::grammars::impl::store_found_eoltokens::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 107 · function

```
void boost::wave::grammars::impl::store_found_eoltokens::operator ()(IteratorT const & first,IteratorT const & last) const
```

AST · строки 107–111

```
109 Вызывает std::copy(first, last, std::inserter(found_eoltokens, found_eoltokens.end()))
```

<a id="sym-1768361"></a>

## boost::wave::grammars::impl::flush_underlying_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 134 · function

```
boost::spirit::classic::parser_result<this_t,ScannerT>::type boost::wave::grammars::impl::flush_underlying_parser::parse(ScannerT const & scan) const
```

AST · строки 134–138

```
136 Вызывает scan.first.clear_queue()
137 Возвращает scan.empty_match()
```

<a id="sym-1768362"></a>

## boost::wave::grammars::cpp_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 208 · function

```
boost::wave::grammars::cpp_grammar::definition::definition(cpp_grammar const & self)
```

AST с фрагментами · строки 208–608

```
211 Объявляет — using namespace boost::spirit::classic;
212 Объявляет — using namespace boost::wave;
213 Объявляет — using namespace boost::wave::util;
216 Вызывает pp_statement.set_id(BOOST_WAVE_PP_STATEMENT_ID)
219 Вызывает macro_include_file.set_id(BOOST_WAVE_MACROINCLUDE_FILE_ID)
220 Вызывает plain_define.set_id(BOOST_WAVE_PLAIN_DEFINE_ID)
221 Вызывает macro_parameters.set_id(BOOST_WAVE_MACRO_PARAMETERS_ID)
222 Вызывает macro_definition.set_id(BOOST_WAVE_MACRO_DEFINITION_ID)
223 Вызывает undefine.set_id(BOOST_WAVE_UNDEFINE_ID)
224 Вызывает ppifdef.set_id(BOOST_WAVE_IFDEF_ID)
225 Вызывает ppifndef.set_id(BOOST_WAVE_IFNDEF_ID)
226 Вызывает ppif.set_id(BOOST_WAVE_IF_ID)
227 Вызывает ppelif.set_id(BOOST_WAVE_ELIF_ID)
230 Вызывает ppline.set_id(BOOST_WAVE_LINE_ID)
231 Вызывает pperror.set_id(BOOST_WAVE_ERROR_ID)
232 Вызывает ppwarning.set_id(BOOST_WAVE_WARNING_ID)
233 Вызывает pppragma.set_id(BOOST_WAVE_PRAGMA_ID)
234 Вызывает illformed.set_id(BOOST_WAVE_ILLFORMED_ID)
235 Вызывает ppsp.set_id(BOOST_WAVE_PPSPACE_ID)
236 Вызывает ppqualifiedname.set_id(BOOST_WAVE_PPQUALIFIEDNAME_ID)
237 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
238   Вызывает ppregion.set_id(BOOST_WAVE_REGION_ID)
239   Вызывает ppendregion.set_id(BOOST_WAVE_ENDREGION_ID)
242 Ветка препроцессора — #if BOOST_WAVE_DUMP_PARSE_TREE != 0
243   Вызывает self.map_rule_id_to_name.init_rule_id_to_name_map(self)
256 Записывает в pp_statement значение ( plain_define // | include_file // | system_include_file | ppif | ppelif | ppifndef | ppifdef | undefine // | ppelse | macro_include_file | ppline | pppragma | pperror | ppwarning // | ppendif #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0 | ppregion | ppendregion #endif | illformed ) >> eol_tokens [ store_found_eoltokens_type(self.found_eoltokens) ]
284 Ветка препроцессора — #if !(defined(BOOST_SPIRIT_DEBUG) && \
287   Операция — >> impl::flush_underlying_parser_p
310   Обновляет macro_include_file операцией // include ...anything else... = с no_node_d [ ch_p(T_PP_INCLUDE) [ store_found_directive_type(self.found_directive) ] #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0 | ch_p(T_PP_INCLUDE_NEXT) [ store_found_directive_type(self.found_directive) ] #endif ] >> *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
326   Записывает в plain_define значение no_node_d [ ch_p(T_PP_DEFINE) [ store_found_directive_type(self.found_directive) ] >> +ppsp ] >> ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false ) >> ( ( no_node_d[eps_p(ch_p(T_LEFTPAREN))] >> macro_parameters >> !macro_definition ) | !( no_node_d[+ppsp] >> macro_definition ) )
353   Записывает в macro_parameters значение confix_p( no_node_d[ch_p(T_LEFTPAREN) >> *ppsp], !list_p( ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0 | ch_p(T_ELLIPSIS) #endif ), no_node_d[*ppsp >> ch_p(T_COMMA) >> *ppsp] ), no_node_d[*ppsp >> ch_p(T_RIGHTPAREN)] )
375   Записывает в macro_definition значение no_node_d[*ppsp] >> *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
383   Записывает в undefine значение no_node_d [ ch_p(T_PP_UNDEF) [ store_found_directive_type(self.found_directive) ] >> +ppsp ] >> ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false )
401   Записывает в ppifdef значение no_node_d [ ch_p(T_PP_IFDEF) [ store_found_directive_type(self.found_directive) ] >> +ppsp ] >> ppqualifiedname
411   Записывает в ppifndef значение no_node_d [ ch_p(T_PP_IFNDEF) [ store_found_directive_type(self.found_directive) ] >> +ppsp ] >> ppqualifiedname
421   Записывает в ppif значение no_node_d [ ch_p(T_PP_IF) [ store_found_directive_type(self.found_directive) ] // >> *ppsp ] >> +( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
441   Записывает в ppelif значение no_node_d [ ch_p(T_PP_ELIF) [ store_found_directive_type(self.found_directive) ] // >> *ppsp ] >> +( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
462   Записывает в ppline значение no_node_d [ ch_p(T_PP_LINE) [ store_found_directive_type(self.found_directive) ] >> *ppsp ] >> +( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
474   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
476     Записывает в ppregion значение no_node_d [ ch_p(T_MSEXT_PP_REGION) [ store_found_directive_type(self.found_directive) ] >> +ppsp ] >> ppqualifiedname
487     Записывает в ppendregion значение no_node_d [ ch_p(T_MSEXT_PP_ENDREGION) [ store_found_directive_type(self.found_directive) ] ]
497   Обновляет illformed операцией // for error reporting = с no_node_d [ pattern_p(T_POUND, MainTokenMask) >> *ppsp ] >> ( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) ) >> no_node_d [ *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) ) ]
515   Записывает в pperror значение no_node_d [ ch_p(T_PP_ERROR) [ store_found_directive_type(self.found_directive) ] >> *ppsp ] >> *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
528   Записывает в ppwarning значение no_node_d [ ch_p(T_PP_WARNING) [ store_found_directive_type(self.found_directive) ] >> *ppsp ] >> *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
541   Записывает в pppragma значение no_node_d [ ch_p(T_PP_PRAGMA) [ store_found_directive_type(self.found_directive) ] ] >> *( anychar_p - (ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF)) )
552   Записывает в ppqualifiedname значение no_node_d[*ppsp] >> ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false )
565   Обновляет ppsp операцией // valid space in a line with a preprocessor directive = с ch_p(T_SPACE) | ch_p(T_CCOMMENT)
570   Записывает в eol_tokens значение no_node_d [ *( ch_p(T_SPACE) | ch_p(T_CCOMMENT) ) >> ( ch_p(T_NEWLINE) | ch_p(T_CPPCOMMENT) | ch_p(T_EOF) [ store_found_eof_type(self.found_eof) ] ) ]
584   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(pp_statement, TRACE_CPP_GRAMMAR)
587   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(macro_include_file, TRACE_CPP_GRAMMAR)
588   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(plain_define, TRACE_CPP_GRAMMAR)
589   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(macro_definition, TRACE_CPP_GRAMMAR)
590   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(macro_parameters, TRACE_CPP_GRAMMAR)
591   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(undefine, TRACE_CPP_GRAMMAR)
592   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppifdef, TRACE_CPP_GRAMMAR)
593   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppifndef, TRACE_CPP_GRAMMAR)
594   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppif, TRACE_CPP_GRAMMAR)
596   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppelif, TRACE_CPP_GRAMMAR)
598   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppline, TRACE_CPP_GRAMMAR)
599   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(pperror, TRACE_CPP_GRAMMAR)
600   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppwarning, TRACE_CPP_GRAMMAR)
601   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(illformed, TRACE_CPP_GRAMMAR)
602   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppsp, TRACE_CPP_GRAMMAR)
603   Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppqualifiedname, TRACE_CPP_GRAMMAR)
604   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
605     Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppregion, TRACE_CPP_GRAMMAR)
606     Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(ppendregion, TRACE_CPP_GRAMMAR)
```

<a id="sym-1768363"></a>

## boost::wave::grammars::cpp_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 611 · function

```
rule_type const & boost::wave::grammars::cpp_grammar::definition::start() const
```

Границы Ctags · строки 611–612

```
612 Возвращает pp_statement
```

<a id="sym-1768364"></a>

## boost::wave::grammars::cpp_grammar::cpp_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 619 · function

```
boost::wave::grammars::cpp_grammar::cpp_grammar(bool & found_eof_,TokenT & found_directive_,ContainerT & found_eoltokens_)
```

AST · строки 619–627

```
621 Инициализирует — : found_eof(found_eof_), found_directive(found_directive_), found_eoltokens(found_eoltokens_)
625 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "cpp_grammar", TRACE_CPP_GRAMMAR)
```

<a id="sym-1768365"></a>

## boost::wave::grammars::cpp_grammar::map_ruleid_to_name::init_rule_id_to_name_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 636 · function

```
void boost::wave::grammars::cpp_grammar::map_ruleid_to_name::init_rule_id_to_name_map(cpp_grammar const & self)
```

AST с фрагментами · строки 636–677

```
638 Объявляет — struct { int parser_id; char const *rule_name; } init_ruleid_name_map[] = { { BOOST_WAVE_PP_STATEMENT_ID, "pp_statement" }, // { BOOST_WAVE_INCLUDE_FILE_ID, "include_file" }, // { BOOST_WAVE_SYSINCLUDE_FILE_ID, "system_include_file" }, { BOOST_WAVE_MACROINCLUDE_FILE_ID, "macro_include_file" }, { BOOST_WAVE_PLAIN_DEFINE_ID, "plain_define" }, { BOOST_WAVE_MACRO_PARAMETERS_ID, "macro_parameters" }, { BOOST_WAVE_MACRO_DEFINITION_ID, "macro_definition" }, { BOOST_WAVE_UNDEFINE_ID, "undefine" }, { BOOST_WAVE_IFDEF_ID, "ppifdef" }, { BOOST_WAVE_IFNDEF_ID, "ppifndef" }, { BOOST_WAVE_IF_ID, "ppif" }, { BOOST_WAVE_ELIF_ID, "ppelif" }, // { BOOST_WAVE_ELSE_ID, "ppelse" }, // { BOOST_WAVE_ENDIF_ID, "ppendif" }, { BOOST_WAVE_LINE_ID, "ppline" }, { BOOST_WAVE_ERROR_ID, "pperror" }, { BOOST_WAVE_WARNING_ID, "ppwarning" }, { BOOST_WAVE_PRAGMA_ID, "pppragma" }, { BOOST_WAVE_ILLFORMED_ID, "illformed" }, { BOOST_WAVE_PPSPACE_ID, "ppspace" }, { BOOST_WAVE_PPQUALIFIEDNAME_ID, "ppqualifiedname" }, #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0 { BOOST_WAVE_REGION_ID, "ppregion" }, { BOOST_WAVE_ENDREGION_ID, "ppendregion" }, #endif { 0 } };
672 Цикл — for (int i = 0; 0 != init_ruleid_name_map[i].parser_id; ++i)
673   Вызывает base_type::insert(base_type::value_type( boost::spirit::classic::parser_id(init_ruleid_name_map[i].parser_id), std::string(init_ruleid_name_map[i].rule_name)) )
```

<a id="sym-1768366"></a>

## boost::wave::grammars::parsetree_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 693 · function

```
boost::spirit::classic::tree_parse_info<IteratorT,NodeFactoryT> boost::wave::grammars::parsetree_parse(IteratorT const & first_,IteratorT const & last,boost::spirit::classic::parser<ParserT> const & p)
```

AST · строки 693–709

```
696 Объявляет — using namespace boost::spirit::classic;
698 Операция — typedef pt_match_policy<IteratorT, NodeFactoryT> pt_match_policy_type;
699 Операция — typedef scanner_policies<iteration_policy, pt_match_policy_type> scanner_policies_type;
701 Операция — typedef scanner<IteratorT, scanner_policies_type> scanner_type;
703 Объявляет — scanner_policies_type policies;
704 Объявляет — IteratorT first = first_;
705 Объявляет — scanner_type scan(first, last, policies);
706 Объявляет — tree_match<IteratorT, NodeFactoryT> hit = p.derived().parse(scan);
707 Возвращает tree_parse_info<IteratorT, NodeFactoryT>( first, hit, hit && (first == last), hit.length(), hit.trees)
```

<a id="sym-1768367"></a>

## boost::wave::grammars::cpp_grammar_gen::parse_cpp_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar.hpp, строка 730 · function

```
BOOST_WAVE_GRAMMAR_GEN_INLINE boost::spirit::classic::tree_parse_info<LexIteratorT,typename cpp_grammar_gen<LexIteratorT,TokenContainerT>::node_factory_type> boost::wave::grammars::cpp_grammar_gen::parse_cpp_grammar(LexIteratorT const & first,LexIteratorT const & last,position_type const & act_pos,bool & found_eof,token_type & found_directive,token_container_type & found_eoltokens)
```

AST · строки 730–751

```
735 Объявляет — using namespace boost::spirit::classic;
736 Объявляет — using namespace boost::wave;
738 Объявляет — cpp_grammar<token_type, TokenContainerT> g(found_eof, found_directive, found_eoltokens);
739 Объявляет — tree_parse_info<LexIteratorT, node_factory_type> hit = parsetree_parse<node_factory_type>(first, last, g);
742 Ветка препроцессора — #if BOOST_WAVE_DUMP_PARSE_TREE != 0
743   Если (hit.match)
744     Вызывает tree_to_xml (BOOST_WAVE_DUMP_PARSE_TREE_OUT, hit.trees, "", g.map_rule_id_to_name, &token_type::get_token_id, &token_type::get_token_value)
750 Возвращает hit
```

<a id="sym-1768368"></a>

## boost::wave::grammars::cpp_grammar_gen::parse_cpp_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_grammar_gen.hpp, строка 91 · prototype

```
boost::spirit::classic::tree_parse_info<iterator_type,node_factory_type> boost::wave::grammars::cpp_grammar_gen::parse_cpp_grammar(iterator_type const & first,iterator_type const & last,position_type const & act_pos,bool & found_eof,token_type & found_directive,token_container_type & found_eoltokens)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768369"></a>

## boost::wave::grammars::has_include_grammar::has_include_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 51 · function

```
boost::wave::grammars::has_include_grammar::has_include_grammar(ContainerT & tokens_seq_,bool & is_quoted_filename_,bool & is_system_)
```

AST · строки 51–61

```
54 Инициализирует — : tokens_seq(tokens_seq_), is_quoted_filename(is_quoted_filename_), is_system(is_system_), true_(true)
57 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "has_include_grammar", TRACE_CPP_HAS_INCLUDE_GRAMMAR)
59 Записывает в is_quoted_filename значение false
60 Записывает в is_system значение false
```

<a id="sym-1768370"></a>

## boost::wave::grammars::has_include_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 76 · function

```
boost::wave::grammars::has_include_grammar::definition::definition(has_include_grammar const & self)
```

AST · строки 76–145

```
78 Объявляет — using namespace boost::spirit::classic;
79 Объявляет — using namespace boost::wave;
80 Объявляет — using namespace boost::wave::util;
82 Записывает в has_include_op значение ch_p(T_IDENTIFIER) >> // token contains '__has_include' ch_p(T_LEFTPAREN) >> (system_include | nonsystem_include | computed_include) >> ch_p(T_RIGHTPAREN)
89 Записывает в system_include значение ch_p(T_LESS) [ spirit_append_actor(self.tokens_seq) ] >> * (~ch_p(T_GREATER)) [ spirit_append_actor(self.tokens_seq) ] >> ch_p(T_GREATER) [ spirit_append_actor(self.tokens_seq) ][ assign_a(self.is_quoted_filename, self.true_) ][ assign_a(self.is_system, self.true_) ]
108 Записывает в nonsystem_include значение ch_p(T_STRINGLIT) [ spirit_append_actor(self.tokens_seq) ][ assign_a(self.is_quoted_filename, self.true_) ]
117 Объявляет — auto append_seq = [&](typename ScannerT::iterator_t first, typename ScannerT::iterator_t last) { for (;first != last;++first) { self.tokens_seq.push_back(*first); }; };
130 Записывает в nonparen значение (anychar_p - ch_p(T_LEFTPAREN) - ch_p(T_RIGHTPAREN)) [ append_seq ]
132 Записывает в parenthesized_exp значение ch_p(T_LEFTPAREN)[ spirit_append_actor(self.tokens_seq) ] >> computed_include >> ch_p(T_RIGHTPAREN)[ spirit_append_actor(self.tokens_seq) ]
136 Записывает в computed_include значение * (nonparen | parenthesized_exp)
139 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(has_include_op, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
140 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(system_include, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
141 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(nonsystem_include, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
142 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(computed_include, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
143 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(parenthesized_exp, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
144 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(nonparen, TRACE_CPP_HAS_INCLUDE_GRAMMAR)
```

<a id="sym-1768371"></a>

## boost::wave::grammars::has_include_grammar::definition::definition::__anonfca22e120102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 118 · function

```
boost::wave::grammars::has_include_grammar::definition::definition::__anonfca22e120102(typename ScannerT::iterator_t first, typename ScannerT::iterator_t last)
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — [&]
119 Цикл — for (;first != last;++first)
120   Вызывает self.tokens_seq.push_back(*first)
121 Операция — ;
```

<a id="sym-1768372"></a>

## boost::wave::grammars::has_include_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 148 · function

```
rule_t const & boost::wave::grammars::has_include_grammar::definition::start() const
```

Границы Ctags · строки 148–149

```
149 Возвращает has_include_op
```

<a id="sym-1768373"></a>

## boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 187 · function

```
BOOST_WAVE_HAS_INCLUDE_GRAMMAR_GEN_INLINE boost::spirit::classic::parse_info<typename has_include_grammar_gen<LexIteratorT>::iterator1_type> boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include(iterator1_type const & first,iterator1_type const & last,token_sequence_type & tokens,bool & is_quoted_filename,bool & is_system)
```

AST · строки 187–199

```
192 Объявляет — using namespace boost::spirit::classic;
193 Объявляет — using namespace boost::wave;
195 Объявляет — has_include_grammar<token_sequence_type> g(tokens, is_quoted_filename, is_system);
197 Возвращает boost::spirit::classic::parse ( first, last, g, ch_p(T_SPACE) | ch_p(T_CCOMMENT))
```

<a id="sym-1768374"></a>

## boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar.hpp, строка 206 · function

```
BOOST_WAVE_HAS_INCLUDE_GRAMMAR_GEN_INLINE boost::spirit::classic::parse_info<typename has_include_grammar_gen<LexIteratorT>::iterator2_type> boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include(iterator2_type const & first,iterator2_type const & last,token_sequence_type & found_qualified_name,bool & is_quoted_filename,bool & is_system)
```

AST · строки 206–218

```
211 Объявляет — using namespace boost::spirit::classic;
212 Объявляет — using namespace boost::wave;
214 Объявляет — has_include_grammar<token_sequence_type> g(found_qualified_name, is_quoted_filename, is_system);
216 Возвращает boost::spirit::classic::parse ( first, last, g, ch_p(T_SPACE) | ch_p(T_CCOMMENT))
```

<a id="sym-1768375"></a>

## boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar_gen.hpp, строка 63 · prototype

```
boost::spirit::classic::parse_info<iterator1_type> boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include(iterator1_type const & first,iterator1_type const & last,token_sequence_type & found_qualified_name,bool & is_quoted_filename,bool & is_system)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768376"></a>

## boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_has_include_grammar_gen.hpp, строка 68 · prototype

```
boost::spirit::classic::parse_info<iterator2_type> boost::wave::grammars::has_include_grammar_gen::parse_operator_has_include(iterator2_type const & first,iterator2_type const & last,token_sequence_type & found_qualified_name,bool & is_quoted_filename,bool & is_system)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768377"></a>

## boost::wave::grammars::intlit_grammar::intlit_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_intlit_grammar.hpp, строка 66 · function

```
boost::wave::grammars::intlit_grammar::intlit_grammar(bool & is_unsigned_)
```

AST · строки 66–70

```
66 Инициализирует — : is_unsigned(is_unsigned_)
68 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "intlit_grammar", TRACE_INTLIT_GRAMMAR)
```

<a id="sym-1768378"></a>

## boost::wave::grammars::intlit_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_intlit_grammar.hpp, строка 83 · function

```
boost::wave::grammars::intlit_grammar::definition::definition(intlit_grammar const & self)
```

AST с фрагментами · строки 83–130

```
85 Объявляет — using namespace boost::spirit::classic;
86 Операция — namespace phx = phoenix;
89 Операция — int_lit = ( sub_int_lit = ( ch_p('0')[self.val = 0] >> (hex_lit | oct_lit) | dec_lit ) >> !as_lower_d[ (ch_p('u')[phx::var(self.is_unsigned) = true] || ch_p('l')) | (ch_p('l') || ch_p('u')[phx::var(self.is_unsigned) = true]) ] , hex_lit = (ch_p('X') | ch_p('x')) >> uint_parser<uint_literal_type, 16>() [ (self.val = phx::arg1, phx::var(self.is_unsigned) = true) ] , oct_lit = !uint_parser<uint_literal_type, 8>() [ (self.val = phx::arg1, phx::var(self.is_unsigned) = true) ] , dec_lit = uint_parser<uint_literal_type, 10>() [ self.val = phx::arg1 ]
125 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(int_lit, TRACE_INTLIT_GRAMMAR)
126 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(sub_int_lit, TRACE_INTLIT_GRAMMAR)
127 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(hex_lit, TRACE_INTLIT_GRAMMAR)
128 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(oct_lit, TRACE_INTLIT_GRAMMAR)
129 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(dec_lit, TRACE_INTLIT_GRAMMAR)
```

<a id="sym-1768379"></a>

## boost::wave::grammars::intlit_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_intlit_grammar.hpp, строка 133 · function

```
rule_t const & boost::wave::grammars::intlit_grammar::definition::start() const
```

Границы Ctags · строки 133–134

```
134 Возвращает int_lit
```

<a id="sym-1768380"></a>

## boost::wave::grammars::intlit_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_intlit_grammar.hpp, строка 158 · function

```
BOOST_WAVE_INTLITGRAMMAR_GEN_INLINE uint_literal_type boost::wave::grammars::intlit_grammar_gen::evaluate(TokenT const & token,bool & is_unsigned)
```

AST · строки 158–173

```
161 Объявляет — intlit_grammar g(is_unsigned);
162 Объявляет — uint_literal_type result = 0;
163 Объявляет — typename TokenT::string_type const &token_val = token.get_value();
164 Объявляет — using boost::spirit::classic::parse_info;
165 Объявляет — parse_info<typename TokenT::string_type::const_iterator> hit = parse(token_val.begin(), token_val.end(), g[spirit_assign_actor(result)]);
168 Если (!hit.hit)
169   Вызывает BOOST_WAVE_THROW(preprocess_exception, ill_formed_integer_literal, token_val.c_str(), token.get_position())
172 Возвращает result
```

<a id="sym-1768381"></a>

## boost::wave::grammars::intlit_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_literal_grammar_gen.hpp, строка 45 · prototype

```
uint_literal_type boost::wave::grammars::intlit_grammar_gen::evaluate(TokenT const & tok,bool & is_unsigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768382"></a>

## boost::wave::grammars::chlit_grammar_gen::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_literal_grammar_gen.hpp, строка 60 · prototype

```
IntegralResult boost::wave::grammars::chlit_grammar_gen::evaluate(TokenT const & tok,value_error & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768383"></a>

## boost::wave::grammars::predefined_macros_grammar_gen::parse_predefined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_predef_macros_gen.hpp, строка 63 · prototype

```
boost::spirit::classic::tree_parse_info<iterator_type> boost::wave::grammars::predefined_macros_grammar_gen::parse_predefined_macro(iterator_type const & first,iterator_type const & last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768384"></a>

## boost::wave::grammars::predefined_macros_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_predef_macros_grammar.hpp, строка 55 · function

```
boost::wave::grammars::predefined_macros_grammar::definition::definition(predefined_macros_grammar const &)
```

AST с фрагментами · строки 55–125

```
58 Объявляет — using namespace boost::spirit::classic;
59 Объявляет — using namespace boost::wave;
60 Объявляет — using namespace boost::wave::util;
63 Вызывает plain_define.set_id(BOOST_WAVE_PLAIN_DEFINE_ID)
64 Вызывает macro_parameters.set_id(BOOST_WAVE_MACRO_PARAMETERS_ID)
65 Вызывает macro_definition.set_id(BOOST_WAVE_MACRO_DEFINITION_ID)
77 Записывает в plain_define значение ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false ) >> !macro_parameters >> !macro_definition
91 Записывает в macro_parameters значение confix_p( no_node_d[ch_p(T_LEFTPAREN) >> *ch_p(T_SPACE)], !list_p( ( ch_p(T_IDENTIFIER) | pattern_p(KeywordTokenType, TokenTypeMask|PPTokenFlag) | pattern_p(OperatorTokenType|AltExtTokenType, ExtTokenTypeMask|PPTokenFlag) // and, bit_and etc. | pattern_p(BoolLiteralTokenType, TokenTypeMask|PPTokenFlag) // true/false #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0 | ch_p(T_ELLIPSIS) #endif ), no_node_d [ *ch_p(T_SPACE) >> ch_p(T_COMMA) >> *ch_p(T_SPACE) ] ), no_node_d[*ch_p(T_SPACE) >> ch_p(T_RIGHTPAREN)] )
117 Записывает в macro_definition значение no_node_d[ch_p(T_ASSIGN)] >> *anychar_p
122 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(plain_define, TRACE_PREDEF_MACROS_GRAMMAR)
123 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(macro_definition, TRACE_PREDEF_MACROS_GRAMMAR)
124 Вызывает BOOST_SPIRIT_DEBUG_TRACE_RULE(macro_parameters, TRACE_PREDEF_MACROS_GRAMMAR)
```

<a id="sym-1768385"></a>

## boost::wave::grammars::predefined_macros_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_predef_macros_grammar.hpp, строка 128 · function

```
rule_type const & boost::wave::grammars::predefined_macros_grammar::definition::start() const
```

Границы Ctags · строки 128–129

```
129 Возвращает plain_define
```

<a id="sym-1768386"></a>

## boost::wave::grammars::predefined_macros_grammar::predefined_macros_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_predef_macros_grammar.hpp, строка 132 · function

```
boost::wave::grammars::predefined_macros_grammar::predefined_macros_grammar()
```

Передаёт управление BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME с аргументами *this, "predefined_macros_grammar", TRACE_PREDEF_MACROS_GRAMMAR. Сам вызов записан как отдельная инструкция.

AST · строки 132–136

```
134 Вызывает BOOST_SPIRIT_DEBUG_TRACE_GRAMMAR_NAME(*this, "predefined_macros_grammar", TRACE_PREDEF_MACROS_GRAMMAR)
```

<a id="sym-1768387"></a>

## boost::wave::grammars::predefined_macros_grammar_gen::parse_predefined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/grammars/cpp_predef_macros_grammar.hpp, строка 160 · function

```
BOOST_WAVE_PREDEF_MACROS_GRAMMAR_GEN_INLINE boost::spirit::classic::tree_parse_info<LexIteratorT> boost::wave::grammars::predefined_macros_grammar_gen::parse_predefined_macro(LexIteratorT const & first,LexIteratorT const & last)
```

AST · строки 160–165

```
163 Объявляет — predefined_macros_grammar g;
164 Возвращает boost::spirit::classic::pt_parse (first, last, g)
```

<a id="sym-1768388"></a>

## boost::wave::need_cpp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 85 · function

```
bool boost::wave::need_cpp(language_support language)
```

AST · строки 85–88

```
87 Возвращает (language & ~support_option_mask) == support_cpp
```

<a id="sym-1768389"></a>

## boost::wave::need_cpp0x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 100 · function

```
bool boost::wave::need_cpp0x(language_support language)
```

AST · строки 100–103

```
102 Возвращает (language & ~support_option_mask) == support_cpp0x
```

<a id="sym-1768390"></a>

## boost::wave::need_cpp0x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 108 · function

```
bool boost::wave::need_cpp0x(language_support language)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-1768391"></a>

## boost::wave::need_cpp2a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 125 · function

```
bool boost::wave::need_cpp2a(language_support language)
```

AST · строки 125–128

```
127 Возвращает (language & ~support_option_mask) == support_cpp2a
```

<a id="sym-1768392"></a>

## boost::wave::need_cpp2a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 133 · function

```
bool boost::wave::need_cpp2a(language_support language)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–136

```
135 Возвращает false
```

<a id="sym-1768393"></a>

## boost::wave::need_c99

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 149 · function

```
bool boost::wave::need_c99(language_support language)
```

AST · строки 149–152

```
151 Возвращает (language & ~support_option_mask) == support_c99
```

<a id="sym-1768394"></a>

## boost::wave::need_variadics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 158 · function

```
bool boost::wave::need_variadics(language_support language)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–161

```
160 Возвращает false
```

<a id="sym-1768395"></a>

## boost::wave::enable_variadics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 165 · function

```
language_support boost::wave::enable_variadics(language_support language,bool enable=true)
```

AST · строки 165–168

```
167 Возвращает language
```

<a id="sym-1768396"></a>

## boost::wave::need_c99

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 172 · function

```
bool boost::wave::need_c99(language_support language)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-1768397"></a>

## boost::wave::get_support_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 187 · function

```
language_support boost::wave::get_support_options(language_support language)
```

AST · строки 187–190

```
189 Возвращает static_cast<language_support>(language & support_option_mask)
```

<a id="sym-1768398"></a>

## boost::wave::set_support_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/language_support.hpp, строка 200 · function

```
language_support boost::wave::set_support_options(language_support language,language_support option)
```

AST · строки 200–204

```
202 Возвращает static_cast<language_support>( (language & ~support_option_mask) | (option & support_option_mask))
```

<a id="sym-1768399"></a>

## boost::wave::context_policies::default_preprocessing_hooks::expanding_function_like_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 71 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::expanding_function_like_macro(ContextT const & ctx,TokenT const & macrodef,std::vector<TokenT> const & formal_args,ContainerT const & definition,TokenT const & macrocall,std::vector<ContainerT> const & arguments,IteratorT const & seqstart,IteratorT const & seqend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–76

```
76 Возвращает false
```

<a id="sym-1768400"></a>

## boost::wave::context_policies::default_preprocessing_hooks::expanding_object_like_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 100 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::expanding_object_like_macro(ContextT const & ctx,TokenT const & macro,ContainerT const & definition,TokenT const & macrocall)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–102

```
102 Возвращает false
```

<a id="sym-1768401"></a>

## boost::wave::context_policies::default_preprocessing_hooks::expanded_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 117 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::expanded_macro(ContextT const & ctx,ContainerT const & result)
```

AST · строки 117–118

```
118 Пустое тело функции.
```

<a id="sym-1768402"></a>

## boost::wave::context_policies::default_preprocessing_hooks::rescanned_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 133 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::rescanned_macro(ContextT const & ctx,ContainerT const & result)
```

AST · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-1768403"></a>

## boost::wave::context_policies::default_preprocessing_hooks::locate_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 171 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::locate_include_file(ContextT & ctx,std::string & file_path,bool is_system,char const * current_name,std::string & dir_path,std::string & native_name)
```

AST · строки 171–191

```
175 Если (!ctx.find_include_file (file_path, dir_path, is_system, current_name))
176   Возвращает false
178 Операция — namespace fs = boost::filesystem;
180 Объявляет — fs::path native_path(wave::util::create_path(file_path));
181 Если (!fs::exists(native_path))
182   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_include_file, file_path.c_str(), ctx.get_main_pos())
184   Возвращает false
188 Записывает в native_name значение wave::util::native_file_string(native_path)
190 Возвращает true
```

<a id="sym-1768404"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_include_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 218 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::found_include_directive(ContextT const & ctx,std::string const & filename,bool include_next)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 218–222

```
221 Возвращает false
```

<a id="sym-1768405"></a>

## boost::wave::context_policies::default_preprocessing_hooks::opened_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 245 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::opened_include_file(ContextT const & ctx,std::string const & relname,std::string const & absname,bool is_system_include)
```

AST · строки 245–247

```
247 Пустое тело функции.
```

<a id="sym-1768406"></a>

## boost::wave::context_policies::default_preprocessing_hooks::returning_from_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 260 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::returning_from_include_file(ContextT const & ctx)
```

AST · строки 260–261

```
261 Пустое тело функции.
```

<a id="sym-1768407"></a>

## boost::wave::context_policies::default_preprocessing_hooks::detected_include_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 305 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::detected_include_guard(ContextT const & ctx,std::string const & filename,std::string const & include_guard)
```

AST · строки 305–307

```
307 Пустое тело функции.
```

<a id="sym-1768408"></a>

## boost::wave::context_policies::default_preprocessing_hooks::detected_pragma_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 332 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::detected_pragma_once(ContextT const & ctx,TokenT const & pragma_token,std::string const & filename)
```

AST · строки 332–334

```
334 Пустое тело функции.
```

<a id="sym-1768409"></a>

## boost::wave::context_policies::default_preprocessing_hooks::interpret_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 367 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::interpret_pragma(ContextT const & ctx,ContainerT & pending,typename ContextT::token_type const & option,ContainerT const & values,typename ContextT::token_type const & act_token)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 367–372

```
371 Возвращает false
```

<a id="sym-1768410"></a>

## boost::wave::context_policies::default_preprocessing_hooks::emit_line_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 398 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::emit_line_directive(ContextT const & ctx,ContainerT & pending,typename ContextT::token_type const & act_token)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 398–402

```
401 Возвращает false
```

<a id="sym-1768411"></a>

## boost::wave::context_policies::default_preprocessing_hooks::defined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 433 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::defined_macro(ContextT const & ctx,TokenT const & macro_name,bool is_functionlike,ParametersT const & parameters,DefinitionT const & definition,bool is_predefined)
```

AST · строки 433–436

```
436 Пустое тело функции.
```

<a id="sym-1768412"></a>

## boost::wave::context_policies::default_preprocessing_hooks::undefined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 452 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::undefined_macro(ContextT const & ctx,TokenT const & macro_name)
```

AST · строки 452–453

```
453 Пустое тело функции.
```

<a id="sym-1768413"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 475 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::found_directive(ContextT const & ctx,TokenT const & directive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 475–476

```
476 Возвращает false
```

<a id="sym-1768414"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_unknown_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 502 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::found_unknown_directive(ContextT const & ctx,ContainerT const & line,ContainerT & pending)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 502–504

```
504 Возвращает false
```

<a id="sym-1768415"></a>

## boost::wave::context_policies::default_preprocessing_hooks::evaluated_conditional_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 532 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::evaluated_conditional_expression(ContextT const & ctx,TokenT const & directive,ContainerT const & expression,bool expression_value)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 532–535

```
535 Возвращает false
```

<a id="sym-1768416"></a>

## boost::wave::context_policies::default_preprocessing_hooks::skipped_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 551 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::skipped_token(ContextT const & ctx,TokenT const & token)
```

AST · строки 551–552

```
552 Пустое тело функции.
```

<a id="sym-1768417"></a>

## boost::wave::context_policies::default_preprocessing_hooks::generated_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 577 · function

```
TokenT const & boost::wave::context_policies::default_preprocessing_hooks::generated_token(ContextT const & ctx,TokenT const & t)
```

AST · строки 577–578

```
578 Возвращает t
```

<a id="sym-1768418"></a>

## boost::wave::context_policies::default_preprocessing_hooks::may_skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 607 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::may_skip_whitespace(ContextT const & ctx,TokenT & token,bool & skipped_newline)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 607–608

```
608 Возвращает false
```

<a id="sym-1768419"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_warning_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 629 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::found_warning_directive(ContextT const & ctx,ContainerT const & message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 629–630

```
630 Возвращает false
```

<a id="sym-1768420"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_error_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 651 · function

```
bool boost::wave::context_policies::default_preprocessing_hooks::found_error_directive(ContextT const & ctx,ContainerT const & message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 651–652

```
652 Возвращает false
```

<a id="sym-1768421"></a>

## boost::wave::context_policies::default_preprocessing_hooks::found_line_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 674 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::found_line_directive(ContextT const & ctx,ContainerT const & arguments,unsigned int line,std::string const & filename)
```

AST · строки 674–676

```
676 Пустое тело функции.
```

<a id="sym-1768422"></a>

## boost::wave::context_policies::default_preprocessing_hooks::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/preprocessing_hooks.hpp, строка 694 · function

```
void boost::wave::context_policies::default_preprocessing_hooks::throw_exception(ContextT const & ctx,ExceptionT const & e)
```

Передаёт управление boost::throw_exception с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает boost::throw_exception(e)
```

<a id="sym-1768423"></a>

## boost::wave::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 335 · function

```
token_id boost::wave::operator &(token_id a,token_category b)
```

AST · строки 335–339

```
337 Возвращает static_cast<token_id>( static_cast<std::uint32_t>(a) & static_cast<std::uint32_t>(b))
```

<a id="sym-1768424"></a>

## boost::wave::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 341 · function

```
token_id boost::wave::operator |(token_id a,token_category b)
```

AST · строки 341–345

```
343 Возвращает static_cast<token_id>( static_cast<std::uint32_t>(a) | static_cast<std::uint32_t>(b))
```

<a id="sym-1768425"></a>

## boost::wave::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 347 · function

```
bool boost::wave::operator ==(token_category a,token_id b)
```

AST · строки 347–350

```
349 Возвращает static_cast<std::uint32_t>(a) == static_cast<std::uint32_t>(b)
```

<a id="sym-1768426"></a>

## boost::wave::is_pp_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 383 · function

```
bool boost::wave::is_pp_token(boost::wave::token_id id)
```

AST · строки 383–386

```
385 Возвращает (id & boost::wave::PPTokenFlag) ? true : false
```

<a id="sym-1768427"></a>

## boost::wave::is_pp_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 389 · function

```
bool boost::wave::is_pp_token(TokenT const & tok)
```

AST · строки 389–392

```
391 Возвращает is_pp_token(boost::wave::token_id(tok))
```

<a id="sym-1768428"></a>

## boost::wave::get_token_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 397 · prototype

```
BOOST_WAVE_DECL BOOST_WAVE_STRINGTYPE boost::wave::get_token_name(token_id tokid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768429"></a>

## boost::wave::get_token_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/token_ids.hpp, строка 402 · prototype

```
BOOST_WAVE_DECL char const * boost::wave::get_token_value(token_id tokid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768430"></a>

## boost::wave::util::if_block::if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 32 · function

```
boost::wave::util::if_block::if_block()
```

AST · строки 32–36

```
32 Инициализирует — : status(true), some_part_status(true), enclosing_status(true), is_in_else(false)
35 Пустое тело функции.
```

<a id="sym-1768431"></a>

## boost::wave::util::if_block::if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 37 · function

```
boost::wave::util::if_block::if_block(bool status_,bool enclosing_status_)
```

AST · строки 37–43

```
37 Инициализирует — : status(status_), some_part_status(status_), enclosing_status(enclosing_status_), is_in_else(false)
42 Пустое тело функции.
```

<a id="sym-1768432"></a>

## boost::wave::util::if_block::set_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 45 · function

```
void boost::wave::util::if_block::set_status(bool status_)
```

AST · строки 45–50

```
47 Записывает в status значение status_
48 Если (status_)
49   Записывает в some_part_status значение true
```

<a id="sym-1768433"></a>

## boost::wave::util::if_block::get_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 51 · function

```
bool boost::wave::util::if_block::get_status() const
```

AST · строки 51–51

```
51 Возвращает status
```

<a id="sym-1768434"></a>

## boost::wave::util::if_block::get_some_part_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 52 · function

```
bool boost::wave::util::if_block::get_some_part_status() const
```

AST · строки 52–52

```
52 Возвращает some_part_status
```

<a id="sym-1768435"></a>

## boost::wave::util::if_block::get_enclosing_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 53 · function

```
bool boost::wave::util::if_block::get_enclosing_status() const
```

AST · строки 53–53

```
53 Возвращает enclosing_status
```

<a id="sym-1768436"></a>

## boost::wave::util::if_block::get_in_else

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 54 · function

```
bool boost::wave::util::if_block::get_in_else() const
```

AST · строки 54–54

```
54 Возвращает is_in_else
```

<a id="sym-1768437"></a>

## boost::wave::util::if_block::set_in_else

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 55 · function

```
void boost::wave::util::if_block::set_in_else()
```

Выполняет присваивание is_in_else из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в is_in_else значение true
```

<a id="sym-1768438"></a>

## boost::wave::util::if_block_stack::enter_if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 72 · function

```
void boost::wave::util::if_block_stack::enter_if_block(bool new_status)
```

AST · строки 72–77

```
75 Объявляет — bool enclosing_status = get_status();
76 Вызывает this->push (value_type (new_status && enclosing_status, enclosing_status))
```

<a id="sym-1768439"></a>

## boost::wave::util::if_block_stack::enter_elif_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 78 · function

```
bool boost::wave::util::if_block_stack::enter_elif_block(bool new_status)
```

AST · строки 78–94

```
80 Если (!is_inside_ifpart())
81   Возвращает false
83 Если (get_enclosing_status())
84   Если (get_status())
86     Вызывает this->top().set_status(false)
88   Иначе
88     Если (new_status && !this->top().get_some_part_status())
90       Вызывает this->top().set_status(new_status)
93 Возвращает true
```

<a id="sym-1768440"></a>

## boost::wave::util::if_block_stack::enter_else_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 95 · function

```
bool boost::wave::util::if_block_stack::enter_else_block()
```

AST · строки 95–114

```
97 Если (!is_inside_ifpart())
98   Возвращает false
100 Если (get_enclosing_status())
101   Если (!this->top().get_some_part_status())
103     Вызывает this->top().set_status(true)
105   Иначе
105     Если (get_status())
107       Вызывает this->top().set_status(false)
111   Вызывает this->top().set_in_else()
113 Возвращает true
```

<a id="sym-1768441"></a>

## boost::wave::util::if_block_stack::exit_if_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 115 · function

```
bool boost::wave::util::if_block_stack::exit_if_block()
```

AST · строки 115–122

```
117 Если (0 == this->size())
118   Возвращает false
120 Вызывает this->pop()
121 Возвращает true
```

<a id="sym-1768442"></a>

## boost::wave::util::if_block_stack::get_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 125 · function

```
bool boost::wave::util::if_block_stack::get_status() const
```

AST · строки 125–128

```
127 Возвращает 0 == this->size() || this->top().get_status()
```

<a id="sym-1768443"></a>

## boost::wave::util::if_block_stack::get_some_part_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 129 · function

```
bool boost::wave::util::if_block_stack::get_some_part_status() const
```

AST · строки 129–132

```
131 Возвращает 0 == this->size() || this->top().get_some_part_status()
```

<a id="sym-1768444"></a>

## boost::wave::util::if_block_stack::get_enclosing_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 133 · function

```
bool boost::wave::util::if_block_stack::get_enclosing_status() const
```

AST · строки 133–136

```
135 Возвращает 0 == this->size() || this->top().get_enclosing_status()
```

<a id="sym-1768445"></a>

## boost::wave::util::if_block_stack::get_if_block_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 138 · function

```
size_type boost::wave::util::if_block_stack::get_if_block_depth() const
```

Возвращает результат this->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает this->size()
```

<a id="sym-1768446"></a>

## boost::wave::util::if_block_stack::is_inside_ifpart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 141 · function

```
bool boost::wave::util::if_block_stack::is_inside_ifpart() const
```

AST · строки 141–144

```
143 Возвращает 0 != this->size() && !this->top().get_in_else()
```

<a id="sym-1768447"></a>

## boost::wave::util::if_block_stack::is_inside_elsepart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_ifblock.hpp, строка 145 · function

```
bool boost::wave::util::if_block_stack::is_inside_elsepart() const
```

AST · строки 145–148

```
147 Возвращает 0 != this->size() && this->top().get_in_else()
```

<a id="sym-1768448"></a>

## boost::wave::util::bidirectional_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 66 · prototype

```
boost::wave::util::bidirectional_map::BOOST_STATIC_CONSTANT(unsigned,from_offset=offsetof (value_type,first))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768449"></a>

## boost::wave::util::bidirectional_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 67 · prototype

```
boost::wave::util::bidirectional_map::BOOST_STATIC_CONSTANT(unsigned,to_offset=offsetof (value_type,second))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768450"></a>

## boost::wave::util::load_filepos::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 106 · function

```
unsigned int boost::wave::util::load_filepos::get_line()
```

AST · строки 106–106

```
106 Возвращает 0
```

<a id="sym-1768451"></a>

## boost::wave::util::load_filepos::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 107 · function

```
unsigned int boost::wave::util::load_filepos::get_column()
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-1768452"></a>

## boost::wave::util::load_filepos::get_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 108 · function

```
std::string boost::wave::util::load_filepos::get_file()
```

AST · строки 108–108

```
108 Возвращает "<loading-state>"
```

<a id="sym-1768453"></a>

## boost::wave::util::include_paths::include_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 151 · function

```
boost::wave::util::include_paths::include_paths()
```

AST · строки 151–155

```
152 Инициализирует — : was_sys_include_path(false), current_dir(initial_path()), current_rel_dir(initial_path())
155 Пустое тело функции.
```

<a id="sym-1768454"></a>

## boost::wave::util::include_paths::add_include_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 157 · function

```
bool boost::wave::util::include_paths::add_include_path(char const * path_,bool is_system=false)
```

AST · строки 157–161

```
159 Возвращает add_include_path(path_, (is_system || was_sys_include_path) ? system_include_paths : user_include_paths)
```

<a id="sym-1768455"></a>

## boost::wave::util::include_paths::set_sys_include_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 162 · function

```
void boost::wave::util::include_paths::set_sys_include_delimiter()
```

Выполняет присваивание was_sys_include_path из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в was_sys_include_path значение true
```

<a id="sym-1768456"></a>

## boost::wave::util::include_paths::find_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 163 · prototype

```
bool boost::wave::util::include_paths::find_include_file(std::string & s,std::string & dir,bool is_system,char const * current_file) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768470)

<a id="sym-1768457"></a>

## boost::wave::util::include_paths::set_current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 165 · prototype

```
void boost::wave::util::include_paths::set_current_directory(char const * path_)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768472)

<a id="sym-1768458"></a>

## boost::wave::util::include_paths::get_current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 166 · function

```
boost::filesystem::path boost::wave::util::include_paths::get_current_directory() const
```

AST · строки 166–167

```
167 Возвращает current_dir
```

<a id="sym-1768459"></a>

## boost::wave::util::include_paths::find_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 170 · prototype

```
bool boost::wave::util::include_paths::find_include_file(std::string & s,std::string & dir,include_list_type const & pathes,char const *) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768469)

<a id="sym-1768460"></a>

## boost::wave::util::include_paths::add_include_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 172 · prototype

```
bool boost::wave::util::include_paths::add_include_path(char const * path_,include_list_type & pathes_)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768468)

<a id="sym-1768461"></a>

## boost::wave::util::include_paths::has_pragma_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 183 · function

```
bool boost::wave::util::include_paths::has_pragma_once(std::string const & filename)
```

AST · строки 183–187

```
185 Объявляет — using boost::multi_index::get;
186 Возвращает get<from>(pragma_once_files).find(filename) != pragma_once_files.end()
```

<a id="sym-1768462"></a>

## boost::wave::util::include_paths::add_pragma_once_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 188 · function

```
bool boost::wave::util::include_paths::add_pragma_once_header(std::string const & filename,std::string const & guard_name)
```

AST · строки 188–193

```
191 Операция — typedef pragma_once_set_type::value_type value_type;
192 Возвращает pragma_once_files.insert(value_type(filename, guard_name)).second
```

<a id="sym-1768463"></a>

## boost::wave::util::include_paths::remove_pragma_once_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 194 · function

```
bool boost::wave::util::include_paths::remove_pragma_once_header(std::string const & guard_name)
```

AST · строки 194–206

```
196 Операция — typedef pragma_once_set_type::index_iterator<to>::type to_iterator;
197 Операция — typedef std::pair<to_iterator, to_iterator> range_type;
199 Объявляет — range_type r = pragma_once_files.get<to>().equal_range(guard_name);
200 Если (r.first != r.second)
201   Объявляет — using boost::multi_index::get;
202   Вызывает get<to>(pragma_once_files).erase(r.first, r.second)
203   Возвращает true
205 Возвращает false
```

<a id="sym-1768464"></a>

## boost::wave::util::include_paths::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 214 · prototype

```
boost::wave::util::include_paths::BOOST_STATIC_CONSTANT(unsigned int,version=0x10)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768465"></a>

## boost::wave::util::include_paths::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 215 · prototype

```
boost::wave::util::include_paths::BOOST_STATIC_CONSTANT(unsigned int,version_mask=0x0f)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768466"></a>

## boost::wave::util::include_paths::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 220 · function

```
void boost::wave::util::include_paths::save(Archive & ar,const unsigned int version) const
```

AST · строки 220–229

```
222 Объявляет — using namespace boost::serialization;
223 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
224   Операция — ar & make_nvp("pragma_once_files", pragma_once_files)
226 Операция — ar & make_nvp("user_include_paths", user_include_paths)
227 Операция — ar & make_nvp("system_include_paths", system_include_paths)
228 Операция — ar & make_nvp("was_sys_include_path", was_sys_include_path)
```

<a id="sym-1768467"></a>

## boost::wave::util::include_paths::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 231 · function

```
void boost::wave::util::include_paths::load(Archive & ar,const unsigned int loaded_version)
```

AST · строки 231–262

```
233 Объявляет — using namespace boost::serialization;
234 Если (version != (loaded_version & ~version_mask))
235   Вызывает BOOST_WAVE_THROW(preprocess_exception, incompatible_config, "cpp_include_path state version", load_filepos())
237   Завершает вызов без значения
240 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
241   Операция — ar & make_nvp("pragma_once_files", pragma_once_files)
244 Объявляет — include_list_type user_paths, system_paths;
245 Операция — ar & make_nvp("user_include_paths", user_paths)
246 Операция — ar & make_nvp("system_include_paths", system_paths)
248 Если (user_paths != user_include_paths)
250   Вызывает BOOST_WAVE_THROW(preprocess_exception, incompatible_config, "user include paths", load_filepos())
252   Завершает вызов без значения
254 Если (system_paths != system_include_paths)
256   Вызывает BOOST_WAVE_THROW(preprocess_exception, incompatible_config, "system include paths", load_filepos())
258   Завершает вызов без значения
261 Операция — ar & make_nvp("was_sys_include_path", was_sys_include_path)
```

<a id="sym-1768468"></a>

## boost::wave::util::include_paths::add_include_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 271 · function

```
bool boost::wave::util::include_paths::add_include_path(char const * path_,include_list_type & pathes_)
```

AST · строки 271–288

```
274 Операция — namespace fs = boost::filesystem;
275 Если (path_)
276   Объявляет — fs::path newpath = util::complete_path(create_path(path_), current_dir);
278   Если (!fs::exists(newpath) || !fs::is_directory(newpath))
281     Возвращает false
284   Вызывает pathes_.push_back (include_value_type(newpath, path_))
285   Возвращает true
287 Возвращает false
```

<a id="sym-1768469"></a>

## boost::wave::util::include_paths::find_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 293 · function

```
bool boost::wave::util::include_paths::find_include_file(std::string & s,std::string & dir,include_list_type const & pathes,char const * current_file) const
```

AST · строки 293–344

```
296 Операция — namespace fs = boost::filesystem;
297 Операция — typedef include_list_type::const_iterator const_include_list_iter_t;
299 Объявляет — const_include_list_iter_t it = pathes.begin();
300 Объявляет — const_include_list_iter_t include_paths_end = pathes.end();
302 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
303   Если (0 != current_file)
312     Объявляет — fs::path file_path (create_path(current_file));
313     Цикл — for (/**/; it != include_paths_end; ++it)
314       Объявляет — fs::path currpath (create_path((*it).first.string()));
315       Если (std::equal(currpath.begin(), currpath.end(), file_path.begin()))
317         Операция — ++it
318         Выходит из ближайшего цикла или switch — break;
324 Цикл — for (/**/; it != include_paths_end; ++it)
325   Объявляет — fs::path currpath (create_path(s));
326   Если (!currpath.has_root_directory())
327     Записывает в currpath значение create_path((*it).first.string())
328     Обновляет currpath операцией /= с create_path(s)
331   Если (fs::exists(currpath))
332     Объявляет — fs::path dirpath (create_path(s));
333     Если (!dirpath.has_root_directory())
334       Записывает в dirpath значение create_path((*it).second)
335       Обновляет dirpath операцией /= с create_path(s)
338     Записывает в dir значение dirpath.string()
339     Записывает в s значение normalize(currpath).string()
340     Возвращает true
343 Возвращает false
```

<a id="sym-1768470"></a>

## boost::wave::util::include_paths::find_include_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 350 · function

```
bool boost::wave::util::include_paths::find_include_file(std::string & s,std::string & dir,bool is_system,char const * current_file) const
```

AST · строки 350–397

```
353 Операция — namespace fs = boost::filesystem;
356 Если (!is_system)
357   Если (!was_sys_include_path)
359     Объявляет — fs::path currpath(create_path(s));
360     Если (!currpath.has_root_directory())
361       Записывает в currpath значение create_path(current_dir.string())
362       Обновляет currpath операцией /= с create_path(s)
365     Если (fs::exists(currpath) && 0 == current_file)
368       Объявляет — fs::path dirpath(create_path(s));
369       Если (!dirpath.has_root_directory())
370         Записывает в dirpath значение create_path(current_rel_dir.string())
371         Обновляет dirpath операцией /= с create_path(s)
374       Записывает в dir значение dirpath.string()
375       Записывает в s значение normalize(currpath).string()
376       Возвращает true
380     Если (find_include_file(s, dir, user_include_paths, current_file))
381       Возвращает true
385   Иначе
388     Возвращает find_include_file(s, dir, user_include_paths, current_file)
396 Возвращает find_include_file (s, dir, system_include_paths, current_file)
```

<a id="sym-1768471"></a>

## boost::wave::util::as_relative_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 403 · function

```
bool boost::wave::util::as_relative_to(boost::filesystem::path const & path,boost::filesystem::path const & base,boost::filesystem::path & result)
```

AST · строки 403–435

```
406 Если (path.has_root_path())
407   Если (path.root_path() == base.root_path())
408     Возвращает as_relative_to(path.relative_path(), base.relative_path(), result)
410   Записывает в result значение path
412 Иначе
413   Если (base.has_root_path())
415     Возвращает false
417   Иначе
418     Операция — typedef boost::filesystem::path::const_iterator path_iterator;
419     Объявляет — path_iterator path_it = path.begin();
420     Объявляет — path_iterator base_it = base.begin();
421     Цикл с условием — while (path_it != path.end() && base_it != base.end() )
422       Если (*path_it != *base_it)
423         Выходит из ближайшего цикла или switch — break;
424       Операция — ++path_it
424       Операция — ++base_it
427     Цикл — for (/**/; base_it != base.end(); ++base_it)
428       Обновляет result операцией /= с ".."
430     Цикл — for (/**/; path_it != path.end(); ++path_it)
431       Обновляет result операцией /= с *path_it
434 Возвращает true
```

<a id="sym-1768472"></a>

## boost::wave::util::include_paths::set_current_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 439 · function

```
void boost::wave::util::include_paths::set_current_directory(char const * path_)
```

AST · строки 439–452

```
441 Операция — namespace fs = boost::filesystem;
443 Объявляет — fs::path filepath (create_path(path_));
444 Объявляет — fs::path filename = util::complete_path(filepath, current_dir);
446 Вызывает BOOST_ASSERT(!(fs::exists(filename) && fs::is_directory(filename)))
448 Вызывает current_rel_dir.clear()
449 Если (!as_relative_to(branch_path(filepath), current_dir, current_rel_dir))
450   Записывает в current_rel_dir значение branch_path(filepath)
451 Записывает в current_dir значение branch_path(filename)
```

<a id="sym-1768473"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 464 · function

```
void boost::serialization::save(Archive & ar,boost::filesystem::path const & p,const unsigned int)
```

AST · строки 464–470

```
467 Объявляет — using namespace boost::serialization;
468 Объявляет — std::string path_str(p.native_file_string());
469 Операция — ar & make_nvp("filepath", path_str)
```

<a id="sym-1768474"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 473 · function

```
void boost::serialization::load(Archive & ar,boost::filesystem::path & p,const unsigned int)
```

AST · строки 473–480

```
476 Объявляет — using namespace boost::serialization;
477 Объявляет — std::string path_str;
478 Операция — ar & make_nvp("filepath", path_str)
479 Записывает в p значение wave::util::create_path(path_str)
```

<a id="sym-1768475"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 485 · function

```
void boost::serialization::serialize(Archive & ar,boost::filesystem::path & p,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, p, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 485–489

```
488 Вызывает boost::serialization::split_free(ar, p, file_version)
```

<a id="sym-1768476"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 494 · function

```
void boost::serialization::save(Archive & ar,const typename boost::wave::util::bidirectional_map<std::string,std::string>::type & t,const unsigned int)
```

AST · строки 494–506

```
500 Вызывает boost::serialization::stl::save_collection< Archive, typename boost::wave::util::bidirectional_map< std::string, std::string >::type >(ar, t)
```

<a id="sym-1768477"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 509 · function

```
void boost::serialization::load(Archive & ar,typename boost::wave::util::bidirectional_map<std::string,std::string>::type & t,const unsigned int)
```

AST · строки 509–521

```
513 Операция — typedef typename boost::wave::util::bidirectional_map< std::string, std::string >::type map_type;
516 Вызывает boost::serialization::stl::load_collection< Archive, map_type, boost::serialization::stl::archive_input_unique<Archive, map_type>, boost::serialization::stl::no_reserve_imp<map_type> >(ar, t)
```

<a id="sym-1768478"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 526 · function

```
void boost::serialization::serialize(Archive & ar,typename boost::wave::util::bidirectional_map<std::string,std::string>::type & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 526–533

```
532 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1768479"></a>

## BOOST_CLASS_VERSION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_include_paths.hpp, строка 538 · prototype

```
BOOST_CLASS_VERSION(boost::wave::util::include_paths,boost::wave::util::include_paths::version)
```

[Одноимённые определения макроса](macros.md#macro-60)

<a id="sym-1768480"></a>

## boost::wave::util::retrieve_macroname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 69 · function

```
bool boost::wave::util::retrieve_macroname(ContextT & ctx,ParseNodeT const & node,boost::spirit::classic::parser_id id,TokenT & macroname,PositionT & act_pos,bool update_position)
```

AST · строки 69–102

```
73 Объявляет — ParseNodeT const* name_node = 0;
75 Объявляет — using boost::spirit::classic::find_node;
76 Если (!find_node(node, id, &name_node))
79   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement, "bad parse tree (unexpected)", act_pos)
81   Возвращает false
84 Объявляет — typename ParseNodeT::children_t const& children = name_node->children;
86 Если (0 == children.size() || children.front().value.begin() == children.front().value.end())
90   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement, "bad parse tree (unexpected)", act_pos)
92   Возвращает false
96 Записывает в macroname значение *children.front().value.begin()
97 Если (update_position)
98   Вызывает macroname.set_position(act_pos)
99   Вызывает act_pos.set_column(act_pos.get_column() + macroname.get_value().size())
101 Возвращает true
```

<a id="sym-1768481"></a>

## boost::wave::util::retrieve_macrodefinition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 108 · function

```
bool boost::wave::util::retrieve_macrodefinition(ParseNodeT const & node,boost::spirit::classic::parser_id id,ContainerT & macrodefinition,PositionT & act_pos,bool update_position)
```

AST · строки 108–155

```
112 Объявляет — using namespace boost::wave;
113 Операция — typedef typename ParseNodeT::const_tree_iterator const_tree_iterator;
116 Объявляет — std::pair<const_tree_iterator, const_tree_iterator> nodes;
118 Объявляет — using boost::spirit::classic::get_node_range;
119 Если (get_node_range(node, id, nodes))
121   Объявляет — typename ContainerT::iterator last_nonwhite = macrodefinition.end();
122   Объявляет — const_tree_iterator end = nodes.second;
124   Цикл — for (const_tree_iterator cit = nodes.first; cit != end; ++cit)
125     Если ((*cit).value.begin() != (*cit).value.end())
126       Объявляет — typename ContainerT::iterator inserted = macrodefinition.insert( macrodefinition.end(), *(*cit).value.begin());
129       Если (!IS_CATEGORY(macrodefinition.back(), WhiteSpaceTokenType) && T_NEWLINE != token_id(macrodefinition.back()) && T_EOF != token_id(macrodefinition.back()))
133         Записывает в last_nonwhite значение inserted
136       Если (update_position)
137         Вызывает (*inserted).set_position(act_pos)
138         Вызывает act_pos.set_column( act_pos.get_column() + (*inserted).get_value().size())
145   Если (last_nonwhite != macrodefinition.end())
146     Если (update_position)
147       Вызывает act_pos.set_column((*last_nonwhite).get_position().get_column() + (*last_nonwhite).get_value().size())
150     Вызывает macrodefinition.erase(++last_nonwhite, macrodefinition.end())
152   Возвращает true
154 Возвращает false
```

<a id="sym-1768482"></a>

## boost::wave::util::add_macro_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 161 · function

```
bool boost::wave::util::add_macro_definition(ContextT & ctx,std::string macrostring,bool is_predefined,boost::wave::language_support language)
```

AST · строки 161–218

```
164 Операция — typedef typename ContextT::token_type token_type;
165 Операция — typedef typename ContextT::lexer_type lexer_type;
166 Операция — typedef typename token_type::position_type position_type;
167 Операция — typedef boost::wave::grammars::predefined_macros_grammar_gen<lexer_type> predef_macros_type;
170 Объявляет — using namespace boost::wave;
171 Объявляет — using namespace std;
174 Объявляет — std::string::iterator begin = macrostring.begin();
175 Объявляет — std::string::iterator end = macrostring.end();
177 Цикл с условием — while(begin != end && isspace(*begin))
178   Операция — ++begin
181 Объявляет — position_type act_pos("<command line>");
182 Объявляет — boost::spirit::classic::tree_parse_info<lexer_type> hit = predef_macros_type::parse_predefined_macro( lexer_type(begin, end, position_type(), language), lexer_type());
186 Если (!hit.match || (!hit.full && T_EOF != token_id(*hit.stop)))
187   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_macro_definition, macrostring.c_str(), act_pos)
189   Возвращает false
193 Объявляет — token_type macroname;
194 Объявляет — std::vector<token_type> macroparameters;
195 Объявляет — typename ContextT::token_sequence_type macrodefinition;
196 Объявляет — bool has_parameters = false;
198 Если (!boost::wave::util::retrieve_macroname(ctx, *hit.trees.begin(), BOOST_WAVE_PLAIN_DEFINE_ID, macroname, act_pos, true))
200   Возвращает false
201 Записывает в has_parameters значение boost::wave::util::retrieve_macrodefinition(*hit.trees.begin(), BOOST_WAVE_MACRO_PARAMETERS_ID, macroparameters, act_pos, true)
203 Вызывает boost::wave::util::retrieve_macrodefinition(*hit.trees.begin(), BOOST_WAVE_MACRO_DEFINITION_ID, macrodefinition, act_pos, true)
207 Если (!macrodefinition.empty() && token_id(macrodefinition.back()) == T_EOF)
208   Вызывает macrodefinition.pop_back()
212 Если (macrodefinition.empty() && '=' != macrostring[macrostring.size()-1])
213   Вызывает macrodefinition.push_back(token_type(T_INTLIT, "1", act_pos))
216 Возвращает ctx.add_macro_definition(macroname, has_parameters, macroparameters, macrodefinition, is_predefined)
```

<a id="sym-1768483"></a>

## boost::wave::impl::pp_iterator_functor::pp_iterator_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 273 · function

```
boost::wave::impl::pp_iterator_functor::pp_iterator_functor(ContextT & ctx_,IteratorT const & first_,IteratorT const & last_,typename ContextT::position_type const & pos_)
```

AST · строки 273–291

```
275 Инициализирует — : ctx(ctx_), iter_ctx(new base_iteration_context_type(ctx, lexer_type(first_, last_, pos_, boost::wave::enable_prefer_pp_numbers(ctx.get_language())), lexer_type(), pos_.get_file().c_str() )), seen_newline(true), skipped_newline(false), must_emit_line_directive(false), act_pos(ctx_.get_main_pos()), whitespace(boost::wave::need_insert_whitespace(ctx.get_language()))
286 Вызывает act_pos.set_file(pos_.get_file())
287 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
288   Вызывает ctx_.set_current_filename(pos_.get_file().c_str())
290 Записывает в iter_ctx->emitted_lines значение (unsigned int)(-1)
```

<a id="sym-1768484"></a>

## boost::wave::impl::pp_iterator_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 294 · prototype

```
result_type const & boost::wave::impl::pp_iterator_functor::operator ()()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768516)

Комментарий исходника

```
get the next preprocessed token
```

<a id="sym-1768485"></a>

## boost::wave::impl::pp_iterator_functor::current_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 297 · function

```
result_type const & boost::wave::impl::pp_iterator_functor::current_token() const
```

Границы Ctags · строки 297–297

```
297 Возвращает act_token
```

<a id="sym-1768486"></a>

## boost::wave::impl::pp_iterator_functor::on_include_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 301 · prototype

```
bool boost::wave::impl::pp_iterator_functor::on_include_helper(char const * t,char const * s,bool is_system,bool include_next)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768532)

<a id="sym-1768487"></a>

## boost::wave::impl::pp_iterator_functor::get_next_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 305 · prototype

```
result_type const & boost::wave::impl::pp_iterator_functor::get_next_token()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768517)

<a id="sym-1768488"></a>

## boost::wave::impl::pp_iterator_functor::pp_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 306 · prototype

```
result_type const & boost::wave::impl::pp_iterator_functor::pp_token()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768519)

<a id="sym-1768489"></a>

## boost::wave::impl::pp_iterator_functor::extract_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 309 · prototype

```
bool boost::wave::impl::pp_iterator_functor::extract_identifier(IteratorT & it)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768525)

<a id="sym-1768490"></a>

## boost::wave::impl::pp_iterator_functor::ensure_is_last_on_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 311 · prototype

```
bool boost::wave::impl::pp_iterator_functor::ensure_is_last_on_line(IteratorT & it,bool call_hook=true)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768526)

<a id="sym-1768491"></a>

## boost::wave::impl::pp_iterator_functor::skip_to_eol_with_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 313 · prototype

```
bool boost::wave::impl::pp_iterator_functor::skip_to_eol_with_check(IteratorT & it,bool call_hook=true)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768527)

<a id="sym-1768492"></a>

## boost::wave::impl::pp_iterator_functor::pp_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 315 · prototype

```
bool boost::wave::impl::pp_iterator_functor::pp_directive()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768529)

<a id="sym-1768493"></a>

## boost::wave::impl::pp_iterator_functor::handle_pp_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 317 · prototype

```
bool boost::wave::impl::pp_iterator_functor::handle_pp_directive(IteratorT & it)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768528)

<a id="sym-1768494"></a>

## boost::wave::impl::pp_iterator_functor::dispatch_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 318 · prototype

```
bool boost::wave::impl::pp_iterator_functor::dispatch_directive(tree_parse_info_type const & hit,result_type const & found_directive,token_sequence_type const & found_eoltokens)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768530)

<a id="sym-1768495"></a>

## boost::wave::impl::pp_iterator_functor::replace_undefined_identifiers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 321 · prototype

```
void boost::wave::impl::pp_iterator_functor::replace_undefined_identifiers(token_sequence_type & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768540)

<a id="sym-1768496"></a>

## boost::wave::impl::pp_iterator_functor::on_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 323 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_include(string_type const & s,bool is_system,bool include_next)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768531)

<a id="sym-1768497"></a>

## boost::wave::impl::pp_iterator_functor::on_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 324 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_include(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end,bool include_next)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768533)

<a id="sym-1768498"></a>

## boost::wave::impl::pp_iterator_functor::on_define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 327 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_define(parse_node_type const & node)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768534)

<a id="sym-1768499"></a>

## boost::wave::impl::pp_iterator_functor::on_undefine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 328 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_undefine(lexer_type const & it)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768535)

<a id="sym-1768500"></a>

## boost::wave::impl::pp_iterator_functor::on_ifdef

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 330 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_ifdef(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768536)

<a id="sym-1768501"></a>

## boost::wave::impl::pp_iterator_functor::on_ifndef

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 333 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_ifndef(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768537)

<a id="sym-1768502"></a>

## boost::wave::impl::pp_iterator_functor::on_else

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 336 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_else()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768538)

<a id="sym-1768503"></a>

## boost::wave::impl::pp_iterator_functor::on_endif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 337 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_endif()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768539)

<a id="sym-1768504"></a>

## boost::wave::impl::pp_iterator_functor::on_illformed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 338 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_illformed(typename result_type::string_type s)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768543)

<a id="sym-1768505"></a>

## boost::wave::impl::pp_iterator_functor::on_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 340 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_line(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768545)

<a id="sym-1768506"></a>

## boost::wave::impl::pp_iterator_functor::on_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 342 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_if(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768541)

<a id="sym-1768507"></a>

## boost::wave::impl::pp_iterator_functor::on_elif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 345 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_elif(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768542)

<a id="sym-1768508"></a>

## boost::wave::impl::pp_iterator_functor::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 348 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_error(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768546)

<a id="sym-1768509"></a>

## boost::wave::impl::pp_iterator_functor::on_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 351 · prototype

```
void boost::wave::impl::pp_iterator_functor::on_warning(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768547)

<a id="sym-1768510"></a>

## boost::wave::impl::pp_iterator_functor::on_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 354 · prototype

```
bool boost::wave::impl::pp_iterator_functor::on_pragma(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768548)

<a id="sym-1768511"></a>

## boost::wave::impl::pp_iterator_functor::emit_line_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 357 · prototype

```
bool boost::wave::impl::pp_iterator_functor::emit_line_directive()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768518)

<a id="sym-1768512"></a>

## boost::wave::impl::pp_iterator_functor::returned_from_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 358 · prototype

```
bool boost::wave::impl::pp_iterator_functor::returned_from_include()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768514)

<a id="sym-1768513"></a>

## boost::wave::impl::pp_iterator_functor::interpret_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 360 · prototype

```
bool boost::wave::impl::pp_iterator_functor::interpret_pragma(token_sequence_type const & pragma_body,token_sequence_type & result)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768549)

<a id="sym-1768514"></a>

## boost::wave::impl::pp_iterator_functor::returned_from_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 399 · function

```
bool boost::wave::impl::pp_iterator_functor::returned_from_include()
```

AST · строки 399–450

```
401 Если (iter_ctx->first == iter_ctx->last && ctx.get_iteration_depth() > 0)
403   Вызывает ctx.get_hooks().returning_from_include_file(ctx.derived())
407   Объявляет — BOOST_WAVE_STRINGTYPE oldfile = iter_ctx->real_filename;
408   Объявляет — position_type old_pos (act_pos);
411   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
412     Если (need_include_guard_detection(ctx.get_language()))
413       Объявляет — std::string guard_name;
414       Если (iter_ctx->first.has_include_guards(guard_name))
415         Вызывает ctx.add_pragma_once_header(ctx.get_current_filename(), guard_name)
418   Записывает в iter_ctx значение ctx.pop_iteration_context()
420   Записывает в must_emit_line_directive значение true
421   Записывает в iter_ctx->emitted_lines значение (unsigned int)(-1)
422   Записывает в seen_newline значение true
425   Вызывает act_pos.set_file(iter_ctx->filename)
426   Вызывает act_pos.set_line(iter_ctx->line)
427   Вызывает act_pos.set_column(0)
430   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
431     Операция — namespace fs = boost::filesystem;
432     Объявляет — fs::path rfp(wave::util::create_path(iter_ctx->real_filename.c_str()));
433     Объявляет — std::string real_filename(rfp.string());
434     Вызывает ctx.set_current_filename(real_filename.c_str())
436   Вызывает ctx.set_current_directory(iter_ctx->real_filename.c_str())
437   Вызывает ctx.set_current_relative_filename(iter_ctx->real_relative_filename.c_str())
441   Если (iter_ctx->if_block_depth != ctx.get_if_block_depth())
442     Объявляет — using boost::wave::util::impl::escape_lit;
443     Объявляет — BOOST_WAVE_STRINGTYPE msg(escape_lit(oldfile));
444     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, unbalanced_if_endif, msg.c_str(), old_pos)
447   Возвращает true
449 Возвращает false
```

<a id="sym-1768515"></a>

## boost::wave::impl::impl::consider_emitting_line_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 467 · function

```
bool boost::wave::impl::impl::consider_emitting_line_directive(ContextT const & ctx,token_id id)
```

AST · строки 467–482

```
469 Если (need_preserve_comments(ctx.get_language()))
471   Если (!IS_CATEGORY(id, EOLTokenType) && !IS_CATEGORY(id, EOFTokenType))
473     Возвращает true
476 Если (!IS_CATEGORY(id, WhiteSpaceTokenType) && !IS_CATEGORY(id, EOLTokenType) && !IS_CATEGORY(id, EOFTokenType))
479   Возвращает true
481 Возвращает false
```

<a id="sym-1768516"></a>

## boost::wave::impl::pp_iterator_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 487 · function

```
pp_iterator_functor<ContextT>::result_type const & boost::wave::impl::pp_iterator_functor::operator ()()
```

AST с фрагментами · строки 487–620

```
489 Объявляет — using namespace boost::wave;
492 Вызывает ctx.init_context()
495 Объявляет — bool was_seen_newline = seen_newline;
496 Объявляет — bool was_skipped_newline = skipped_newline;
497 Объявляет — token_id id = T_UNKNOWN;
499 Защищённый блок — try
500   Тело цикла — do
501     Если (skipped_newline)
502       Записывает в was_skipped_newline значение true
503       Записывает в skipped_newline значение false
507     Вызывает get_next_token()
510     Записывает в id значение token_id(act_token)
511     Если (!need_preserve_comments(ctx.get_language()) && (T_CPPCOMMENT == id || context_policies::util::ccomment_has_newline(act_token)))
514       Вызывает act_token.set_token_id(id = T_NEWLINE)
515       Вызывает act_token.set_value("\n")
518     Если (IS_CATEGORY(id, EOLTokenType))
519       Записывает в seen_newline значение true
500   Условие продолжения — (ctx.get_hooks().may_skip_whitespace(ctx.derived(), act_token, skipped_newline))
523   Обработчик исключения — catch (boost::wave::cpplexer::lexing_exception const& e)
525     Вызывает ctx.get_hooks().throw_exception(ctx.derived(), e)
526     Возвращает act_token
530 Если (was_skipped_newline)
531   Записывает в skipped_newline значение true
534 Если ((must_emit_line_directive || (was_seen_newline && skipped_newline)) && impl::consider_emitting_line_directive(ctx, id))
538   Если (need_emit_line_directives(ctx.get_language()) && emit_line_directive())
540     Записывает в skipped_newline значение false
541     Вызывает ctx.get_hooks().may_skip_whitespace(ctx.derived(), act_token, skipped_newline)
542     Записывает в id значение token_id(act_token)
547 Записывает в seen_newline значение false
548 Выбор ветви — switch (id)
549   Ветка T_NONREPLACABLE_IDENTIFIER
550     Вызывает act_token.set_token_id(id = T_IDENTIFIER)
551     Выходит из ближайшего цикла или switch — break;
553   Ветка T_GENERATEDNEWLINE
554     Вызывает act_token.set_token_id(id = T_NEWLINE)
555     Операция — ++iter_ctx->emitted_lines
556     Записывает в seen_newline значение true
557     Выходит из ближайшего цикла или switch — break;
559   Ветка T_NEWLINE
560   Ветка T_CPPCOMMENT
561     Записывает в seen_newline значение true
562     Операция — ++iter_ctx->emitted_lines
563     Выходит из ближайшего цикла или switch — break;
565   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP0X != 0
566     Ветка T_RAWSTRINGLIT
567       Обновляет iter_ctx->emitted_lines операцией += с context_policies::util::rawstring_count_newlines(act_token)
569       Выходит из ближайшего цикла или switch — break;
572   Ветка T_CCOMMENT
573     Обновляет iter_ctx->emitted_lines операцией += с context_policies::util::ccomment_count_newlines(act_token)
575     Выходит из ближайшего цикла или switch — break;
577   Ветка T_PP_NUMBER
579     Объявляет — token_sequence_type rescanned;
581     Объявляет — std::string pp_number( util::to_string<std::string>(act_token.get_value()));
584     Объявляет — lexer_type it = lexer_type(pp_number.begin(), pp_number.end(), act_token.get_position(), ctx.get_language());
587     Объявляет — lexer_type end = lexer_type();
589     Цикл — for (/**/; it != end && T_EOF != token_id(*it); ++it)
590       Вызывает rescanned.push_back(*it)
592     Вызывает pending_queue.splice(pending_queue.begin(), rescanned)
593     Записывает в act_token значение pending_queue.front()
594     Записывает в id значение token_id(act_token)
595     Вызывает pending_queue.pop_front()
597     Выходит из ближайшего цикла или switch — break;
599   Ветка T_EOF
600     Записывает в seen_newline значение true
601     Выходит из ближайшего цикла или switch — break;
603   Ветка default
604     Если (IS_CATEGORY(id, WhiteSpaceTokenType))
605       Записывает в seen_newline значение was_seen_newline
606     Выходит из ближайшего цикла или switch — break;
609 Если (token_is_valid(act_token) && whitespace.must_insert(id, act_token.get_value()))
612   Вызывает whitespace.shift_tokens(T_SPACE)
613   Вызывает pending_queue.push_front(act_token)
614   Возвращает act_token = result_type(T_SPACE, typename result_type::string_type(" "), act_token.get_position())
618 Вызывает whitespace.shift_tokens(id)
619 Возвращает ctx.get_hooks().generated_token(ctx.derived(), act_token)
```

<a id="sym-1768517"></a>

## boost::wave::impl::pp_iterator_functor::get_next_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 625 · function

```
pp_iterator_functor<ContextT>::result_type const & boost::wave::impl::pp_iterator_functor::get_next_token()
```

AST · строки 625–753

```
627 Объявляет — using namespace boost::wave;
631 Если (!pending_queue.empty() || !unput_queue.empty())
632   Возвращает pp_token()
636 Объявляет — bool returned_from_include_file = returned_from_include();
639 Если (iter_ctx->first != iter_ctx->last)
640   Тело цикла — do
644     Если (!pending_queue.empty())
645       Объявляет — util::on_exit::pop_front<token_sequence_type> pop_front_token(pending_queue);
648       Возвращает act_token = pending_queue.front()
652     Объявляет — bool was_seen_newline = seen_newline || returned_from_include_file;
655     Записывает в act_token значение *iter_ctx->first
656     Записывает в act_pos значение act_token.get_position()
659     Объявляет — token_id id = token_id(act_token);
661     Если (T_EOF == id)
663       Вызывает whitespace.shift_tokens(T_EOF)
664       Операция — ++iter_ctx->first
667       Если ((!seen_newline || act_pos.get_column() > 1) && !need_single_line(ctx.get_language()))
670         Если (need_no_newline_at_end_of_file(ctx.get_language()))
672           Записывает в seen_newline значение true
673           Вызывает pending_queue.push_back( result_type(T_NEWLINE, "\n", act_pos) )
677         Иначе
680           Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, last_line_not_terminated, "", act_pos)
684       Переходит к следующей итерации — continue;
686     Иначе
686       Если (T_NEWLINE == id || T_CPPCOMMENT == id)
689         Записывает в seen_newline значение true
690         Операция — ++iter_ctx->first
692         Если (!ctx.get_if_block_status())
694           Вызывает whitespace.shift_tokens(id)
695           Вызывает util::impl::call_skipped_token_hook(ctx, act_token)
696           Переходит к следующей итерации — continue;
698         Возвращает act_token
700     Записывает в seen_newline значение false
702     Если (was_seen_newline && pp_directive())
707       Если (iter_ctx->first == iter_ctx->last)
709         Записывает в seen_newline значение true
710         Записывает в act_token значение result_type(T_NEWLINE, "\n", act_pos)
717     Иначе
717       Если (ctx.get_if_block_status())
720         Возвращает pp_token()
722       Иначе
726         Если (T_NEWLINE == token_id(act_token))
727           Записывает в seen_newline значение true
728           Записывает в must_emit_line_directive значение true
732         Вызывает util::impl::call_skipped_token_hook(ctx, act_token)
733         Операция — ++iter_ctx->first
640   Условие продолжения — ((iter_ctx->first != iter_ctx->last) || (returned_from_include_file = returned_from_include()))
740   Если (ctx.get_if_block_depth() > 0 && !need_single_line(ctx.get_language()))
743     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_endif, "", act_pos)
747 Иначе
748   Записывает в act_token значение eof
752 Возвращает act_token
```

<a id="sym-1768518"></a>

## boost::wave::impl::pp_iterator_functor::emit_line_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 762 · function

```
bool boost::wave::impl::pp_iterator_functor::emit_line_directive()
```

AST · строки 762–843

```
764 Объявляет — using namespace boost::wave;
766 Объявляет — typename ContextT::position_type pos = act_token.get_position();
776 Если (must_emit_line_directive || iter_ctx->emitted_lines+1 != act_pos.get_line())
780   Вызывает pending_queue.push_front(act_token)
781   Вызывает pos.set_line(act_pos.get_line())
783   Если (iter_ctx->emitted_lines+2 == act_pos.get_line() && act_pos.get_line() != 1)
786     Записывает в act_token значение result_type(T_NEWLINE, "\n", pos)
788   Иначе
790     Вызывает act_pos.set_line(act_pos.get_line()-1)
791     Записывает в iter_ctx->emitted_lines значение act_pos.get_line()-1
793     Объявляет — token_sequence_type pending;
795     Если (!ctx.get_hooks().emit_line_directive(ctx, pending, act_token))
797       Объявляет — unsigned int column = 6;
800       Вызывает pos.set_column(1)
801       Вызывает pending.push_back(result_type(T_PP_LINE, "#line", pos))
803       Вызывает pos.set_column(column)
804       Вызывает pending.push_back(result_type(T_SPACE, " ", pos))
809       Объявляет — std::string buffer = lexical_cast<std::string>(pos.get_line());
811       Вызывает pos.set_column(++column)
812       Вызывает pending.push_back(result_type(T_INTLIT, buffer.c_str(), pos))
813       Вызывает pos.set_column(column += (unsigned int)buffer.size())
814       Вызывает pending.push_back(result_type(T_SPACE, " ", pos))
815       Вызывает pos.set_column(++column)
817       Объявляет — std::string file("\"");
818       Объявляет — boost::filesystem::path filename( wave::util::create_path(act_pos.get_file().c_str()));
821       Объявляет — using wave::util::impl::escape_lit;
822       Обновляет file операцией += с escape_lit(wave::util::native_file_string(filename)) + "\""
824       Вызывает pending.push_back(result_type(T_STRINGLIT, file.c_str(), pos))
825       Вызывает pos.set_column(column += (unsigned int)file.size())
826       Вызывает pending.push_back(result_type(T_GENERATEDNEWLINE, "\n", pos))
830     Если (!pending.empty())
831       Вызывает pending_queue.splice(pending_queue.begin(), pending)
832       Записывает в act_token значение pending_queue.front()
833       Вызывает pending_queue.pop_front()
837   Записывает в must_emit_line_directive значение false
838   Возвращает true
841 Записывает в must_emit_line_directive значение false
842 Возвращает false
```

<a id="sym-1768519"></a>

## boost::wave::impl::pp_iterator_functor::pp_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 852 · function

```
pp_iterator_functor<ContextT>::result_type const & boost::wave::impl::pp_iterator_functor::pp_token()
```

AST · строки 852–887

```
854 Объявляет — using namespace boost::wave;
856 Объявляет — token_id id = token_id(*iter_ctx->first);
860 Тело цикла — do
861   Если (!pending_queue.empty())
863     Записывает в act_token значение pending_queue.front()
864     Вызывает pending_queue.pop_front()
865     Записывает в act_pos значение act_token.get_position()
867   Иначе
867     Если (!unput_queue.empty() || T_IDENTIFIER == id || IS_CATEGORY(id, KeywordTokenType) || IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) || IS_CATEGORY(id, BoolLiteralTokenType))
875       Записывает в act_token значение ctx.expand_tokensequence(iter_ctx->first, iter_ctx->last, pending_queue, unput_queue, skipped_newline)
878     Иначе
880       Записывает в act_token значение *iter_ctx->first
881       Операция — ++iter_ctx->first
883   Записывает в id значение token_id(act_token)
860 Условие продолжения — (T_PLACEHOLDER == id)
886 Возвращает act_token
```

<a id="sym-1768520"></a>

## boost::wave::impl::impl::call_found_directive_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 898 · function

```
bool boost::wave::impl::impl::call_found_directive_hook(ContextT & ctx,typename ContextT::token_type const & found_directive)
```

AST · строки 898–904

```
901 Если (ctx.get_hooks().found_directive(ctx.derived(), found_directive))
902   Возвращает true
903 Возвращает false
```

<a id="sym-1768521"></a>

## boost::wave::impl::impl::next_token_is_pp_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 915 · function

```
bool boost::wave::impl::impl::next_token_is_pp_directive(ContextT & ctx,IteratorT & it,IteratorT const & end)
```

AST · строки 915–937

```
917 Объявляет — using namespace boost::wave;
919 Объявляет — token_id id = T_UNKNOWN;
920 Цикл — for (/**/; it != end; ++it)
921   Записывает в id значение token_id(*it)
922   Если (!IS_CATEGORY(id, WhiteSpaceTokenType))
923     Выходит из ближайшего цикла или switch — break;
924   Если (IS_CATEGORY(id, EOLTokenType) || IS_CATEGORY(id, EOFTokenType))
925     Выходит из ближайшего цикла или switch — break;
926   Если (T_CPPCOMMENT == id || context_policies::util::ccomment_has_newline(*it))
929     Выходит из ближайшего цикла или switch — break;
933   Вызывает util::impl::call_skipped_token_hook(ctx, *it)
935 Вызывает BOOST_ASSERT(it == end || id != T_UNKNOWN)
936 Возвращает it != end && IS_CATEGORY(id, PPTokenType)
```

<a id="sym-1768522"></a>

## boost::wave::impl::impl::pp_is_last_on_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 941 · function

```
bool boost::wave::impl::impl::pp_is_last_on_line(ContextT & ctx,IteratorT & it,IteratorT const & end,bool call_hook=true)
```

AST · строки 941–971

```
944 Объявляет — using namespace boost::wave;
947 Если (call_hook)
948   Вызывает util::impl::call_skipped_token_hook(ctx, *it)
950 Цикл — for (++it; it != end; ++it)
951   Объявляет — token_id id = token_id(*it);
953   Если (T_CPPCOMMENT == id || T_NEWLINE == id || context_policies::util::ccomment_has_newline(*it))
956     Если (call_hook)
957       Вызывает util::impl::call_skipped_token_hook(ctx, *it)
958     Операция — ++it
959     Возвращает true
962   Если (!IS_CATEGORY(id, WhiteSpaceTokenType))
963     Выходит из ближайшего цикла или switch — break;
966   Если (call_hook)
967     Вызывает util::impl::call_skipped_token_hook(ctx, *it)
969 Возвращает need_no_newline_at_end_of_file(ctx.get_language()) && ((it == end) || (T_EOF == token_id(*it)))
```

<a id="sym-1768523"></a>

## boost::wave::impl::impl::skip_to_eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 975 · function

```
bool boost::wave::impl::impl::skip_to_eol(ContextT & ctx,IteratorT & it,IteratorT const & end,bool call_hook=true)
```

AST · строки 975–996

```
978 Объявляет — using namespace boost::wave;
980 Цикл — for (/**/; it != end; ++it)
981   Объявляет — token_id id = token_id(*it);
983   Если (T_CPPCOMMENT == id || T_NEWLINE == id || context_policies::util::ccomment_has_newline(*it))
987     Вызывает util::impl::call_skipped_token_hook(ctx, *it)
988     Операция — ++it
989     Возвращает true
992   Если (call_hook)
993     Вызывает util::impl::call_skipped_token_hook(ctx, *it)
995 Возвращает false
```

<a id="sym-1768524"></a>

## boost::wave::impl::impl::remove_leading_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1001 · function

```
void boost::wave::impl::impl::remove_leading_whitespace(ContextT & ctx,ContainerT & c,bool call_hook=true)
```

AST · строки 1001–1010

```
1003 Объявляет — typename ContainerT::iterator it = c.begin();
1004 Цикл с условием — while (IS_CATEGORY(*it, WhiteSpaceTokenType))
1005   Объявляет — typename ContainerT::iterator save = it++;
1006   Если (call_hook)
1007     Вызывает util::impl::call_skipped_token_hook(ctx, *save)
1008   Вызывает c.erase(save)
```

<a id="sym-1768525"></a>

## boost::wave::impl::pp_iterator_functor::extract_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1017 · function

```
bool boost::wave::impl::pp_iterator_functor::extract_identifier(IteratorT & it)
```

AST · строки 1017–1038

```
1019 Объявляет — token_id id = util::impl::skip_whitespace(it, iter_ctx->last);
1020 Если (T_IDENTIFIER == id || IS_CATEGORY(id, KeywordTokenType) || IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) || IS_CATEGORY(id, BoolLiteralTokenType))
1024   Объявляет — IteratorT save = it;
1025   Если (impl::pp_is_last_on_line(ctx, save, iter_ctx->last, false))
1026     Возвращает true
1030 Вызывает impl::skip_to_eol(ctx, it, iter_ctx->last)
1032 Объявляет — string_type str(util::impl::as_string<string_type>(iter_ctx->first, it));
1034 Записывает в seen_newline значение true
1035 Записывает в iter_ctx->first значение it
1036 Вызывает on_illformed(str)
1037 Возвращает false
```

<a id="sym-1768526"></a>

## boost::wave::impl::pp_iterator_functor::ensure_is_last_on_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1044 · function

```
bool boost::wave::impl::pp_iterator_functor::ensure_is_last_on_line(IteratorT & it,bool call_hook)
```

AST · строки 1044–1078

```
1046 Если (!impl::pp_is_last_on_line(ctx, it, iter_ctx->last, call_hook))
1049   Вызывает impl::skip_to_eol(ctx, it, iter_ctx->last)
1051   Объявляет — string_type str(util::impl::as_string<string_type>(iter_ctx->first, it));
1053   Записывает в seen_newline значение true
1054   Записывает в iter_ctx->first значение it
1057   Вызывает on_illformed(str)
1058   Возвращает false
1061 Если (it == iter_ctx->last && !need_single_line(ctx.get_language()))
1064   Записывает в seen_newline значение true
1065   Записывает в iter_ctx->first значение it
1067   Если (!need_no_newline_at_end_of_file(ctx.get_language()))
1071     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, last_line_not_terminated, "", act_pos)
1075   Возвращает false
1077 Возвращает true
```

<a id="sym-1768527"></a>

## boost::wave::impl::pp_iterator_functor::skip_to_eol_with_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1083 · function

```
bool boost::wave::impl::pp_iterator_functor::skip_to_eol_with_check(IteratorT & it,bool call_hook)
```

AST · строки 1083–1107

```
1085 Объявляет — typename ContextT::string_type value ((*it).get_value());
1086 Если (!impl::skip_to_eol(ctx, it, iter_ctx->last, call_hook) && !need_single_line(ctx.get_language()))
1090   Записывает в seen_newline значение true
1091   Записывает в iter_ctx->first значение it
1093   Если (!need_no_newline_at_end_of_file(ctx.get_language()))
1097     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, last_line_not_terminated, "", act_pos)
1100   Возвращает false
1104 Записывает в seen_newline значение true
1105 Записывает в iter_ctx->first значение it
1106 Возвращает true
```

<a id="sym-1768528"></a>

## boost::wave::impl::pp_iterator_functor::handle_pp_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1114 · function

```
bool boost::wave::impl::pp_iterator_functor::handle_pp_directive(IteratorT & it)
```

AST · строки 1114–1283

```
1116 Объявляет — token_id id = token_id(*it);
1117 Объявляет — bool can_exit = true;
1118 Объявляет — bool call_hook_in_skip = true;
1119 Если (!ctx.get_if_block_status())
1120   Если (IS_EXTCATEGORY(*it, PPConditionalTokenType))
1122     Выбор ветви — switch (id)
1123       Ветка T_PP_IFDEF
1124       Ветка T_PP_IFNDEF
1125       Ветка T_PP_IF
1126         Вызывает ctx.enter_if_block(false)
1127         Выходит из ближайшего цикла или switch — break;
1129       Ветка T_PP_ELIF
1130         Если (!ctx.get_enclosing_if_block_status())
1131           Если (!ctx.enter_elif_block(false))
1133             Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_if, "#elif", act_pos)
1135             Возвращает true
1138         Иначе
1139           Записывает в can_exit значение false
1141         Выходит из ближайшего цикла или switch — break;
1143       Ветка T_PP_ELSE
1144       Ветка T_PP_ENDIF
1147         Если (T_PP_ELSE == token_id(*it))
1148           Вызывает on_else()
1149         Иначе
1150           Вызывает on_endif()
1154         Вызывает ensure_is_last_on_line(it)
1157         Записывает в seen_newline значение true
1158         Записывает в iter_ctx->first значение it
1160         Если (T_PP_ENDIF == id)
1161           Записывает в must_emit_line_directive значение true
1162         Возвращает true
1164       Ветка default
1165         Вызывает on_illformed((*it).get_value())
1166         Выходит из ближайшего цикла или switch — break;
1169   Иначе
1170     Вызывает util::impl::call_skipped_token_hook(ctx, *it)
1171     Операция — ++it
1174 Иначе
1176   Объявляет — result_type directive = *it;
1177   Объявляет — bool include_next = false;
1178   Выбор ветви — switch (id)
1179     Ветка T_PP_QHEADER
1180     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
1181       Ветка T_PP_QHEADER_NEXT
1183     Записывает в include_next значение (T_PP_QHEADER_NEXT == id) ? true : false
1184     Если (!impl::call_found_directive_hook(ctx, *it))
1186       Объявляет — string_type dir((*it).get_value());
1190       Если (ensure_is_last_on_line(it))
1192         Записывает в seen_newline значение true
1193         Записывает в iter_ctx->first значение it
1194         Вызывает on_include (dir, false, include_next)
1196       Возвращает true
1198     Выходит из ближайшего цикла или switch — break;
1200     Ветка T_PP_HHEADER
1201     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
1202       Ветка T_PP_HHEADER_NEXT
1204     Записывает в include_next значение (T_PP_HHEADER_NEXT == id) ? true : false
1205     Если (!impl::call_found_directive_hook(ctx, *it))
1207       Объявляет — string_type dir((*it).get_value());
1211       Если (ensure_is_last_on_line(it))
1213         Записывает в seen_newline значение true
1214         Записывает в iter_ctx->first значение it
1215         Вызывает on_include (dir, true, include_next)
1217       Возвращает true
1219     Выходит из ближайшего цикла или switch — break;
1221     Ветка T_PP_ELSE
1222     Ветка T_PP_ENDIF
1223       Если (!impl::call_found_directive_hook(ctx, *it))
1226         Если (T_PP_ELSE == token_id(*it))
1227           Вызывает on_else()
1228         Иначе
1229           Вызывает on_endif()
1233         Вызывает ensure_is_last_on_line(it)
1236         Записывает в seen_newline значение true
1237         Записывает в iter_ctx->first значение it
1238         Если (T_PP_ENDIF == id)
1239           Записывает в must_emit_line_directive значение true
1240         Возвращает true
1242       Выходит из ближайшего цикла или switch — break;
1254     Ветка T_PP_UNDEF
1255       Если (!impl::call_found_directive_hook(ctx, *it) && extract_identifier(it))
1258         Вызывает on_undefine(it)
1260       Записывает в call_hook_in_skip значение false
1261       Выходит из ближайшего цикла или switch — break;
1263     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
1271     Ветка default
1272       Записывает в can_exit значение false
1273       Выходит из ближайшего цикла или switch — break;
1278 Если (can_exit)
1279   Вызывает skip_to_eol_with_check(it, call_hook_in_skip)
1280   Возвращает true
1282 Возвращает false
```

<a id="sym-1768529"></a>

## boost::wave::impl::pp_iterator_functor::pp_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1289 · function

```
bool boost::wave::impl::pp_iterator_functor::pp_directive()
```

AST · строки 1289–1391

```
1291 Объявляет — using namespace cpplexer;
1294 Объявляет — lexer_type it = iter_ctx->first;
1296 Если (!impl::next_token_is_pp_directive(ctx, it, iter_ctx->last))
1298   Если (it != iter_ctx->last && T_POUND == BASE_TOKEN(token_id(*it)))
1299     Если (impl::pp_is_last_on_line(ctx, it, iter_ctx->last))
1301       Записывает в seen_newline значение true
1302       Записывает в iter_ctx->first значение it
1303       Возвращает true
1305     Иначе
1305       Если (ctx.get_if_block_status())
1307         Вызывает impl::skip_to_eol(ctx, it, iter_ctx->last)
1308         Записывает в seen_newline значение true
1310         Объявляет — string_type str(boost::wave::util::impl::as_string<string_type>( iter_ctx->first, it));
1313         Объявляет — token_sequence_type faulty_line;
1315         Цикл — for (/**/; iter_ctx->first != it; ++iter_ctx->first)
1316           Вызывает faulty_line.push_back(*iter_ctx->first)
1318         Объявляет — token_sequence_type pending;
1319         Если (ctx.get_hooks().found_unknown_directive(ctx, faulty_line, pending))
1322           Если (!pending.empty())
1323             Вызывает pending_queue.splice(pending_queue.begin(), pending)
1324           Возвращает true
1328         Вызывает on_illformed(str)
1333   Возвращает false
1337 Если (it == iter_ctx->last)
1338   Возвращает false
1342 Если (handle_pp_directive(it))
1345   Возвращает true
1349 Объявляет — bool found_eof = false;
1350 Объявляет — result_type found_directive;
1351 Объявляет — token_sequence_type found_eoltokens;
1353 Объявляет — tree_parse_info_type hit = cpp_grammar_type::parse_cpp_grammar( it, iter_ctx->last, act_pos, found_eof, found_directive, found_eoltokens);
1356 Если (hit.match)
1359   Записывает в iter_ctx->first значение hit.stop
1360   Записывает в seen_newline значение true
1361   Записывает в must_emit_line_directive значение true
1365   Объявляет — bool result = dispatch_directive(hit, found_directive, found_eoltokens);
1367   Если (found_eof && !need_single_line(ctx.get_language()) && !need_no_newline_at_end_of_file(ctx.get_language()))
1373     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, last_line_not_terminated, "", act_pos)
1376   Возвращает result
1378 Иначе
1378   Если (token_id(found_directive) != T_EOF)
1380     Вызывает impl::skip_to_eol(ctx, it, iter_ctx->last)
1381     Записывает в seen_newline значение true
1383     Объявляет — string_type str(boost::wave::util::impl::as_string<string_type>( iter_ctx->first, it));
1385     Записывает в iter_ctx->first значение it
1388     Вызывает on_illformed(str)
1390 Возвращает false
```

<a id="sym-1768530"></a>

## boost::wave::impl::pp_iterator_functor::dispatch_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1400 · function

```
bool boost::wave::impl::pp_iterator_functor::dispatch_directive(tree_parse_info_type const & hit,result_type const & found_directive,token_sequence_type const & found_eoltokens)
```

AST · строки 1400–1525

```
1404 Объявляет — using namespace cpplexer;
1406 Операция — typedef typename parse_tree_type::const_iterator const_child_iterator_t;
1409 Объявляет — const_child_iterator_t begin = hit.trees.begin();
1412 Объявляет — parse_tree_type const& root = (*begin).children;
1413 Объявляет — parse_node_value_type const& nodeval = get_first_leaf(*root.begin()).value;
1416 Объявляет — const_child_iterator_t begin_child_it = (*root.begin()).children.begin();
1417 Объявляет — const_child_iterator_t end_child_it = (*root.begin()).children.end();
1419 Объявляет — token_id id = token_id(found_directive);
1422 Если (impl::call_found_directive_hook(ctx, found_directive))
1423   Возвращает true
1425 Выбор ветви — switch (id)
1442   Ветка T_PP_INCLUDE
1443   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
1444     Ветка T_PP_INCLUDE_NEXT
1446   Вызывает on_include (begin_child_it, end_child_it, T_PP_INCLUDE_NEXT == id)
1447   Выходит из ближайшего цикла или switch — break;
1449   Ветка T_PP_DEFINE
1450     Вызывает on_define (*begin)
1451     Выходит из ближайшего цикла или switch — break;
1457   Ветка T_PP_IFDEF
1458     Вызывает on_ifdef(found_directive, begin_child_it, end_child_it)
1459     Выходит из ближайшего цикла или switch — break;
1461   Ветка T_PP_IFNDEF
1462     Вызывает on_ifndef(found_directive, begin_child_it, end_child_it)
1463     Выходит из ближайшего цикла или switch — break;
1465   Ветка T_PP_IF
1466     Вызывает on_if(found_directive, begin_child_it, end_child_it)
1467     Выходит из ближайшего цикла или switch — break;
1469   Ветка T_PP_ELIF
1470     Вызывает on_elif(found_directive, begin_child_it, end_child_it)
1471     Выходит из ближайшего цикла или switch — break;
1481   Ветка T_PP_LINE
1482     Вызывает on_line(begin_child_it, end_child_it)
1483     Выходит из ближайшего цикла или switch — break;
1485   Ветка T_PP_ERROR
1486     Вызывает on_error(begin_child_it, end_child_it)
1487     Выходит из ближайшего цикла или switch — break;
1489   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_WARNING_DIRECTIVE != 0
1490     Ветка T_PP_WARNING
1491       Вызывает on_warning(begin_child_it, end_child_it)
1492       Выходит из ближайшего цикла или switch — break;
1495   Ветка T_PP_PRAGMA
1496     Возвращает on_pragma(begin_child_it, end_child_it)
1498   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_MS_EXTENSIONS != 0
1499     Ветка T_MSEXT_PP_REGION
1500     Ветка T_MSEXT_PP_ENDREGION
1501       Выходит из ближайшего цикла или switch — break;
1504   Ветка default
1505     Вызывает on_illformed((*nodeval.begin()).get_value())
1510     Объявляет — token_sequence_type expanded;
1511     Объявляет — get_token_value<result_type, parse_node_type> get_value;
1513     Вызывает std::copy(make_ref_transform_iterator(begin_child_it, get_value), make_ref_transform_iterator(end_child_it, get_value), std::inserter(expanded, expanded.end()))
1516     Вызывает pending_queue.splice(pending_queue.begin(), expanded)
1518     Выходит из ближайшего цикла или switch — break;
1522 Объявляет — typename token_sequence_type::const_iterator eol = found_eoltokens.begin();
1523 Вызывает impl::skip_to_eol(ctx, eol, found_eoltokens.end())
1524 Возвращает true
```

<a id="sym-1768531"></a>

## boost::wave::impl::pp_iterator_functor::on_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1534 · function

```
void boost::wave::impl::pp_iterator_functor::on_include(string_type const & s,bool is_system,bool include_next)
```

AST · строки 1534–1563

```
1537 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
1540 Объявляет — typename string_type::size_type pos_end = s.find_last_of(is_system ? '>' : '\"');
1542 Если (string_type::npos == pos_end)
1543   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_include_statement, s.c_str(), act_pos)
1545   Завершает вызов без значения
1548 Объявляет — typename string_type::size_type pos_begin = s.find_last_of(is_system ? '<' : '\"', pos_end-1);
1551 Если (string_type::npos == pos_begin)
1552   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_include_statement, s.c_str(), act_pos)
1554   Завершает вызов без значения
1557 Объявляет — std::string file_token(s.substr(pos_begin, pos_end - pos_begin + 1).c_str());
1558 Объявляет — std::string file_path(s.substr(pos_begin + 1, pos_end - pos_begin - 1).c_str());
1561 Вызывает on_include_helper(file_token.c_str(), file_path.c_str(), is_system, include_next)
```

<a id="sym-1768532"></a>

## boost::wave::impl::pp_iterator_functor::on_include_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1567 · function

```
bool boost::wave::impl::pp_iterator_functor::on_include_helper(char const * f,char const * s,bool is_system,bool include_next)
```

AST с фрагментами · строки 1567–1643

```
1570 Операция — namespace fs = boost::filesystem;
1573 Объявляет — std::string file_path(s);
1574 Объявляет — std::string dir_path;
1575 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_INCLUDE_NEXT != 0
1576   Объявляет — char const* current_name = include_next ? iter_ctx->real_filename.c_str() : 0;
1577   Ветка препроцессора — #else
1578     Объявляет — char const* current_name = 0;
1582 Если (ctx.get_hooks().found_include_directive(ctx.derived(), f, include_next))
1583   Возвращает true
1585 Записывает в file_path значение util::impl::unescape_lit(file_path)
1586 Объявляет — std::string native_path_str;
1588 Если (!ctx.get_hooks().locate_include_file(ctx, file_path, is_system, current_name, dir_path, native_path_str))
1591   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_include_file, file_path.c_str(), act_pos)
1593   Возвращает false
1597 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
1598   Если (!ctx.has_pragma_once(native_path_str))
1598     Операция — 
1602 Вызывает ctx.set_current_directory(native_path_str.c_str())
1605 Объявляет — boost::shared_ptr<base_iteration_context_type> new_iter_ctx( new iteration_context_type(ctx, native_path_str.c_str(), act_pos, boost::wave::enable_prefer_pp_numbers(ctx.get_language()), is_system ? base_iteration_context_type::system_header : base_iteration_context_type::user_header));
1610 Записывает в new_iter_ctx->emitted_lines значение (unsigned int)(-1)
1613 Вызывает ctx.get_hooks().opened_include_file(ctx.derived(), dir_path, file_path, is_system)
1617 Записывает в iter_ctx->real_relative_filename значение ctx.get_current_relative_filename().c_str()
1618 Записывает в iter_ctx->filename значение act_pos.get_file()
1619 Записывает в iter_ctx->line значение act_pos.get_line()
1620 Записывает в iter_ctx->if_block_depth значение ctx.get_if_block_depth()
1621 Записывает в iter_ctx->emitted_lines значение (unsigned int)(-1)
1624 Вызывает ctx.push_iteration_context(act_pos, iter_ctx)
1625 Записывает в iter_ctx значение new_iter_ctx
1626 Записывает в seen_newline значение true
1627 Записывает в must_emit_line_directive значение true
1629 Вызывает act_pos.set_file(iter_ctx->filename)
1630 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_PRAGMA_ONCE != 0
1631   Объявляет — fs::path rfp(wave::util::create_path(iter_ctx->real_filename.c_str()));
1632   Объявляет — std::string real_filename(rfp.string());
1633   Вызывает ctx.set_current_filename(real_filename.c_str())
1636 Вызывает ctx.set_current_relative_filename(dir_path.c_str())
1637 Записывает в iter_ctx->real_relative_filename значение dir_path.c_str()
1639 Вызывает act_pos.set_line(iter_ctx->line)
1640 Вызывает act_pos.set_column(0)
1642 Возвращает true
```

<a id="sym-1768533"></a>

## boost::wave::impl::pp_iterator_functor::on_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1653 · function

```
void boost::wave::impl::pp_iterator_functor::on_include(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end,bool include_next)
```

AST · строки 1653–1685

```
1657 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
1660 Объявляет — get_token_value<result_type, parse_node_type> get_value;
1661 Объявляет — token_sequence_type expanded;
1662 Объявляет — token_sequence_type toexpand;
1664 Вызывает std::copy(make_ref_transform_iterator(begin, get_value), make_ref_transform_iterator(end, get_value), std::inserter(toexpand, toexpand.end()))
1668 Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
1670 Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded, false, false)
1674 Объявляет — using namespace boost::wave::util::impl;
1675 Объявляет — string_type s (trim_whitespace(as_string(expanded)));
1676 Объявляет — bool is_system = '<' == s[0] && '>' == s[s.size()-1];
1678 Если (!is_system && !('\"' == s[0] && '\"' == s[s.size()-1]))
1680   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_include_statement, s.c_str(), act_pos)
1682   Завершает вызов без значения
1684 Вызывает on_include(s, is_system, include_next)
```

<a id="sym-1768534"></a>

## boost::wave::impl::pp_iterator_functor::on_define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1695 · function

```
void boost::wave::impl::pp_iterator_functor::on_define(parse_node_type const & node)
```

AST с фрагментами · строки 1695–1827

```
1697 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
1700 Объявляет — result_type macroname;
1701 Объявляет — std::vector<result_type> macroparameters;
1702 Объявляет — token_sequence_type macrodefinition;
1703 Объявляет — bool has_parameters = false;
1704 Объявляет — position_type pos(act_token.get_position());
1706 Если (!boost::wave::util::retrieve_macroname(ctx, node, BOOST_WAVE_PLAIN_DEFINE_ID, macroname, pos, false))
1708   Завершает вызов без значения
1709 Записывает в has_parameters значение boost::wave::util::retrieve_macrodefinition(node, BOOST_WAVE_MACRO_PARAMETERS_ID, macroparameters, pos, false)
1711 Вызывает boost::wave::util::retrieve_macrodefinition(node, BOOST_WAVE_MACRO_DEFINITION_ID, macrodefinition, pos, false)
1714 Если (has_parameters)
1715   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1716     Если (boost::wave::need_variadics(ctx.get_language()))
1719       Объявляет — using namespace cpplexer;
1720       Операция — typedef typename std::vector<result_type>::iterator parameter_iterator_t;
1723       Объявляет — bool seen_ellipses = false;
1724       Объявляет — parameter_iterator_t end = macroparameters.end();
1725       Цикл — for (parameter_iterator_t pit = macroparameters.begin(); pit != end; ++pit)
1728         Если (seen_ellipses)
1730           Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement, macroname.get_value().c_str(), (*pit).get_position())
1733           Завершает вызов без значения
1735         Если (T_ELLIPSIS == token_id(*pit))
1736           Записывает в seen_ellipses значение true
1739         Если ("__VA_ARGS__" == (*pit).get_value())
1740           Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement_va_args, macroname.get_value().c_str(), (*pit).get_position())
1743           Завершает вызов без значения
1746         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1748           Если (boost::wave::need_va_opt(ctx.get_language()) && ("__VA_OPT__" == (*pit).get_value()))
1750             Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement_va_opt, macroname.get_value().c_str(), (*pit).get_position())
1753             Завершает вызов без значения
1760       Если (!seen_ellipses)
1761         Операция — typedef typename token_sequence_type::iterator definition_iterator_t;
1763         Объявляет — bool seen_va_args = false;
1764         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1765           Объявляет — bool seen_va_opt = false;
1767         Объявляет — definition_iterator_t pend = macrodefinition.end();
1768         Цикл — for (definition_iterator_t dit = macrodefinition.begin(); dit != pend; ++dit)
1771           Если (T_IDENTIFIER == token_id(*dit) && "__VA_ARGS__" == (*dit).get_value())
1774             Записывает в seen_va_args значение true
1776           Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1777             Если (T_IDENTIFIER == token_id(*dit) && "__VA_OPT__" == (*dit).get_value())
1780               Записывает в seen_va_opt значение true
1784         Если (seen_va_args)
1786           Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement_va_args, macroname.get_value().c_str(), act_token.get_position())
1789           Завершает вызов без значения
1791         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1792           Если (seen_va_opt)
1793             Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement_va_opt, macroname.get_value().c_str(), act_token.get_position())
1796             Завершает вызов без значения
1801     Фрагмент с неоднозначным синтаксисом — else
1805   Объявляет — using namespace cpplexer;
1806   Операция — typedef typename std::vector<result_type>::iterator parameter_iterator_t;
1809   Объявляет — parameter_iterator_t end = macroparameters.end();
1810   Цикл — for (parameter_iterator_t pit = macroparameters.begin(); pit != end; ++pit)
1813     Если (T_ELLIPSIS == token_id(*pit))
1815       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_define_statement, macroname.get_value().c_str(), (*pit).get_position())
1818       Завершает вызов без значения
1825 Вызывает ctx.add_macro_definition(macroname, has_parameters, macroparameters, macrodefinition)
```

<a id="sym-1768535"></a>

## boost::wave::impl::pp_iterator_functor::on_undefine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1836 · function

```
void boost::wave::impl::pp_iterator_functor::on_undefine(lexer_type const & it)
```

AST · строки 1836–1842

```
1838 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
1841 Вызывает ctx.remove_macro_definition((*it).get_value())
```

<a id="sym-1768536"></a>

## boost::wave::impl::pp_iterator_functor::on_ifdef

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1851 · function

```
void boost::wave::impl::pp_iterator_functor::on_ifdef(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 1851–1870

```
1856 Объявляет — get_token_value<result_type, parse_node_type> get_value;
1857 Объявляет — token_sequence_type toexpand;
1859 Вызывает std::copy(make_ref_transform_iterator((*begin).children.begin(), get_value), make_ref_transform_iterator((*begin).children.end(), get_value), std::inserter(toexpand, toexpand.end()))
1863 Объявляет — bool is_defined = false;
1865 Тело цикла — do
1866   Записывает в is_defined значение ctx.is_defined_macro(toexpand.begin(), toexpand.end())
1865 Условие продолжения — (ctx.get_hooks().evaluated_conditional_expression(ctx.derived(), found_directive, toexpand, is_defined))
1869 Вызывает ctx.enter_if_block(is_defined)
```

<a id="sym-1768537"></a>

## boost::wave::impl::pp_iterator_functor::on_ifndef

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1879 · function

```
void boost::wave::impl::pp_iterator_functor::on_ifndef(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 1879–1898

```
1884 Объявляет — get_token_value<result_type, parse_node_type> get_value;
1885 Объявляет — token_sequence_type toexpand;
1887 Вызывает std::copy(make_ref_transform_iterator((*begin).children.begin(), get_value), make_ref_transform_iterator((*begin).children.end(), get_value), std::inserter(toexpand, toexpand.end()))
1891 Объявляет — bool is_defined = false;
1893 Тело цикла — do
1894   Записывает в is_defined значение ctx.is_defined_macro(toexpand.begin(), toexpand.end())
1893 Условие продолжения — (ctx.get_hooks().evaluated_conditional_expression(ctx.derived(), found_directive, toexpand, is_defined))
1897 Вызывает ctx.enter_if_block(!is_defined)
```

<a id="sym-1768538"></a>

## boost::wave::impl::pp_iterator_functor::on_else

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1907 · function

```
void boost::wave::impl::pp_iterator_functor::on_else()
```

AST · строки 1907–1914

```
1909 Если (!ctx.enter_else_block())
1911   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_if, "#else", act_pos)
```

<a id="sym-1768539"></a>

## boost::wave::impl::pp_iterator_functor::on_endif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1923 · function

```
void boost::wave::impl::pp_iterator_functor::on_endif()
```

AST · строки 1923–1930

```
1925 Если (!ctx.exit_if_block())
1927   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_if, "#endif", act_pos)
```

<a id="sym-1768540"></a>

## boost::wave::impl::pp_iterator_functor::replace_undefined_identifiers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1936 · function

```
void boost::wave::impl::pp_iterator_functor::replace_undefined_identifiers(token_sequence_type & expanded)
```

AST · строки 1936–1953

```
1939 Объявляет — typename token_sequence_type::iterator exp_end = expanded.end();
1940 Цикл — for (typename token_sequence_type::iterator exp_it = expanded.begin(); exp_it != exp_end; ++exp_it)
1943   Объявляет — using namespace boost::wave;
1945   Объявляет — token_id id = token_id(*exp_it);
1946   Если (IS_CATEGORY(id, IdentifierTokenType) || IS_CATEGORY(id, KeywordTokenType))
1949     Вызывает (*exp_it).set_token_id(T_INTLIT)
1950     Вызывает (*exp_it).set_value("0")
```

<a id="sym-1768541"></a>

## boost::wave::impl::pp_iterator_functor::on_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 1962 · function

```
void boost::wave::impl::pp_iterator_functor::on_if(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 1962–2034

```
1968 Объявляет — get_token_value<result_type, parse_node_type> get_value;
1969 Объявляет — token_sequence_type toexpand;
1971 Вызывает std::copy(make_ref_transform_iterator(begin, get_value), make_ref_transform_iterator(end, get_value), std::inserter(toexpand, toexpand.end()))
1975 Вызывает impl::remove_leading_whitespace(ctx, toexpand)
1977 Объявляет — bool if_status = false;
1978 Объявляет — grammars::value_error status = grammars::error_noerror;
1979 Объявляет — token_sequence_type expanded;
1981 Тело цикла — do
1982   Вызывает expanded.clear()
1984   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
1985   Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded)
1988   Вызывает replace_undefined_identifiers(expanded)
1990   Ветка препроцессора — #if BOOST_WAVE_DUMP_CONDITIONAL_EXPRESSIONS != 0
1992     Объявляет — string_type outstr(boost::wave::util::impl::as_string(toexpand));
1993     Обновляет outstr операцией += с "(" + boost::wave::util::impl::as_string(expanded) + ")"
1994     Операция — BOOST_WAVE_DUMP_CONDITIONAL_EXPRESSIONS_OUT << "#if " << outstr << std::endl
1998   Защищённый блок — try
2000     Записывает в if_status значение grammars::expression_grammar_gen<result_type>:: evaluate(expanded.begin(), expanded.end(), act_pos, ctx.get_if_block_status(), status)
2004     Обработчик исключения — catch (boost::wave::preprocess_exception const& e)
2006       Вызывает ctx.get_hooks().throw_exception(ctx.derived(), e)
2007       Выходит из ближайшего цикла или switch — break;
1981 Условие продолжения — (ctx.get_hooks().evaluated_conditional_expression(ctx.derived(), found_directive, toexpand, if_status) && status == grammars::error_noerror)
2014 Вызывает ctx.enter_if_block(if_status)
2015 Если (grammars::error_noerror != status)
2017   Объявляет — string_type expression = util::impl::as_string(expanded);
2018   Если (0 == expression.size())
2019     Записывает в expression значение "<empty expression>"
2021   Если (grammars::error_division_by_zero & status)
2022     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, division_by_zero, expression.c_str(), act_pos)
2025   Иначе
2025     Если (grammars::error_integer_overflow & status)
2026       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, integer_overflow, expression.c_str(), act_pos)
2029     Иначе
2029       Если (grammars::error_character_overflow & status)
2030         Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, character_literal_out_of_range, expression.c_str(), act_pos)
```

<a id="sym-1768542"></a>

## boost::wave::impl::pp_iterator_functor::on_elif

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2043 · function

```
void boost::wave::impl::pp_iterator_functor::on_elif(result_type const & found_directive,typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 2043–2137

```
2049 Объявляет — get_token_value<result_type, parse_node_type> get_value;
2050 Объявляет — token_sequence_type toexpand;
2052 Вызывает std::copy(make_ref_transform_iterator(begin, get_value), make_ref_transform_iterator(end, get_value), std::inserter(toexpand, toexpand.end()))
2056 Вызывает impl::remove_leading_whitespace(ctx, toexpand)
2059 Если (ctx.get_if_block_some_part_status())
2060   Если (!ctx.enter_elif_block(false))
2062     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_if, "#elif", act_pos)
2068   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2070   Вызывает impl::skip_to_eol(ctx, begin2, toexpand.end())
2071   Завершает вызов без значения
2075 Объявляет — bool if_status = false;
2076 Объявляет — grammars::value_error status = grammars::error_noerror;
2077 Объявляет — token_sequence_type expanded;
2079 Тело цикла — do
2080   Вызывает expanded.clear()
2082   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2083   Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded)
2086   Вызывает replace_undefined_identifiers(expanded)
2088   Ветка препроцессора — #if BOOST_WAVE_DUMP_CONDITIONAL_EXPRESSIONS != 0
2090     Объявляет — string_type outstr(boost::wave::util::impl::as_string(toexpand));
2091     Обновляет outstr операцией += с "(" + boost::wave::util::impl::as_string(expanded) + ")"
2092     Операция — BOOST_WAVE_DUMP_CONDITIONAL_EXPRESSIONS_OUT << "#elif " << outstr << std::endl
2096   Защищённый блок — try
2098     Записывает в if_status значение grammars::expression_grammar_gen<result_type>:: evaluate(expanded.begin(), expanded.end(), act_pos, ctx.get_if_block_status(), status)
2102     Обработчик исключения — catch (boost::wave::preprocess_exception const& e)
2104       Вызывает ctx.get_hooks().throw_exception(ctx.derived(), e)
2079 Условие продолжения — (ctx.get_hooks().evaluated_conditional_expression(ctx.derived(), found_directive, toexpand, if_status) && status == grammars::error_noerror)
2111 Если (!ctx.enter_elif_block(if_status))
2113   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, missing_matching_if, "#elif", act_pos)
2115   Завершает вызов без значения
2118 Если (grammars::error_noerror != status)
2120   Объявляет — string_type expression = util::impl::as_string(expanded);
2121   Если (0 == expression.size())
2122     Записывает в expression значение "<empty expression>"
2124   Если (grammars::error_division_by_zero & status)
2125     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, division_by_zero, expression.c_str(), act_pos)
2128   Иначе
2128     Если (grammars::error_integer_overflow & status)
2129       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, integer_overflow, expression.c_str(), act_pos)
2132     Иначе
2132       Если (grammars::error_character_overflow & status)
2133         Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, character_literal_out_of_range, expression.c_str(), act_pos)
```

<a id="sym-1768543"></a>

## boost::wave::impl::pp_iterator_functor::on_illformed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2146 · function

```
void boost::wave::impl::pp_iterator_functor::on_illformed(typename result_type::string_type s)
```

AST · строки 2146–2159

```
2149 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
2152 Объявляет — typename string_type::size_type p = s.find_last_not_of('\n');
2153 Если (string_type::npos != p)
2154   Записывает в s значение s.substr(0, p+1)
2157 Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_directive, s.c_str(), act_pos)
```

<a id="sym-1768544"></a>

## boost::wave::impl::impl::retrieve_line_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2170 · function

```
bool boost::wave::impl::impl::retrieve_line_info(IteratorT first,IteratorT const & last,unsigned int & line,StringT & file,boost::wave::preprocess_exception::error_code & error)
```

AST · строки 2170–2215

```
2174 Объявляет — using namespace boost::wave;
2175 Объявляет — token_id id = token_id(*first);
2176 Если (T_PP_NUMBER == id || T_INTLIT == id)
2178   Объявляет — using namespace std;
2179   Записывает в line значение (unsigned int)atoi((*first).get_value().c_str())
2180   Если (0 == line)
2181     Записывает в error значение preprocess_exception::bad_line_number
2184   Объявляет — using namespace boost::spirit::classic;
2185   Если (!parse((*first).get_value().c_str(), int_p).full)
2186     Записывает в error значение preprocess_exception::bad_line_number
2189   Цикл с условием — while (++first != last && IS_CATEGORY(*first, WhiteSpaceTokenType)) /**/
2190     Операция — ;
2192   Если (first != last)
2193     Если (T_STRINGLIT != token_id(*first))
2194       Записывает в error значение preprocess_exception::bad_line_filename
2195       Возвращает false
2198     Объявляет — StringT const& file_lit = (*first).get_value();
2200     Если ('L' == file_lit[0])
2201       Записывает в error значение preprocess_exception::bad_line_filename
2202       Возвращает false
2205     Записывает в file значение file_lit.substr(1, file_lit.size()-2)
2208     Цикл с условием — while (++first != last && IS_CATEGORY(*first, WhiteSpaceTokenType)) /**/
2209       Операция — ;
2211   Возвращает first == last
2213 Записывает в error значение preprocess_exception::bad_line_statement
2214 Возвращает false
```

<a id="sym-1768545"></a>

## boost::wave::impl::pp_iterator_functor::on_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2220 · function

```
void boost::wave::impl::pp_iterator_functor::on_line(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 2220–2301

```
2224 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
2229 Объявляет — token_sequence_type expanded;
2230 Объявляет — get_token_value<result_type, parse_node_type> get_value;
2232 Операция — typedef typename ref_transform_iterator_generator< get_token_value<result_type, parse_node_type>, typename parse_tree_type::const_iterator >::type const_tree_iterator_t;
2237 Объявляет — const_tree_iterator_t first = make_ref_transform_iterator(begin, get_value);
2238 Объявляет — const_tree_iterator_t last = make_ref_transform_iterator(end, get_value);
2242 Объявляет — unsigned int line = 0;
2243 Объявляет — preprocess_exception::error_code error = preprocess_exception::no_error;
2244 Объявляет — string_type file_name;
2245 Объявляет — token_sequence_type toexpand;
2247 Вызывает std::copy(first, last, std::inserter(toexpand, toexpand.end()))
2248 Если (!impl::retrieve_line_info(first, last, line, file_name, error))
2250   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2251   Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded, false, false)
2254   Записывает в error значение preprocess_exception::no_error
2255   Если (!impl::retrieve_line_info(expanded.begin(), expanded.end(), line, file_name, error))
2258     Объявляет — typename ContextT::string_type msg( boost::wave::util::impl::as_string(expanded));
2260     Вызывает BOOST_WAVE_THROW_VAR_CTX(ctx, preprocess_exception, error, msg.c_str(), act_pos)
2262     Завершает вызов без значения
2266   Вызывает ctx.get_hooks().found_line_directive(ctx.derived(), expanded, line, file_name.c_str())
2269 Иначе
2271   Вызывает ctx.get_hooks().found_line_directive(ctx.derived(), toexpand, line, file_name.c_str())
2276 Вызывает BOOST_ASSERT(unput_queue.empty())
2277 Вызывает BOOST_ASSERT(pending_queue.empty())
2280 Записывает в must_emit_line_directive значение true
2283 Если (error != preprocess_exception::no_error)
2284   Объявляет — typename ContextT::string_type msg( boost::wave::util::impl::as_string(expanded));
2286   Вызывает BOOST_WAVE_THROW_VAR_CTX(ctx, preprocess_exception, error, msg.c_str(), act_pos)
2288   Завершает вызов без значения
2292 Если (!file_name.empty())
2293   Объявляет — using boost::wave::util::impl::unescape_lit;
2294   Вызывает act_pos.set_file(unescape_lit(file_name).c_str())
2296 Вызывает act_pos.set_line(line)
2297 Если (iter_ctx->first != iter_ctx->last)
2299   Вызывает iter_ctx->first.set_position(act_pos)
```

<a id="sym-1768546"></a>

## boost::wave::impl::pp_iterator_functor::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2310 · function

```
void boost::wave::impl::pp_iterator_functor::on_error(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST с фрагментами · строки 2310–2349

```
2314 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
2317 Объявляет — token_sequence_type expanded;
2318 Объявляет — get_token_value<result_type, parse_node_type> get_value;
2320 Объявляет — typename ref_transform_iterator_generator< get_token_value<result_type, parse_node_type>, typename parse_tree_type::const_iterator >::type first = make_ref_transform_iterator(begin, get_value);
2325 Ветка препроцессора — #if BOOST_WAVE_PREPROCESS_ERROR_MESSAGE_BODY != 0
2327   Объявляет — token_sequence_type toexpand;
2329   Вызывает std::copy(first, make_ref_transform_iterator(end, get_value), std::inserter(toexpand, toexpand.end()))
2332   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2333   Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded, false, false)
2335   Если (!ctx.get_hooks().found_error_directive(ctx.derived(), toexpand))
2335     Операция — 
2336   Ветка препроцессора — #else
2339     Вызывает std::copy(first, make_ref_transform_iterator(end, get_value), std::inserter(expanded, expanded.end()))
2341     Если (!ctx.get_hooks().found_error_directive(ctx.derived(), expanded))
2341       Операция — 
2345 Объявляет — BOOST_WAVE_STRINGTYPE msg(boost::wave::util::impl::as_string(expanded));
2346 Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, error_directive, msg.c_str(), act_pos)
```

<a id="sym-1768547"></a>

## boost::wave::impl::pp_iterator_functor::on_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2359 · function

```
void boost::wave::impl::pp_iterator_functor::on_warning(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST с фрагментами · строки 2359–2398

```
2363 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
2366 Объявляет — token_sequence_type expanded;
2367 Объявляет — get_token_value<result_type, parse_node_type> get_value;
2369 Объявляет — typename ref_transform_iterator_generator< get_token_value<result_type, parse_node_type>, typename parse_tree_type::const_iterator >::type first = make_ref_transform_iterator(begin, get_value);
2374 Ветка препроцессора — #if BOOST_WAVE_PREPROCESS_ERROR_MESSAGE_BODY != 0
2376   Объявляет — token_sequence_type toexpand;
2378   Вызывает std::copy(first, make_ref_transform_iterator(end, get_value), std::inserter(toexpand, toexpand.end()))
2381   Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2382   Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded, false, false)
2384   Если (!ctx.get_hooks().found_warning_directive(ctx.derived(), toexpand))
2384     Операция — 
2385   Ветка препроцессора — #else
2388     Вызывает std::copy(first, make_ref_transform_iterator(end, get_value), std::inserter(expanded, expanded.end()))
2390     Если (!ctx.get_hooks().found_warning_directive(ctx.derived(), expanded))
2390       Операция — 
2394 Объявляет — BOOST_WAVE_STRINGTYPE msg(boost::wave::util::impl::as_string(expanded));
2395 Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, warning_directive, msg.c_str(), act_pos)
```

<a id="sym-1768548"></a>

## boost::wave::impl::pp_iterator_functor::on_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2408 · function

```
bool boost::wave::impl::pp_iterator_functor::on_pragma(typename parse_tree_type::const_iterator const & begin,typename parse_tree_type::const_iterator const & end)
```

AST · строки 2408–2483

```
2412 Объявляет — using namespace boost::wave;
2414 Вызывает BOOST_ASSERT(ctx.get_if_block_status())
2419 Объявляет — token_sequence_type expanded;
2420 Объявляет — get_token_value<result_type, parse_node_type> get_value;
2422 Операция — typedef typename ref_transform_iterator_generator< get_token_value<result_type, parse_node_type>, typename parse_tree_type::const_iterator >::type const_tree_iterator_t;
2427 Объявляет — const_tree_iterator_t first = make_ref_transform_iterator(begin, get_value);
2428 Объявляет — const_tree_iterator_t last = make_ref_transform_iterator(end, get_value);
2430 Вызывает expanded.push_back(result_type(T_PP_PRAGMA, "#pragma", act_token.get_position()))
2432 Цикл с условием — while (first != last && IS_CATEGORY(*first, WhiteSpaceTokenType))
2433   Вызывает expanded.push_back(*first++)
2435 Если (first != last)
2436   Если (T_IDENTIFIER == token_id(*first) && boost::wave::need_c99(ctx.get_language()) && (*first).get_value() == "STDC")
2441     Вызывает std::copy(first, last, std::inserter(expanded, expanded.end()))
2443   Иначе
2444     Ветка препроцессора — #if BOOST_WAVE_PREPROCESS_PRAGMA_BODY != 0
2446       Объявляет — token_sequence_type toexpand;
2448       Вызывает std::copy(first, last, std::inserter(toexpand, toexpand.end()))
2450       Объявляет — typename token_sequence_type::iterator begin2 = toexpand.begin();
2451       Вызывает ctx.expand_whole_tokensequence(begin2, toexpand.end(), expanded, false, false)
2453       Ветка препроцессора — #else
2455         Вызывает std::copy(first, last, std::inserter(expanded, expanded.end()))
2459 Вызывает expanded.push_back(result_type(T_NEWLINE, "\n", act_token.get_position()))
2462 Вызывает BOOST_ASSERT(unput_queue.empty())
2463 Вызывает BOOST_ASSERT(pending_queue.empty())
2466 Объявляет — token_sequence_type pending;
2467 Если (interpret_pragma(expanded, pending))
2469   Если (!pending.empty())
2470     Вызывает pending_queue.splice(pending_queue.begin(), pending)
2471   Возвращает true
2474 Ветка препроцессора — #if BOOST_WAVE_EMIT_PRAGMA_DIRECTIVES != 0
2477   Если (boost::wave::need_emit_pragma_directives(ctx.get_language()))
2478     Вызывает pending_queue.splice(pending_queue.begin(), expanded)
2479     Возвращает false
2482 Возвращает true
```

<a id="sym-1768549"></a>

## boost::wave::impl::pp_iterator_functor::interpret_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2487 · function

```
bool boost::wave::impl::pp_iterator_functor::interpret_pragma(token_sequence_type const & pragma_body,token_sequence_type & result)
```

AST · строки 2487–2502

```
2490 Объявляет — using namespace cpplexer;
2492 Объявляет — typename token_sequence_type::const_iterator end = pragma_body.end();
2493 Объявляет — typename token_sequence_type::const_iterator it = pragma_body.begin();
2494 Цикл — for (++it; it != end && IS_CATEGORY(*it, WhiteSpaceTokenType); ++it) /**/
2495   Операция — ;
2497 Если (it == end)
2498   Возвращает false
2500 Возвращает boost::wave::util::interpret_pragma( ctx.derived(), act_token, it, end, result)
```

<a id="sym-1768550"></a>

## boost::wave::pp_iterator::pp_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2534 · function

```
boost::wave::pp_iterator::pp_iterator()
```

AST · строки 2534–2535

```
2535 Пустое тело функции.
```

<a id="sym-1768551"></a>

## boost::wave::pp_iterator::pp_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2538 · function

```
boost::wave::pp_iterator::pp_iterator(ContextT & ctx,IteratorT const & first,IteratorT const & last,typename ContextT::position_type const & pos)
```

AST · строки 2538–2541

```
2540 Инициализирует — : base_type(input_policy_type(ctx, first, last, pos))
2541 Пустое тело функции.
```

<a id="sym-1768552"></a>

## boost::wave::pp_iterator::force_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_iterator.hpp, строка 2543 · function

```
bool boost::wave::pp_iterator::force_include(char const * path_,bool is_last)
```

AST · строки 2543–2552

```
2545 Объявляет — bool result = this->get_functor().on_include_helper(path_, path_, false, false);
2547 Если (is_last)
2548   Вызывает this->functor_input_type:: template inner<input_policy_type>::advance_input()
2551 Возвращает result
```

<a id="sym-1768553"></a>

## boost::wave::util::macromap::macromap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 90 · function

```
boost::wave::util::macromap::macromap(ContextT & ctx_)
```

AST · строки 90–95

```
91 Инициализирует — : current_macros(0), defined_macros(new defined_macros_type(1)), main_pos("", 0), ctx(ctx_), macro_uid(1)
94 Записывает в current_macros значение defined_macros.get()
```

<a id="sym-1768554"></a>

## boost::wave::util::macromap::~macromap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 96 · function

```
boost::wave::util::macromap::~macromap()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1768555"></a>

## boost::wave::util::macromap::add_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 99 · prototype

```
bool boost::wave::util::macromap::add_macro(token_type const & name,bool has_parameters,parameter_container_type & parameters,definition_container_type & definition,bool is_predefined=false,defined_macros_type * scope=0)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768591)

Комментарий исходника

```
Add a new macro to the given macro scope
```

<a id="sym-1768556"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 105 · prototype

```
bool boost::wave::util::macromap::is_defined(string_type const & name,typename defined_macros_type::iterator & it,defined_macros_type * scope=0) const
```

Комментарий исходника

```
Tests, whether the given macro name is defined in the given macro scope
```

<a id="sym-1768557"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 111 · prototype

```
bool boost::wave::util::macromap::is_defined(IteratorT const & begin,IteratorT const & end) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768593)

Комментарий исходника

```
expects a token sequence as its parameters
```

<a id="sym-1768558"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 114 · prototype

```
bool boost::wave::util::macromap::is_defined(string_type const & str) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768594)

Комментарий исходника

```
expects an arbitrary string as its parameter
```

<a id="sym-1768559"></a>

## boost::wave::util::macromap::has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 119 · prototype

```
bool boost::wave::util::macromap::has_include(IteratorT const & begin,IteratorT const & end,bool is_quoted_filename,bool is_system) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768595)

Комментарий исходника

```
expects a token sequence as its parameters
```

<a id="sym-1768560"></a>

## boost::wave::util::macromap::get_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 124 · prototype

```
bool boost::wave::util::macromap::get_macro(string_type const & name,bool & has_parameters,bool & is_predefined,position_type & pos,parameter_container_type & parameters,definition_container_type & definition,defined_macros_type * scope=0) const
```

[Разбор связанной реализации](symbols-1769.md#sym-1768596)

Комментарий исходника

```
Get the macro definition for the given macro scope
```

<a id="sym-1768561"></a>

## boost::wave::util::macromap::remove_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 131 · prototype

```
bool boost::wave::util::macromap::remove_macro(string_type const & name,position_type const & pos,bool even_predefined=false)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768597)

Комментарий исходника

```
Remove a macro name from the given macro scope
```

<a id="sym-1768562"></a>

## boost::wave::util::macromap::expand_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 135 · prototype

```
token_type const & boost::wave::util::macromap::expand_tokensequence(IteratorT & first,IteratorT const & last,ContainerT & pending,ContainerT & expanded,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768598)

<a id="sym-1768563"></a>

## boost::wave::util::macromap::expand_whole_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 142 · prototype

```
void boost::wave::util::macromap::expand_whole_tokensequence(ContainerT & expanded,IteratorT & first,IteratorT const & last,bool expand_operator_defined,bool expand_operator_has_include)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768601)

Комментарий исходника

```
Expand all macros inside the given token sequence
```

<a id="sym-1768564"></a>

## boost::wave::util::macromap::init_predefined_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 148 · prototype

```
void boost::wave::util::macromap::init_predefined_macros(char const * fname="<Unknown>",defined_macros_type * scope=0,bool at_global_scope=true)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768615)

Комментарий исходника

```
Init the predefined macros (add them to the given scope)
```

<a id="sym-1768565"></a>

## boost::wave::util::macromap::predefine_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 150 · prototype

```
void boost::wave::util::macromap::predefine_macro(defined_macros_type * scope,string_type const & name,token_type const & t)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768614)

<a id="sym-1768566"></a>

## boost::wave::util::macromap::reset_macromap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 154 · prototype

```
void boost::wave::util::macromap::reset_macromap()
```

[Разбор связанной реализации](symbols-1769.md#sym-1768616)

Комментарий исходника

```
Init the internal macro symbol namespace
```

<a id="sym-1768567"></a>

## boost::wave::util::macromap::get_main_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 156 · function

```
position_type & boost::wave::util::macromap::get_main_pos()
```

Границы Ctags · строки 156–156

```
156 Возвращает main_pos
```

<a id="sym-1768568"></a>

## boost::wave::util::macromap::get_main_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 157 · function

```
position_type const & boost::wave::util::macromap::get_main_pos() const
```

Границы Ctags · строки 157–157

```
157 Возвращает main_pos
```

<a id="sym-1768569"></a>

## boost::wave::util::macromap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 163 · function

```
name_iterator boost::wave::util::macromap::begin()
```

AST · строки 163–164

```
164 Возвращает defined_macros_type::make_iterator(current_macros->begin())
```

<a id="sym-1768570"></a>

## boost::wave::util::macromap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 165 · function

```
name_iterator boost::wave::util::macromap::end()
```

AST · строки 165–166

```
166 Возвращает defined_macros_type::make_iterator(current_macros->end())
```

<a id="sym-1768571"></a>

## boost::wave::util::macromap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 167 · function

```
const_name_iterator boost::wave::util::macromap::begin() const
```

AST · строки 167–168

```
168 Возвращает defined_macros_type::make_iterator(current_macros->begin())
```

<a id="sym-1768572"></a>

## boost::wave::util::macromap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 169 · function

```
const_name_iterator boost::wave::util::macromap::end() const
```

AST · строки 169–170

```
170 Возвращает defined_macros_type::make_iterator(current_macros->end())
```

<a id="sym-1768573"></a>

## boost::wave::util::macromap::expand_tokensequence_worker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 175 · prototype

```
token_type const & boost::wave::util::macromap::expand_tokensequence_worker(ContainerT & pending,unput_queue_iterator<IteratorT,token_type,ContainerT> & first,unput_queue_iterator<IteratorT,token_type,ContainerT> const & last,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include,boost::optional<position_type> expanding_pos)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768599)

Комментарий исходника

```
Helper functions for expanding all macros in token sequences
```

<a id="sym-1768574"></a>

## boost::wave::util::macromap::collect_arguments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 184 · prototype

```
std::vector<ContainerT>::size_type boost::wave::util::macromap::collect_arguments(token_type const curr_token,std::vector<ContainerT> & arguments,IteratorT & next,IteratorT & endparen,IteratorT const & end,SizeT const & parameter_count,bool & seen_newline)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768600)

Комментарий исходника

```
Collect all arguments supplied to a macro invocation
```

<a id="sym-1768575"></a>

## boost::wave::util::macromap::expand_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 191 · prototype

```
bool boost::wave::util::macromap::expand_macro(ContainerT & pending,token_type const & name,typename defined_macros_type::iterator it,IteratorT & first,IteratorT const & last,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include,boost::optional<position_type> expanding_pos,defined_macros_type * scope=0,ContainerT * queue_symbol=0)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768605)

Комментарий исходника

```
Expand a single macro name
```

<a id="sym-1768576"></a>

## boost::wave::util::macromap::expand_predefined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 201 · prototype

```
bool boost::wave::util::macromap::expand_predefined_macro(token_type const & curr_token,ContainerT & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768606)

Комментарий исходника

```
Expand a predefined macro (__LINE__, __FILE__ and __INCLUDE_LEVEL__)
```

<a id="sym-1768577"></a>

## boost::wave::util::macromap::expand_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 206 · prototype

```
void boost::wave::util::macromap::expand_argument(typename std::vector<ContainerT>::size_type arg,std::vector<ContainerT> & arguments,std::vector<ContainerT> & expanded_args,bool expand_operator_defined,bool expand_operator_has_include,std::vector<bool> & has_expanded_args)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768602)

Комментарий исходника

```
Expand a single macro argument
```

<a id="sym-1768578"></a>

## boost::wave::util::macromap::expand_replacement_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 214 · prototype

```
void boost::wave::util::macromap::expand_replacement_list(typename macro_definition_type::const_definition_iterator_t cbeg,typename macro_definition_type::const_definition_iterator_t cend,std::vector<ContainerT> & arguments,bool expand_operator_defined,bool expand_operator_has_include,ContainerT & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768603)

Комментарий исходника

```
Expand the replacement list (replaces parameters with arguments)
```

<a id="sym-1768579"></a>

## boost::wave::util::macromap::rescan_replacement_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 224 · prototype

```
void boost::wave::util::macromap::rescan_replacement_list(token_type const & curr_token,macro_definition_type & macrodef,ContainerT & replacement_list,ContainerT & expanded,bool expand_operator_defined,bool expand_operator_has_include,IteratorT & nfirst,IteratorT const & nlast)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768604)

Комментарий исходника

```
Rescans the replacement list for macro expansion
```

<a id="sym-1768580"></a>

## boost::wave::util::macromap::resolve_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 232 · prototype

```
token_type const & boost::wave::util::macromap::resolve_defined(IteratorT & first,IteratorT const & last,ContainerT & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768607)

Комментарий исходника

```
Resolves the operator defined() and replaces the token with "0" or "1"
```

<a id="sym-1768581"></a>

## boost::wave::util::macromap::resolve_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 238 · prototype

```
token_type const & boost::wave::util::macromap::resolve_has_include(IteratorT & first,IteratorT const & last,ContainerT & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768608)

Комментарий исходника

```
Resolves the operator __has_include() and replaces the token with "0" or "1"
```

<a id="sym-1768582"></a>

## boost::wave::util::macromap::resolve_operator_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 244 · prototype

```
bool boost::wave::util::macromap::resolve_operator_pragma(IteratorT & first,IteratorT const & last,ContainerT & expanded,bool & seen_newline)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768609)

Комментарий исходника

```
Resolve operator _Pragma or the #pragma directive
```

<a id="sym-1768583"></a>

## boost::wave::util::macromap::concat_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 249 · prototype

```
bool boost::wave::util::macromap::concat_tokensequence(ContainerT & expanded)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768613)

Комментарий исходника

```
Handle the concatenation operator '##'
```

<a id="sym-1768584"></a>

## boost::wave::util::macromap::is_valid_concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 252 · prototype

```
bool boost::wave::util::macromap::is_valid_concat(string_type new_value,position_type const & pos,ContainerT & rescanned)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768610)

<a id="sym-1768585"></a>

## boost::wave::util::macromap::is_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 255 · prototype

```
bool boost::wave::util::macromap::is_space(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768586"></a>

## boost::wave::util::macromap::set_expand_positions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 259 · prototype

```
void boost::wave::util::macromap::set_expand_positions(ContainerT & tokens,position_type pos)
```

[Разбор связанной реализации](symbols-1769.md#sym-1768611)

Комментарий исходника

```
batch update tokens with a single expand position
```

<a id="sym-1768587"></a>

## boost::wave::util::macromap::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 263 · prototype

```
boost::wave::util::macromap::BOOST_STATIC_CONSTANT(unsigned int,version=0x10)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768588"></a>

## boost::wave::util::macromap::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 264 · prototype

```
boost::wave::util::macromap::BOOST_STATIC_CONSTANT(unsigned int,version_mask=0x0f)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768589"></a>

## boost::wave::util::macromap::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 269 · function

```
void boost::wave::util::macromap::save(Archive & ar,const unsigned int version) const
```

AST · строки 269–273

```
271 Объявляет — using namespace boost::serialization;
272 Операция — ar & make_nvp("defined_macros", defined_macros)
```

<a id="sym-1768590"></a>

## boost::wave::util::macromap::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 275 · function

```
void boost::wave::util::macromap::load(Archive & ar,const unsigned int loaded_version)
```

AST · строки 275–284

```
277 Объявляет — using namespace boost::serialization;
278 Если (version != (loaded_version & ~version_mask))
279   Вызывает BOOST_WAVE_THROW(preprocess_exception, incompatible_config, "cpp_context state version", get_main_pos())
282 Операция — ar & make_nvp("defined_macros", defined_macros)
283 Записывает в current_macros значение defined_macros.get()
```

<a id="sym-1768591"></a>

## boost::wave::util::macromap::add_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 308 · function

```
bool boost::wave::util::macromap::add_macro(token_type const & name,bool has_parameters,parameter_container_type & parameters,definition_container_type & definition,bool is_predefined,defined_macros_type * scope)
```

AST с фрагментами · строки 308–471

```
312 Если (!is_predefined && impl::is_special_macroname (ctx, name.get_value()))
314   Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, illegal_redefinition, name.get_value().c_str(), main_pos, name.get_value().c_str())
317   Возвращает false
319 Если (boost::wave::need_variadics(ctx.get_language()) && "__VA_ARGS__" == name.get_value())
323   Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, bad_define_statement_va_args, name.get_value().c_str(), main_pos, name.get_value().c_str())
326   Возвращает false
328 Если (boost::wave::need_variadics(ctx.get_language()) && "__VA_OPT__" == name.get_value())
332   Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, bad_define_statement_va_opt, name.get_value().c_str(), main_pos, name.get_value().c_str())
335   Возвращает false
337 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_HAS_INCLUDE != 0
338   Если (boost::wave::need_has_include(ctx.get_language()) && "__has_include" == name.get_value())
342     Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, bad_define_statement_va_opt, name.get_value().c_str(), main_pos, name.get_value().c_str())
345     Возвращает false
348 Если (AltExtTokenType == (token_id(name) & ExtTokenOnlyMask))
350   Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, illegal_operator_redefinition, name.get_value().c_str(), main_pos, name.get_value().c_str())
353   Возвращает false
357 Объявляет — defined_macros_type* current_scope = scope ? scope : current_macros;
358 Объявляет — typename defined_macros_type::iterator it = current_scope->find(name.get_value());
360 Если (it != current_scope->end())
362   Объявляет — macro_definition_type* macrodef = (*it).second.get();
363   Если (macrodef->is_functionlike != has_parameters || !impl::parameters_equal(macrodef->macroparameters, parameters) || !impl::definition_equals(macrodef->macrodefinition, definition))
367     Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, macro_redefinition, name.get_value().c_str(), main_pos, name.get_value().c_str())
371   Возвращает false
375 Если (has_parameters)
376   Объявляет — std::set<typename token_type::string_type> names;
378   Операция — typedef typename parameter_container_type::iterator parameter_iterator_type;
380   Операция — typedef typename std::set<typename token_type::string_type>::iterator name_iterator_type;
383   Объявляет — parameter_iterator_type end = parameters.end();
384   Цикл — for (parameter_iterator_type itp = parameters.begin(); itp != end; ++itp)
386     Объявляет — name_iterator_type pit = names.find((*itp).get_value());
388     Если (pit != names.end())
390       Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, duplicate_parameter_name, (*pit).c_str(), main_pos, name.get_value().c_str())
393       Возвращает false
395     Вызывает names.insert((*itp).get_value())
399 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
401   Если (boost::wave::need_va_opt(ctx.get_language()))
403     Операция — typedef typename macro_definition_type::const_definition_iterator_t iter_t;
404     Объявляет — iter_t mdit = definition.begin();
405     Объявляет — iter_t mdend = definition.end();
406     Цикл — for (; mdit != mdend; ++mdit)
408       Если ((IS_EXTCATEGORY((*mdit), OptParameterTokenType)) || // if params replaced ("__VA_OPT__" == (*mdit).get_value()))
410         Объявляет — iter_t va_opt_it = mdit;
412         Если ((++mdit == mdend) || // no further tokens (T_LEFTPAREN != token_id(*mdit)))
414           Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, bad_define_statement_va_opt_parens, name.get_value().c_str(), main_pos, name.get_value().c_str())
418           Возвращает false
421         Объявляет — iter_t va_opt_end = va_opt_it;
422         Если (!impl::find_va_opt_args(va_opt_end, mdend))
423           Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, improperly_terminated_macro, "missing ')' in __VA_OPT__", main_pos)
426           Возвращает false
429         Операция — ++va_opt_it
429         Операция — ++va_opt_it
430         Цикл — for (;va_opt_it != va_opt_end; ++va_opt_it)
431           Если ((IS_EXTCATEGORY((*va_opt_it), OptParameterTokenType)) || ("__VA_OPT__" == (*va_opt_it).get_value()))
433             Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, bad_define_statement_va_opt_recurse, name.get_value().c_str(), (*va_opt_it).get_position(), name.get_value().c_str())
445 Объявляет — std::pair<typename defined_macros_type::iterator, bool> p = current_scope->insert( typename defined_macros_type::value_type( name.get_value(), macro_ref_type(new macro_definition_type(name, has_parameters, is_predefined, ++macro_uid) ) ) );
455 Если (!p.second)
456   Вызывает BOOST_WAVE_THROW_NAME_CTX(ctx, macro_handling_exception, macro_insertion_error, name.get_value().c_str(), main_pos, name.get_value().c_str())
459   Возвращает false
463 Вызывает std::swap((*p.first).second->macroparameters, parameters)
464 Вызывает std::swap((*p.first).second->macrodefinition, definition)
467 Вызывает ctx.get_hooks().defined_macro(ctx.derived(), name, has_parameters, (*p.first).second->macroparameters, (*p.first).second->macrodefinition, is_predefined)
470 Возвращает true
```

<a id="sym-1768592"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 480 · function

```
bool boost::wave::util::macromap::is_defined(typename token_type::string_type const & name,typename defined_macros_type::iterator & it,defined_macros_type * scope) const
```

AST · строки 480–503

```
484 Если (0 == scope)
484   Записывает в scope значение current_macros
486 Если ((it = scope->find(name)) != scope->end())
487   Возвращает true
490 Если (name.size() < 8 || '_' != name[0] || '_' != name[1])
491   Возвращает false
493 Если (name == "__LINE__" || name == "__FILE__" || name == "__INCLUDE_LEVEL__")
495   Возвращает true
497 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_HAS_INCLUDE != 0
498   Возвращает (boost::wave::need_has_include(ctx.get_language()) && (name == "__has_include"))
500   Ветка препроцессора — #else
501     Возвращает false
```

<a id="sym-1768593"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 508 · function

```
bool boost::wave::util::macromap::is_defined(IteratorT const & begin,IteratorT const & end) const
```

AST · строки 508–538

```
513 Объявляет — token_id id = token_id(*begin);
515 Если (T_IDENTIFIER != id && !IS_CATEGORY(id, KeywordTokenType) && !IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) && !IS_CATEGORY(id, BoolLiteralTokenType))
520   Объявляет — std::string msg(impl::get_full_name(begin, end));
521   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, invalid_macroname, msg.c_str(), main_pos)
523   Возвращает false
526 Объявляет — IteratorT it = begin;
527 Объявляет — string_type name((*it).get_value());
528 Объявляет — typename defined_macros_type::iterator cit;
530 Если (++it != end)
532   Объявляет — std::string msg(impl::get_full_name(begin, end));
533   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, invalid_macroname, msg.c_str(), main_pos)
535   Возвращает false
537 Возвращает is_defined(name, cit, 0)
```

<a id="sym-1768594"></a>

## boost::wave::util::macromap::is_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 544 · function

```
bool boost::wave::util::macromap::is_defined(string_type const & str) const
```

AST · строки 544–548

```
546 Объявляет — typename defined_macros_type::iterator cit;
547 Возвращает is_defined(str, cit, 0)
```

<a id="sym-1768595"></a>

## boost::wave::util::macromap::has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 559 · function

```
bool boost::wave::util::macromap::has_include(IteratorT const & begin,IteratorT const & end,bool is_quoted_filename,bool is_system) const
```

AST с фрагментами · строки 559–592

```
563 Объявляет — typename ContextT::token_sequence_type filetoks;
565 Если (is_quoted_filename)
566   Обновляет filetoks операцией = typename с ContextT::token_sequence_type(begin, end)
567 Иначе
568   Объявляет — IteratorT first = begin;
569   Объявляет — IteratorT last = end;
570   Вызывает ctx.expand_whole_tokensequence(first, last, filetoks)
574 Объявляет — using namespace boost::wave::util::impl;
575 Объявляет — std::string fn(trim_whitespace(as_string(filetoks)).c_str());
578 Если (!((fn.size() >= 3) && (((fn[0] == '"') && (*fn.rbegin() == '"')) || ((fn[0] == '<') && (*fn.rbegin() == '>')))))
581   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_has_include_expression, fn.c_str(), ctx.get_main_pos())
584 Записывает в fn значение fn.substr(1, fn.size() - 2)
587 Объявляет — std::string dir_path;
588 Объявляет — std::string native_path;
589 Возвращает ctx.get_hooks().locate_include_file( ctx, fn, is_system, 0, dir_path, native_path)
```

<a id="sym-1768596"></a>

## boost::wave::util::macromap::get_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 602 · function

```
bool boost::wave::util::macromap::get_macro(string_type const & name,bool & has_parameters,bool & is_predefined,position_type & pos,parameter_container_type & parameters,definition_container_type & definition,defined_macros_type * scope) const
```

AST · строки 602–620

```
608 Объявляет — typename defined_macros_type::iterator it;
609 Если (!is_defined(name, it, scope))
610   Возвращает false
612 Объявляет — macro_definition_type& macro_def = *(*it).second.get();
614 Записывает в has_parameters значение macro_def.is_functionlike
615 Записывает в is_predefined значение macro_def.is_predefined
616 Записывает в pos значение macro_def.macroname.get_position()
617 Записывает в parameters значение macro_def.macroparameters
618 Записывает в definition значение macro_def.macrodefinition
619 Возвращает true
```

<a id="sym-1768597"></a>

## boost::wave::util::macromap::remove_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 629 · function

```
bool boost::wave::util::macromap::remove_macro(string_type const & name,position_type const & pos,bool even_predefined)
```

AST · строки 629–655

```
632 Объявляет — typename defined_macros_type::iterator it = current_macros->find(name);
634 Если (it != current_macros->end())
635   Если ((*it).second->is_predefined)
636     Если (!even_predefined || impl::is_special_macroname(ctx, name))
637       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_undefine_statement, name.c_str(), main_pos)
639       Возвращает false
642   Вызывает current_macros->erase(it)
645   Объявляет — token_type tok(T_IDENTIFIER, name, pos);
647   Вызывает ctx.get_hooks().undefined_macro(ctx.derived(), tok)
648   Возвращает true
650 Иначе
650   Если (impl::is_special_macroname(ctx, name))
651     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, bad_undefine_statement, name.c_str(), pos)
654 Возвращает false
```

<a id="sym-1768598"></a>

## boost::wave::util::macromap::expand_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 672 · function

```
ContextT::token_type const & boost::wave::util::macromap::expand_tokensequence(IteratorT & first,IteratorT const & last,ContainerT & pending,ContainerT & expanded,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include)
```

AST · строки 672–689

```
677 Операция — typedef impl::gen_unput_queue_iterator<IteratorT, token_type, ContainerT> gen_type;
679 Операция — typedef typename gen_type::return_type iterator_type;
681 Объявляет — iterator_type first_it = gen_type::generate(expanded, first);
682 Объявляет — iterator_type last_it = gen_type::generate(last);
684 Объявляет — on_exit::assign<IteratorT, iterator_type> on_exit(first, first_it);
686 Возвращает expand_tokensequence_worker(pending, first_it, last_it, seen_newline, expand_operator_defined, expand_operator_has_include, boost::none)
```

<a id="sym-1768599"></a>

## boost::wave::util::macromap::expand_tokensequence_worker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 706 · function

```
ContextT::token_type const & boost::wave::util::macromap::expand_tokensequence_worker(ContainerT & pending,unput_queue_iterator<IteratorT,token_type,ContainerT> & first,unput_queue_iterator<IteratorT,token_type,ContainerT> const & last,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include,boost::optional<position_type> expanding_pos)
```

AST с фрагментами · строки 706–847

```
716 Если (!pending.empty())
717   Объявляет — on_exit::pop_front<definition_container_type> pop_front_token(pending);
719   Возвращает act_token = pending.front()
724 Объявляет — using namespace boost::wave;
726 Если (first != last)
727   Объявляет — token_id id = token_id(*first);
730   Если (T_PLACEHOLDER == id)
731     Объявляет — token_type placeholder = *first;
733     Операция — ++first
734     Если (first == last)
735       Возвращает act_token = placeholder
736     Записывает в id значение token_id(*first)
739   Если (T_IDENTIFIER == id || IS_CATEGORY(id, KeywordTokenType) || IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) || IS_CATEGORY(id, BoolLiteralTokenType))
744     Если (expand_operator_defined && (*first).get_value() == "defined")
746       Возвращает resolve_defined(first, last, pending)
748     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_HAS_INCLUDE != 0
749       Объявляет — else if (boost::wave::need_has_include(ctx.get_language()) && expand_operator_has_include && (*first).get_value() == "__has_include")
753       Возвращает resolve_has_include(first, last, pending)
756     Объявляет — else if (boost::wave::need_variadics(ctx.get_language()) && (*first).get_value() == "_Pragma")
760     Объявляет — token_type curr_token = *first;
762     Если (!resolve_operator_pragma(first, last, pending, seen_newline) || pending.size() > 0)
767       Объявляет — on_exit::pop_front<definition_container_type> pop_token(pending);
769       Возвращает act_token = pending.front()
773     Возвращает act_token = token_type(T_PLACEHOLDER, "_", curr_token.get_position())
777     Объявляет — token_type name_token(*first);
778     Объявляет — typename defined_macros_type::iterator it;
780     Если (is_defined(name_token.get_value(), it))
783       Если (expand_macro(pending, name_token, it, first, last, seen_newline, expand_operator_defined, expand_operator_has_include, expanding_pos))
790         Если (first != last)
792           Объявляет — typename ContainerT::reverse_iterator rit = pending.rbegin();
794           Вызывает first.get_unput_queue().splice( first.get_unput_queue().begin(), pending, (++rit).base(), pending.end())
801       Иначе
801         Если (!pending.empty())
803           Объявляет — on_exit::pop_front<definition_container_type> pop_queue(pending);
805           Возвращает act_token = pending.front()
807         Иначе
809           Возвращает act_token = token_type()
813       Если (!expanding_pos)
814         Записывает в expanding_pos значение name_token.get_expand_position()
816       Объявляет — typename ContextT::token_type const & result = expand_tokensequence_worker( pending, first, last, seen_newline, expand_operator_defined, expand_operator_has_include, expanding_pos);
823       Возвращает result
825     Иначе
826       Записывает в act_token значение name_token
827       Операция — ++first
828       Возвращает act_token
831   Иначе
831     Если (expand_operator_defined && IS_CATEGORY(*first, BoolLiteralTokenType))
837       Возвращает act_token = token_type(T_INTLIT, T_TRUE != id ? "0" : "1", (*first++).get_position())
840     Иначе
841       Записывает в act_token значение *first
842       Операция — ++first
843       Возвращает act_token
846 Возвращает act_token = token_type()
```

<a id="sym-1768600"></a>

## boost::wave::util::macromap::collect_arguments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 859 · function

```
std::vector<ContainerT>::size_type boost::wave::util::macromap::collect_arguments(token_type const curr_token,std::vector<ContainerT> & arguments,IteratorT & next,IteratorT & endparen,IteratorT const & end,SizeT const & parameter_count,bool & seen_newline)
```

AST · строки 859–989

```
863 Объявляет — using namespace boost::wave;
865 Вызывает arguments.push_back(ContainerT())
868 Объявляет — typename std::vector<ContainerT>::size_type count_arguments = 0;
869 Объявляет — int nested_parenthesis_level = 1;
870 Объявляет — ContainerT* argument = &arguments[0];
871 Объявляет — bool was_whitespace = false;
872 Объявляет — token_type startof_argument_list = *next;
874 Цикл с условием — while (++next != end && nested_parenthesis_level)
875   Объявляет — token_id id = token_id(*next);
877   Если (0 == parameter_count && !IS_CATEGORY((*next), WhiteSpaceTokenType) && id != T_NEWLINE && id != T_RIGHTPAREN && id != T_LEFTPAREN)
882     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, too_many_macroarguments, curr_token.get_value().c_str(), main_pos)
885     Возвращает 0
888   Выбор ветви — switch (id)
889     Ветка T_LEFTPAREN
890       Операция — ++nested_parenthesis_level
891       Вызывает argument->push_back(*next)
892       Записывает в was_whitespace значение false
893       Выходит из ближайшего цикла или switch — break;
895     Ветка T_RIGHTPAREN
897       Если (--nested_parenthesis_level >= 1)
898         Вызывает argument->push_back(*next)
899       Иначе
902         Записывает в endparen значение next
903         Если (parameter_count > 0)
904           Если (argument->empty() || impl::is_whitespace_only(*argument))
907             Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
908               Если (boost::wave::need_variadics(ctx.get_language()))
910                 Вызывает argument->push_back(token_type(T_PLACEMARKER, "\xA7", (*next).get_position()))
912                 Операция — ++count_arguments
916           Иначе
917             Операция — ++count_arguments
921       Записывает в was_whitespace значение false
923       Выходит из ближайшего цикла или switch — break;
925     Ветка T_COMMA
926       Если (1 == nested_parenthesis_level)
929         Если (argument->empty() || impl::is_whitespace_only(*argument))
932           Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
933             Если (boost::wave::need_variadics(ctx.get_language()))
935               Вызывает argument->push_back(token_type(T_PLACEMARKER, "\xA7", (*next).get_position()))
937               Операция — ++count_arguments
941         Иначе
942           Операция — ++count_arguments
944         Вызывает arguments.push_back(ContainerT())
945         Записывает в argument значение &arguments[arguments.size()-1]
947       Иначе
949         Вызывает argument->push_back(*next)
951       Записывает в was_whitespace значение false
952       Выходит из ближайшего цикла или switch — break;
954     Ветка T_NEWLINE
955       Записывает в seen_newline значение true
957     Ветка T_SPACE
958     Ветка T_SPACE2
959     Ветка T_CCOMMENT
960       Если (!was_whitespace)
961         Вызывает argument->push_back(token_type(T_SPACE, " ", (*next).get_position()))
962       Записывает в was_whitespace значение true
963       Выходит из ближайшего цикла или switch — break;
965     Ветка T_PLACEHOLDER
966       Выходит из ближайшего цикла или switch — break;
968     Ветка default
969       Вызывает argument->push_back(*next)
970       Записывает в was_whitespace значение false
971       Выходит из ближайшего цикла или switch — break;
975 Если (nested_parenthesis_level >= 1)
977   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, improperly_terminated_macro, "missing ')'", main_pos)
979   Возвращает 0
984 Если (0 == parameter_count && 0 == count_arguments)
985   Вызывает BOOST_ASSERT(1 == arguments.size())
986   Вызывает arguments.clear()
988 Возвращает count_arguments
```

<a id="sym-1768601"></a>

## boost::wave::util::macromap::expand_whole_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1001 · function

```
void boost::wave::util::macromap::expand_whole_tokensequence(ContainerT & expanded,IteratorT & first,IteratorT const & last,bool expand_operator_defined,bool expand_operator_has_include)
```

AST · строки 1001–1030

```
1006 Операция — typedef impl::gen_unput_queue_iterator<IteratorT, token_type, ContainerT> gen_type;
1008 Операция — typedef typename gen_type::return_type iterator_type;
1010 Объявляет — ContainerT empty;
1011 Объявляет — iterator_type first_it = gen_type::generate(empty, first);
1012 Объявляет — iterator_type last_it = gen_type::generate(last);
1014 Объявляет — on_exit::assign<IteratorT, iterator_type> on_exit(first, first_it);
1015 Объявляет — ContainerT pending_queue;
1016 Объявляет — bool seen_newline;
1018 Цикл с условием — while (!pending_queue.empty() || first_it != last_it)
1019   Вызывает expanded.push_back( expand_tokensequence_worker( pending_queue, first_it, last_it, seen_newline, expand_operator_defined, expand_operator_has_include, boost::none) )
1029 Вызывает BOOST_ASSERT(pending_queue.empty()/* && unput_queue.empty()*/)
```

<a id="sym-1768602"></a>

## boost::wave::util::macromap::expand_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1042 · function

```
void boost::wave::util::macromap::expand_argument(typename std::vector<ContainerT>::size_type arg,std::vector<ContainerT> & arguments,std::vector<ContainerT> & expanded_args,bool expand_operator_defined,bool expand_operator_has_include,std::vector<bool> & has_expanded_args)
```

AST · строки 1042–1062

```
1048 Если (!has_expanded_args[arg])
1050   Операция — typedef typename std::vector<ContainerT>::value_type::iterator argument_iterator_type;
1053   Объявляет — argument_iterator_type begin_it = arguments[arg].begin();
1054   Объявляет — argument_iterator_type end_it = arguments[arg].end();
1056   Вызывает expand_whole_tokensequence( expanded_args[arg], begin_it, end_it, expand_operator_defined, expand_operator_has_include)
1059   Вызывает impl::remove_placeholders(expanded_args[arg])
1060   Записывает в has_expanded_args[arg] значение true
```

<a id="sym-1768603"></a>

## boost::wave::util::macromap::expand_replacement_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1076 · function

```
void boost::wave::util::macromap::expand_replacement_list(typename macro_definition_type::const_definition_iterator_t cit,typename macro_definition_type::const_definition_iterator_t cend,std::vector<ContainerT> & arguments,bool expand_operator_defined,bool expand_operator_has_include,ContainerT & expanded)
```

AST с фрагментами · строки 1076–1349

```
1083 Объявляет — using namespace boost::wave;
1084 Операция — typedef typename macro_definition_type::const_definition_iterator_t macro_definition_iter_t;
1087 Объявляет — std::vector<ContainerT> expanded_args(arguments.size());
1088 Объявляет — std::vector<bool> has_expanded_args(arguments.size());
1089 Объявляет — bool seen_concat = false;
1090 Объявляет — bool adjacent_concat = false;
1091 Объявляет — bool adjacent_stringize = false;
1093 Цикл — for (;cit != cend; ++cit)
1095   Объявляет — bool use_replaced_arg = true;
1096   Объявляет — token_id base_id = BASE_TOKEN(token_id(*cit));
1098   Если (T_POUND_POUND == base_id)
1100     Записывает в adjacent_concat значение true
1101     Записывает в seen_concat значение true
1103   Иначе
1103     Если (T_POUND == base_id)
1105       Записывает в adjacent_stringize значение true
1107     Иначе
1108       Если (adjacent_stringize || adjacent_concat || T_POUND_POUND == impl::next_token<macro_definition_iter_t> ::peek(cit, cend))
1112         Записывает в use_replaced_arg значение false
1114       Если (adjacent_concat)
1115         Записывает в adjacent_concat значение IS_CATEGORY(*cit, WhiteSpaceTokenType)
1118   Если (IS_CATEGORY((*cit), ParameterTokenType))
1120     Объявляет — typename ContainerT::size_type i;
1121     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1122       Объявляет — bool is_ellipsis = false;
1123       Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1124         Объявляет — bool is_va_opt = false;
1127       Если (IS_EXTCATEGORY((*cit), ExtParameterTokenType))
1128         Вызывает BOOST_ASSERT(boost::wave::need_variadics(ctx.get_language()))
1129         Записывает в i значение token_id(*cit) - T_EXTPARAMETERBASE
1130         Записывает в is_ellipsis значение true
1132       Фрагмент с неоднозначным синтаксисом — else
1133       Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1135         Если (IS_EXTCATEGORY((*cit), OptParameterTokenType))
1136           Вызывает BOOST_ASSERT(boost::wave::need_va_opt(ctx.get_language()))
1137           Записывает в i значение token_id(*cit) - T_OPTPARAMETERBASE
1138           Записывает в is_va_opt значение true
1140         Фрагмент с неоднозначным синтаксисом — else
1144     Записывает в i значение token_id(*cit) - T_PARAMETERBASE
1147     Вызывает BOOST_ASSERT(i <= arguments.size())
1148     Если (use_replaced_arg)
1150       Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1151         Если (is_ellipsis)
1152           Объявляет — position_type const& pos = (*cit).get_position();
1154           Вызывает BOOST_ASSERT(boost::wave::need_variadics(ctx.get_language()))
1157           Цикл — for (typename vector<ContainerT>::size_type arg = i; arg < expanded_args.size(); ++arg)
1160             Вызывает expand_argument( arg, arguments, expanded_args, expand_operator_defined, expand_operator_has_include, has_expanded_args)
1165           Вызывает impl::replace_ellipsis(expanded_args, i, expanded, pos)
1167         Фрагмент с неоднозначным синтаксисом — else
1169         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VA_OPT != 0
1170           Если (is_va_opt)
1171             Объявляет — position_type const &pos = (*cit).get_position();
1173             Вызывает BOOST_ASSERT(boost::wave::need_va_opt(ctx.get_language()))
1176             Цикл — for (typename vector<ContainerT>::size_type arg = i; arg < expanded_args.size(); ++arg)
1179               Вызывает expand_argument( arg, arguments, expanded_args, expand_operator_defined, expand_operator_has_include, has_expanded_args)
1186             Объявляет — typename macro_definition_type::const_definition_iterator_t cstart = cit;
1187             Если (!impl::find_va_opt_args(cit, cend))
1188               Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, improperly_terminated_macro, "missing '(' or ')' in __VA_OPT__", pos)
1195             Объявляет — typename macro_definition_type::const_definition_iterator_t arg_start = cstart;
1196             Операция — ++arg_start
1197             Операция — ++arg_start
1200             Объявляет — token_type macroname(T_IDENTIFIER, "__VA_OPT__", position_type("<built-in>"));
1201             Объявляет — parameter_container_type macroparameters;
1202             Вызывает macroparameters.push_back(token_type(T_ELLIPSIS, "...", position_type("<built-in>")))
1203             Объявляет — definition_container_type macrodefinition;
1205             Объявляет — bool suppress_expand = false;
1208             Объявляет — typename std::vector<ContainerT> va_opt_args(1, ContainerT(arg_start, cit));
1209             Записывает в suppress_expand значение ctx.get_hooks().expanding_function_like_macro( ctx.derived(), macroname, macroparameters, macrodefinition, *cstart, va_opt_args, cstart, cit)
1215             Если (suppress_expand)
1217               Вызывает std::copy(cstart, cit, std::back_inserter(expanded))
1218               Вызывает expanded.push_back(*cit)
1219             Иначе
1220               Объявляет — ContainerT va_expanded;
1221               Если ((i == arguments.size()) || // no variadic argument impl::is_whitespace_only(arguments[i]))
1224                 Вызывает va_expanded.push_back( typename ContainerT::value_type(T_PLACEMARKER, "\xA7", pos))
1226               Иначе
1226                 Если (!impl::is_blank_only(arguments[i]))
1229                   Вызывает expand_replacement_list(arg_start, cit, arguments, expand_operator_defined, expand_operator_has_include, va_expanded)
1235               Вызывает ctx.get_hooks().expanded_macro(ctx.derived(), va_expanded)
1238               Вызывает expanded.splice(expanded.end(), va_expanded)
1242           Фрагмент с неоднозначным синтаксисом — else
1247       Вызывает BOOST_ASSERT(i < arguments.size())
1249       Вызывает expand_argument( i, arguments, expanded_args, expand_operator_defined, expand_operator_has_include, has_expanded_args)
1255       Вызывает BOOST_ASSERT(i < expanded_args.size())
1256       Объявляет — ContainerT const& arg = expanded_args[i];
1258       Вызывает std::copy(arg.begin(), arg.end(), std::inserter(expanded, expanded.end()))
1262     Иначе
1262       Если (adjacent_stringize && !IS_CATEGORY(*cit, WhiteSpaceTokenType))
1265         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A != 0
1266           Если (i >= arguments.size())
1268             Вызывает BOOST_ASSERT(boost::wave::need_cpp2a(ctx.get_language()))
1269             Объявляет — position_type last_valid(arguments.back().back().get_position());
1271             Вызывает expanded.push_back(token_type(T_STRINGLIT, "\"\"", last_valid))
1273           Фрагмент с неоднозначным синтаксисом — else
1277         Вызывает BOOST_ASSERT(i < arguments.size() && !arguments[i].empty())
1279         Объявляет — position_type pos((*arguments[i].begin()).get_position());
1281         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1282           Если (is_ellipsis && boost::wave::need_variadics(ctx.get_language()))
1283             Вызывает impl::trim_sequence_left(arguments[i])
1284             Вызывает impl::trim_sequence_right(arguments.back())
1285             Вызывает expanded.push_back(token_type(T_STRINGLIT, impl::as_stringlit(arguments, i, pos), pos))
1288           Фрагмент с неоднозначным синтаксисом — else
1291         Вызывает impl::trim_sequence(arguments[i])
1292         Вызывает expanded.push_back(token_type(T_STRINGLIT, impl::as_stringlit(arguments[i], pos), pos))
1296         Записывает в adjacent_stringize значение false
1298       Иначе
1300         Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1301           Если (is_ellipsis)
1302             Объявляет — position_type const& pos = (*cit).get_position();
1303             Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A != 0
1304               Если (i < arguments.size())
1308                 Вызывает impl::trim_sequence_left(arguments[i])
1309                 Вызывает impl::trim_sequence_right(arguments.back())
1310                 Вызывает BOOST_ASSERT(boost::wave::need_variadics(ctx.get_language()))
1311                 Вызывает impl::replace_ellipsis(arguments, i, expanded, pos)
1313               Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A != 0
1314                 Объявляет — else if (boost::wave::need_cpp2a(ctx.get_language()))
1315                 Вызывает BOOST_ASSERT(i == arguments.size())
1317                 Вызывает expanded.push_back( typename ContainerT::value_type(T_PLACEMARKER, "\xA7", pos))
1322           Фрагмент с неоднозначным синтаксисом — else
1325         Объявляет — ContainerT& arg = arguments[i];
1327         Вызывает impl::trim_sequence(arg)
1328         Вызывает std::copy(arg.begin(), arg.end(), std::inserter(expanded, expanded.end()))
1333   Иначе
1333     Если (!adjacent_stringize || T_POUND != base_id)
1335       Вызывает expanded.push_back(*cit)
1339 Если (adjacent_stringize)
1341   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_operator, "stringize ('#')", main_pos)
1343   Завершает вызов без значения
1347 Если (seen_concat)
1348   Вызывает concat_tokensequence(expanded)
```

<a id="sym-1768604"></a>

## boost::wave::util::macromap::rescan_replacement_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1362 · function

```
void boost::wave::util::macromap::rescan_replacement_list(token_type const & curr_token,macro_definition_type & macro_def,ContainerT & replacement_list,ContainerT & expanded,bool expand_operator_defined,bool expand_operator_has_include,IteratorT & nfirst,IteratorT const & nlast)
```

AST · строки 1362–1410

```
1369 Если (!replacement_list.empty())
1370   Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1372     Если (boost::wave::need_variadics(ctx.get_language()))
1373       Объявляет — typename ContainerT::iterator end = replacement_list.end();
1374       Объявляет — typename ContainerT::iterator it = replacement_list.begin();
1376       Цикл с условием — while (it != end)
1377         Объявляет — using namespace boost::wave;
1378         Если (T_PLACEMARKER == token_id(*it))
1379           Объявляет — typename ContainerT::iterator placemarker = it;
1381           Операция — ++it
1382           Вызывает replacement_list.erase(placemarker)
1384         Иначе
1385           Операция — ++it
1393   Объявляет — on_exit::reset<bool> on_exit(macro_def.is_available_for_replacement, false);
1394   Объявляет — typename ContainerT::iterator begin_it = replacement_list.begin();
1395   Объявляет — typename ContainerT::iterator end_it = replacement_list.end();
1397   Вызывает expand_whole_tokensequence( expanded, begin_it, end_it, expand_operator_defined, expand_operator_has_include)
1402   Вызывает impl::trim_replacement_list(expanded)
1405 Если (expanded.empty())
1408   Вызывает expanded.push_back(token_type(T_PLACEHOLDER, "_", curr_token.get_position()))
```

<a id="sym-1768605"></a>

## boost::wave::util::macromap::expand_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1424 · function

```
bool boost::wave::util::macromap::expand_macro(ContainerT & expanded,token_type const & curr_token,typename defined_macros_type::iterator it,IteratorT & first,IteratorT const & last,bool & seen_newline,bool expand_operator_defined,bool expand_operator_has_include,boost::optional<position_type> expanding_pos,defined_macros_type * scope,ContainerT * queue_symbol)
```

AST с фрагментами · строки 1424–1659

```
1432 Объявляет — using namespace boost::wave;
1434 Если (0 == scope)
1434   Записывает в scope значение current_macros
1436 Вызывает BOOST_ASSERT(T_IDENTIFIER == token_id(curr_token) || IS_CATEGORY(token_id(curr_token), KeywordTokenType) || IS_EXTCATEGORY(token_id(curr_token), OperatorTokenType|AltExtTokenType) || IS_CATEGORY(token_id(curr_token), BoolLiteralTokenType))
1441 Если (it == scope->end())
1442   Операция — ++first
1445   Если (expand_predefined_macro(curr_token, expanded))
1446     Возвращает false
1449   Если (0 != queue_symbol)
1450     Вызывает expanded.splice(expanded.end(), *queue_symbol)
1452   Иначе
1453     Вызывает expanded.push_back(curr_token)
1455   Возвращает false
1459 Объявляет — macro_definition_type& macro_def = *(*it).second.get();
1461 Вызывает macro_def.replace_parameters(ctx)
1464 Если (!macro_def.is_available_for_replacement)
1467   Если (0 != queue_symbol)
1468     Вызывает queue_symbol->push_back(token_type(T_NONREPLACABLE_IDENTIFIER, curr_token.get_value(), curr_token.get_position()))
1470     Вызывает expanded.splice(expanded.end(), *queue_symbol)
1472   Иначе
1473     Вызывает expanded.push_back(token_type(T_NONREPLACABLE_IDENTIFIER, curr_token.get_value(), curr_token.get_position()))
1476   Операция — ++first
1477   Возвращает false
1481 Объявляет — ContainerT replacement_list;
1483 Если (T_LEFTPAREN == impl::next_token<IteratorT>::peek(first, last))
1485   Вызывает impl::skip_to_token(ctx, first, last, T_LEFTPAREN, seen_newline)
1487   Объявляет — IteratorT seqstart = first;
1488   Объявляет — IteratorT seqend = first;
1490   Если (macro_def.is_functionlike)
1494     Объявляет — std::vector<ContainerT> arguments;
1495     Объявляет — typename std::vector<ContainerT>::size_type count_args = collect_arguments(curr_token, arguments, first, seqend, last, macro_def.macroparameters.size(), seen_newline);
1499     Объявляет — std::size_t parm_count_required = macro_def.macroparameters.size();
1500     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A
1501       Если (boost::wave::need_cpp2a(ctx.get_language()))
1505         Если ((parm_count_required > 0) && (T_ELLIPSIS == token_id(macro_def.macroparameters.back())))
1507           Операция — --parm_count_required
1513     Если (count_args < parm_count_required || arguments.size() < parm_count_required)
1516       Если (count_args != arguments.size())
1518         Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, empty_macroarguments, curr_token.get_value().c_str(), main_pos)
1522       Иначе
1524         Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, too_few_macroarguments, curr_token.get_value().c_str(), main_pos)
1528       Возвращает false
1531     Если (count_args > macro_def.macroparameters.size() || arguments.size() > macro_def.macroparameters.size())
1534       Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1535         Если (!macro_def.has_ellipsis)
1535           Операция — 
1539       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, too_many_macroarguments, curr_token.get_value().c_str(), main_pos)
1542       Возвращает false
1547     Если (ctx.get_hooks().expanding_function_like_macro(ctx.derived(), macro_def.macroname, macro_def.macroparameters, macro_def.macrodefinition, curr_token, arguments, seqstart, seqend))
1557       Вызывает expanded.push_back(curr_token)
1558       Вызывает expanded.push_back(*seqstart)
1559       Записывает в first значение ++seqstart
1560       Возвращает false
1564     Вызывает expand_replacement_list(macro_def.macrodefinition.begin(), macro_def.macrodefinition.end(), arguments, expand_operator_defined, expand_operator_has_include, replacement_list)
1570     Если (!expanding_pos)
1571       Записывает в expanding_pos значение curr_token.get_expand_position()
1572     Вызывает set_expand_positions(replacement_list, *expanding_pos)
1574   Иначе
1576     Если (ctx.get_hooks().expanding_object_like_macro(ctx.derived(), macro_def.macroname, macro_def.macrodefinition, curr_token))
1580       Вызывает expanded.push_back(curr_token)
1581       Возвращает false
1584     Объявляет — bool found = false;
1585     Объявляет — impl::find_concat_operator concat_tag(found);
1587     Вызывает std::remove_copy_if(macro_def.macrodefinition.begin(), macro_def.macrodefinition.end(), std::inserter(replacement_list, replacement_list.end()), concat_tag)
1593     Если (found && !concat_tokensequence(replacement_list))
1594       Возвращает false
1597 Иначе
1599   Если ((*it).second->is_functionlike)
1601     Если (0 != queue_symbol)
1602       Вызывает queue_symbol->push_back(curr_token)
1603       Вызывает expanded.splice(expanded.end(), *queue_symbol)
1605     Иначе
1606       Вызывает expanded.push_back(curr_token)
1608     Операция — ++first
1609     Возвращает false
1611   Иначе
1613     Если (ctx.get_hooks().expanding_object_like_macro(ctx.derived(), macro_def.macroname, macro_def.macrodefinition, curr_token))
1617       Вызывает expanded.push_back(curr_token)
1618       Операция — ++first
1619       Возвращает false
1622     Объявляет — bool found = false;
1623     Объявляет — impl::find_concat_operator concat_tag(found);
1625     Вызывает std::remove_copy_if(macro_def.macrodefinition.begin(), macro_def.macrodefinition.end(), std::inserter(replacement_list, replacement_list.end()), concat_tag)
1631     Если (found && !concat_tokensequence(replacement_list))
1632       Возвращает false
1634     Операция — ++first
1639 Объявляет — ContainerT expanded_list;
1641 Вызывает ctx.get_hooks().expanded_macro(ctx.derived(), replacement_list)
1643 Вызывает rescan_replacement_list( curr_token, macro_def, replacement_list, expanded_list, expand_operator_defined, expand_operator_has_include, first, last)
1648 Вызывает ctx.get_hooks().rescanned_macro(ctx.derived(), expanded_list)
1650 Если (!expanding_pos)
1652   Записывает в expanding_pos значение curr_token.get_expand_position()
1655 Вызывает set_expand_positions(expanded_list, *expanding_pos)
1657 Вызывает expanded.splice(expanded.end(), expanded_list)
1658 Возвращает true
```

<a id="sym-1768606"></a>

## boost::wave::util::macromap::expand_predefined_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1671 · function

```
bool boost::wave::util::macromap::expand_predefined_macro(token_type const & curr_token,ContainerT & expanded)
```

AST · строки 1671–1731

```
1674 Объявляет — using namespace boost::wave;
1676 Объявляет — string_type const& value = curr_token.get_value();
1678 Если ((value != "__LINE__") && (value != "__FILE__") && (value != "__INCLUDE_LEVEL__"))
1679   Возвращает false
1682 Объявляет — token_type deftoken(T_IDENTIFIER, value, position_type("<built-in>"));
1684 Если (ctx.get_hooks().expanding_object_like_macro(ctx.derived(), deftoken, ContainerT(), curr_token))
1688   Вызывает expanded.push_back(curr_token)
1689   Возвращает false
1692 Объявляет — token_type replacement;
1694 Если (value == "__LINE__")
1696   Объявляет — std::string buffer = lexical_cast<std::string>(curr_token.get_expand_position().get_line());
1698   Записывает в replacement значение token_type(T_INTLIT, buffer.c_str(), curr_token.get_position())
1700 Иначе
1700   Если (value == "__FILE__")
1702     Операция — namespace fs = boost::filesystem;
1704     Объявляет — std::string file("\"");
1705     Объявляет — fs::path filename( wave::util::create_path(curr_token.get_expand_position().get_file().c_str()));
1708     Объявляет — using boost::wave::util::impl::escape_lit;
1709     Обновляет file операцией += с escape_lit(wave::util::native_file_string(filename)) + "\""
1710     Записывает в replacement значение token_type(T_STRINGLIT, file.c_str(), curr_token.get_position())
1713   Иначе
1713     Если (value == "__INCLUDE_LEVEL__")
1715       Объявляет — std::string buffer = std::to_string(ctx.get_iteration_depth());
1716       Записывает в replacement значение token_type(T_INTLIT, buffer.c_str(), curr_token.get_position())
1720 Объявляет — ContainerT replacement_list;
1721 Вызывает replacement_list.push_back(replacement)
1723 Вызывает ctx.get_hooks().expanded_macro(ctx.derived(), replacement_list)
1725 Вызывает expanded.push_back(replacement)
1727 Вызывает ctx.get_hooks().rescanned_macro(ctx.derived(), expanded)
1729 Возвращает true
```

<a id="sym-1768607"></a>

## boost::wave::util::macromap::resolve_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1742 · function

```
ContextT::token_type const & boost::wave::util::macromap::resolve_defined(IteratorT & first,IteratorT const & last,ContainerT & pending)
```

AST · строки 1742–1775

```
1745 Объявляет — using namespace boost::wave;
1746 Объявляет — using namespace boost::wave::grammars;
1748 Объявляет — ContainerT result;
1749 Объявляет — IteratorT start = first;
1750 Объявляет — boost::spirit::classic::parse_info<IteratorT> hit = defined_grammar_gen<typename ContextT::lexer_type>:: parse_operator_defined(start, last, result);
1754 Если (!hit.hit)
1755   Объявляет — string_type msg ("defined(): ");
1756   Записывает в msg значение msg + util::impl::as_string<string_type>(first, last)
1757   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_expression, msg.c_str(), main_pos)
1761   Вызывает pending.push_back(token_type(T_INTLIT, "0", main_pos))
1763 Иначе
1764   Вызывает impl::assign_iterator<IteratorT>::do_(first, hit.stop)
1767   Вызывает pending.push_back(token_type(T_INTLIT, is_defined(result.begin(), result.end()) ? "1" : "0", main_pos))
1772 Объявляет — on_exit::pop_front<definition_container_type> pop_front_token(pending);
1774 Возвращает act_token = pending.front()
```

<a id="sym-1768608"></a>

## boost::wave::util::macromap::resolve_has_include

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1787 · function

```
ContextT::token_type const & boost::wave::util::macromap::resolve_has_include(IteratorT & first,IteratorT const & last,ContainerT & pending)
```

AST · строки 1787–1825

```
1790 Объявляет — using namespace boost::wave;
1791 Объявляет — using namespace boost::wave::grammars;
1793 Объявляет — ContainerT result;
1794 Объявляет — bool is_quoted_filename;
1795 Объявляет — bool is_system;
1796 Объявляет — IteratorT start = first;
1798 Объявляет — boost::spirit::classic::parse_info<IteratorT> hit = has_include_grammar_gen<typename ContextT::lexer_type>:: parse_operator_has_include(start, last, result, is_quoted_filename, is_system);
1802 Если (!hit.hit)
1803   Объявляет — string_type msg ("__has_include(): ");
1804   Записывает в msg значение msg + util::impl::as_string<string_type>(first, last)
1805   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_expression, msg.c_str(), main_pos)
1809   Вызывает pending.push_back(token_type(T_INTLIT, "0", main_pos))
1811 Иначе
1812   Вызывает impl::assign_iterator<IteratorT>::do_(first, hit.stop)
1815   Вызывает pending.push_back( token_type(T_INTLIT, has_include(result.begin(), result.end(), is_quoted_filename, is_system) ? "1" : "0", main_pos))
1822 Объявляет — on_exit::pop_front<definition_container_type> pop_front_token(pending);
1824 Возвращает act_token = pending.front()
```

<a id="sym-1768609"></a>

## boost::wave::util::macromap::resolve_operator_pragma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1842 · function

```
bool boost::wave::util::macromap::resolve_operator_pragma(IteratorT & first,IteratorT const & last,ContainerT & pending,bool & seen_newline)
```

AST · строки 1842–1950

```
1846 Объявляет — token_type pragma_token = *first;
1848 Если (!impl::skip_to_token(ctx, first, last, T_LEFTPAREN, seen_newline))
1850   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_expression, "operator _Pragma()", pragma_token.get_position())
1852   Возвращает false
1855 Объявляет — std::vector<ContainerT> arguments;
1856 Объявляет — IteratorT endparen = first;
1857 Объявляет — typename std::vector<ContainerT>::size_type count_args = collect_arguments (pragma_token, arguments, first, endparen, last, 1, seen_newline);
1862 Если (pragma_token.get_position().get_file().empty())
1863   Вызывает pragma_token.set_position(act_token.get_position())
1865 Если (count_args < 1 || arguments.size() < 1)
1867   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, too_few_macroarguments, pragma_token.get_value().c_str(), pragma_token.get_position())
1869   Возвращает false
1871 Если (count_args > 1 || arguments.size() > 1)
1873   Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, too_many_macroarguments, pragma_token.get_value().c_str(), pragma_token.get_position())
1875   Возвращает false
1879 Операция — typedef typename std::vector<ContainerT>::value_type::iterator argument_iterator_type;
1882 Объявляет — ContainerT expanded;
1883 Объявляет — argument_iterator_type begin_it = arguments[0].begin();
1884 Объявляет — argument_iterator_type end_it = arguments[0].end();
1885 Вызывает expand_whole_tokensequence(expanded, begin_it, end_it, false, false)
1888 Операция — typedef typename token_type::string_type string_type;
1890 Объявляет — string_type pragma_cmd;
1891 Объявляет — typename ContainerT::const_iterator end_exp = expanded.end();
1892 Цикл — for (typename ContainerT::const_iterator it_exp = expanded.begin(); it_exp != end_exp; ++it_exp)
1895   Если (T_EOF == token_id(*it_exp))
1896     Выходит из ближайшего цикла или switch — break;
1897   Если (IS_CATEGORY(*it_exp, WhiteSpaceTokenType))
1898     Переходит к следующей итерации — continue;
1900   Если (T_STRINGLIT != token_id(*it_exp))
1902     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_pragma_option, "_Pragma", pragma_token.get_position())
1905     Возвращает false
1907   Если (pragma_cmd.size() > 0)
1911     Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_pragma_option, "_Pragma", pragma_token.get_position())
1914     Возвращает false
1918   Объявляет — string_type token_str = (*it_exp).get_value();
1919   Обновляет pragma_cmd операцией += с token_str.substr(1, token_str.size() - 2)
1921 Объявляет — string_type pragma_cmd_unesc = impl::unescape_lit(pragma_cmd);
1924 Операция — typedef typename ContextT::lexer_type lexer_type;
1926 Объявляет — ContainerT pragma;
1927 Объявляет — std::string pragma_cmd_str(pragma_cmd_unesc.c_str());
1928 Объявляет — lexer_type it = lexer_type(pragma_cmd_str.begin(), pragma_cmd_str.end(), pragma_token.get_position(), ctx.get_language());
1930 Объявляет — lexer_type end = lexer_type();
1931 Цикл — for (/**/; it != end; ++it)
1932   Вызывает pragma.push_back(*it)
1936 Если (interpret_pragma(ctx, pragma_token, pragma.begin(), pragma.end(), pending))
1939   Возвращает true
1943 Вызывает pending.push_front(token_type(T_SPACE, " ", pragma_token.get_position()))
1944 Вызывает pending.push_front(token_type(T_RIGHTPAREN, ")", pragma_token.get_position()))
1945 Вызывает pending.push_front(token_type(T_STRINGLIT, string_type("\"") + pragma_cmd + "\"", pragma_token.get_position()))
1947 Вызывает pending.push_front(token_type(T_LEFTPAREN, "(", pragma_token.get_position()))
1948 Вызывает pending.push_front(pragma_token)
1949 Возвращает false
```

<a id="sym-1768610"></a>

## boost::wave::util::macromap::is_valid_concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 1963 · function

```
bool boost::wave::util::macromap::is_valid_concat(string_type new_value,position_type const & pos,ContainerT & rescanned)
```

AST · строки 1963–1994

```
1967 Операция — typedef typename ContextT::lexer_type lexer_type;
1969 Объявляет — std::string value_to_test(new_value.c_str());
1971 Объявляет — boost::wave::language_support lang = boost::wave::enable_prefer_pp_numbers(ctx.get_language());
1973 Записывает в lang значение boost::wave::enable_single_line(lang)
1975 Объявляет — lexer_type it = lexer_type(value_to_test.begin(), value_to_test.end(), pos, lang);
1977 Объявляет — lexer_type end = lexer_type();
1978 Цикл — for (/**/; it != end && T_EOF != token_id(*it); ++it)
1982   Если (!is_pp_token(*it))
1983     Возвращает false
1984   Вызывает rescanned.push_back(*it)
1987 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
1988   Если (boost::wave::need_variadics(ctx.get_language()))
1989     Возвращает true
1993 Возвращает 1 == rescanned.size()
```

<a id="sym-1768611"></a>

## boost::wave::util::macromap::set_expand_positions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2004 · function

```
void boost::wave::util::macromap::set_expand_positions(ContainerT & tokens,position_type pos)
```

AST · строки 2004–2013

```
2006 Объявляет — typename ContainerT::iterator ex_end = tokens.end();
2007 Цикл — for (typename ContainerT::iterator it = tokens.begin(); it != ex_end; ++it)
2010   Если (token_id(*it) == T_IDENTIFIER)
2011     Вызывает it->set_expand_position(pos)
```

<a id="sym-1768612"></a>

## boost::wave::util::report_invalid_concatenation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2022 · function

```
void boost::wave::util::report_invalid_concatenation(Context & ctx,typename Context::token_type const & prev,typename Context::token_type const & next,typename Context::position_type const & main_pos)
```

AST · строки 2022–2035

```
2027 Объявляет — typename Context::string_type error_string("\"");
2029 Обновляет error_string операцией += с prev.get_value()
2030 Обновляет error_string операцией += с "\" and \""
2031 Обновляет error_string операцией += с next.get_value()
2032 Обновляет error_string операцией += с "\""
2033 Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, invalid_concat, error_string.c_str(), main_pos)
```

<a id="sym-1768613"></a>

## boost::wave::util::macromap::concat_tokensequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2040 · function

```
bool boost::wave::util::macromap::concat_tokensequence(ContainerT & expanded)
```

AST с фрагментами · строки 2040–2156

```
2042 Объявляет — using namespace boost::wave;
2043 Операция — typedef typename ContainerT::iterator iterator_type;
2045 Объявляет — iterator_type end = expanded.end();
2046 Объявляет — iterator_type prev = end;
2047 Цикл — for (iterator_type it = expanded.begin(); it != end; /**/)
2049   Если (T_POUND_POUND == BASE_TOKEN(token_id(*it)))
2050     Объявляет — iterator_type next = it;
2052     Операция — ++next
2053     Если (prev == end || next == end)
2055       Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_operator, "concat ('##')", main_pos)
2057       Возвращает false
2062     Цикл с условием — while (IS_CATEGORY(*next, WhiteSpaceTokenType))
2063       Операция — ++next
2064       Если (next == end)
2066         Вызывает BOOST_WAVE_THROW_CTX(ctx, preprocess_exception, ill_formed_operator, "concat ('##')", main_pos)
2068         Возвращает false
2072     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
2073       Если (boost::wave::need_variadics(ctx.get_language()))
2074         Если (T_PLACEMARKER == token_id(*next))
2076           Объявляет — iterator_type first_to_delete = prev;
2078           Вызывает expanded.erase(++first_to_delete, ++next)
2079           Записывает в it значение next
2080           Переходит к следующей итерации — continue;
2082         Иначе
2082           Если (T_PLACEMARKER == token_id(*prev))
2084             Объявляет — iterator_type first_to_delete = prev;
2086             Записывает в *prev значение *next
2087             Вызывает expanded.erase(++first_to_delete, ++next)
2088             Записывает в it значение next
2089             Переходит к следующей итерации — continue;
2096     Объявляет — string_type concat_result;
2097     Объявляет — ContainerT rescanned;
2099     Записывает в concat_result значение ((*prev).get_value() + (*next).get_value())
2102     Если (!is_valid_concat(concat_result, (*prev).get_position(), rescanned) && !IS_CATEGORY(*prev, WhiteSpaceTokenType) && !IS_CATEGORY(*next, WhiteSpaceTokenType))
2107       Вызывает report_invalid_concatenation(ctx, *prev, *next, main_pos)
2108       Возвращает false
2111     Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
2112       Если (boost::wave::need_variadics(ctx.get_language()))
2114         Вызывает expanded.erase(prev, ++next)
2119         Если (expanded.empty())
2120           Записывает в end значение next = expanded.end()
2124         Вызывает expanded.splice(next, rescanned)
2127         Записывает в prev значение next
2128         Если (next != expanded.end())
2129           Операция — --prev
2131       Фрагмент с неоднозначным синтаксисом — else
2136     Вызывает (*prev).set_value(concat_result)
2137     Если (T_NONREPLACABLE_IDENTIFIER == token_id(*prev))
2138       Вызывает (*prev).set_token_id(T_IDENTIFIER)
2141     Объявляет — iterator_type first_to_delete = prev;
2143     Вызывает expanded.erase(++first_to_delete, ++next)
2145     Записывает в it значение next
2146     Переходит к следующей итерации — continue;
2150   Если (!IS_CATEGORY(*it, WhiteSpaceTokenType))
2151     Записывает в prev значение it
2153   Операция — ++it
2155 Возвращает true
```

<a id="sym-1768614"></a>

## boost::wave::util::macromap::predefine_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2165 · function

```
void boost::wave::util::macromap::predefine_macro(defined_macros_type * scope,string_type const & name,token_type const & t)
```

AST · строки 2165–2174

```
2168 Объявляет — definition_container_type macrodefinition;
2169 Объявляет — std::vector<token_type> param;
2171 Вызывает macrodefinition.push_back(t)
2172 Вызывает add_macro(token_type(T_IDENTIFIER, name, t.get_position()), false, param, macrodefinition, true, scope)
```

<a id="sym-1768615"></a>

## boost::wave::util::macromap::init_predefined_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2183 · function

```
void boost::wave::util::macromap::init_predefined_macros(char const * fname,defined_macros_type * scope,bool at_global_scope)
```

AST с фрагментами · строки 2183–2270

```
2187 Объявляет — defined_macros_type* current_scope = scope ? scope : current_macros;
2190 Объявляет — position_type pos("<built-in>");
2192 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
2193   Если (boost::wave::need_c99(ctx.get_language()))
2195     Цикл — for (int i = 0; 0 != predef.static_data_c99(i).name; ++i)
2196       Объявляет — predefined_macros::static_macros const& m = predef.static_data_c99(i);
2197       Вызывает predefine_macro(current_scope, m.name, token_type(m.token_id, m.value, pos))
2201   Фрагмент с неоднозначным синтаксисом — else
2204 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP0X != 0
2205   Если (boost::wave::need_cpp0x(ctx.get_language()))
2207     Цикл — for (int i = 0; 0 != predef.static_data_cpp0x(i).name; ++i)
2208       Объявляет — predefined_macros::static_macros const& m = predef.static_data_cpp0x(i);
2209       Вызывает predefine_macro(current_scope, m.name, token_type(m.token_id, m.value, pos))
2213   Фрагмент с неоднозначным синтаксисом — else
2215 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_CPP2A != 0
2216   Если (boost::wave::need_cpp2a(ctx.get_language()))
2218     Цикл — for (int i = 0; 0 != predef.static_data_cpp2a(i).name; ++i)
2219       Объявляет — predefined_macros::static_macros const& m = predef.static_data_cpp2a(i);
2220       Вызывает predefine_macro(current_scope, m.name, token_type(m.token_id, m.value, pos))
2224   Фрагмент с неоднозначным синтаксисом — else
2228 Цикл — for (int i = 0; 0 != predef.static_data_cpp(i).name; ++i)
2229   Объявляет — predefined_macros::static_macros const& m = predef.static_data_cpp(i);
2230   Вызывает predefine_macro(current_scope, m.name, token_type(m.token_id, m.value, pos))
2234 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_VARIADICS_PLACEMARKERS != 0
2236   Если (boost::wave::need_variadics(ctx.get_language()))
2237     Вызывает predefine_macro(current_scope, "__WAVE_HAS_VARIADICS__", token_type(T_INTLIT, "1", pos))
2245 Операция — namespace fs = boost::filesystem;
2246 Если (string_type(fname) != "<Unknown>")
2247   Объявляет — fs::path filename(create_path(fname));
2249   Объявляет — using boost::wave::util::impl::escape_lit;
2250   Вызывает predefine_macro(current_scope, "__BASE_FILE__", token_type(T_STRINGLIT, string_type("\"") + escape_lit(native_file_string(filename)).c_str() + "\"", pos))
2253   Записывает в base_name значение fname
2255 Иначе
2255   Если (!base_name.empty())
2256     Объявляет — fs::path filename(create_path(base_name.c_str()));
2258     Объявляет — using boost::wave::util::impl::escape_lit;
2259     Вызывает predefine_macro(current_scope, "__BASE_FILE__", token_type(T_STRINGLIT, string_type("\"") + escape_lit(native_file_string(filename)).c_str() + "\"", pos))
2265 Цикл — for (int j = 0; 0 != predef.dynamic_data(j).name; ++j)
2266   Объявляет — predefined_macros::dynamic_macros const& m = predef.dynamic_data(j);
2267   Вызывает predefine_macro(current_scope, m.name, token_type(m.token_id, (predef.* m.generator)(), pos))
```

<a id="sym-1768616"></a>

## boost::wave::util::macromap::reset_macromap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2279 · function

```
void boost::wave::util::macromap::reset_macromap()
```

AST · строки 2279–2284

```
2281 Вызывает current_macros->clear()
2282 Вызывает predef.reset()
2283 Записывает в act_token значение token_type()
```

<a id="sym-1768617"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap.hpp, строка 2298 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(unsigned int,value=version::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768618"></a>

## boost::wave::util::predefined_macros::dynamic_macros::string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 62 · prototype

```
boost::wave::util::predefined_macros::dynamic_macros::string_type(predefined_macros::* generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768619"></a>

## boost::wave::util::predefined_macros::strconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 72 · function

```
string_type boost::wave::util::predefined_macros::strconv(std::string const & ss)
```

AST · строки 72–75

```
74 Возвращает string_type(ss.c_str())
```

<a id="sym-1768620"></a>

## boost::wave::util::predefined_macros::reset_datestr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 78 · function

```
void boost::wave::util::predefined_macros::reset_datestr()
```

AST · строки 78–101

```
80 Объявляет — static const char *const monthnames[] = { "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" };
86 Объявляет — using namespace std;
88 Объявляет — time_t tt = time(0);
89 Объявляет — struct tm *tb = 0;
91 Если (tt != (time_t)-1)
92   Записывает в tb значение localtime (&tt)
93   Записывает в datestr_ значение strconv((boost::format("\"%s %2d %4d\"") % monthnames[tb->tm_mon] % tb->tm_mday % (tb->tm_year + 1900)).str())
98 Иначе
99   Записывает в datestr_ значение "\"??? ?? ????\""
```

<a id="sym-1768621"></a>

## boost::wave::util::predefined_macros::reset_timestr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 103 · function

```
void boost::wave::util::predefined_macros::reset_timestr()
```

AST · строки 103–121

```
106 Объявляет — using namespace std;
108 Объявляет — time_t tt = time(0);
109 Объявляет — struct tm *tb = 0;
111 Если (tt != (time_t)-1)
112   Записывает в tb значение localtime (&tt)
113   Записывает в timestr_ значение strconv((boost::format("\"%02d:%02d:%02d\"") % tb->tm_hour % tb->tm_min % tb->tm_sec).str())
118 Иначе
119   Записывает в timestr_ значение "\"??:??:??\""
```

<a id="sym-1768622"></a>

## boost::wave::util::predefined_macros::reset_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 123 · function

```
void boost::wave::util::predefined_macros::reset_version()
```

AST · строки 123–145

```
126 Объявляет — using namespace std;
130 Объявляет — tm first_day;
132 Объявляет — using namespace std;
133 Вызывает memset (&first_day, 0, sizeof(tm))
134 Записывает в first_day.tm_mon значение 11
135 Записывает в first_day.tm_mday значение 13
136 Записывает в first_day.tm_year значение 101
138 Объявляет — long seconds = long(difftime(compilation_time_.get_time(), mktime(&first_day)));
140 Записывает в version_ значение strconv((boost::format("0x%02d%1d%1d%04ld") % BOOST_WAVE_VERSION_MAJOR % BOOST_WAVE_VERSION_MINOR % BOOST_WAVE_VERSION_SUBMINOR % (seconds/(3600*24))).str())
```

<a id="sym-1768623"></a>

## boost::wave::util::predefined_macros::reset_versionstr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 147 · function

```
void boost::wave::util::predefined_macros::reset_versionstr()
```

AST · строки 147–170

```
150 Объявляет — using namespace std;
154 Объявляет — tm first_day;
156 Вызывает memset (&first_day, 0, sizeof(tm))
157 Записывает в first_day.tm_mon значение 11
158 Записывает в first_day.tm_mday значение 13
159 Записывает в first_day.tm_year значение 101
161 Объявляет — long seconds = long(difftime(compilation_time_.get_time(), mktime(&first_day)));
163 Записывает в versionstr_ значение strconv((boost::format("\"%d.%d.%d.%ld [%s/%s]\"") % BOOST_WAVE_VERSION_MAJOR % BOOST_WAVE_VERSION_MINOR % BOOST_WAVE_VERSION_SUBMINOR % (seconds/(3600*24)) % BOOST_PLATFORM % BOOST_COMPILER).str())
```

<a id="sym-1768624"></a>

## boost::wave::util::predefined_macros::get_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 173 · function

```
string_type boost::wave::util::predefined_macros::get_date() const
```

AST · строки 173–173

```
173 Возвращает datestr_
```

<a id="sym-1768625"></a>

## boost::wave::util::predefined_macros::get_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 174 · function

```
string_type boost::wave::util::predefined_macros::get_time() const
```

AST · строки 174–174

```
174 Возвращает timestr_
```

<a id="sym-1768626"></a>

## boost::wave::util::predefined_macros::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 177 · function

```
string_type boost::wave::util::predefined_macros::get_version() const
```

AST · строки 177–183

```
179 Возвращает strconv((boost::format("0x%02d%1d%1d") % BOOST_WAVE_VERSION_MAJOR % BOOST_WAVE_VERSION_MINOR % BOOST_WAVE_VERSION_SUBMINOR).str())
```

<a id="sym-1768627"></a>

## boost::wave::util::predefined_macros::get_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 186 · function

```
string_type boost::wave::util::predefined_macros::get_config() const
```

AST · строки 186–189

```
188 Возвращает strconv((boost::format("0x%08x") % BOOST_WAVE_CONFIG).str())
```

<a id="sym-1768628"></a>

## boost::wave::util::predefined_macros::predefined_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 192 · function

```
boost::wave::util::predefined_macros::predefined_macros()
```

AST · строки 192–198

```
193 Инициализирует — : compilation_time_(__DATE__ " " __TIME__)
195 Вызывает reset()
196 Вызывает reset_version()
197 Вызывает reset_versionstr()
```

<a id="sym-1768629"></a>

## boost::wave::util::predefined_macros::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 200 · function

```
void boost::wave::util::predefined_macros::reset()
```

AST · строки 200–204

```
202 Вызывает reset_datestr()
203 Вызывает reset_timestr()
```

<a id="sym-1768630"></a>

## boost::wave::util::predefined_macros::get_fullversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 207 · function

```
string_type boost::wave::util::predefined_macros::get_fullversion() const
```

AST · строки 207–207

```
207 Возвращает version_
```

<a id="sym-1768631"></a>

## boost::wave::util::predefined_macros::get_versionstr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 210 · function

```
string_type boost::wave::util::predefined_macros::get_versionstr() const
```

AST · строки 210–210

```
210 Возвращает versionstr_
```

<a id="sym-1768632"></a>

## boost::wave::util::predefined_macros::static_data_cpp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 213 · function

```
static_macros const & boost::wave::util::predefined_macros::static_data_cpp(std::size_t i) const
```

Границы Ctags · строки 213–222

```
215 Объявляет — static static_macros data[] = { { "__STDC__", T_INTLIT, "1" }, { "__cplusplus", T_INTLIT, "199711L" }, { 0, T_EOF, 0 } };
220 Вызывает BOOST_ASSERT(i < sizeof(data)/sizeof(data[0]))
221 Возвращает data[i]
```

<a id="sym-1768633"></a>

## boost::wave::util::predefined_macros::static_data_cpp0x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 226 · function

```
static_macros const & boost::wave::util::predefined_macros::static_data_cpp0x(std::size_t i) const
```

Границы Ctags · строки 226–238

```
228 Объявляет — static static_macros data[] = { { "__STDC__", T_INTLIT, "1" }, { "__cplusplus", T_INTLIT, "201103L" }, { "__STDC_VERSION__", T_INTLIT, "199901L" }, { "__STDC_HOSTED__", T_INTLIT, "0" }, { "__WAVE_HAS_VARIADICS__", T_INTLIT, "1" }, { 0, T_EOF, 0 } };
236 Вызывает BOOST_ASSERT(i < sizeof(data)/sizeof(data[0]))
237 Возвращает data[i]
```

<a id="sym-1768634"></a>

## boost::wave::util::predefined_macros::static_data_cpp2a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 243 · function

```
static_macros const & boost::wave::util::predefined_macros::static_data_cpp2a(std::size_t i) const
```

Границы Ctags · строки 243–255

```
245 Объявляет — static static_macros data[] = { { "__STDC__", T_INTLIT, "1" }, { "__cplusplus", T_INTLIT, "202002L" }, { "__STDC_VERSION__", T_INTLIT, "199901L" }, { "__STDC_HOSTED__", T_INTLIT, "0" }, { "__WAVE_HAS_VARIADICS__", T_INTLIT, "1" }, { 0, T_EOF, 0 } };
253 Вызывает BOOST_ASSERT(i < sizeof(data)/sizeof(data[0]))
254 Возвращает data[i]
```

<a id="sym-1768635"></a>

## boost::wave::util::predefined_macros::static_data_c99

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 260 · function

```
static_macros const & boost::wave::util::predefined_macros::static_data_c99(std::size_t i) const
```

Границы Ctags · строки 260–271

```
262 Объявляет — static static_macros data[] = { { "__STDC__", T_INTLIT, "1" }, { "__STDC_VERSION__", T_INTLIT, "199901L" }, { "__STDC_HOSTED__", T_INTLIT, "0" }, { "__WAVE_HAS_VARIADICS__", T_INTLIT, "1" }, { 0, T_EOF, 0 } };
269 Вызывает BOOST_ASSERT(i < sizeof(data)/sizeof(data[0]))
270 Возвращает data[i]
```

<a id="sym-1768636"></a>

## boost::wave::util::predefined_macros::dynamic_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_predef.hpp, строка 274 · function

```
dynamic_macros const & boost::wave::util::predefined_macros::dynamic_data(std::size_t i) const
```

Границы Ctags · строки 274–290

```
276 Объявляет — static dynamic_macros data[] = { { "__DATE__", T_STRINGLIT, &predefined_macros::get_date }, { "__TIME__", T_STRINGLIT, &predefined_macros::get_time }, { "__SPIRIT_PP__", T_INTLIT, &predefined_macros::get_version }, { "__SPIRIT_PP_VERSION__", T_INTLIT, &predefined_macros::get_fullversion }, { "__SPIRIT_PP_VERSION_STR__", T_STRINGLIT, &predefined_macros::get_versionstr }, { "__WAVE__", T_INTLIT, &predefined_macros::get_version }, { "__WAVE_VERSION__", T_INTLIT, &predefined_macros::get_fullversion }, { "__WAVE_VERSION_STR__", T_STRINGLIT, &predefined_macros::get_versionstr }, { "__WAVE_CONFIG__", T_INTLIT, &predefined_macros::get_config }, { 0, T_EOF, 0 } };
288 Вызывает BOOST_ASSERT(i < sizeof(data)/sizeof(data[0]))
289 Возвращает data[i]
```

<a id="sym-1768637"></a>

## boost::wave::util::on_exit::pop_front::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 51 · function

```
boost::wave::util::on_exit::pop_front::pop_front(ContainerT & list_)
```

AST · строки 51–51

```
51 Инициализирует — : list(list_)
51 Пустое тело функции.
```

<a id="sym-1768638"></a>

## boost::wave::util::on_exit::pop_front::~pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 52 · function

```
boost::wave::util::on_exit::pop_front::~pop_front()
```

Передаёт управление list.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает list.pop_front()
```

<a id="sym-1768639"></a>

## boost::wave::util::on_exit::splice_pop_front::splice_pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 67 · function

```
boost::wave::util::on_exit::splice_pop_front::splice_pop_front(ContainerT & list_,ContainerT & queue)
```

AST · строки 67–71

```
68 Инициализирует — : list(list_)
70 Вызывает list.splice(list.end(), queue)
```

<a id="sym-1768640"></a>

## boost::wave::util::on_exit::splice_pop_front::~splice_pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 72 · function

```
boost::wave::util::on_exit::splice_pop_front::~splice_pop_front()
```

Передаёт управление list.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает list.pop_front()
```

<a id="sym-1768641"></a>

## boost::wave::util::on_exit::reset::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 86 · function

```
boost::wave::util::on_exit::reset::reset(TypeT & target_value_,TypeT new_value)
```

AST · строки 86–90

```
87 Инициализирует — : target_value(target_value_), old_value(target_value_)
89 Записывает в target_value_ значение new_value
```

<a id="sym-1768642"></a>

## boost::wave::util::on_exit::reset::~reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 91 · function

```
boost::wave::util::on_exit::reset::~reset()
```

Выполняет присваивание target_value из old_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в target_value значение old_value
```

<a id="sym-1768643"></a>

## boost::wave::util::on_exit::assign::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 107 · function

```
boost::wave::util::on_exit::assign::assign(IteratorT & it_,UnputIteratorT const & uit_)
```

AST · строки 107–108

```
108 Инициализирует — : it(it_), uit(uit_)
108 Пустое тело функции.
```

<a id="sym-1768644"></a>

## boost::wave::util::on_exit::assign::~assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 109 · function

```
boost::wave::util::on_exit::assign::~assign()
```

AST · строки 109–109

```
109 Записывает в it значение uit.base()
```

<a id="sym-1768645"></a>

## boost::wave::util::on_exit::assign::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 119 · function

```
boost::wave::util::on_exit::assign::assign(IteratorT & it_,IteratorT const & uit_)
```

AST · строки 119–120

```
120 Инициализирует — : it(it_), uit(uit_)
120 Пустое тело функции.
```

<a id="sym-1768646"></a>

## boost::wave::util::on_exit::assign::~assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 121 · function

```
boost::wave::util::on_exit::assign::~assign()
```

Выполняет присваивание it из uit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в it значение uit
```

<a id="sym-1768647"></a>

## boost::wave::util::impl::is_special_macroname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 141 · function

```
bool boost::wave::util::impl::is_special_macroname(ContextT const & ctx,StringT const & name)
```

AST · строки 141–167

```
143 Если (name.size() < 7)
144   Возвращает false
146 Если ("defined" == name)
147   Возвращает true
149 Ветка препроцессора — #if BOOST_WAVE_SUPPORT_HAS_INCLUDE != 0
150   Если (boost::wave::need_has_include(ctx.get_language()) && ("__has_include" == name))
152     Возвращает true
155 Если ('_' == name[0] && '_' == name[1])
156   Объявляет — StringT str = name.substr(2);
158   Если (str == "cplusplus" || str == "STDC__" || str == "TIME__" || str == "DATE__" || str == "LINE__" || str == "FILE__" || str == "INCLUDE_LEVEL__")
163     Возвращает true
166 Возвращает false
```

<a id="sym-1768648"></a>

## boost::wave::util::impl::token_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 177 · function

```
bool boost::wave::util::impl::token_equals(TokenT const & left,TokenT const & right)
```

AST · строки 177–198

```
179 Объявляет — using namespace boost::wave;
181 Если (IS_CATEGORY(left, ParameterTokenType))
184   Объявляет — token_id id = token_id(right);
186   Возвращает (T_IDENTIFIER == id || IS_CATEGORY(id, KeywordTokenType) || IS_EXTCATEGORY(id, OperatorTokenType|AltExtTokenType) || IS_CATEGORY(id, BoolLiteralTokenType)) && left.get_value() == right.get_value()
194 Возвращает token_id(left) == token_id(right) && ( IS_CATEGORY(left, WhiteSpaceTokenType) || left.get_value() == right.get_value() )
```

<a id="sym-1768649"></a>

## boost::wave::util::impl::definition_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 207 · function

```
bool boost::wave::util::impl::definition_equals(ContainerT const & definition,ContainerT const & new_definition)
```

AST · строки 207–243

```
210 Операция — typedef typename ContainerT::const_iterator const_iterator_type;
212 Объявляет — const_iterator_type first1 = definition.begin();
213 Объявляет — const_iterator_type last1 = definition.end();
214 Объявляет — const_iterator_type first2 = new_definition.begin();
215 Объявляет — const_iterator_type last2 = new_definition.end();
217 Цикл с условием — while (first1 != last1 && first2 != last2 && token_equals(*first1, *first2))
220   Объявляет — token_id id1 = next_token<const_iterator_type>::peek(first1, last1, false);
221   Объявляет — token_id id2 = next_token<const_iterator_type>::peek(first2, last2, false);
223   Если (IS_CATEGORY(id1, WhiteSpaceTokenType) && IS_CATEGORY(id2, WhiteSpaceTokenType))
228     Вызывает skip_whitespace(first1, last1)
229     Вызывает skip_whitespace(first2, last2)
231   Иначе
231     Если (!IS_CATEGORY(id1, WhiteSpaceTokenType) && !IS_CATEGORY(id2, WhiteSpaceTokenType))
234       Операция — ++first1
235       Операция — ++first2
237     Иначе
239       Выходит из ближайшего цикла или switch — break;
242 Возвращает (first1 == last1 && first2 == last2) ? true : false
```

<a id="sym-1768650"></a>

## boost::wave::util::impl::parameters_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 252 · function

```
bool boost::wave::util::impl::parameters_equal(ContainerT const & parameters,ContainerT const & new_parameters)
```

AST · строки 252–276

```
254 Если (parameters.size() != new_parameters.size())
255   Возвращает false
257 Операция — typedef typename ContainerT::const_iterator const_iterator_type;
259 Объявляет — const_iterator_type first1 = parameters.begin();
260 Объявляет — const_iterator_type last1 = parameters.end();
261 Объявляет — const_iterator_type first2 = new_parameters.begin();
262 Объявляет — const_iterator_type last2 = new_parameters.end();
264 Цикл с условием — while (first1 != last1 && first2 != last2)
266   Объявляет — using namespace boost::wave;
267   Если (token_id(*first1) != token_id(*first2) || (*first1).get_value() != (*first2).get_value())
270     Выходит из ближайшего цикла или switch — break;
272   Операция — ++first1
273   Операция — ++first2
275 Возвращает (first1 == last1 && first2 == last2) ? true : false
```

<a id="sym-1768651"></a>

## boost::wave::util::impl::trim_replacement_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 285 · function

```
void boost::wave::util::impl::trim_replacement_list(ContainerT & replacement_list)
```

AST · строки 285–332

```
287 Объявляет — using namespace boost::wave;
290 Если (replacement_list.size() > 0)
291   Объявляет — typename ContainerT::iterator end = replacement_list.end();
292   Объявляет — typename ContainerT::iterator it = replacement_list.begin();
294   Цикл с условием — while (it != end && IS_CATEGORY(*it, WhiteSpaceTokenType))
295     Объявляет — token_id id(*it);
296     Если (T_PLACEHOLDER != id && T_PLACEMARKER != id)
297       Объявляет — typename ContainerT::iterator next = it;
298       Операция — ++next
299       Вызывает replacement_list.erase(it)
300       Записывает в it значение next
302     Иначе
303       Операция — ++it
309 Если (replacement_list.size() > 0)
310   Объявляет — typename ContainerT::reverse_iterator rend = replacement_list.rend();
311   Объявляет — typename ContainerT::reverse_iterator rit = replacement_list.rbegin();
313   Цикл с условием — while (rit != rend && IS_CATEGORY(*rit, WhiteSpaceTokenType))
314     Операция — ++rit
316   Объявляет — typename ContainerT::iterator end = replacement_list.end();
317   Объявляет — typename ContainerT::iterator it = rit.base();
319   Цикл с условием — while (it != end && IS_CATEGORY(*it, WhiteSpaceTokenType))
320     Объявляет — token_id id(*it);
321     Если (T_PLACEHOLDER != id && T_PLACEMARKER != id)
322       Объявляет — typename ContainerT::iterator next = it;
323       Операция — ++next
324       Вызывает replacement_list.erase(it)
325       Записывает в it значение next
327     Иначе
328       Операция — ++it
```

<a id="sym-1768652"></a>

## boost::wave::util::impl::is_whitespace_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 341 · function

```
bool boost::wave::util::impl::is_whitespace_only(ContainerT const & argument)
```

AST · строки 341–351

```
343 Объявляет — typename ContainerT::const_iterator end = argument.end();
344 Цикл — for (typename ContainerT::const_iterator it = argument.begin(); it != end; ++it)
347   Если (!IS_CATEGORY(*it, WhiteSpaceTokenType))
348     Возвращает false
350 Возвращает true
```

<a id="sym-1768653"></a>

## boost::wave::util::impl::is_blank_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 361 · function

```
bool boost::wave::util::impl::is_blank_only(ContainerT const & argument)
```

AST · строки 361–372

```
363 Объявляет — typename ContainerT::const_iterator end = argument.end();
364 Цикл — for (typename ContainerT::const_iterator it = argument.begin(); it != end; ++it)
367   Если (!IS_CATEGORY(*it, WhiteSpaceTokenType) && (T_PLACEMARKER != token_id(*it)))
369     Возвращает false
371 Возвращает true
```

<a id="sym-1768654"></a>

## boost::wave::util::impl::remove_placeholders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 381 · function

```
void boost::wave::util::impl::remove_placeholders(ContainerT & replacement_list)
```

AST · строки 381–407

```
383 Объявляет — using namespace boost::wave;
386 Если (replacement_list.size() > 0)
387   Объявляет — typename ContainerT::iterator end = replacement_list.end();
388   Объявляет — typename ContainerT::iterator it = replacement_list.begin();
390   Цикл с условием — while (it != end)
391     Объявляет — token_id id(*it);
392     Если (T_PLACEHOLDER == id || T_PLACEMARKER == id)
393       Объявляет — typename ContainerT::iterator next = it;
394       Операция — ++next
395       Вызывает replacement_list.erase(it)
396       Записывает в it значение next
398     Иначе
399       Операция — ++it
404   Если (is_whitespace_only(replacement_list))
405     Вызывает trim_replacement_list(replacement_list)
```

<a id="sym-1768655"></a>

## boost::wave::util::impl::trim_sequence_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 416 · function

```
void boost::wave::util::impl::trim_sequence_left(ContainerT & argument)
```

AST · строки 416–426

```
418 Объявляет — using namespace boost::wave;
421 Если (argument.size() > 0 && IS_CATEGORY(argument.front(), WhiteSpaceTokenType))
424   Вызывает argument.pop_front()
```

<a id="sym-1768656"></a>

## boost::wave::util::impl::trim_sequence_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 435 · function

```
void boost::wave::util::impl::trim_sequence_right(ContainerT & argument)
```

AST · строки 435–445

```
437 Объявляет — using namespace boost::wave;
440 Если (argument.size() > 0 && IS_CATEGORY(argument.back(), WhiteSpaceTokenType))
443   Вызывает argument.pop_back()
```

<a id="sym-1768657"></a>

## boost::wave::util::impl::trim_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 455 · function

```
void boost::wave::util::impl::trim_sequence(ContainerT & argument)
```

AST · строки 455–459

```
457 Вызывает trim_sequence_left(argument)
458 Вызывает trim_sequence_right(argument)
```

<a id="sym-1768658"></a>

## boost::wave::util::impl::call_skipped_token_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 464 · function

```
void boost::wave::util::impl::call_skipped_token_hook(ContextT & ctx,typename ContextT::token_type const & skipped)
```

AST · строки 464–468

```
467 Вызывает ctx.get_hooks().skipped_token(ctx.derived(), skipped)
```

<a id="sym-1768659"></a>

## boost::wave::util::impl::skip_to_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 477 · function

```
bool boost::wave::util::impl::skip_to_token(ContextT & ctx,IteratorT & it,IteratorT const & end,token_id id,bool & seen_newline)
```

AST · строки 477–499

```
480 Объявляет — using namespace boost::wave;
481 Если (token_id(*it) == id)
482   Возвращает true
485 Если (++it == end)
486   Возвращает false
488 Цикл с условием — while (IS_CATEGORY(*it, WhiteSpaceTokenType) || T_NEWLINE == token_id(*it))
491   Если (T_NEWLINE == token_id(*it))
492     Записывает в seen_newline значение true
495   Если (++it == end)
496     Возвращает false
498 Возвращает token_id(*it) == id
```

<a id="sym-1768660"></a>

## boost::wave::util::impl::get_full_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 509 · function

```
std::string boost::wave::util::impl::get_full_name(IteratorT const & begin,IteratorT const & end)
```

AST · строки 509–516

```
511 Объявляет — std::string full_name;
512 Цикл — for (IteratorT err_it = begin; err_it != end; ++err_it)
513   Обновляет full_name операцией += с (*err_it).get_value().c_str()
515 Возвращает full_name
```

<a id="sym-1768661"></a>

## boost::wave::util::impl::find_concat_operator::find_concat_operator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 527 · function

```
boost::wave::util::impl::find_concat_operator::find_concat_operator(bool & found_)
```

AST · строки 527–527

```
527 Инициализирует — : found_concat(found_)
527 Пустое тело функции.
```

<a id="sym-1768662"></a>

## boost::wave::util::impl::find_concat_operator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 530 · function

```
bool boost::wave::util::impl::find_concat_operator::operator ()(TokenT const & tok)
```

AST · строки 530–536

```
532 Объявляет — using namespace boost::wave;
533 Если (T_POUND_POUND == BASE_TOKEN(token_id(tok)))
534   Записывает в found_concat значение true
535 Возвращает false
```

<a id="sym-1768663"></a>

## boost::wave::util::impl::to_string_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 550 · function

```
Target boost::wave::util::impl::to_string_helper::call(Src const & str)
```

AST · строки 550–553

```
552 Возвращает Target(str.c_str())
```

<a id="sym-1768664"></a>

## boost::wave::util::impl::to_string_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 562 · function

```
Src const & boost::wave::util::impl::to_string_helper::call(Src const & str)
```

Границы Ctags · строки 562–565

```
564 Возвращает str
```

<a id="sym-1768665"></a>

## boost::wave::util::impl::to_string_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 573 · function

```
Target boost::wave::util::impl::to_string_helper::call(char const * str)
```

Возвращает результат Target с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает Target(str)
```

<a id="sym-1768666"></a>

## boost::wave::util::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/cpp_macromap_utils.hpp, строка 584 · function

```
impl::to_string_helper<Target,Src>::type boost::wave::util::to_string(Src const & src)
```

AST · строки 584–587

```
586 Возвращает impl::to_string_helper<Target, Src>::call(src)
```

<a id="sym-1768667"></a>

## boost::wave::util::file_position::file_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 52 · function

```
boost::wave::util::file_position::file_position()
```

AST · строки 52–54

```
53 Инициализирует — : file(), line(1), column(1)
54 Пустое тело функции.
```

<a id="sym-1768668"></a>

## boost::wave::util::file_position::file_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 55 · function

```
boost::wave::util::file_position::file_position(string_type const & file_,std::size_t line_=1,std::size_t column_=1)
```

AST · строки 55–58

```
57 Инициализирует — : file(file_), line(line_), column(column_)
58 Пустое тело функции.
```

<a id="sym-1768669"></a>

## boost::wave::util::file_position::get_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 61 · function

```
string_type const & boost::wave::util::file_position::get_file() const
```

Границы Ctags · строки 61–61

```
61 Возвращает file
```

<a id="sym-1768670"></a>

## boost::wave::util::file_position::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 62 · function

```
std::size_t boost::wave::util::file_position::get_line() const
```

AST · строки 62–62

```
62 Возвращает line
```

<a id="sym-1768671"></a>

## boost::wave::util::file_position::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 63 · function

```
std::size_t boost::wave::util::file_position::get_column() const
```

AST · строки 63–63

```
63 Возвращает column
```

<a id="sym-1768672"></a>

## boost::wave::util::file_position::set_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 65 · function

```
void boost::wave::util::file_position::set_file(string_type const & file_)
```

Выполняет присваивание file из file_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в file значение file_
```

<a id="sym-1768673"></a>

## boost::wave::util::file_position::set_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 69 · function

```
void boost::wave::util::file_position::set_line(std::size_t line_)
```

Выполняет присваивание line из line_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в line значение line_
```

<a id="sym-1768674"></a>

## boost::wave::util::file_position::set_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 70 · function

```
void boost::wave::util::file_position::set_column(std::size_t column_)
```

Выполняет присваивание column из column_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в column значение column_
```

<a id="sym-1768675"></a>

## boost::wave::util::file_position::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 76 · function

```
void boost::wave::util::file_position::serialize(Archive & ar,const unsigned int version)
```

AST · строки 76–82

```
78 Объявляет — using namespace boost::serialization;
79 Операция — ar & make_nvp("filename", file)
80 Операция — ar & make_nvp("line", line)
81 Операция — ar & make_nvp("column", column)
```

<a id="sym-1768676"></a>

## boost::wave::util::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 91 · function

```
bool boost::wave::util::operator ==(file_position<StringT> const & lhs,file_position<StringT> const & rhs)
```

AST · строки 91–96

```
94 Возвращает lhs.get_column() == rhs.get_column() && lhs.get_line() == rhs.get_line() && lhs.get_file() == rhs.get_file()
```

<a id="sym-1768677"></a>

## boost::wave::util::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 100 · function

```
std::ostream & boost::wave::util::operator <<(std::ostream & o,file_position<StringT> const & pos)
```

AST · строки 100–104

```
102 Операция — o << pos.get_file() << ":" << pos.get_line() << ":" << pos.get_column()
103 Возвращает o
```

<a id="sym-1768678"></a>

## boost::wave::util::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 125 · function

```
boost::wave::util::position_iterator::position_iterator()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1768679"></a>

## boost::wave::util::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 129 · function

```
boost::wave::util::position_iterator::position_iterator(IteratorT const & begin,IteratorT const & end,PositionT const & pos)
```

AST · строки 129–133

```
131 Инициализирует — : base_type(begin, end, pos)
132 Пустое тело функции.
```

<a id="sym-1768680"></a>

## boost::spirit::classic::position_policy::position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 155 · function

```
boost::spirit::classic::position_policy::position_policy()
```

AST · строки 155–157

```
156 Инициализирует — : m_CharsPerTab(4)
157 Пустое тело функции.
```

<a id="sym-1768681"></a>

## boost::spirit::classic::position_policy::next_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 159 · function

```
void boost::spirit::classic::position_policy::next_line(boost::wave::util::file_position_type & pos)
```

AST · строки 159–163

```
161 Вызывает pos.set_line(pos.get_line() + 1)
162 Вызывает pos.set_column(1)
```

<a id="sym-1768682"></a>

## boost::spirit::classic::position_policy::set_tab_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 165 · function

```
void boost::spirit::classic::position_policy::set_tab_chars(unsigned int chars)
```

Выполняет присваивание m_CharsPerTab из chars. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в m_CharsPerTab значение chars
```

<a id="sym-1768683"></a>

## boost::spirit::classic::position_policy::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 170 · function

```
void boost::spirit::classic::position_policy::next_char(boost::wave::util::file_position_type & pos)
```

AST · строки 170–173

```
172 Вызывает pos.set_column(pos.get_column() + 1)
```

<a id="sym-1768684"></a>

## boost::spirit::classic::position_policy::tabulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/file_position.hpp, строка 175 · function

```
void boost::spirit::classic::position_policy::tabulation(boost::wave::util::file_position_type & pos)
```

AST · строки 175–179

```
177 Вызывает pos.set_column(pos.get_column() + m_CharsPerTab - (pos.get_column() - 1) % m_CharsPerTab)
```

<a id="sym-1768685"></a>

## boost::wave::util::initial_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 27 · function

```
boost::filesystem::path boost::wave::util::initial_path()
```

Возвращает результат boost::filesystem::initial_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает boost::filesystem::initial_path()
```

<a id="sym-1768686"></a>

## boost::wave::util::current_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 32 · function

```
boost::filesystem::path boost::wave::util::current_path()
```

Возвращает результат boost::filesystem::current_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает boost::filesystem::current_path()
```

<a id="sym-1768687"></a>

## boost::wave::util::create_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 38 · function

```
boost::filesystem::path boost::wave::util::create_path(String const & p)
```

AST · строки 38–45

```
40 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3
41   Возвращает boost::filesystem::path(p)
42   Ветка препроцессора — #else
43     Возвращает boost::filesystem::path(p, boost::filesystem::native)
```

<a id="sym-1768688"></a>

## boost::wave::util::leaf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 47 · function

```
std::string boost::wave::util::leaf(boost::filesystem::path const & p)
```

AST · строки 47–58

```
49 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3
50   Ветка препроцессора — #if BOOST_VERSION >= 108400
51     Возвращает p.filename().string()
52     Ветка препроцессора — #else
53       Возвращает p.leaf().string()
55   Ветка препроцессора — #else
56     Возвращает p.leaf()
```

<a id="sym-1768689"></a>

## boost::wave::util::branch_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 60 · function

```
boost::filesystem::path boost::wave::util::branch_path(boost::filesystem::path const & p)
```

AST · строки 60–67

```
62 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3 && BOOST_VERSION >= 108400
63   Возвращает p.parent_path()
64   Ветка препроцессора — #else
65     Возвращает p.branch_path()
```

<a id="sym-1768690"></a>

## boost::wave::util::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 69 · function

```
boost::filesystem::path boost::wave::util::normalize(boost::filesystem::path & p)
```

AST · строки 69–76

```
71 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3 && BOOST_VERSION >= 108400
72   Возвращает p.lexically_normal().make_preferred()
73   Ветка препроцессора — #else
74     Возвращает p.normalize().make_preferred()
```

<a id="sym-1768691"></a>

## boost::wave::util::native_file_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 78 · function

```
std::string boost::wave::util::native_file_string(boost::filesystem::path const & p)
```

AST · строки 78–85

```
80 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3
81   Возвращает p.string()
82   Ветка препроцессора — #else
83     Возвращает p.native_file_string()
```

<a id="sym-1768692"></a>

## boost::wave::util::complete_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 87 · function

```
boost::filesystem::path boost::wave::util::complete_path(boost::filesystem::path const & p)
```

AST · строки 87–101

```
90 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3
91   Ветка препроцессора — #if BOOST_VERSION >= 108400
92     Возвращает boost::filesystem::absolute(p, initial_path())
93     Ветка препроцессора — #elif BOOST_VERSION >= 105000
94       Возвращает boost::filesystem::complete(p, initial_path())
95       Ветка препроцессора — #else
96         Возвращает boost::filesystem3::complete(p, initial_path())
98   Ветка препроцессора — #else
99     Возвращает boost::filesystem::complete(p, initial_path())
```

<a id="sym-1768693"></a>

## boost::wave::util::complete_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 103 · function

```
boost::filesystem::path boost::wave::util::complete_path(boost::filesystem::path const & p,boost::filesystem::path const & base)
```

AST · строки 103–117

```
106 Ветка препроцессора — #if BOOST_FILESYSTEM_VERSION >= 3
107   Ветка препроцессора — #if BOOST_VERSION >= 108400
108     Возвращает boost::filesystem::absolute(p, base)
109     Ветка препроцессора — #elif BOOST_VERSION >= 105000
110       Возвращает boost::filesystem::complete(p, base)
111       Ветка препроцессора — #else
112         Возвращает boost::filesystem3::complete(p, base)
114   Ветка препроцессора — #else
115     Возвращает boost::filesystem::complete(p, base)
```

<a id="sym-1768694"></a>

## boost::wave::util::create_directories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 204 · function

```
bool boost::wave::util::create_directories(boost::filesystem::path const & p)
```

AST · строки 204–209

```
206 Если (p.string().empty())
207   Возвращает true
208 Возвращает boost::filesystem::create_directories(p)
```

<a id="sym-1768695"></a>

## boost::wave::util::no_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/filesystem_compatibility.hpp, строка 213 · function

```
void boost::wave::util::no_push(boost::filesystem::recursive_directory_iterator & it)
```

AST · строки 213–220

```
215 Ветка препроцессора — #if BOOST_VERSION >= 108400 && BOOST_FILESYSTEM_VERSION >= 3
216   Вызывает it.disable_recursion_pending()
217   Ветка препроцессора — #else
218     Вызывает it.no_push()
```

<a id="sym-1768696"></a>

## boost::wave::util::flex_string_details::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 128 · function

```
OutIt boost::wave::util::flex_string_details::copy_n(InIt b,typename std::iterator_traits<InIt>::difference_type n,OutIt d)
```

AST · строки 128–136

```
131 Цикл — for (/**/; n != 0; --n, ++b, ++d)
133   Записывает в *d значение *b
135 Возвращает d
```

<a id="sym-1768697"></a>

## boost::wave::util::flex_string_details::pod_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 139 · function

```
void boost::wave::util::flex_string_details::pod_fill(Pod * b,Pod * e,T c)
```

AST · строки 139–156

```
141 Выбор ветви — switch ((e - b) & 7)
143   Ветка 0
144     Цикл с условием — while (b != e)
146       Записывает в *b значение c
146       Операция — ++b
146       Операция — BOOST_FALLTHROUGH
147       Ветка 7
147         Записывает в *b значение c
147         Операция — ++b
147         Операция — BOOST_FALLTHROUGH
148       Ветка 6
148         Записывает в *b значение c
148         Операция — ++b
148         Операция — BOOST_FALLTHROUGH
149       Ветка 5
149         Записывает в *b значение c
149         Операция — ++b
149         Операция — BOOST_FALLTHROUGH
150       Ветка 4
150         Записывает в *b значение c
150         Операция — ++b
150         Операция — BOOST_FALLTHROUGH
151       Ветка 3
151         Записывает в *b значение c
151         Операция — ++b
151         Операция — BOOST_FALLTHROUGH
152       Ветка 2
152         Записывает в *b значение c
152         Операция — ++b
152         Операция — BOOST_FALLTHROUGH
153       Ветка 1
153         Записывает в *b значение c
153         Операция — ++b
```

<a id="sym-1768698"></a>

## boost::wave::util::flex_string_details::pod_move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 159 · function

```
void boost::wave::util::flex_string_details::pod_move(const Pod * b,const Pod * e,Pod * d)
```

AST · строки 159–163

```
161 Объявляет — using namespace std;
162 Вызывает memmove(d, b, (e - b) * sizeof(*b))
```

<a id="sym-1768699"></a>

## boost::wave::util::flex_string_details::pod_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 166 · function

```
Pod * boost::wave::util::flex_string_details::pod_copy(const Pod * b,const Pod * e,Pod * d)
```

AST · строки 166–172

```
168 Объявляет — const std::size_t s = e - b;
169 Объявляет — using namespace std;
170 Вызывает memcpy(d, b, s * sizeof(*b))
171 Возвращает d + s
```

<a id="sym-1768700"></a>

## boost::wave::util::mallocator::mallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 223 · function

```
boost::wave::util::mallocator::mallocator()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1768701"></a>

## boost::wave::util::mallocator::mallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 224 · function

```
boost::wave::util::mallocator::mallocator(const mallocator &)
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1768702"></a>

## boost::wave::util::mallocator::~mallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 227 · function

```
boost::wave::util::mallocator::~mallocator()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1768703"></a>

## boost::wave::util::mallocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 229 · function

```
pointer boost::wave::util::mallocator::address(reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 229–229

```
229 Возвращает &x
```

<a id="sym-1768704"></a>

## boost::wave::util::mallocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 230 · function

```
const_pointer boost::wave::util::mallocator::address(const_reference x) const
```

AST · строки 230–233

```
232 Возвращает x
```

<a id="sym-1768705"></a>

## boost::wave::util::mallocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 235 · function

```
pointer boost::wave::util::mallocator::allocate(size_type n,const_pointer=0)
```

AST · строки 235–241

```
237 Объявляет — using namespace std;
238 Объявляет — void* p = malloc(n * sizeof(T));
239 Если (!p)
239   Вызывает boost::throw_exception(std::bad_alloc())
240 Возвращает static_cast<pointer>(p)
```

<a id="sym-1768706"></a>

## boost::wave::util::mallocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 243 · function

```
void boost::wave::util::mallocator::deallocate(pointer p,size_type)
```

AST · строки 243–247

```
245 Объявляет — using namespace std;
246 Вызывает free(p)
```

<a id="sym-1768707"></a>

## boost::wave::util::mallocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 249 · function

```
size_type boost::wave::util::mallocator::max_size() const
```

AST · строки 249–252

```
251 Возвращает static_cast<size_type>(-1) / sizeof(T)
```

<a id="sym-1768708"></a>

## boost::wave::util::mallocator::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 254 · function

```
void boost::wave::util::mallocator::construct(pointer p,const value_type & x)
```

AST · строки 254–257

```
256 Операция — new(p) value_type(x)
```

<a id="sym-1768709"></a>

## boost::wave::util::mallocator::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 259 · function

```
void boost::wave::util::mallocator::destroy(pointer p)
```

AST · строки 259–262

```
261 Вызывает p->~value_type()
```

<a id="sym-1768710"></a>

## boost::wave::util::mallocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 265 · prototype

```
void boost::wave::util::mallocator::operator =(const mallocator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768711"></a>

## boost::wave::util::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 279 · function

```
bool boost::wave::util::operator ==(const mallocator<T> &,const mallocator<T> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 279–282

```
281 Возвращает true
```

<a id="sym-1768712"></a>

## boost::wave::util::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 285 · function

```
bool boost::wave::util::operator !=(const mallocator<T> &,const mallocator<T> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–288

```
287 Возвращает false
```

<a id="sym-1768713"></a>

## boost::wave::util::SimpleStringStorage::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 312 · function

```
boost::wave::util::SimpleStringStorage::Data::Data()
```

AST · строки 312–312

```
312 Инициализирует — : pEnd_(buffer_), pEndOfMem_(buffer_)
312 Записывает в buffer_[0] значение E(0)
```

<a id="sym-1768714"></a>

## boost::wave::util::SimpleStringStorage::Init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 325 · function

```
void boost::wave::util::SimpleStringStorage::Init(size_type size,size_type capacity)
```

AST · строки 325–344

```
327 Вызывает BOOST_ASSERT(size <= capacity)
328 Если (capacity == 0)
330   Записывает в pData_ значение const_cast<Data*>(&emptyString_)
332 Иначе
338   Записывает в pData_ значение static_cast<Data*>( malloc(sizeof(Data) + capacity * sizeof(E)))
340   Если (!pData_)
340     Вызывает boost::throw_exception(std::bad_alloc())
341   Записывает в pData_->pEnd_ значение pData_->buffer_ + size
342   Записывает в pData_->pEndOfMem_ значение pData_->buffer_ + capacity
```

<a id="sym-1768715"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 348 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage()
```

AST · строки 348–349

```
349 Пустое тело функции.
```

<a id="sym-1768716"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 357 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage(const SimpleStringStorage & rhs)
```

AST · строки 357–362

```
359 Объявляет — const size_type sz = rhs.size();
360 Вызывает Init(sz, sz)
361 Если (sz)
361   Вызывает flex_string_details::pod_copy(rhs.begin(), rhs.end(), begin())
```

<a id="sym-1768717"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 364 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage(const SimpleStringStorage & s,flex_string_details::Shallow)
```

AST · строки 364–368

```
366 Инициализирует — : pData_(s.pData_)
367 Пустое тело функции.
```

<a id="sym-1768718"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 370 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage(const A &)
```

AST · строки 370–371

```
371 Записывает в pData_ значение const_cast<Data*>(&emptyString_)
```

<a id="sym-1768719"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 373 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage(const E * s,size_type len,const A &)
```

AST · строки 373–377

```
375 Вызывает Init(len, len)
376 Вызывает flex_string_details::pod_copy(s, s + len, begin())
```

<a id="sym-1768720"></a>

## boost::wave::util::SimpleStringStorage::SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 379 · function

```
boost::wave::util::SimpleStringStorage::SimpleStringStorage(size_type len,E c,const A &)
```

AST · строки 379–383

```
381 Вызывает Init(len, len)
382 Вызывает flex_string_details::pod_fill(begin(), end(), c)
```

<a id="sym-1768721"></a>

## boost::wave::util::SimpleStringStorage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 385 · function

```
SimpleStringStorage & boost::wave::util::SimpleStringStorage::operator =(const SimpleStringStorage & rhs)
```

Границы Ctags · строки 385–392

```
387 Объявляет — const size_type sz = rhs.size();
388 Вызывает reserve(sz)
389 Вызывает flex_string_details::pod_copy(&*rhs.begin(), &*rhs.end(), begin())
390 Записывает в pData_->pEnd_ значение &*begin() + sz
391 Возвращает *this
```

<a id="sym-1768722"></a>

## boost::wave::util::SimpleStringStorage::~SimpleStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 394 · function

```
boost::wave::util::SimpleStringStorage::~SimpleStringStorage()
```

AST · строки 394–402

```
396 Вызывает BOOST_ASSERT(begin() <= end())
397 Если (capacity() > 0)
399   Вызывает BOOST_WAVE_COMPILE_TIME_ASSERT(pData_ != &emptyString_)
400   Вызывает free(pData_)
```

<a id="sym-1768723"></a>

## boost::wave::util::SimpleStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 404 · function

```
iterator boost::wave::util::SimpleStringStorage::begin()
```

AST · строки 404–405

```
405 Возвращает pData_->buffer_
```

<a id="sym-1768724"></a>

## boost::wave::util::SimpleStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 407 · function

```
const_iterator boost::wave::util::SimpleStringStorage::begin() const
```

AST · строки 407–408

```
408 Возвращает pData_->buffer_
```

<a id="sym-1768725"></a>

## boost::wave::util::SimpleStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 410 · function

```
iterator boost::wave::util::SimpleStringStorage::end()
```

AST · строки 410–411

```
411 Возвращает pData_->pEnd_
```

<a id="sym-1768726"></a>

## boost::wave::util::SimpleStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 413 · function

```
const_iterator boost::wave::util::SimpleStringStorage::end() const
```

AST · строки 413–414

```
414 Возвращает pData_->pEnd_
```

<a id="sym-1768727"></a>

## boost::wave::util::SimpleStringStorage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 416 · function

```
size_type boost::wave::util::SimpleStringStorage::size() const
```

AST · строки 416–417

```
417 Возвращает pData_->pEnd_ - pData_->buffer_
```

<a id="sym-1768728"></a>

## boost::wave::util::SimpleStringStorage::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 419 · function

```
size_type boost::wave::util::SimpleStringStorage::max_size() const
```

AST · строки 419–420

```
420 Возвращает std::size_t(-1) / sizeof(E) - sizeof(Data) - 1
```

<a id="sym-1768729"></a>

## boost::wave::util::SimpleStringStorage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 422 · function

```
size_type boost::wave::util::SimpleStringStorage::capacity() const
```

AST · строки 422–423

```
423 Возвращает pData_->pEndOfMem_ - pData_->buffer_
```

<a id="sym-1768730"></a>

## boost::wave::util::SimpleStringStorage::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 425 · function

```
void boost::wave::util::SimpleStringStorage::reserve(size_type res_arg)
```

AST · строки 425–453

```
427 Объявляет — size_type cap = capacity();
428 Если (res_arg <= cap)
431   Завершает вызов без значения
434 Если (cap == 0)
436   Вызывает Init(0, res_arg)
438 Иначе
440   Объявляет — const size_type sz = size();
442   Объявляет — void* p = realloc(pData_, sizeof(Data) + res_arg * sizeof(E));
444   Если (!p)
444     Вызывает boost::throw_exception(std::bad_alloc())
446   Если (p != pData_)
448     Записывает в pData_ значение static_cast<Data*>(p)
449     Записывает в pData_->pEnd_ значение pData_->buffer_ + sz
451   Записывает в pData_->pEndOfMem_ значение pData_->buffer_ + res_arg
```

<a id="sym-1768731"></a>

## boost::wave::util::SimpleStringStorage::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 455 · function

```
void boost::wave::util::SimpleStringStorage::append(const E * s,size_type sz)
```

AST · строки 455–477

```
457 Объявляет — const size_type neededCapacity = size() + sz;
459 Если (capacity() < neededCapacity)
461   Объявляет — const iterator b = begin();
462   Объявляет — static std::less_equal<const E*> le;
463   Если (le(b, s) && le(s, end()))
466     Объявляет — const size_type offset = s - b;
467     Вызывает reserve(neededCapacity)
468     Записывает в s значение begin() + offset
470   Иначе
472     Вызывает reserve(neededCapacity)
475 Вызывает flex_string_details::pod_copy(s, s + sz, end())
476 Обновляет pData_->pEnd_ операцией += с sz
```

<a id="sym-1768732"></a>

## boost::wave::util::SimpleStringStorage::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 480 · function

```
void boost::wave::util::SimpleStringStorage::append(InputIterator b,InputIterator e)
```

AST · строки 480–487

```
483 Цикл — for (; b != e; ++b)
485   Обновляет *this операцией += с *b
```

<a id="sym-1768733"></a>

## boost::wave::util::SimpleStringStorage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 489 · function

```
void boost::wave::util::SimpleStringStorage::resize(size_type newSize,E fill)
```

AST · строки 489–504

```
491 Объявляет — const int delta = int(newSize - size());
492 Если (delta == 0)
492   Завершает вызов без значения
494 Если (delta > 0)
496   Если (newSize > capacity())
498     Вызывает reserve(newSize)
500   Объявляет — E* e = &*end();
501   Вызывает flex_string_details::pod_fill(e, e + delta, fill)
503 Записывает в pData_->pEnd_ значение pData_->buffer_ + newSize
```

<a id="sym-1768734"></a>

## boost::wave::util::SimpleStringStorage::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 506 · function

```
void boost::wave::util::SimpleStringStorage::swap(SimpleStringStorage & rhs)
```

Передаёт управление std::swap с аргументами pData_, rhs.pData_. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает std::swap(pData_, rhs.pData_)
```

<a id="sym-1768735"></a>

## boost::wave::util::SimpleStringStorage::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 511 · function

```
const E * boost::wave::util::SimpleStringStorage::c_str() const
```

AST · строки 511–515

```
513 Если (capacity() > 0)
513   Записывает в *pData_->pEnd_ значение E()
514 Возвращает pData_->buffer_
```

<a id="sym-1768736"></a>

## boost::wave::util::SimpleStringStorage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 517 · function

```
const E * boost::wave::util::SimpleStringStorage::data() const
```

AST · строки 517–518

```
518 Возвращает pData_->buffer_
```

<a id="sym-1768737"></a>

## boost::wave::util::SimpleStringStorage::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 520 · function

```
A boost::wave::util::SimpleStringStorage::get_allocator() const
```

Возвращает результат A без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–521

```
521 Возвращает A()
```

<a id="sym-1768738"></a>

## boost::wave::util::AllocatorStringStorage::Alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 541 · function

```
void * boost::wave::util::AllocatorStringStorage::Alloc(size_type sz,const void * p=0)
```

AST · строки 541–545

```
543 Возвращает boost::allocator_allocate(static_cast<A&>(*this), 1 + (sz - 1) / sizeof(E), static_cast<const char*>(p))
```

<a id="sym-1768739"></a>

## boost::wave::util::AllocatorStringStorage::Free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 547 · function

```
void boost::wave::util::AllocatorStringStorage::Free(void * p,size_type sz)
```

AST · строки 547–550

```
549 Вызывает boost::allocator_deallocate(static_cast<A&>(*this), static_cast<E*>(p), sz)
```

<a id="sym-1768740"></a>

## boost::wave::util::AllocatorStringStorage::Init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 554 · function

```
void boost::wave::util::AllocatorStringStorage::Init(size_type size,size_type cap)
```

AST · строки 554–570

```
556 Вызывает BOOST_ASSERT(size <= cap)
558 Если (cap == 0)
560   Записывает в pData_ значение const_cast<Data*>( &SimpleStringStorage<E, A>::emptyString_)
563 Иначе
565   Записывает в pData_ значение static_cast<Data*>(Alloc( cap * sizeof(E) + sizeof(Data)))
567   Записывает в pData_->pEnd_ значение pData_->buffer_ + size
568   Записывает в pData_->pEndOfMem_ значение pData_->buffer_ + cap
```

<a id="sym-1768741"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 578 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage()
```

AST · строки 578–581

```
579 Инициализирует — : A(), pData_(0)
580 Пустое тело функции.
```

<a id="sym-1768742"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 583 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage(const AllocatorStringStorage & rhs)
```

AST · строки 583–589

```
584 Инициализирует — : A(rhs.get_allocator())
586 Объявляет — const size_type sz = rhs.size();
587 Вызывает Init(sz, sz)
588 Если (sz)
588   Вызывает flex_string_details::pod_copy(rhs.begin(), rhs.end(), begin())
```

<a id="sym-1768743"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 591 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage(const AllocatorStringStorage & s,flex_string_details::Shallow)
```

AST · строки 591–596

```
593 Инициализирует — : A(s.get_allocator())
595 Записывает в pData_ значение s.pData_
```

<a id="sym-1768744"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 598 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage(const A & a)
```

AST · строки 598–602

```
598 Инициализирует — : A(a)
600 Записывает в pData_ значение const_cast<Data*>( &SimpleStringStorage<E, A>::emptyString_)
```

<a id="sym-1768745"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 604 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage(const E * s,size_type len,const A & a)
```

AST · строки 604–609

```
605 Инициализирует — : A(a)
607 Вызывает Init(len, len)
608 Вызывает flex_string_details::pod_copy(s, s + len, begin())
```

<a id="sym-1768746"></a>

## boost::wave::util::AllocatorStringStorage::AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 611 · function

```
boost::wave::util::AllocatorStringStorage::AllocatorStringStorage(size_type len,E c,const A & a)
```

AST · строки 611–616

```
612 Инициализирует — : A(a)
614 Вызывает Init(len, len)
615 Вызывает flex_string_details::pod_fill(&*begin(), &*end(), c)
```

<a id="sym-1768747"></a>

## boost::wave::util::AllocatorStringStorage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 618 · function

```
AllocatorStringStorage & boost::wave::util::AllocatorStringStorage::operator =(const AllocatorStringStorage & rhs)
```

Границы Ctags · строки 618–625

```
620 Объявляет — const size_type sz = rhs.size();
621 Вызывает reserve(sz)
622 Вызывает flex_string_details::pod_copy(&*rhs.begin(), &*rhs.end(), begin())
623 Записывает в pData_->pEnd_ значение &*begin() + rhs.size()
624 Возвращает *this
```

<a id="sym-1768748"></a>

## boost::wave::util::AllocatorStringStorage::~AllocatorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 627 · function

```
boost::wave::util::AllocatorStringStorage::~AllocatorStringStorage()
```

AST · строки 627–635

```
629 Если (capacity())
631   Вызывает BOOST_WAVE_COMPILE_TIME_ASSERT(pData_ != (&SimpleStringStorage<E, A>::emptyString_))
632   Вызывает Free(pData_, sizeof(Data) + capacity() * sizeof(E))
```

<a id="sym-1768749"></a>

## boost::wave::util::AllocatorStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 637 · function

```
iterator boost::wave::util::AllocatorStringStorage::begin()
```

AST · строки 637–638

```
638 Возвращает pData_->buffer_
```

<a id="sym-1768750"></a>

## boost::wave::util::AllocatorStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 640 · function

```
const_iterator boost::wave::util::AllocatorStringStorage::begin() const
```

AST · строки 640–641

```
641 Возвращает pData_->buffer_
```

<a id="sym-1768751"></a>

## boost::wave::util::AllocatorStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 643 · function

```
iterator boost::wave::util::AllocatorStringStorage::end()
```

AST · строки 643–644

```
644 Возвращает pData_->pEnd_
```

<a id="sym-1768752"></a>

## boost::wave::util::AllocatorStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 646 · function

```
const_iterator boost::wave::util::AllocatorStringStorage::end() const
```

AST · строки 646–647

```
647 Возвращает pData_->pEnd_
```

<a id="sym-1768753"></a>

## boost::wave::util::AllocatorStringStorage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 649 · function

```
size_type boost::wave::util::AllocatorStringStorage::size() const
```

AST · строки 649–650

```
650 Возвращает size_type(end() - begin())
```

<a id="sym-1768754"></a>

## boost::wave::util::AllocatorStringStorage::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 652 · function

```
size_type boost::wave::util::AllocatorStringStorage::max_size() const
```

AST · строки 652–653

```
653 Возвращает boost::allocator_max_size(static_cast<const A&>(*this))
```

<a id="sym-1768755"></a>

## boost::wave::util::AllocatorStringStorage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 655 · function

```
size_type boost::wave::util::AllocatorStringStorage::capacity() const
```

Возвращает результат size_type с аргументами pData_->pEndOfMem_ - pData_->buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–656

```
656 Возвращает size_type(pData_->pEndOfMem_ - pData_->buffer_)
```

<a id="sym-1768756"></a>

## boost::wave::util::AllocatorStringStorage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 658 · function

```
void boost::wave::util::AllocatorStringStorage::resize(size_type n,E c)
```

AST · строки 658–669

```
660 Вызывает reserve(n)
661 Объявляет — iterator newEnd = begin() + n;
662 Объявляет — iterator oldEnd = end();
663 Если (newEnd > oldEnd)
666   Вызывает flex_string_details::pod_fill(oldEnd, newEnd, c)
668 Если (capacity())
668   Записывает в pData_->pEnd_ значение newEnd
```

<a id="sym-1768757"></a>

## boost::wave::util::AllocatorStringStorage::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 671 · function

```
void boost::wave::util::AllocatorStringStorage::reserve(size_type res_arg)
```

AST · строки 671–686

```
673 Если (res_arg <= capacity())
676   Завершает вызов без значения
679 Объявляет — A& myAlloc = *this;
680 Объявляет — AllocatorStringStorage newStr(myAlloc);
681 Вызывает newStr.Init(size(), res_arg)
683 Вызывает flex_string_details::pod_copy(begin(), end(), newStr.begin())
685 Вызывает swap(newStr)
```

<a id="sym-1768758"></a>

## boost::wave::util::AllocatorStringStorage::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 689 · function

```
void boost::wave::util::AllocatorStringStorage::append(ForwardIterator b,ForwardIterator e)
```

AST · строки 689–703

```
691 Объявляет — const size_type sz = std::distance(b, e), neededCapacity = size() + sz;
695 Если (capacity() < neededCapacity)
699   Вызывает reserve(neededCapacity)
701 Вызывает std::copy(b, e, end())
702 Обновляет pData_->pEnd_ операцией += с sz
```

<a id="sym-1768759"></a>

## boost::wave::util::AllocatorStringStorage::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 705 · function

```
void boost::wave::util::AllocatorStringStorage::swap(AllocatorStringStorage & rhs)
```

Передаёт управление std::swap с аргументами pData_, rhs.pData_. Сам вызов записан как отдельная инструкция.

AST · строки 705–710

```
709 Вызывает std::swap(pData_, rhs.pData_)
```

<a id="sym-1768760"></a>

## boost::wave::util::AllocatorStringStorage::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 712 · function

```
const E * boost::wave::util::AllocatorStringStorage::c_str() const
```

AST · строки 712–719

```
714 Если (capacity() > 0)
716   Записывает в *pData_->pEnd_ значение E()
718 Возвращает &*begin()
```

<a id="sym-1768761"></a>

## boost::wave::util::AllocatorStringStorage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 721 · function

```
const E * boost::wave::util::AllocatorStringStorage::data() const
```

AST · строки 721–722

```
722 Возвращает &*begin()
```

<a id="sym-1768762"></a>

## boost::wave::util::AllocatorStringStorage::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 724 · function

```
A boost::wave::util::AllocatorStringStorage::get_allocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 724–725

```
725 Возвращает *this
```

<a id="sym-1768763"></a>

## boost::wave::util::VectorStringStorage::VectorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 746 · function

```
boost::wave::util::VectorStringStorage::VectorStringStorage(const VectorStringStorage & s)
```

AST · строки 746–747

```
746 Инициализирует — : base(s)
747 Пустое тело функции.
```

<a id="sym-1768764"></a>

## boost::wave::util::VectorStringStorage::VectorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 749 · function

```
boost::wave::util::VectorStringStorage::VectorStringStorage(const A & a)
```

AST · строки 749–750

```
749 Инициализирует — : base(1, E(), a)
750 Пустое тело функции.
```

<a id="sym-1768765"></a>

## boost::wave::util::VectorStringStorage::VectorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 752 · function

```
boost::wave::util::VectorStringStorage::VectorStringStorage(const E * s,size_type len,const A & a)
```

AST · строки 752–759

```
753 Инициализирует — : base(a)
755 Вызывает base::reserve(len + 1)
756 Вызывает base::insert(base::end(), s, s + len)
758 Вызывает base::insert(base::end(), E())
```

<a id="sym-1768766"></a>

## boost::wave::util::VectorStringStorage::VectorStringStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 761 · function

```
boost::wave::util::VectorStringStorage::VectorStringStorage(size_type len,E c,const A & a)
```

AST · строки 761–766

```
762 Инициализирует — : base(len + 1, c, a)
765 Записывает в base::back() значение E()
```

<a id="sym-1768767"></a>

## boost::wave::util::VectorStringStorage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 768 · function

```
VectorStringStorage & boost::wave::util::VectorStringStorage::operator =(const VectorStringStorage & rhs)
```

Границы Ctags · строки 768–773

```
770 Объявляет — base& v = *this;
771 Записывает в v значение rhs
772 Возвращает *this
```

<a id="sym-1768768"></a>

## boost::wave::util::VectorStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 775 · function

```
iterator boost::wave::util::VectorStringStorage::begin()
```

Возвращает результат base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–776

```
776 Возвращает base::begin()
```

<a id="sym-1768769"></a>

## boost::wave::util::VectorStringStorage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 778 · function

```
const_iterator boost::wave::util::VectorStringStorage::begin() const
```

Возвращает результат base::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–779

```
779 Возвращает base::begin()
```

<a id="sym-1768770"></a>

## boost::wave::util::VectorStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 781 · function

```
iterator boost::wave::util::VectorStringStorage::end()
```

AST · строки 781–782

```
782 Возвращает base::end() - 1
```

<a id="sym-1768771"></a>

## boost::wave::util::VectorStringStorage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 784 · function

```
const_iterator boost::wave::util::VectorStringStorage::end() const
```

AST · строки 784–785

```
785 Возвращает base::end() - 1
```

<a id="sym-1768772"></a>

## boost::wave::util::VectorStringStorage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 787 · function

```
size_type boost::wave::util::VectorStringStorage::size() const
```

AST · строки 787–788

```
788 Возвращает base::size() - 1
```

<a id="sym-1768773"></a>

## boost::wave::util::VectorStringStorage::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 790 · function

```
size_type boost::wave::util::VectorStringStorage::max_size() const
```

AST · строки 790–791

```
791 Возвращает base::max_size() - 1
```

<a id="sym-1768774"></a>

## boost::wave::util::VectorStringStorage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 793 · function

```
size_type boost::wave::util::VectorStringStorage::capacity() const
```

AST · строки 793–794

```
794 Возвращает base::capacity() - 1
```

<a id="sym-1768775"></a>

## boost::wave::util::VectorStringStorage::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 796 · function

```
void boost::wave::util::VectorStringStorage::reserve(size_type res_arg)
```

AST · строки 796–800

```
798 Вызывает BOOST_ASSERT(res_arg < max_size())
799 Вызывает base::reserve(res_arg + 1)
```

<a id="sym-1768776"></a>

## boost::wave::util::VectorStringStorage::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 802 · function

```
void boost::wave::util::VectorStringStorage::append(const E * s,size_type sz)
```

AST · строки 802–818

```
805 Объявляет — static std::less_equal<const E*> le;
806 Если (!base::empty())
808   Объявляет — const E* start = &base::front();
809   Если (le(start, s) && le(s, start + size()))
812     Объявляет — const size_type offset = s - start;
813     Вызывает reserve(size() + sz)
814     Записывает в s значение &base::front() + offset
817 Вызывает base::insert(end(), s, s + sz)
```

<a id="sym-1768777"></a>

## boost::wave::util::VectorStringStorage::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 821 · function

```
void boost::wave::util::VectorStringStorage::append(InputIterator b,InputIterator e)
```

AST · строки 821–824

```
823 Вызывает base::insert(end(), b, e)
```

<a id="sym-1768778"></a>

## boost::wave::util::VectorStringStorage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 826 · function

```
void boost::wave::util::VectorStringStorage::resize(size_type n,E c)
```

AST · строки 826–832

```
828 Вызывает base::reserve(n + 1)
829 Записывает в base::back() значение c
830 Вызывает base::resize(n + 1, c)
831 Записывает в base::back() значение E()
```

<a id="sym-1768779"></a>

## boost::wave::util::VectorStringStorage::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 834 · function

```
void boost::wave::util::VectorStringStorage::swap(VectorStringStorage & rhs)
```

Передаёт управление base::swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 834–835

```
835 Вызывает base::swap(rhs)
```

<a id="sym-1768780"></a>

## boost::wave::util::VectorStringStorage::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 837 · function

```
const E * boost::wave::util::VectorStringStorage::c_str() const
```

AST · строки 837–838

```
838 Возвращает &*begin()
```

<a id="sym-1768781"></a>

## boost::wave::util::VectorStringStorage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 840 · function

```
const E * boost::wave::util::VectorStringStorage::data() const
```

AST · строки 840–841

```
841 Возвращает &*begin()
```

<a id="sym-1768782"></a>

## boost::wave::util::VectorStringStorage::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 843 · function

```
A boost::wave::util::VectorStringStorage::get_allocator() const
```

Возвращает результат base::get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–844

```
844 Возвращает base::get_allocator()
```

<a id="sym-1768783"></a>

## boost::wave::util::SmallStringOpt::GetStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 883 · function

```
Storage & boost::wave::util::SmallStringOpt::GetStorage()
```

Границы Ctags · строки 883–888

```
885 Вызывает BOOST_ASSERT(buf_[maxSmallString] == magic)
886 Объявляет — Storage* p = reinterpret_cast<Storage*>(&buf_[0]);
887 Возвращает *p
```

<a id="sym-1768784"></a>

## boost::wave::util::SmallStringOpt::GetStorage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 890 · function

```
const Storage & boost::wave::util::SmallStringOpt::GetStorage() const
```

Границы Ctags · строки 890–895

```
892 Вызывает BOOST_ASSERT(buf_[maxSmallString] == magic)
893 Объявляет — const Storage *p = reinterpret_cast<const Storage*>(&buf_[0]);
894 Возвращает *p
```

<a id="sym-1768785"></a>

## boost::wave::util::SmallStringOpt::Small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 897 · function

```
bool boost::wave::util::SmallStringOpt::Small() const
```

AST · строки 897–900

```
899 Возвращает buf_[maxSmallString] != magic
```

<a id="sym-1768786"></a>

## boost::wave::util::SmallStringOpt::SmallStringOpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 903 · function

```
boost::wave::util::SmallStringOpt::SmallStringOpt(const SmallStringOpt & s)
```

AST · строки 903–917

```
905 Если (s.Small())
907   Вызывает flex_string_details::pod_copy( s.buf_, s.buf_ + s.size(), buf_)
912 Иначе
914   Операция — new(buf_) Storage(s.GetStorage())
916 Записывает в buf_[maxSmallString] значение s.buf_[maxSmallString]
```

<a id="sym-1768787"></a>

## boost::wave::util::SmallStringOpt::SmallStringOpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 919 · function

```
boost::wave::util::SmallStringOpt::SmallStringOpt(const allocator_type &)
```

AST · строки 919–922

```
921 Записывает в buf_[maxSmallString] значение maxSmallString
```

<a id="sym-1768788"></a>

## boost::wave::util::SmallStringOpt::SmallStringOpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 924 · function

```
boost::wave::util::SmallStringOpt::SmallStringOpt(const value_type * s,size_type len,const allocator_type & a)
```

AST · строки 924–936

```
926 Если (len <= maxSmallString)
928   Вызывает flex_string_details::pod_copy(s, s + len, buf_)
929   Записывает в buf_[maxSmallString] значение value_type(maxSmallString - len)
931 Иначе
933   Операция — new(buf_) Storage(s, len, a)
934   Записывает в buf_[maxSmallString] значение magic
```

<a id="sym-1768789"></a>

## boost::wave::util::SmallStringOpt::SmallStringOpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 938 · function

```
boost::wave::util::SmallStringOpt::SmallStringOpt(size_type len,value_type c,const allocator_type & a)
```

AST · строки 938–950

```
940 Если (len <= maxSmallString)
942   Вызывает flex_string_details::pod_fill(buf_, buf_ + len, c)
943   Записывает в buf_[maxSmallString] значение value_type(maxSmallString - len)
945 Иначе
947   Операция — new(buf_) Storage(len, c, a)
948   Записывает в buf_[maxSmallString] значение magic
```

<a id="sym-1768790"></a>

## boost::wave::util::SmallStringOpt::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 952 · function

```
SmallStringOpt & boost::wave::util::SmallStringOpt::operator =(const SmallStringOpt & rhs)
```

Границы Ctags · строки 952–958

```
954 Вызывает reserve(rhs.size())
955 Вызывает resize(0, 0)
956 Вызывает append(rhs.data(), rhs.size())
957 Возвращает *this
```

<a id="sym-1768791"></a>

## boost::wave::util::SmallStringOpt::~SmallStringOpt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 960 · function

```
boost::wave::util::SmallStringOpt::~SmallStringOpt()
```

AST · строки 960–963

```
962 Если (!Small())
962   Вызывает GetStorage().~Storage()
```

<a id="sym-1768792"></a>

## boost::wave::util::SmallStringOpt::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 965 · function

```
iterator boost::wave::util::SmallStringOpt::begin()
```

AST · строки 965–969

```
967 Если (Small())
967   Возвращает buf_
968 Возвращает &*GetStorage().begin()
```

<a id="sym-1768793"></a>

## boost::wave::util::SmallStringOpt::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 971 · function

```
const_iterator boost::wave::util::SmallStringOpt::begin() const
```

AST · строки 971–975

```
973 Если (Small())
973   Возвращает buf_
974 Возвращает &*GetStorage().begin()
```

<a id="sym-1768794"></a>

## boost::wave::util::SmallStringOpt::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 977 · function

```
iterator boost::wave::util::SmallStringOpt::end()
```

AST · строки 977–981

```
979 Если (Small())
979   Возвращает buf_ + maxSmallString - buf_[maxSmallString]
980 Возвращает &*GetStorage().end()
```

<a id="sym-1768795"></a>

## boost::wave::util::SmallStringOpt::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 983 · function

```
const_iterator boost::wave::util::SmallStringOpt::end() const
```

AST · строки 983–987

```
985 Если (Small())
985   Возвращает buf_ + maxSmallString - buf_[maxSmallString]
986 Возвращает &*GetStorage().end()
```

<a id="sym-1768796"></a>

## boost::wave::util::SmallStringOpt::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 989 · function

```
size_type boost::wave::util::SmallStringOpt::size() const
```

AST · строки 989–995

```
991 Вызывает BOOST_ASSERT(!Small() || maxSmallString >= buf_[maxSmallString])
992 Возвращает Small() ? maxSmallString - buf_[maxSmallString] : GetStorage().size()
```

<a id="sym-1768797"></a>

## boost::wave::util::SmallStringOpt::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 997 · function

```
size_type boost::wave::util::SmallStringOpt::max_size() const
```

AST · строки 997–998

```
998 Возвращает boost::allocator_max_size(get_allocator())
```

<a id="sym-1768798"></a>

## boost::wave::util::SmallStringOpt::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1000 · function

```
size_type boost::wave::util::SmallStringOpt::capacity() const
```

AST · строки 1000–1001

```
1001 Возвращает Small() ? maxSmallString : GetStorage().capacity()
```

<a id="sym-1768799"></a>

## boost::wave::util::SmallStringOpt::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1003 · function

```
void boost::wave::util::SmallStringOpt::reserve(size_type res_arg)
```

AST · строки 1003–1020

```
1005 Если (Small())
1007   Если (res_arg <= maxSmallString)
1007     Завершает вызов без значения
1008   Объявляет — SmallStringOpt temp(*this);
1009   Вызывает this->~SmallStringOpt()
1010   Операция — new(buf_) Storage(temp.data(), temp.size(), temp.get_allocator())
1012   Записывает в buf_[maxSmallString] значение magic
1013   Вызывает GetStorage().reserve(res_arg)
1015 Иначе
1017   Вызывает GetStorage().reserve(res_arg)
1019 Вызывает BOOST_ASSERT(capacity() >= res_arg)
```

<a id="sym-1768800"></a>

## boost::wave::util::SmallStringOpt::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1022 · function

```
void boost::wave::util::SmallStringOpt::append(const value_type * s,size_type sz)
```

AST · строки 1022–1053

```
1024 Если (!Small())
1026   Вызывает GetStorage().append(s, sz)
1028 Иначе
1031   Объявляет — const size_type neededCapacity = maxSmallString - buf_[maxSmallString] + sz;
1034   Если (maxSmallString < neededCapacity)
1037     Объявляет — allocator_type alloc;
1038     Объявляет — Storage temp(alloc);
1039     Вызывает temp.reserve(neededCapacity)
1040     Вызывает temp.append(buf_, maxSmallString - buf_[maxSmallString])
1041     Вызывает temp.append(s, sz)
1042     Записывает в buf_[maxSmallString] значение magic
1043     Операция — new(buf_) Storage(temp.get_allocator())
1044     Вызывает GetStorage().swap(temp)
1046   Иначе
1048     Вызывает flex_string_details::pod_move(s, s + sz, buf_ + maxSmallString - buf_[maxSmallString])
1050     Обновляет buf_[maxSmallString] операцией -= с value_type(sz)
```

<a id="sym-1768801"></a>

## boost::wave::util::SmallStringOpt::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1056 · function

```
void boost::wave::util::SmallStringOpt::append(InputIterator b,InputIterator e)
```

AST · строки 1056–1063

```
1059 Цикл — for (; b != e; ++b)
1061   Обновляет *this операцией += с *b
```

<a id="sym-1768802"></a>

## boost::wave::util::SmallStringOpt::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1065 · function

```
void boost::wave::util::SmallStringOpt::resize(size_type n,value_type c)
```

AST · строки 1065–1109

```
1067 Если (Small())
1069   Если (n > maxSmallString)
1072     Объявляет — SmallStringOpt temp(*this);
1074     Объявляет — Storage newString(temp.data(), temp.size(), temp.get_allocator());
1076     Вызывает newString.resize(n, c)
1079     Вызывает this->~SmallStringOpt()
1080     Операция — new(&buf_[0]) Storage(temp.get_allocator())
1081     Записывает в buf_[maxSmallString] значение value_type(magic)
1082     Вызывает GetStorage().swap(newString)
1084   Иначе
1088     Объявляет — size_type toFill = n > size() ? n - size() : 0;
1089     Вызывает flex_string_details::pod_fill(end(), end() + toFill, c)
1090     Записывает в buf_[maxSmallString] значение value_type(maxSmallString - n)
1093 Иначе
1095   Если (n > maxSmallString)
1098     Вызывает GetStorage().resize(n, c)
1100   Иначе
1104     Вызывает BOOST_ASSERT(capacity() > n)
1105     Объявляет — SmallStringOpt newObj(data(), n, get_allocator());
1106     Вызывает newObj.swap(*this)
```

<a id="sym-1768803"></a>

## boost::wave::util::SmallStringOpt::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1111 · function

```
void boost::wave::util::SmallStringOpt::swap(SmallStringOpt & rhs)
```

AST · строки 1111–1153

```
1113 Если (Small())
1115   Если (rhs.Small())
1118     Вызывает std::swap_ranges(buf_, buf_ + maxSmallString + 1, rhs.buf_)
1121   Иначе
1125     Объявляет — SmallStringOpt temp(*this);
1127     Вызывает this->~SmallStringOpt()
1129     Операция — new(buf_) Storage(0, value_type(), rhs.get_allocator())
1130     Записывает в buf_[maxSmallString] значение magic
1132     Вызывает swap(rhs)
1134     Вызывает rhs.~SmallStringOpt()
1136     Операция — new(&rhs) SmallStringOpt(temp)
1139 Иначе
1141   Если (rhs.Small())
1145     Вызывает rhs.swap(*this)
1147   Иначе
1150     Вызывает GetStorage().swap(rhs.GetStorage())
```

<a id="sym-1768804"></a>

## boost::wave::util::SmallStringOpt::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1155 · function

```
const value_type * boost::wave::util::SmallStringOpt::c_str() const
```

AST · строки 1155–1160

```
1157 Если (!Small())
1157   Возвращает GetStorage().c_str()
1158 Записывает в buf_[maxSmallString - buf_[maxSmallString]] значение value_type()
1159 Возвращает buf_
```

<a id="sym-1768805"></a>

## boost::wave::util::SmallStringOpt::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1162 · function

```
const value_type * boost::wave::util::SmallStringOpt::data() const
```

AST · строки 1162–1163

```
1163 Возвращает Small() ? buf_ : GetStorage().data()
```

<a id="sym-1768806"></a>

## boost::wave::util::SmallStringOpt::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1165 · function

```
allocator_type boost::wave::util::SmallStringOpt::get_allocator() const
```

Возвращает результат allocator_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1166

```
1166 Возвращает allocator_type()
```

<a id="sym-1768807"></a>

## boost::wave::util::CowString::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1198 · function

```
Storage & boost::wave::util::CowString::Data() const
```

Границы Ctags · строки 1198–1202

```
1200 Объявляет — Storage* p = reinterpret_cast<Storage*>(&buf_[0]);
1201 Возвращает *p
```

<a id="sym-1768808"></a>

## boost::wave::util::CowString::GetRefs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1204 · function

```
RefCountType boost::wave::util::CowString::GetRefs() const
```

AST · строки 1204–1210

```
1206 Объявляет — const Storage& d = Data();
1207 Вызывает BOOST_ASSERT(d.size() > 0)
1208 Вызывает BOOST_ASSERT(static_cast<RefCountType>(*d.begin()) != 0)
1209 Возвращает *d.begin()
```

<a id="sym-1768809"></a>

## boost::wave::util::CowString::Refs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1212 · function

```
RefCountType & boost::wave::util::CowString::Refs()
```

Границы Ctags · строки 1212–1217

```
1214 Объявляет — Storage& d = Data();
1215 Вызывает BOOST_ASSERT(d.size() > 0)
1216 Возвращает reinterpret_cast<RefCountType&>(*d.begin())
```

<a id="sym-1768810"></a>

## boost::wave::util::CowString::MakeUnique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1219 · function

```
void boost::wave::util::CowString::MakeUnique() const
```

AST · строки 1219–1237

```
1221 Вызывает BOOST_ASSERT(GetRefs() >= 1)
1222 Если (GetRefs() == 1)
1222   Завершает вызов без значения
1224 Объявляет — union { char buf_[sizeof(Storage)]; Align align_; } temp;
1230 Операция — --(*Data().begin())
1232 Объявляет — Storage* p = reinterpret_cast<Storage*>(&temp.buf_[0]);
1233 Операция — new(buf_) Storage( *new(p) Storage(Data()), flex_string_details::Shallow())
1236 Записывает в *Data().begin() значение 1
```

<a id="sym-1768811"></a>

## boost::wave::util::CowString::CowString

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1240 · function

```
boost::wave::util::CowString::CowString(const CowString & s)
```

AST · строки 1240–1254

```
1242 Если (s.GetRefs() == (std::numeric_limits<RefCountType>::max)())
1245   Операция — new(buf_) Storage(s.Data())
1246   Записывает в Refs() значение 1
1248 Иначе
1250   Операция — new(buf_) Storage(s.Data(), flex_string_details::Shallow())
1251   Операция — ++Refs()
1253 Вызывает BOOST_ASSERT(Data().size() > 0)
```

<a id="sym-1768812"></a>

## boost::wave::util::CowString::CowString

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1256 · function

```
boost::wave::util::CowString::CowString(const allocator_type & a)
```

AST · строки 1256–1259

```
1258 Операция — new(buf_) Storage(1, 1, a)
```

<a id="sym-1768813"></a>

## boost::wave::util::CowString::CowString

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1261 · function

```
boost::wave::util::CowString::CowString(const E * s,size_type len,const allocator_type & a)
```

AST · строки 1261–1270

```
1266 Операция — new(buf_) Storage(a)
1267 Вызывает Data().reserve(len + 1)
1268 Вызывает Data().resize(1, 1)
1269 Вызывает Data().append(s, s + len)
```

<a id="sym-1768814"></a>

## boost::wave::util::CowString::CowString

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1272 · function

```
boost::wave::util::CowString::CowString(size_type len,E c,const allocator_type & a)
```

AST · строки 1272–1276

```
1274 Операция — new(buf_) Storage(len + 1, c, a)
1275 Записывает в Refs() значение 1
```

<a id="sym-1768815"></a>

## boost::wave::util::CowString::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1278 · function

```
CowString & boost::wave::util::CowString::operator =(const CowString & rhs)
```

Границы Ctags · строки 1278–1296

```
1281 Если (--Refs() == 0)
1282   Вызывает Data().~Storage()
1283 Если (rhs.GetRefs() == (std::numeric_limits<RefCountType>::max)())
1286   Операция — new(buf_) Storage(rhs.Data())
1287   Записывает в Refs() значение 1
1289 Иначе
1291   Операция — new(buf_) Storage(rhs.Data(), flex_string_details::Shallow())
1292   Операция — ++Refs()
1294 Вызывает BOOST_ASSERT(Data().size() > 0)
1295 Возвращает *this
```

<a id="sym-1768816"></a>

## boost::wave::util::CowString::~CowString

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1298 · function

```
boost::wave::util::CowString::~CowString()
```

AST · строки 1298–1303

```
1300 Вызывает BOOST_ASSERT(Data().size() > 0)
1301 Если (--Refs() == 0)
1302   Вызывает Data().~Storage()
```

<a id="sym-1768817"></a>

## boost::wave::util::CowString::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1305 · function

```
iterator boost::wave::util::CowString::begin()
```

AST · строки 1305–1310

```
1307 Вызывает BOOST_ASSERT(Data().size() > 0)
1308 Вызывает MakeUnique()
1309 Возвращает Data().begin() + 1
```

<a id="sym-1768818"></a>

## boost::wave::util::CowString::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1312 · function

```
const_iterator boost::wave::util::CowString::begin() const
```

AST · строки 1312–1316

```
1314 Вызывает BOOST_ASSERT(Data().size() > 0)
1315 Возвращает Data().begin() + 1
```

<a id="sym-1768819"></a>

## boost::wave::util::CowString::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1318 · function

```
iterator boost::wave::util::CowString::end()
```

AST · строки 1318–1322

```
1320 Вызывает MakeUnique()
1321 Возвращает Data().end()
```

<a id="sym-1768820"></a>

## boost::wave::util::CowString::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1324 · function

```
const_iterator boost::wave::util::CowString::end() const
```

AST · строки 1324–1327

```
1326 Возвращает Data().end()
```

<a id="sym-1768821"></a>

## boost::wave::util::CowString::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1329 · function

```
size_type boost::wave::util::CowString::size() const
```

AST · строки 1329–1333

```
1331 Вызывает BOOST_ASSERT(Data().size() > 0)
1332 Возвращает Data().size() - 1
```

<a id="sym-1768822"></a>

## boost::wave::util::CowString::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1335 · function

```
size_type boost::wave::util::CowString::max_size() const
```

AST · строки 1335–1339

```
1337 Вызывает BOOST_ASSERT(Data().max_size() > 0)
1338 Возвращает Data().max_size() - 1
```

<a id="sym-1768823"></a>

## boost::wave::util::CowString::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1341 · function

```
size_type boost::wave::util::CowString::capacity() const
```

AST · строки 1341–1345

```
1343 Вызывает BOOST_ASSERT(Data().capacity() > 0)
1344 Возвращает Data().capacity() - 1
```

<a id="sym-1768824"></a>

## boost::wave::util::CowString::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1347 · function

```
void boost::wave::util::CowString::resize(size_type n,E c)
```

AST · строки 1347–1352

```
1349 Вызывает BOOST_ASSERT(Data().size() > 0)
1350 Вызывает MakeUnique()
1351 Вызывает Data().resize(n + 1, c)
```

<a id="sym-1768825"></a>

## boost::wave::util::CowString::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1355 · function

```
void boost::wave::util::CowString::append(FwdIterator b,FwdIterator e)
```

AST · строки 1355–1359

```
1357 Вызывает MakeUnique()
1358 Вызывает Data().append(b, e)
```

<a id="sym-1768826"></a>

## boost::wave::util::CowString::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1361 · function

```
void boost::wave::util::CowString::reserve(size_type res_arg)
```

AST · строки 1361–1366

```
1363 Если (capacity() > res_arg)
1363   Завершает вызов без значения
1364 Вызывает MakeUnique()
1365 Вызывает Data().reserve(res_arg + 1)
```

<a id="sym-1768827"></a>

## boost::wave::util::CowString::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1368 · function

```
void boost::wave::util::CowString::swap(CowString & rhs)
```

AST · строки 1368–1371

```
1370 Вызывает Data().swap(rhs.Data())
```

<a id="sym-1768828"></a>

## boost::wave::util::CowString::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1373 · function

```
const E * boost::wave::util::CowString::c_str() const
```

AST · строки 1373–1377

```
1375 Вызывает BOOST_ASSERT(Data().size() > 0)
1376 Возвращает Data().c_str() + 1
```

<a id="sym-1768829"></a>

## boost::wave::util::CowString::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1379 · function

```
const E * boost::wave::util::CowString::data() const
```

AST · строки 1379–1383

```
1381 Вызывает BOOST_ASSERT(Data().size() > 0)
1382 Возвращает Data().data() + 1
```

<a id="sym-1768830"></a>

## boost::wave::util::CowString::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1385 · function

```
allocator_type boost::wave::util::CowString::get_allocator() const
```

AST · строки 1385–1388

```
1387 Возвращает Data().get_allocator()
```

<a id="sym-1768831"></a>

## boost::wave::util::flex_string::Enforce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1405 · function

```
void boost::wave::util::flex_string::Enforce(bool condition,Exception *,const char * msg)
```

AST · строки 1405–1406

```
1406 Если (!condition)
1406   Вызывает boost::throw_exception(Exception(msg))
```

<a id="sym-1768832"></a>

## boost::wave::util::flex_string::Sane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1414 · function

```
bool boost::wave::util::flex_string::Sane() const
```

AST · строки 1414–1423

```
1416 Возвращает begin() <= end() && empty() == (size() == 0) && empty() == (begin() == end()) && size() <= max_size() && capacity() <= max_size() && size() <= capacity()
```

<a id="sym-1768833"></a>

## boost::wave::util::flex_string::Invariant::Invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1429 · function

```
boost::wave::util::flex_string::Invariant::Invariant(const flex_string & s)
```

AST · строки 1429–1432

```
1429 Инициализирует — : s_(s)
1431 Вызывает BOOST_ASSERT(s_.Sane())
```

<a id="sym-1768834"></a>

## boost::wave::util::flex_string::Invariant::~Invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1433 · function

```
boost::wave::util::flex_string::Invariant::~Invariant()
```

AST · строки 1433–1436

```
1435 Вызывает BOOST_ASSERT(s_.Sane())
```

<a id="sym-1768835"></a>

## boost::wave::util::flex_string::Invariant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1439 · prototype

```
Invariant & boost::wave::util::flex_string::Invariant::operator =(const Invariant &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768836"></a>

## boost::wave::util::flex_string::Min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1464 · function

```
size_type boost::wave::util::flex_string::Min(size_type lhs,size_type rhs)
```

AST · строки 1464–1465

```
1465 Возвращает lhs < rhs ? lhs : rhs
```

<a id="sym-1768837"></a>

## boost::wave::util::flex_string::Procust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1466 · function

```
void boost::wave::util::flex_string::Procust(size_type & n,size_type nmax)
```

AST · строки 1466–1467

```
1467 Если (n > nmax)
1467   Записывает в n значение nmax
```

<a id="sym-1768838"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1471 · function

```
boost::wave::util::flex_string::flex_string(const A & a=A ())
```

AST · строки 1471–1473

```
1472 Инициализирует — : Storage(a)
1473 Пустое тело функции.
```

<a id="sym-1768839"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1475 · function

```
boost::wave::util::flex_string::flex_string(const flex_string & str)
```

AST · строки 1475–1478

```
1476 Инициализирует — : Storage(str)
1477 Пустое тело функции.
```

<a id="sym-1768840"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1480 · function

```
boost::wave::util::flex_string::flex_string(const flex_string & str,size_type pos,size_type n=npos,const A & a=A ())
```

AST · строки 1480–1486

```
1482 Инициализирует — : Storage(a)
1484 Вызывает Enforce(pos <= str.size(), (std::out_of_range*)0, "")
1485 Вызывает assign(str, pos, n)
```

<a id="sym-1768841"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1488 · function

```
boost::wave::util::flex_string::flex_string(const value_type * s,const A & a=A ())
```

AST · строки 1488–1490

```
1489 Инициализирует — : Storage(s, traits_type::length(s), a)
1490 Пустое тело функции.
```

<a id="sym-1768842"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1492 · function

```
boost::wave::util::flex_string::flex_string(const value_type * s,size_type n,const A & a=A ())
```

AST · строки 1492–1494

```
1493 Инициализирует — : Storage(s, n, a)
1494 Пустое тело функции.
```

<a id="sym-1768843"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1496 · function

```
boost::wave::util::flex_string::flex_string(size_type n,value_type c,const A & a=A ())
```

AST · строки 1496–1498

```
1497 Инициализирует — : Storage(n, c, a)
1498 Пустое тело функции.
```

<a id="sym-1768844"></a>

## boost::wave::util::flex_string::flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1501 · function

```
boost::wave::util::flex_string::flex_string(InputIterator begin,InputIterator end,const A & a=A ())
```

AST · строки 1501–1505

```
1502 Инициализирует — : Storage(a)
1504 Вызывает assign(begin, end)
```

<a id="sym-1768845"></a>

## boost::wave::util::flex_string::~flex_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1507 · function

```
boost::wave::util::flex_string::~flex_string()
```

AST · строки 1507–1508

```
1508 Пустое тело функции.
```

<a id="sym-1768846"></a>

## boost::wave::util::flex_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1510 · function

```
flex_string & boost::wave::util::flex_string::operator =(const flex_string & str)
```

Границы Ctags · строки 1510–1517

```
1512 Если (this != &str)
1513   Объявляет — Storage& s = *this;
1514   Записывает в s значение str
1516 Возвращает *this
```

<a id="sym-1768847"></a>

## boost::wave::util::flex_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1519 · function

```
flex_string & boost::wave::util::flex_string::operator =(const value_type * s)
```

Границы Ctags · строки 1519–1523

```
1521 Вызывает assign(s)
1522 Возвращает *this
```

<a id="sym-1768848"></a>

## boost::wave::util::flex_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1525 · function

```
flex_string & boost::wave::util::flex_string::operator =(value_type c)
```

Границы Ctags · строки 1525–1529

```
1527 Вызывает assign(1, c)
1528 Возвращает *this
```

<a id="sym-1768849"></a>

## boost::wave::util::flex_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1532 · function

```
iterator boost::wave::util::flex_string::begin()
```

Возвращает результат Storage::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1532–1533

```
1533 Возвращает Storage::begin()
```

<a id="sym-1768850"></a>

## boost::wave::util::flex_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1535 · function

```
const_iterator boost::wave::util::flex_string::begin() const
```

Возвращает результат Storage::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1536

```
1536 Возвращает Storage::begin()
```

<a id="sym-1768851"></a>

## boost::wave::util::flex_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1538 · function

```
iterator boost::wave::util::flex_string::end()
```

Возвращает результат Storage::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1538–1539

```
1539 Возвращает Storage::end()
```

<a id="sym-1768852"></a>

## boost::wave::util::flex_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1541 · function

```
const_iterator boost::wave::util::flex_string::end() const
```

Возвращает результат Storage::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1542

```
1542 Возвращает Storage::end()
```

<a id="sym-1768853"></a>

## boost::wave::util::flex_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1544 · function

```
reverse_iterator boost::wave::util::flex_string::rbegin()
```

AST · строки 1544–1545

```
1545 Возвращает reverse_iterator(end())
```

<a id="sym-1768854"></a>

## boost::wave::util::flex_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1547 · function

```
const_reverse_iterator boost::wave::util::flex_string::rbegin() const
```

AST · строки 1547–1548

```
1548 Возвращает const_reverse_iterator(end())
```

<a id="sym-1768855"></a>

## boost::wave::util::flex_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1550 · function

```
reverse_iterator boost::wave::util::flex_string::rend()
```

AST · строки 1550–1551

```
1551 Возвращает reverse_iterator(begin())
```

<a id="sym-1768856"></a>

## boost::wave::util::flex_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1553 · function

```
const_reverse_iterator boost::wave::util::flex_string::rend() const
```

AST · строки 1553–1554

```
1554 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1768857"></a>

## boost::wave::util::flex_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1559 · function

```
value_type & boost::wave::util::flex_string::back()
```

Границы Ctags · строки 1559–1559

```
1559 Возвращает *(begin()+size()-1)
```

<a id="sym-1768858"></a>

## boost::wave::util::flex_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1560 · function

```
value_type const & boost::wave::util::flex_string::back() const
```

Границы Ctags · строки 1560–1560

```
1560 Возвращает *(begin()+size()-1)
```

<a id="sym-1768859"></a>

## boost::wave::util::flex_string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1564 · function

```
size_type boost::wave::util::flex_string::size() const
```

Возвращает результат Storage::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1564–1565

```
1565 Возвращает Storage::size()
```

<a id="sym-1768860"></a>

## boost::wave::util::flex_string::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1567 · function

```
size_type boost::wave::util::flex_string::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1567–1568

```
1568 Возвращает size()
```

<a id="sym-1768861"></a>

## boost::wave::util::flex_string::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1570 · function

```
size_type boost::wave::util::flex_string::max_size() const
```

Возвращает результат Storage::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1571

```
1571 Возвращает Storage::max_size()
```

<a id="sym-1768862"></a>

## boost::wave::util::flex_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1573 · function

```
void boost::wave::util::flex_string::resize(size_type n,value_type c)
```

Передаёт управление Storage::resize с аргументами n, c. Сам вызов записан как отдельная инструкция.

AST · строки 1573–1574

```
1574 Вызывает Storage::resize(n, c)
```

<a id="sym-1768863"></a>

## boost::wave::util::flex_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1576 · function

```
void boost::wave::util::flex_string::resize(size_type n)
```

AST · строки 1576–1577

```
1577 Вызывает resize(n, value_type())
```

<a id="sym-1768864"></a>

## boost::wave::util::flex_string::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1579 · function

```
size_type boost::wave::util::flex_string::capacity() const
```

Возвращает результат Storage::capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1579–1580

```
1580 Возвращает Storage::capacity()
```

<a id="sym-1768865"></a>

## boost::wave::util::flex_string::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1582 · function

```
void boost::wave::util::flex_string::reserve(size_type res_arg=0)
```

AST · строки 1582–1586

```
1584 Вызывает Enforce(res_arg <= max_size(), (std::length_error*)0, "")
1585 Вызывает Storage::reserve(res_arg)
```

<a id="sym-1768866"></a>

## boost::wave::util::flex_string::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1588 · function

```
void boost::wave::util::flex_string::clear()
```

Передаёт управление resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1588–1589

```
1589 Вызывает resize(0)
```

<a id="sym-1768867"></a>

## boost::wave::util::flex_string::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1591 · function

```
bool boost::wave::util::flex_string::empty() const
```

AST · строки 1591–1592

```
1592 Возвращает size() == 0
```

<a id="sym-1768868"></a>

## boost::wave::util::flex_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1595 · function

```
const_reference boost::wave::util::flex_string::operator [](size_type pos) const
```

AST · строки 1595–1596

```
1596 Возвращает *(begin() + pos)
```

<a id="sym-1768869"></a>

## boost::wave::util::flex_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1598 · function

```
reference boost::wave::util::flex_string::operator [](size_type pos)
```

AST · строки 1598–1599

```
1599 Возвращает *(begin() + pos)
```

<a id="sym-1768870"></a>

## boost::wave::util::flex_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1601 · function

```
const_reference boost::wave::util::flex_string::at(size_type n) const
```

AST · строки 1601–1605

```
1603 Вызывает Enforce(n < size(), (std::out_of_range*)0, "")
1604 Возвращает (*this)[n]
```

<a id="sym-1768871"></a>

## boost::wave::util::flex_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1607 · function

```
reference boost::wave::util::flex_string::at(size_type n)
```

AST · строки 1607–1611

```
1609 Вызывает Enforce(n < size(), (std::out_of_range*)0, "")
1610 Возвращает (*this)[n]
```

<a id="sym-1768872"></a>

## boost::wave::util::flex_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1614 · function

```
flex_string & boost::wave::util::flex_string::operator +=(const flex_string & str)
```

Возвращает результат append с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1614–1615

```
1615 Возвращает append(str)
```

<a id="sym-1768873"></a>

## boost::wave::util::flex_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1617 · function

```
flex_string & boost::wave::util::flex_string::operator +=(const value_type * s)
```

Возвращает результат append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1617–1618

```
1618 Возвращает append(s)
```

<a id="sym-1768874"></a>

## boost::wave::util::flex_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1620 · function

```
flex_string & boost::wave::util::flex_string::operator +=(value_type c)
```

Границы Ctags · строки 1620–1624

```
1622 Вызывает push_back(c)
1623 Возвращает *this
```

<a id="sym-1768875"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1626 · function

```
flex_string & boost::wave::util::flex_string::append(const flex_string & str)
```

Возвращает результат append с аргументами str, 0, npos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1626–1627

```
1627 Возвращает append(str, 0, npos)
```

<a id="sym-1768876"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1629 · function

```
flex_string & boost::wave::util::flex_string::append(const flex_string & str,const size_type pos,size_type n)
```

Границы Ctags · строки 1629–1636

```
1632 Объявляет — const size_type sz = str.size();
1633 Вызывает Enforce(pos <= sz, (std::out_of_range*)0, "")
1634 Вызывает Procust(n, sz - pos)
1635 Возвращает append(str.c_str() + pos, n)
```

<a id="sym-1768877"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1638 · function

```
flex_string & boost::wave::util::flex_string::append(const value_type * s,const size_type n)
```

Границы Ctags · строки 1638–1651

```
1640 Ветка препроцессора — #ifndef NDEBUG
1641   Объявляет — Invariant checker(*this);
1643 Если (IsAliasedRange(s, s + n))
1645   Объявляет — const size_type offset = s - &*begin();
1646   Вызывает Storage::reserve(size() + n)
1647   Записывает в s значение &*begin() + offset
1649 Вызывает Storage::append(s, s+ n)
1650 Возвращает *this
```

<a id="sym-1768878"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1653 · function

```
flex_string & boost::wave::util::flex_string::append(const value_type * s)
```

Границы Ctags · строки 1653–1654

```
1654 Возвращает append(s, traits_type::length(s))
```

<a id="sym-1768879"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1656 · function

```
flex_string & boost::wave::util::flex_string::append(size_type n,value_type c)
```

Границы Ctags · строки 1656–1660

```
1658 Вызывает resize(size() + n, c)
1659 Возвращает *this
```

<a id="sym-1768880"></a>

## boost::wave::util::flex_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1663 · function

```
flex_string & boost::wave::util::flex_string::append(InputIterator first,InputIterator last)
```

Границы Ctags · строки 1663–1667

```
1665 Вызывает insert(end(), first, last)
1666 Возвращает *this
```

<a id="sym-1768881"></a>

## boost::wave::util::flex_string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1669 · function

```
void boost::wave::util::flex_string::push_back(value_type c)
```

AST · строки 1669–1677

```
1671 Объявляет — const size_type cap = capacity();
1672 Если (size() == cap)
1674   Вызывает reserve(cap << 1u)
1676 Вызывает Storage::append(&c, &c + 1)
```

<a id="sym-1768882"></a>

## boost::wave::util::flex_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1679 · function

```
flex_string & boost::wave::util::flex_string::assign(const flex_string & str)
```

Границы Ctags · строки 1679–1683

```
1681 Если (&str == this)
1681   Возвращает *this
1682 Возвращает assign(str.data(), str.size())
```

<a id="sym-1768883"></a>

## boost::wave::util::flex_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1685 · function

```
flex_string & boost::wave::util::flex_string::assign(const flex_string & str,size_type pos,size_type n)
```

Границы Ctags · строки 1685–1692

```
1688 Объявляет — const size_type sz = str.size();
1689 Вызывает Enforce(pos <= str.size(), (std::out_of_range*)0, "")
1690 Вызывает Procust(n, sz - pos)
1691 Возвращает assign(str.data() + pos, n)
```

<a id="sym-1768884"></a>

## boost::wave::util::flex_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1694 · function

```
flex_string & boost::wave::util::flex_string::assign(const value_type * s,size_type n)
```

Границы Ctags · строки 1694–1711

```
1696 Ветка препроцессора — #ifndef NDEBUG
1697   Объявляет — Invariant checker(*this);
1699 Если (size() >= n)
1701   Вызывает std::copy(s, s + n, begin())
1702   Вызывает resize(n)
1704 Иначе
1706   Объявляет — const value_type *const s2 = s + size();
1707   Вызывает std::copy(s, s2, begin())
1708   Вызывает append(s2, n - size())
1710 Возвращает *this
```

<a id="sym-1768885"></a>

## boost::wave::util::flex_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1713 · function

```
flex_string & boost::wave::util::flex_string::assign(const value_type * s)
```

Границы Ctags · строки 1713–1714

```
1714 Возвращает assign(s, traits_type::length(s))
```

<a id="sym-1768886"></a>

## boost::wave::util::flex_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1717 · function

```
flex_string & boost::wave::util::flex_string::assign(ItOrLength first_or_n,ItOrChar last_or_c)
```

Границы Ctags · строки 1717–1718

```
1718 Возвращает replace(begin(), end(), first_or_n, last_or_c)
```

<a id="sym-1768887"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1720 · function

```
flex_string & boost::wave::util::flex_string::insert(size_type pos1,const flex_string & str)
```

Границы Ctags · строки 1720–1721

```
1721 Возвращает insert(pos1, str.data(), str.size())
```

<a id="sym-1768888"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1723 · function

```
flex_string & boost::wave::util::flex_string::insert(size_type pos1,const flex_string & str,size_type pos2,size_type n)
```

Границы Ctags · строки 1723–1729

```
1726 Вызывает Enforce(pos2 <= str.length(), (std::out_of_range*)0, "")
1727 Вызывает Procust(n, str.length() - pos2)
1728 Возвращает insert(pos1, str.data() + pos2, n)
```

<a id="sym-1768889"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1731 · function

```
flex_string & boost::wave::util::flex_string::insert(size_type pos,const value_type * s,size_type n)
```

Границы Ctags · строки 1731–1736

```
1733 Вызывает Enforce(pos <= length(), (std::out_of_range*)0, "")
1734 Вызывает insert(begin() + pos, s, s + n)
1735 Возвращает *this
```

<a id="sym-1768890"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1738 · function

```
flex_string & boost::wave::util::flex_string::insert(size_type pos,const value_type * s)
```

Границы Ctags · строки 1738–1739

```
1739 Возвращает insert(pos, s, traits_type::length(s))
```

<a id="sym-1768891"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1741 · function

```
flex_string & boost::wave::util::flex_string::insert(size_type pos,size_type n,value_type c)
```

Границы Ctags · строки 1741–1746

```
1743 Вызывает Enforce(pos <= length(), (std::out_of_range*)0, "")
1744 Вызывает insert(begin() + pos, n, c)
1745 Возвращает *this
```

<a id="sym-1768892"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1748 · function

```
iterator boost::wave::util::flex_string::insert(iterator p,value_type c=value_type ())
```

AST · строки 1748–1753

```
1750 Объявляет — const size_type pos = p - begin();
1751 Вызывает insert(pos, &c, 1)
1752 Возвращает begin() + pos
```

<a id="sym-1768893"></a>

## boost::wave::util::flex_string::DereferenceValidIterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1762 · function

```
const typename std::iterator_traits<Iterator>::value_type * boost::wave::util::flex_string::DereferenceValidIterator(Iterator it) const
```

AST · строки 1762–1765

```
1764 Возвращает &*it
```

<a id="sym-1768894"></a>

## boost::wave::util::flex_string::DereferenceValidIterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1772 · function

```
const typename std::iterator_traits<Iterator>::value_type * boost::wave::util::flex_string::DereferenceValidIterator(std::reverse_iterator<Iterator> it) const
```

AST · строки 1772–1775

```
1774 Возвращает &*--it
```

<a id="sym-1768895"></a>

## boost::wave::util::flex_string::IsAliasedRange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1783 · function

```
bool boost::wave::util::flex_string::IsAliasedRange(Iterator beginIterator,Iterator endIterator)
```

AST · строки 1783–1799

```
1785 Если (!empty() && beginIterator != endIterator)
1787   Операция — typedef const typename std::iterator_traits<Iterator>::value_type * value_pointer;
1790   Объявляет — value_pointer myBegin(&*begin());
1791   Объявляет — value_pointer myEnd(&*begin() + size());
1792   Объявляет — value_pointer rangeBegin(DereferenceValidIterator(beginIterator));
1794   Объявляет — const std::less_equal<value_pointer> less_equal = std::less_equal<value_pointer>();
1795   Если (less_equal(myBegin, rangeBegin) && less_equal(rangeBegin, myEnd))
1796     Возвращает true
1798 Возвращает false
```

<a id="sym-1768896"></a>

## boost::wave::util::flex_string::InsertImplDiscr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1803 · function

```
flex_string & boost::wave::util::flex_string::InsertImplDiscr(iterator p,size_type n,value_type c,Selector<1>)
```

Границы Ctags · строки 1803–1837

```
1806 Ветка препроцессора — #ifndef NDEBUG
1807   Объявляет — Invariant checker(*this);
1809 Вызывает BOOST_ASSERT(begin() <= p && p <= end())
1810 Объявляет — const size_type insertOffset(p - begin());
1811 Объявляет — const size_type originalSize(size());
1812 Если (n < originalSize - insertOffset)
1818   Вызывает append(n, value_type(0))
1819   Операция — value_type* begin(&*begin())
1820   Вызывает flex_string_details::pod_move(begin + insertOffset, begin + originalSize, begin + insertOffset + n)
1822   Вызывает std::fill(begin + insertOffset, begin + insertOffset + n, c)
1824 Иначе
1830   Вызывает append(n, c)
1831   Операция — value_type* begin(&*begin())
1832   Вызывает flex_string_details::pod_copy(begin + insertOffset, begin + originalSize, begin + insertOffset + n)
1834   Вызывает std::fill(begin + insertOffset, begin + originalSize, c)
1836 Возвращает *this
```

<a id="sym-1768897"></a>

## boost::wave::util::flex_string::InsertImplDiscr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1840 · function

```
flex_string & boost::wave::util::flex_string::InsertImplDiscr(iterator i,InputIterator b,InputIterator e,Selector<0>)
```

Границы Ctags с фрагментами · строки 1840–1846

```
1843 Фрагмент с неоднозначным синтаксисом — InsertImpl(i, b, e, typename std::iterator_traits<InputIterator>::iterator_category())
1844 Операция — ;
1845 Возвращает *this
```

<a id="sym-1768898"></a>

## boost::wave::util::flex_string::InsertImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1849 · function

```
void boost::wave::util::flex_string::InsertImpl(iterator i,FwdIterator s1,FwdIterator s2,std::forward_iterator_tag)
```

AST с фрагментами · строки 1849–1906

```
1852 Если (s1 == s2)
1855   Завершает вызов без значения
1858 Если (IsAliasedRange(s1, s2))
1862   Объявляет — const flex_string temporary(s1, s2);
1863   Вызывает InsertImpl(i, temporary.begin(), temporary.end(), typename std::iterator_traits<FwdIterator>::iterator_category())
1865   Завершает вызов без значения
1868 Ветка препроцессора — #ifndef NDEBUG
1869   Объявляет — Invariant checker(*this);
1871 Объявляет — const size_type pos = i - begin();
1872 Объявляет — const typename std::iterator_traits<FwdIterator>::difference_type n2 = std::distance(s1, s2);
1875 Вызывает BOOST_ASSERT(n2 >= 0)
1876 Объявляет — using namespace flex_string_details;
1877 Вызывает BOOST_ASSERT(pos <= size())
1879 Объявляет — const typename std::iterator_traits<FwdIterator>::difference_type maxn2 = capacity() - size();
1881 Если (maxn2 < n2)
1884   Вызывает BOOST_ASSERT(!IsAliasedRange(s1, s2))
1885   Вызывает reserve(size() + n2)
1886   Записывает в i значение begin() + pos
1888 Если (pos + n2 <= size())
1890   Объявляет — const iterator tailBegin = end() - n2;
1891   Вызывает Storage::append(tailBegin, tailBegin + n2)
1892   Вызывает std::copy(reverse_iterator(tailBegin), reverse_iterator(i), reverse_iterator(tailBegin + n2))
1894   Вызывает std::copy(s1, s2, i)
1896 Иначе
1898   Объявляет — FwdIterator t = s1;
1899   Объявляет — const size_type old_size = size();
1900   Вызывает std::advance(t, old_size - pos)
1901   Вызывает BOOST_ASSERT(std::distance(t, s2) >= 0)
1902   Вызывает Storage::append(t, s2)
1903   Вызывает Storage::append(data() + pos, data() + old_size)
1904   Вызывает std::copy(s1, t, i)
```

<a id="sym-1768899"></a>

## boost::wave::util::flex_string::InsertImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1909 · function

```
void boost::wave::util::flex_string::InsertImpl(iterator insertPosition,InputIterator inputBegin,InputIterator inputEnd,std::input_iterator_tag)
```

AST · строки 1909–1920

```
1913 Объявляет — flex_string temporary(begin(), insertPosition);
1914 Цикл — for (; inputBegin != inputEnd; ++inputBegin)
1916   Вызывает temporary.push_back(*inputBegin)
1918 Вызывает temporary.append(insertPosition, end())
1919 Вызывает swap(temporary)
```

<a id="sym-1768900"></a>

## boost::wave::util::flex_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1924 · function

```
void boost::wave::util::flex_string::insert(iterator p,ItOrLength first_or_n,ItOrChar last_or_c)
```

AST · строки 1924–1928

```
1926 Объявляет — Selector<std::numeric_limits<ItOrLength>::is_specialized> sel;
1927 Вызывает InsertImplDiscr(p, first_or_n, last_or_c, sel)
```

<a id="sym-1768901"></a>

## boost::wave::util::flex_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1930 · function

```
flex_string & boost::wave::util::flex_string::erase(size_type pos=0,size_type n=npos)
```

Границы Ctags · строки 1930–1940

```
1932 Ветка препроцессора — #ifndef NDEBUG
1933   Объявляет — Invariant checker(*this);
1935 Вызывает Enforce(pos <= length(), (std::out_of_range*)0, "")
1936 Вызывает Procust(n, length() - pos)
1937 Вызывает std::copy(begin() + pos + n, end(), begin() + pos)
1938 Вызывает resize(length() - n)
1939 Возвращает *this
```

<a id="sym-1768902"></a>

## boost::wave::util::flex_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1942 · function

```
iterator boost::wave::util::flex_string::erase(iterator position)
```

AST · строки 1942–1947

```
1944 Объявляет — const size_type pos(position - begin());
1945 Вызывает erase(pos, 1)
1946 Возвращает begin() + pos
```

<a id="sym-1768903"></a>

## boost::wave::util::flex_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1949 · function

```
iterator boost::wave::util::flex_string::erase(iterator first,iterator last)
```

AST · строки 1949–1954

```
1951 Объявляет — const size_type pos(first - begin());
1952 Вызывает erase(pos, last - first)
1953 Возвращает begin() + pos
```

<a id="sym-1768904"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1957 · function

```
flex_string & boost::wave::util::flex_string::replace(size_type pos1,size_type n1,const flex_string & str)
```

Возвращает результат replace с аргументами pos1, n1, str, 0, npos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1957–1958

```
1958 Возвращает replace(pos1, n1, str, 0, npos)
```

<a id="sym-1768905"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1962 · function

```
flex_string & boost::wave::util::flex_string::replace(size_type pos1,size_type n1,const flex_string & str,size_type pos2,size_type n2)
```

Границы Ctags · строки 1962–1968

```
1965 Вызывает Enforce(pos2 <= str.length(), (std::out_of_range*)0, "")
1966 Возвращает replace(pos1, n1, str.data() + pos2, Min(n2, str.size() - pos2))
```

<a id="sym-1768906"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1971 · function

```
flex_string & boost::wave::util::flex_string::replace(size_type pos,size_type n1,const value_type * s)
```

Границы Ctags · строки 1971–1972

```
1972 Возвращает replace(pos, n1, s, traits_type::length(s))
```

<a id="sym-1768907"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1980 · function

```
flex_string & boost::wave::util::flex_string::replace(size_type pos,size_type n1,StrOrLength s_or_n2,NumOrChar n_or_c)
```

Границы Ctags · строки 1980–1990

```
1983 Ветка препроцессора — #ifndef NDEBUG
1984   Объявляет — Invariant checker(*this);
1986 Вызывает Enforce(pos <= size(), (std::out_of_range*)0, "")
1987 Вызывает Procust(n1, length() - pos)
1988 Объявляет — const iterator b = begin() + pos;
1989 Возвращает replace(b, b + n1, s_or_n2, n_or_c)
```

<a id="sym-1768908"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1992 · function

```
flex_string & boost::wave::util::flex_string::replace(iterator i1,iterator i2,const flex_string & str)
```

Границы Ctags · строки 1992–1993

```
1993 Возвращает replace(i1, i2, str.c_str(), str.length())
```

<a id="sym-1768909"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1995 · function

```
flex_string & boost::wave::util::flex_string::replace(iterator i1,iterator i2,const value_type * s)
```

Границы Ctags · строки 1995–1996

```
1996 Возвращает replace(i1, i2, s, traits_type::length(s))
```

<a id="sym-1768910"></a>

## boost::wave::util::flex_string::ReplaceImplDiscr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 1999 · function

```
flex_string & boost::wave::util::flex_string::ReplaceImplDiscr(iterator i1,iterator i2,const value_type * s,size_type n,Selector<2>)
```

Границы Ctags · строки 1999–2006

```
2002 Вызывает BOOST_ASSERT(i1 <= i2)
2003 Вызывает BOOST_ASSERT(begin() <= i1 && i1 <= end())
2004 Вызывает BOOST_ASSERT(begin() <= i2 && i2 <= end())
2005 Возвращает replace(i1, i2, s, s + n)
```

<a id="sym-1768911"></a>

## boost::wave::util::flex_string::ReplaceImplDiscr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2008 · function

```
flex_string & boost::wave::util::flex_string::ReplaceImplDiscr(iterator i1,iterator i2,size_type n2,value_type c,Selector<1>)
```

Границы Ctags · строки 2008–2023

```
2011 Объявляет — const size_type n1 = i2 - i1;
2012 Если (n1 > n2)
2014   Вызывает std::fill(i1, i1 + n2, c)
2015   Вызывает erase(i1 + n2, i2)
2017 Иначе
2019   Вызывает std::fill(i1, i2, c)
2020   Вызывает insert(i2, n2 - n1, c)
2022 Возвращает *this
```

<a id="sym-1768912"></a>

## boost::wave::util::flex_string::ReplaceImplDiscr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2026 · function

```
flex_string & boost::wave::util::flex_string::ReplaceImplDiscr(iterator i1,iterator i2,InputIterator b,InputIterator e,Selector<0>)
```

Границы Ctags с фрагментами · строки 2026–2032

```
2029 Фрагмент с неоднозначным синтаксисом — ReplaceImpl(i1, i2, b, e, typename std::iterator_traits<InputIterator>::iterator_category())
2030 Операция — ;
2031 Возвращает *this
```

<a id="sym-1768913"></a>

## boost::wave::util::flex_string::ReplaceImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2035 · function

```
void boost::wave::util::flex_string::ReplaceImpl(iterator i1,iterator i2,FwdIterator s1,FwdIterator s2,std::forward_iterator_tag)
```

AST · строки 2035–2071

```
2038 Ветка препроцессора — #ifndef NDEBUG
2039   Объявляет — Invariant checker(*this);
2041 Объявляет — const typename std::iterator_traits<iterator>::difference_type n1 = i2 - i1;
2043 Вызывает BOOST_ASSERT(n1 >= 0)
2044 Объявляет — const typename std::iterator_traits<FwdIterator>::difference_type n2 = std::distance(s1, s2);
2046 Вызывает BOOST_ASSERT(n2 >= 0)
2048 Если (IsAliasedRange(s1, s2))
2051   Объявляет — flex_string temporary;
2052   Вызывает temporary.reserve(size() - n1 + n2)
2053   Вызывает temporary.append(begin(), i1).append(s1, s2).append(i2, end())
2054   Вызывает swap(temporary)
2055   Завершает вызов без значения
2058 Если (n1 > n2)
2061   Вызывает std::copy(s1, s2, i1)
2062   Вызывает erase(i1 + n2, i2)
2064 Иначе
2067   Вызывает flex_string_details::copy_n(s1, n1, i1)
2068   Вызывает std::advance(s1, n1)
2069   Вызывает insert(i2, s1, s2)
```

<a id="sym-1768914"></a>

## boost::wave::util::flex_string::ReplaceImpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2074 · function

```
void boost::wave::util::flex_string::ReplaceImpl(iterator i1,iterator i2,InputIterator b,InputIterator e,std::input_iterator_tag)
```

AST · строки 2074–2080

```
2077 Объявляет — flex_string temp(begin(), i1);
2078 Вызывает temp.append(b, e).append(i2, end())
2079 Вызывает swap(temp)
```

<a id="sym-1768915"></a>

## boost::wave::util::flex_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2084 · function

```
flex_string & boost::wave::util::flex_string::replace(iterator i1,iterator i2,T1 first_or_n_or_s,T2 last_or_c_or_n)
```

Границы Ctags · строки 2084–2092

```
2087 Объявляет — const bool num1 = std::numeric_limits<T1>::is_specialized, num2 = std::numeric_limits<T2>::is_specialized;
2090 Возвращает ReplaceImplDiscr(i1, i2, first_or_n_or_s, last_or_c_or_n, Selector<num1 ? (num2 ? 1 : -1) : (num2 ? 2 : 0)>())
```

<a id="sym-1768916"></a>

## boost::wave::util::flex_string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2094 · function

```
size_type boost::wave::util::flex_string::copy(value_type * s,size_type n,size_type pos=0) const
```

AST · строки 2094–2104

```
2096 Вызывает Enforce(pos <= size(), (std::out_of_range*)0, "")
2097 Записывает в n значение Min(n, size() - pos)
2099 Вызывает flex_string_details::pod_copy( &*begin() + pos, &*begin() + pos + n, s)
2103 Возвращает n
```

<a id="sym-1768917"></a>

## boost::wave::util::flex_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2106 · function

```
void boost::wave::util::flex_string::swap(flex_string & rhs)
```

AST · строки 2106–2110

```
2108 Объявляет — Storage& srhs = rhs;
2109 Вызывает this->Storage::swap(srhs)
```

<a id="sym-1768918"></a>

## boost::wave::util::flex_string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2113 · function

```
const value_type * boost::wave::util::flex_string::c_str() const
```

Возвращает результат Storage::c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2113–2114

```
2114 Возвращает Storage::c_str()
```

<a id="sym-1768919"></a>

## boost::wave::util::flex_string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2116 · function

```
const value_type * boost::wave::util::flex_string::data() const
```

Возвращает результат Storage::data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2116–2117

```
2117 Возвращает Storage::data()
```

<a id="sym-1768920"></a>

## boost::wave::util::flex_string::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2119 · function

```
allocator_type boost::wave::util::flex_string::get_allocator() const
```

Возвращает результат Storage::get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2119–2120

```
2120 Возвращает Storage::get_allocator()
```

<a id="sym-1768921"></a>

## boost::wave::util::flex_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2122 · function

```
size_type boost::wave::util::flex_string::find(const flex_string & str,size_type pos=0) const
```

AST · строки 2122–2123

```
2123 Возвращает find(str.data(), pos, str.length())
```

<a id="sym-1768922"></a>

## boost::wave::util::flex_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2125 · function

```
size_type boost::wave::util::flex_string::find(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2125–2138

```
2127 Объявляет — const size_type size_(size());
2128 Если (n + pos > size_)
2129   Возвращает npos
2130 Цикл — for (; pos < size_; ++pos)
2132   Если (traits_type::compare(&*begin() + pos, s, n) == 0)
2134     Возвращает pos
2137 Возвращает npos
```

<a id="sym-1768923"></a>

## boost::wave::util::flex_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2140 · function

```
size_type boost::wave::util::flex_string::find(const value_type * s,size_type pos=0) const
```

AST · строки 2140–2141

```
2141 Возвращает find(s, pos, traits_type::length(s))
```

<a id="sym-1768924"></a>

## boost::wave::util::flex_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2143 · function

```
size_type boost::wave::util::flex_string::find(value_type c,size_type pos=0) const
```

Возвращает результат find с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2143–2144

```
2144 Возвращает find(&c, pos, 1)
```

<a id="sym-1768925"></a>

## boost::wave::util::flex_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2146 · function

```
size_type boost::wave::util::flex_string::rfind(const flex_string & str,size_type pos=npos) const
```

AST · строки 2146–2147

```
2147 Возвращает rfind(str.c_str(), pos, str.length())
```

<a id="sym-1768926"></a>

## boost::wave::util::flex_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2149 · function

```
size_type boost::wave::util::flex_string::rfind(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2149–2166

```
2151 Если (n > length())
2151   Возвращает npos
2152 Записывает в pos значение Min(pos, length() - n)
2153 Если (n == 0)
2153   Возвращает pos
2155 Объявляет — const_iterator i(begin() + pos);
2156 Цикл — for (; ; --i)
2158   Если (traits_type::eq(*i, *s) && traits_type::compare(&*i, s, n) == 0)
2161     Возвращает i - begin()
2163   Если (i == begin())
2163     Выходит из ближайшего цикла или switch — break;
2165 Возвращает npos
```

<a id="sym-1768927"></a>

## boost::wave::util::flex_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2168 · function

```
size_type boost::wave::util::flex_string::rfind(const value_type * s,size_type pos=npos) const
```

AST · строки 2168–2169

```
2169 Возвращает rfind(s, pos, traits_type::length(s))
```

<a id="sym-1768928"></a>

## boost::wave::util::flex_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2171 · function

```
size_type boost::wave::util::flex_string::rfind(value_type c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2171–2172

```
2172 Возвращает rfind(&c, pos, 1)
```

<a id="sym-1768929"></a>

## boost::wave::util::flex_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2174 · function

```
size_type boost::wave::util::flex_string::find_first_of(const flex_string & str,size_type pos=0) const
```

AST · строки 2174–2175

```
2175 Возвращает find_first_of(str.c_str(), pos, str.length())
```

<a id="sym-1768930"></a>

## boost::wave::util::flex_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2177 · function

```
size_type boost::wave::util::flex_string::find_first_of(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2177–2191

```
2180 Если (pos > length() || n == 0)
2180   Возвращает npos
2181 Объявляет — const_iterator i(begin() + pos), finish(end());
2183 Цикл — for (; i != finish; ++i)
2185   Если (traits_type::find(s, n, *i) != 0)
2187     Возвращает i - begin()
2190 Возвращает npos
```

<a id="sym-1768931"></a>

## boost::wave::util::flex_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2193 · function

```
size_type boost::wave::util::flex_string::find_first_of(const value_type * s,size_type pos=0) const
```

AST · строки 2193–2194

```
2194 Возвращает find_first_of(s, pos, traits_type::length(s))
```

<a id="sym-1768932"></a>

## boost::wave::util::flex_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2196 · function

```
size_type boost::wave::util::flex_string::find_first_of(value_type c,size_type pos=0) const
```

Возвращает результат find_first_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2196–2197

```
2197 Возвращает find_first_of(&c, pos, 1)
```

<a id="sym-1768933"></a>

## boost::wave::util::flex_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2199 · function

```
size_type boost::wave::util::flex_string::find_last_of(const flex_string & str,size_type pos=npos) const
```

AST · строки 2199–2201

```
2201 Возвращает find_last_of(str.c_str(), pos, str.length())
```

<a id="sym-1768934"></a>

## boost::wave::util::flex_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2203 · function

```
size_type boost::wave::util::flex_string::find_last_of(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2203–2220

```
2206 Если (!empty() && n > 0)
2208   Записывает в pos значение Min(pos, length() - 1)
2209   Объявляет — const_iterator i(begin() + pos);
2210   Цикл — for (;; --i)
2212     Если (traits_type::find(s, n, *i) != 0)
2214       Возвращает i - begin()
2216     Если (i == begin())
2216       Выходит из ближайшего цикла или switch — break;
2219 Возвращает npos
```

<a id="sym-1768935"></a>

## boost::wave::util::flex_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2222 · function

```
size_type boost::wave::util::flex_string::find_last_of(const value_type * s,size_type pos=npos) const
```

AST · строки 2222–2224

```
2224 Возвращает find_last_of(s, pos, traits_type::length(s))
```

<a id="sym-1768936"></a>

## boost::wave::util::flex_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2226 · function

```
size_type boost::wave::util::flex_string::find_last_of(value_type c,size_type pos=npos) const
```

Возвращает результат find_last_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2226–2227

```
2227 Возвращает find_last_of(&c, pos, 1)
```

<a id="sym-1768937"></a>

## boost::wave::util::flex_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2229 · function

```
size_type boost::wave::util::flex_string::find_first_not_of(const flex_string & str,size_type pos=0) const
```

AST · строки 2229–2231

```
2231 Возвращает find_first_not_of(str.data(), pos, str.size())
```

<a id="sym-1768938"></a>

## boost::wave::util::flex_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2233 · function

```
size_type boost::wave::util::flex_string::find_first_not_of(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2233–2250

```
2236 Если (pos < length())
2238   Объявляет — const_iterator i(begin() + pos), finish(end());
2241   Цикл — for (; i != finish; ++i)
2243     Если (traits_type::find(s, n, *i) == 0)
2245       Возвращает i - begin()
2249 Возвращает npos
```

<a id="sym-1768939"></a>

## boost::wave::util::flex_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2252 · function

```
size_type boost::wave::util::flex_string::find_first_not_of(const value_type * s,size_type pos=0) const
```

AST · строки 2252–2254

```
2254 Возвращает find_first_not_of(s, pos, traits_type::length(s))
```

<a id="sym-1768940"></a>

## boost::wave::util::flex_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2256 · function

```
size_type boost::wave::util::flex_string::find_first_not_of(value_type c,size_type pos=0) const
```

Возвращает результат find_first_not_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2256–2257

```
2257 Возвращает find_first_not_of(&c, pos, 1)
```

<a id="sym-1768941"></a>

## boost::wave::util::flex_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2259 · function

```
size_type boost::wave::util::flex_string::find_last_not_of(const flex_string & str,size_type pos=npos) const
```

AST · строки 2259–2261

```
2261 Возвращает find_last_not_of(str.c_str(), pos, str.length())
```

<a id="sym-1768942"></a>

## boost::wave::util::flex_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2263 · function

```
size_type boost::wave::util::flex_string::find_last_not_of(const value_type * s,size_type pos,size_type n) const
```

AST · строки 2263–2280

```
2266 Если (!empty())
2268   Записывает в pos значение Min(pos, size() - 1)
2269   Объявляет — const_iterator i(begin() + pos);
2270   Цикл — for (;; --i)
2272     Если (traits_type::find(s, n, *i) == 0)
2274       Возвращает i - begin()
2276     Если (i == begin())
2276       Выходит из ближайшего цикла или switch — break;
2279 Возвращает npos
```

<a id="sym-1768943"></a>

## boost::wave::util::flex_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2282 · function

```
size_type boost::wave::util::flex_string::find_last_not_of(const value_type * s,size_type pos=npos) const
```

AST · строки 2282–2284

```
2284 Возвращает find_last_not_of(s, pos, traits_type::length(s))
```

<a id="sym-1768944"></a>

## boost::wave::util::flex_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2286 · function

```
size_type boost::wave::util::flex_string::find_last_not_of(value_type c,size_type pos=npos) const
```

Возвращает результат find_last_not_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2287

```
2287 Возвращает find_last_not_of(&c, pos, 1)
```

<a id="sym-1768945"></a>

## boost::wave::util::flex_string::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2289 · function

```
flex_string boost::wave::util::flex_string::substr(size_type pos=0,size_type n=npos) const
```

AST · строки 2289–2293

```
2291 Вызывает Enforce(pos <= size(), (std::out_of_range*)0, "")
2292 Возвращает flex_string(data() + pos, Min(n, size() - pos))
```

<a id="sym-1768946"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2295 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(const flex_string & str) const
```

AST · строки 2295–2299

```
2298 Возвращает compare(0, size(), str)
```

<a id="sym-1768947"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2301 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(size_type pos1,size_type n1,const flex_string & str) const
```

AST · строки 2301–2303

```
2303 Возвращает compare(pos1, n1, str.data(), str.size())
```

<a id="sym-1768948"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2308 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(size_type pos1,size_type n1,const value_type * s) const
```

AST · строки 2308–2312

```
2311 Возвращает compare(pos1, n1, s, traits_type::length(s))
```

<a id="sym-1768949"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2314 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(size_type pos1,size_type n1,const value_type * s,size_type n2) const
```

AST · строки 2314–2321

```
2317 Вызывает Enforce(pos1 <= size(), (std::out_of_range*)0, "")
2318 Вызывает Procust(n1, size() - pos1)
2319 Объявляет — const int r = traits_type::compare(pos1 + data(), s, Min(n1, n2));
2320 Возвращает r != 0 ? r : n1 > n2 ? 1 : n1 < n2 ? -1 : 0
```

<a id="sym-1768950"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2323 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(size_type pos1,size_type n1,const flex_string & str,size_type pos2,size_type n2) const
```

AST · строки 2323–2329

```
2327 Вызывает Enforce(pos2 <= str.size(), (std::out_of_range*)0, "")
2328 Возвращает compare(pos1, n1, str.data() + pos2, Min(n2, str.size() - pos2))
```

<a id="sym-1768951"></a>

## boost::wave::util::flex_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2331 · function

```
std::ptrdiff_t boost::wave::util::flex_string::compare(const value_type * s) const
```

AST · строки 2331–2338

```
2335 Объявляет — const size_type n1(size()), n2(traits_type::length(s));
2336 Объявляет — const int r = traits_type::compare(data(), s, Min(n1, n2));
2337 Возвращает r != 0 ? r : n1 > n2 ? 1 : n1 < n2 ? -1 : 0
```

<a id="sym-1768952"></a>

## boost::wave::util::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2343 · function

```
flex_string<E,T,A,S> boost::wave::util::operator +(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2343–2350

```
2346 Объявляет — flex_string<E, T, A, S> result;
2347 Вызывает result.reserve(lhs.size() + rhs.size())
2348 Вызывает result.append(lhs).append(rhs)
2349 Возвращает result
```

<a id="sym-1768953"></a>

## boost::wave::util::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2353 · function

```
flex_string<E,T,A,S> boost::wave::util::operator +(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2353–2362

```
2356 Объявляет — flex_string<E, T, A, S> result;
2357 Объявляет — const typename flex_string<E, T, A, S>::size_type len = flex_string<E, T, A, S>::traits_type::length(lhs);
2359 Вызывает result.reserve(len + rhs.size())
2360 Вызывает result.append(lhs, len).append(rhs)
2361 Возвращает result
```

<a id="sym-1768954"></a>

## boost::wave::util::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2365 · function

```
flex_string<E,T,A,S> boost::wave::util::operator +(typename flex_string<E,T,A,S>::value_type lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2365–2374

```
2369 Объявляет — flex_string<E, T, A, S> result;
2370 Вызывает result.reserve(1 + rhs.size())
2371 Вызывает result.push_back(lhs)
2372 Вызывает result.append(rhs)
2373 Возвращает result
```

<a id="sym-1768955"></a>

## boost::wave::util::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2377 · function

```
flex_string<E,T,A,S> boost::wave::util::operator +(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2377–2388

```
2380 Операция — typedef typename flex_string<E, T, A, S>::size_type size_type;
2381 Операция — typedef typename flex_string<E, T, A, S>::traits_type traits_type;
2383 Объявляет — flex_string<E, T, A, S> result;
2384 Объявляет — const size_type len = traits_type::length(rhs);
2385 Вызывает result.reserve(lhs.size() + len)
2386 Вызывает result.append(lhs).append(rhs, len)
2387 Возвращает result
```

<a id="sym-1768956"></a>

## boost::wave::util::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2391 · function

```
flex_string<E,T,A,S> boost::wave::util::operator +(const flex_string<E,T,A,S> & lhs,typename flex_string<E,T,A,S>::value_type rhs)
```

AST · строки 2391–2399

```
2394 Объявляет — flex_string<E, T, A, S> result;
2395 Вызывает result.reserve(lhs.size() + 1)
2396 Вызывает result.append(lhs)
2397 Вызывает result.push_back(rhs)
2398 Возвращает result
```

<a id="sym-1768957"></a>

## boost::wave::util::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2402 · function

```
bool boost::wave::util::operator ==(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2402–2404

```
2404 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1768958"></a>

## boost::wave::util::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2407 · function

```
bool boost::wave::util::operator ==(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 2407–2409

```
2409 Возвращает rhs == lhs
```

<a id="sym-1768959"></a>

## boost::wave::util::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2412 · function

```
bool boost::wave::util::operator ==(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2412–2414

```
2414 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1768960"></a>

## boost::wave::util::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2417 · function

```
bool boost::wave::util::operator !=(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2417–2419

```
2419 Возвращает !(lhs == rhs)
```

<a id="sym-1768961"></a>

## boost::wave::util::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2422 · function

```
bool boost::wave::util::operator !=(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2422–2424

```
2424 Возвращает !(lhs == rhs)
```

<a id="sym-1768962"></a>

## boost::wave::util::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2427 · function

```
bool boost::wave::util::operator !=(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2427–2429

```
2429 Возвращает !(lhs == rhs)
```

<a id="sym-1768963"></a>

## boost::wave::util::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2432 · function

```
bool boost::wave::util::operator <(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2432–2434

```
2434 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1768964"></a>

## boost::wave::util::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2437 · function

```
bool boost::wave::util::operator <(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2437–2439

```
2439 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1768965"></a>

## boost::wave::util::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2442 · function

```
bool boost::wave::util::operator <(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2442–2444

```
2444 Возвращает rhs.compare(lhs) > 0
```

<a id="sym-1768966"></a>

## boost::wave::util::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2447 · function

```
bool boost::wave::util::operator >(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 2447–2449

```
2449 Возвращает rhs < lhs
```

<a id="sym-1768967"></a>

## boost::wave::util::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2452 · function

```
bool boost::wave::util::operator >(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 2452–2454

```
2454 Возвращает rhs < lhs
```

<a id="sym-1768968"></a>

## boost::wave::util::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2457 · function

```
bool boost::wave::util::operator >(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 2457–2459

```
2459 Возвращает rhs < lhs
```

<a id="sym-1768969"></a>

## boost::wave::util::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2462 · function

```
bool boost::wave::util::operator <=(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2462–2464

```
2464 Возвращает !(rhs < lhs)
```

<a id="sym-1768970"></a>

## boost::wave::util::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2467 · function

```
bool boost::wave::util::operator <=(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2467–2469

```
2469 Возвращает !(rhs < lhs)
```

<a id="sym-1768971"></a>

## boost::wave::util::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2472 · function

```
bool boost::wave::util::operator <=(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2472–2474

```
2474 Возвращает !(rhs < lhs)
```

<a id="sym-1768972"></a>

## boost::wave::util::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2477 · function

```
bool boost::wave::util::operator >=(const flex_string<E,T,A,S> & lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2477–2479

```
2479 Возвращает !(lhs < rhs)
```

<a id="sym-1768973"></a>

## boost::wave::util::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2482 · function

```
bool boost::wave::util::operator >=(const flex_string<E,T,A,S> & lhs,const typename flex_string<E,T,A,S>::value_type * rhs)
```

AST · строки 2482–2484

```
2484 Возвращает !(lhs < rhs)
```

<a id="sym-1768974"></a>

## boost::wave::util::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2487 · function

```
bool boost::wave::util::operator >=(const typename flex_string<E,T,A,S>::value_type * lhs,const flex_string<E,T,A,S> & rhs)
```

AST · строки 2487–2489

```
2489 Возвращает !(lhs < rhs)
```

<a id="sym-1768975"></a>

## boost::wave::util::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2492 · function

```
void boost::wave::util::swap(flex_string<E,T,A,S> & lhs,flex_string<E,T,A,S> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 2492–2496

```
2495 Вызывает lhs.swap(rhs)
```

<a id="sym-1768976"></a>

## boost::wave::util::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2501 · prototype

```
boost::wave::util::operator >>(std::basic_istream<typename flex_string<E,T,A,S>::value_type,typename flex_string<E,T,A,S>::traits_type> & is,flex_string<E,T,A,S> & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1768977"></a>

## boost::wave::util::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2509 · function

```
boost::wave::util::operator <<(std::basic_ostream<typename flex_string<E,T,A,S>::value_type,typename flex_string<E,T,A,S>::traits_type> & os,const flex_string<E,T,A,S> & str)
```

AST · строки 2509–2513

```
2513 Возвращает os << str.c_str()
```

<a id="sym-1768978"></a>

## boost::serialization::implementation_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/flex_string.hpp, строка 2536 · prototype

```
boost::serialization::implementation_level::BOOST_STATIC_CONSTANT(int,value=implementation_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1768979"></a>

## boost::wave::util::functor_input::inner::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 57 · function

```
boost::wave::util::functor_input::inner::Data::Data(FunctorT const & ftor_)
```

AST · строки 57–59

```
58 Инициализирует — : ftor(ftor_), was_initialized(false)
59 Пустое тело функции.
```

<a id="sym-1768980"></a>

## boost::wave::util::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 78 · function

```
boost::wave::util::functor_input::inner::inner()
```

AST · строки 78–80

```
79 Инициализирует — : data(0)
80 Пустое тело функции.
```

<a id="sym-1768981"></a>

## boost::wave::util::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 82 · function

```
boost::wave::util::functor_input::inner::inner(FunctorT const & x)
```

AST · строки 82–84

```
83 Инициализирует — : data(new Data(x))
84 Пустое тело функции.
```

<a id="sym-1768982"></a>

## boost::wave::util::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 86 · function

```
boost::wave::util::functor_input::inner::inner(inner const & x)
```

AST · строки 86–88

```
87 Инициализирует — : data(x.data)
88 Пустое тело функции.
```

<a id="sym-1768983"></a>

## boost::wave::util::functor_input::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 90 · function

```
void boost::wave::util::functor_input::inner::destroy()
```

AST · строки 90–94

```
92 Операция — delete data
93 Записывает в data значение 0
```

<a id="sym-1768984"></a>

## boost::wave::util::functor_input::inner::same_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 96 · function

```
bool boost::wave::util::functor_input::inner::same_input(inner const & x) const
```

Результат определяет оператор == для левого операнда data и правого операнда x.data.

AST · строки 96–99

```
98 Возвращает data == x.data
```

<a id="sym-1768985"></a>

## boost::wave::util::functor_input::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 101 · function

```
void boost::wave::util::functor_input::inner::swap(inner & x)
```

Передаёт управление boost::spirit::classic::impl::mp_swap с аргументами data, x.data. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает boost::spirit::classic::impl::mp_swap(data, x.data)
```

<a id="sym-1768986"></a>

## boost::wave::util::functor_input::inner::ensure_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 106 · function

```
void boost::wave::util::functor_input::inner::ensure_initialized() const
```

AST · строки 106–112

```
108 Если (data && !data->was_initialized)
109   Записывает в data->curtok значение (data->ftor)()
110   Записывает в data->was_initialized значение true
```

<a id="sym-1768987"></a>

## boost::wave::util::functor_input::inner::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 115 · function

```
reference boost::wave::util::functor_input::inner::get_input() const
```

AST · строки 115–119

```
117 Вызывает ensure_initialized()
118 Возвращает data->curtok
```

<a id="sym-1768988"></a>

## boost::wave::util::functor_input::inner::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 121 · function

```
void boost::wave::util::functor_input::inner::advance_input()
```

AST · строки 121–126

```
123 Вызывает BOOST_ASSERT(0 != data)
124 Записывает в data->curtok значение (data->ftor)()
125 Записывает в data->was_initialized значение true
```

<a id="sym-1768989"></a>

## boost::wave::util::functor_input::inner::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 128 · function

```
bool boost::wave::util::functor_input::inner::input_at_eof() const
```

AST · строки 128–132

```
130 Вызывает ensure_initialized()
131 Возвращает !data || data->curtok == data->ftor.eof
```

<a id="sym-1768990"></a>

## boost::wave::util::functor_input::inner::get_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/functor_input.hpp, строка 134 · function

```
FunctorT & boost::wave::util::functor_input::inner::get_functor() const
```

Границы Ctags · строки 134–138

```
136 Вызывает BOOST_ASSERT(0 != data)
137 Возвращает data->ftor
```

<a id="sym-1768991"></a>

## boost::wave::util::impl::would_form_universal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 33 · function

```
bool boost::wave::util::impl::would_form_universal_char(StringT const & value)
```

AST · строки 33–52

```
35 Если ('u' != value[0] && 'U' != value[0])
36   Возвращает false
37 Если ('u' == value[0] && value.size() < 5)
38   Возвращает false
39 Если ('U' == value[0] && value.size() < 9)
40   Возвращает false
42 Объявляет — typename StringT::size_type pos = value.find_first_not_of("0123456789abcdefABCDEF", 1);
45 Если (StringT::npos == pos || ('u' == value[0] && pos > 5) || ('U' == value[0] && pos > 9))
49   Возвращает true
51 Возвращает false
```

<a id="sym-1768992"></a>

## boost::wave::util::impl::handle_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 55 · function

```
bool boost::wave::util::impl::handle_identifier(boost::wave::token_id prev,boost::wave::token_id before,StringT const & value)
```

AST · строки 55–87

```
58 Объявляет — using namespace boost::wave;
59 Выбор ветви — switch (prev)
60   Ветка T_IDENTIFIER
61   Ветка T_NONREPLACABLE_IDENTIFIER
62   Ветка T_COMPL_ALT
63   Ветка T_OR_ALT
64   Ветка T_AND_ALT
65   Ветка T_NOT_ALT
66   Ветка T_XOR_ALT
67   Ветка T_ANDASSIGN_ALT
68   Ветка T_ORASSIGN_ALT
69   Ветка T_XORASSIGN_ALT
70   Ветка T_NOTEQUAL_ALT
71   Ветка T_FIXEDPOINTLIT
72     Возвращает true
74   Ветка T_FLOATLIT
75   Ветка T_INTLIT
76   Ветка T_PP_NUMBER
77     Возвращает (value.size() > 1 || (value[0] != 'e' && value[0] != 'E'))
80   Ветка T_UNKNOWN_UNIVERSALCHAR
81     Возвращает would_form_universal_char(value)
83   Ветка default
84     Выходит из ближайшего цикла или switch — break;
86 Возвращает false
```

<a id="sym-1768993"></a>

## boost::wave::util::impl::handle_intlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 90 · function

```
bool boost::wave::util::impl::handle_intlit(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 90–106

```
92 Объявляет — using namespace boost::wave;
93 Выбор ветви — switch (prev)
94   Ветка T_IDENTIFIER
95   Ветка T_NONREPLACABLE_IDENTIFIER
96   Ветка T_INTLIT
97   Ветка T_FLOATLIT
98   Ветка T_FIXEDPOINTLIT
99   Ветка T_PP_NUMBER
100     Возвращает true
102   Ветка default
103     Выходит из ближайшего цикла или switch — break;
105 Возвращает false
```

<a id="sym-1768994"></a>

## boost::wave::util::impl::handle_floatlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 109 · function

```
bool boost::wave::util::impl::handle_floatlit(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 109–126

```
112 Объявляет — using namespace boost::wave;
113 Выбор ветви — switch (prev)
114   Ветка T_IDENTIFIER
115   Ветка T_NONREPLACABLE_IDENTIFIER
116   Ветка T_INTLIT
117   Ветка T_FLOATLIT
118   Ветка T_FIXEDPOINTLIT
119   Ветка T_PP_NUMBER
120     Возвращает true
122   Ветка default
123     Выходит из ближайшего цикла или switch — break;
125 Возвращает false
```

<a id="sym-1768995"></a>

## boost::wave::util::impl::handle_alt_leftbrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 129 · function

```
bool boost::wave::util::impl::handle_alt_leftbrace(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 129–142

```
132 Объявляет — using namespace boost::wave;
133 Выбор ветви — switch (prev)
134   Ветка T_LESS
135   Ветка T_SHIFTLEFT
136     Возвращает true
138   Ветка default
139     Выходит из ближайшего цикла или switch — break;
141 Возвращает false
```

<a id="sym-1768996"></a>

## boost::wave::util::impl::handle_alt_leftbracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 145 · function

```
bool boost::wave::util::impl::handle_alt_leftbracket(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 145–158

```
148 Объявляет — using namespace boost::wave;
149 Выбор ветви — switch (prev)
150   Ветка T_LESS
151   Ветка T_SHIFTLEFT
152     Возвращает true
154   Ветка default
155     Выходит из ближайшего цикла или switch — break;
157 Возвращает false
```

<a id="sym-1768997"></a>

## boost::wave::util::impl::handle_fixedpointlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 161 · function

```
bool boost::wave::util::impl::handle_fixedpointlit(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 161–178

```
164 Объявляет — using namespace boost::wave;
165 Выбор ветви — switch (prev)
166   Ветка T_IDENTIFIER
167   Ветка T_NONREPLACABLE_IDENTIFIER
168   Ветка T_INTLIT
169   Ветка T_FLOATLIT
170   Ветка T_FIXEDPOINTLIT
171   Ветка T_PP_NUMBER
172     Возвращает true
174   Ветка default
175     Выходит из ближайшего цикла или switch — break;
177 Возвращает false
```

<a id="sym-1768998"></a>

## boost::wave::util::impl::handle_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 181 · function

```
bool boost::wave::util::impl::handle_dot(boost::wave::token_id prev,boost::wave::token_id before)
```

AST · строки 181–194

```
183 Объявляет — using namespace boost::wave;
184 Выбор ветви — switch (prev)
185   Ветка T_DOT
186     Если (T_DOT == before)
187       Возвращает true
188     Выходит из ближайшего цикла или switch — break;
190   Ветка default
191     Выходит из ближайшего цикла или switch — break;
193 Возвращает false
```

<a id="sym-1768999"></a>

## boost::wave::util::impl::handle_questionmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 197 · function

```
bool boost::wave::util::impl::handle_questionmark(boost::wave::token_id prev,boost::wave::token_id)
```

AST · строки 197–210

```
200 Объявляет — using namespace boost::wave;
201 Выбор ветви — switch(prev)
202   Ветка T_UNKNOWN_UNIVERSALCHAR
203   Ветка T_QUESTION_MARK
204     Возвращает true
206   Ветка default
207     Выходит из ближайшего цикла или switch — break;
209 Возвращает false
```

<a id="sym-1769000"></a>

## boost::wave::util::impl::handle_newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/wave/util/insert_whitespace_detection.hpp, строка 213 · function

```
bool boost::wave::util::impl::handle_newline(boost::wave::token_id prev,boost::wave::token_id before)
```

AST · строки 213–228

```
216 Объявляет — using namespace boost::wave;
217 Выбор ветви — switch(prev)
218   Ветка TOKEN_FROM_ID('\\', UnknownTokenType)
219   Ветка T_DIVIDE
220     Если (T_QUESTION_MARK == before)
221       Возвращает true
222     Выходит из ближайшего цикла или switch — break;
224   Ветка default
225     Выходит из ближайшего цикла или switch — break;
227 Возвращает false
```

