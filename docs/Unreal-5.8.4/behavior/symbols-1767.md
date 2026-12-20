# Записи 1766001–1767000

[По модулям](README.md) · [Предыдущий том](symbols-1766.md) · [Следующий том](symbols-1768.md)

<a id="sym-1766001"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 143 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled_ptr const & other)
```

AST · строки 143–150

```
145 Инициализирует — : bin_(other.bin_) , p_(other.p_)
148 Если (p_)
149   Операция — ++p_->refs
```

<a id="sym-1766002"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 154 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled_ptr && other)
```

AST · строки 154–160

```
156 Инициализирует — : bin_(other.bin_) , p_(other.p_)
159 Записывает в other.p_ значение nullptr
```

<a id="sym-1766003"></a>

## boost::urls::grammar::recycled_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 165 · function

```
auto boost::urls::grammar::recycled_ptr::operator =(recycled_ptr && other)
```

AST · строки 165–176

```
169 Вызывает BOOST_ASSERT( bin_ == other.bin_)
171 Если (p_)
172   Вызывает bin_->release(p_)
173 Записывает в p_ значение other.p_
174 Записывает в other.p_ значение nullptr
175 Возвращает *this
```

<a id="sym-1766004"></a>

## boost::urls::grammar::recycled_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 181 · function

```
auto boost::urls::grammar::recycled_ptr::operator =(recycled_ptr const & other)
```

AST · строки 181–193

```
185 Вызывает BOOST_ASSERT( bin_ == other.bin_)
187 Если (p_)
188   Вызывает bin_->release(p_)
189 Записывает в p_ значение other.p_
190 Если (p_)
191   Операция — ++p_->refs
192 Возвращает *this
```

<a id="sym-1766005"></a>

## boost::urls::grammar::recycled_ptr::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 198 · function

```
T & boost::urls::grammar::recycled_ptr::acquire()
```

AST · строки 198–203

```
200 Если (! p_)
201   Записывает в p_ значение bin_->acquire()
202 Возвращает p_->t
```

<a id="sym-1766006"></a>

## boost::urls::grammar::recycled_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 208 · function

```
void boost::urls::grammar::recycled_ptr::release()
```

AST · строки 208–215

```
210 Если (p_)
212   Вызывает bin_->release(p_)
213   Записывает в p_ значение nullptr
```

<a id="sym-1766007"></a>

## boost::urls::grammar::implementation_defined::token_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/token_rule.hpp, строка 22 · function

```
auto boost::urls::grammar::implementation_defined::token_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 22–39

```
28 Объявляет — auto const it0 = it;
29 Если (it == end)
31   Вызывает BOOST_URL_RETURN_EC( error::need_more)
34 Записывает в it значение (find_if_not)(it, end, cs_)
35 Если (it != it0)
36   Возвращает core::string_view(it0, it - it0)
37 Вызывает BOOST_URL_RETURN_EC( error::mismatch)
```

<a id="sym-1766008"></a>

## boost::urls::grammar::detail::parse_sequence::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 52 · function

```
boost::urls::grammar::detail::parse_sequence::parse_sequence(R const & rn_)
```

AST · строки 52–58

```
54 Инициализирует — : rn(rn_) , vn(mp11::mp_fill< V, system::error_code>{})
57 Пустое тело функции.
```

<a id="sym-1766009"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 61 · function

```
void boost::urls::grammar::detail::parse_sequence::apply(char const * &,char const *,...) const
```

AST · строки 61–66

```
65 Пустое тело функции.
```

<a id="sym-1766010"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 73 · function

```
void boost::urls::grammar::detail::parse_sequence::apply(char const * & it,char const * end,mp11::mp_size_t<Ir> const &,mp11::mp_size_t<Iv> const &,mp11::mp_true const &)
```

AST · строки 73–91

```
80 Объявляет — system::result<void> rv = grammar::parse( it, end, get<Ir>(rn));
83 Если ( !rv )
85   Записывает в ec значение rv.error()
86   Завершает вызов без значения
88 Вызывает apply(it, end, mp11::mp_size_t<Ir+1>{}, mp11::mp_size_t<Iv>{})
```

<a id="sym-1766011"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 97 · function

```
void boost::urls::grammar::detail::parse_sequence::apply(char const * & it,char const * end,mp11::mp_size_t<Ir> const &,mp11::mp_size_t<Iv> const &,mp11::mp_false const &)
```

AST · строки 97–115

```
104 Объявляет — auto& rv = get<Iv>(vn);
105 Записывает в rv значение grammar::parse( it, end, get<Ir>(rn))
107 Если ( !rv )
109   Записывает в ec значение rv.error()
110   Завершает вызов без значения
112 Вызывает apply(it, end, mp11::mp_size_t<Ir+1>{}, mp11::mp_size_t<Iv+1>{})
```

<a id="sym-1766012"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 129 · prototype

```
boost::urls::grammar::detail::parse_sequence::apply(it,end,ir,iv,is_void<Ir>{})
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается apply(it, end, ir, iv, is_void<Ir>{}). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1766013"></a>

## boost::urls::grammar::detail::parse_sequence::deref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 136 · function

```
decltype(* r) boost::urls::grammar::detail::parse_sequence::deref::operator ()(R const & r) const
```

AST · строки 136–140

```
139 Возвращает *r
```

<a id="sym-1766014"></a>

## boost::urls::grammar::detail::parse_sequence::make_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 144 · function

```
auto boost::urls::grammar::detail::parse_sequence::make_result()
```

AST · строки 144–152

```
148 Если (ec.failed())
149   Возвращает ec
150 Возвращает mp11::tuple_transform( deref{}, vn)
```

<a id="sym-1766015"></a>

## boost::urls::grammar::detail::parse_sequence::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 180 · function

```
boost::urls::grammar::detail::parse_sequence::parse_sequence(R const & rn_)
```

AST · строки 180–185

```
182 Инициализирует — : rn(rn_) , v(system::error_code{})
184 Пустое тело функции.
```

<a id="sym-1766016"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 188 · function

```
void boost::urls::grammar::detail::parse_sequence::apply(char const * &,char const *,...) const
```

AST · строки 188–193

```
192 Пустое тело функции.
```

<a id="sym-1766017"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 201 · function

```
BOOST_URL_NO_INLINE void boost::urls::grammar::detail::parse_sequence::apply(char const * & it,char const * end,mp11::mp_size_t<Ir> const &,mp11::mp_size_t<Iv> const &,mp11::mp_true const &)
```

AST · строки 201–219

```
208 Объявляет — system::result<void> rv = grammar::parse( it, end, get<Ir>(rn));
211 Если ( !rv )
213   Записывает в v значение rv.error()
214   Завершает вызов без значения
216 Вызывает apply(it, end, mp11::mp_size_t<Ir+1>{}, mp11::mp_size_t<Iv>{})
```

<a id="sym-1766018"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 225 · function

```
void boost::urls::grammar::detail::parse_sequence::apply(char const * & it,char const * end,mp11::mp_size_t<Ir> const &,mp11::mp_size_t<Iv> const &,mp11::mp_false const &)
```

AST · строки 225–239

```
232 Записывает в v значение grammar::parse( it, end, get<Ir>(rn))
234 Если ( !v )
235   Завершает вызов без значения
236 Вызывает apply(it, end, mp11::mp_size_t<Ir+1>{}, mp11::mp_size_t<Iv+1>{})
```

<a id="sym-1766019"></a>

## boost::urls::grammar::detail::parse_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 253 · prototype

```
boost::urls::grammar::detail::parse_sequence::apply(it,end,ir,iv,is_void<Ir>{})
```

Вхождение вызова · строки 253–253

```
253 В теле другой функции вызывается apply(it, end, ir, iv, is_void<Ir>{}). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1766020"></a>

## boost::urls::grammar::detail::parse_sequence::make_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 257 · function

```
V boost::urls::grammar::detail::parse_sequence::make_result()
```

AST · строки 257–260

```
259 Возвращает v
```

<a id="sym-1766021"></a>

## boost::urls::grammar::implementation_defined::tuple_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/tuple_rule.hpp, строка 270 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::tuple_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 270–279

```
275 Объявляет — detail::parse_sequence< IsList, R0, Rn...> t(this->get());
277 Вызывает t.apply(it, end)
278 Возвращает t.make_result()
```

<a id="sym-1766022"></a>

## boost::urls::grammar::unsigned_rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/unsigned_rule.hpp, строка 24 · function

```
auto boost::urls::grammar::unsigned_rule::parse(char const * & it,char const * end) const
```

AST · строки 24–103

```
30 Если (it == end)
33   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
36 Если (*it == '0')
38   Операция — ++it
39   Если ( it == end || ! digit_chars(*it))
42     Возвращает U(0)
45   Вызывает BOOST_URL_RETURN_EC( error::invalid)
48 Если (! digit_chars(*it))
51   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
54 Объявляет — static constexpr U Digits10 = std::numeric_limits< U>::digits10;
57 Объявляет — static constexpr U ten = 10;
58 Объявляет — char const* safe_end;
59 Если (static_cast<std::size_t>( end - it) >= Digits10)
61   Записывает в safe_end значение it + Digits10
62 Иначе
63   Записывает в safe_end значение end
64 Объявляет — U u = *it - '0';
65 Операция — ++it
66 Цикл с условием — while(it != safe_end && digit_chars(*it))
69   Объявляет — char const dig = *it - '0';
70   Записывает в u значение u * ten + dig
71   Операция — ++it
73 Если ( it != end && digit_chars(*it))
76   Объявляет — static constexpr U Max = ( std::numeric_limits< U>::max)();
79   Объявляет — static constexpr auto div = (Max / ten);
81   Объявляет — static constexpr char rem = (Max % ten);
83   Объявляет — char const dig = *it - '0';
84   Если ( u > div || ( u == div && dig > rem))
88     Вызывает BOOST_URL_RETURN_EC( error::invalid)
91   Записывает в u значение u * ten + dig
92   Операция — ++it
93   Если ( it < end && digit_chars(*it))
97     Вызывает BOOST_URL_RETURN_EC( error::invalid)
102 Возвращает u
```

<a id="sym-1766023"></a>

## boost::urls::grammar::detail::parse_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/variant_rule.hpp, строка 31 · function

```
system::result<variant2::variant<typename R0::value_type,typename Rn::value_type...>> boost::urls::grammar::detail::parse_variant(char const * &,char const *,detail::tuple<R0,Rn...> const &,std::integral_constant<std::size_t,I> const &,std::false_type const &)
```

Передаёт управление BOOST_URL_RETURN_EC с аргументами  error::mismatch. Сам вызов записан как отдельная инструкция.

AST · строки 31–46

```
44 Вызывает BOOST_URL_RETURN_EC( error::mismatch)
```

<a id="sym-1766024"></a>

## boost::urls::grammar::detail::parse_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/variant_rule.hpp, строка 53 · function

```
system::result<variant2::variant<typename R0::value_type,typename Rn::value_type...>> boost::urls::grammar::detail::parse_variant(char const * & it,char const * const end,detail::tuple<R0,Rn...> const & rn,std::integral_constant<std::size_t,I> const &,std::true_type const &)
```

AST · строки 53–81

```
65 Объявляет — auto const it0 = it;
66 Объявляет — auto rv = parse( it, end, get<I>(rn));
68 Если ( rv )
69   Возвращает variant2::variant< typename R0::value_type, typename Rn::value_type...>{ variant2::in_place_index_t<I>{}, *rv}
73 Записывает в it значение it0
74 Возвращает parse_variant( it, end, rn, std::integral_constant< std::size_t, I+1>{}, std::integral_constant<bool, ((I + 1) < (1 + sizeof...(Rn)))>{})
```

<a id="sym-1766025"></a>

## boost::urls::grammar::implementation_defined::variant_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/variant_rule.hpp, строка 88 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::variant_rule_t::parse(char const * & it,char const * end) const
```

Возвращает результат detail::parse_variant с аргументами  it, end, rn_, std::integral_constant< std::size_t, 0>{}, std::true_type{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–98

```
93 Возвращает detail::parse_variant( it, end, rn_, std::integral_constant< std::size_t, 0>{}, std::true_type{})
```

<a id="sym-1766026"></a>

## boost::urls::grammar::variant_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/variant_rule.hpp, строка 105 · function

```
auto  boost::urls::grammar::variant_rule(R0 const & r0,Rn const &...rn)
```

AST · строки 105–115

```
110 Вызывает BOOST_STATIC_ASSERT( mp11::mp_all< is_rule<R0>, is_rule<Rn>...>::value)
114 Возвращает { r0, rn... }
```

<a id="sym-1766027"></a>

## boost::urls::grammar::literal_rule::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/literal_rule.hpp, строка 52 · function

```
std::size_t boost::urls::grammar::literal_rule::len(char const * s)
```

AST · строки 52–57

```
54 Возвращает *s ? 1 + len(s + 1) : 0
```

<a id="sym-1766028"></a>

## boost::urls::grammar::literal_rule::literal_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/literal_rule.hpp, строка 64 · function

```
boost::urls::grammar::literal_rule::literal_rule(char const * s)
```

AST · строки 64–69

```
66 Инициализирует — : s_(s) , n_(len(s))
68 Пустое тело функции.
```

<a id="sym-1766029"></a>

## boost::urls::grammar::literal_rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/literal_rule.hpp, строка 73 · prototype

```
BOOST_URL_DECL system::result<value_type> boost::urls::grammar::literal_rule::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766030"></a>

## boost::urls::grammar::lut_chars::lo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 71 · function

```
std::uint64_t boost::urls::grammar::lut_chars::lo(char c)
```

AST · строки 71–75

```
73 Возвращает static_cast< unsigned char>(c) & 3
```

<a id="sym-1766031"></a>

## boost::urls::grammar::lut_chars::hi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 80 · function

```
std::uint64_t boost::urls::grammar::lut_chars::hi(char c)
```

AST · строки 80–84

```
82 Возвращает 1ULL << (static_cast< unsigned char>(c) >> 2)
```

<a id="sym-1766032"></a>

## boost::urls::grammar::lut_chars::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 89 · function

```
lut_chars boost::urls::grammar::lut_chars::construct(char const * s)
```

AST · строки 89–96

```
92 Возвращает *s ? lut_chars(*s) + construct(s+1) : lut_chars()
```

<a id="sym-1766033"></a>

## boost::urls::grammar::lut_chars::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 101 · function

```
lut_chars boost::urls::grammar::lut_chars::construct(unsigned char ch,bool b)
```

AST · строки 101–108

```
105 Возвращает b ? lut_chars(ch) : lut_chars()
```

<a id="sym-1766034"></a>

## boost::urls::grammar::lut_chars::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 114 · function

```
lut_chars boost::urls::grammar::lut_chars::construct(Pred pred,unsigned char ch)
```

AST · строки 114–122

```
118 Возвращает ch == 255 ? construct(ch, pred(static_cast<char>(ch))) : construct(ch, pred(static_cast<char>(ch))) + construct(pred, ch + 1)
```

<a id="sym-1766035"></a>

## boost::urls::grammar::lut_chars::lut_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 125 · prototype

```
boost::urls::grammar::lut_chars::lut_chars()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766036"></a>

## boost::urls::grammar::lut_chars::lut_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 128 · function

```
boost::urls::grammar::lut_chars::lut_chars(std::uint64_t m0,std::uint64_t m1,std::uint64_t m2,std::uint64_t m3)
```

AST · строки 128–135

```
133 Инициализирует — : mask_{ m0, m1, m2, m3 }
134 Пустое тело функции.
```

<a id="sym-1766037"></a>

## boost::urls::grammar::lut_chars::lut_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 158 · function

```
boost::urls::grammar::lut_chars::lut_chars(char ch)
```

AST · строки 158–165

```
159 Инициализирует — : mask_ { lo(ch) == 0 ? hi(ch) : 0, lo(ch) == 1 ? hi(ch) : 0, lo(ch) == 2 ? hi(ch) : 0, lo(ch) == 3 ? hi(ch) : 0 }
164 Пустое тело функции.
```

<a id="sym-1766038"></a>

## boost::urls::grammar::lut_chars::lut_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 189 · function

```
boost::urls::grammar::lut_chars::lut_chars(char const * s)
```

AST · строки 189–193

```
191 Инициализирует — : lut_chars(construct(s))
192 Пустое тело функции.
```

<a id="sym-1766039"></a>

## boost::urls::grammar::lut_chars::lut_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 236 · function

```
boost::urls::grammar::lut_chars::lut_chars(Pred const & pred)
```

AST · строки 236–240

```
237 Инициализирует — : lut_chars( construct(pred, 0))
239 Пустое тело функции.
```

<a id="sym-1766040"></a>

## boost::urls::grammar::lut_chars::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 259 · function

```
bool boost::urls::grammar::lut_chars::operator ()(unsigned char ch) const
```

AST · строки 259–263

```
262 Возвращает operator()(static_cast<char>(ch))
```

<a id="sym-1766041"></a>

## boost::urls::grammar::lut_chars::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 268 · function

```
bool boost::urls::grammar::lut_chars::operator ()(char ch) const
```

AST · строки 268–271

```
270 Возвращает mask_[lo(ch)] & hi(ch)
```

<a id="sym-1766042"></a>

## boost::urls::grammar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 303 · function

```
lut_chars boost::urls::grammar::operator +(lut_chars const & cs0,lut_chars const & cs1)
```

Возвращает результат lut_chars с аргументами  cs0.mask_[0] | cs1.mask_[0], cs0.mask_[1] | cs1.mask_[1], cs0.mask_[2] | cs1.mask_[2], cs0.mask_[3] | cs1.mask_[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–312

```
307 Возвращает lut_chars( cs0.mask_[0] | cs1.mask_[0], cs0.mask_[1] | cs1.mask_[1], cs0.mask_[2] | cs1.mask_[2], cs0.mask_[3] | cs1.mask_[3])
```

<a id="sym-1766043"></a>

## boost::urls::grammar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 340 · function

```
lut_chars boost::urls::grammar::operator -(lut_chars const & cs0,lut_chars const & cs1)
```

Возвращает результат lut_chars с аргументами  cs0.mask_[0] & ~cs1.mask_[0], cs0.mask_[1] & ~cs1.mask_[1], cs0.mask_[2] & ~cs1.mask_[2], cs0.mask_[3] & ~cs1.mask_[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–349

```
344 Возвращает lut_chars( cs0.mask_[0] & ~cs1.mask_[0], cs0.mask_[1] & ~cs1.mask_[1], cs0.mask_[2] & ~cs1.mask_[2], cs0.mask_[3] & ~cs1.mask_[3])
```

<a id="sym-1766044"></a>

## boost::urls::grammar::lut_chars::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 374 · function

```
lut_chars boost::urls::grammar::lut_chars::operator ~() const
```

Возвращает результат lut_chars с аргументами  ~mask_[0], ~mask_[1], ~mask_[2], ~mask_[3] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–382

```
376 Возвращает lut_chars( ~mask_[0], ~mask_[1], ~mask_[2], ~mask_[3] )
```

<a id="sym-1766045"></a>

## boost::urls::grammar::lut_chars::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 387 · function

```
char const * boost::urls::grammar::lut_chars::find_if(char const * first,char const * last) const
```

Возвращает результат detail::find_if_pred с аргументами  *this, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–393

```
391 Возвращает detail::find_if_pred( *this, first, last)
```

<a id="sym-1766046"></a>

## boost::urls::grammar::lut_chars::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/lut_chars.hpp, строка 396 · function

```
char const * boost::urls::grammar::lut_chars::find_if_not(char const * first,char const * last) const
```

Возвращает результат detail::find_if_not_pred с аргументами  *this, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–402

```
400 Возвращает detail::find_if_not_pred( *this, first, last)
```

<a id="sym-1766047"></a>

## boost::urls::grammar::implementation_defined::not_empty_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/not_empty_rule.hpp, строка 29 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::not_empty_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765929)

<a id="sym-1766048"></a>

## boost::urls::grammar::implementation_defined::not_empty_rule_t::not_empty_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/not_empty_rule.hpp, строка 35 · function

```
boost::urls::grammar::implementation_defined::not_empty_rule_t::not_empty_rule_t(R const & r)
```

AST · строки 35–39

```
37 Инициализирует — : r_(r)
38 Пустое тело функции.
```

<a id="sym-1766049"></a>

## boost::urls::grammar::not_empty_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/not_empty_rule.hpp, строка 75 · function

```
auto  boost::urls::grammar::not_empty_rule(R const & r)
```

AST · строки 75–88

```
83 Операция — static_assert( is_rule<R>::value, "Rule requirements not met");
87 Возвращает { r }
```

<a id="sym-1766050"></a>

## boost::urls::grammar::implementation_defined::optional_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/optional_rule.hpp, строка 33 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::optional_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765930)

<a id="sym-1766051"></a>

## boost::urls::grammar::implementation_defined::optional_rule_t::optional_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/optional_rule.hpp, строка 38 · function

```
boost::urls::grammar::implementation_defined::optional_rule_t::optional_rule_t(Rule const & r)
```

AST · строки 38–44

```
40 Инициализирует — : empty_value<Rule>( empty_init, r)
43 Пустое тело функции.
```

<a id="sym-1766052"></a>

## boost::urls::grammar::optional_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/optional_rule.hpp, строка 87 · function

```
auto  boost::urls::grammar::optional_rule(R const & r)
```

AST · строки 87–93

```
91 Вызывает BOOST_STATIC_ASSERT(grammar::is_rule<R>::value)
92 Возвращает { r }
```

<a id="sym-1766053"></a>

## boost::urls::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/parse.hpp, строка 39 · prototype

```
system::result<typename R::value_type> boost::urls::grammar::parse(char const * & it,char const * end,R const & r)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765931)

<a id="sym-1766054"></a>

## boost::urls::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/parse.hpp, строка 60 · prototype

```
system::result<typename R::value_type> boost::urls::grammar::parse(core::string_view s,R const & r)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765932)

<a id="sym-1766055"></a>

## boost::urls::grammar::implementation_defined::rule_ref::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/parse.hpp, строка 76 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::rule_ref::parse(char const * & it,char const * end) const
```

Возвращает результат r_.parse с аргументами it, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–81

```
80 Возвращает r_.parse(it, end)
```

<a id="sym-1766056"></a>

## boost::urls::grammar::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/parse.hpp, строка 110 · function

```
boost::urls::grammar::ref(R const & r)
```

AST · строки 110–113

```
112 Возвращает implementation_defined::rule_ref<R>{r}
```

<a id="sym-1766057"></a>

## boost::urls::grammar::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/parse.hpp, строка 122 · prototype

```
void boost::urls::grammar::ref(...)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766058"></a>

## boost::urls::grammar::range::small_buffer::addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 74 · function

```
void const * boost::urls::grammar::range::small_buffer::addr() const
```

AST · строки 74–77

```
76 Возвращает buf
```

<a id="sym-1766059"></a>

## boost::urls::grammar::range::small_buffer::addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 79 · function

```
void * boost::urls::grammar::range::small_buffer::addr()
```

AST · строки 79–82

```
81 Возвращает buf
```

<a id="sym-1766060"></a>

## boost::urls::grammar::range::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 105 · function

```
any_rule & boost::urls::grammar::range::get()
```

AST · строки 105–109

```
107 Возвращает *reinterpret_cast< any_rule*>(sb_.addr())
```

<a id="sym-1766061"></a>

## boost::urls::grammar::range::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 112 · function

```
any_rule const & boost::urls::grammar::range::get() const
```

AST · строки 112–117

```
114 Возвращает *reinterpret_cast< any_rule const*>( sb_.addr())
```

<a id="sym-1766062"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 120 · prototype

```
boost::urls::grammar::range::range(core::string_view s,std::size_t n,R const & r)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765980)

<a id="sym-1766063"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 127 · prototype

```
boost::urls::grammar::range::range(core::string_view s,std::size_t n,R0 const & first,R1 const & next)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765981)

<a id="sym-1766064"></a>

## boost::urls::grammar::range::~range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 168 · prototype

```
boost::urls::grammar::range::~range()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765982)

Комментарий исходника

```
Destructor
```

<a id="sym-1766065"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 178 · prototype

```
boost::urls::grammar::range::range()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765983)

Комментарий исходника

```
Constructor

Default-constructed ranges have
zero elements.

@par Exception Safety
Throws nothing.
```

<a id="sym-1766066"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 194 · prototype

```
boost::urls::grammar::range::range(range &&)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765984)

Комментарий исходника

```
Constructor

The new range references the
same underlying character buffer.
Ownership is not transferred; the
caller is responsible for ensuring
that the lifetime of the buffer
extends until it is no longer
referenced. The moved-from object
becomes as if default-constructed.

@par Exception Safety
Throws nothing.
```

<a id="sym-1766067"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 209 · prototype

```
boost::urls::grammar::range::range(range const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765985)

Комментарий исходника

```
Constructor

The copy references the same
underlying character buffer.
Ownership is not transferred; the
caller is responsible for ensuring
that the lifetime of the buffer
extends until it is no longer
referenced.

@par Exception Safety
Throws nothing.
```

<a id="sym-1766068"></a>

## boost::urls::grammar::range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 227 · prototype

```
range & boost::urls::grammar::range::operator =(range &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766069"></a>

## boost::urls::grammar::range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 245 · prototype

```
range & boost::urls::grammar::range::operator =(range const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766070"></a>

## boost::urls::grammar::range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 251 · prototype

```
iterator boost::urls::grammar::range::begin() const
```

Комментарий исходника

```
Return an iterator to the beginning

@return An iterator to the first element
```

<a id="sym-1766071"></a>

## boost::urls::grammar::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 257 · prototype

```
iterator boost::urls::grammar::range::end() const
```

Комментарий исходника

```
Return an iterator to the end

@return An iterator to one past the last element
```

<a id="sym-1766072"></a>

## boost::urls::grammar::range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 264 · function

```
bool boost::urls::grammar::range::empty() const
```

Результат определяет оператор == для левого операнда n_ и правого операнда 0.

AST · строки 264–267

```
266 Возвращает n_ == 0
```

<a id="sym-1766073"></a>

## boost::urls::grammar::range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 274 · function

```
std::size_t boost::urls::grammar::range::size() const
```

AST · строки 274–277

```
276 Возвращает n_
```

<a id="sym-1766074"></a>

## boost::urls::grammar::range::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 284 · function

```
core::string_view boost::urls::grammar::range::string() const
```

AST · строки 284–287

```
286 Возвращает s_
```

<a id="sym-1766075"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 309 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::range_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765990)

<a id="sym-1766076"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::range_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 314 · function

```
boost::urls::grammar::implementation_defined::range_rule_t::range_rule_t(R const & next,std::size_t N,std::size_t M)
```

AST · строки 314–322

```
318 Инициализирует — : next_(next) , N_(N) , M_(M)
321 Пустое тело функции.
```

<a id="sym-1766077"></a>

## boost::urls::grammar::range_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 400 · function

```
implementation_defined::range_rule_t<R> boost::urls::grammar::range_rule(R const & next,std::size_t N=0,std::size_t M=std::size_t (-1))
```

AST · строки 400–416

```
410 Операция — static_assert( is_rule<R>::value, "Rule requirements not met");
414 Возвращает implementation_defined::range_rule_t<R>{ next, N, M}
```

<a id="sym-1766078"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 428 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::range_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765990)

<a id="sym-1766079"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::range_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 433 · function

```
boost::urls::grammar::implementation_defined::range_rule_t::range_rule_t(R0 const & first,R1 const & next,std::size_t N,std::size_t M)
```

AST · строки 433–443

```
438 Инициализирует — : first_(first) , next_(next) , N_(N) , M_(M)
442 Пустое тело функции.
```

<a id="sym-1766080"></a>

## boost::urls::grammar::range_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/range_rule.hpp, строка 532 · function

```
auto boost::urls::grammar::range_rule(R1 const & first,R2 const & next,std::size_t N=0,std::size_t M=std::size_t (-1))
```

AST · строки 532–569

```
550 Операция — static_assert( is_rule<R1>::value, "Rule requirements not met");
553 Операция — static_assert( is_rule<R2>::value, "Rule requirements not met");
561 Операция — static_assert( std::is_same< typename R1::value_type, typename R2::value_type>::value, "Rule requirements not met");
567 Возвращает implementation_defined::range_rule_t<R1, R2>{ first, next, N, M}
```

<a id="sym-1766081"></a>

## boost::urls::grammar::recycled::~recycled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 82 · prototype

```
boost::urls::grammar::recycled::~recycled()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765992)

Комментарий исходника

```
Destructor

All recycled instances of T are destroyed.
Undefined behavior results if there are
any @ref recycled_ptr which reference
this recycle bin.
```

<a id="sym-1766082"></a>

## boost::urls::grammar::recycled::recycled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 86 · prototype

```
boost::urls::grammar::recycled::recycled()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766083"></a>

## boost::urls::grammar::recycled::U::U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 105 · function

```
boost::urls::grammar::recycled::U::U()
```

AST · строки 105–108

```
106 Инициализирует — : refs{1}
107 Пустое тело функции.
```

<a id="sym-1766084"></a>

## boost::urls::grammar::recycled::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 113 · prototype

```
U * boost::urls::grammar::recycled::acquire()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765993)

<a id="sym-1766085"></a>

## boost::urls::grammar::recycled::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 114 · prototype

```
void boost::urls::grammar::recycled::release(U * u)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765994)

<a id="sym-1766086"></a>

## boost::urls::grammar::recycled_ptr::~recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 177 · prototype

```
boost::urls::grammar::recycled_ptr::~recycled_ptr()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765995)

Комментарий исходника

```
Destructor

If this is not empty, shared ownership
of the pointee is released. If this was
the last reference, the object is
returned to the original recycle bin.

@par Effects
@code
this->release();
@endcode
```

<a id="sym-1766087"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 209 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled<T> & bin)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765996)

<a id="sym-1766088"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 242 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled<T> & bin,std::nullptr_t)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765997)

Комментарий исходника

```
Constructor

After construction, this is empty and
refers to the specified recycle bin.

@par Example
@code
static recycled< std::string > bin;

recycled_ptr< std::string > ps( bin, nullptr );

// Acquire a string and put it into a known state
ps->acquire();
ps->clear();
@endcode

@par Postconditions
@code
&this->bin() == &bin && this->empty()
@endcode

@par Exception Safety
Throws nothing.

@param bin The recycle bin to use

@see
@ref acquire,
@ref recycled,
@ref release.
```

<a id="sym-1766089"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 271 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765998)

Комментарий исходника

```
Constructor

Upon construction, this acquires
exclusive access to an object of type
`T` which is either recycled from a
global recycle bin, or newly allocated.
The object is in an unknown but
valid state.

@par Example
@code
recycled_ptr< std::string > ps;

// Put the string into a known state
ps->clear();
@endcode

@par Postconditions
@code
&this->bin() != nullptr && ! this->empty()
@endcode

@see
@ref recycled.
```

<a id="sym-1766090"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 300 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr(std::nullptr_t)
```

[Разбор связанной реализации](symbols-1766.md#sym-1766000)

Комментарий исходника

```
Constructor

After construction, this is empty
and refers to a global recycle bin.

@par Example
@code
recycled_ptr< std::string > ps( nullptr );

// Acquire a string and put it into a known state
ps->acquire();
ps->clear();
@endcode

@par Postconditions
@code
&this->bin() != nullptr && this->empty()
@endcode

@par Exception Safety
Throws nothing.

@see
@ref acquire,
@ref recycled,
@ref release.
```

<a id="sym-1766091"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 321 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled_ptr const & other)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766001)

Комментарий исходника

```
Constructor

If `other` references an object, the
newly constructed pointer acquires
shared ownership. Otherwise this is
empty. The new pointer references
the same recycle bin as `other`.

@par Postconditions
@code
&this->bin() == &other->bin() && this->get() == other.get()
@endcode

@par Exception Safety
Throws nothing.

@param other The pointer to copy
```

<a id="sym-1766092"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 341 · prototype

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled_ptr && other)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766002)

Комментарий исходника

```
Constructor

If `other` references an object,
ownership is transferred including
a reference to the recycle bin. After
the move, the moved-from object is empty.

@par Postconditions
@code
&this->bin() == &other->bin() && ! this->empty() && other.empty()
@endcode

@par Exception Safety
Throws nothing.

@param other The pointer to move from
```

<a id="sym-1766093"></a>

## boost::urls::grammar::recycled_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 368 · prototype

```
recycled_ptr & boost::urls::grammar::recycled_ptr::operator =(recycled_ptr && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766094"></a>

## boost::urls::grammar::recycled_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 396 · prototype

```
recycled_ptr & boost::urls::grammar::recycled_ptr::operator =(recycled_ptr const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766095"></a>

## boost::urls::grammar::recycled_ptr::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 407 · function

```
bool boost::urls::grammar::recycled_ptr::empty() const
```

Результат определяет оператор == для левого операнда p_ и правого операнда nullptr.

AST · строки 407–410

```
409 Возвращает p_ == nullptr
```

<a id="sym-1766096"></a>

## boost::urls::grammar::recycled_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 425 · function

```
boost::urls::grammar::recycled_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда p_ и правого операнда nullptr.

Границы Ctags · строки 425–428

```
427 Возвращает p_ != nullptr
```

<a id="sym-1766097"></a>

## boost::urls::grammar::recycled_ptr::bin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 438 · function

```
recycled<T> & boost::urls::grammar::recycled_ptr::bin() const
```

AST · строки 438–441

```
440 Возвращает *bin_
```

<a id="sym-1766098"></a>

## boost::urls::grammar::recycled_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 452 · function

```
T * boost::urls::grammar::recycled_ptr::get() const
```

Применяет унарный оператор & к p_->t и возвращает результат.

AST · строки 452–455

```
454 Возвращает &p_->t
```

<a id="sym-1766099"></a>

## boost::urls::grammar::recycled_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 466 · function

```
T * boost::urls::grammar::recycled_ptr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает get()
```

<a id="sym-1766100"></a>

## boost::urls::grammar::recycled_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 480 · function

```
T & boost::urls::grammar::recycled_ptr::operator *() const
```

Границы Ctags · строки 480–483

```
482 Возвращает *get()
```

<a id="sym-1766101"></a>

## boost::urls::grammar::recycled_ptr::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 499 · prototype

```
T & boost::urls::grammar::recycled_ptr::acquire()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766005)

Комментарий исходника

```
Return the referenced object

If this references an object, it is
returned. Otherwise, exclusive ownership
of a new object of type `T` is acquired
and returned.

@par Postconditions
@code
not this->empty()
@endcode

@return A reference to the object
```

<a id="sym-1766102"></a>

## boost::urls::grammar::recycled_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/recycled.hpp, строка 516 · prototype

```
void boost::urls::grammar::recycled_ptr::release()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766006)

Комментарий исходника

```
Release the referenced object

If this references an object, it is
released to the referenced recycle bin.
The pointer continues to reference
the same recycle bin.

@par Postconditions
@code
this->empty()
@endcode

@par Exception Safety
Throws nothing.
```

<a id="sym-1766103"></a>

## boost::urls::string_token::arg::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 73 · prototype

```
char * boost::urls::string_token::arg::prepare(std::size_t n)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1766104"></a>

## boost::urls::string_token::arg::~arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 76 · prototype

```
boost::urls::string_token::arg::~arg()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766105"></a>

## boost::urls::string_token::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 79 · prototype

```
boost::urls::string_token::arg::arg()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766106"></a>

## boost::urls::string_token::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 82 · prototype

```
boost::urls::string_token::arg::arg(arg &&)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766107"></a>

## boost::urls::string_token::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 85 · prototype

```
boost::urls::string_token::arg::arg(arg const &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766108"></a>

## boost::urls::string_token::arg::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 88 · prototype

```
arg & boost::urls::string_token::arg::operator =(arg &&)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1766109"></a>

## boost::urls::string_token::arg::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 91 · prototype

```
arg & boost::urls::string_token::arg::operator =(arg const &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1766110"></a>

## boost::urls::string_token::implementation_defined::return_string::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 251 · function

```
char * boost::urls::string_token::implementation_defined::return_string::prepare(std::size_t n)
```

AST · строки 251–255

```
253 Вызывает s_.resize(n)
254 Возвращает &s_[0]
```

<a id="sym-1766111"></a>

## boost::urls::string_token::implementation_defined::return_string::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 258 · function

```
result_type boost::urls::string_token::implementation_defined::return_string::result()
```

Возвращает результат std::move с аргументами s_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает std::move(s_)
```

<a id="sym-1766112"></a>

## boost::urls::string_token::implementation_defined::append_to_t::append_to_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 293 · function

```
boost::urls::string_token::implementation_defined::append_to_t::append_to_t(string_type & s)
```

AST · строки 293–297

```
295 Инициализирует — : s_(s)
296 Пустое тело функции.
```

<a id="sym-1766113"></a>

## boost::urls::string_token::implementation_defined::append_to_t::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 300 · function

```
char * boost::urls::string_token::implementation_defined::append_to_t::prepare(std::size_t n)
```

AST · строки 300–307

```
302 Объявляет — std::size_t n0 = s_.size();
303 Если (n > s_.max_size() - n0)
304   Вызывает urls::detail::throw_length_error()
305 Вызывает s_.resize(n0 + n)
306 Возвращает &s_[n0]
```

<a id="sym-1766114"></a>

## boost::urls::string_token::implementation_defined::append_to_t::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 310 · function

```
result_type boost::urls::string_token::implementation_defined::append_to_t::result()
```

AST · строки 310–313

```
312 Возвращает s_
```

<a id="sym-1766115"></a>

## boost::urls::string_token::append_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 336 · function

```
implementation_defined::append_to_t<Alloc> boost::urls::string_token::append_to(std::basic_string<char,std::char_traits<char>,Alloc> & s)
```

AST · строки 336–343

```
342 Возвращает implementation_defined::append_to_t<Alloc>(s)
```

<a id="sym-1766116"></a>

## boost::urls::string_token::implementation_defined::assign_to_t::assign_to_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 359 · function

```
boost::urls::string_token::implementation_defined::assign_to_t::assign_to_t(string_type & s)
```

AST · строки 359–363

```
361 Инициализирует — : s_(s)
362 Пустое тело функции.
```

<a id="sym-1766117"></a>

## boost::urls::string_token::implementation_defined::assign_to_t::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 366 · function

```
char * boost::urls::string_token::implementation_defined::assign_to_t::prepare(std::size_t n)
```

AST · строки 366–370

```
368 Вызывает s_.resize(n)
369 Возвращает &s_[0]
```

<a id="sym-1766118"></a>

## boost::urls::string_token::implementation_defined::assign_to_t::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 373 · function

```
result_type boost::urls::string_token::implementation_defined::assign_to_t::result()
```

AST · строки 373–376

```
375 Возвращает s_
```

<a id="sym-1766119"></a>

## boost::urls::string_token::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 399 · function

```
implementation_defined::assign_to_t<Alloc> boost::urls::string_token::assign_to(std::basic_string<char,std::char_traits<char>,Alloc> & s)
```

AST · строки 399–406

```
405 Возвращает implementation_defined::assign_to_t<Alloc>(s)
```

<a id="sym-1766120"></a>

## boost::urls::string_token::implementation_defined::preserve_size_t::preserve_size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 422 · function

```
boost::urls::string_token::implementation_defined::preserve_size_t::preserve_size_t(string_type & s)
```

AST · строки 422–426

```
424 Инициализирует — : s_(s)
425 Пустое тело функции.
```

<a id="sym-1766121"></a>

## boost::urls::string_token::implementation_defined::preserve_size_t::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 429 · function

```
char * boost::urls::string_token::implementation_defined::preserve_size_t::prepare(std::size_t n)
```

AST · строки 429–437

```
431 Записывает в n_ значение n
434 Если (s_.size() < n)
435   Вызывает s_.resize(n)
436 Возвращает &s_[0]
```

<a id="sym-1766122"></a>

## boost::urls::string_token::implementation_defined::preserve_size_t::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 440 · function

```
result_type boost::urls::string_token::implementation_defined::preserve_size_t::result()
```

AST · строки 440–444

```
442 Возвращает core::string_view( s_.data(), n_)
```

<a id="sym-1766123"></a>

## boost::urls::string_token::preserve_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_token.hpp, строка 468 · function

```
implementation_defined::preserve_size_t<Alloc> boost::urls::string_token::preserve_size(std::basic_string<char,std::char_traits<char>,Alloc> & s)
```

AST · строки 468–475

```
474 Возвращает implementation_defined::preserve_size_t<Alloc>(s)
```

<a id="sym-1766124"></a>

## boost::urls::grammar::string_view_base::string_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 48 · function

```
boost::urls::grammar::string_view_base::string_view_base(core::string_view s)
```

AST · строки 48–52

```
50 Инициализирует — : s_(s)
51 Пустое тело функции.
```

<a id="sym-1766125"></a>

## boost::urls::grammar::string_view_base::string_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 60 · function

```
boost::urls::grammar::string_view_base::string_view_base(char const * data,std::size_t size)
```

AST · строки 60–65

```
63 Инициализирует — : s_(data, size)
64 Пустое тело функции.
```

<a id="sym-1766126"></a>

## boost::urls::grammar::string_view_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 74 · function

```
void boost::urls::grammar::string_view_base::swap(string_view_base & s)
```

Передаёт управление std::swap с аргументами s_, s.s_. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает std::swap(s_, s.s_)
```

<a id="sym-1766127"></a>

## boost::urls::grammar::string_view_base::string_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 82 · prototype

```
boost::urls::grammar::string_view_base::string_view_base()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766128"></a>

## boost::urls::grammar::string_view_base::string_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 86 · prototype

```
boost::urls::grammar::string_view_base::string_view_base(string_view_base const &)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766129"></a>

## boost::urls::grammar::string_view_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 94 · prototype

```
string_view_base & boost::urls::grammar::string_view_base::operator =(string_view_base const & other)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766130"></a>

## boost::urls::grammar::string_view_base::operator core::string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 133 · function

```
boost::urls::grammar::string_view_base::operator core::string_view() const
```

Границы Ctags · строки 133–137

```
136 Возвращает s_
```

<a id="sym-1766131"></a>

## boost::urls::grammar::string_view_base::operator std::string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 144 · function

```
boost::urls::grammar::string_view_base::operator std::string_view() const
```

Возвращает результат std::string_view с аргументами s_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–148

```
147 Возвращает std::string_view(s_)
```

<a id="sym-1766132"></a>

## boost::urls::grammar::string_view_base::operator std::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 161 · function

```
boost::urls::grammar::string_view_base::operator std::string() const
```

Возвращает результат std::string с аргументами s_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–165

```
164 Возвращает std::string(s_)
```

<a id="sym-1766133"></a>

## boost::urls::grammar::string_view_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 177 · function

```
BOOST_CONSTEXPR const_iterator boost::urls::grammar::string_view_base::begin() const
```

Возвращает результат s_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает s_.begin()
```

<a id="sym-1766134"></a>

## boost::urls::grammar::string_view_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 188 · function

```
BOOST_CONSTEXPR const_iterator boost::urls::grammar::string_view_base::end() const
```

Возвращает результат s_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает s_.end()
```

<a id="sym-1766135"></a>

## boost::urls::grammar::string_view_base::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 199 · function

```
BOOST_CONSTEXPR const_iterator boost::urls::grammar::string_view_base::cbegin() const
```

Возвращает результат s_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает s_.cbegin()
```

<a id="sym-1766136"></a>

## boost::urls::grammar::string_view_base::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 210 · function

```
BOOST_CONSTEXPR const_iterator boost::urls::grammar::string_view_base::cend() const
```

Возвращает результат s_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает s_.cend()
```

<a id="sym-1766137"></a>

## boost::urls::grammar::string_view_base::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 222 · function

```
BOOST_URL_LIB_ARRAY_CONSTEXPR const_reverse_iterator boost::urls::grammar::string_view_base::rbegin() const
```

Возвращает результат s_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает s_.rbegin()
```

<a id="sym-1766138"></a>

## boost::urls::grammar::string_view_base::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 234 · function

```
BOOST_URL_LIB_ARRAY_CONSTEXPR const_reverse_iterator boost::urls::grammar::string_view_base::rend() const
```

Возвращает результат s_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает s_.rend()
```

<a id="sym-1766139"></a>

## boost::urls::grammar::string_view_base::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 246 · function

```
BOOST_URL_LIB_ARRAY_CONSTEXPR const_reverse_iterator boost::urls::grammar::string_view_base::crbegin() const
```

Возвращает результат s_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает s_.crbegin()
```

<a id="sym-1766140"></a>

## boost::urls::grammar::string_view_base::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 258 · function

```
BOOST_URL_LIB_ARRAY_CONSTEXPR const_reverse_iterator boost::urls::grammar::string_view_base::crend() const
```

Возвращает результат s_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает s_.crend()
```

<a id="sym-1766141"></a>

## boost::urls::grammar::string_view_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 271 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::size() const
```

Возвращает результат s_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает s_.size()
```

<a id="sym-1766142"></a>

## boost::urls::grammar::string_view_base::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 282 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::length() const
```

Возвращает результат s_.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает s_.length()
```

<a id="sym-1766143"></a>

## boost::urls::grammar::string_view_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 293 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::max_size() const
```

Возвращает результат s_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает s_.max_size()
```

<a id="sym-1766144"></a>

## boost::urls::grammar::string_view_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 304 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::empty() const
```

Возвращает результат s_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает s_.empty()
```

<a id="sym-1766145"></a>

## boost::urls::grammar::string_view_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 319 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::urls::grammar::string_view_base::operator [](size_type pos) const
```

Возвращает результат индексирования s_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа s_.

AST · строки 319–322

```
321 Возвращает s_[pos]
```

<a id="sym-1766146"></a>

## boost::urls::grammar::string_view_base::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 332 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::urls::grammar::string_view_base::at(size_type pos) const
```

Возвращает результат s_.at с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает s_.at(pos)
```

<a id="sym-1766147"></a>

## boost::urls::grammar::string_view_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 344 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::urls::grammar::string_view_base::front() const
```

Возвращает результат s_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает s_.front()
```

<a id="sym-1766148"></a>

## boost::urls::grammar::string_view_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 356 · function

```
BOOST_CXX14_CONSTEXPR const_reference boost::urls::grammar::string_view_base::back() const
```

Возвращает результат s_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает s_.back()
```

<a id="sym-1766149"></a>

## boost::urls::grammar::string_view_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 368 · function

```
BOOST_CONSTEXPR const_pointer boost::urls::grammar::string_view_base::data() const
```

Возвращает результат s_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает s_.data()
```

<a id="sym-1766150"></a>

## boost::urls::grammar::string_view_base::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 384 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::copy(char * s,size_type n,size_type pos=0) const
```

Возвращает результат s_.copy с аргументами s, n, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–388

```
387 Возвращает s_.copy(s, n, pos)
```

<a id="sym-1766151"></a>

## boost::urls::grammar::string_view_base::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 398 · function

```
BOOST_CXX14_CONSTEXPR core::string_view boost::urls::grammar::string_view_base::substr(size_type pos=0,size_type n=core::string_view::npos) const
```

Возвращает результат s_.substr с аргументами pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 398–402

```
401 Возвращает s_.substr(pos, n)
```

<a id="sym-1766152"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 414 · function

```
BOOST_CXX14_CONSTEXPR int boost::urls::grammar::string_view_base::compare(core::string_view str) const
```

Возвращает результат s_.compare с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает s_.compare(str)
```

<a id="sym-1766153"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 428 · function

```
BOOST_CONSTEXPR int boost::urls::grammar::string_view_base::compare(size_type pos1,size_type n1,core::string_view str) const
```

Возвращает результат s_.compare с аргументами pos1, n1, str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–432

```
431 Возвращает s_.compare(pos1, n1, str)
```

<a id="sym-1766154"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 445 · function

```
BOOST_CONSTEXPR int boost::urls::grammar::string_view_base::compare(size_type pos1,size_type n1,core::string_view str,size_type pos2,size_type n2) const
```

Возвращает результат s_.compare с аргументами pos1, n1, str, pos2, n2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–450

```
449 Возвращает s_.compare(pos1, n1, str, pos2, n2)
```

<a id="sym-1766155"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 459 · function

```
BOOST_CONSTEXPR int boost::urls::grammar::string_view_base::compare(char const * s) const
```

Возвращает результат s_.compare с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–463

```
462 Возвращает s_.compare(s)
```

<a id="sym-1766156"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 474 · function

```
BOOST_CONSTEXPR int boost::urls::grammar::string_view_base::compare(size_type pos1,size_type n1,char const * s) const
```

Возвращает результат s_.compare с аргументами pos1, n1, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–478

```
477 Возвращает s_.compare(pos1, n1, s)
```

<a id="sym-1766157"></a>

## boost::urls::grammar::string_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 490 · function

```
BOOST_CONSTEXPR int boost::urls::grammar::string_view_base::compare(size_type pos1,size_type n1,char const * s,size_type n2) const
```

Возвращает результат s_.compare с аргументами pos1, n1, s, n2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–495

```
494 Возвращает s_.compare(pos1, n1, s, n2)
```

<a id="sym-1766158"></a>

## boost::urls::grammar::string_view_base::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 506 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::starts_with(core::string_view x) const
```

Возвращает результат s_.starts_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–510

```
509 Возвращает s_.starts_with(x)
```

<a id="sym-1766159"></a>

## boost::urls::grammar::string_view_base::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 519 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::starts_with(char x) const
```

Возвращает результат s_.starts_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–523

```
522 Возвращает s_.starts_with(x)
```

<a id="sym-1766160"></a>

## boost::urls::grammar::string_view_base::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 532 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::starts_with(char const * x) const
```

Возвращает результат s_.starts_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–536

```
535 Возвращает s_.starts_with(x)
```

<a id="sym-1766161"></a>

## boost::urls::grammar::string_view_base::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 547 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::ends_with(core::string_view x) const
```

Возвращает результат s_.ends_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–551

```
550 Возвращает s_.ends_with(x)
```

<a id="sym-1766162"></a>

## boost::urls::grammar::string_view_base::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 560 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::ends_with(char x) const
```

Возвращает результат s_.ends_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–564

```
563 Возвращает s_.ends_with(x)
```

<a id="sym-1766163"></a>

## boost::urls::grammar::string_view_base::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 573 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::ends_with(char const * x) const
```

Возвращает результат s_.ends_with с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–577

```
576 Возвращает s_.ends_with(x)
```

<a id="sym-1766164"></a>

## boost::urls::grammar::string_view_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 589 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::find(core::string_view str,size_type pos=0) const
```

Возвращает результат s_.find с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–593

```
592 Возвращает s_.find(str, pos)
```

<a id="sym-1766165"></a>

## boost::urls::grammar::string_view_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 603 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find(char c,size_type pos=0) const
```

Возвращает результат s_.find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–607

```
606 Возвращает s_.find(c, pos)
```

<a id="sym-1766166"></a>

## boost::urls::grammar::string_view_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 618 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.find с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–622

```
621 Возвращает s_.find(s, pos, n)
```

<a id="sym-1766167"></a>

## boost::urls::grammar::string_view_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 632 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::find(char const * s,size_type pos=0) const
```

Возвращает результат s_.find с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–636

```
635 Возвращает s_.find(s, pos)
```

<a id="sym-1766168"></a>

## boost::urls::grammar::string_view_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 648 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::rfind(core::string_view str,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.rfind с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–652

```
651 Возвращает s_.rfind(str, pos)
```

<a id="sym-1766169"></a>

## boost::urls::grammar::string_view_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 662 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::rfind(char c,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–666

```
665 Возвращает s_.rfind(c, pos)
```

<a id="sym-1766170"></a>

## boost::urls::grammar::string_view_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 677 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::rfind(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.rfind с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–681

```
680 Возвращает s_.rfind(s, pos, n)
```

<a id="sym-1766171"></a>

## boost::urls::grammar::string_view_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 691 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::rfind(char const * s,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.rfind с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–695

```
694 Возвращает s_.rfind(s, pos)
```

<a id="sym-1766172"></a>

## boost::urls::grammar::string_view_base::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 707 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_of(core::string_view str,size_type pos=0) const
```

Возвращает результат s_.find_first_of с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–711

```
710 Возвращает s_.find_first_of(str, pos)
```

<a id="sym-1766173"></a>

## boost::urls::grammar::string_view_base::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 721 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_of(char c,size_type pos=0) const
```

Возвращает результат s_.find_first_of с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–725

```
724 Возвращает s_.find_first_of(c, pos)
```

<a id="sym-1766174"></a>

## boost::urls::grammar::string_view_base::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 736 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_of(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.find_first_of с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–740

```
739 Возвращает s_.find_first_of(s, pos, n)
```

<a id="sym-1766175"></a>

## boost::urls::grammar::string_view_base::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 750 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_of(char const * s,size_type pos=0) const
```

Возвращает результат s_.find_first_of с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–754

```
753 Возвращает s_.find_first_of(s, pos)
```

<a id="sym-1766176"></a>

## boost::urls::grammar::string_view_base::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 766 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_of(core::string_view str,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_of с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–770

```
769 Возвращает s_.find_last_of(str, pos)
```

<a id="sym-1766177"></a>

## boost::urls::grammar::string_view_base::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 780 · function

```
BOOST_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_of(char c,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_of с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–784

```
783 Возвращает s_.find_last_of(c, pos)
```

<a id="sym-1766178"></a>

## boost::urls::grammar::string_view_base::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 795 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_of(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.find_last_of с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–799

```
798 Возвращает s_.find_last_of(s, pos, n)
```

<a id="sym-1766179"></a>

## boost::urls::grammar::string_view_base::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 809 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_of(char const * s,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_of с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–813

```
812 Возвращает s_.find_last_of(s, pos)
```

<a id="sym-1766180"></a>

## boost::urls::grammar::string_view_base::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 825 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_not_of(core::string_view str,size_type pos=0) const
```

Возвращает результат s_.find_first_not_of с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–829

```
828 Возвращает s_.find_first_not_of(str, pos)
```

<a id="sym-1766181"></a>

## boost::urls::grammar::string_view_base::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 839 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_not_of(char c,size_type pos=0) const
```

Возвращает результат s_.find_first_not_of с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–843

```
842 Возвращает s_.find_first_not_of(c, pos)
```

<a id="sym-1766182"></a>

## boost::urls::grammar::string_view_base::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 854 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_not_of(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.find_first_not_of с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–858

```
857 Возвращает s_.find_first_not_of(s, pos, n)
```

<a id="sym-1766183"></a>

## boost::urls::grammar::string_view_base::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 868 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_first_not_of(char const * s,size_type pos=0) const
```

Возвращает результат s_.find_first_not_of с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–872

```
871 Возвращает s_.find_first_not_of(s, pos)
```

<a id="sym-1766184"></a>

## boost::urls::grammar::string_view_base::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 884 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_not_of(core::string_view str,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_not_of с аргументами str, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–888

```
887 Возвращает s_.find_last_not_of(str, pos)
```

<a id="sym-1766185"></a>

## boost::urls::grammar::string_view_base::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 898 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_not_of(char c,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_not_of с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–902

```
901 Возвращает s_.find_last_not_of(c, pos)
```

<a id="sym-1766186"></a>

## boost::urls::grammar::string_view_base::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 913 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_not_of(char const * s,size_type pos,size_type n) const
```

Возвращает результат s_.find_last_not_of с аргументами s, pos, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–917

```
916 Возвращает s_.find_last_not_of(s, pos, n)
```

<a id="sym-1766187"></a>

## boost::urls::grammar::string_view_base::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 927 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::urls::grammar::string_view_base::find_last_not_of(char const * s,size_type pos=core::string_view::npos) const
```

Возвращает результат s_.find_last_not_of с аргументами s, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–931

```
930 Возвращает s_.find_last_not_of(s, pos)
```

<a id="sym-1766188"></a>

## boost::urls::grammar::string_view_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 942 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::contains(core::string_view sv) const
```

Возвращает результат s_.contains с аргументами sv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает s_.contains(sv)
```

<a id="sym-1766189"></a>

## boost::urls::grammar::string_view_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 954 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::grammar::string_view_base::contains(char c) const
```

Возвращает результат s_.contains с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает s_.contains(c)
```

<a id="sym-1766190"></a>

## boost::urls::grammar::string_view_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 966 · function

```
BOOST_CONSTEXPR bool boost::urls::grammar::string_view_base::contains(char const * s) const
```

Возвращает результат s_.contains с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–969

```
968 Возвращает s_.contains(s)
```

<a id="sym-1766191"></a>

## boost::urls::grammar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 999 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator ==(S0 const & s0,S1 const & s1)
```

AST · строки 999–1005

```
1004 Возвращает urls::detail::to_sv(s0) == urls::detail::to_sv(s1)
```

<a id="sym-1766192"></a>

## boost::urls::grammar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1018 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator !=(S0 const & s0,S1 const & s1)
```

AST · строки 1018–1024

```
1023 Возвращает urls::detail::to_sv(s0) != urls::detail::to_sv(s1)
```

<a id="sym-1766193"></a>

## boost::urls::grammar::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1037 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator <(S0 const & s0,S1 const & s1)
```

AST · строки 1037–1043

```
1042 Возвращает urls::detail::to_sv(s0) < urls::detail::to_sv(s1)
```

<a id="sym-1766194"></a>

## boost::urls::grammar::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1056 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator <=(S0 const & s0,S1 const & s1)
```

AST · строки 1056–1062

```
1061 Возвращает urls::detail::to_sv(s0) <= urls::detail::to_sv(s1)
```

<a id="sym-1766195"></a>

## boost::urls::grammar::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1075 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator >(S0 const & s0,S1 const & s1)
```

AST · строки 1075–1081

```
1080 Возвращает urls::detail::to_sv(s0) > urls::detail::to_sv(s1)
```

<a id="sym-1766196"></a>

## boost::urls::grammar::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1094 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::grammar::operator >=(S0 const & s0,S1 const & s1)
```

AST · строки 1094–1100

```
1099 Возвращает urls::detail::to_sv(s0) >= urls::detail::to_sv(s1)
```

<a id="sym-1766197"></a>

## boost::urls::grammar::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1125 · prototype

```
BOOST_URL_DECL std::ostream & boost::urls::grammar::operator <<(std::ostream & os,string_view_base const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766198"></a>

## boost::urls::detail::to_sv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/string_view_base.hpp, строка 1136 · function

```
core::string_view boost::urls::detail::to_sv(grammar::string_view_base const & s)
```

AST с фрагментами · строки 1136–1139

```
1138 Возвращает s.operator core::string_view()
```

<a id="sym-1766199"></a>

## boost::urls::grammar::implementation_defined::token_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/token_rule.hpp, строка 33 · prototype

```
auto boost::urls::grammar::implementation_defined::token_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766007)

<a id="sym-1766200"></a>

## boost::urls::grammar::implementation_defined::token_rule_t::token_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/token_rule.hpp, строка 40 · function

```
boost::urls::grammar::implementation_defined::token_rule_t::token_rule_t(CharSet const & cs)
```

AST · строки 40–44

```
42 Инициализирует — : cs_(cs)
43 Пустое тело функции.
```

<a id="sym-1766201"></a>

## boost::urls::grammar::token_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/token_rule.hpp, строка 82 · function

```
auto boost::urls::grammar::token_rule(CS const & cs)
```

AST · строки 82–87

```
86 Возвращает {cs}
```

<a id="sym-1766202"></a>

## boost::urls::grammar::implementation_defined::tuple_rule_t::tuple_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 49 · function

```
boost::urls::grammar::implementation_defined::tuple_rule_t::tuple_rule_t(R0 const & r0,Rn const &...rn)
```

AST · строки 49–57

```
52 Инициализирует — : empty_value< detail::tuple<R0, Rn...>>( empty_init, r0, rn...)
56 Пустое тело функции.
```

<a id="sym-1766203"></a>

## boost::urls::grammar::implementation_defined::tuple_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 60 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::tuple_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766021)

<a id="sym-1766204"></a>

## boost::urls::grammar::tuple_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 129 · function

```
auto boost::urls::grammar::tuple_rule(R0 const & r0,Rn const &...rn)
```

AST · строки 129–140

```
135 Вызывает BOOST_STATIC_ASSERT( mp11::mp_all< is_rule<R0>, is_rule<Rn>...>::value)
139 Возвращает { r0, rn... }
```

<a id="sym-1766205"></a>

## boost::urls::grammar::implementation_defined::squelch_rule_t::squelch_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 151 · function

```
boost::urls::grammar::implementation_defined::squelch_rule_t::squelch_rule_t(Rule const & r)
```

AST · строки 151–156

```
153 Инициализирует — : empty_value<Rule>( empty_init, r)
155 Пустое тело функции.
```

<a id="sym-1766206"></a>

## boost::urls::grammar::implementation_defined::squelch_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 159 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::squelch_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 159–167

```
163 Объявляет — auto rv = this->get().parse(it, end);
164 Если (rv.error())
165   Возвращает rv.error()
166 Возвращает {}
```

<a id="sym-1766207"></a>

## boost::urls::grammar::BOOST_URL_IMPLEMENTATION_DEFINED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/tuple_rule.hpp, строка 223 · function

```
boost::urls::grammar::BOOST_URL_IMPLEMENTATION_DEFINED(implementation_defined::squelch_rule_t<R>)
```

Границы Ctags · строки 223–228

```
226 Вызывает BOOST_STATIC_ASSERT(is_rule<R>::value)
227 Возвращает { r }
```

<a id="sym-1766208"></a>

## boost::urls::grammar::implementation_defined::variant_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/variant_rule.hpp, строка 34 · prototype

```
system::result<value_type> boost::urls::grammar::implementation_defined::variant_rule_t::parse(char const * & it,char const * end) const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766025)

<a id="sym-1766209"></a>

## boost::urls::grammar::implementation_defined::variant_rule_t::variant_rule_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/variant_rule.hpp, строка 40 · function

```
boost::urls::grammar::implementation_defined::variant_rule_t::variant_rule_t(R0 const & r0,Rn const &...rn)
```

AST · строки 40–45

```
43 Инициализирует — : rn_(r0, rn...)
44 Пустое тело функции.
```

<a id="sym-1766210"></a>

## boost::urls::grammar::variant_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/variant_rule.hpp, строка 110 · prototype

```
auto boost::urls::grammar::variant_rule(R0 const & r0,Rn const &...rn)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766026)

<a id="sym-1766211"></a>

## boost::urls::ignore_case_param::ignore_case_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ignore_case.hpp, строка 69 · prototype

```
boost::urls::ignore_case_param::ignore_case_param()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766212"></a>

## boost::urls::ignore_case_param::ignore_case_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ignore_case.hpp, строка 90 · function

```
boost::urls::ignore_case_param::ignore_case_param(implementation_defined::ignore_case_t)
```

AST · строки 90–94

```
92 Инициализирует — : value_(true)
93 Пустое тело функции.
```

<a id="sym-1766213"></a>

## boost::urls::ignore_case_param::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ignore_case.hpp, строка 106 · function

```
boost::urls::ignore_case_param::operator bool() const
```

Границы Ctags · строки 106–110

```
109 Возвращает value_
```

<a id="sym-1766214"></a>

## boost::urls::decode_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 27 · function

```
boost::urls::decode_view::iterator::iterator(char const * str,bool space_as_plus)
```

AST · строки 27–35

```
30 Инициализирует — : begin_(str) , pos_(str) , space_as_plus_( space_as_plus)
34 Пустое тело функции.
```

<a id="sym-1766215"></a>

## boost::urls::decode_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 38 · function

```
boost::urls::decode_view::iterator::iterator(char const * str,size_type n,bool space_as_plus)
```

AST · строки 38–46

```
42 Инициализирует — : begin_(str) , pos_(str + n) , space_as_plus_(space_as_plus)
45 Пустое тело функции.
```

<a id="sym-1766216"></a>

## boost::urls::decode_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 58 · prototype

```
boost::urls::decode_view::iterator::iterator()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766217"></a>

## boost::urls::decode_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 60 · prototype

```
boost::urls::decode_view::iterator::iterator(iterator const &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766218"></a>

## boost::urls::decode_view::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 63 · prototype

```
iterator & boost::urls::decode_view::iterator::operator =(iterator const &)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766219"></a>

## boost::urls::decode_view::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 67 · prototype

```
BOOST_URL_DECL reference boost::urls::decode_view::iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766220"></a>

## boost::urls::decode_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 70 · function

```
iterator & boost::urls::decode_view::iterator::operator ++()
```

AST · строки 70–78

```
72 Вызывает BOOST_ASSERT(pos_ != nullptr)
73 Если (*pos_ != '%')
74   Операция — ++pos_
75 Иначе
76   Обновляет pos_ операцией += с 3
77 Возвращает *this
```

<a id="sym-1766221"></a>

## boost::urls::decode_view::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 81 · function

```
iterator & boost::urls::decode_view::iterator::operator --()
```

AST · строки 81–90

```
83 Вызывает BOOST_ASSERT(pos_ != begin_)
84 Если (pos_ - begin_ < 3 || pos_[-3] != '%')
86   Операция — --pos_
87 Иначе
88   Обновляет pos_ операцией -= с 3
89 Возвращает *this
```

<a id="sym-1766222"></a>

## boost::urls::decode_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 93 · function

```
iterator boost::urls::decode_view::iterator::operator ++(int)
```

AST · строки 93–98

```
95 Объявляет — auto tmp = *this;
96 Операция — ++*this
97 Возвращает tmp
```

<a id="sym-1766223"></a>

## boost::urls::decode_view::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 101 · function

```
iterator boost::urls::decode_view::iterator::operator --(int)
```

AST · строки 101–106

```
103 Объявляет — auto tmp = *this;
104 Операция — --*this
105 Возвращает tmp
```

<a id="sym-1766224"></a>

## boost::urls::decode_view::iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 109 · function

```
char const * boost::urls::decode_view::iterator::base()
```

AST · строки 109–112

```
111 Возвращает pos_
```

<a id="sym-1766225"></a>

## boost::urls::decode_view::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 115 · function

```
bool boost::urls::decode_view::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда pos_ и правого операнда other.pos_.

AST · строки 115–119

```
118 Возвращает pos_ == other.pos_
```

<a id="sym-1766226"></a>

## boost::urls::decode_view::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 122 · function

```
bool boost::urls::decode_view::iterator::operator !=(iterator const & other) const
```

AST · строки 122–126

```
125 Возвращает !(*this == other)
```

<a id="sym-1766227"></a>

## boost::urls::decode_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 134 · function

```
auto boost::urls::decode_view::begin() const
```

AST · строки 134–138

```
137 Возвращает {p_, space_as_plus_}
```

<a id="sym-1766228"></a>

## boost::urls::decode_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 143 · function

```
auto boost::urls::decode_view::end() const
```

AST · строки 143–147

```
146 Возвращает {p_, n_, space_as_plus_}
```

<a id="sym-1766229"></a>

## boost::urls::decode_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 152 · function

```
auto boost::urls::decode_view::front() const
```

AST · строки 152–157

```
155 Вызывает BOOST_ASSERT( !empty() )
156 Возвращает *begin()
```

<a id="sym-1766230"></a>

## boost::urls::decode_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 162 · function

```
auto boost::urls::decode_view::back() const
```

AST · строки 162–167

```
165 Вызывает BOOST_ASSERT( !empty() )
166 Возвращает *--end()
```

<a id="sym-1766231"></a>

## boost::urls::detail::decoded_strcmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 174 · function

```
BOOST_CXX14_CONSTEXPR int boost::urls::detail::decoded_strcmp(decode_view s0,T s1)
```

AST · строки 174–191

```
176 Объявляет — auto const n0 = s0.size();
177 Объявляет — auto const n1 = s1.size();
178 Объявляет — auto n = (std::min)(n0, n1);
179 Объявляет — auto it0 = s0.begin();
180 Объявляет — auto it1 = s1.begin();
181 Цикл с условием — while (n--)
183   Объявляет — const char c0 = *it0++;
184   Объявляет — const char c1 = *it1++;
185   Если (c0 == c1)
186     Переходит к следующей итерации — continue;
187   Возвращает 1 - 2 * (static_cast<unsigned char>(c0) < static_cast<unsigned char>(c1))
190 Возвращает 1 - (n0 == n1) - 2 * (n0 < n1)
```

<a id="sym-1766232"></a>

## boost::urls::decode_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 203 · function

```
int boost::urls::decode_view::compare(core::string_view other) const
```

Возвращает результат detail::decoded_strcmp с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает detail::decoded_strcmp(*this, other)
```

<a id="sym-1766233"></a>

## boost::urls::decode_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/decode_view.hpp, строка 215 · function

```
int boost::urls::decode_view::compare(decode_view other) const
```

Возвращает результат detail::decoded_strcmp с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает detail::decoded_strcmp(*this, other)
```

<a id="sym-1766234"></a>

## boost::urls::encoded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 31 · function

```
std::size_t boost::urls::encoded_size(core::string_view s,CS const & unreserved,encoding_opts opt)
```

AST · строки 31–75

```
41 Вызывает BOOST_STATIC_ASSERT( grammar::is_charset<CS>::value)
44 Объявляет — std::size_t n = 0;
45 Объявляет — auto it = s.data();
46 Объявляет — auto const last = it + s.size();
48 Если (! opt.space_as_plus || unreserved(' '))
51   Цикл с условием — while(it != last)
53     Если (unreserved(*it))
54       Обновляет n операцией += с 1
55     Иначе
56       Обновляет n операцией += с 3
57     Операция — ++it
60 Иначе
62   Цикл с условием — while(it != last)
64     Объявляет — auto c = *it;
65     Если (unreserved(c))
66       Операция — ++n
67     Иначе
67       Если (c == ' ')
68         Операция — ++n
69       Иначе
70         Обновляет n операцией += с 3
71     Операция — ++it
74 Возвращает n
```

<a id="sym-1766235"></a>

## boost::urls::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 81 · function

```
std::size_t boost::urls::encode(char * dest,std::size_t size,core::string_view s,CS const & unreserved,encoding_opts opt)
```

AST · строки 81–165

```
93 Вызывает BOOST_STATIC_ASSERT( grammar::is_charset<CS>::value)
97 Вызывает BOOST_ASSERT(! unreserved('%'))
99 Объявляет — char const* const hex = detail::hexdigs[opt.lower_case];
101 Объявляет — auto const encode = [hex]( char*& dest, unsigned char c) noexcept { *dest++ = '%'; *dest++ = hex[c>>4]; *dest++ = hex[c&0xf]; };
110 Объявляет — auto it = s.data();
111 Объявляет — auto const end = dest + size;
112 Объявляет — auto const last = it + s.size();
113 Объявляет — auto const dest0 = dest;
114 Объявляет — auto const end3 = end - 3;
116 Если (! opt.space_as_plus)
118   Цикл с условием — while(it != last)
120     Если (unreserved(*it))
122       Если (dest == end)
123         Возвращает dest - dest0
124       Записывает в *dest++ значение *it++
125       Переходит к следующей итерации — continue;
127     Если (dest > end3)
128       Возвращает dest - dest0
129     Вызывает encode(dest, *it++)
131   Возвращает dest - dest0
133 Иначе
133   Если (! unreserved(' '))
140     Вызывает BOOST_ASSERT(! unreserved(' '))
142     Цикл с условием — while(it != last)
144       Если (unreserved(*it))
146         Если (dest == end)
147           Возвращает dest - dest0
148         Записывает в *dest++ значение *it++
149         Переходит к следующей итерации — continue;
151       Если (*it == ' ')
153         Если (dest == end)
154           Возвращает dest - dest0
155         Записывает в *dest++ значение '+'
156         Операция — ++it
157         Переходит к следующей итерации — continue;
159       Если (dest > end3)
160         Возвращает dest - dest0
161       Вызывает encode(dest, *it++)
164 Возвращает dest - dest0
```

<a id="sym-1766236"></a>

## boost::urls::encode::__anonf59177d10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 104 · function

```
boost::urls::encode::__anonf59177d10102( char*& dest, unsigned char c)
```

Лямбда AST · строки 104–108

```
101 Захват лямбды — [hex]
105 Записывает в *dest++ значение '%'
106 Записывает в *dest++ значение hex[c>>4]
107 Записывает в *dest++ значение hex[c&0xf]
```

<a id="sym-1766237"></a>

## boost::urls::encode_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 174 · function

```
std::size_t boost::urls::encode_unsafe(char * dest,std::size_t size,core::string_view s,CS const & unreserved,encoding_opts opt)
```

AST · строки 174–246

```
181 Вызывает BOOST_STATIC_ASSERT( grammar::is_charset<CS>::value)
185 Вызывает BOOST_ASSERT(! unreserved('%'))
187 Объявляет — auto it = s.data();
188 Объявляет — auto const last = it + s.size();
189 Объявляет — auto const end = dest + size;
190 Вызывает ignore_unused(end)
192 Объявляет — char const* const hex = detail::hexdigs[opt.lower_case];
194 Объявляет — auto const encode = [end, hex]( char*& dest, unsigned char c) noexcept { ignore_unused(end); *dest++ = '%'; BOOST_ASSERT(dest != end); *dest++ = hex[c>>4]; BOOST_ASSERT(dest != end); *dest++ = hex[c&0xf]; };
206 Объявляет — auto const dest0 = dest;
207 Если (! opt.space_as_plus)
209   Цикл с условием — while(it != last)
211     Вызывает BOOST_ASSERT(dest != end)
212     Если (unreserved(*it))
213       Записывает в *dest++ значение *it++
214     Иначе
215       Вызывает encode(dest, *it++)
218 Иначе
225   Вызывает BOOST_ASSERT(! unreserved(' '))
227   Цикл с условием — while(it != last)
229     Вызывает BOOST_ASSERT(dest != end)
230     Если (unreserved(*it))
232       Записывает в *dest++ значение *it++
234     Иначе
234       Если (*it == ' ')
236         Записывает в *dest++ значение '+'
237         Операция — ++it
239       Иначе
241         Вызывает encode(dest, *it++)
245 Возвращает dest - dest0
```

<a id="sym-1766238"></a>

## boost::urls::encode_unsafe::__anonf59177d10202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 197 · function

```
boost::urls::encode_unsafe::__anonf59177d10202( char*& dest, unsigned char c)
```

Лямбда AST · строки 197–204

```
194 Захват лямбды — [end, hex]
198 Вызывает ignore_unused(end)
199 Записывает в *dest++ значение '%'
200 Вызывает BOOST_ASSERT(dest != end)
201 Записывает в *dest++ значение hex[c>>4]
202 Вызывает BOOST_ASSERT(dest != end)
203 Записывает в *dest++ значение hex[c&0xf]
```

<a id="sym-1766239"></a>

## boost::urls::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/encode.hpp, строка 254 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::encode(core::string_view s,CS const & unreserved,encoding_opts opt,StringToken && token)
```

AST · строки 254–270

```
260 Вызывает BOOST_STATIC_ASSERT( grammar::is_charset<CS>::value)
263 Объявляет — auto const n = encoded_size( s, unreserved, opt);
265 Объявляет — auto p = token.prepare(n);
266 Если (n > 0)
267   Вызывает encode_unsafe( p, n, s, unreserved, opt)
269 Возвращает token.result()
```

<a id="sym-1766240"></a>

## boost::urls::detail::error_cat_type::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 36 · prototype

```
BOOST_URL_DECL const char * boost::urls::detail::error_cat_type::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766241"></a>

## boost::urls::detail::error_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 40 · prototype

```
BOOST_URL_DECL std::string boost::urls::detail::error_cat_type::message(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766242"></a>

## boost::urls::detail::error_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 44 · prototype

```
BOOST_URL_DECL char const * boost::urls::detail::error_cat_type::message(int,char *,std::size_t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766243"></a>

## boost::urls::detail::error_cat_type::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 50 · prototype

```
BOOST_URL_DECL system::error_condition boost::urls::detail::error_cat_type::default_error_condition(int code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766244"></a>

## boost::urls::detail::error_cat_type::error_cat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 53 · function

```
BOOST_SYSTEM_CONSTEXPR boost::urls::detail::error_cat_type::error_cat_type()
```

Границы Ctags · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-1766245"></a>

## boost::urls::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/error.hpp, строка 67 · function

```
BOOST_SYSTEM_CONSTEXPR system::error_code boost::urls::make_error_code(error ev)
```

AST · строки 67–74

```
70 Возвращает system::error_code{ static_cast<std::underlying_type< error>::type>(ev), detail::error_cat}
```

<a id="sym-1766246"></a>

## boost::urls::params_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 30 · prototype

```
boost::urls::params_base::iterator::iterator(detail::query_ref const & ref,encoding_opts opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766247"></a>

## boost::urls::params_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 34 · prototype

```
boost::urls::params_base::iterator::iterator(detail::query_ref const & impl,encoding_opts opt,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766248"></a>

## boost::urls::params_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 39 · function

```
boost::urls::params_base::iterator::iterator(detail::params_iter_impl const & it,encoding_opts opt)
```

AST · строки 39–45

```
42 Инициализирует — : it_(it) , space_as_plus_(opt.space_as_plus)
44 Пустое тело функции.
```

<a id="sym-1766249"></a>

## boost::urls::params_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 56 · prototype

```
boost::urls::params_base::iterator::iterator()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766250"></a>

## boost::urls::params_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 57 · prototype

```
boost::urls::params_base::iterator::iterator(iterator const &)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766251"></a>

## boost::urls::params_base::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 58 · prototype

```
iterator & boost::urls::params_base::iterator::operator =(iterator const &)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766252"></a>

## boost::urls::params_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 62 · function

```
iterator & boost::urls::params_base::iterator::operator ++()
```

AST · строки 62–66

```
64 Вызывает it_.increment()
65 Возвращает *this
```

<a id="sym-1766253"></a>

## boost::urls::params_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 69 · function

```
iterator boost::urls::params_base::iterator::operator ++(int)
```

AST · строки 69–74

```
71 Объявляет — auto tmp = *this;
72 Операция — ++*this
73 Возвращает tmp
```

<a id="sym-1766254"></a>

## boost::urls::params_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 77 · function

```
iterator & boost::urls::params_base::iterator::operator --()
```

AST · строки 77–81

```
79 Вызывает it_.decrement()
80 Возвращает *this
```

<a id="sym-1766255"></a>

## boost::urls::params_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 84 · function

```
iterator boost::urls::params_base::iterator::operator --(int)
```

AST · строки 84–89

```
86 Объявляет — auto tmp = *this;
87 Операция — --*this
88 Возвращает tmp
```

<a id="sym-1766256"></a>

## boost::urls::params_base::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 92 · prototype

```
reference boost::urls::params_base::iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766257"></a>

## boost::urls::params_base::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 95 · prototype

```
pointer boost::urls::params_base::iterator::operator ->() const
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1766258"></a>

## boost::urls::params_base::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 98 · function

```
bool boost::urls::params_base::iterator::operator ==(iterator const & other) const
```

Возвращает результат it_.equal с аргументами other.it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–102

```
101 Возвращает it_.equal(other.it_)
```

<a id="sym-1766259"></a>

## boost::urls::params_base::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_base.hpp, строка 105 · function

```
bool boost::urls::params_base::iterator::operator !=(iterator const & other) const
```

AST · строки 105–109

```
108 Возвращает ! it_.equal(other.it_)
```

<a id="sym-1766260"></a>

## boost::urls::params_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 32 · prototype

```
boost::urls::params_encoded_base::iterator::iterator(detail::query_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766261"></a>

## boost::urls::params_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 33 · prototype

```
boost::urls::params_encoded_base::iterator::iterator(detail::query_ref const & ref,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766262"></a>

## boost::urls::params_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 34 · function

```
boost::urls::params_encoded_base::iterator::iterator(detail::params_iter_impl const & it)
```

AST · строки 34–38

```
36 Инициализирует — : it_(it)
37 Пустое тело функции.
```

<a id="sym-1766263"></a>

## boost::urls::params_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 50 · prototype

```
boost::urls::params_encoded_base::iterator::iterator()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766264"></a>

## boost::urls::params_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 51 · prototype

```
boost::urls::params_encoded_base::iterator::iterator(iterator const &)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766265"></a>

## boost::urls::params_encoded_base::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 52 · prototype

```
iterator & boost::urls::params_encoded_base::iterator::operator =(iterator const &)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766266"></a>

## boost::urls::params_encoded_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 56 · function

```
iterator & boost::urls::params_encoded_base::iterator::operator ++()
```

AST · строки 56–60

```
58 Вызывает it_.increment()
59 Возвращает *this
```

<a id="sym-1766267"></a>

## boost::urls::params_encoded_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 63 · function

```
iterator boost::urls::params_encoded_base::iterator::operator ++(int)
```

AST · строки 63–68

```
65 Объявляет — auto tmp = *this;
66 Операция — ++*this
67 Возвращает tmp
```

<a id="sym-1766268"></a>

## boost::urls::params_encoded_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 71 · function

```
iterator & boost::urls::params_encoded_base::iterator::operator --()
```

AST · строки 71–75

```
73 Вызывает it_.decrement()
74 Возвращает *this
```

<a id="sym-1766269"></a>

## boost::urls::params_encoded_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 78 · function

```
iterator boost::urls::params_encoded_base::iterator::operator --(int)
```

AST · строки 78–83

```
80 Объявляет — auto tmp = *this;
81 Операция — --*this
82 Возвращает tmp
```

<a id="sym-1766270"></a>

## boost::urls::params_encoded_base::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 86 · function

```
reference boost::urls::params_encoded_base::iterator::operator *() const
```

Возвращает результат it_.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает it_.dereference()
```

<a id="sym-1766271"></a>

## boost::urls::params_encoded_base::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 92 · function

```
pointer boost::urls::params_encoded_base::iterator::operator ->() const
```

Возвращает результат it_.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает it_.dereference()
```

<a id="sym-1766272"></a>

## boost::urls::params_encoded_base::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 99 · function

```
bool boost::urls::params_encoded_base::operator ==(iterator const & it0,iterator const & it1)
```

Возвращает результат it0.it_.equal с аргументами it1.it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–104

```
103 Возвращает it0.it_.equal(it1.it_)
```

<a id="sym-1766273"></a>

## boost::urls::params_encoded_base::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 108 · function

```
bool boost::urls::params_encoded_base::operator !=(iterator const & it0,iterator const & it1)
```

AST · строки 108–113

```
112 Возвращает ! it0.it_.equal(it1.it_)
```

<a id="sym-1766274"></a>

## boost::urls::params_encoded_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 125 · function

```
bool boost::urls::params_encoded_base::contains(pct_string_view key,ignore_case_param ic) const
```

AST · строки 125–131

```
129 Возвращает find_impl( begin().it_, key, ic) != end()
```

<a id="sym-1766275"></a>

## boost::urls::params_encoded_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 136 · function

```
auto boost::urls::params_encoded_base::find(pct_string_view key,ignore_case_param ic) const
```

AST · строки 136–143

```
141 Возвращает find_impl( begin().it_, key, ic)
```

<a id="sym-1766276"></a>

## boost::urls::params_encoded_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 148 · function

```
auto boost::urls::params_encoded_base::find(iterator it,pct_string_view key,ignore_case_param ic) const
```

Возвращает результат find_impl с аргументами  it.it_, key, ic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–156

```
154 Возвращает find_impl( it.it_, key, ic)
```

<a id="sym-1766277"></a>

## boost::urls::params_encoded_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 161 · function

```
auto boost::urls::params_encoded_base::find_last(pct_string_view key,ignore_case_param ic) const
```

AST · строки 161–168

```
166 Возвращает find_last_impl( end().it_, key, ic)
```

<a id="sym-1766278"></a>

## boost::urls::params_encoded_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_base.hpp, строка 173 · function

```
auto boost::urls::params_encoded_base::find_last(iterator it,pct_string_view key,ignore_case_param ic) const
```

Возвращает результат find_last_impl с аргументами  it.it_, key, ic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–181

```
179 Возвращает find_last_impl( it.it_, key, ic)
```

<a id="sym-1766279"></a>

## boost::urls::params_encoded_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 29 · function

```
void boost::urls::params_encoded_ref::clear()
```

Передаёт управление u_->remove_query без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает u_->remove_query()
```

<a id="sym-1766280"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 37 · function

```
void boost::urls::params_encoded_ref::assign(FwdIt first,FwdIt last)
```

AST с фрагментами · строки 37–54

```
44 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
51 Вложенное определение — assign(first, last,
53 Фрагмент с неоднозначным синтаксисом — )
53 Операция — ;
```

<a id="sym-1766281"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 59 · function

```
iterator boost::urls::params_encoded_ref::append(param_pct_view const & p)
```

AST · строки 59–64

```
63 Возвращает insert(end(), p)
```

<a id="sym-1766282"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 69 · function

```
iterator boost::urls::params_encoded_ref::append(std::initializer_list<param_pct_view> init)
```

AST · строки 69–75

```
74 Возвращает insert(end(), init)
```

<a id="sym-1766283"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 80 · function

```
iterator boost::urls::params_encoded_ref::append(FwdIt first,FwdIt last)
```

AST · строки 80–98

```
89 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
96 Возвращает insert( end(), first, last)
```

<a id="sym-1766284"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 103 · function

```
iterator boost::urls::params_encoded_ref::insert(iterator before,FwdIt first,FwdIt last)
```

AST с фрагментами · строки 103–127

```
114 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
121 Возвращает insert( before, first, last, typename std::iterator_traits< FwdIt>::iterator_category{})
```

<a id="sym-1766285"></a>

## boost::urls::params_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 132 · function

```
iterator boost::urls::params_encoded_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

AST · строки 132–155

```
144 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
151 Возвращает u_->edit_params( from.it_, to.it_, detail::make_params_encoded_iter( first, last))
```

<a id="sym-1766286"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 166 · function

```
void boost::urls::params_encoded_ref::assign(FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 166–174

```
169 Вызывает u_->edit_params( begin().it_, end().it_, detail::make_params_encoded_iter( first, last))
```

<a id="sym-1766287"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_encoded_ref.hpp, строка 179 · function

```
iterator boost::urls::params_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 179–191

```
186 Возвращает u_->edit_params( before.it_, before.it_, detail::make_params_encoded_iter( first, last))
```

<a id="sym-1766288"></a>

## boost::urls::params_ref::params_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 25 · function

```
boost::urls::params_ref::params_ref(url_base & u,encoding_opts opt)
```

AST · строки 25–31

```
28 Инициализирует — : params_base(u.impl_, opt) , u_(&u)
30 Пустое тело функции.
```

<a id="sym-1766289"></a>

## boost::urls::params_ref::params_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 41 · function

```
boost::urls::params_ref::params_ref(params_ref const & other,encoding_opts opt)
```

AST · строки 41–46

```
44 Инициализирует — : params_ref(*other.u_, opt)
45 Пустое тело функции.
```

<a id="sym-1766290"></a>

## boost::urls::params_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 51 · function

```
params_ref & boost::urls::params_ref::operator =(std::initializer_list<param_view> init)
```

AST · строки 51–57

```
55 Вызывает assign(init)
56 Возвращает *this
```

<a id="sym-1766291"></a>

## boost::urls::params_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 68 · function

```
void boost::urls::params_ref::clear()
```

Передаёт управление u_->remove_query без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает u_->remove_query()
```

<a id="sym-1766292"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 78 · function

```
void boost::urls::params_ref::assign(FwdIt first,FwdIt last)
```

AST с фрагментами · строки 78–95

```
85 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
92 Вложенное определение — assign(first, last,
94 Фрагмент с неоднозначным синтаксисом — )
94 Операция — ;
```

<a id="sym-1766293"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 100 · function

```
iterator boost::urls::params_ref::append(param_view const & p)
```

AST · строки 100–105

```
104 Возвращает insert(end(), p)
```

<a id="sym-1766294"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 110 · function

```
iterator boost::urls::params_ref::append(std::initializer_list<param_view> init)
```

AST · строки 110–116

```
115 Возвращает insert(end(), init)
```

<a id="sym-1766295"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 121 · function

```
iterator boost::urls::params_ref::append(FwdIt first,FwdIt last)
```

AST · строки 121–138

```
129 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
136 Возвращает insert( end(), first, last)
```

<a id="sym-1766296"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 143 · function

```
iterator boost::urls::params_ref::insert(iterator before,FwdIt first,FwdIt last)
```

AST с фрагментами · строки 143–167

```
154 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
161 Возвращает insert( before, first, last, typename std::iterator_traits< FwdIt>::iterator_category{})
```

<a id="sym-1766297"></a>

## boost::urls::params_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 172 · function

```
iterator boost::urls::params_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

AST · строки 172–197

```
184 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, param_view>::value, "Type requirements not met");
191 Возвращает iterator( u_->edit_params( from.it_, to.it_, detail::make_params_iter( first, last)), opt_)
```

<a id="sym-1766298"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 208 · function

```
void boost::urls::params_ref::assign(FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 208–216

```
211 Вызывает u_->edit_params( begin().it_, end().it_, detail::make_params_iter( first, last))
```

<a id="sym-1766299"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/params_ref.hpp, строка 221 · function

```
iterator boost::urls::params_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 221–235

```
228 Возвращает iterator( u_->edit_params( before.it_, before.it_, detail::make_params_iter( first, last)), opt_)
```

<a id="sym-1766300"></a>

## boost::urls::segments_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 28 · prototype

```
boost::urls::segments_base::iterator::iterator(detail::path_ref const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766301"></a>

## boost::urls::segments_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 29 · prototype

```
boost::urls::segments_base::iterator::iterator(detail::path_ref const &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766302"></a>

## boost::urls::segments_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 31 · function

```
boost::urls::segments_base::iterator::iterator(detail::segments_iter_impl const & it)
```

AST · строки 31–35

```
33 Инициализирует — : it_(it)
34 Пустое тело функции.
```

<a id="sym-1766303"></a>

## boost::urls::segments_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 46 · prototype

```
boost::urls::segments_base::iterator::iterator()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766304"></a>

## boost::urls::segments_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 47 · prototype

```
boost::urls::segments_base::iterator::iterator(iterator const &)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766305"></a>

## boost::urls::segments_base::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 48 · prototype

```
iterator & boost::urls::segments_base::iterator::operator =(iterator const &)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766306"></a>

## boost::urls::segments_base::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 53 · prototype

```
BOOST_URL_DECL reference boost::urls::segments_base::iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766307"></a>

## boost::urls::segments_base::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 56 · prototype

```
pointer boost::urls::segments_base::iterator::operator ->() const
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1766308"></a>

## boost::urls::segments_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 59 · function

```
iterator & boost::urls::segments_base::iterator::operator ++()
```

AST · строки 59–63

```
61 Вызывает it_.increment()
62 Возвращает *this
```

<a id="sym-1766309"></a>

## boost::urls::segments_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 66 · function

```
iterator & boost::urls::segments_base::iterator::operator --()
```

AST · строки 66–70

```
68 Вызывает it_.decrement()
69 Возвращает *this
```

<a id="sym-1766310"></a>

## boost::urls::segments_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 73 · function

```
iterator boost::urls::segments_base::iterator::operator ++(int)
```

AST · строки 73–78

```
75 Объявляет — auto tmp = *this;
76 Операция — ++*this
77 Возвращает tmp
```

<a id="sym-1766311"></a>

## boost::urls::segments_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 81 · function

```
iterator boost::urls::segments_base::iterator::operator --(int)
```

AST · строки 81–86

```
83 Объявляет — auto tmp = *this;
84 Операция — --*this
85 Возвращает tmp
```

<a id="sym-1766312"></a>

## boost::urls::segments_base::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 89 · function

```
bool boost::urls::segments_base::iterator::operator ==(iterator const & other) const
```

Возвращает результат it_.equal с аргументами other.it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает it_.equal(other.it_)
```

<a id="sym-1766313"></a>

## boost::urls::segments_base::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 96 · function

```
bool boost::urls::segments_base::iterator::operator !=(iterator const & other) const
```

AST · строки 96–100

```
99 Возвращает ! it_.equal(other.it_)
```

<a id="sym-1766314"></a>

## boost::urls::segments_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 108 · function

```
std::string boost::urls::segments_base::front() const
```

AST · строки 108–112

```
110 Вызывает BOOST_ASSERT(! empty())
111 Возвращает *begin()
```

<a id="sym-1766315"></a>

## boost::urls::segments_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_base.hpp, строка 117 · function

```
std::string boost::urls::segments_base::back() const
```

AST · строки 117–121

```
119 Вызывает BOOST_ASSERT(! empty())
120 Возвращает *--end()
```

<a id="sym-1766316"></a>

## boost::urls::segments_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 28 · prototype

```
boost::urls::segments_encoded_base::iterator::iterator(detail::path_ref const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766317"></a>

## boost::urls::segments_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 29 · prototype

```
boost::urls::segments_encoded_base::iterator::iterator(detail::path_ref const &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766318"></a>

## boost::urls::segments_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 31 · function

```
boost::urls::segments_encoded_base::iterator::iterator(detail::segments_iter_impl const & it)
```

AST · строки 31–35

```
33 Инициализирует — : it_(it)
34 Пустое тело функции.
```

<a id="sym-1766319"></a>

## boost::urls::segments_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 47 · prototype

```
boost::urls::segments_encoded_base::iterator::iterator()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766320"></a>

## boost::urls::segments_encoded_base::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 48 · prototype

```
boost::urls::segments_encoded_base::iterator::iterator(iterator const &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766321"></a>

## boost::urls::segments_encoded_base::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 49 · prototype

```
iterator & boost::urls::segments_encoded_base::iterator::operator =(iterator const &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766322"></a>

## boost::urls::segments_encoded_base::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 53 · function

```
reference boost::urls::segments_encoded_base::iterator::operator *() const
```

Возвращает результат it_.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает it_.dereference()
```

<a id="sym-1766323"></a>

## boost::urls::segments_encoded_base::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 59 · function

```
pointer boost::urls::segments_encoded_base::iterator::operator ->() const
```

Возвращает результат it_.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает it_.dereference()
```

<a id="sym-1766324"></a>

## boost::urls::segments_encoded_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 65 · function

```
iterator & boost::urls::segments_encoded_base::iterator::operator ++()
```

AST · строки 65–69

```
67 Вызывает it_.increment()
68 Возвращает *this
```

<a id="sym-1766325"></a>

## boost::urls::segments_encoded_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 72 · function

```
iterator & boost::urls::segments_encoded_base::iterator::operator --()
```

AST · строки 72–76

```
74 Вызывает it_.decrement()
75 Возвращает *this
```

<a id="sym-1766326"></a>

## boost::urls::segments_encoded_base::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 79 · function

```
iterator boost::urls::segments_encoded_base::iterator::operator ++(int)
```

AST · строки 79–84

```
81 Объявляет — auto tmp = *this;
82 Операция — ++*this
83 Возвращает tmp
```

<a id="sym-1766327"></a>

## boost::urls::segments_encoded_base::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 87 · function

```
iterator boost::urls::segments_encoded_base::iterator::operator --(int)
```

AST · строки 87–92

```
89 Объявляет — auto tmp = *this;
90 Операция — --*this
91 Возвращает tmp
```

<a id="sym-1766328"></a>

## boost::urls::segments_encoded_base::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 95 · function

```
bool boost::urls::segments_encoded_base::iterator::operator ==(iterator const & other) const
```

Возвращает результат it_.equal с аргументами other.it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–99

```
98 Возвращает it_.equal(other.it_)
```

<a id="sym-1766329"></a>

## boost::urls::segments_encoded_base::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 102 · function

```
bool boost::urls::segments_encoded_base::iterator::operator !=(iterator const & other) const
```

AST · строки 102–106

```
105 Возвращает ! it_.equal(other.it_)
```

<a id="sym-1766330"></a>

## boost::urls::segments_encoded_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 114 · function

```
pct_string_view boost::urls::segments_encoded_base::front() const
```

AST · строки 114–118

```
116 Вызывает BOOST_ASSERT(! empty())
117 Возвращает *begin()
```

<a id="sym-1766331"></a>

## boost::urls::segments_encoded_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_base.hpp, строка 123 · function

```
pct_string_view boost::urls::segments_encoded_base::back() const
```

AST · строки 123–127

```
125 Вызывает BOOST_ASSERT(! empty())
126 Возвращает *--end()
```

<a id="sym-1766332"></a>

## boost::urls::segments_encoded_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 31 · function

```
void boost::urls::segments_encoded_ref::clear()
```

AST · строки 31–34

```
33 Вызывает erase(begin(), end())
```

<a id="sym-1766333"></a>

## boost::urls::segments_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 39 · function

```
void boost::urls::segments_encoded_ref::assign(FwdIt first,FwdIt last)
```

AST · строки 39–59

```
47 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
54 Вызывает u_->edit_segments( begin().it_, end().it_, detail::make_segments_encoded_iter( first, last))
```

<a id="sym-1766334"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 64 · function

```
iterator boost::urls::segments_encoded_ref::insert(iterator before,FwdIt first,FwdIt last)
```

AST с фрагментами · строки 64–88

```
75 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
82 Возвращает insert( before, first, last, typename std::iterator_traits< FwdIt>::iterator_category{})
```

<a id="sym-1766335"></a>

## boost::urls::segments_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 93 · function

```
auto boost::urls::segments_encoded_ref::erase(iterator pos)
```

AST · строки 93–98

```
97 Возвращает erase(pos, std::next(pos))
```

<a id="sym-1766336"></a>

## boost::urls::segments_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 103 · function

```
iterator boost::urls::segments_encoded_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

AST · строки 103–127

```
115 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
122 Возвращает u_->edit_segments( from.it_, to.it_, detail::make_segments_encoded_iter( first, last))
```

<a id="sym-1766337"></a>

## boost::urls::segments_encoded_ref::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 134 · function

```
void boost::urls::segments_encoded_ref::push_back(pct_string_view s)
```

AST · строки 134–138

```
137 Вызывает insert(end(), s)
```

<a id="sym-1766338"></a>

## boost::urls::segments_encoded_ref::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 143 · function

```
void boost::urls::segments_encoded_ref::pop_back()
```

AST · строки 143–146

```
145 Вызывает erase(std::prev(end()))
```

<a id="sym-1766339"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_encoded_ref.hpp, строка 153 · function

```
iterator boost::urls::segments_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 153–165

```
160 Возвращает u_->edit_segments( before.it_, before.it_, detail::make_segments_encoded_iter( first, last))
```

<a id="sym-1766340"></a>

## boost::urls::segments_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 31 · function

```
void boost::urls::segments_ref::clear()
```

AST · строки 31–34

```
33 Вызывает erase(begin(), end())
```

<a id="sym-1766341"></a>

## boost::urls::segments_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 39 · function

```
void boost::urls::segments_ref::assign(FwdIt first,FwdIt last)
```

AST · строки 39–58

```
46 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
53 Вызывает u_->edit_segments( begin().it_, end().it_, detail::make_segments_iter( first, last))
```

<a id="sym-1766342"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 63 · function

```
iterator boost::urls::segments_ref::insert(iterator before,FwdIt first,FwdIt last)
```

AST с фрагментами · строки 63–87

```
74 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
81 Возвращает insert( before, first, last, typename std::iterator_traits< FwdIt>::iterator_category{})
```

<a id="sym-1766343"></a>

## boost::urls::segments_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 92 · function

```
auto boost::urls::segments_ref::erase(iterator pos)
```

AST · строки 92–97

```
96 Возвращает erase(pos, std::next(pos))
```

<a id="sym-1766344"></a>

## boost::urls::segments_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 102 · function

```
iterator boost::urls::segments_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

AST · строки 102–126

```
114 Операция — static_assert( std::is_convertible< typename std::iterator_traits< FwdIt>::reference, core::string_view>::value, "Type requirements not met");
121 Возвращает u_->edit_segments( from.it_, to.it_, detail::make_segments_iter( first, last))
```

<a id="sym-1766345"></a>

## boost::urls::segments_ref::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 133 · function

```
void boost::urls::segments_ref::push_back(core::string_view s)
```

AST · строки 133–137

```
136 Вызывает insert(end(), s)
```

<a id="sym-1766346"></a>

## boost::urls::segments_ref::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 142 · function

```
void boost::urls::segments_ref::pop_back()
```

AST · строки 142–145

```
144 Вызывает erase(std::prev(end()))
```

<a id="sym-1766347"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/impl/segments_ref.hpp, строка 152 · function

```
iterator boost::urls::segments_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

AST · строки 152–164

```
159 Возвращает u_->edit_segments( before.it_, before.it_, detail::make_segments_iter( first, last))
```

<a id="sym-1766348"></a>

## boost::urls::ipv4_address::ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 76 · prototype

```
boost::urls::ipv4_address::ipv4_address()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766349"></a>

## boost::urls::ipv4_address::ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 80 · prototype

```
boost::urls::ipv4_address::ipv4_address(ipv4_address const &)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766350"></a>

## boost::urls::ipv4_address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 89 · prototype

```
ipv4_address & boost::urls::ipv4_address::operator =(ipv4_address const & other)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766351"></a>

## boost::urls::ipv4_address::ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 107 · prototype

```
BOOST_URL_DECL boost::urls::ipv4_address::ipv4_address(uint_type u)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 291](symbols-1767.md#sym-1766363) · [строка 302](symbols-1767.md#sym-1766364) · [строка 313](symbols-1767.md#sym-1766365)

<a id="sym-1766352"></a>

## boost::urls::ipv4_address::ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 120 · prototype

```
BOOST_URL_DECL boost::urls::ipv4_address::ipv4_address(bytes_type const & bytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 291](symbols-1767.md#sym-1766363) · [строка 302](symbols-1767.md#sym-1766364) · [строка 313](symbols-1767.md#sym-1766365)

<a id="sym-1766353"></a>

## boost::urls::ipv4_address::ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 149 · prototype

```
BOOST_URL_DECL boost::urls::ipv4_address::ipv4_address(core::string_view s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 291](symbols-1767.md#sym-1766363) · [строка 302](symbols-1767.md#sym-1766364) · [строка 313](symbols-1767.md#sym-1766365)

<a id="sym-1766354"></a>

## boost::urls::ipv4_address::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 158 · prototype

```
BOOST_URL_DECL bytes_type boost::urls::ipv4_address::to_bytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766355"></a>

## boost::urls::ipv4_address::to_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 166 · prototype

```
BOOST_URL_DECL uint_type boost::urls::ipv4_address::to_uint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766356"></a>

## boost::urls::ipv4_address::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 203 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::ipv4_address::to_string(StringToken && token={}) const
```

Границы Ctags · строки 203–207

```
205 Вызывает to_string_impl(token)
206 Возвращает token.result()
```

<a id="sym-1766357"></a>

## boost::urls::ipv4_address::to_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 224 · prototype

```
BOOST_URL_DECL core::string_view boost::urls::ipv4_address::to_buffer(char * dest,std::size_t dest_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766358"></a>

## boost::urls::ipv4_address::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 234 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv4_address::is_loopback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766359"></a>

## boost::urls::ipv4_address::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 242 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv4_address::is_unspecified() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766360"></a>

## boost::urls::ipv4_address::is_multicast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 250 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv4_address::is_multicast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766361"></a>

## boost::urls::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 261 · function

```
bool boost::urls::operator ==(ipv4_address const & a1,ipv4_address const & a2)
```

Результат определяет оператор == для левого операнда a1.addr_ и правого операнда a2.addr_.

AST · строки 261–266

```
265 Возвращает a1.addr_ == a2.addr_
```

<a id="sym-1766362"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 276 · function

```
bool boost::urls::operator !=(ipv4_address const & a1,ipv4_address const & a2)
```

Результат определяет оператор != для левого операнда a1.addr_ и правого операнда a2.addr_.

AST · строки 276–281

```
280 Возвращает a1.addr_ != a2.addr_
```

<a id="sym-1766363"></a>

## boost::urls::ipv4_address::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 289 · function

```
ipv4_address boost::urls::ipv4_address::any()
```

Возвращает результат ipv4_address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает ipv4_address()
```

<a id="sym-1766364"></a>

## boost::urls::ipv4_address::loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 300 · function

```
ipv4_address boost::urls::ipv4_address::loopback()
```

Возвращает результат ipv4_address с аргументами 0x7F000001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает ipv4_address(0x7F000001)
```

<a id="sym-1766365"></a>

## boost::urls::ipv4_address::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 311 · function

```
ipv4_address boost::urls::ipv4_address::broadcast()
```

Возвращает результат ipv4_address с аргументами 0xFFFFFFFF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает ipv4_address(0xFFFFFFFF)
```

<a id="sym-1766366"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 327 · function

```
std::ostream & boost::urls::operator <<(std::ostream & os,ipv4_address const & addr)
```

AST · строки 327–334

```
331 Объявляет — char buf[ipv4_address::max_str_len];
332 Операция — os << addr.to_buffer(buf, sizeof(buf))
333 Возвращает os
```

<a id="sym-1766367"></a>

## boost::urls::ipv4_address::print_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 341 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::ipv4_address::print_impl(char * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766368"></a>

## boost::urls::ipv4_address::to_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 346 · prototype

```
BOOST_URL_DECL void boost::urls::ipv4_address::to_string_impl(string_token::arg & t) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 205](symbols-1767.md#sym-1766356)

<a id="sym-1766369"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 362 · prototype

```
std::ostream & boost::urls::operator <<(std::ostream & os,ipv4_address const & addr)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766366)

<a id="sym-1766370"></a>

## boost::urls::parse_ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv4_address.hpp, строка 375 · prototype

```
BOOST_URL_DECL system::result<ipv4_address> boost::urls::parse_ipv4_address(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766371"></a>

## boost::urls::ipv6_address::ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 103 · prototype

```
boost::urls::ipv6_address::ipv6_address()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766372"></a>

## boost::urls::ipv6_address::ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 107 · prototype

```
boost::urls::ipv6_address::ipv6_address(ipv6_address const &)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766373"></a>

## boost::urls::ipv6_address::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 115 · prototype

```
ipv6_address & boost::urls::ipv6_address::operator =(ipv6_address const &)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766374"></a>

## boost::urls::ipv6_address::ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 127 · prototype

```
BOOST_URL_DECL boost::urls::ipv6_address::ipv6_address(bytes_type const & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766375"></a>

## boost::urls::ipv6_address::ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 143 · prototype

```
BOOST_URL_DECL boost::urls::ipv6_address::ipv6_address(ipv4_address const & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766376"></a>

## boost::urls::ipv6_address::ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 172 · prototype

```
BOOST_URL_DECL boost::urls::ipv6_address::ipv6_address(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766377"></a>

## boost::urls::ipv6_address::to_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 180 · function

```
bytes_type boost::urls::ipv6_address::to_bytes() const
```

AST · строки 180–183

```
182 Возвращает addr_
```

<a id="sym-1766378"></a>

## boost::urls::ipv6_address::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 228 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::ipv6_address::to_string(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 228–233

```
231 Вызывает to_string_impl(token)
232 Возвращает token.result()
```

<a id="sym-1766379"></a>

## boost::urls::ipv6_address::to_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 250 · prototype

```
BOOST_URL_DECL core::string_view boost::urls::ipv6_address::to_buffer(char * dest,std::size_t dest_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766380"></a>

## boost::urls::ipv6_address::is_unspecified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 268 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv6_address::is_unspecified() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766381"></a>

## boost::urls::ipv6_address::is_loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 284 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv6_address::is_loopback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766382"></a>

## boost::urls::ipv6_address::is_v4_mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 299 · prototype

```
BOOST_URL_DECL bool boost::urls::ipv6_address::is_v4_mapped() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766383"></a>

## boost::urls::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 309 · function

```
bool boost::urls::operator ==(ipv6_address const & a1,ipv6_address const & a2)
```

Результат определяет оператор == для левого операнда a1.addr_ и правого операнда a2.addr_.

AST · строки 309–314

```
313 Возвращает a1.addr_ == a2.addr_
```

<a id="sym-1766384"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 324 · function

```
bool boost::urls::operator !=(ipv6_address const & a1,ipv6_address const & a2)
```

AST · строки 324–329

```
328 Возвращает !( a1 == a2 )
```

<a id="sym-1766385"></a>

## boost::urls::ipv6_address::loopback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 346 · prototype

```
BOOST_URL_DECL ipv6_address boost::urls::ipv6_address::loopback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766386"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 362 · function

```
std::ostream & boost::urls::operator <<(std::ostream & os,ipv6_address const & addr)
```

AST · строки 362–371

```
366 Объявляет — char buf[ipv6_address::max_str_len];
367 Объявляет — auto const s = addr.to_buffer( buf, sizeof(buf));
369 Операция — os << s
370 Возвращает os
```

<a id="sym-1766387"></a>

## boost::urls::ipv6_address::print_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 377 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::ipv6_address::print_impl(char * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766388"></a>

## boost::urls::ipv6_address::to_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 382 · prototype

```
BOOST_URL_DECL void boost::urls::ipv6_address::to_string_impl(string_token::arg & t) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 231](symbols-1767.md#sym-1766378)

<a id="sym-1766389"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 400 · prototype

```
std::ostream & boost::urls::operator <<(std::ostream & os,ipv6_address const & addr)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766386)

<a id="sym-1766390"></a>

## boost::urls::parse_ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/ipv6_address.hpp, строка 423 · prototype

```
BOOST_URL_DECL system::result<ipv6_address> boost::urls::parse_ipv6_address(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766391"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 124 · prototype

```
boost::urls::param::param()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766392"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 142 · function

```
boost::urls::param::param(param && other)
```

AST · строки 142–153

```
143 Инициализирует — : key(std::move(other.key)) , value(std::move(other.value)) , has_value(other.has_value)
147 Ветка препроцессора — #ifdef BOOST_URL_COW_STRINGS
149   Вызывает other.key.clear()
150   Вызывает other.value.clear()
152 Записывает в other.has_value значение false
```

<a id="sym-1766393"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 174 · prototype

```
boost::urls::param::param(param const & other)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766394"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 195 · function

```
param & boost::urls::param::operator =(param && other)
```

AST · строки 195–207

```
197 Записывает в key значение std::move(other.key)
198 Записывает в value значение std::move(other.value)
199 Записывает в has_value значение other.has_value
200 Ветка препроцессора — #ifdef BOOST_URL_COW_STRINGS
202   Вызывает other.key.clear()
203   Вызывает other.value.clear()
205 Записывает в other.has_value значение false
206 Возвращает *this
```

<a id="sym-1766395"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 229 · prototype

```
param & boost::urls::param::operator =(param const & other)
```

Явное объявление · строки 229–229

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766396"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 284 · function

```
boost::urls::param::param(core::string_view key,OptionalString const & value)
```

AST · строки 284–289

```
287 Инициализирует — : param(key, detail::get_optional_string(value))
288 Пустое тело функции.
```

<a id="sym-1766397"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 311 · prototype

```
param & boost::urls::param::operator =(param_view const & other)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766418)

<a id="sym-1766398"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 333 · prototype

```
param & boost::urls::param::operator =(param_pct_view const & other)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766419)

<a id="sym-1766399"></a>

## boost::urls::param::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 345 · function

```
param const * boost::urls::param::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 345–348

```
347 Возвращает this
```

<a id="sym-1766400"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 356 · function

```
boost::urls::param::param(core::string_view key,core::string_view value,bool has_value)
```

AST · строки 356–366

```
360 Инициализирует — : key(key) , value(has_value ? value : core::string_view()) , has_value(has_value)
365 Пустое тело функции.
```

<a id="sym-1766401"></a>

## boost::urls::param::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 369 · function

```
boost::urls::param::param(core::string_view key,detail::optional_string const & value)
```

AST · строки 369–374

```
372 Инициализирует — : param(key, value.s, value.b)
373 Пустое тело функции.
```

<a id="sym-1766402"></a>

## boost::urls::param_view::param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 474 · prototype

```
boost::urls::param_view::param_view()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766403"></a>

## boost::urls::param_view::param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 514 · function

```
boost::urls::param_view::param_view(core::string_view key,OptionalString const & value)
```

AST · строки 514–519

```
517 Инициализирует — : param_view(key, detail::get_optional_string(value))
518 Пустое тело функции.
```

<a id="sym-1766404"></a>

## boost::urls::param_view::param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 551 · function

```
boost::urls::param_view::param_view(param const & other)
```

AST · строки 551–558

```
553 Инициализирует — : param_view( other.key, other.value, other.has_value)
557 Пустое тело функции.
```

<a id="sym-1766405"></a>

## boost::urls::param_view::operator param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 577 · function

```
boost::urls::param_view::operator param()
```

Границы Ctags · строки 577–581

```
580 Возвращает { key, value, has_value }
```

<a id="sym-1766406"></a>

## boost::urls::param_view::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 592 · function

```
param_view const * boost::urls::param_view::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 592–595

```
594 Возвращает this
```

<a id="sym-1766407"></a>

## boost::urls::param_view::param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 603 · function

```
boost::urls::param_view::param_view(core::string_view key_,core::string_view value_,bool has_value_)
```

AST · строки 603–613

```
607 Инициализирует — : key(key_) , value(has_value_ ? value_ : core::string_view()) , has_value(has_value_)
612 Пустое тело функции.
```

<a id="sym-1766408"></a>

## boost::urls::param_view::param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 616 · function

```
boost::urls::param_view::param_view(core::string_view key,detail::optional_string const & value)
```

AST · строки 616–621

```
619 Инициализирует — : param_view(key, value.s, value.b)
620 Пустое тело функции.
```

<a id="sym-1766409"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 721 · prototype

```
boost::urls::param_pct_view::param_pct_view()
```

Явное объявление · строки 721–721

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766410"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 758 · function

```
boost::urls::param_pct_view::param_pct_view(pct_string_view key,pct_string_view value)
```

AST · строки 758–765

```
761 Инициализирует — : key(key) , value(value) , has_value(true)
764 Пустое тело функции.
```

<a id="sym-1766411"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 811 · function

```
boost::urls::param_pct_view::param_pct_view(pct_string_view key,OptionalString const & value)
```

AST · строки 811–816

```
814 Инициализирует — : param_pct_view(key, detail::get_optional_string(value))
815 Пустое тело функции.
```

<a id="sym-1766412"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 852 · function

```
boost::urls::param_pct_view::param_pct_view(param_view const & p)
```

AST · строки 852–860

```
854 Инициализирует — : key(p.key) , value(p.has_value ? pct_string_view(p.value) : pct_string_view()) , has_value(p.has_value)
859 Пустое тело функции.
```

<a id="sym-1766413"></a>

## boost::urls::param_pct_view::operator param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 878 · function

```
boost::urls::param_pct_view::operator param() const
```

Границы Ctags · строки 878–885

```
881 Возвращает param( static_cast<std::string>(key), static_cast<std::string>(value), has_value)
```

<a id="sym-1766414"></a>

## boost::urls::param_pct_view::operator param_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 898 · function

```
boost::urls::param_pct_view::operator param_view() const
```

Возвращает результат param_view с аргументами  key, value, has_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 898–903

```
901 Возвращает param_view( key, value, has_value)
```

<a id="sym-1766415"></a>

## boost::urls::param_pct_view::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 914 · function

```
param_pct_view const * boost::urls::param_pct_view::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 914–917

```
916 Возвращает this
```

<a id="sym-1766416"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 925 · function

```
boost::urls::param_pct_view::param_pct_view(pct_string_view key,pct_string_view value,bool has_value)
```

AST · строки 925–935

```
929 Инициализирует — : key(key) , value(has_value ? value : pct_string_view()) , has_value(has_value)
934 Пустое тело функции.
```

<a id="sym-1766417"></a>

## boost::urls::param_pct_view::param_pct_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 938 · function

```
boost::urls::param_pct_view::param_pct_view(pct_string_view key,detail::optional_string const & value)
```

AST · строки 938–943

```
941 Инициализирует — : param_pct_view(key, value.s, value.b)
942 Пустое тело функции.
```

<a id="sym-1766418"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 951 · function

```
param & boost::urls::param::operator =(param_view const & other)
```

AST · строки 951–970

```
962 Вызывает key.assign( other.key.data(), other.key.size())
965 Вызывает value.assign( other.value.data(), other.value.size())
968 Записывает в has_value значение other.has_value
969 Возвращает *this
```

<a id="sym-1766419"></a>

## boost::urls::param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/param.hpp, строка 975 · function

```
param & boost::urls::param::operator =(param_pct_view const & other)
```

AST · строки 975–987

```
979 Вызывает key.assign( other.key.data(), other.key.size())
982 Вызывает value.assign( other.value.data(), other.value.size())
985 Записывает в has_value значение other.has_value
986 Возвращает *this
```

<a id="sym-1766420"></a>

## boost::urls::params_base::params_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 55 · prototype

```
boost::urls::params_base::params_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766421"></a>

## boost::urls::params_base::params_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 56 · prototype

```
boost::urls::params_base::params_base(detail::query_ref const & ref,encoding_opts opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766422"></a>

## boost::urls::params_base::params_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 59 · prototype

```
boost::urls::params_base::params_base(params_base const &)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766423"></a>

## boost::urls::params_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 61 · prototype

```
params_base & boost::urls::params_base::operator =(params_base const &)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766424"></a>

## boost::urls::params_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 157 · function

```
std::size_t boost::urls::params_base::max_size()
```

AST · строки 157–160

```
159 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766425"></a>

## boost::urls::params_base::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 183 · prototype

```
pct_string_view boost::urls::params_base::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766426"></a>

## boost::urls::params_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 201 · prototype

```
bool boost::urls::params_base::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766427"></a>

## boost::urls::params_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 219 · prototype

```
std::size_t boost::urls::params_base::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766428"></a>

## boost::urls::params_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 232 · prototype

```
iterator boost::urls::params_base::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766429"></a>

## boost::urls::params_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 245 · prototype

```
iterator boost::urls::params_base::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766430"></a>

## boost::urls::params_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 280 · prototype

```
bool boost::urls::params_base::contains(core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766431"></a>

## boost::urls::params_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 316 · prototype

```
std::size_t boost::urls::params_base::count(core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766432"></a>

## boost::urls::params_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 361 · prototype

```
iterator boost::urls::params_base::find(core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766433"></a>

## boost::urls::params_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 406 · prototype

```
iterator boost::urls::params_base::find(iterator from,core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766434"></a>

## boost::urls::params_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 447 · prototype

```
iterator boost::urls::params_base::find_last(core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766435"></a>

## boost::urls::params_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 493 · prototype

```
iterator boost::urls::params_base::find_last(iterator before,core::string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766436"></a>

## boost::urls::params_base::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 500 · prototype

```
detail::params_iter_impl boost::urls::params_base::find_impl(detail::params_iter_impl,core::string_view,ignore_case_param) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766437"></a>

## boost::urls::params_base::find_last_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 506 · prototype

```
detail::params_iter_impl boost::urls::params_base::find_last_impl(detail::params_iter_impl,core::string_view,ignore_case_param) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766438"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_base.hpp, строка 533 · prototype

```
BOOST_URL_DECL std::ostream & boost::urls::operator <<(std::ostream & os,params_base const & qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766439"></a>

## boost::urls::params_encoded_base::params_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 46 · prototype

```
boost::urls::params_encoded_base::params_encoded_base()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766440"></a>

## boost::urls::params_encoded_base::params_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 47 · prototype

```
boost::urls::params_encoded_base::params_encoded_base(params_encoded_base const &)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766441"></a>

## boost::urls::params_encoded_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 49 · prototype

```
params_encoded_base & boost::urls::params_encoded_base::operator =(params_encoded_base const &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766442"></a>

## boost::urls::params_encoded_base::params_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 51 · prototype

```
boost::urls::params_encoded_base::params_encoded_base(detail::query_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766443"></a>

## boost::urls::params_encoded_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 166 · function

```
std::size_t boost::urls::params_encoded_base::max_size()
```

AST · строки 166–169

```
168 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766444"></a>

## boost::urls::params_encoded_base::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 205 · prototype

```
pct_string_view boost::urls::params_encoded_base::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766445"></a>

## boost::urls::params_encoded_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 223 · prototype

```
bool boost::urls::params_encoded_base::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766446"></a>

## boost::urls::params_encoded_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 241 · prototype

```
std::size_t boost::urls::params_encoded_base::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766447"></a>

## boost::urls::params_encoded_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 254 · prototype

```
iterator boost::urls::params_encoded_base::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766448"></a>

## boost::urls::params_encoded_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 267 · prototype

```
iterator boost::urls::params_encoded_base::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766449"></a>

## boost::urls::params_encoded_base::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 306 · prototype

```
bool boost::urls::params_encoded_base::contains(pct_string_view key,ignore_case_param ic={}) const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766274)

<a id="sym-1766450"></a>

## boost::urls::params_encoded_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 345 · prototype

```
std::size_t boost::urls::params_encoded_base::count(pct_string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766451"></a>

## boost::urls::params_encoded_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 397 · prototype

```
iterator boost::urls::params_encoded_base::find(pct_string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766452"></a>

## boost::urls::params_encoded_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 449 · prototype

```
iterator boost::urls::params_encoded_base::find(iterator from,pct_string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766453"></a>

## boost::urls::params_encoded_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 497 · prototype

```
iterator boost::urls::params_encoded_base::find_last(pct_string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766454"></a>

## boost::urls::params_encoded_base::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 544 · prototype

```
iterator boost::urls::params_encoded_base::find_last(iterator before,pct_string_view key,ignore_case_param ic={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766455"></a>

## boost::urls::params_encoded_base::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 551 · prototype

```
detail::params_iter_impl boost::urls::params_encoded_base::find_impl(detail::params_iter_impl,pct_string_view,ignore_case_param) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 129](symbols-1767.md#sym-1766274) · [строка 141](symbols-1767.md#sym-1766275) · [строка 154](symbols-1767.md#sym-1766276)

<a id="sym-1766456"></a>

## boost::urls::params_encoded_base::find_last_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 557 · prototype

```
detail::params_iter_impl boost::urls::params_encoded_base::find_last_impl(detail::params_iter_impl,pct_string_view,ignore_case_param) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 166](symbols-1767.md#sym-1766277) · [строка 179](symbols-1767.md#sym-1766278)

<a id="sym-1766457"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_base.hpp, строка 584 · prototype

```
BOOST_URL_DECL std::ostream & boost::urls::operator <<(std::ostream & os,params_encoded_base const & qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766458"></a>

## boost::urls::params_encoded_ref::params_encoded_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 80 · prototype

```
boost::urls::params_encoded_ref::params_encoded_ref(url_base & u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766459"></a>

## boost::urls::params_encoded_ref::params_encoded_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 112 · prototype

```
boost::urls::params_encoded_ref::params_encoded_ref(params_encoded_ref const & other)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766460"></a>

## boost::urls::params_encoded_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 144 · prototype

```
params_encoded_ref & boost::urls::params_encoded_ref::operator =(params_encoded_ref const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766461"></a>

## boost::urls::params_encoded_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 182 · prototype

```
params_encoded_ref & boost::urls::params_encoded_ref::operator =(std::initializer_list<param_pct_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766462"></a>

## boost::urls::params_encoded_ref::operator params_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 195 · prototype

```
boost::urls::params_encoded_ref::operator params_encoded_view() const
```

Комментарий исходника

```
Conversion

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@return A view of the params.
```

<a id="sym-1766463"></a>

## boost::urls::params_encoded_ref::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 224 · function

```
url_base & boost::urls::params_encoded_ref::url() const
```

AST · строки 224–227

```
226 Возвращает *u_
```

<a id="sym-1766464"></a>

## boost::urls::params_encoded_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 257 · prototype

```
void boost::urls::params_encoded_ref::clear()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766279)

<a id="sym-1766465"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 296 · prototype

```
void boost::urls::params_encoded_ref::assign(std::initializer_list<param_pct_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766466"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 335 · prototype

```
void boost::urls::params_encoded_ref::assign(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766280)

<a id="sym-1766467"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 369 · prototype

```
iterator boost::urls::params_encoded_ref::append(param_pct_view const & p)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766281)

<a id="sym-1766468"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 403 · prototype

```
iterator boost::urls::params_encoded_ref::append(std::initializer_list<param_pct_view> init)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766282)

<a id="sym-1766469"></a>

## boost::urls::params_encoded_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 444 · prototype

```
iterator boost::urls::params_encoded_ref::append(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766283)

<a id="sym-1766470"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 479 · prototype

```
iterator boost::urls::params_encoded_ref::insert(iterator before,param_pct_view const & p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1767.md#sym-1766281) · [строка 74](symbols-1767.md#sym-1766282) · [строка 96](symbols-1767.md#sym-1766283)

<a id="sym-1766471"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 520 · prototype

```
iterator boost::urls::params_encoded_ref::insert(iterator before,std::initializer_list<param_pct_view> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1767.md#sym-1766281) · [строка 74](symbols-1767.md#sym-1766282) · [строка 96](symbols-1767.md#sym-1766283)

<a id="sym-1766472"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 569 · prototype

```
iterator boost::urls::params_encoded_ref::insert(iterator before,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766284)

<a id="sym-1766473"></a>

## boost::urls::params_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 606 · prototype

```
iterator boost::urls::params_encoded_ref::erase(iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766474"></a>

## boost::urls::params_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 631 · prototype

```
iterator boost::urls::params_encoded_ref::erase(iterator first,iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766475"></a>

## boost::urls::params_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 667 · prototype

```
std::size_t boost::urls::params_encoded_ref::erase(pct_string_view key,ignore_case_param ic={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1766476"></a>

## boost::urls::params_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 715 · prototype

```
iterator boost::urls::params_encoded_ref::replace(iterator pos,param_pct_view const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766477"></a>

## boost::urls::params_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 755 · prototype

```
iterator boost::urls::params_encoded_ref::replace(iterator from,iterator to,std::initializer_list<param_pct_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766478"></a>

## boost::urls::params_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 804 · prototype

```
iterator boost::urls::params_encoded_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766285)

<a id="sym-1766479"></a>

## boost::urls::params_encoded_ref::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 843 · prototype

```
iterator boost::urls::params_encoded_ref::unset(iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766480"></a>

## boost::urls::params_encoded_ref::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 890 · prototype

```
iterator boost::urls::params_encoded_ref::set(iterator pos,pct_string_view value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766481"></a>

## boost::urls::params_encoded_ref::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 962 · prototype

```
iterator boost::urls::params_encoded_ref::set(pct_string_view key,pct_string_view value,ignore_case_param ic={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1766482"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 970 · prototype

```
void boost::urls::params_encoded_ref::assign(FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766286)

<a id="sym-1766483"></a>

## boost::urls::params_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 976 · prototype

```
void boost::urls::params_encoded_ref::assign(FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 976–976

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766484"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 981 · prototype

```
iterator boost::urls::params_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766287)

<a id="sym-1766485"></a>

## boost::urls::params_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_ref.hpp, строка 990 · prototype

```
iterator boost::urls::params_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 990–990

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766486"></a>

## boost::urls::params_encoded_view::params_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 66 · prototype

```
boost::urls::params_encoded_view::params_encoded_view(detail::query_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766487"></a>

## boost::urls::params_encoded_view::params_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 91 · prototype

```
boost::urls::params_encoded_view::params_encoded_view()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766488"></a>

## boost::urls::params_encoded_view::params_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 116 · prototype

```
boost::urls::params_encoded_view::params_encoded_view(params_encoded_view const & other)
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766489"></a>

## boost::urls::params_encoded_view::params_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 171 · prototype

```
boost::urls::params_encoded_view::params_encoded_view(core::string_view s)
```

Комментарий исходника

```
Constructor

This function constructs params from
a valid query parameter string, which
can contain percent escapes. Unlike
the parameters in URLs, the string
passed here should not start with "?".
Upon construction, the view
references the character buffer pointed
to by `s`. The caller is responsible
for ensuring that the lifetime of the
buffer extends until it is no longer
referenced.

@par Example
@code
params_encoded_view qp( "first=John&last=Doe" );
@endcode

@par Effects
@code
return parse_query( s ).value();
@endcode

@par Postconditions
@code
this->buffer().data() == s.data()
@endcode

@par Complexity
Linear in `s`.

@par Exception Safety
Exceptions thrown on invalid input.

@throw system_error
`s` contains an invalid query parameter
string.

@param s The string to parse.

@par BNF
@code
query-params    = [ query-param ] *( "&" query-param )

query-param     = key [ "=" value ]
@endcode

@par Specification
@li <a href="https://datatracker.ietf.org/doc/html/rfc3986#section-3.4"
>3.4.  Query</a>
```

<a id="sym-1766490"></a>

## boost::urls::params_encoded_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 200 · prototype

```
params_encoded_view & boost::urls::params_encoded_view::operator =(params_encoded_view const & other)
```

Явное объявление · строки 200–200

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766491"></a>

## boost::urls::params_encoded_view::operator params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_encoded_view.hpp, строка 234 · prototype

```
boost::urls::params_encoded_view::operator params_view() const
```

Комментарий исходника

```
Conversion

This conversion returns a new view which
references the same underlying character
buffer, and whose iterators and members
return ordinary strings with decoding
applied to any percent escapes.

Ownership is not transferred; the caller
is responsible for ensuring the lifetime
of the buffer extends until it is no
longer referenced.

@par Example
@code
params_view qp = parse_path( "/path/to/file.txt" ).value();
@endcode

@par Postconditions
@code
params_view( *this ).buffer().data() == this->buffer().data()
@endcode

@par Complexity
Constant

@par Exception Safety
Throws nothing

@return A new view with percent escapes decoded.
```

<a id="sym-1766492"></a>

## boost::urls::params_ref::params_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 87 · prototype

```
boost::urls::params_ref::params_ref(url_base & u,encoding_opts opt)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766288)

<a id="sym-1766493"></a>

## boost::urls::params_ref::params_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 120 · prototype

```
boost::urls::params_ref::params_ref(params_ref const & other)
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766494"></a>

## boost::urls::params_ref::params_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 153 · prototype

```
boost::urls::params_ref::params_ref(params_ref const & other,encoding_opts opt)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766289)

Комментарий исходника

```
Constructor

After construction, both views will
reference the same url but this
instance will use the specified
@ref encoding_opts when the values
are decoded.

Ownership is not transferred; the
caller is responsible for ensuring
the lifetime of the url extends
until it is no longer referenced.

@par Postconditions
@code
&this->url() == &other.url()
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@param other The other view.
@param opt The options for decoding. If
this parameter is omitted, `space_as_plus`
is used.
```

<a id="sym-1766495"></a>

## boost::urls::params_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 186 · prototype

```
params_ref & boost::urls::params_ref::operator =(params_ref const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766496"></a>

## boost::urls::params_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 217 · prototype

```
params_ref & boost::urls::params_ref::operator =(std::initializer_list<param_view> init)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766290)

<a id="sym-1766497"></a>

## boost::urls::params_ref::operator params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 225 · prototype

```
boost::urls::params_ref::operator params_view() const
```

Комментарий исходника

```
Conversion

@return A view of the query parameters.
```

<a id="sym-1766498"></a>

## boost::urls::params_ref::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 254 · function

```
url_base & boost::urls::params_ref::url() const
```

AST · строки 254–257

```
256 Возвращает *u_
```

<a id="sym-1766499"></a>

## boost::urls::params_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 287 · prototype

```
void boost::urls::params_ref::clear()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766291)

<a id="sym-1766500"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 322 · prototype

```
void boost::urls::params_ref::assign(std::initializer_list<param_view> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1767.md#sym-1766290)

<a id="sym-1766501"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 357 · prototype

```
void boost::urls::params_ref::assign(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766292)

<a id="sym-1766502"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 387 · prototype

```
iterator boost::urls::params_ref::append(param_view const & p)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766293)

<a id="sym-1766503"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 417 · prototype

```
iterator boost::urls::params_ref::append(std::initializer_list<param_view> init)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766294)

<a id="sym-1766504"></a>

## boost::urls::params_ref::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 452 · prototype

```
iterator boost::urls::params_ref::append(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766295)

<a id="sym-1766505"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 483 · prototype

```
iterator boost::urls::params_ref::insert(iterator before,param_view const & p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 104](symbols-1767.md#sym-1766293) · [строка 115](symbols-1767.md#sym-1766294) · [строка 136](symbols-1767.md#sym-1766295)

<a id="sym-1766506"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 520 · prototype

```
iterator boost::urls::params_ref::insert(iterator before,std::initializer_list<param_view> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 104](symbols-1767.md#sym-1766293) · [строка 115](symbols-1767.md#sym-1766294) · [строка 136](symbols-1767.md#sym-1766295)

<a id="sym-1766507"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 564 · prototype

```
iterator boost::urls::params_ref::insert(iterator before,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766296)

<a id="sym-1766508"></a>

## boost::urls::params_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 601 · prototype

```
iterator boost::urls::params_ref::erase(iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766509"></a>

## boost::urls::params_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 623 · prototype

```
iterator boost::urls::params_ref::erase(iterator first,iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766510"></a>

## boost::urls::params_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 656 · prototype

```
std::size_t boost::urls::params_ref::erase(core::string_view key,ignore_case_param ic={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1766511"></a>

## boost::urls::params_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 695 · prototype

```
iterator boost::urls::params_ref::replace(iterator pos,param_view const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766512"></a>

## boost::urls::params_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 731 · prototype

```
iterator boost::urls::params_ref::replace(iterator from,iterator to,std::initializer_list<param_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766513"></a>

## boost::urls::params_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 775 · prototype

```
iterator boost::urls::params_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766297)

<a id="sym-1766514"></a>

## boost::urls::params_ref::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 814 · prototype

```
iterator boost::urls::params_ref::unset(iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766515"></a>

## boost::urls::params_ref::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 852 · prototype

```
iterator boost::urls::params_ref::set(iterator pos,core::string_view value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766516"></a>

## boost::urls::params_ref::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 914 · prototype

```
iterator boost::urls::params_ref::set(core::string_view key,core::string_view value,ignore_case_param ic={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1766517"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 924 · prototype

```
void boost::urls::params_ref::assign(FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766298)

<a id="sym-1766518"></a>

## boost::urls::params_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 930 · prototype

```
void boost::urls::params_ref::assign(FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 930–930

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766519"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 935 · prototype

```
iterator boost::urls::params_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766299)

<a id="sym-1766520"></a>

## boost::urls::params_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_ref.hpp, строка 944 · prototype

```
iterator boost::urls::params_ref::insert(iterator before,FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 944–944

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766521"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 54 · prototype

```
boost::urls::params_view::params_view(detail::query_ref const & ref,encoding_opts opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766522"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 80 · prototype

```
boost::urls::params_view::params_view()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766523"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 105 · prototype

```
boost::urls::params_view::params_view(params_view const & other)
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766524"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 135 · prototype

```
boost::urls::params_view::params_view(params_view const & other,encoding_opts opt)
```

Комментарий исходника

```
Constructor

After construction both views will
reference the same character buffer
but this instance will use the specified
@ref encoding_opts when the values
are decoded.

Ownership is not transferred; the caller
is responsible for ensuring the lifetime
of the buffer extends until it is no
longer referenced.

@par Postconditions
@code
this->buffer().data() == other.buffer().data()
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing

@param other The object to copy
@param opt The options for decoding
```

<a id="sym-1766525"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 191 · prototype

```
BOOST_URL_DECL boost::urls::params_view::params_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766526"></a>

## boost::urls::params_view::params_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 258 · prototype

```
BOOST_URL_DECL boost::urls::params_view::params_view(core::string_view s,encoding_opts opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766527"></a>

## boost::urls::params_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/params_view.hpp, строка 287 · prototype

```
params_view & boost::urls::params_view::operator =(params_view const & other)
```

Явное объявление · строки 287–287

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766528"></a>

## boost::urls::parse_absolute_uri

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse.hpp, строка 65 · prototype

```
BOOST_URL_DECL system::result<url_view> boost::urls::parse_absolute_uri(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766529"></a>

## boost::urls::parse_origin_form

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse.hpp, строка 111 · prototype

```
BOOST_URL_DECL system::result<url_view> boost::urls::parse_origin_form(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766530"></a>

## boost::urls::parse_relative_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse.hpp, строка 163 · prototype

```
BOOST_URL_DECL system::result<url_view> boost::urls::parse_relative_ref(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766531"></a>

## boost::urls::parse_uri

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse.hpp, строка 212 · prototype

```
BOOST_URL_DECL system::result<url_view> boost::urls::parse_uri(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766532"></a>

## boost::urls::parse_uri_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse.hpp, строка 273 · prototype

```
BOOST_URL_DECL system::result<url_view> boost::urls::parse_uri_reference(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766533"></a>

## boost::urls::parse_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse_path.hpp, строка 49 · prototype

```
BOOST_URL_DECL system::result<segments_encoded_view> boost::urls::parse_path(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766534"></a>

## boost::urls::parse_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/parse_query.hpp, строка 48 · prototype

```
BOOST_URL_DECL system::result<params_encoded_view> boost::urls::parse_query(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766535"></a>

## boost::urls::make_pct_string_view_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 35 · prototype

```
pct_string_view boost::urls::make_pct_string_view_unsafe(char const *,std::size_t,std::size_t)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766553)

<a id="sym-1766536"></a>

## boost::urls::detail::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 41 · prototype

```
core::string_view & boost::urls::detail::ref(pct_string_view & s)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766551)

<a id="sym-1766537"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 78 · function

```
BOOST_CXX14_CONSTEXPR boost::urls::pct_string_view::pct_string_view(char const * data,std::size_t size,std::size_t dn)
```

AST · строки 78–85

```
82 Инициализирует — : string_view_base(data, size) , dn_(dn)
84 Пустое тело функции.
```

<a id="sym-1766538"></a>

## boost::urls::pct_string_view::decode_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 89 · prototype

```
BOOST_URL_DECL void boost::urls::pct_string_view::decode_impl(string_token::arg & dest,encoding_opts opt) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 358](symbols-1767.md#sym-1766548)

<a id="sym-1766539"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 104 · prototype

```
boost::urls::pct_string_view::pct_string_view()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766540"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 127 · prototype

```
boost::urls::pct_string_view::pct_string_view(pct_string_view const & other)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766541"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 165 · function

```
BOOST_CXX14_CONSTEXPR boost::urls::pct_string_view::pct_string_view(String const & s)
```

AST · строки 165–170

```
167 Инициализирует — : pct_string_view( detail::to_sv(s))
169 Пустое тело функции.
```

<a id="sym-1766542"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 174 · prototype

```
boost::urls::pct_string_view::pct_string_view(std::nullptr_t)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766543"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 200 · function

```
boost::urls::pct_string_view::pct_string_view(char const * s,std::size_t len)
```

AST · строки 200–206

```
203 Инициализирует — : pct_string_view( core::string_view(s, len))
205 Пустое тело функции.
```

<a id="sym-1766544"></a>

## boost::urls::pct_string_view::pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 231 · prototype

```
BOOST_URL_DECL boost::urls::pct_string_view::pct_string_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766545"></a>

## boost::urls::pct_string_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 254 · prototype

```
pct_string_view & boost::urls::pct_string_view::operator =(pct_string_view const & other)
```

Явное объявление · строки 254–254

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766546"></a>

## boost::urls::pct_string_view::decoded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 282 · function

```
BOOST_CXX14_CONSTEXPR std::size_t boost::urls::pct_string_view::decoded_size() const
```

AST · строки 282–285

```
284 Возвращает dn_
```

<a id="sym-1766547"></a>

## boost::urls::pct_string_view::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 301 · prototype

```
decode_view boost::urls::pct_string_view::operator *() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765622)

<a id="sym-1766548"></a>

## boost::urls::pct_string_view::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 344 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::pct_string_view::decode(encoding_opts opt={},BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 344–360

```
353 Операция — static_assert( string_token::is_token< StringToken>::value, "Type requirements not met");
358 Вызывает decode_impl(token, opt)
359 Возвращает token.result()
```

<a id="sym-1766549"></a>

## boost::urls::pct_string_view::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 368 · function

```
pct_string_view const * boost::urls::pct_string_view::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 368–371

```
370 Возвращает this
```

<a id="sym-1766550"></a>

## boost::urls::pct_string_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 381 · function

```
void boost::urls::pct_string_view::swap(pct_string_view & s)
```

AST · строки 381–386

```
384 Вызывает string_view_base::swap(s)
385 Вызывает std::swap(dn_, s.dn_)
```

<a id="sym-1766551"></a>

## boost::urls::detail::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 398 · function

```
core::string_view & boost::urls::detail::ref(pct_string_view & s)
```

AST · строки 398–401

```
400 Возвращает s.s_
```

<a id="sym-1766552"></a>

## boost::urls::make_pct_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 430 · prototype

```
BOOST_URL_DECL system::result<pct_string_view> boost::urls::make_pct_string_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766553"></a>

## boost::urls::make_pct_string_view_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 437 · function

```
pct_string_view boost::urls::make_pct_string_view_unsafe(char const * data,std::size_t size,std::size_t decoded_size)
```

AST · строки 437–448

```
442 Ветка препроцессора — #if 0
443   Вызывает BOOST_ASSERT(! make_pct_string_view( core::string_view(data, size)).has_error())
446 Возвращает pct_string_view( data, size, decoded_size)
```

<a id="sym-1766554"></a>

## boost::urls::detail::to_sv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/pct_string_view.hpp, строка 457 · function

```
BOOST_CXX14_CONSTEXPR core::string_view boost::urls::detail::to_sv(pct_string_view const & s)
```

Возвращает результат s.substr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает s.substr()
```

<a id="sym-1766555"></a>

## boost::urls::implementation_defined::absolute_uri_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/rfc/absolute_uri_rule.hpp, строка 27 · prototype

```
BOOST_URL_DECL auto boost::urls::implementation_defined::absolute_uri_rule_t::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766556"></a>

## boost::urls::detail::parse_encoded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/rfc/impl/pct_encoded_rule.hpp, строка 24 · function

```
auto boost::urls::detail::parse_encoded(char const * & it,char const * end,CharSet const & cs)
```

AST · строки 24–82

```
30 Объявляет — auto const start = it;
31 Объявляет — std::size_t n = 0;
32 Объявляет — char const* it0;
33 Операция — skip: it0 = it;
35 Записывает в it значение grammar::find_if_not( it0, end, cs)
37 Обновляет n операцией += с it - it0
38 Если (it == end)
39   Переходит к метке — goto finish;
40 Если (*it != '%')
41   Переходит к метке — goto finish;
42 Цикл — for(;;)
44   Операция — ++it
45   Если (it == end)
48     Вызывает BOOST_URL_RETURN_EC( grammar::error::invalid)
51   Объявляет — auto r = grammar::hexdig_value(*it);
52   Если (r < 0)
55     Вызывает BOOST_URL_RETURN_EC( grammar::error::invalid)
58   Операция — ++it
59   Если (it == end)
62     Вызывает BOOST_URL_RETURN_EC( grammar::error::invalid)
65   Записывает в r значение grammar::hexdig_value(*it)
66   Если (r < 0)
69     Вызывает BOOST_URL_RETURN_EC( grammar::error::invalid)
72   Операция — ++n
73   Операция — ++it
74   Если (it == end)
75     Выходит из ближайшего цикла или switch — break;
76   Если (*it != '%')
77     Переходит к метке — goto skip;
79 Операция — finish: return make_pct_string_view_unsafe( start, it - start, n);
```

<a id="sym-1766557"></a>

## boost::urls::implementation_defined::pct_encoded_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/rfc/impl/pct_encoded_rule.hpp, строка 91 · function

```
auto boost::urls::implementation_defined::pct_encoded_rule_t::parse(char const * & it,char const * end) const
```

Возвращает результат detail::parse_encoded с аргументами  it, end, cs_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–98

```
96 Возвращает detail::parse_encoded( it, end, cs_)
```

<a id="sym-1766558"></a>

## boost::urls::implementation_defined::origin_form_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/rfc/origin_form_rule.hpp, строка 27 · prototype

```
BOOST_URL_DECL system::result<value_type> boost::urls::implementation_defined::origin_form_rule_t::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766559"></a>

## boost::urls::pct_encoded_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/rfc/pct_encoded_rule.hpp, строка 65 · prototype

```
__implementation_defined__ boost::urls::pct_encoded_rule(CharSet const & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766560"></a>

## boost::urls::string_to_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/scheme.hpp, строка 142 · prototype

```
BOOST_URL_DECL scheme boost::urls::string_to_scheme(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766561"></a>

## boost::urls::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/scheme.hpp, строка 152 · prototype

```
BOOST_URL_DECL core::string_view boost::urls::to_string(scheme s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766562"></a>

## boost::urls::default_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/scheme.hpp, строка 175 · prototype

```
BOOST_URL_DECL std::uint16_t boost::urls::default_port(scheme s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766563"></a>

## boost::urls::segments_base::segments_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 45 · prototype

```
boost::urls::segments_base::segments_base(detail::path_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766564"></a>

## boost::urls::segments_base::segments_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 47 · prototype

```
boost::urls::segments_base::segments_base()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766565"></a>

## boost::urls::segments_base::segments_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 48 · prototype

```
boost::urls::segments_base::segments_base(segments_base const &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766566"></a>

## boost::urls::segments_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 50 · prototype

```
segments_base & boost::urls::segments_base::operator =(segments_base const &)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766567"></a>

## boost::urls::segments_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 153 · function

```
std::size_t boost::urls::segments_base::max_size()
```

AST · строки 153–156

```
155 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766568"></a>

## boost::urls::segments_base::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 180 · prototype

```
BOOST_URL_DECL pct_string_view boost::urls::segments_base::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766569"></a>

## boost::urls::segments_base::is_absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 202 · prototype

```
BOOST_URL_DECL bool boost::urls::segments_base::is_absolute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766570"></a>

## boost::urls::segments_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 221 · prototype

```
BOOST_URL_DECL bool boost::urls::segments_base::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766571"></a>

## boost::urls::segments_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 240 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::segments_base::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766572"></a>

## boost::urls::segments_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 274 · prototype

```
std::string boost::urls::segments_base::front() const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766314)

<a id="sym-1766573"></a>

## boost::urls::segments_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 307 · prototype

```
std::string boost::urls::segments_base::back() const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766315)

<a id="sym-1766574"></a>

## boost::urls::segments_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 322 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_base::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766575"></a>

## boost::urls::segments_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 336 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_base::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766576"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_base.hpp, строка 360 · prototype

```
BOOST_URL_DECL std::ostream & boost::urls::operator <<(std::ostream & os,segments_base const & ps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766577"></a>

## boost::urls::segments_encoded_base::segments_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 45 · prototype

```
boost::urls::segments_encoded_base::segments_encoded_base(detail::path_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766578"></a>

## boost::urls::segments_encoded_base::segments_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 47 · prototype

```
boost::urls::segments_encoded_base::segments_encoded_base()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766579"></a>

## boost::urls::segments_encoded_base::segments_encoded_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 48 · prototype

```
boost::urls::segments_encoded_base::segments_encoded_base(segments_encoded_base const &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766580"></a>

## boost::urls::segments_encoded_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 50 · prototype

```
segments_encoded_base & boost::urls::segments_encoded_base::operator =(segments_encoded_base const &)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766581"></a>

## boost::urls::segments_encoded_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 159 · function

```
std::size_t boost::urls::segments_encoded_base::max_size()
```

AST · строки 159–162

```
161 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766582"></a>

## boost::urls::segments_encoded_base::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 186 · prototype

```
BOOST_URL_DECL pct_string_view boost::urls::segments_encoded_base::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766583"></a>

## boost::urls::segments_encoded_base::is_absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 208 · prototype

```
BOOST_URL_DECL bool boost::urls::segments_encoded_base::is_absolute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766584"></a>

## boost::urls::segments_encoded_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 227 · prototype

```
BOOST_URL_DECL bool boost::urls::segments_encoded_base::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766585"></a>

## boost::urls::segments_encoded_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 246 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::segments_encoded_base::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766586"></a>

## boost::urls::segments_encoded_base::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 280 · prototype

```
pct_string_view boost::urls::segments_encoded_base::front() const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766330)

<a id="sym-1766587"></a>

## boost::urls::segments_encoded_base::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 319 · prototype

```
pct_string_view boost::urls::segments_encoded_base::back() const
```

[Разбор связанной реализации](symbols-1767.md#sym-1766331)

<a id="sym-1766588"></a>

## boost::urls::segments_encoded_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 334 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_base::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766589"></a>

## boost::urls::segments_encoded_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 348 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_base::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766590"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_base.hpp, строка 372 · prototype

```
BOOST_URL_DECL std::ostream & boost::urls::operator <<(std::ostream & os,segments_encoded_base const & ps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766591"></a>

## boost::urls::segments_encoded_ref::segments_encoded_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 95 · prototype

```
boost::urls::segments_encoded_ref::segments_encoded_ref(url_base & u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766592"></a>

## boost::urls::segments_encoded_ref::segments_encoded_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 127 · prototype

```
boost::urls::segments_encoded_ref::segments_encoded_ref(segments_encoded_ref const & other)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766593"></a>

## boost::urls::segments_encoded_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 161 · prototype

```
BOOST_URL_DECL segments_encoded_ref & boost::urls::segments_encoded_ref::operator =(segments_encoded_ref const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766594"></a>

## boost::urls::segments_encoded_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 166 · prototype

```
BOOST_URL_DECL segments_encoded_ref & boost::urls::segments_encoded_ref::operator =(segments_encoded_view const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766595"></a>

## boost::urls::segments_encoded_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 214 · prototype

```
BOOST_URL_DECL segments_encoded_ref & boost::urls::segments_encoded_ref::operator =(std::initializer_list<pct_string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766596"></a>

## boost::urls::segments_encoded_ref::operator segments_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 225 · prototype

```
BOOST_URL_DECL boost::urls::segments_encoded_ref::operator segments_encoded_view() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766597"></a>

## boost::urls::segments_encoded_ref::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 252 · function

```
url_base & boost::urls::segments_encoded_ref::url() const
```

AST · строки 252–255

```
254 Возвращает *u_
```

<a id="sym-1766598"></a>

## boost::urls::segments_encoded_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 285 · prototype

```
void boost::urls::segments_encoded_ref::clear()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766332)

<a id="sym-1766599"></a>

## boost::urls::segments_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 327 · prototype

```
BOOST_URL_DECL void boost::urls::segments_encoded_ref::assign(std::initializer_list<pct_string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766600"></a>

## boost::urls::segments_encoded_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 368 · prototype

```
void boost::urls::segments_encoded_ref::assign(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766333)

<a id="sym-1766601"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 406 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::insert(iterator before,pct_string_view s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-1767.md#sym-1766337)

<a id="sym-1766602"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 459 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::insert(iterator before,std::initializer_list<pct_string_view> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-1767.md#sym-1766337)

<a id="sym-1766603"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 511 · prototype

```
iterator boost::urls::segments_encoded_ref::insert(iterator before,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766334)

<a id="sym-1766604"></a>

## boost::urls::segments_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 538 · prototype

```
iterator boost::urls::segments_encoded_ref::erase(iterator pos)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1767.md#sym-1766332) · [строка 145](symbols-1767.md#sym-1766338)

<a id="sym-1766605"></a>

## boost::urls::segments_encoded_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 562 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::erase(iterator first,iterator last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1767.md#sym-1766332) · [строка 145](symbols-1767.md#sym-1766338)

<a id="sym-1766606"></a>

## boost::urls::segments_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 595 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::replace(iterator pos,pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766607"></a>

## boost::urls::segments_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 631 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::replace(iterator from,iterator to,pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766608"></a>

## boost::urls::segments_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 677 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_encoded_ref::replace(iterator from,iterator to,std::initializer_list<pct_string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766609"></a>

## boost::urls::segments_encoded_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 723 · prototype

```
iterator boost::urls::segments_encoded_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766336)

<a id="sym-1766610"></a>

## boost::urls::segments_encoded_ref::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 758 · prototype

```
void boost::urls::segments_encoded_ref::push_back(pct_string_view s)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766337)

<a id="sym-1766611"></a>

## boost::urls::segments_encoded_ref::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 779 · prototype

```
void boost::urls::segments_encoded_ref::pop_back()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766338)

<a id="sym-1766612"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 784 · prototype

```
iterator boost::urls::segments_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 784–784

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766613"></a>

## boost::urls::segments_encoded_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_ref.hpp, строка 792 · prototype

```
iterator boost::urls::segments_encoded_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766339)

<a id="sym-1766614"></a>

## boost::urls::segments_encoded_view::segments_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 67 · prototype

```
boost::urls::segments_encoded_view::segments_encoded_view(detail::path_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766615"></a>

## boost::urls::segments_encoded_view::segments_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 92 · prototype

```
boost::urls::segments_encoded_view::segments_encoded_view()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766616"></a>

## boost::urls::segments_encoded_view::segments_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 115 · prototype

```
boost::urls::segments_encoded_view::segments_encoded_view(segments_encoded_view const &)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766617"></a>

## boost::urls::segments_encoded_view::segments_encoded_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 167 · prototype

```
BOOST_URL_DECL boost::urls::segments_encoded_view::segments_encoded_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766618"></a>

## boost::urls::segments_encoded_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 196 · prototype

```
segments_encoded_view & boost::urls::segments_encoded_view::operator =(segments_encoded_view const & other)
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766619"></a>

## boost::urls::segments_encoded_view::operator segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_encoded_view.hpp, строка 231 · prototype

```
BOOST_URL_DECL boost::urls::segments_encoded_view::operator segments_view() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766620"></a>

## boost::urls::segments_ref::segments_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 93 · prototype

```
boost::urls::segments_ref::segments_ref(url_base & u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766621"></a>

## boost::urls::segments_ref::segments_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 124 · prototype

```
boost::urls::segments_ref::segments_ref(segments_ref const & other)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766622"></a>

## boost::urls::segments_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 158 · prototype

```
BOOST_URL_DECL segments_ref & boost::urls::segments_ref::operator =(segments_ref const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766623"></a>

## boost::urls::segments_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 163 · prototype

```
BOOST_URL_DECL segments_ref & boost::urls::segments_ref::operator =(segments_view const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766624"></a>

## boost::urls::segments_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 206 · prototype

```
BOOST_URL_DECL segments_ref & boost::urls::segments_ref::operator =(std::initializer_list<core::string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766625"></a>

## boost::urls::segments_ref::operator segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 217 · prototype

```
BOOST_URL_DECL boost::urls::segments_ref::operator segments_view() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766626"></a>

## boost::urls::segments_ref::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 244 · function

```
url_base & boost::urls::segments_ref::url() const
```

AST · строки 244–247

```
246 Возвращает *u_
```

<a id="sym-1766627"></a>

## boost::urls::segments_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 277 · prototype

```
void boost::urls::segments_ref::clear()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766340)

<a id="sym-1766628"></a>

## boost::urls::segments_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 314 · prototype

```
BOOST_URL_DECL void boost::urls::segments_ref::assign(std::initializer_list<core::string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766629"></a>

## boost::urls::segments_ref::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 350 · prototype

```
void boost::urls::segments_ref::assign(FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766341)

<a id="sym-1766630"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 383 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::insert(iterator before,core::string_view s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1767.md#sym-1766345)

<a id="sym-1766631"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 431 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::insert(iterator before,std::initializer_list<core::string_view> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1767.md#sym-1766345)

<a id="sym-1766632"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 477 · prototype

```
iterator boost::urls::segments_ref::insert(iterator before,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766342)

<a id="sym-1766633"></a>

## boost::urls::segments_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 504 · prototype

```
iterator boost::urls::segments_ref::erase(iterator pos)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1767.md#sym-1766340) · [строка 144](symbols-1767.md#sym-1766346)

<a id="sym-1766634"></a>

## boost::urls::segments_ref::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 529 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::erase(iterator first,iterator last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1767.md#sym-1766340) · [строка 144](symbols-1767.md#sym-1766346)

<a id="sym-1766635"></a>

## boost::urls::segments_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 561 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::replace(iterator pos,core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766636"></a>

## boost::urls::segments_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 592 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::replace(iterator from,iterator to,core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766637"></a>

## boost::urls::segments_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 633 · prototype

```
BOOST_URL_DECL iterator boost::urls::segments_ref::replace(iterator from,iterator to,std::initializer_list<core::string_view> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766638"></a>

## boost::urls::segments_ref::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 674 · prototype

```
iterator boost::urls::segments_ref::replace(iterator from,iterator to,FwdIt first,FwdIt last)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766344)

<a id="sym-1766639"></a>

## boost::urls::segments_ref::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 702 · prototype

```
void boost::urls::segments_ref::push_back(core::string_view s)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766345)

<a id="sym-1766640"></a>

## boost::urls::segments_ref::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 723 · prototype

```
void boost::urls::segments_ref::pop_back()
```

[Разбор связанной реализации](symbols-1767.md#sym-1766346)

<a id="sym-1766641"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 728 · prototype

```
iterator boost::urls::segments_ref::insert(iterator before,FwdIt first,FwdIt last,std::input_iterator_tag)
```

Явное объявление · строки 728–728

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1766642"></a>

## boost::urls::segments_ref::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_ref.hpp, строка 736 · prototype

```
iterator boost::urls::segments_ref::insert(iterator before,FwdIt first,FwdIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766347)

<a id="sym-1766643"></a>

## boost::urls::segments_view::segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_view.hpp, строка 62 · prototype

```
boost::urls::segments_view::segments_view(detail::path_ref const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766644"></a>

## boost::urls::segments_view::segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_view.hpp, строка 87 · prototype

```
boost::urls::segments_view::segments_view()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766645"></a>

## boost::urls::segments_view::segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_view.hpp, строка 113 · prototype

```
boost::urls::segments_view::segments_view(segments_view const & other)
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766646"></a>

## boost::urls::segments_view::segments_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_view.hpp, строка 165 · prototype

```
BOOST_URL_DECL boost::urls::segments_view::segments_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766647"></a>

## boost::urls::segments_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/segments_view.hpp, строка 194 · prototype

```
segments_view & boost::urls::segments_view::operator =(segments_view const & other)
```

Явное объявление · строки 194–194

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766648"></a>

## boost::urls::static_url_base::~static_url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 59 · prototype

```
boost::urls::static_url_base::~static_url_base()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766649"></a>

## boost::urls::static_url_base::static_url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 60 · prototype

```
boost::urls::static_url_base::static_url_base(char * buf,std::size_t cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766650"></a>

## boost::urls::static_url_base::static_url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 62 · prototype

```
boost::urls::static_url_base::static_url_base(char * buf,std::size_t cap,core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766651"></a>

## boost::urls::static_url_base::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 64 · prototype

```
void boost::urls::static_url_base::clear_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766652"></a>

## boost::urls::static_url_base::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 65 · prototype

```
void boost::urls::static_url_base::reserve_impl(std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766653"></a>

## boost::urls::static_url_base::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 66 · prototype

```
void boost::urls::static_url_base::cleanup(op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766654"></a>

## boost::urls::static_url_base::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 69 · function

```
void boost::urls::static_url_base::copy(url_view_base const & u)
```

Передаёт управление this->url_base::copy с аргументами u. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает this->url_base::copy(u)
```

<a id="sym-1766655"></a>

## boost::urls::static_url::~static_url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 130 · prototype

```
boost::urls::static_url::~static_url()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766656"></a>

## boost::urls::static_url::static_url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 165 · function

```
boost::urls::static_url::static_url()
```

AST · строки 165–169

```
166 Инициализирует — : static_url_base( buf_, sizeof(buf_))
168 Пустое тело функции.
```

<a id="sym-1766657"></a>

## boost::urls::static_url::static_url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 218 · function

```
boost::urls::static_url::static_url(core::string_view s)
```

AST · строки 218–223

```
220 Инициализирует — : static_url_base( buf_, sizeof(buf_), s)
222 Пустое тело функции.
```

<a id="sym-1766658"></a>

## boost::urls::static_url::static_url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 243 · function

```
boost::urls::static_url::static_url(static_url const & u)
```

AST · строки 243–248

```
245 Инициализирует — : static_url()
247 Вызывает copy(u)
```

<a id="sym-1766659"></a>

## boost::urls::static_url::static_url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 271 · function

```
boost::urls::static_url::static_url(url_view_base const & u)
```

AST · строки 271–276

```
273 Инициализирует — : static_url()
275 Вызывает copy(u)
```

<a id="sym-1766660"></a>

## boost::urls::static_url::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 300 · function

```
static_url & boost::urls::static_url::operator =(static_url const & u)
```

AST · строки 300–306

```
303 Если (this != &u)
304   Вызывает copy(u)
305 Возвращает *this
```

<a id="sym-1766661"></a>

## boost::urls::static_url::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 333 · function

```
static_url & boost::urls::static_url::operator =(url_view_base const & u)
```

AST · строки 333–338

```
336 Вызывает copy(u)
337 Возвращает *this
```

<a id="sym-1766662"></a>

## boost::urls::static_url::set_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 347 · function

```
static_url & boost::urls::static_url::set_scheme(core::string_view s)
```

Границы Ctags · строки 347–347

```
347 Вызывает url_base::set_scheme(s)
347 Возвращает *this
```

<a id="sym-1766663"></a>

## boost::urls::static_url::set_scheme_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 349 · function

```
static_url & boost::urls::static_url::set_scheme_id(urls::scheme id)
```

Границы Ctags · строки 349–349

```
349 Вызывает url_base::set_scheme_id(id)
349 Возвращает *this
```

<a id="sym-1766664"></a>

## boost::urls::static_url::remove_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 351 · function

```
static_url & boost::urls::static_url::remove_scheme()
```

Границы Ctags · строки 351–351

```
351 Вызывает url_base::remove_scheme()
351 Возвращает *this
```

<a id="sym-1766665"></a>

## boost::urls::static_url::set_encoded_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 354 · function

```
static_url & boost::urls::static_url::set_encoded_authority(pct_string_view s)
```

Границы Ctags · строки 354–354

```
354 Вызывает url_base::set_encoded_authority(s)
354 Возвращает *this
```

<a id="sym-1766666"></a>

## boost::urls::static_url::remove_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 356 · function

```
static_url & boost::urls::static_url::remove_authority()
```

Границы Ctags · строки 356–356

```
356 Вызывает url_base::remove_authority()
356 Возвращает *this
```

<a id="sym-1766667"></a>

## boost::urls::static_url::set_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 359 · function

```
static_url & boost::urls::static_url::set_userinfo(core::string_view s)
```

Границы Ctags · строки 359–359

```
359 Вызывает url_base::set_userinfo(s)
359 Возвращает *this
```

<a id="sym-1766668"></a>

## boost::urls::static_url::set_encoded_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 361 · function

```
static_url & boost::urls::static_url::set_encoded_userinfo(pct_string_view s)
```

Границы Ctags · строки 361–361

```
361 Вызывает url_base::set_encoded_userinfo(s)
361 Возвращает *this
```

<a id="sym-1766669"></a>

## boost::urls::static_url::remove_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 363 · function

```
static_url & boost::urls::static_url::remove_userinfo()
```

Границы Ctags · строки 363–363

```
363 Вызывает url_base::remove_userinfo()
363 Возвращает *this
```

<a id="sym-1766670"></a>

## boost::urls::static_url::set_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 365 · function

```
static_url & boost::urls::static_url::set_user(core::string_view s)
```

Границы Ctags · строки 365–365

```
365 Вызывает url_base::set_user(s)
365 Возвращает *this
```

<a id="sym-1766671"></a>

## boost::urls::static_url::set_encoded_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 367 · function

```
static_url & boost::urls::static_url::set_encoded_user(pct_string_view s)
```

Границы Ctags · строки 367–367

```
367 Вызывает url_base::set_encoded_user(s)
367 Возвращает *this
```

<a id="sym-1766672"></a>

## boost::urls::static_url::set_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 369 · function

```
static_url & boost::urls::static_url::set_password(core::string_view s)
```

Границы Ctags · строки 369–369

```
369 Вызывает url_base::set_password(s)
369 Возвращает *this
```

<a id="sym-1766673"></a>

## boost::urls::static_url::set_encoded_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 371 · function

```
static_url & boost::urls::static_url::set_encoded_password(pct_string_view s)
```

Границы Ctags · строки 371–371

```
371 Вызывает url_base::set_encoded_password(s)
371 Возвращает *this
```

<a id="sym-1766674"></a>

## boost::urls::static_url::remove_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 373 · function

```
static_url & boost::urls::static_url::remove_password()
```

Границы Ctags · строки 373–373

```
373 Вызывает url_base::remove_password()
373 Возвращает *this
```

<a id="sym-1766675"></a>

## boost::urls::static_url::set_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 376 · function

```
static_url & boost::urls::static_url::set_host(core::string_view s)
```

Границы Ctags · строки 376–376

```
376 Вызывает url_base::set_host(s)
376 Возвращает *this
```

<a id="sym-1766676"></a>

## boost::urls::static_url::set_encoded_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 378 · function

```
static_url & boost::urls::static_url::set_encoded_host(pct_string_view s)
```

Границы Ctags · строки 378–378

```
378 Вызывает url_base::set_encoded_host(s)
378 Возвращает *this
```

<a id="sym-1766677"></a>

## boost::urls::static_url::set_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 380 · function

```
static_url & boost::urls::static_url::set_host_address(core::string_view s)
```

Границы Ctags · строки 380–380

```
380 Вызывает url_base::set_host_address(s)
380 Возвращает *this
```

<a id="sym-1766678"></a>

## boost::urls::static_url::set_encoded_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 382 · function

```
static_url & boost::urls::static_url::set_encoded_host_address(pct_string_view s)
```

Границы Ctags · строки 382–382

```
382 Вызывает url_base::set_encoded_host_address(s)
382 Возвращает *this
```

<a id="sym-1766679"></a>

## boost::urls::static_url::set_host_ipv4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 384 · function

```
static_url & boost::urls::static_url::set_host_ipv4(ipv4_address const & addr)
```

Границы Ctags · строки 384–384

```
384 Вызывает url_base::set_host_ipv4(addr)
384 Возвращает *this
```

<a id="sym-1766680"></a>

## boost::urls::static_url::set_host_ipv6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 386 · function

```
static_url & boost::urls::static_url::set_host_ipv6(ipv6_address const & addr)
```

Границы Ctags · строки 386–386

```
386 Вызывает url_base::set_host_ipv6(addr)
386 Возвращает *this
```

<a id="sym-1766681"></a>

## boost::urls::static_url::set_host_ipvfuture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 388 · function

```
static_url & boost::urls::static_url::set_host_ipvfuture(core::string_view s)
```

Границы Ctags · строки 388–388

```
388 Вызывает url_base::set_host_ipvfuture(s)
388 Возвращает *this
```

<a id="sym-1766682"></a>

## boost::urls::static_url::set_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 390 · function

```
static_url & boost::urls::static_url::set_host_name(core::string_view s)
```

Границы Ctags · строки 390–390

```
390 Вызывает url_base::set_host_name(s)
390 Возвращает *this
```

<a id="sym-1766683"></a>

## boost::urls::static_url::set_encoded_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 392 · function

```
static_url & boost::urls::static_url::set_encoded_host_name(pct_string_view s)
```

Границы Ctags · строки 392–392

```
392 Вызывает url_base::set_encoded_host_name(s)
392 Возвращает *this
```

<a id="sym-1766684"></a>

## boost::urls::static_url::set_port_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 394 · function

```
static_url & boost::urls::static_url::set_port_number(std::uint16_t n)
```

Границы Ctags · строки 394–394

```
394 Вызывает url_base::set_port_number(n)
394 Возвращает *this
```

<a id="sym-1766685"></a>

## boost::urls::static_url::set_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 396 · function

```
static_url & boost::urls::static_url::set_port(core::string_view s)
```

Границы Ctags · строки 396–396

```
396 Вызывает url_base::set_port(s)
396 Возвращает *this
```

<a id="sym-1766686"></a>

## boost::urls::static_url::remove_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 398 · function

```
static_url & boost::urls::static_url::remove_port()
```

Границы Ctags · строки 398–398

```
398 Вызывает url_base::remove_port()
398 Возвращает *this
```

<a id="sym-1766687"></a>

## boost::urls::static_url::set_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 403 · function

```
static_url & boost::urls::static_url::set_path(core::string_view s)
```

Границы Ctags · строки 403–403

```
403 Вызывает url_base::set_path(s)
403 Возвращает *this
```

<a id="sym-1766688"></a>

## boost::urls::static_url::set_encoded_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 405 · function

```
static_url & boost::urls::static_url::set_encoded_path(pct_string_view s)
```

Границы Ctags · строки 405–405

```
405 Вызывает url_base::set_encoded_path(s)
405 Возвращает *this
```

<a id="sym-1766689"></a>

## boost::urls::static_url::set_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 408 · function

```
static_url & boost::urls::static_url::set_query(core::string_view s)
```

Границы Ctags · строки 408–408

```
408 Вызывает url_base::set_query(s)
408 Возвращает *this
```

<a id="sym-1766690"></a>

## boost::urls::static_url::set_encoded_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 410 · function

```
static_url & boost::urls::static_url::set_encoded_query(pct_string_view s)
```

Границы Ctags · строки 410–410

```
410 Вызывает url_base::set_encoded_query(s)
410 Возвращает *this
```

<a id="sym-1766691"></a>

## boost::urls::static_url::set_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 412 · function

```
static_url & boost::urls::static_url::set_params(std::initializer_list<param_view> ps,encoding_opts opts={})
```

Границы Ctags · строки 412–412

```
412 Вызывает url_base::set_params(ps, opts)
412 Возвращает *this
```

<a id="sym-1766692"></a>

## boost::urls::static_url::remove_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 414 · function

```
static_url & boost::urls::static_url::remove_query()
```

Границы Ctags · строки 414–414

```
414 Вызывает url_base::remove_query()
414 Возвращает *this
```

<a id="sym-1766693"></a>

## boost::urls::static_url::remove_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 417 · function

```
static_url & boost::urls::static_url::remove_fragment()
```

Границы Ctags · строки 417–417

```
417 Вызывает url_base::remove_fragment()
417 Возвращает *this
```

<a id="sym-1766694"></a>

## boost::urls::static_url::set_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 419 · function

```
static_url & boost::urls::static_url::set_fragment(core::string_view s)
```

Границы Ctags · строки 419–419

```
419 Вызывает url_base::set_fragment(s)
419 Возвращает *this
```

<a id="sym-1766695"></a>

## boost::urls::static_url::set_encoded_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 421 · function

```
static_url & boost::urls::static_url::set_encoded_fragment(pct_string_view s)
```

Границы Ctags · строки 421–421

```
421 Вызывает url_base::set_encoded_fragment(s)
421 Возвращает *this
```

<a id="sym-1766696"></a>

## boost::urls::static_url::remove_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 424 · function

```
static_url & boost::urls::static_url::remove_origin()
```

Границы Ctags · строки 424–424

```
424 Вызывает url_base::remove_origin()
424 Возвращает *this
```

<a id="sym-1766697"></a>

## boost::urls::static_url::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 427 · function

```
static_url & boost::urls::static_url::normalize()
```

Границы Ctags · строки 427–427

```
427 Вызывает url_base::normalize()
427 Возвращает *this
```

<a id="sym-1766698"></a>

## boost::urls::static_url::normalize_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 429 · function

```
static_url & boost::urls::static_url::normalize_scheme()
```

Границы Ctags · строки 429–429

```
429 Вызывает url_base::normalize_scheme()
429 Возвращает *this
```

<a id="sym-1766699"></a>

## boost::urls::static_url::normalize_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 431 · function

```
static_url & boost::urls::static_url::normalize_authority()
```

Границы Ctags · строки 431–431

```
431 Вызывает url_base::normalize_authority()
431 Возвращает *this
```

<a id="sym-1766700"></a>

## boost::urls::static_url::normalize_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 433 · function

```
static_url & boost::urls::static_url::normalize_path()
```

Границы Ctags · строки 433–433

```
433 Вызывает url_base::normalize_path()
433 Возвращает *this
```

<a id="sym-1766701"></a>

## boost::urls::static_url::normalize_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 435 · function

```
static_url & boost::urls::static_url::normalize_query()
```

Границы Ctags · строки 435–435

```
435 Вызывает url_base::normalize_query()
435 Возвращает *this
```

<a id="sym-1766702"></a>

## boost::urls::static_url::normalize_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 437 · function

```
static_url & boost::urls::static_url::normalize_fragment()
```

Границы Ctags · строки 437–437

```
437 Вызывает url_base::normalize_fragment()
437 Возвращает *this
```

<a id="sym-1766703"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 453 · prototype

```
std::hash::hash()
```

Явное объявление · строки 453–453

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766704"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 454 · prototype

```
std::hash::hash(hash const &)
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766705"></a>

## std::hash::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 455 · prototype

```
hash & std::hash::operator =(hash const &)
```

Явное объявление · строки 455–455

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766706"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 458 · function

```
std::hash::hash(std::size_t salt)
```

AST · строки 458–461

```
459 Инициализирует — : salt_(salt)
460 Пустое тело функции.
```

<a id="sym-1766707"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/static_url.hpp, строка 464 · function

```
std::size_t std::hash::operator ()(::boost::urls::static_url<N> const & u) const
```

Возвращает результат u.digest с аргументами salt_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает u.digest(salt_)
```

<a id="sym-1766708"></a>

## boost::urls::url::~url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 85 · prototype

```
boost::urls::url::~url()
```

Комментарий исходника

```
Destructor

Any params, segments, iterators, or
views which reference this object are
invalidated. The underlying character
buffer is destroyed, invalidating all
references to it.
```

<a id="sym-1766709"></a>

## boost::urls::url::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 120 · prototype

```
boost::urls::url::url()
```

Комментарий исходника

```
Constructor

Default constructed urls contain
a zero-length string. This matches
the grammar for a relative-ref with
an empty path and no query or
fragment.

@par Example
@code
url u;
@endcode

@par Postconditions
@code
this->empty() == true
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@par BNF
@code
relative-ref  = relative-part [ "?" query ] [ "#" fragment ]
@endcode

@par Specification
<a href="https://datatracker.ietf.org/doc/html/rfc3986#section-4.2"
>4.2. Relative Reference (rfc3986)</a>
```

<a id="sym-1766710"></a>

## boost::urls::url::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 170 · prototype

```
boost::urls::url::url(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766711"></a>

## boost::urls::url::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 194 · prototype

```
boost::urls::url::url(url && u)
```

Комментарий исходника

```
Constructor

The contents of `u` are transferred
to the newly constructed object,
which includes the underlying
character buffer.
After construction, the moved-from
object is as if default constructed.

@par Postconditions
@code
u.empty() == true
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@param u The url to move from.
```

<a id="sym-1766712"></a>

## boost::urls::url::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 217 · function

```
boost::urls::url::url(url_view_base const & u)
```

Передаёт управление copy с аргументами u. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает copy(u)
```

<a id="sym-1766713"></a>

## boost::urls::url::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 243 · function

```
boost::urls::url::url(url const & u)
```

AST · строки 243–247

```
244 Инициализирует — : url(static_cast< url_view_base const&>(u))
246 Пустое тело функции.
```

<a id="sym-1766714"></a>

## boost::urls::url::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 273 · prototype

```
url & boost::urls::url::operator =(url && u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766715"></a>

## boost::urls::url::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 300 · function

```
url & boost::urls::url::operator =(url_view_base const & u)
```

AST · строки 300–305

```
303 Вызывает copy(u)
304 Возвращает *this
```

<a id="sym-1766716"></a>

## boost::urls::url::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 330 · function

```
url & boost::urls::url::operator =(url const & u)
```

AST · строки 330–334

```
332 Возвращает (*this)=static_cast< url_view_base const&>(u)
```

<a id="sym-1766717"></a>

## boost::urls::url::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 364 · prototype

```
void boost::urls::url::swap(url & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766718"></a>

## boost::urls::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 402 · function

```
void boost::urls::swap(url & v0,url & v1)
```

Передаёт управление v0.swap с аргументами v1. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает v0.swap(v1)
```

<a id="sym-1766719"></a>

## boost::urls::url::set_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 413 · function

```
url & boost::urls::url::set_scheme(core::string_view s)
```

Границы Ctags · строки 413–413

```
413 Вызывает url_base::set_scheme(s)
413 Возвращает *this
```

<a id="sym-1766720"></a>

## boost::urls::url::set_scheme_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 415 · function

```
url & boost::urls::url::set_scheme_id(urls::scheme id)
```

Границы Ctags · строки 415–415

```
415 Вызывает url_base::set_scheme_id(id)
415 Возвращает *this
```

<a id="sym-1766721"></a>

## boost::urls::url::remove_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 417 · function

```
url & boost::urls::url::remove_scheme()
```

Границы Ctags · строки 417–417

```
417 Вызывает url_base::remove_scheme()
417 Возвращает *this
```

<a id="sym-1766722"></a>

## boost::urls::url::set_encoded_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 420 · function

```
url & boost::urls::url::set_encoded_authority(pct_string_view s)
```

Границы Ctags · строки 420–420

```
420 Вызывает url_base::set_encoded_authority(s)
420 Возвращает *this
```

<a id="sym-1766723"></a>

## boost::urls::url::remove_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 422 · function

```
url & boost::urls::url::remove_authority()
```

Границы Ctags · строки 422–422

```
422 Вызывает url_base::remove_authority()
422 Возвращает *this
```

<a id="sym-1766724"></a>

## boost::urls::url::set_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 425 · function

```
url & boost::urls::url::set_userinfo(core::string_view s)
```

Границы Ctags · строки 425–425

```
425 Вызывает url_base::set_userinfo(s)
425 Возвращает *this
```

<a id="sym-1766725"></a>

## boost::urls::url::set_encoded_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 427 · function

```
url & boost::urls::url::set_encoded_userinfo(pct_string_view s)
```

Границы Ctags · строки 427–427

```
427 Вызывает url_base::set_encoded_userinfo(s)
427 Возвращает *this
```

<a id="sym-1766726"></a>

## boost::urls::url::remove_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 429 · function

```
url & boost::urls::url::remove_userinfo()
```

Границы Ctags · строки 429–429

```
429 Вызывает url_base::remove_userinfo()
429 Возвращает *this
```

<a id="sym-1766727"></a>

## boost::urls::url::set_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 431 · function

```
url & boost::urls::url::set_user(core::string_view s)
```

Границы Ctags · строки 431–431

```
431 Вызывает url_base::set_user(s)
431 Возвращает *this
```

<a id="sym-1766728"></a>

## boost::urls::url::set_encoded_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 433 · function

```
url & boost::urls::url::set_encoded_user(pct_string_view s)
```

Границы Ctags · строки 433–433

```
433 Вызывает url_base::set_encoded_user(s)
433 Возвращает *this
```

<a id="sym-1766729"></a>

## boost::urls::url::set_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 435 · function

```
url & boost::urls::url::set_password(core::string_view s)
```

Границы Ctags · строки 435–435

```
435 Вызывает url_base::set_password(s)
435 Возвращает *this
```

<a id="sym-1766730"></a>

## boost::urls::url::set_encoded_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 437 · function

```
url & boost::urls::url::set_encoded_password(pct_string_view s)
```

Границы Ctags · строки 437–437

```
437 Вызывает url_base::set_encoded_password(s)
437 Возвращает *this
```

<a id="sym-1766731"></a>

## boost::urls::url::remove_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 439 · function

```
url & boost::urls::url::remove_password()
```

Границы Ctags · строки 439–439

```
439 Вызывает url_base::remove_password()
439 Возвращает *this
```

<a id="sym-1766732"></a>

## boost::urls::url::set_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 442 · function

```
url & boost::urls::url::set_host(core::string_view s)
```

Границы Ctags · строки 442–442

```
442 Вызывает url_base::set_host(s)
442 Возвращает *this
```

<a id="sym-1766733"></a>

## boost::urls::url::set_encoded_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 444 · function

```
url & boost::urls::url::set_encoded_host(pct_string_view s)
```

Границы Ctags · строки 444–444

```
444 Вызывает url_base::set_encoded_host(s)
444 Возвращает *this
```

<a id="sym-1766734"></a>

## boost::urls::url::set_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 446 · function

```
url & boost::urls::url::set_host_address(core::string_view s)
```

Границы Ctags · строки 446–446

```
446 Вызывает url_base::set_host_address(s)
446 Возвращает *this
```

<a id="sym-1766735"></a>

## boost::urls::url::set_encoded_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 448 · function

```
url & boost::urls::url::set_encoded_host_address(pct_string_view s)
```

Границы Ctags · строки 448–448

```
448 Вызывает url_base::set_encoded_host_address(s)
448 Возвращает *this
```

<a id="sym-1766736"></a>

## boost::urls::url::set_host_ipv4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 450 · function

```
url & boost::urls::url::set_host_ipv4(ipv4_address const & addr)
```

Границы Ctags · строки 450–450

```
450 Вызывает url_base::set_host_ipv4(addr)
450 Возвращает *this
```

<a id="sym-1766737"></a>

## boost::urls::url::set_host_ipv6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 452 · function

```
url & boost::urls::url::set_host_ipv6(ipv6_address const & addr)
```

Границы Ctags · строки 452–452

```
452 Вызывает url_base::set_host_ipv6(addr)
452 Возвращает *this
```

<a id="sym-1766738"></a>

## boost::urls::url::set_host_ipvfuture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 454 · function

```
url & boost::urls::url::set_host_ipvfuture(core::string_view s)
```

Границы Ctags · строки 454–454

```
454 Вызывает url_base::set_host_ipvfuture(s)
454 Возвращает *this
```

<a id="sym-1766739"></a>

## boost::urls::url::set_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 456 · function

```
url & boost::urls::url::set_host_name(core::string_view s)
```

Границы Ctags · строки 456–456

```
456 Вызывает url_base::set_host_name(s)
456 Возвращает *this
```

<a id="sym-1766740"></a>

## boost::urls::url::set_encoded_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 458 · function

```
url & boost::urls::url::set_encoded_host_name(pct_string_view s)
```

Границы Ctags · строки 458–458

```
458 Вызывает url_base::set_encoded_host_name(s)
458 Возвращает *this
```

<a id="sym-1766741"></a>

## boost::urls::url::set_port_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 460 · function

```
url & boost::urls::url::set_port_number(std::uint16_t n)
```

Границы Ctags · строки 460–460

```
460 Вызывает url_base::set_port_number(n)
460 Возвращает *this
```

<a id="sym-1766742"></a>

## boost::urls::url::set_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 462 · function

```
url & boost::urls::url::set_port(core::string_view s)
```

Границы Ctags · строки 462–462

```
462 Вызывает url_base::set_port(s)
462 Возвращает *this
```

<a id="sym-1766743"></a>

## boost::urls::url::remove_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 464 · function

```
url & boost::urls::url::remove_port()
```

Границы Ctags · строки 464–464

```
464 Вызывает url_base::remove_port()
464 Возвращает *this
```

<a id="sym-1766744"></a>

## boost::urls::url::set_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 469 · function

```
url & boost::urls::url::set_path(core::string_view s)
```

Границы Ctags · строки 469–469

```
469 Вызывает url_base::set_path(s)
469 Возвращает *this
```

<a id="sym-1766745"></a>

## boost::urls::url::set_encoded_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 471 · function

```
url & boost::urls::url::set_encoded_path(pct_string_view s)
```

Границы Ctags · строки 471–471

```
471 Вызывает url_base::set_encoded_path(s)
471 Возвращает *this
```

<a id="sym-1766746"></a>

## boost::urls::url::set_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 474 · function

```
url & boost::urls::url::set_query(core::string_view s)
```

Границы Ctags · строки 474–474

```
474 Вызывает url_base::set_query(s)
474 Возвращает *this
```

<a id="sym-1766747"></a>

## boost::urls::url::set_encoded_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 476 · function

```
url & boost::urls::url::set_encoded_query(pct_string_view s)
```

Границы Ctags · строки 476–476

```
476 Вызывает url_base::set_encoded_query(s)
476 Возвращает *this
```

<a id="sym-1766748"></a>

## boost::urls::url::set_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 478 · function

```
url & boost::urls::url::set_params(std::initializer_list<param_view> ps,encoding_opts opts={})
```

Границы Ctags · строки 478–478

```
478 Вызывает url_base::set_params(ps, opts)
478 Возвращает *this
```

<a id="sym-1766749"></a>

## boost::urls::url::set_encoded_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 480 · function

```
url & boost::urls::url::set_encoded_params(std::initializer_list<param_pct_view> ps)
```

Границы Ctags · строки 480–480

```
480 Вызывает url_base::set_encoded_params(ps)
480 Возвращает *this
```

<a id="sym-1766750"></a>

## boost::urls::url::remove_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 482 · function

```
url & boost::urls::url::remove_query()
```

Границы Ctags · строки 482–482

```
482 Вызывает url_base::remove_query()
482 Возвращает *this
```

<a id="sym-1766751"></a>

## boost::urls::url::remove_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 485 · function

```
url & boost::urls::url::remove_fragment()
```

Границы Ctags · строки 485–485

```
485 Вызывает url_base::remove_fragment()
485 Возвращает *this
```

<a id="sym-1766752"></a>

## boost::urls::url::set_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 487 · function

```
url & boost::urls::url::set_fragment(core::string_view s)
```

Границы Ctags · строки 487–487

```
487 Вызывает url_base::set_fragment(s)
487 Возвращает *this
```

<a id="sym-1766753"></a>

## boost::urls::url::set_encoded_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 489 · function

```
url & boost::urls::url::set_encoded_fragment(pct_string_view s)
```

Границы Ctags · строки 489–489

```
489 Вызывает url_base::set_encoded_fragment(s)
489 Возвращает *this
```

<a id="sym-1766754"></a>

## boost::urls::url::remove_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 492 · function

```
url & boost::urls::url::remove_origin()
```

Границы Ctags · строки 492–492

```
492 Вызывает url_base::remove_origin()
492 Возвращает *this
```

<a id="sym-1766755"></a>

## boost::urls::url::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 495 · function

```
url & boost::urls::url::normalize()
```

Границы Ctags · строки 495–495

```
495 Вызывает url_base::normalize()
495 Возвращает *this
```

<a id="sym-1766756"></a>

## boost::urls::url::normalize_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 497 · function

```
url & boost::urls::url::normalize_scheme()
```

Границы Ctags · строки 497–497

```
497 Вызывает url_base::normalize_scheme()
497 Возвращает *this
```

<a id="sym-1766757"></a>

## boost::urls::url::normalize_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 499 · function

```
url & boost::urls::url::normalize_authority()
```

Границы Ctags · строки 499–499

```
499 Вызывает url_base::normalize_authority()
499 Возвращает *this
```

<a id="sym-1766758"></a>

## boost::urls::url::normalize_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 501 · function

```
url & boost::urls::url::normalize_path()
```

Границы Ctags · строки 501–501

```
501 Вызывает url_base::normalize_path()
501 Возвращает *this
```

<a id="sym-1766759"></a>

## boost::urls::url::normalize_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 503 · function

```
url & boost::urls::url::normalize_query()
```

Границы Ctags · строки 503–503

```
503 Вызывает url_base::normalize_query()
503 Возвращает *this
```

<a id="sym-1766760"></a>

## boost::urls::url::normalize_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 505 · function

```
url & boost::urls::url::normalize_fragment()
```

Границы Ctags · строки 505–505

```
505 Вызывает url_base::normalize_fragment()
505 Возвращает *this
```

<a id="sym-1766761"></a>

## boost::urls::url::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 510 · prototype

```
char * boost::urls::url::allocate(std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766762"></a>

## boost::urls::url::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 511 · prototype

```
void boost::urls::url::deallocate(char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766763"></a>

## boost::urls::url::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 513 · prototype

```
void boost::urls::url::clear_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766764"></a>

## boost::urls::url::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 514 · prototype

```
void boost::urls::url::reserve_impl(std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766765"></a>

## boost::urls::url::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 515 · prototype

```
void boost::urls::url::cleanup(op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766766"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 529 · prototype

```
std::hash::hash()
```

Явное объявление · строки 529–529

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766767"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 530 · prototype

```
std::hash::hash(hash const &)
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766768"></a>

## std::hash::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 531 · prototype

```
hash & std::hash::operator =(hash const &)
```

Явное объявление · строки 531–531

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766769"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 534 · function

```
std::hash::hash(std::size_t salt)
```

AST · строки 534–537

```
535 Инициализирует — : salt_(salt)
536 Пустое тело функции.
```

<a id="sym-1766770"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url.hpp, строка 540 · function

```
std::size_t std::hash::operator ()(::boost::urls::url const & u) const
```

Возвращает результат u.digest с аргументами salt_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает u.digest(salt_)
```

<a id="sym-1766771"></a>

## boost::urls::url_base::op_t::~op_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 82 · prototype

```
boost::urls::url_base::op_t::~op_t()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766772"></a>

## boost::urls::url_base::op_t::op_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 83 · prototype

```
boost::urls::url_base::op_t::op_t(url_base &,core::string_view * =nullptr,core::string_view * =nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766773"></a>

## boost::urls::url_base::op_t::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 86 · prototype

```
void boost::urls::url_base::op_t::move(char *,char const *,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766774"></a>

## boost::urls::url_base::~url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 95 · prototype

```
boost::urls::url_base::~url_base()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766775"></a>

## boost::urls::url_base::url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 96 · prototype

```
boost::urls::url_base::url_base()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766776"></a>

## boost::urls::url_base::url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 97 · prototype

```
boost::urls::url_base::url_base(detail::url_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766777"></a>

## boost::urls::url_base::url_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 98 · prototype

```
boost::urls::url_base::url_base(core::string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766778"></a>

## boost::urls::url_base::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 99 · prototype

```
void boost::urls::url_base::reserve_impl(std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 195](symbols-1767.md#sym-1766786)

<a id="sym-1766779"></a>

## boost::urls::url_base::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 100 · prototype

```
void boost::urls::url_base::copy(url_view_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766780"></a>

## boost::urls::url_base::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 101 · prototype

```
void boost::urls::url_base::clear_impl()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1766781"></a>

## boost::urls::url_base::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 102 · prototype

```
void boost::urls::url_base::reserve_impl(std::size_t,op_t &)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1766782"></a>

## boost::urls::url_base::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 104 · prototype

```
void boost::urls::url_base::cleanup(op_t &)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1766783"></a>

## boost::urls::url_base::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 133 · function

```
char const * boost::urls::url_base::c_str() const
```

AST · строки 133–136

```
135 Возвращает pi_->cs_
```

<a id="sym-1766784"></a>

## boost::urls::url_base::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 152 · function

```
std::size_t boost::urls::url_base::capacity() const
```

AST · строки 152–155

```
154 Возвращает cap_
```

<a id="sym-1766785"></a>

## boost::urls::url_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 171 · function

```
void boost::urls::url_base::clear()
```

Передаёт управление this->clear_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает this->clear_impl()
```

<a id="sym-1766786"></a>

## boost::urls::url_base::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 193 · function

```
void boost::urls::url_base::reserve(std::size_t n)
```

Передаёт управление reserve_impl с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает reserve_impl(n)
```

<a id="sym-1766787"></a>

## boost::urls::url_base::set_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 251 · prototype

```
url_base & boost::urls::url_base::set_scheme(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766788"></a>

## boost::urls::url_base::set_scheme_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 287 · prototype

```
url_base & boost::urls::url_base::set_scheme_id(urls::scheme id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766789"></a>

## boost::urls::url_base::set_scheme_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 321 · prototype

```
url_base & boost::urls::url_base::set_scheme_id(scheme id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766790"></a>

## boost::urls::url_base::remove_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 360 · prototype

```
url_base & boost::urls::url_base::remove_scheme()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766791"></a>

## boost::urls::url_base::set_encoded_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 406 · prototype

```
url_base & boost::urls::url_base::set_encoded_authority(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766792"></a>

## boost::urls::url_base::remove_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 450 · prototype

```
url_base & boost::urls::url_base::remove_authority()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766793"></a>

## boost::urls::url_base::set_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 517 · prototype

```
url_base & boost::urls::url_base::set_userinfo(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766794"></a>

## boost::urls::url_base::set_encoded_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 584 · prototype

```
url_base & boost::urls::url_base::set_encoded_userinfo(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766795"></a>

## boost::urls::url_base::remove_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 627 · prototype

```
url_base & boost::urls::url_base::remove_userinfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766796"></a>

## boost::urls::url_base::set_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 677 · prototype

```
url_base & boost::urls::url_base::set_user(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766797"></a>

## boost::urls::url_base::set_encoded_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 734 · prototype

```
url_base & boost::urls::url_base::set_encoded_user(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766798"></a>

## boost::urls::url_base::set_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 788 · prototype

```
url_base & boost::urls::url_base::set_password(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766799"></a>

## boost::urls::url_base::set_encoded_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 846 · prototype

```
url_base & boost::urls::url_base::set_encoded_password(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766800"></a>

## boost::urls::url_base::remove_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 899 · prototype

```
url_base & boost::urls::url_base::remove_password()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766801"></a>

## boost::urls::url_base::set_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 983 · prototype

```
url_base & boost::urls::url_base::set_host(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766802"></a>

## boost::urls::url_base::set_encoded_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1069 · prototype

```
url_base & boost::urls::url_base::set_encoded_host(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766803"></a>

## boost::urls::url_base::set_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1168 · prototype

```
url_base & boost::urls::url_base::set_host_address(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766804"></a>

## boost::urls::url_base::set_encoded_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1272 · prototype

```
url_base & boost::urls::url_base::set_encoded_host_address(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766805"></a>

## boost::urls::url_base::set_host_ipv4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1329 · prototype

```
url_base & boost::urls::url_base::set_host_ipv4(ipv4_address const & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766806"></a>

## boost::urls::url_base::set_host_ipv6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1395 · prototype

```
url_base & boost::urls::url_base::set_host_ipv6(ipv6_address const & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766807"></a>

## boost::urls::url_base::set_host_ipvfuture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1449 · prototype

```
url_base & boost::urls::url_base::set_host_ipvfuture(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766808"></a>

## boost::urls::url_base::set_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1497 · prototype

```
url_base & boost::urls::url_base::set_host_name(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766809"></a>

## boost::urls::url_base::set_encoded_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1551 · prototype

```
url_base & boost::urls::url_base::set_encoded_host_name(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766810"></a>

## boost::urls::url_base::set_port_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1597 · prototype

```
url_base & boost::urls::url_base::set_port_number(std::uint16_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766811"></a>

## boost::urls::url_base::set_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1641 · prototype

```
url_base & boost::urls::url_base::set_port(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766812"></a>

## boost::urls::url_base::remove_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1681 · prototype

```
url_base & boost::urls::url_base::remove_port()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766813"></a>

## boost::urls::url_base::set_path_absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1745 · prototype

```
bool boost::urls::url_base::set_path_absolute(bool absolute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766814"></a>

## boost::urls::url_base::set_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1812 · prototype

```
url_base & boost::urls::url_base::set_path(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766815"></a>

## boost::urls::url_base::set_encoded_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1879 · prototype

```
url_base & boost::urls::url_base::set_encoded_path(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766816"></a>

## boost::urls::url_base::segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1936 · prototype

```
urls::segments_ref boost::urls::url_base::segments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766817"></a>

## boost::urls::url_base::segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1940 · function

```
segments_view boost::urls::url_base::segments() const
```

Возвращает результат url_view_base::segments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1940–1943

```
1942 Возвращает url_view_base::segments()
```

<a id="sym-1766818"></a>

## boost::urls::url_base::encoded_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 1999 · prototype

```
segments_encoded_ref boost::urls::url_base::encoded_segments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766819"></a>

## boost::urls::url_base::encoded_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2003 · function

```
segments_encoded_view boost::urls::url_base::encoded_segments() const
```

Возвращает результат url_view_base::encoded_segments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2003–2006

```
2005 Возвращает url_view_base::encoded_segments()
```

<a id="sym-1766820"></a>

## boost::urls::url_base::set_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2061 · prototype

```
url_base & boost::urls::url_base::set_query(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766821"></a>

## boost::urls::url_base::set_encoded_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2117 · prototype

```
url_base & boost::urls::url_base::set_encoded_query(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766822"></a>

## boost::urls::url_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2167 · prototype

```
params_ref boost::urls::url_base::params()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766823"></a>

## boost::urls::url_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2171 · function

```
params_view boost::urls::url_base::params() const
```

Возвращает результат url_view_base::params без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2171–2174

```
2173 Возвращает url_view_base::params()
```

<a id="sym-1766824"></a>

## boost::urls::url_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2229 · prototype

```
params_ref boost::urls::url_base::params(encoding_opts opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766825"></a>

## boost::urls::url_base::encoded_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2233 · function

```
params_encoded_view boost::urls::url_base::encoded_params() const
```

Возвращает результат url_view_base::encoded_params без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2233–2236

```
2235 Возвращает url_view_base::encoded_params()
```

<a id="sym-1766826"></a>

## boost::urls::url_base::encoded_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2285 · prototype

```
params_encoded_ref boost::urls::url_base::encoded_params()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766827"></a>

## boost::urls::url_base::set_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2340 · prototype

```
url_base & boost::urls::url_base::set_params(std::initializer_list<param_view> ps,encoding_opts opts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1766828"></a>

## boost::urls::url_base::set_encoded_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2404 · prototype

```
url_base & boost::urls::url_base::set_encoded_params(std::initializer_list<param_pct_view> ps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766829"></a>

## boost::urls::url_base::remove_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2448 · prototype

```
url_base & boost::urls::url_base::remove_query()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766830"></a>

## boost::urls::url_base::remove_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2495 · prototype

```
url_base & boost::urls::url_base::remove_fragment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766831"></a>

## boost::urls::url_base::set_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2541 · prototype

```
url_base & boost::urls::url_base::set_fragment(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766832"></a>

## boost::urls::url_base::set_encoded_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2596 · prototype

```
url_base & boost::urls::url_base::set_encoded_fragment(pct_string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766833"></a>

## boost::urls::url_base::remove_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2629 · prototype

```
url_base & boost::urls::url_base::remove_origin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766834"></a>

## boost::urls::url_base::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2654 · prototype

```
url_base & boost::urls::url_base::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766835"></a>

## boost::urls::url_base::normalize_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2675 · prototype

```
url_base & boost::urls::url_base::normalize_scheme()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766836"></a>

## boost::urls::url_base::normalize_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2699 · prototype

```
url_base & boost::urls::url_base::normalize_authority()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766837"></a>

## boost::urls::url_base::normalize_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2724 · prototype

```
url_base & boost::urls::url_base::normalize_path()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766838"></a>

## boost::urls::url_base::normalize_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2748 · prototype

```
url_base & boost::urls::url_base::normalize_query()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766839"></a>

## boost::urls::url_base::normalize_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2772 · prototype

```
url_base & boost::urls::url_base::normalize_fragment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766840"></a>

## boost::urls::url_base::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2872 · prototype

```
system::result<void> boost::urls::url_base::resolve(url_view_base const & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766841"></a>

## boost::urls::url_base::check_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2889 · prototype

```
void boost::urls::url_base::check_invariants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766842"></a>

## boost::urls::url_base::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2891 · prototype

```
char * boost::urls::url_base::resize_impl(int,std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766843"></a>

## boost::urls::url_base::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2892 · prototype

```
char * boost::urls::url_base::resize_impl(int,int,std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766844"></a>

## boost::urls::url_base::shrink_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2893 · prototype

```
char * boost::urls::url_base::shrink_impl(int,std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766845"></a>

## boost::urls::url_base::shrink_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2894 · prototype

```
char * boost::urls::url_base::shrink_impl(int,int,std::size_t,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766846"></a>

## boost::urls::url_base::set_scheme_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2896 · prototype

```
void boost::urls::url_base::set_scheme_impl(core::string_view,urls::scheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766847"></a>

## boost::urls::url_base::set_user_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2897 · prototype

```
char * boost::urls::url_base::set_user_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766848"></a>

## boost::urls::url_base::set_password_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2898 · prototype

```
char * boost::urls::url_base::set_password_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766849"></a>

## boost::urls::url_base::set_userinfo_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2899 · prototype

```
char * boost::urls::url_base::set_userinfo_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766850"></a>

## boost::urls::url_base::set_host_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2900 · prototype

```
char * boost::urls::url_base::set_host_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766851"></a>

## boost::urls::url_base::set_port_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2901 · prototype

```
char * boost::urls::url_base::set_port_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766852"></a>

## boost::urls::url_base::set_path_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2902 · prototype

```
char * boost::urls::url_base::set_path_impl(std::size_t n,op_t & op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766853"></a>

## boost::urls::url_base::first_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2905 · prototype

```
core::string_view boost::urls::url_base::first_segment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766854"></a>

## boost::urls::url_base::edit_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2908 · prototype

```
detail::segments_iter_impl boost::urls::url_base::edit_segments(detail::segments_iter_impl const &,detail::segments_iter_impl const &,detail::any_segments_iter && it0,int absolute=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766855"></a>

## boost::urls::url_base::edit_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2915 · prototype

```
detail::params_iter_impl boost::urls::url_base::edit_params(detail::params_iter_impl const &,detail::params_iter_impl const &,detail::any_params_iter &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766856"></a>

## boost::urls::url_base::normalize_octets_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2922 · prototype

```
void boost::urls::url_base::normalize_octets_impl(int,CharSet const & allowed,op_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766857"></a>

## boost::urls::url_base::decoded_to_lower_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2924 · prototype

```
void boost::urls::url_base::decoded_to_lower_impl(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766858"></a>

## boost::urls::url_base::to_lower_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 2925 · prototype

```
void boost::urls::url_base::to_lower_impl(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766859"></a>

## boost::urls::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_base.hpp, строка 3023 · function

```
system::result<void> boost::urls::resolve(url_view_base const & base,url_view_base const & ref,url_base & dest)
```

AST · строки 3023–3031

```
3028 Если (&dest != &base)
3029   Вызывает dest.copy(base)
3030 Возвращает dest.resolve(ref)
```

<a id="sym-1766860"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 90 · function

```
boost::urls::url_view::url_view(detail::url_impl const & impl)
```

AST · строки 90–94

```
92 Инициализирует — : url_view_base(impl)
93 Пустое тело функции.
```

<a id="sym-1766861"></a>

## boost::urls::url_view::~url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 110 · prototype

```
boost::urls::url_view::~url_view()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766862"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 146 · prototype

```
boost::urls::url_view::url_view()
```

Комментарий исходника

```
Constructor

Default constructed views refer to
a string with zero length, which
always remains valid. This matches
the grammar for a relative-ref with
an empty path and no query or
fragment.

@par Example
@code
url_view u;
@endcode

@par Postconditions
@code
this->empty() == true
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@par BNF
@code
relative-ref  = relative-part [ "?" query ] [ "#" fragment ]
@endcode

@par Specification
<a href="https://datatracker.ietf.org/doc/html/rfc3986#section-4.2"
>4.2. Relative Reference (rfc3986)</a>
```

<a id="sym-1766863"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 197 · prototype

```
boost::urls::url_view::url_view(core::string_view s)
```

Комментарий исходника

```
Constructor

This function constructs a URL from
the string `s`, which must contain a
valid <em>URI</em> or <em>relative-ref</em>
or else an exception is thrown. Upon
successful construction, the view
refers to the characters in the
buffer pointed to by `s`.
Ownership is not transferred; The caller
is responsible for ensuring that the
lifetime of the buffer extends until
it is no longer referenced.

@par Example
@code
url_view u( "http://www.example.com/index.htm" );
@endcode

@par Effects
@code
return parse_uri_reference( s ).value();
@endcode

@par Complexity
Linear in `s.size()`.

@par Exception Safety
Exceptions thrown on invalid input.

@throw system_error
The input failed to parse correctly.

@param s The string to parse.

@par BNF
@code
URI           = scheme ":" hier-part [ "?" query ] [ "#" fragment ]

relative-ref  = relative-part [ "?" query ] [ "#" fragment ]
@endcode

@par Specification
@li <a href="https://datatracker.ietf.org/doc/html/rfc3986#section-4.1"
>4.1. URI Reference</a>

@see
@ref parse_uri_reference.
```

<a id="sym-1766864"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 215 · function

```
boost::urls::url_view::url_view(String const & s)
```

AST · строки 215–220

```
217 Инициализирует — : url_view( detail::to_sv(s))
219 Пустое тело функции.
```

<a id="sym-1766865"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 241 · function

```
boost::urls::url_view::url_view(url_view const & other)
```

AST · строки 241–246

```
243 Инициализирует — : url_view(static_cast< url_view_base const&>(other))
245 Пустое тело функции.
```

<a id="sym-1766866"></a>

## boost::urls::url_view::url_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 267 · prototype

```
boost::urls::url_view::url_view(url_view_base const & other)
```

Комментарий исходника

```
Constructor

After construction, both views
reference the same underlying character
buffer. Ownership is not transferred.

@par Postconditions
@code
this->buffer().data() == other.buffer().data()
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@param other The other view.
```

<a id="sym-1766867"></a>

## boost::urls::url_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 291 · function

```
url_view & boost::urls::url_view::operator =(url_view const & other)
```

AST · строки 291–298

```
294 Если (this != &other)
295   Записывает в *this значение static_cast< url_view_base const&>(other)
297 Возвращает *this
```

<a id="sym-1766868"></a>

## boost::urls::url_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 320 · prototype

```
url_view & boost::urls::url_view::operator =(url_view_base const & other)
```

Комментарий исходника

```
Assignment

After assignment, both views
reference the same underlying character
buffer. Ownership is not transferred.

@par Postconditions
@code
this->buffer().data() == other.buffer().data()
@endcode

@par Complexity
Constant.

@par Exception Safety
Throws nothing.

@param other The other view.
@return A reference to this object.
```

<a id="sym-1766869"></a>

## boost::urls::url_view::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 346 · function

```
std::size_t boost::urls::url_view::max_size()
```

AST · строки 346–349

```
348 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766870"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 363 · prototype

```
std::hash::hash()
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766871"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 364 · prototype

```
std::hash::hash(hash const &)
```

Явное объявление · строки 364–364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766872"></a>

## std::hash::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 365 · prototype

```
hash & std::hash::operator =(hash const &)
```

Явное объявление · строки 365–365

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1766873"></a>

## std::hash::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 368 · function

```
std::hash::hash(std::size_t salt)
```

AST · строки 368–371

```
369 Инициализирует — : salt_(salt)
370 Пустое тело функции.
```

<a id="sym-1766874"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view.hpp, строка 374 · function

```
std::size_t std::hash::operator ()(::boost::urls::url_view const & u) const
```

Возвращает результат u.digest с аргументами salt_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает u.digest(salt_)
```

<a id="sym-1766875"></a>

## boost::urls::url_view_base::url_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 92 · prototype

```
boost::urls::url_view_base::url_view_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766876"></a>

## boost::urls::url_view_base::url_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 94 · prototype

```
boost::urls::url_view_base::url_view_base(detail::url_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766877"></a>

## boost::urls::url_view_base::~url_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 97 · prototype

```
boost::urls::url_view_base::~url_view_base()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1766878"></a>

## boost::urls::url_view_base::url_view_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 99 · function

```
boost::urls::url_view_base::url_view_base(url_view_base const & o)
```

AST · строки 99–106

```
101 Инициализирует — : impl_(o.impl_) , pi_(o.pi_)
104 Если (pi_ == &o.impl_)
105   Записывает в pi_ значение &impl_
```

<a id="sym-1766879"></a>

## boost::urls::url_view_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 108 · prototype

```
url_view_base & boost::urls::url_view_base::operator =(url_view_base const &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1766880"></a>

## boost::urls::url_view_base::digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 130 · prototype

```
std::size_t boost::urls::url_view_base::digest(std::size_t salt=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766881"></a>

## boost::urls::url_view_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 159 · function

```
std::size_t boost::urls::url_view_base::max_size()
```

AST · строки 159–162

```
161 Возвращает BOOST_URL_MAX_SIZE
```

<a id="sym-1766882"></a>

## boost::urls::url_view_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 185 · function

```
std::size_t boost::urls::url_view_base::size() const
```

Возвращает результат pi_->offset с аргументами id_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает pi_->offset(id_end)
```

<a id="sym-1766883"></a>

## boost::urls::url_view_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 222 · function

```
bool boost::urls::url_view_base::empty() const
```

AST · строки 222–225

```
224 Возвращает pi_->offset(id_end) == 0
```

<a id="sym-1766884"></a>

## boost::urls::url_view_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 242 · function

```
char const * boost::urls::url_view_base::data() const
```

AST · строки 242–245

```
244 Возвращает pi_->cs_
```

<a id="sym-1766885"></a>

## boost::urls::url_view_base::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 266 · function

```
core::string_view boost::urls::url_view_base::buffer() const
```

AST · строки 266–270

```
268 Возвращает core::string_view( data(), size())
```

<a id="sym-1766886"></a>

## boost::urls::url_view_base::operator core::string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 282 · function

```
boost::urls::url_view_base::operator core::string_view() const
```

Возвращает результат buffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 282–285

```
284 Возвращает buffer()
```

<a id="sym-1766887"></a>

## boost::urls::url_view_base::persist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 325 · prototype

```
std::shared_ptr<url_view const> boost::urls::url_view_base::persist() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766888"></a>

## boost::urls::url_view_base::has_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 368 · prototype

```
bool boost::urls::url_view_base::has_scheme() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766889"></a>

## boost::urls::url_view_base::scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 405 · prototype

```
core::string_view boost::urls::url_view_base::scheme() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766890"></a>

## boost::urls::url_view_base::scheme_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 455 · prototype

```
urls::scheme boost::urls::url_view_base::scheme_id() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766891"></a>

## boost::urls::url_view_base::has_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 512 · function

```
bool boost::urls::url_view_base::has_authority() const
```

AST · строки 512–515

```
514 Возвращает pi_->len(id_user) > 0
```

<a id="sym-1766892"></a>

## boost::urls::url_view_base::authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 548 · prototype

```
authority_view boost::urls::url_view_base::authority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766893"></a>

## boost::urls::url_view_base::encoded_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 585 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_authority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766894"></a>

## boost::urls::url_view_base::has_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 631 · prototype

```
bool boost::urls::url_view_base::has_userinfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766895"></a>

## boost::urls::url_view_base::has_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 673 · prototype

```
bool boost::urls::url_view_base::has_password() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766896"></a>

## boost::urls::url_view_base::userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 733 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::userinfo(StringToken && token={}) const
```

Границы Ctags · строки 733–740

```
736 Объявляет — encoding_opts opt;
737 Записывает в opt.space_as_plus значение false
738 Возвращает encoded_userinfo().decode( opt, std::move(token))
```

<a id="sym-1766897"></a>

## boost::urls::url_view_base::encoded_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 784 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_userinfo() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 738](symbols-1767.md#sym-1766896)

<a id="sym-1766898"></a>

## boost::urls::url_view_base::user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 833 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::user(StringToken && token={}) const
```

Границы Ctags · строки 833–840

```
836 Объявляет — encoding_opts opt;
837 Записывает в opt.space_as_plus значение false
838 Возвращает encoded_user().decode( opt, std::move(token))
```

<a id="sym-1766899"></a>

## boost::urls::url_view_base::encoded_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 885 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_user() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 838](symbols-1767.md#sym-1766898)

<a id="sym-1766900"></a>

## boost::urls::url_view_base::password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 932 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::password(StringToken && token={}) const
```

Границы Ctags · строки 932–939

```
935 Объявляет — encoding_opts opt;
936 Записывает в opt.space_as_plus значение false
937 Возвращает encoded_password().decode( opt, std::move(token))
```

<a id="sym-1766901"></a>

## boost::urls::url_view_base::encoded_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 980 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_password() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 937](symbols-1767.md#sym-1766900)

<a id="sym-1766902"></a>

## boost::urls::url_view_base::host_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1020 · function

```
urls::host_type boost::urls::url_view_base::host_type() const
```

AST · строки 1020–1023

```
1022 Возвращает pi_->host_type_
```

<a id="sym-1766903"></a>

## boost::urls::url_view_base::host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1061 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::host(StringToken && token={}) const
```

Границы Ctags · строки 1061–1068

```
1064 Объявляет — encoding_opts opt;
1065 Записывает в opt.space_as_plus значение false
1066 Возвращает encoded_host().decode( opt, std::move(token))
```

<a id="sym-1766904"></a>

## boost::urls::url_view_base::encoded_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1104 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_host() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1066](symbols-1767.md#sym-1766903)

<a id="sym-1766905"></a>

## boost::urls::url_view_base::host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1159 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::host_address(StringToken && token={}) const
```

Границы Ctags · строки 1159–1166

```
1162 Объявляет — encoding_opts opt;
1163 Записывает в opt.space_as_plus значение false
1164 Возвращает encoded_host_address().decode( opt, std::move(token))
```

<a id="sym-1766906"></a>

## boost::urls::url_view_base::encoded_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1221 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_host_address() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1164](symbols-1767.md#sym-1766905)

<a id="sym-1766907"></a>

## boost::urls::url_view_base::host_ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1261 · prototype

```
ipv4_address boost::urls::url_view_base::host_ipv4_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766908"></a>

## boost::urls::url_view_base::host_ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1309 · prototype

```
ipv6_address boost::urls::url_view_base::host_ipv6_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766909"></a>

## boost::urls::url_view_base::host_ipvfuture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1342 · prototype

```
core::string_view boost::urls::url_view_base::host_ipvfuture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766910"></a>

## boost::urls::url_view_base::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1380 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::host_name(StringToken && token={}) const
```

Границы Ctags · строки 1380–1387

```
1383 Объявляет — encoding_opts opt;
1384 Записывает в opt.space_as_plus значение false
1385 Возвращает encoded_host_name().decode( opt, std::move(token))
```

<a id="sym-1766911"></a>

## boost::urls::url_view_base::encoded_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1425 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_host_name() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1385](symbols-1767.md#sym-1766910)

<a id="sym-1766912"></a>

## boost::urls::url_view_base::zone_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1465 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::zone_id(StringToken && token={}) const
```

Границы Ctags · строки 1465–1472

```
1468 Объявляет — encoding_opts opt;
1469 Записывает в opt.space_as_plus значение false
1470 Возвращает encoded_zone_id().decode( opt, std::move(token))
```

<a id="sym-1766913"></a>

## boost::urls::url_view_base::encoded_zone_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1510 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_zone_id() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1470](symbols-1767.md#sym-1766912)

<a id="sym-1766914"></a>

## boost::urls::url_view_base::has_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1552 · prototype

```
bool boost::urls::url_view_base::has_port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766915"></a>

## boost::urls::url_view_base::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1588 · prototype

```
core::string_view boost::urls::url_view_base::port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766916"></a>

## boost::urls::url_view_base::port_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1624 · prototype

```
std::uint16_t boost::urls::url_view_base::port_number() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766917"></a>

## boost::urls::url_view_base::is_path_absolute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1675 · function

```
bool boost::urls::url_view_base::is_path_absolute() const
```

AST · строки 1675–1680

```
1677 Возвращает pi_->len(id_path) > 0 && pi_->cs_[pi_->offset(id_path)] == '/'
```

<a id="sym-1766918"></a>

## boost::urls::url_view_base::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1729 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::path(StringToken && token={}) const
```

Границы Ctags · строки 1729–1736

```
1732 Объявляет — encoding_opts opt;
1733 Записывает в opt.space_as_plus значение false
1734 Возвращает encoded_path().decode( opt, std::move(token))
```

<a id="sym-1766919"></a>

## boost::urls::url_view_base::encoded_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1783 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_path() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1734](symbols-1767.md#sym-1766918)

<a id="sym-1766920"></a>

## boost::urls::url_view_base::segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1824 · prototype

```
segments_view boost::urls::url_view_base::segments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766921"></a>

## boost::urls::url_view_base::encoded_segments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1875 · prototype

```
segments_encoded_view boost::urls::url_view_base::encoded_segments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766922"></a>

## boost::urls::url_view_base::has_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1921 · prototype

```
bool boost::urls::url_view_base::has_query() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766923"></a>

## boost::urls::url_view_base::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 1971 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::query(StringToken && token={}) const
```

Границы Ctags · строки 1971–1981

```
1977 Объявляет — encoding_opts opt;
1978 Записывает в opt.space_as_plus значение false
1979 Возвращает encoded_query().decode( opt, std::move(token))
```

<a id="sym-1766924"></a>

## boost::urls::url_view_base::encoded_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2023 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_query() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1979](symbols-1767.md#sym-1766923)

<a id="sym-1766925"></a>

## boost::urls::url_view_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2067 · prototype

```
params_view boost::urls::url_view_base::params() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766926"></a>

## boost::urls::url_view_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2070 · prototype

```
params_view boost::urls::url_view_base::params(encoding_opts opt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766927"></a>

## boost::urls::url_view_base::encoded_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2113 · prototype

```
params_encoded_view boost::urls::url_view_base::encoded_params() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766928"></a>

## boost::urls::url_view_base::has_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2156 · prototype

```
bool boost::urls::url_view_base::has_fragment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766929"></a>

## boost::urls::url_view_base::fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2217 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::url_view_base::fragment(StringToken && token={}) const
```

Границы Ctags · строки 2217–2224

```
2220 Объявляет — encoding_opts opt;
2221 Записывает в opt.space_as_plus значение false
2222 Возвращает encoded_fragment().decode( opt, std::move(token))
```

<a id="sym-1766930"></a>

## boost::urls::url_view_base::encoded_fragment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2263 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_fragment() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2222](symbols-1767.md#sym-1766929)

<a id="sym-1766931"></a>

## boost::urls::url_view_base::encoded_host_and_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2308 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_host_and_port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766932"></a>

## boost::urls::url_view_base::encoded_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2338 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_origin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766933"></a>

## boost::urls::url_view_base::encoded_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2370 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_resource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766934"></a>

## boost::urls::url_view_base::encoded_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2402 · prototype

```
pct_string_view boost::urls::url_view_base::encoded_target() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766935"></a>

## boost::urls::url_view_base::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2429 · prototype

```
int boost::urls::url_view_base::compare(url_view_base const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766936"></a>

## boost::urls::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2468 · function

```
bool boost::urls::operator ==(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2468–2473

```
2472 Возвращает u0.compare(u1) == 0
```

<a id="sym-1766937"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2512 · function

```
bool boost::urls::operator !=(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2512–2517

```
2516 Возвращает ! (u0 == u1)
```

<a id="sym-1766938"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2556 · function

```
bool boost::urls::operator <(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2556–2561

```
2560 Возвращает u0.compare(u1) < 0
```

<a id="sym-1766939"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2600 · function

```
bool boost::urls::operator <=(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2600–2605

```
2604 Возвращает u0.compare(u1) <= 0
```

<a id="sym-1766940"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2644 · function

```
bool boost::urls::operator >(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2644–2649

```
2648 Возвращает u0.compare(u1) > 0
```

<a id="sym-1766941"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2688 · function

```
bool boost::urls::operator >=(url_view_base const & u0,url_view_base const & u1)
```

AST · строки 2688–2693

```
2692 Возвращает u0.compare(u1) >= 0
```

<a id="sym-1766942"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2729 · function

```
std::ostream & boost::urls::operator <<(std::ostream & os,url_view_base const & u)
```

AST · строки 2729–2734

```
2733 Возвращает os << u.buffer()
```

<a id="sym-1766943"></a>

## boost::urls::url_view_base::segments_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2744 · prototype

```
int boost::urls::url_view_base::segments_compare(segments_encoded_view seg0,segments_encoded_view seg1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766944"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/url_view_base.hpp, строка 2784 · prototype

```
std::ostream & boost::urls::operator <<(std::ostream & os,url_view_base const & u)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766942)

<a id="sym-1766945"></a>

## boost::base_from_member::base_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/base_from_member.hpp, строка 136 · function

```
BOOST_CONSTEXPR boost::base_from_member::base_from_member(T &&...x)
```

Границы Ctags · строки 136–140

```
140 Пустое тело функции.
```

<a id="sym-1766946"></a>

## boost::base_from_member::base_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/base_from_member.hpp, строка 142 · function

```
boost::base_from_member::base_from_member()
```

AST · строки 142–144

```
143 Инициализирует — : member()
144 Пустое тело функции.
```

<a id="sym-1766947"></a>

## boost::base_from_member::base_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/base_from_member.hpp, строка 146 · function

```
boost::base_from_member::base_from_member(T0 x0)
```

AST · строки 146–146

```
146 Инициализирует — : member( x0 )
146 Пустое тело функции.
```

<a id="sym-1766948"></a>

## boost::base_from_member::base_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/base_from_member.hpp, строка 159 · function

```
BOOST_CONSTEXPR boost::base_from_member::base_from_member(MemberType & x)
```

AST · строки 159–162

```
161 Инициализирует — : member( x )
162 Пустое тело функции.
```

<a id="sym-1766949"></a>

## boost::equal_pointees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/compare_pointees.hpp, строка 30 · function

```
bool boost::equal_pointees(OptionalPointee const & x,OptionalPointee const & y)
```

AST · строки 30–33

```
32 Возвращает (!x) != (!y) ? false : ( !x ? true : (*x) == (*y) )
```

<a id="sym-1766950"></a>

## boost::equal_pointees_t::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/compare_pointees.hpp, строка 42 · function

```
bool boost::equal_pointees_t::operator () (OptionalPointee const & x,OptionalPointee const & y) const
```

Возвращает результат equal_pointees с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–43

```
43 Возвращает equal_pointees(x,y)
```

<a id="sym-1766951"></a>

## boost::less_pointees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/compare_pointees.hpp, строка 57 · function

```
bool boost::less_pointees(OptionalPointee const & x,OptionalPointee const & y)
```

AST · строки 57–60

```
59 Возвращает !y ? false : ( !x ? true : (*x) < (*y) )
```

<a id="sym-1766952"></a>

## boost::less_pointees_t::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/compare_pointees.hpp, строка 69 · function

```
bool boost::less_pointees_t::operator () (OptionalPointee const & x,OptionalPointee const & y) const
```

Возвращает результат less_pointees с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает less_pointees(x,y)
```

<a id="sym-1766953"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 75 · prototype

```
meta:struct detail::BOOST_PP_CAT(result_of_callable_fun_2_,BOOST_PP_ITERATION ())
```

[Разбор связанной реализации](symbols-1767.md#sym-1766954)

<a id="sym-1766954"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 78 · function

```
meta:struct detail::BOOST_PP_CAT(result_of_callable_fun_2_,BOOST_PP_ITERATION ())
```

Границы Ctags · строки 78–82

```
79 Объявляет — R operator()(BOOST_PP_ENUM_PARAMS(BOOST_PP_ITERATION(), T)) const;
80 Операция — typedef result_of_private_type const &(*pfn_t)(...);
81 Объявляет — operator pfn_t() const volatile;
```

<a id="sym-1766955"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 85 · function

```
meta:struct detail::BOOST_PP_CAT(result_of_callable_fun_,BOOST_PP_ITERATION ())
```

Границы Ctags · строки 85–87

```
87 Пустое тело функции.
```

<a id="sym-1766956"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 90 · function

```
meta:struct detail::BOOST_PP_CAT(result_of_callable_fun_,BOOST_PP_ITERATION ())
```

Границы Ctags · строки 90–92

```
92 Пустое тело функции.
```

<a id="sym-1766957"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 95 · function

```
meta:struct detail::BOOST_PP_CAT(result_of_select_call_wrapper_type_,BOOST_PP_ITERATION ())
```

Границы Ctags · строки 95–101

```
101 Пустое тело функции.
```

<a id="sym-1766958"></a>

## detail::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_iterate.hpp, строка 104 · function

```
meta:struct detail::BOOST_PP_CAT(result_of_is_callable_,BOOST_PP_ITERATION ())
```

Границы Ctags с фрагментами · строки 104–112

```
105 Операция — typedef typename BOOST_PP_CAT(result_of_select_call_wrapper_type_, BOOST_PP_ITERATION())<F>::type wrapper_t;
106 Объявляет — static const bool value = ( sizeof(result_of_no_type) == sizeof(detail::result_of_is_private_type( (boost::declval<wrapper_t>()(BOOST_PP_ENUM_BINARY_PARAMS(BOOST_PP_ITERATION(), boost::declval<T, >() BOOST_PP_INTERCEPT)), result_of_weird_type()) )) );
111 Операция — typedef integral_constant<bool, value> type;
```

<a id="sym-1766959"></a>

## detail::result_of_callable_fun_2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_variadic.hpp, строка 71 · prototype

```
R detail::result_of_callable_fun_2::operator ()(Args...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766960"></a>

## detail::result_of_callable_fun_2::operator pfn_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/detail/result_of_variadic.hpp, строка 73 · prototype

```
detail::result_of_callable_fun_2::operator pfn_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766961"></a>

## boost::detail::result_of_has_result_type_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 85 · prototype

```
result_of_yes_type boost::detail::result_of_has_result_type_impl::f(result_of_has_type<typename U::result_type> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766962"></a>

## boost::detail::result_of_has_result_type_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 86 · prototype

```
result_of_no_type boost::detail::result_of_has_result_type_impl::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766963"></a>

## boost::detail::result_of_has_result_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 102 · prototype

```
result_of_yes_type boost::detail::result_of_has_result_impl::f(result_of_has_template<U::template result> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766964"></a>

## boost::detail::result_of_has_result_impl::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 103 · prototype

```
result_of_no_type boost::detail::result_of_has_result_impl::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766965"></a>

## boost::detail::result_of_is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 134 · prototype

```
result_of_no_type boost::detail::result_of_is_private_type(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766966"></a>

## boost::detail::result_of_is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 135 · prototype

```
result_of_yes_type boost::detail::result_of_is_private_type(result_of_private_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766967"></a>

## boost::detail::result_of_callable_class::result_of_callable_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 143 · prototype

```
boost::detail::result_of_callable_class::result_of_callable_class()
```

Реализация для этой записи пока не установлена.

<a id="sym-1766968"></a>

## boost::detail::result_of_callable_class::operator pfn_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/result_of.hpp, строка 145 · prototype

```
boost::detail::result_of_callable_class::operator pfn_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1766969"></a>

## boost::detail::string_ref_traits_eq::string_ref_traits_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 44 · function

```
boost::detail::string_ref_traits_eq::string_ref_traits_eq(charT ch)
```

AST · строки 44–44

```
44 Инициализирует — : ch_(ch)
44 Пустое тело функции.
```

<a id="sym-1766970"></a>

## boost::detail::string_ref_traits_eq::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 45 · function

```
bool boost::detail::string_ref_traits_eq::operator () (charT val) const
```

AST · строки 45–45

```
45 Возвращает traits::eq ( ch_, val )
```

<a id="sym-1766971"></a>

## boost::basic_string_ref::basic_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 67 · function

```
BOOST_CONSTEXPR boost::basic_string_ref::basic_string_ref()
```

Границы Ctags · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1766972"></a>

## boost::basic_string_ref::basic_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 72 · prototype

```
BOOST_CONSTEXPR boost::basic_string_ref::basic_string_ref(const basic_string_ref & rhs)
```

Комментарий исходника

```
by defaulting these functions, basic_string_ref becomes
trivially copy/move constructible.
```

<a id="sym-1766973"></a>

## boost::basic_string_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 79 · prototype

```
basic_string_ref & boost::basic_string_ref::operator =(const basic_string_ref & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1766974"></a>

## boost::basic_string_ref::basic_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 90 · function

```
boost::basic_string_ref::basic_string_ref(const charT * str)
```

AST · строки 90–91

```
91 Инициализирует — : ptr_(str), len_(traits::length(str))
91 Пустое тело функции.
```

<a id="sym-1766975"></a>

## boost::basic_string_ref::basic_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 94 · function

```
boost::basic_string_ref::basic_string_ref(const std::basic_string<charT,traits,Allocator> & str)
```

AST · строки 94–95

```
95 Инициализирует — : ptr_(str.data()), len_(str.length())
95 Пустое тело функции.
```

<a id="sym-1766976"></a>

## boost::basic_string_ref::basic_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 104 · function

```
BOOST_CONSTEXPR boost::basic_string_ref::basic_string_ref(const charT * str,size_type len)
```

Границы Ctags · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-1766977"></a>

## boost::basic_string_ref::operator std::basic_string<charT,traits,Allocator>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 109 · function

```
boost::basic_string_ref::operator std::basic_string<charT,traits,Allocator>() const
```

Границы Ctags · строки 109–111

```
110 Возвращает std::basic_string<charT, traits, Allocator> ( begin(), end())
```

<a id="sym-1766978"></a>

## boost::basic_string_ref::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 114 · function

```
std::basic_string<charT,traits> boost::basic_string_ref::to_string() const
```

AST · строки 114–116

```
115 Возвращает std::basic_string<charT, traits> ( begin(), end())
```

<a id="sym-1766979"></a>

## boost::basic_string_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 119 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_ref::begin() const
```

AST · строки 119–119

```
119 Возвращает ptr_
```

<a id="sym-1766980"></a>

## boost::basic_string_ref::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 120 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_ref::cbegin() const
```

AST · строки 120–120

```
120 Возвращает ptr_
```

<a id="sym-1766981"></a>

## boost::basic_string_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 121 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_ref::end() const
```

AST · строки 121–121

```
121 Возвращает ptr_ + len_
```

<a id="sym-1766982"></a>

## boost::basic_string_ref::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 122 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_ref::cend() const
```

AST · строки 122–122

```
122 Возвращает ptr_ + len_
```

<a id="sym-1766983"></a>

## boost::basic_string_ref::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 123 · function

```
const_reverse_iterator boost::basic_string_ref::rbegin() const
```

AST · строки 123–123

```
123 Возвращает const_reverse_iterator (end())
```

<a id="sym-1766984"></a>

## boost::basic_string_ref::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 124 · function

```
const_reverse_iterator boost::basic_string_ref::crbegin() const
```

AST · строки 124–124

```
124 Возвращает const_reverse_iterator (end())
```

<a id="sym-1766985"></a>

## boost::basic_string_ref::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 125 · function

```
const_reverse_iterator boost::basic_string_ref::rend() const
```

AST · строки 125–125

```
125 Возвращает const_reverse_iterator (begin())
```

<a id="sym-1766986"></a>

## boost::basic_string_ref::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 126 · function

```
const_reverse_iterator boost::basic_string_ref::crend() const
```

AST · строки 126–126

```
126 Возвращает const_reverse_iterator (begin())
```

<a id="sym-1766987"></a>

## boost::basic_string_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 129 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_ref::size() const
```

AST · строки 129–129

```
129 Возвращает len_
```

<a id="sym-1766988"></a>

## boost::basic_string_ref::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 130 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_ref::length() const
```

AST · строки 130–130

```
130 Возвращает len_
```

<a id="sym-1766989"></a>

## boost::basic_string_ref::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 131 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_ref::max_size() const
```

AST · строки 131–131

```
131 Возвращает ~static_cast<size_type>(0) / (sizeof(value_type) * 2u)
```

<a id="sym-1766990"></a>

## boost::basic_string_ref::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 132 · function

```
BOOST_CONSTEXPR bool boost::basic_string_ref::empty() const
```

Результат определяет оператор == для левого операнда len_ и правого операнда 0.

AST · строки 132–132

```
132 Возвращает len_ == 0
```

<a id="sym-1766991"></a>

## boost::basic_string_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 135 · function

```
BOOST_CONSTEXPR const charT & boost::basic_string_ref::operator [](size_type pos) const
```

Возвращает результат индексирования ptr_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа ptr_.

Границы Ctags · строки 135–135

```
135 Возвращает ptr_[pos]
```

<a id="sym-1766992"></a>

## boost::basic_string_ref::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 137 · function

```
const charT & boost::basic_string_ref::at(size_type pos) const
```

Границы Ctags · строки 137–141

```
138 Если ( pos >= len_ )
139   Вызывает BOOST_THROW_EXCEPTION( std::out_of_range ( "boost::string_ref::at" ) )
140 Возвращает ptr_[pos]
```

<a id="sym-1766993"></a>

## boost::basic_string_ref::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 143 · function

```
BOOST_CONSTEXPR const charT & boost::basic_string_ref::front() const
```

Возвращает результат индексирования ptr_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ptr_.

Границы Ctags · строки 143–143

```
143 Возвращает ptr_[0]
```

<a id="sym-1766994"></a>

## boost::basic_string_ref::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 144 · function

```
BOOST_CONSTEXPR const charT & boost::basic_string_ref::back() const
```

Границы Ctags · строки 144–144

```
144 Возвращает ptr_[len_-1]
```

<a id="sym-1766995"></a>

## boost::basic_string_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 145 · function

```
BOOST_CONSTEXPR const charT * boost::basic_string_ref::data() const
```

AST · строки 145–145

```
145 Возвращает ptr_
```

<a id="sym-1766996"></a>

## boost::basic_string_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 148 · function

```
void boost::basic_string_ref::clear()
```

Выполняет присваивание len_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в len_ значение 0
```

<a id="sym-1766997"></a>

## boost::basic_string_ref::remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 149 · function

```
void boost::basic_string_ref::remove_prefix(size_type n)
```

AST · строки 149–154

```
150 Если ( n > len_ )
151   Записывает в n значение len_
152 Обновляет ptr_ операцией += с n
153 Обновляет len_ операцией -= с n
```

<a id="sym-1766998"></a>

## boost::basic_string_ref::remove_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 156 · function

```
void boost::basic_string_ref::remove_suffix(size_type n)
```

AST · строки 156–160

```
157 Если ( n > len_ )
158   Записывает в n значение len_
159 Обновляет len_ операцией -= с n
```

<a id="sym-1766999"></a>

## boost::basic_string_ref::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 164 · function

```
basic_string_ref boost::basic_string_ref::substr() const
```

AST · строки 164–166

```
165 Возвращает basic_string_ref(data(), size())
```

<a id="sym-1767000"></a>

## boost::basic_string_ref::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 168 · function

```
basic_string_ref boost::basic_string_ref::substr(size_type pos,size_type n=npos) const
```

AST · строки 168–172

```
169 Если ( pos > size())
170   Вызывает BOOST_THROW_EXCEPTION( std::out_of_range ( "string_ref::substr" ) )
171 Возвращает basic_string_ref(data() + pos, (std::min)(size() - pos, n))
```

