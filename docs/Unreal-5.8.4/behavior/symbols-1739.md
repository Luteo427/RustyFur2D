# Записи 1738001–1739000

[По модулям](README.md) · [Предыдущий том](symbols-1738.md) · [Следующий том](symbols-1740.md)

<a id="sym-1738001"></a>

## boost::random::detail::xoshiro_base::sseq_seed_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 66 · function

```
void boost::random::detail::xoshiro_base::sseq_seed_32(Sseq & seq)
```

AST · строки 66–69

```
68 Вызывает seq.generate(state_.begin(), state_.end())
```

<a id="sym-1738002"></a>

## boost::random::detail::xoshiro_base::jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 71 · function

```
void boost::random::detail::xoshiro_base::jump_impl(const std::integral_constant<std::uint64_t,4> &)
```

AST · строки 71–100

```
73 Объявляет — constexpr std::array<std::uint64_t, 4U> jump = {{ UINT64_C(0x180ec6d33cfd0aba), UINT64_C(0xd5a61266f0c9392c), UINT64_C(0xa9582618e03fc9aa), UINT64_C(0x39abdc4529b1661c) }};
76 Объявляет — std::uint64_t s0 = 0;
77 Объявляет — std::uint64_t s1 = 0;
78 Объявляет — std::uint64_t s2 = 0;
79 Объявляет — std::uint64_t s3 = 0;
81 Цикл — for (std::uint64_t i = 0; i < jump.size(); i++)
83   Цикл — for (std::size_t b = 0; b < 64U; b++)
85     Если (jump[i] & UINT64_C(1) << b)
86       Обновляет s0 операцией ^= с state_[0]
87       Обновляет s1 операцией ^= с state_[1]
88       Обновляет s2 операцией ^= с state_[2]
89       Обновляет s3 операцией ^= с state_[3]
92     Вызывает next()
96 Записывает в state_[0] значение s0
97 Записывает в state_[1] значение s1
98 Записывает в state_[2] значение s2
99 Записывает в state_[3] значение s3
```

<a id="sym-1738003"></a>

## boost::random::detail::xoshiro_base::jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 102 · function

```
void boost::random::detail::xoshiro_base::jump_impl(const std::integral_constant<std::uint64_t,8> &)
```

AST · строки 102–128

```
104 Объявляет — constexpr std::array<std::uint64_t, 8U> jump = {{ UINT64_C(0x33ed89b6e7a353f9), UINT64_C(0x760083d7955323be), UINT64_C(0x2837f2fbb5f22fae), UINT64_C(0x4b8c5674d309511c), UINT64_C(0xb11ac47a7ba28c25), UINT64_C(0xf1be7667092bcc1c), UINT64_C(0x53851efdb6df0aaf), UINT64_C(0x1ebbc8b23eaf25db) }};
109 Объявляет — std::array<std::uint64_t, 8U> t = {{ 0, 0, 0, 0, 0, 0, 0, 0 }};
111 Цикл — for (std::size_t i = 0; i < jump.size(); ++i)
113   Цикл — for (std::size_t b = 0; b < 64U; ++b)
115     Если (jump[i] & UINT64_C(1) << b)
117       Цикл — for (std::size_t w = 0; w < state_.size(); ++w)
119         Обновляет t[w] операцией ^= с state_[w]
123     Вызывает next()
127 Записывает в state_ значение t
```

<a id="sym-1738004"></a>

## boost::random::detail::xoshiro_base::long_jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 130 · function

```
void boost::random::detail::xoshiro_base::long_jump_impl(const std::integral_constant<std::uint64_t,4> &)
```

AST · строки 130–160

```
132 Объявляет — constexpr std::array<std::uint64_t, 4> long_jump = {{ UINT64_C(0x76e15d3efefdcbbf), UINT64_C(0xc5004e441c522fb3), UINT64_C(0x77710069854ee241), UINT64_C(0x39109bb02acbe635) }};
135 Объявляет — std::uint64_t s0 = 0;
136 Объявляет — std::uint64_t s1 = 0;
137 Объявляет — std::uint64_t s2 = 0;
138 Объявляет — std::uint64_t s3 = 0;
140 Цикл — for (std::size_t i = 0; i < long_jump.size(); i++)
142   Цикл — for (std::size_t b = 0; b < 64; b++)
144     Если (long_jump[i] & UINT64_C(1) << b)
146       Обновляет s0 операцией ^= с state_[0]
147       Обновляет s1 операцией ^= с state_[1]
148       Обновляет s2 операцией ^= с state_[2]
149       Обновляет s3 операцией ^= с state_[3]
152     Вызывает next()
156 Записывает в state_[0] значение s0
157 Записывает в state_[1] значение s1
158 Записывает в state_[2] значение s2
159 Записывает в state_[3] значение s3
```

<a id="sym-1738005"></a>

## boost::random::detail::xoshiro_base::long_jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 162 · function

```
void boost::random::detail::xoshiro_base::long_jump_impl(const std::integral_constant<std::uint64_t,8> &)
```

AST · строки 162–188

```
164 Объявляет — constexpr std::array<std::uint64_t, 8U> long_jump = {{ UINT64_C(0x11467fef8f921d28), UINT64_C(0xa2a819f2e79c8ea8), UINT64_C(0xa8299fc284b3959a), UINT64_C(0xb4d347340ca63ee1), UINT64_C(0x1cb0940bedbff6ce), UINT64_C(0xd956c5c4fa1f8e17), UINT64_C(0x915e38fd4eda93bc), UINT64_C(0x5b3ccdfa5d7daca5) }};
169 Объявляет — std::array<std::uint64_t, 8U> t = {{ 0, 0, 0, 0, 0, 0, 0, 0 }};
171 Цикл — for (std::size_t i = 0; i < long_jump.size(); ++i)
173   Цикл — for (std::size_t b = 0; b < 64U; ++b)
175     Если (long_jump[i] & UINT64_C(1) << b)
177       Цикл — for (std::size_t w = 0; w < state_.size(); ++w)
179         Обновляет t[w] операцией ^= с state_[w]
183     Вызывает next()
187 Записывает в state_ значение t
```

<a id="sym-1738006"></a>

## boost::random::detail::xoshiro_base::jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 190 · function

```
void boost::random::detail::xoshiro_base::jump_impl(const std::integral_constant<std::uint32_t,4> &)
```

AST · строки 190–220

```
192 Объявляет — constexpr std::array<std::uint32_t, 4> jump = {{ UINT32_C(0x8764000b), UINT32_C(0xf542d2d3), UINT32_C(0x6fa035c3), UINT32_C(0x77f2db5b) }};
195 Объявляет — std::uint32_t s0 = 0;
196 Объявляет — std::uint32_t s1 = 0;
197 Объявляет — std::uint32_t s2 = 0;
198 Объявляет — std::uint32_t s3 = 0;
200 Цикл — for (std::size_t i = 0; i < jump.size(); i++)
202   Цикл — for (std::size_t b = 0; b < 32U; b++)
204     Если (jump[i] & UINT32_C(1) << b)
206       Обновляет s0 операцией ^= с state_[0]
207       Обновляет s1 операцией ^= с state_[1]
208       Обновляет s2 операцией ^= с state_[2]
209       Обновляет s3 операцией ^= с state_[3]
212     Вызывает next()
216 Записывает в state_[0] значение s0
217 Записывает в state_[1] значение s1
218 Записывает в state_[2] значение s2
219 Записывает в state_[3] значение s3
```

<a id="sym-1738007"></a>

## boost::random::detail::xoshiro_base::long_jump_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 222 · function

```
void boost::random::detail::xoshiro_base::long_jump_impl(const std::integral_constant<std::uint32_t,4> &)
```

AST · строки 222–252

```
224 Объявляет — constexpr std::array<std::uint32_t, 4> jump = {{ UINT32_C(0xb523952e), UINT32_C(0x0b6f099f), UINT32_C(0xccf5a0ef), UINT32_C(0x1c580662) }};
227 Объявляет — std::uint32_t s0 = 0;
228 Объявляет — std::uint32_t s1 = 0;
229 Объявляет — std::uint32_t s2 = 0;
230 Объявляет — std::uint32_t s3 = 0;
232 Цикл — for (std::size_t i = 0; i < jump.size(); i++)
234   Цикл — for (std::size_t b = 0; b < 32; b++)
236     Если (jump[i] & UINT32_C(1) << b)
238       Обновляет s0 операцией ^= с state_[0]
239       Обновляет s1 операцией ^= с state_[1]
240       Обновляет s2 операцией ^= с state_[2]
241       Обновляет s3 операцией ^= с state_[3]
244     Вызывает next()
248 Записывает в state_[0] значение s0
249 Записывает в state_[1] значение s1
250 Записывает в state_[2] значение s2
251 Записывает в state_[3] значение s3
```

<a id="sym-1738008"></a>

## boost::random::detail::xoshiro_base::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 262 · function

```
void boost::random::detail::xoshiro_base::seed()
```

AST · строки 262–269

```
264 Объявляет — splitmix64 gen;
265 Перебор — for (auto& i : state_)
267   Записывает в i значение static_cast<seed_type>(gen())
```

<a id="sym-1738009"></a>

## boost::random::detail::xoshiro_base::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 272 · function

```
void boost::random::detail::xoshiro_base::seed(const seed_type value)
```

AST · строки 272–279

```
274 Объявляет — splitmix64 gen(value);
275 Перебор — for (auto& i : state_)
277   Записывает в i значение static_cast<seed_type>(gen())
```

<a id="sym-1738010"></a>

## boost::random::detail::xoshiro_base::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 285 · function

```
void boost::random::detail::xoshiro_base::seed(Sseq & seq)
```

AST с фрагментами · строки 285–295

```
287 Вложенное определение — BOOST_IF_CONSTEXPR (std::is_same<BlockType, std::uint64_t>::value)
291 Операция — else { sseq_seed_32(seq); }
```

<a id="sym-1738011"></a>

## boost::random::detail::xoshiro_base::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 299 · function

```
void boost::random::detail::xoshiro_base::seed(FIter first,FIter last)
```

AST · строки 299–314

```
301 Операция — static_assert(std::is_integral<typename std::iterator_traits<FIter>::value_type>::value, "Value type must be a built-in integer type" );
304 Объявляет — std::size_t offset = 0;
305 Цикл с условием — while (first != last && offset < state_.size())
307   Записывает в state_[offset++] значение static_cast<seed_type>(*first++)
310 Если (offset != state_.size())
312   Вызывает boost::throw_exception(std::invalid_argument("Not enough elements in call to seed."))
```

<a id="sym-1738012"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 319 · function

```
boost::random::detail::xoshiro_base::xoshiro_base()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 319–319

```
319 Вызывает seed()
```

<a id="sym-1738013"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 322 · function

```
boost::random::detail::xoshiro_base::xoshiro_base(const seed_type value)
```

Передаёт управление seed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает seed(value)
```

<a id="sym-1738014"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 328 · function

```
boost::random::detail::xoshiro_base::xoshiro_base(FIter & first,FIter last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 328–328

```
328 Вызывает seed(first, last)
```

<a id="sym-1738015"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 339 · function

```
boost::random::detail::xoshiro_base::xoshiro_base(Sseq & seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает seed(seq)
```

<a id="sym-1738016"></a>

## boost::random::detail::xoshiro_base::~xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 345 · prototype

```
boost::random::detail::xoshiro_base::~xoshiro_base()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1738017"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 346 · function

```
boost::random::detail::xoshiro_base::xoshiro_base(const xoshiro_base & other)
```

AST · строки 346–346

```
346 Записывает в state_ значение other.state()
```

<a id="sym-1738018"></a>

## boost::random::detail::xoshiro_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 347 · function

```
xoshiro_base & boost::random::detail::xoshiro_base::operator =(const xoshiro_base & other)
```

Границы Ctags · строки 347–347

```
347 Записывает в state_ значение other.state()
347 Возвращает *this
```

<a id="sym-1738019"></a>

## boost::random::detail::xoshiro_base::xoshiro_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 348 · function

```
boost::random::detail::xoshiro_base::xoshiro_base(xoshiro_base && other)
```

AST · строки 348–348

```
348 Записывает в state_ значение other.state()
```

<a id="sym-1738020"></a>

## boost::random::detail::xoshiro_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 349 · function

```
xoshiro_base & boost::random::detail::xoshiro_base::operator =(xoshiro_base && other)
```

Границы Ctags · строки 349–349

```
349 Записывает в state_ значение other.state()
349 Возвращает *this
```

<a id="sym-1738021"></a>

## boost::random::detail::xoshiro_base::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 351 · function

```
result_type boost::random::detail::xoshiro_base::next()
```

AST · строки 351–354

```
353 Возвращает static_cast<Derived*>(this)->next()
```

<a id="sym-1738022"></a>

## boost::random::detail::xoshiro_base::jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 359 · function

```
void boost::random::detail::xoshiro_base::jump()
```

AST · строки 359–362

```
361 Вызывает jump_impl(xoshiro_type())
```

<a id="sym-1738023"></a>

## boost::random::detail::xoshiro_base::long_jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 368 · function

```
void boost::random::detail::xoshiro_base::long_jump()
```

AST · строки 368–371

```
370 Вызывает long_jump_impl(xoshiro_type())
```

<a id="sym-1738024"></a>

## boost::random::detail::xoshiro_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 374 · function

```
result_type boost::random::detail::xoshiro_base::operator ()()
```

Возвращает результат next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает next()
```

<a id="sym-1738025"></a>

## boost::random::detail::xoshiro_base::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 380 · function

```
void boost::random::detail::xoshiro_base::discard(const std::uint64_t z)
```

AST · строки 380–386

```
382 Цикл — for (std::uint64_t i {}; i < z; ++i)
384   Вызывает next()
```

<a id="sym-1738026"></a>

## boost::random::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 392 · function

```
bool boost::random::detail::operator ==(const xoshiro_base & lhs,const xoshiro_base & rhs)
```

Результат определяет оператор == для левого операнда lhs.state_ и правого операнда rhs.state_.

AST · строки 392–395

```
394 Возвращает lhs.state_ == rhs.state_
```

<a id="sym-1738027"></a>

## boost::random::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 401 · function

```
bool boost::random::detail::operator !=(const xoshiro_base & lhs,const xoshiro_base & rhs)
```

Результат определяет оператор != для левого операнда lhs.state_ и правого операнда rhs.state_.

AST · строки 401–404

```
403 Возвращает lhs.state_ != rhs.state_
```

<a id="sym-1738028"></a>

## boost::random::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 408 · function

```
std::basic_ostream<CharT,Traits> & boost::random::detail::operator <<(std::basic_ostream<CharT,Traits> & ost,const xoshiro_base & e)
```

AST · строки 408–417

```
411 Цикл — for (std::size_t i {}; i < e.state_.size(); ++i)
413   Операция — ost << e.state_[i] << ' '
416 Возвращает ost
```

<a id="sym-1738029"></a>

## boost::random::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 421 · function

```
std::basic_istream<CharT,Traits> & boost::random::detail::operator >>(std::basic_istream<CharT,Traits> & ist,xoshiro_base & e)
```

AST · строки 421–430

```
424 Цикл — for (std::size_t i {}; i < e.state_.size(); ++i)
426   Операция — ist >> e.state_[i] >> std::ws
429 Возвращает ist
```

<a id="sym-1738030"></a>

## boost::random::detail::xoshiro_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 434 · function

```
void boost::random::detail::xoshiro_base::generate(FIter first,FIter last)
```

AST · строки 434–442

```
436 Операция — using iter_type = typename std::iterator_traits<FIter>::value_type;
438 Цикл с условием — while (first != last)
440   Записывает в *first++ значение static_cast<iter_type>(next())
```

<a id="sym-1738031"></a>

## boost::random::detail::xoshiro_base::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 448 · function

```
boost::random::detail::xoshiro_base::result_type(max)
```

AST · строки 448–451

```
450 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-1738032"></a>

## boost::random::detail::xoshiro_base::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 457 · function

```
boost::random::detail::xoshiro_base::result_type(min)
```

AST · строки 457–460

```
459 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-1738033"></a>

## boost::random::detail::xoshiro_base::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/detail/xoshiro_base.hpp, строка 462 · function

```
std::array<BlockType,N> boost::random::detail::xoshiro_base::state() const
```

AST · строки 462–465

```
464 Возвращает state_
```

<a id="sym-1738034"></a>

## boost::random::discard_block_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 51 · prototype

```
boost::random::discard_block_engine::BOOST_STATIC_CONSTANT(std::size_t,block_size=p)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738035"></a>

## boost::random::discard_block_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 52 · prototype

```
boost::random::discard_block_engine::BOOST_STATIC_CONSTANT(std::size_t,used_block=r)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738036"></a>

## boost::random::discard_block_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 54 · prototype

```
boost::random::discard_block_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738037"></a>

## boost::random::discard_block_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 55 · prototype

```
boost::random::discard_block_engine::BOOST_STATIC_CONSTANT(std::size_t,total_block=p)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738038"></a>

## boost::random::discard_block_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 56 · prototype

```
boost::random::discard_block_engine::BOOST_STATIC_CONSTANT(std::size_t,returned_block=r)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738039"></a>

## boost::random::discard_block_engine::discard_block_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 61 · function

```
boost::random::discard_block_engine::discard_block_engine()
```

AST · строки 61–61

```
61 Инициализирует — : _rng(), _n(0)
61 Пустое тело функции.
```

<a id="sym-1738040"></a>

## boost::random::discard_block_engine::discard_block_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 63 · function

```
boost::random::discard_block_engine::discard_block_engine(const base_type & rng)
```

AST · строки 63–63

```
63 Инициализирует — : _rng(rng), _n(0)
63 Пустое тело функции.
```

<a id="sym-1738041"></a>

## boost::random::discard_block_engine::discard_block_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 67 · function

```
boost::random::discard_block_engine::discard_block_engine(base_type && rng)
```

AST · строки 67–67

```
67 Инициализирует — : _rng(rng), _n(0)
67 Пустое тело функции.
```

<a id="sym-1738042"></a>

## boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 74 · function

```
boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(discard_block_engine,seed_type,value)
```

AST · строки 74–76

```
76 Вызывает _rng.seed(value)
76 Записывает в _n значение 0
```

<a id="sym-1738043"></a>

## boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 82 · function

```
boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(discard_block_engine,SeedSeq,seq)
```

AST · строки 82–83

```
83 Вызывает _rng.seed(seq)
83 Записывает в _n значение 0
```

<a id="sym-1738044"></a>

## boost::random::discard_block_engine::discard_block_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 89 · function

```
boost::random::discard_block_engine::discard_block_engine(It & first,It last)
```

AST · строки 89–90

```
90 Инициализирует — : _rng(first, last), _n(0)
90 Пустое тело функции.
```

<a id="sym-1738045"></a>

## boost::random::discard_block_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 93 · function

```
void boost::random::discard_block_engine::seed()
```

AST · строки 93–93

```
93 Вызывает _rng.seed()
93 Записывает в _n значение 0
```

<a id="sym-1738046"></a>

## boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 95 · function

```
boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(discard_block_engine,seed_type,s)
```

AST · строки 95–96

```
96 Вызывает _rng.seed(s)
96 Записывает в _n значение 0
```

<a id="sym-1738047"></a>

## boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 98 · function

```
boost::random::discard_block_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(discard_block_engine,SeedSeq,seq)
```

AST · строки 98–99

```
99 Вызывает _rng.seed(seq)
99 Записывает в _n значение 0
```

<a id="sym-1738048"></a>

## boost::random::discard_block_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 101 · function

```
void boost::random::discard_block_engine::seed(It & first,It last)
```

AST · строки 101–102

```
102 Вызывает _rng.seed(first, last)
102 Записывает в _n значение 0
```

<a id="sym-1738049"></a>

## boost::random::discard_block_engine::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 105 · function

```
const base_type & boost::random::discard_block_engine::base() const
```

Границы Ctags · строки 105–105

```
105 Возвращает _rng
```

<a id="sym-1738050"></a>

## boost::random::discard_block_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 108 · function

```
result_type boost::random::discard_block_engine::operator ()()
```

AST · строки 108–122

```
110 Если (_n >= returned_block)
115   Цикл — for(std::size_t i = 0; i < total_block - _n; ++i)
116     Вызывает _rng()
118   Записывает в _n значение 0
120 Операция — ++_n
121 Возвращает _rng()
```

<a id="sym-1738051"></a>

## boost::random::discard_block_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 124 · function

```
void boost::random::discard_block_engine::discard(boost::uintmax_t z)
```

AST · строки 124–129

```
126 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
127   Вызывает (*this)()
```

<a id="sym-1738052"></a>

## boost::random::discard_block_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 132 · function

```
void boost::random::discard_block_engine::generate(It first,It last)
```

Передаёт управление detail::generate с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 132–133

```
133 Вызывает detail::generate(*this, first, last)
```

<a id="sym-1738053"></a>

## boost::random::discard_block_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 139 · function

```
BOOST_CONSTEXPR result_type min boost::random::discard_block_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 139–140

```
140 Возвращает (base_type::min)()
```

<a id="sym-1738054"></a>

## boost::random::discard_block_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 145 · function

```
BOOST_CONSTEXPR result_type max boost::random::discard_block_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 145–146

```
146 Возвращает (base_type::max)()
```

<a id="sym-1738055"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 152 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const discard_block_engine & s)
```

AST · строки 152–157

```
155 Операция — os << s._rng << ' ' << s._n
156 Возвращает os
```

<a id="sym-1738056"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 162 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,discard_block_engine & s)
```

AST · строки 162–166

```
164 Операция — is >> s._rng >> std::ws >> s._n
165 Возвращает is
```

<a id="sym-1738057"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 170 · function

```
bool boost::random::operator ==(const discard_block_engine & x,const discard_block_engine & y)
```

AST · строки 170–172

```
172 Возвращает x._rng == y._rng && x._n == y._n
```

<a id="sym-1738058"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 174 · function

```
bool boost::random::operator !=(const discard_block_engine & x,const discard_block_engine & y)
```

AST · строки 174–176

```
176 Возвращает !(x == y)
```

<a id="sym-1738059"></a>

## boost::random::discard_block::discard_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 205 · function

```
boost::random::discard_block::discard_block()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1738060"></a>

## boost::random::discard_block::discard_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 207 · function

```
boost::random::discard_block::discard_block(T & arg)
```

AST · строки 207–207

```
207 Инициализирует — : base_t(arg)
207 Пустое тело функции.
```

<a id="sym-1738061"></a>

## boost::random::discard_block::discard_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 209 · function

```
boost::random::discard_block::discard_block(const T & arg)
```

AST · строки 209–209

```
209 Инициализирует — : base_t(arg)
209 Пустое тело функции.
```

<a id="sym-1738062"></a>

## boost::random::discard_block::discard_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 211 · function

```
boost::random::discard_block::discard_block(It & first,It last)
```

AST · строки 211–211

```
211 Инициализирует — : base_t(first, last)
211 Пустое тело функции.
```

<a id="sym-1738063"></a>

## boost::random::discard_block::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 212 · function

```
result_type min boost::random::discard_block::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 212–213

```
213 Возвращает (this->base().min)()
```

<a id="sym-1738064"></a>

## boost::random::discard_block::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 214 · function

```
result_type max boost::random::discard_block::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 214–215

```
215 Возвращает (this->base().max)()
```

<a id="sym-1738065"></a>

## boost::random::detail::generator_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 227 · function

```
std::size_t boost::random::detail::generator_bits::value()
```

AST · строки 227–227

```
227 Возвращает generator_bits<URNG>::value()
```

<a id="sym-1738066"></a>

## boost::random::detail::generator_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discard_block.hpp, строка 232 · function

```
std::size_t boost::random::detail::generator_bits::value()
```

AST · строки 232–232

```
232 Возвращает generator_bits<URNG>::value()
```

<a id="sym-1738067"></a>

## boost::random::detail::integer_alias_table::get_weight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 40 · function

```
WeightType boost::random::detail::integer_alias_table::get_weight(IntType bin) const
```

AST · строки 40–44

```
41 Объявляет — WeightType result = _average;
42 Если (bin < _excess)
42   Операция — ++result
43 Возвращает result
```

<a id="sym-1738068"></a>

## boost::random::detail::integer_alias_table::init_average

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 46 · function

```
WeightType boost::random::detail::integer_alias_table::init_average(Iter begin,Iter end)
```

AST · строки 46–78

```
47 Объявляет — WeightType weight_average = 0;
48 Объявляет — IntType excess = 0;
49 Объявляет — IntType n = 0;
52 Цикл — for(Iter iter = begin; iter != end; ++iter)
53   Операция — ++n
54   Если (*iter < weight_average)
55     Объявляет — WeightType diff = weight_average - *iter;
56     Обновляет weight_average операцией -= с diff / n
57     Если (diff % n > excess)
58       Операция — --weight_average
59       Обновляет excess операцией += с n - diff % n
60     Иначе
61       Обновляет excess операцией -= с diff % n
63   Иначе
64     Объявляет — WeightType diff = *iter - weight_average;
65     Обновляет weight_average операцией += с diff / n
66     Если (diff % n < n - excess)
67       Обновляет excess операцией += с diff % n
68     Иначе
69       Операция — ++weight_average
70       Обновляет excess операцией -= с n - diff % n
74 Вызывает _alias_table.resize(static_cast<std::size_t>(n))
75 Записывает в _average значение weight_average
76 Записывает в _excess значение excess
77 Возвращает weight_average
```

<a id="sym-1738069"></a>

## boost::random::detail::integer_alias_table::init_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 79 · function

```
void boost::random::detail::integer_alias_table::init_empty()
```

AST · строки 79–86

```
81 Вызывает _alias_table.clear()
82 Вызывает _alias_table.push_back(std::make_pair(static_cast<WeightType>(1), static_cast<IntType>(0)))
84 Записывает в _average значение static_cast<WeightType>(1)
85 Записывает в _excess значение static_cast<IntType>(0)
```

<a id="sym-1738070"></a>

## boost::random::detail::integer_alias_table::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 87 · function

```
bool boost::random::detail::integer_alias_table::operator ==(const integer_alias_table & other) const
```

AST · строки 87–91

```
89 Возвращает _alias_table == other._alias_table && _average == other._average && _excess == other._excess
```

<a id="sym-1738071"></a>

## boost::random::detail::integer_alias_table::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 92 · function

```
WeightType boost::random::detail::integer_alias_table::normalize(WeightType val,WeightType)
```

AST · строки 92–95

```
94 Возвращает val
```

<a id="sym-1738072"></a>

## boost::random::detail::integer_alias_table::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 96 · function

```
void boost::random::detail::integer_alias_table::normalize(std::vector<WeightType> &)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1738073"></a>

## boost::random::detail::integer_alias_table::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 98 · function

```
WeightType boost::random::detail::integer_alias_table::test(URNG & urng) const
```

AST · строки 98–101

```
100 Возвращает uniform_int_distribution<WeightType>(0, _average)(urng)
```

<a id="sym-1738074"></a>

## boost::random::detail::integer_alias_table::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 102 · function

```
bool boost::random::detail::integer_alias_table::accept(IntType result,WeightType val) const
```

AST · строки 102–105

```
104 Возвращает result < _excess || val < _average
```

<a id="sym-1738075"></a>

## boost::random::detail::integer_alias_table::try_get_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 106 · function

```
WeightType boost::random::detail::integer_alias_table::try_get_sum(const std::vector<WeightType> & weights)
```

AST · строки 106–119

```
108 Объявляет — WeightType result = static_cast<WeightType>(0);
109 Цикл — for(typename std::vector<WeightType>::const_iterator iter = weights.begin(), end = weights.end(); iter != end; ++iter)
113   Если ((std::numeric_limits<WeightType>::max)() - result > *iter)
114     Возвращает static_cast<WeightType>(0)
116   Обновляет result операцией += с *iter
118 Возвращает result
```

<a id="sym-1738076"></a>

## boost::random::detail::integer_alias_table::generate_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 121 · function

```
WeightType boost::random::detail::integer_alias_table::generate_in_range(URNG & urng,WeightType max)
```

AST · строки 121–125

```
123 Возвращает uniform_int_distribution<WeightType>( static_cast<WeightType>(0), max-1)(urng)
```

<a id="sym-1738077"></a>

## boost::random::detail::real_alias_table::get_weight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 134 · function

```
WeightType boost::random::detail::real_alias_table::get_weight(IntType) const
```

Возвращает результат WeightType с аргументами 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает WeightType(1.0)
```

<a id="sym-1738078"></a>

## boost::random::detail::real_alias_table::init_average

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 139 · function

```
WeightType boost::random::detail::real_alias_table::init_average(Iter first,Iter last)
```

AST · строки 139–146

```
141 Объявляет — std::size_t size = std::distance(first, last);
142 Объявляет — WeightType weight_sum = std::accumulate(first, last, static_cast<WeightType>(0));
144 Вызывает _alias_table.resize(size)
145 Возвращает weight_sum / size
```

<a id="sym-1738079"></a>

## boost::random::detail::real_alias_table::init_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 147 · function

```
void boost::random::detail::real_alias_table::init_empty()
```

AST · строки 147–152

```
149 Вызывает _alias_table.clear()
150 Вызывает _alias_table.push_back(std::make_pair(static_cast<WeightType>(1), static_cast<IntType>(0)))
```

<a id="sym-1738080"></a>

## boost::random::detail::real_alias_table::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 153 · function

```
bool boost::random::detail::real_alias_table::operator ==(const real_alias_table & other) const
```

Результат определяет оператор == для левого операнда _alias_table и правого операнда other._alias_table.

AST · строки 153–156

```
155 Возвращает _alias_table == other._alias_table
```

<a id="sym-1738081"></a>

## boost::random::detail::real_alias_table::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 157 · function

```
WeightType boost::random::detail::real_alias_table::normalize(WeightType val,WeightType average)
```

AST · строки 157–160

```
159 Возвращает val / average
```

<a id="sym-1738082"></a>

## boost::random::detail::real_alias_table::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 161 · function

```
void boost::random::detail::real_alias_table::normalize(std::vector<WeightType> & weights)
```

AST · строки 161–173

```
163 Объявляет — WeightType sum = std::accumulate(weights.begin(), weights.end(), static_cast<WeightType>(0));
166 Цикл — for(typename std::vector<WeightType>::iterator iter = weights.begin(), end = weights.end(); iter != end; ++iter)
171   Обновляет *iter операцией /= с sum
```

<a id="sym-1738083"></a>

## boost::random::detail::real_alias_table::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 175 · function

```
WeightType boost::random::detail::real_alias_table::test(URNG & urng) const
```

AST · строки 175–178

```
177 Возвращает uniform_01<WeightType>()(urng)
```

<a id="sym-1738084"></a>

## boost::random::detail::real_alias_table::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 179 · function

```
bool boost::random::detail::real_alias_table::accept(IntType,WeightType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-1738085"></a>

## boost::random::detail::real_alias_table::try_get_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 183 · function

```
WeightType boost::random::detail::real_alias_table::try_get_sum(const std::vector<WeightType> &)
```

AST · строки 183–186

```
185 Возвращает static_cast<WeightType>(1)
```

<a id="sym-1738086"></a>

## boost::random::detail::real_alias_table::generate_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 188 · function

```
WeightType boost::random::detail::real_alias_table::generate_in_range(URNG & urng,WeightType)
```

AST · строки 188–191

```
190 Возвращает uniform_01<WeightType>()(urng)
```

<a id="sym-1738087"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 238 · function

```
boost::random::discrete_distribution::param_type::param_type()
```

AST · строки 238–238

```
238 Инициализирует — : _probabilities(1, static_cast<WeightType>(1))
238 Пустое тело функции.
```

<a id="sym-1738088"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 245 · function

```
boost::random::discrete_distribution::param_type::param_type(Iter first,Iter last)
```

AST · строки 245–248

```
245 Инициализирует — : _probabilities(first, last)
247 Вызывает normalize()
```

<a id="sym-1738089"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 255 · function

```
boost::random::discrete_distribution::param_type::param_type(const std::initializer_list<WeightType> & wl)
```

AST · строки 255–259

```
256 Инициализирует — : _probabilities(wl)
258 Вызывает normalize()
```

<a id="sym-1738090"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 267 · function

```
boost::random::discrete_distribution::param_type::param_type(const Range & range)
```

AST · строки 267–271

```
268 Инициализирует — : _probabilities(std::begin(range), std::end(range))
270 Вызывает normalize()
```

<a id="sym-1738091"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 282 · function

```
boost::random::discrete_distribution::param_type::param_type(std::size_t nw,double xmin,double xmax,Func fw)
```

AST · строки 282–291

```
284 Объявляет — std::size_t n = (nw == 0) ? 1 : nw;
285 Объявляет — double delta = (xmax - xmin) / n;
286 Вызывает BOOST_ASSERT(delta > 0)
287 Цикл — for(std::size_t k = 0; k < n; ++k)
288   Вызывает _probabilities.push_back(fw(xmin + k*delta + delta/2))
290 Вызывает normalize()
```

<a id="sym-1738092"></a>

## boost::random::discrete_distribution::param_type::probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 297 · function

```
std::vector<WeightType> boost::random::discrete_distribution::param_type::probabilities() const
```

AST · строки 297–300

```
299 Возвращает _probabilities
```

<a id="sym-1738093"></a>

## boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 303 · function

```
boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 303–307

```
305 Вызывает detail::print_vector(os, parm._probabilities)
306 Возвращает os
```

<a id="sym-1738094"></a>

## boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 310 · function

```
boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 310–318

```
312 Объявляет — std::vector<WeightType> temp;
313 Вызывает detail::read_vector(is, temp)
314 Если (is)
315   Вызывает parm._probabilities.swap(temp)
317 Возвращает is
```

<a id="sym-1738095"></a>

## boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 321 · function

```
boost::random::discrete_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._probabilities и правого операнда rhs._probabilities.

AST · строки 321–324

```
323 Возвращает lhs._probabilities == rhs._probabilities
```

<a id="sym-1738096"></a>

## boost::random::discrete_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 330 · function

```
boost::random::discrete_distribution::param_type::param_type(const discrete_distribution & dist)
```

AST · строки 330–332

```
331 Инициализирует — : _probabilities(dist.probabilities())
332 Пустое тело функции.
```

<a id="sym-1738097"></a>

## boost::random::discrete_distribution::param_type::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 333 · function

```
void boost::random::discrete_distribution::param_type::normalize()
```

Передаёт управление impl_type::normalize с аргументами _probabilities. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает impl_type::normalize(_probabilities)
```

<a id="sym-1738098"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 345 · function

```
boost::random::discrete_distribution::discrete_distribution()
```

Передаёт управление _impl.init_empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает _impl.init_empty()
```

<a id="sym-1738099"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 356 · function

```
boost::random::discrete_distribution::discrete_distribution(Iter first,Iter last)
```

Передаёт управление init с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает init(first, last)
```

<a id="sym-1738100"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 375 · function

```
boost::random::discrete_distribution::discrete_distribution(std::initializer_list<WeightType> wl)
```

AST · строки 375–378

```
377 Вызывает init(wl.begin(), wl.end())
```

<a id="sym-1738101"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 387 · function

```
boost::random::discrete_distribution::discrete_distribution(const Range & range)
```

AST · строки 387–390

```
389 Вызывает init(std::begin(range), std::end(range))
```

<a id="sym-1738102"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 401 · function

```
boost::random::discrete_distribution::discrete_distribution(std::size_t nw,double xmin,double xmax,Func fw)
```

AST · строки 401–411

```
403 Объявляет — std::size_t n = (nw == 0) ? 1 : nw;
404 Объявляет — double delta = (xmax - xmin) / n;
405 Вызывает BOOST_ASSERT(delta > 0)
406 Объявляет — std::vector<WeightType> weights;
407 Цикл — for(std::size_t k = 0; k < n; ++k)
408   Вызывает weights.push_back(fw(xmin + k*delta + delta/2))
410 Вызывает init(weights.begin(), weights.end())
```

<a id="sym-1738103"></a>

## boost::random::discrete_distribution::discrete_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 415 · function

```
boost::random::discrete_distribution::discrete_distribution(const param_type & parm)
```

Передаёт управление param с аргументами parm. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает param(parm)
```

<a id="sym-1738104"></a>

## boost::random::discrete_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 425 · function

```
IntType boost::random::discrete_distribution::operator ()(URNG & urng) const
```

AST · строки 425–439

```
427 Вызывает BOOST_ASSERT(!_impl._alias_table.empty())
428 Объявляет — IntType result;
429 Объявляет — WeightType test;
430 Тело цикла — do
431   Записывает в result значение uniform_int_distribution<IntType>((min)(), (max)())(urng)
432   Записывает в test значение _impl.test(urng)
430 Условие продолжения — (!_impl.accept(result, test))
434 Если (test < _impl._alias_table[static_cast<std::size_t>(result)].first)
435   Возвращает result
436 Иначе
437   Возвращает (_impl._alias_table[static_cast<std::size_t>(result)].second)
```

<a id="sym-1738105"></a>

## boost::random::discrete_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 446 · function

```
IntType boost::random::discrete_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 446–471

```
448 Если (WeightType limit = impl_type::try_get_sum(parm._probabilities))
449   Объявляет — WeightType val = impl_type::generate_in_range(urng, limit);
450   Объявляет — WeightType sum = 0;
451   Объявляет — std::size_t result = 0;
452   Цикл — for(typename std::vector<WeightType>::const_iterator iter = parm._probabilities.begin(), end = parm._probabilities.end(); iter != end; ++iter, ++result)
457     Обновляет sum операцией += с *iter
458     Если (sum > val)
459       Возвращает result
465   Возвращает static_cast<IntType>(parm._probabilities.size() - 1)
466 Иначе
469   Возвращает discrete_distribution(parm)(urng)
```

<a id="sym-1738106"></a>

## boost::random::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 474 · function

```
result_type min boost::random::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 474–474

```
474 Возвращает 0
```

<a id="sym-1738107"></a>

## boost::random::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 476 · function

```
result_type max boost::random::discrete_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 476–477

```
477 Возвращает static_cast<result_type>(_impl._alias_table.size() - 1)
```

<a id="sym-1738108"></a>

## boost::random::discrete_distribution::probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 493 · function

```
std::vector<WeightType> boost::random::discrete_distribution::probabilities() const
```

AST · строки 493–508

```
495 Объявляет — std::vector<WeightType> result(_impl._alias_table.size(), static_cast<WeightType>(0));
496 Объявляет — std::size_t i = 0;
497 Цикл — for(typename impl_type::alias_table_t::const_iterator iter = _impl._alias_table.begin(), end = _impl._alias_table.end(); iter != end; ++iter, ++i)
502   Объявляет — WeightType val = iter->first;
503   Обновляет result[i] операцией += с val
504   Обновляет result[static_cast<std::size_t>(iter->second)] операцией += с _impl.get_weight(i) - val
506 Вызывает impl_type::normalize(result)
507 Возвращает (result)
```

<a id="sym-1738109"></a>

## boost::random::discrete_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 511 · function

```
param_type boost::random::discrete_distribution::param() const
```

Возвращает результат param_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает param_type(*this)
```

<a id="sym-1738110"></a>

## boost::random::discrete_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 516 · function

```
void boost::random::discrete_distribution::param(const param_type & parm)
```

AST · строки 516–519

```
518 Вызывает init(parm._probabilities.begin(), parm._probabilities.end())
```

<a id="sym-1738111"></a>

## boost::random::discrete_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 525 · function

```
void boost::random::discrete_distribution::reset()
```

AST · строки 525–525

```
525 Пустое тело функции.
```

<a id="sym-1738112"></a>

## boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 528 · function

```
boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,discrete_distribution,dd)
```

AST · строки 528–532

```
530 Операция — os << dd.param()
531 Возвращает os
```

<a id="sym-1738113"></a>

## boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 535 · function

```
boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,discrete_distribution,dd)
```

AST · строки 535–542

```
537 Объявляет — param_type parm;
538 Если (is >> parm)
539   Вызывает dd.param(parm)
541 Возвращает is
```

<a id="sym-1738114"></a>

## boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 548 · function

```
boost::random::discrete_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(discrete_distribution,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._impl и правого операнда rhs._impl.

AST · строки 548–551

```
550 Возвращает lhs._impl == rhs._impl
```

<a id="sym-1738115"></a>

## boost::random::discrete_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 563 · function

```
void boost::random::discrete_distribution::init(Iter first,Iter last,std::input_iterator_tag)
```

AST · строки 563–567

```
565 Объявляет — std::vector<WeightType> temp(first, last);
566 Вызывает init(temp.begin(), temp.end())
```

<a id="sym-1738116"></a>

## boost::random::discrete_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 569 · function

```
void boost::random::discrete_distribution::init(Iter first,Iter last,std::forward_iterator_tag)
```

AST · строки 569–614

```
571 Объявляет — size_t input_size = std::distance(first, last);
572 Объявляет — std::vector<std::pair<WeightType, IntType> > below_average;
573 Объявляет — std::vector<std::pair<WeightType, IntType> > above_average;
574 Вызывает below_average.reserve(input_size)
575 Вызывает above_average.reserve(input_size)
577 Объявляет — WeightType weight_average = _impl.init_average(first, last);
578 Объявляет — WeightType normalized_average = _impl.get_weight(0);
579 Объявляет — std::size_t i = 0;
580 Цикл — for(; first != last; ++first, ++i)
581   Объявляет — WeightType val = impl_type::normalize(*first, weight_average);
582   Объявляет — std::pair<WeightType, IntType> elem(val, static_cast<IntType>(i));
583   Если (val < normalized_average)
584     Вызывает below_average.push_back(elem)
585   Иначе
586     Вызывает above_average.push_back(elem)
590 Объявляет — typename impl_type::alias_table_t::iterator b_iter = below_average.begin(), b_end = below_average.end(), a_iter = above_average.begin(), a_end = above_average.end() ;
596 Цикл с условием — while(b_iter != b_end && a_iter != a_end)
597   Записывает в _impl._alias_table[static_cast<std::size_t>(b_iter->second)] значение std::make_pair(b_iter->first, a_iter->second)
599   Обновляет a_iter->first операцией -= с (_impl.get_weight(b_iter->second) - b_iter->first)
600   Если (a_iter->first < normalized_average)
601     Записывает в *b_iter значение *a_iter++
602   Иначе
603     Операция — ++b_iter
606 Цикл — for(; b_iter != b_end; ++b_iter)
607   Записывает в _impl._alias_table[static_cast<std::size_t>(b_iter->second)].first значение _impl.get_weight(b_iter->second)
610 Цикл — for(; a_iter != a_end; ++a_iter)
611   Записывает в _impl._alias_table[static_cast<std::size_t>(a_iter->second)].first значение _impl.get_weight(a_iter->second)
```

<a id="sym-1738117"></a>

## boost::random::discrete_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/discrete_distribution.hpp, строка 616 · function

```
void boost::random::discrete_distribution::init(Iter first,Iter last)
```

AST · строки 616–624

```
618 Если (first == last)
619   Вызывает _impl.init_empty()
620 Иначе
621   Объявляет — typename std::iterator_traits<Iter>::iterator_category category;
622   Вызывает init(first, last, category)
```

<a id="sym-1738118"></a>

## boost::random::detail::unit_exponential_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 184 · function

```
RealType boost::random::detail::unit_exponential_distribution::operator ()(Engine & eng)
```

AST · строки 184–218

```
185 Объявляет — const double * const table_x = exponential_table<double>::table_x;
186 Объявляет — const double * const table_y = exponential_table<double>::table_y;
187 Объявляет — RealType shift(0);
188 Цикл — for(;;)
189   Объявляет — std::pair<RealType, int> vals = generate_int_float_pair<RealType, 8>(eng);
190   Объявляет — int i = vals.second;
191   Объявляет — RealType x = vals.first * RealType(table_x[i]);
192   Если (x < RealType(table_x[i + 1]))
192     Возвращает shift + x
196   Если (i == 0)
196     Обновляет shift операцией += с RealType(table_x[1])
197   Иначе
198     Объявляет — RealType y01 = uniform_01<RealType>()(eng);
199     Объявляет — RealType y = RealType(table_y[i]) + y01 * RealType(table_y[i+1] - table_y[i]);
203     Объявляет — RealType y_above_ubound = RealType(table_x[i] - table_x[i+1]) * y01 - (RealType(table_x[i]) - x), y_above_lbound = y - (RealType(table_y[i+1]) + (RealType(table_x[i+1]) - x) * RealType(table_y[i+1]));
206     Если (y_above_ubound < 0 // if above the upper bound reject immediately && ( y_above_lbound < 0 // If below the lower bound accept immediately || y < f(x) // Otherwise it's between the bounds and we need a full check ) )
214       Возвращает x + shift
```

<a id="sym-1738119"></a>

## boost::random::detail::unit_exponential_distribution::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 219 · function

```
RealType boost::random::detail::unit_exponential_distribution::f(RealType x)
```

AST · строки 219–222

```
220 Объявляет — using std::exp;
221 Возвращает exp(-x)
```

<a id="sym-1738120"></a>

## boost::random::exponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 260 · function

```
boost::random::exponential_distribution::param_type::param_type(RealType lambda_arg=RealType (1.0))
```

AST · строки 260–261

```
261 Инициализирует — : _lambda(lambda_arg)
261 Вызывает BOOST_ASSERT(_lambda > RealType(0))
```

<a id="sym-1738121"></a>

## boost::random::exponential_distribution::param_type::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 264 · function

```
RealType boost::random::exponential_distribution::param_type::lambda() const
```

AST · строки 264–264

```
264 Возвращает _lambda
```

<a id="sym-1738122"></a>

## boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 267 · function

```
boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 267–271

```
269 Операция — os << parm._lambda
270 Возвращает os
```

<a id="sym-1738123"></a>

## boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 274 · function

```
boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 274–278

```
276 Операция — is >> parm._lambda
277 Возвращает is
```

<a id="sym-1738124"></a>

## boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 281 · function

```
boost::random::exponential_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._lambda и правого операнда rhs._lambda.

AST · строки 281–282

```
282 Возвращает lhs._lambda == rhs._lambda
```

<a id="sym-1738125"></a>

## boost::random::exponential_distribution::exponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 296 · function

```
boost::random::exponential_distribution::exponential_distribution(RealType lambda_arg=RealType (1.0))
```

AST · строки 296–297

```
297 Инициализирует — : _lambda(lambda_arg)
297 Вызывает BOOST_ASSERT(_lambda > RealType(0))
```

<a id="sym-1738126"></a>

## boost::random::exponential_distribution::exponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 302 · function

```
boost::random::exponential_distribution::exponential_distribution(const param_type & parm)
```

AST · строки 302–303

```
303 Инициализирует — : _lambda(parm.lambda())
303 Пустое тело функции.
```

<a id="sym-1738127"></a>

## boost::random::exponential_distribution::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 308 · function

```
RealType boost::random::exponential_distribution::lambda() const
```

AST · строки 308–308

```
308 Возвращает _lambda
```

<a id="sym-1738128"></a>

## boost::random::exponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 311 · function

```
RealType min boost::random::exponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат RealType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–312

```
312 Возвращает RealType(0)
```

<a id="sym-1738129"></a>

## boost::random::exponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 314 · function

```
RealType max boost::random::exponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 314–315

```
315 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738130"></a>

## boost::random::exponential_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 318 · function

```
param_type boost::random::exponential_distribution::param() const
```

Возвращает результат param_type с аргументами _lambda. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает param_type(_lambda)
```

<a id="sym-1738131"></a>

## boost::random::exponential_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 320 · function

```
void boost::random::exponential_distribution::param(const param_type & parm)
```

AST · строки 320–320

```
320 Записывает в _lambda значение parm.lambda()
```

<a id="sym-1738132"></a>

## boost::random::exponential_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 326 · function

```
void boost::random::exponential_distribution::reset()
```

AST · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-1738133"></a>

## boost::random::exponential_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 333 · function

```
result_type boost::random::exponential_distribution::operator ()(Engine & eng) const
```

AST · строки 333–337

```
335 Объявляет — detail::unit_exponential_distribution<RealType> impl;
336 Возвращает impl(eng) / _lambda
```

<a id="sym-1738134"></a>

## boost::random::exponential_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 344 · function

```
result_type boost::random::exponential_distribution::operator ()(Engine & eng,const param_type & parm) const
```

AST · строки 344–347

```
346 Возвращает exponential_distribution(parm)(eng)
```

<a id="sym-1738135"></a>

## boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 350 · function

```
boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,exponential_distribution,ed)
```

AST · строки 350–354

```
352 Операция — os << ed._lambda
353 Возвращает os
```

<a id="sym-1738136"></a>

## boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 357 · function

```
boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,exponential_distribution,ed)
```

AST · строки 357–361

```
359 Операция — is >> ed._lambda
360 Возвращает is
```

<a id="sym-1738137"></a>

## boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/exponential_distribution.hpp, строка 367 · function

```
boost::random::exponential_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(exponential_distribution,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._lambda и правого операнда rhs._lambda.

AST · строки 367–368

```
368 Возвращает lhs._lambda == rhs._lambda
```

<a id="sym-1738138"></a>

## boost::random::extreme_value_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 49 · function

```
boost::random::extreme_value_distribution::param_type::param_type(RealType a_arg=1.0,RealType b_arg=1.0)
```

AST · строки 49–51

```
50 Инициализирует — : _a(a_arg), _b(b_arg)
51 Пустое тело функции.
```

<a id="sym-1738139"></a>

## boost::random::extreme_value_distribution::param_type::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 54 · function

```
RealType boost::random::extreme_value_distribution::param_type::a() const
```

AST · строки 54–54

```
54 Возвращает _a
```

<a id="sym-1738140"></a>

## boost::random::extreme_value_distribution::param_type::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 56 · function

```
RealType boost::random::extreme_value_distribution::param_type::b() const
```

AST · строки 56–56

```
56 Возвращает _b
```

<a id="sym-1738141"></a>

## boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 59 · function

```
boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 59–60

```
60 Операция — os << parm._a << ' ' << parm._b
60 Возвращает os
```

<a id="sym-1738142"></a>

## boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 63 · function

```
boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 63–64

```
64 Операция — is >> parm._a >> std::ws >> parm._b
64 Возвращает is
```

<a id="sym-1738143"></a>

## boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 67 · function

```
boost::random::extreme_value_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 67–68

```
68 Возвращает lhs._a == rhs._a && lhs._b == rhs._b
```

<a id="sym-1738144"></a>

## boost::random::extreme_value_distribution::extreme_value_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 83 · function

```
boost::random::extreme_value_distribution::extreme_value_distribution(RealType a_arg=1.0,RealType b_arg=1.0)
```

AST · строки 83–85

```
84 Инициализирует — : _a(a_arg), _b(b_arg)
85 Пустое тело функции.
```

<a id="sym-1738145"></a>

## boost::random::extreme_value_distribution::extreme_value_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 87 · function

```
boost::random::extreme_value_distribution::extreme_value_distribution(const param_type & parm)
```

AST · строки 87–89

```
88 Инициализирует — : _a(parm.a()), _b(parm.b())
89 Пустое тело функции.
```

<a id="sym-1738146"></a>

## boost::random::extreme_value_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 96 · function

```
RealType boost::random::extreme_value_distribution::operator ()(URNG & urng) const
```

AST · строки 96–100

```
98 Объявляет — using std::log;
99 Возвращает _a - log(-log(uniform_01<RealType>()(urng))) * _b
```

<a id="sym-1738147"></a>

## boost::random::extreme_value_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 107 · function

```
RealType boost::random::extreme_value_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 107–110

```
109 Возвращает extreme_value_distribution(parm)(urng)
```

<a id="sym-1738148"></a>

## boost::random::extreme_value_distribution::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 113 · function

```
RealType boost::random::extreme_value_distribution::a() const
```

AST · строки 113–113

```
113 Возвращает _a
```

<a id="sym-1738149"></a>

## boost::random::extreme_value_distribution::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 115 · function

```
RealType boost::random::extreme_value_distribution::b() const
```

AST · строки 115–115

```
115 Возвращает _b
```

<a id="sym-1738150"></a>

## boost::random::extreme_value_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 118 · function

```
RealType min boost::random::extreme_value_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 118–119

```
119 Возвращает -std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738151"></a>

## boost::random::extreme_value_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 121 · function

```
RealType max boost::random::extreme_value_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 121–122

```
122 Возвращает std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738152"></a>

## boost::random::extreme_value_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 125 · function

```
param_type boost::random::extreme_value_distribution::param() const
```

Возвращает результат param_type с аргументами _a, _b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает param_type(_a, _b)
```

<a id="sym-1738153"></a>

## boost::random::extreme_value_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 127 · function

```
void boost::random::extreme_value_distribution::param(const param_type & parm)
```

AST · строки 127–131

```
129 Записывает в _a значение parm.a()
130 Записывает в _b значение parm.b()
```

<a id="sym-1738154"></a>

## boost::random::extreme_value_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 137 · function

```
void boost::random::extreme_value_distribution::reset()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1738155"></a>

## boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 140 · function

```
boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,extreme_value_distribution,wd)
```

AST · строки 140–144

```
142 Операция — os << wd.param()
143 Возвращает os
```

<a id="sym-1738156"></a>

## boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 147 · function

```
boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,extreme_value_distribution,wd)
```

AST · строки 147–154

```
149 Объявляет — param_type parm;
150 Если (is >> parm)
151   Вызывает wd.param(parm)
153 Возвращает is
```

<a id="sym-1738157"></a>

## boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/extreme_value_distribution.hpp, строка 160 · function

```
boost::random::extreme_value_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(extreme_value_distribution,lhs,rhs)
```

AST · строки 160–161

```
161 Возвращает lhs._a == rhs._a && lhs._b == rhs._b
```

<a id="sym-1738158"></a>

## boost::random::detail::qrng_tables::primes::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 37 · prototype

```
boost::random::detail::qrng_tables::primes::BOOST_STATIC_CONSTANT(int,number_of_primes=187)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738159"></a>

## boost::random::detail::qrng_tables::primes::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 40 · function

```
value_type boost::random::detail::qrng_tables::primes::lower_bound(std::size_t n)
```

AST · строки 40–63

```
42 Объявляет — static const value_type prim_a[number_of_primes] = { 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307, 311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397, 401, 409, 419, 421, 431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503, 509, 521, 523, 541, 547, 557, 563, 569, 571, 577, 587, 593, 599, 601, 607, 613, 617, 619, 631, 641, 643, 647, 653, 659, 661, 673, 677, 683, 691, 701, 709, 719, 727, 733, 739, 743, 751, 757, 761, 769, 773, 787, 797, 809, 811, 821, 823, 827, 829, 839, 853, 857, 859, 863, 877, 881, 883, 887, 907, 911, 919, 929, 937, 941, 947, 953, 967, 971, 977, 983, 991, 997, 1009, 1013, 1019, 1021, 1031, 1033, 1039, 1049, 1051, 1061, 1063, 1069, 1087, 1091, 1093, 1097, 1103, 1109, 1117 };
60 Вызывает qrng_detail::dimension_assert("Faure", n, prim_a[number_of_primes - 1])
62 Возвращает *std::lower_bound(prim_a, prim_a + number_of_primes, n)
```

<a id="sym-1738160"></a>

## boost::random::qrng_detail::fr::integer_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 77 · function

```
T boost::random::qrng_detail::fr::integer_log(T base,T arg)
```

AST · строки 77–85

```
79 Объявляет — T ilog = T();
80 Цикл с условием — while (base <= arg)
82   Обновляет arg операцией /= с base
82   Операция — ++ilog
84 Возвращает ilog
```

<a id="sym-1738161"></a>

## boost::random::qrng_detail::fr::integer_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 89 · function

```
T boost::random::qrng_detail::fr::integer_pow(T base,T e)
```

AST · строки 89–100

```
91 Объявляет — T result = static_cast<T>(1);
92 Цикл с условием — while (e)
94   Если (e & static_cast<T>(1))
95     Обновляет result операцией *= с base
96   Обновляет e операцией >>= с 1
97   Обновляет base операцией *= с base
99 Возвращает result
```

<a id="sym-1738162"></a>

## boost::random::qrng_detail::binomial_coefficients::binomial_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 118 · function

```
boost::random::qrng_detail::binomial_coefficients::binomial_coefficients(std::size_t dimension)
```

Передаёт управление resize с аргументами dimension. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает resize(dimension)
```

<a id="sym-1738163"></a>

## boost::random::qrng_detail::binomial_coefficients::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 123 · function

```
void boost::random::qrng_detail::binomial_coefficients::resize(std::size_t dimension)
```

AST · строки 123–130

```
125 Записывает в qs_base значение PrimeTable::lower_bound(dimension)
129 Вызывает coeff.clear()
```

<a id="sym-1738164"></a>

## boost::random::qrng_detail::binomial_coefficients::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 133 · function

```
void boost::random::qrng_detail::binomial_coefficients::update(size_type seq,Iterator first,Iterator last)
```

AST · строки 133–167

```
135 Если (first != last)
137   Объявляет — const size_type ilog = fr::integer_log(static_cast<size_type>(qs_base), seq);
138   Объявляет — const size_type hisum = ilog + 1;
139   Если (coeff.size() != size_hint(hisum))
140     Вызывает ytemp.resize(static_cast<std::size_t>(hisum))
141     Вызывает compute_coefficients(hisum)
142     Записывает в qs_pow значение fr::integer_pow(static_cast<size_type>(qs_base), ilog)
145   Записывает в *first значение compute_recip(seq, ytemp.rbegin())
148   Операция — ++first
149   Цикл — for ( ; first != last; ++first)
151     Записывает в *first значение RealType()
152     Объявляет — RealType r = static_cast<RealType>(1);
154     Цикл — for (size_type i = 0; i != hisum; ++i)
156       Объявляет — RealType ztemp = ytemp[static_cast<std::size_t>(i)] * upper_element(i, i, hisum);
157       Цикл — for (size_type j = i + 1; j != hisum; ++j)
158         Обновляет ztemp операцией += с ytemp[static_cast<std::size_t>(j)] * upper_element(i, j, hisum)
161       Записывает в ytemp[static_cast<std::size_t>(i)] значение std::fmod(ztemp, static_cast<RealType>(qs_base))
162       Обновляет r операцией *= с static_cast<RealType>(qs_base)
163       Обновляет *first операцией += с ytemp[static_cast<std::size_t>(i)] / r
```

<a id="sym-1738165"></a>

## boost::random::qrng_detail::binomial_coefficients::size_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 170 · function

```
size_type boost::random::qrng_detail::binomial_coefficients::size_hint(size_type n)
```

AST · строки 170–173

```
172 Возвращает n * (n + 1) / 2
```

<a id="sym-1738166"></a>

## boost::random::qrng_detail::binomial_coefficients::upper_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 175 · function

```
packed_uint_t & boost::random::qrng_detail::binomial_coefficients::upper_element(size_type i,size_type j,size_type dim)
```

Границы Ctags · строки 175–181

```
177 Вызывает BOOST_ASSERT( i < dim )
178 Вызывает BOOST_ASSERT( j < dim )
179 Вызывает BOOST_ASSERT( i <= j )
180 Возвращает coeff[static_cast<std::size_t>((i * (2 * dim - i + 1)) / 2 + j - i)]
```

<a id="sym-1738167"></a>

## boost::random::qrng_detail::binomial_coefficients::compute_recip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 184 · function

```
RealType boost::random::qrng_detail::binomial_coefficients::compute_recip(size_type seq,Iterator out) const
```

AST · строки 184–201

```
190 Объявляет — RealType r = RealType();
191 Объявляет — size_type m, k = qs_pow;
192 Цикл — for( ; k != 0; ++out, seq = m, k /= qs_base )
194   Записывает в m значение seq % k
195   Объявляет — RealType v = static_cast<RealType>((seq - m) / k);
196   Обновляет r операцией += с v
197   Обновляет r операцией /= с static_cast<RealType>(qs_base)
198   Записывает в *out значение v
200 Возвращает r
```

<a id="sym-1738168"></a>

## boost::random::qrng_detail::binomial_coefficients::compute_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 203 · function

```
void boost::random::qrng_detail::binomial_coefficients::compute_coefficients(const size_type n)
```

AST · строки 203–226

```
206 Вызывает coeff.resize(static_cast<std::size_t>(size_hint(n)))
207 Вызывает std::fill(coeff.begin(), coeff.end(), packed_uint_t())
210 Записывает в upper_element(0, 0, n) значение 1
211 Цикл — for (size_type i = 1; i < n; ++i)
213   Записывает в upper_element(0, i, n) значение 1
214   Записывает в upper_element(i, i, n) значение 1
218 Цикл — for (size_type i = 1; i < n; ++i)
220   Цикл — for (size_type j = i + 1; j < n; ++j)
222     Записывает в upper_element(i, j, n) значение ( upper_element(i, j-1, n) + upper_element(i-1, j-1, n) ) % qs_base
```

<a id="sym-1738169"></a>

## boost::random::faure_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 286 · function

```
BOOST_CONSTEXPR result_type min boost::random::faure_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 286–287

```
287 Возвращает static_cast<result_type>(0)
```

<a id="sym-1738170"></a>

## boost::random::faure_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 290 · function

```
BOOST_CONSTEXPR result_type max boost::random::faure_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 290–291

```
291 Возвращает static_cast<result_type>(1)
```

<a id="sym-1738171"></a>

## boost::random::faure_engine::faure_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 296 · function

```
boost::random::faure_engine::faure_engine(std::size_t s)
```

AST · строки 296–298

```
297 Инициализирует — : base_t(s)
298 Пустое тело функции.
```

<a id="sym-1738172"></a>

## boost::random::faure_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 303 · function

```
void boost::random::faure_engine::seed(SeqSizeT init=0)
```

AST · строки 303–307

```
305 Вызывает compute_seq(init)
306 Вызывает base_t::reset_seq(init)
```

<a id="sym-1738173"></a>

## boost::random::faure_engine::dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 313 · function

```
std::size_t boost::random::faure_engine::dimension() const
```

Возвращает результат base_t::dimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает base_t::dimension()
```

<a id="sym-1738174"></a>

## boost::random::faure_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 316 · function

```
result_type boost::random::faure_engine::operator ()()
```

AST · строки 316–319

```
318 Возвращает base_t::operator()()
```

<a id="sym-1738175"></a>

## boost::random::faure_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 324 · function

```
void boost::random::faure_engine::discard(boost::uintmax_t z)
```

Передаёт управление base_t::discard с аргументами z. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает base_t::discard(z)
```

<a id="sym-1738176"></a>

## boost::random::faure_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 330 · function

```
boost::random::faure_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(faure_engine,x,y)
```

AST · строки 330–331

```
331 Возвращает static_cast<const base_t&>(x) == y
```

<a id="sym-1738177"></a>

## boost::random::faure_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 337 · function

```
faure_engine boost::random::faure_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,faure_engine,s)
```

AST · строки 337–338

```
338 Возвращает os << static_cast<const base_t&>(s)
```

<a id="sym-1738178"></a>

## boost::random::faure_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 341 · function

```
boost::random::faure_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,faure_engine,s)
```

AST · строки 341–342

```
342 Возвращает is >> static_cast<base_t&>(s)
```

<a id="sym-1738179"></a>

## boost::random::faure_engine::compute_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/faure.hpp, строка 348 · function

```
void boost::random::faure_engine::compute_seq(SeqSizeT seq)
```

AST · строки 348–352

```
350 Вызывает qrng_detail::check_seed_sign(seq)
351 Вызывает this->lattice.update(seq, this->state_begin(), this->state_end())
```

<a id="sym-1738180"></a>

## boost::random::fisher_f_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 52 · function

```
boost::random::fisher_f_distribution::param_type::param_type(RealType m_arg=RealType (1.0),RealType n_arg=RealType (1.0))
```

AST · строки 52–55

```
54 Инициализирует — : _m(m_arg), _n(n_arg)
55 Пустое тело функции.
```

<a id="sym-1738181"></a>

## boost::random::fisher_f_distribution::param_type::m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 58 · function

```
RealType boost::random::fisher_f_distribution::param_type::m() const
```

AST · строки 58–58

```
58 Возвращает _m
```

<a id="sym-1738182"></a>

## boost::random::fisher_f_distribution::param_type::n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 60 · function

```
RealType boost::random::fisher_f_distribution::param_type::n() const
```

AST · строки 60–60

```
60 Возвращает _n
```

<a id="sym-1738183"></a>

## boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 63 · function

```
boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 63–64

```
64 Операция — os << parm._m << ' ' << parm._n
64 Возвращает os
```

<a id="sym-1738184"></a>

## boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 67 · function

```
boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 67–68

```
68 Операция — is >> parm._m >> std::ws >> parm._n
68 Возвращает is
```

<a id="sym-1738185"></a>

## boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 71 · function

```
boost::random::fisher_f_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 71–72

```
72 Возвращает lhs._m == rhs._m && lhs._n == rhs._n
```

<a id="sym-1738186"></a>

## boost::random::fisher_f_distribution::fisher_f_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 87 · function

```
boost::random::fisher_f_distribution::fisher_f_distribution(RealType m_arg=RealType (1.0),RealType n_arg=RealType (1.0))
```

AST · строки 87–90

```
89 Инициализирует — : _impl_m(m_arg), _impl_n(n_arg)
90 Пустое тело функции.
```

<a id="sym-1738187"></a>

## boost::random::fisher_f_distribution::fisher_f_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 92 · function

```
boost::random::fisher_f_distribution::fisher_f_distribution(const param_type & parm)
```

AST · строки 92–94

```
93 Инициализирует — : _impl_m(parm.m()), _impl_n(parm.n())
94 Пустое тело функции.
```

<a id="sym-1738188"></a>

## boost::random::fisher_f_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 101 · function

```
RealType boost::random::fisher_f_distribution::operator ()(URNG & urng)
```

AST · строки 101–104

```
103 Возвращает (_impl_m(urng) * n()) / (_impl_n(urng) * m())
```

<a id="sym-1738189"></a>

## boost::random::fisher_f_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 111 · function

```
RealType boost::random::fisher_f_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 111–114

```
113 Возвращает fisher_f_distribution(parm)(urng)
```

<a id="sym-1738190"></a>

## boost::random::fisher_f_distribution::m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 117 · function

```
RealType boost::random::fisher_f_distribution::m() const
```

Возвращает результат _impl_m.n без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает _impl_m.n()
```

<a id="sym-1738191"></a>

## boost::random::fisher_f_distribution::n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 119 · function

```
RealType boost::random::fisher_f_distribution::n() const
```

Возвращает результат _impl_n.n без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает _impl_n.n()
```

<a id="sym-1738192"></a>

## boost::random::fisher_f_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 122 · function

```
RealType min boost::random::fisher_f_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 122–122

```
122 Возвращает 0
```

<a id="sym-1738193"></a>

## boost::random::fisher_f_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 124 · function

```
RealType max boost::random::fisher_f_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 124–125

```
125 Возвращает std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738194"></a>

## boost::random::fisher_f_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 128 · function

```
param_type boost::random::fisher_f_distribution::param() const
```

AST · строки 128–128

```
128 Возвращает param_type(m(), n())
```

<a id="sym-1738195"></a>

## boost::random::fisher_f_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 130 · function

```
void boost::random::fisher_f_distribution::param(const param_type & parm)
```

AST · строки 130–137

```
132 Операция — typedef chi_squared_distribution<RealType> impl_type;
133 Объявляет — typename impl_type::param_type m_param(parm.m());
134 Вызывает _impl_m.param(m_param)
135 Объявляет — typename impl_type::param_type n_param(parm.n());
136 Вызывает _impl_n.param(n_param)
```

<a id="sym-1738196"></a>

## boost::random::fisher_f_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 143 · function

```
void boost::random::fisher_f_distribution::reset()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1738197"></a>

## boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 146 · function

```
boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,fisher_f_distribution,fd)
```

AST · строки 146–150

```
148 Операция — os << fd.param()
149 Возвращает os
```

<a id="sym-1738198"></a>

## boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 153 · function

```
boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,fisher_f_distribution,fd)
```

AST · строки 153–160

```
155 Объявляет — param_type parm;
156 Если (is >> parm)
157   Вызывает fd.param(parm)
159 Возвращает is
```

<a id="sym-1738199"></a>

## boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/fisher_f_distribution.hpp, строка 166 · function

```
boost::random::fisher_f_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(fisher_f_distribution,lhs,rhs)
```

AST · строки 166–167

```
167 Возвращает lhs._impl_m == rhs._impl_m && lhs._impl_n == rhs._impl_n
```

<a id="sym-1738200"></a>

## boost::random::gamma_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 57 · function

```
boost::random::gamma_distribution::param_type::param_type(const RealType & alpha_arg=RealType (1.0),const RealType & beta_arg=RealType (1.0))
```

AST · строки 57–61

```
59 Инициализирует — : _alpha(alpha_arg), _beta(beta_arg)
60 Пустое тело функции.
```

<a id="sym-1738201"></a>

## boost::random::gamma_distribution::param_type::alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 64 · function

```
RealType boost::random::gamma_distribution::param_type::alpha() const
```

AST · строки 64–64

```
64 Возвращает _alpha
```

<a id="sym-1738202"></a>

## boost::random::gamma_distribution::param_type::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 66 · function

```
RealType boost::random::gamma_distribution::param_type::beta() const
```

AST · строки 66–66

```
66 Возвращает _beta
```

<a id="sym-1738203"></a>

## boost::random::gamma_distribution::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 72 · function

```
std::basic_ostream<CharT,Traits> & boost::random::gamma_distribution::operator <<(std::basic_ostream<CharT,Traits> & os,const param_type & parm)
```

AST · строки 72–77

```
75 Операция — os << parm._alpha << ' ' << parm._beta
76 Возвращает os
```

<a id="sym-1738204"></a>

## boost::random::gamma_distribution::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 82 · function

```
std::basic_istream<CharT,Traits> & boost::random::gamma_distribution::operator >>(std::basic_istream<CharT,Traits> & is,param_type & parm)
```

AST · строки 82–86

```
84 Операция — is >> parm._alpha >> std::ws >> parm._beta
85 Возвращает is
```

<a id="sym-1738205"></a>

## boost::random::gamma_distribution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 90 · function

```
bool boost::random::gamma_distribution::operator ==(const param_type & lhs,const param_type & rhs)
```

AST · строки 90–93

```
92 Возвращает lhs._alpha == rhs._alpha && lhs._beta == rhs._beta
```

<a id="sym-1738206"></a>

## boost::random::gamma_distribution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 95 · function

```
bool boost::random::gamma_distribution::operator !=(const param_type & lhs,const param_type & rhs)
```

AST · строки 95–98

```
97 Возвращает !(lhs == rhs)
```

<a id="sym-1738207"></a>

## boost::random::gamma_distribution::gamma_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 113 · function

```
boost::random::gamma_distribution::gamma_distribution(const result_type & alpha_arg=result_type (1.0),const result_type & beta_arg=result_type (1.0))
```

AST · строки 113–120

```
115 Инициализирует — : _exp(result_type(1)), _alpha(alpha_arg), _beta(beta_arg)
117 Вызывает BOOST_ASSERT(_alpha > result_type(0))
118 Вызывает BOOST_ASSERT(_beta > result_type(0))
119 Вызывает init()
```

<a id="sym-1738208"></a>

## boost::random::gamma_distribution::gamma_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 123 · function

```
boost::random::gamma_distribution::gamma_distribution(const param_type & parm)
```

AST · строки 123–127

```
124 Инициализирует — : _exp(result_type(1)), _alpha(parm.alpha()), _beta(parm.beta())
126 Вызывает init()
```

<a id="sym-1738209"></a>

## boost::random::gamma_distribution::alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 132 · function

```
RealType boost::random::gamma_distribution::alpha() const
```

AST · строки 132–132

```
132 Возвращает _alpha
```

<a id="sym-1738210"></a>

## boost::random::gamma_distribution::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 134 · function

```
RealType boost::random::gamma_distribution::beta() const
```

AST · строки 134–134

```
134 Возвращает _beta
```

<a id="sym-1738211"></a>

## boost::random::gamma_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 136 · function

```
RealType min boost::random::gamma_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 136–136

```
136 Возвращает 0
```

<a id="sym-1738212"></a>

## boost::random::gamma_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 138 · function

```
RealType max boost::random::gamma_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 138–139

```
139 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738213"></a>

## boost::random::gamma_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 142 · function

```
param_type boost::random::gamma_distribution::param() const
```

Возвращает результат param_type с аргументами _alpha, _beta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает param_type(_alpha, _beta)
```

<a id="sym-1738214"></a>

## boost::random::gamma_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 144 · function

```
void boost::random::gamma_distribution::param(const param_type & parm)
```

AST · строки 144–149

```
146 Записывает в _alpha значение parm.alpha()
147 Записывает в _beta значение parm.beta()
148 Вызывает init()
```

<a id="sym-1738215"></a>

## boost::random::gamma_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 155 · function

```
void boost::random::gamma_distribution::reset()
```

Передаёт управление _exp.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает _exp.reset()
```

<a id="sym-1738216"></a>

## boost::random::gamma_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 162 · function

```
result_type boost::random::gamma_distribution::operator ()(Engine & eng)
```

AST · строки 162–205

```
164 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
166   Объявляет — using std::tan;
166   Объявляет — using std::sqrt;
166   Объявляет — using std::exp;
166   Объявляет — using std::log;
167   Объявляет — using std::pow;
169 Если (_alpha == result_type(1))
170   Возвращает _exp(eng) * _beta
171 Иначе
171   Если (_alpha > result_type(1))
173     Объявляет — const result_type pi = result_type(3.14159265358979323846);
174     Цикл — for(;;)
175       Объявляет — result_type y = tan(pi * uniform_01<RealType>()(eng));
176       Объявляет — result_type x = sqrt(result_type(2)*_alpha-result_type(1))*y + _alpha-result_type(1);
178       Если (x <= result_type(0))
179         Переходит к следующей итерации — continue;
180       Если (uniform_01<RealType>()(eng) > (result_type(1)+y*y) * exp((_alpha-result_type(1)) *log(x/(_alpha-result_type(1))) - sqrt(result_type(2)*_alpha -result_type(1))*y))
185         Переходит к следующей итерации — continue;
186       Возвращает x * _beta
188   Иначе
189     Цикл — for(;;)
190       Объявляет — result_type u = uniform_01<RealType>()(eng);
191       Объявляет — result_type y = _exp(eng);
192       Объявляет — result_type x, q;
193       Если (u < _p)
194         Записывает в x значение exp(-y/_alpha)
195         Записывает в q значение _p*exp(-x)
196       Иначе
197         Записывает в x значение result_type(1)+y
198         Записывает в q значение _p + (result_type(1)-_p) * pow(x,_alpha-result_type(1))
200       Если (u >= q)
201         Переходит к следующей итерации — continue;
202       Возвращает x * _beta
```

<a id="sym-1738217"></a>

## boost::random::gamma_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 208 · function

```
RealType boost::random::gamma_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 208–211

```
210 Возвращает gamma_distribution(parm)(urng)
```

<a id="sym-1738218"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 217 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const gamma_distribution & gd)
```

AST · строки 217–222

```
220 Операция — os << gd.param()
221 Возвращает os
```

<a id="sym-1738219"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 227 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,gamma_distribution & gd)
```

AST · строки 227–231

```
229 Вызывает gd.read(is)
230 Возвращает is
```

<a id="sym-1738220"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 238 · function

```
bool boost::random::operator ==(const gamma_distribution & lhs,const gamma_distribution & rhs)
```

AST · строки 238–244

```
241 Возвращает lhs._alpha == rhs._alpha && lhs._beta == rhs._beta && lhs._exp == rhs._exp
```

<a id="sym-1738221"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 250 · function

```
bool boost::random::operator !=(const gamma_distribution & lhs,const gamma_distribution & rhs)
```

AST · строки 250–254

```
253 Возвращает !(lhs == rhs)
```

<a id="sym-1738222"></a>

## boost::random::gamma_distribution::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 260 · function

```
void boost::random::gamma_distribution::read(std::basic_istream<CharT,Traits> & is)
```

AST · строки 260–266

```
262 Объявляет — param_type parm;
263 Если (is >> parm)
264   Вызывает param(parm)
```

<a id="sym-1738223"></a>

## boost::random::gamma_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/gamma_distribution.hpp, строка 268 · function

```
void boost::random::gamma_distribution::init()
```

AST · строки 268–275

```
270 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
272   Объявляет — using std::exp;
274 Записывает в _p значение exp(result_type(1)) / (_alpha + exp(result_type(1)))
```

<a id="sym-1738224"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 66 · function

```
boost::random::generalized_inverse_gaussian_distribution::param_type::param_type(RealType p_arg=RealType (1.0),RealType a_arg=RealType (1.0),RealType b_arg=RealType (1.0))
```

AST · строки 66–76

```
69 Инициализирует — : _p(p_arg), _a(a_arg), _b(b_arg)
71 Вызывает BOOST_ASSERT( (p_arg > RealType(0) && a_arg > RealType(0) && b_arg >= RealType(0)) || (p_arg == RealType(0) && a_arg > RealType(0) && b_arg > RealType(0)) || (p_arg < RealType(0) && a_arg >= RealType(0) && b_arg > RealType(0)) )
```

<a id="sym-1738225"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 79 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::param_type::p() const
```

AST · строки 79–79

```
79 Возвращает _p
```

<a id="sym-1738226"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 81 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::param_type::a() const
```

AST · строки 81–81

```
81 Возвращает _a
```

<a id="sym-1738227"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 83 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::param_type::b() const
```

AST · строки 83–83

```
83 Возвращает _b
```

<a id="sym-1738228"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 86 · function

```
boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 86–90

```
88 Операция — os << parm._p << ' ' << parm._a << ' ' << parm._b
89 Возвращает os
```

<a id="sym-1738229"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 93 · function

```
boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 93–97

```
95 Операция — is >> parm._p >> std::ws >> parm._a >> std::ws >> parm._b
96 Возвращает is
```

<a id="sym-1738230"></a>

## boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 100 · function

```
boost::random::generalized_inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 100–101

```
101 Возвращает lhs._p == rhs._p && lhs._a == rhs._a && lhs._b == rhs._b
```

<a id="sym-1738231"></a>

## boost::random::generalized_inverse_gaussian_distribution::generalized_inverse_gaussian_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 124 · function

```
boost::random::generalized_inverse_gaussian_distribution::generalized_inverse_gaussian_distribution(RealType p_arg=RealType (1.0),RealType a_arg=RealType (1.0),RealType b_arg=RealType (1.0))
```

AST · строки 124–135

```
127 Инициализирует — : _p(p_arg), _a(a_arg), _b(b_arg)
129 Вызывает BOOST_ASSERT( (p_arg > RealType(0) && a_arg > RealType(0) && b_arg >= RealType(0)) || (p_arg == RealType(0) && a_arg > RealType(0) && b_arg > RealType(0)) || (p_arg < RealType(0) && a_arg >= RealType(0) && b_arg > RealType(0)) )
134 Вызывает init()
```

<a id="sym-1738232"></a>

## boost::random::generalized_inverse_gaussian_distribution::generalized_inverse_gaussian_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 137 · function

```
boost::random::generalized_inverse_gaussian_distribution::generalized_inverse_gaussian_distribution(const param_type & parm)
```

AST · строки 137–141

```
138 Инициализирует — : _p(parm.p()), _a(parm.a()), _b(parm.b())
140 Вызывает init()
```

<a id="sym-1738233"></a>

## boost::random::generalized_inverse_gaussian_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 148 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::operator ()(URNG & urng) const
```

AST · строки 148–203

```
150 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
151   Объявляет — using std::sqrt;
152   Объявляет — using std::log;
153   Объявляет — using std::min;
154   Объявляет — using std::exp;
155   Объявляет — using std::cosh;
157 Объявляет — RealType t = result_type(1);
158 Объявляет — RealType s = result_type(1);
159 Объявляет — RealType log_concave = -psi(result_type(1));
160 Если (log_concave >= result_type(.5) && log_concave <= result_type(2))
161   Записывает в t значение result_type(1)
162 Иначе
162   Если (log_concave > result_type(2))
163     Записывает в t значение sqrt(result_type(2) / (_alpha + _abs_p))
164   Иначе
164     Если (log_concave < result_type(.5))
165       Записывает в t значение log(result_type(4) / (_alpha + result_type(2) * _abs_p))
167 Записывает в log_concave значение -psi(result_type(-1))
168 Если (log_concave >= result_type(.5) && log_concave <= result_type(2))
169   Записывает в s значение result_type(1)
170 Иначе
170   Если (log_concave > result_type(2))
171     Записывает в s значение sqrt(result_type(4) / (_alpha * cosh(1) + _abs_p))
172   Иначе
172     Если (log_concave < result_type(.5))
173       Записывает в s значение min(result_type(1) / _abs_p, log(result_type(1) + result_type(1) / _alpha + sqrt(result_type(1) / (_alpha * _alpha) + result_type(2) / _alpha)))
175 Объявляет — RealType eta = -psi(t);
176 Объявляет — RealType zeta = -psi_deriv(t);
177 Объявляет — RealType theta = -psi(-s);
178 Объявляет — RealType xi = psi_deriv(-s);
179 Объявляет — RealType p = result_type(1) / xi;
180 Объявляет — RealType r = result_type(1) / zeta;
181 Объявляет — RealType t_deriv = t - r * eta;
182 Объявляет — RealType s_deriv = s - p * theta;
183 Объявляет — RealType q = t_deriv + s_deriv;
184 Объявляет — RealType u = result_type(0);
185 Объявляет — RealType v = result_type(0);
186 Объявляет — RealType w = result_type(0);
187 Объявляет — RealType cand = result_type(0);
188 Тело цикла — do
190   Записывает в u значение uniform_01<RealType>()(urng)
191   Записывает в v значение uniform_01<RealType>()(urng)
192   Записывает в w значение uniform_01<RealType>()(urng)
193   Если (u < q / (p + q + r))
194     Записывает в cand значение -s_deriv + q * v
195   Иначе
195     Если (u < (q + r) / (p + q + r))
196       Записывает в cand значение t_deriv - r * log(v)
197     Иначе
198       Записывает в cand значение -s_deriv + p * log(v)
188 Условие продолжения — (w * chi(cand, s, t, s_deriv, t_deriv, eta, zeta, theta, xi) > exp(psi(cand)))
201 Записывает в cand значение (_abs_p / _omega + sqrt(result_type(1) + _abs_p * _abs_p / (_omega * _omega))) * exp(cand)
202 Возвращает _p > 0 ? cand * sqrt(_b / _a) : sqrt(_b / _a) / cand
```

<a id="sym-1738234"></a>

## boost::random::generalized_inverse_gaussian_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 210 · function

```
result_type boost::random::generalized_inverse_gaussian_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 210–213

```
212 Возвращает generalized_inverse_gaussian_distribution(parm)(urng)
```

<a id="sym-1738235"></a>

## boost::random::generalized_inverse_gaussian_distribution::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 216 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::p() const
```

AST · строки 216–216

```
216 Возвращает _p
```

<a id="sym-1738236"></a>

## boost::random::generalized_inverse_gaussian_distribution::a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 218 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::a() const
```

AST · строки 218–218

```
218 Возвращает _a
```

<a id="sym-1738237"></a>

## boost::random::generalized_inverse_gaussian_distribution::b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 220 · function

```
RealType boost::random::generalized_inverse_gaussian_distribution::b() const
```

AST · строки 220–220

```
220 Возвращает _b
```

<a id="sym-1738238"></a>

## boost::random::generalized_inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 223 · function

```
RealType min boost::random::generalized_inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат RealType с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–224

```
224 Возвращает RealType(0.0)
```

<a id="sym-1738239"></a>

## boost::random::generalized_inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 226 · function

```
RealType max boost::random::generalized_inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 226–227

```
227 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738240"></a>

## boost::random::generalized_inverse_gaussian_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 230 · function

```
param_type boost::random::generalized_inverse_gaussian_distribution::param() const
```

Возвращает результат param_type с аргументами _p, _a, _b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает param_type(_p, _a, _b)
```

<a id="sym-1738241"></a>

## boost::random::generalized_inverse_gaussian_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 232 · function

```
void boost::random::generalized_inverse_gaussian_distribution::param(const param_type & parm)
```

AST · строки 232–238

```
234 Записывает в _p значение parm.p()
235 Записывает в _a значение parm.a()
236 Записывает в _b значение parm.b()
237 Вызывает init()
```

<a id="sym-1738242"></a>

## boost::random::generalized_inverse_gaussian_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 244 · function

```
void boost::random::generalized_inverse_gaussian_distribution::reset()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1738243"></a>

## boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 247 · function

```
boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,generalized_inverse_gaussian_distribution,wd)
```

AST · строки 247–251

```
249 Операция — os << wd.param()
250 Возвращает os
```

<a id="sym-1738244"></a>

## boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 254 · function

```
boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,generalized_inverse_gaussian_distribution,wd)
```

AST · строки 254–261

```
256 Объявляет — param_type parm;
257 Если (is >> parm)
258   Вызывает wd.param(parm)
260 Возвращает is
```

<a id="sym-1738245"></a>

## boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 267 · function

```
boost::random::generalized_inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(generalized_inverse_gaussian_distribution,lhs,rhs)
```

AST · строки 267–268

```
268 Возвращает lhs._p == rhs._p && lhs._a == rhs._a && lhs._b == rhs._b
```

<a id="sym-1738246"></a>

## boost::random::generalized_inverse_gaussian_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 286 · function

```
void boost::random::generalized_inverse_gaussian_distribution::init()
```

AST · строки 286–295

```
288 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
289   Объявляет — using std::abs;
290   Объявляет — using std::sqrt;
292 Записывает в _abs_p значение abs(_p)
293 Записывает в _omega значение sqrt(_a * _b)
294 Записывает в _alpha значение sqrt(_omega * _omega + _abs_p * _abs_p) - _abs_p
```

<a id="sym-1738247"></a>

## boost::random::generalized_inverse_gaussian_distribution::psi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 297 · function

```
result_type boost::random::generalized_inverse_gaussian_distribution::psi(const RealType & x) const
```

AST · строки 297–304

```
299 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
300   Объявляет — using std::cosh;
301   Объявляет — using std::exp;
303 Возвращает -_alpha * (cosh(x) - result_type(1)) - _abs_p * (exp(x) - x - result_type(1))
```

<a id="sym-1738248"></a>

## boost::random::generalized_inverse_gaussian_distribution::psi_deriv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 306 · function

```
result_type boost::random::generalized_inverse_gaussian_distribution::psi_deriv(const RealType & x) const
```

AST · строки 306–313

```
308 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
309   Объявляет — using std::sinh;
310   Объявляет — using std::exp;
312 Возвращает -_alpha * sinh(x) - _abs_p * (exp(x) - result_type(1))
```

<a id="sym-1738249"></a>

## boost::random::generalized_inverse_gaussian_distribution::chi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generalized_inverse_gaussian_distribution.hpp, строка 315 · function

```
result_type boost::random::generalized_inverse_gaussian_distribution::chi(const RealType & x,const RealType & s,const RealType & t,const RealType & s_deriv,const RealType & t_deriv,const RealType & eta,const RealType & zeta,const RealType & theta,const RealType & xi)
```

AST · строки 315–329

```
320 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
321   Объявляет — using std::exp;
323 Если (x >= -s_deriv && x <= t_deriv)
324   Возвращает result_type(1)
325 Иначе
325   Если (x > t_deriv)
326     Возвращает exp(-eta - zeta * (x - t))
328 Возвращает exp(-theta + xi * (x + s))
```

<a id="sym-1738250"></a>

## boost::random::detail::generate_canonical_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generate_canonical.hpp, строка 31 · function

```
RealType boost::random::detail::generate_canonical_impl(URNG & g,boost::true_type)
```

AST · строки 31–48

```
33 Объявляет — using std::pow;
34 Операция — typedef typename URNG::result_type base_result;
35 Объявляет — std::size_t digits = std::numeric_limits<RealType>::digits;
36 Объявляет — RealType R = RealType((g.max)()) - RealType((g.min)()) + 1;
37 Объявляет — RealType mult = R;
38 Объявляет — RealType limit = pow(RealType(2), RealType((std::min)(static_cast<std::size_t>(bits), digits)));
41 Объявляет — RealType S = RealType(detail::subtract<base_result>()(g(), (g.min)()));
42 Цикл с условием — while(mult < limit)
43   Объявляет — RealType inc = RealType(detail::subtract<base_result>()(g(), (g.min)()));
44   Обновляет S операцией += с inc * mult
45   Обновляет mult операцией *= с R
47 Возвращает S / mult
```

<a id="sym-1738251"></a>

## boost::random::detail::generate_canonical_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generate_canonical.hpp, строка 51 · function

```
RealType boost::random::detail::generate_canonical_impl(URNG & g,boost::false_type)
```

AST · строки 51–70

```
53 Объявляет — using std::pow;
54 Объявляет — using std::floor;
55 Вызывает BOOST_ASSERT((g.min)() == 0)
56 Вызывает BOOST_ASSERT((g.max)() == 1)
57 Объявляет — std::size_t digits = std::numeric_limits<RealType>::digits;
58 Объявляет — std::size_t engine_bits = detail::generator_bits<URNG>::value();
59 Объявляет — std::size_t b = (std::min)(bits, digits);
60 Объявляет — RealType R = pow(RealType(2), RealType(engine_bits));
61 Объявляет — RealType mult = R;
62 Объявляет — RealType limit = pow(RealType(2), RealType(b));
63 Объявляет — RealType S = RealType(g() - (g.min)());
64 Цикл с условием — while(mult < limit)
65   Объявляет — RealType inc(floor((RealType(g()) - RealType((g.min)())) * R));
66   Обновляет S операцией += с inc * mult
67   Обновляет mult операцией *= с R
69 Возвращает S / mult
```

<a id="sym-1738252"></a>

## boost::random::generate_canonical

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/generate_canonical.hpp, строка 79 · function

```
RealType boost::random::generate_canonical(URNG & g)
```

AST · строки 79–90

```
81 Объявляет — RealType result = detail::generate_canonical_impl<RealType, bits>( g, boost::random::traits::is_integral<typename URNG::result_type>());
83 Вызывает BOOST_ASSERT(result >= 0)
84 Вызывает BOOST_ASSERT(result <= 1)
85 Если (result == 1)
86   Обновляет result операцией -= с std::numeric_limits<RealType>::epsilon() / 2
87   Вызывает BOOST_ASSERT(result != 1)
89 Возвращает result
```

<a id="sym-1738253"></a>

## boost::random::geometric_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 60 · function

```
boost::random::geometric_distribution::param_type::param_type(RealType p_arg=RealType (0.5))
```

AST · строки 60–64

```
61 Инициализирует — : _p(p_arg)
63 Вызывает BOOST_ASSERT(RealType(0) < _p && _p < RealType(1))
```

<a id="sym-1738254"></a>

## boost::random::geometric_distribution::param_type::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 67 · function

```
RealType boost::random::geometric_distribution::param_type::p() const
```

AST · строки 67–67

```
67 Возвращает _p
```

<a id="sym-1738255"></a>

## boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 70 · function

```
boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 70–74

```
72 Операция — os << parm._p
73 Возвращает os
```

<a id="sym-1738256"></a>

## boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 77 · function

```
boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 77–88

```
79 Объявляет — double p_in;
80 Если (is >> p_in)
81   Если (p_in > RealType(0) && p_in < RealType(1))
82     Записывает в parm._p значение p_in
83   Иначе
84     Вызывает is.setstate(std::ios_base::failbit)
87 Возвращает is
```

<a id="sym-1738257"></a>

## boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 91 · function

```
boost::random::geometric_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._p и правого операнда rhs._p.

AST · строки 91–92

```
92 Возвращает lhs._p == rhs._p
```

<a id="sym-1738258"></a>

## boost::random::geometric_distribution::geometric_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 107 · function

```
boost::random::geometric_distribution::geometric_distribution(const RealType & p_arg=RealType (0.5))
```

AST · строки 107–112

```
108 Инициализирует — : _p(p_arg)
110 Вызывает BOOST_ASSERT(RealType(0) < _p && _p < RealType(1))
111 Вызывает init()
```

<a id="sym-1738259"></a>

## boost::random::geometric_distribution::geometric_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 115 · function

```
boost::random::geometric_distribution::geometric_distribution(const param_type & parm)
```

AST · строки 115–119

```
116 Инициализирует — : _p(parm.p())
118 Вызывает init()
```

<a id="sym-1738260"></a>

## boost::random::geometric_distribution::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 124 · function

```
RealType boost::random::geometric_distribution::p() const
```

AST · строки 124–124

```
124 Возвращает _p
```

<a id="sym-1738261"></a>

## boost::random::geometric_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 127 · function

```
IntType min boost::random::geometric_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат IntType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает IntType(0)
```

<a id="sym-1738262"></a>

## boost::random::geometric_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 130 · function

```
IntType max boost::random::geometric_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 130–131

```
131 Возвращает (std::numeric_limits<IntType>::max)()
```

<a id="sym-1738263"></a>

## boost::random::geometric_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 134 · function

```
param_type boost::random::geometric_distribution::param() const
```

Возвращает результат param_type с аргументами _p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает param_type(_p)
```

<a id="sym-1738264"></a>

## boost::random::geometric_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 137 · function

```
void boost::random::geometric_distribution::param(const param_type & parm)
```

AST · строки 137–141

```
139 Записывает в _p значение parm.p()
140 Вызывает init()
```

<a id="sym-1738265"></a>

## boost::random::geometric_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 147 · function

```
void boost::random::geometric_distribution::reset()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1738266"></a>

## boost::random::geometric_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 154 · function

```
result_type boost::random::geometric_distribution::operator ()(Engine & eng) const
```

AST · строки 154–160

```
156 Объявляет — using std::log;
157 Объявляет — using std::floor;
158 Объявляет — RealType x = RealType(1) - boost::uniform_01<RealType>()(eng);
159 Возвращает IntType(floor(log(x) / _log_1mp))
```

<a id="sym-1738267"></a>

## boost::random::geometric_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 167 · function

```
result_type boost::random::geometric_distribution::operator ()(Engine & eng,const param_type & parm) const
```

AST · строки 167–168

```
168 Возвращает geometric_distribution(parm)(eng)
```

<a id="sym-1738268"></a>

## boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 171 · function

```
boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,geometric_distribution,gd)
```

AST · строки 171–175

```
173 Операция — os << gd._p
174 Возвращает os
```

<a id="sym-1738269"></a>

## boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 178 · function

```
boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,geometric_distribution,gd)
```

AST · строки 178–185

```
180 Объявляет — param_type parm;
181 Если (is >> parm)
182   Вызывает gd.param(parm)
184 Возвращает is
```

<a id="sym-1738270"></a>

## boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 191 · function

```
boost::random::geometric_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(geometric_distribution,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._p и правого операнда rhs._p.

AST · строки 191–192

```
192 Возвращает lhs._p == rhs._p
```

<a id="sym-1738271"></a>

## boost::random::geometric_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 204 · function

```
void boost::random::geometric_distribution::init()
```

AST · строки 204–208

```
206 Объявляет — using std::log;
207 Записывает в _log_1mp значение log(1 - _p)
```

<a id="sym-1738272"></a>

## boost::geometric_distribution::geometric_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 232 · function

```
boost::geometric_distribution::geometric_distribution(RealType p_arg=RealType (0.5))
```

AST · строки 232–233

```
233 Инициализирует — : _impl(1 - p_arg)
233 Пустое тело функции.
```

<a id="sym-1738273"></a>

## boost::geometric_distribution::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 235 · function

```
RealType boost::geometric_distribution::p() const
```

AST · строки 235–235

```
235 Возвращает 1 - _impl.p()
```

<a id="sym-1738274"></a>

## boost::geometric_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 237 · function

```
void boost::geometric_distribution::reset()
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-1738275"></a>

## boost::geometric_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 240 · function

```
IntType boost::geometric_distribution::operator ()(Engine & eng) const
```

AST · строки 240–240

```
240 Возвращает _impl(eng) + IntType(1)
```

<a id="sym-1738276"></a>

## boost::geometric_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 242 · function

```
boost::geometric_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,geometric_distribution,gd)
```

AST · строки 242–246

```
244 Операция — os << gd.p()
245 Возвращает os
```

<a id="sym-1738277"></a>

## boost::geometric_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/geometric_distribution.hpp, строка 248 · function

```
boost::geometric_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,geometric_distribution,gd)
```

AST · строки 248–256

```
250 Объявляет — RealType val;
251 Если (is >> val)
252   Объявляет — typename impl_type::param_type impl_param(1 - val);
253   Вызывает gd._impl.param(impl_param)
255 Возвращает is
```

<a id="sym-1738278"></a>

## boost::random::hyperexp_detail::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 47 · function

```
std::vector<T> & boost::random::hyperexp_detail::normalize(std::vector<T> & v)
```

Границы Ctags · строки 47–68

```
49 Если (v.size() == 0)
51   Возвращает v
54 Объявляет — const T sum = std::accumulate(v.begin(), v.end(), static_cast<T>(0));
55 Объявляет — T final_sum = 0;
57 Объявляет — const typename std::vector<T>::iterator end = --v.end();
58 Цикл — for (typename std::vector<T>::iterator it = v.begin(); it != end; ++it)
62   Обновляет *it операцией /= с sum
63   Обновляет final_sum операцией += с *it
65 Записывает в *end значение 1-final_sum
67 Возвращает v
```

<a id="sym-1738279"></a>

## boost::random::hyperexp_detail::check_probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 71 · function

```
bool boost::random::hyperexp_detail::check_probabilities(std::vector<RealT> const & probabilities)
```

AST · строки 71–101

```
73 Объявляет — const std::size_t n = probabilities.size();
74 Объявляет — RealT sum = 0;
75 Цикл — for (std::size_t i = 0; i < n; ++i)
77   Если (probabilities[i] < 0 || probabilities[i] > 1 || !(boost::core::isfinite)(probabilities[i]))
81     Возвращает false
83   Обновляет sum операцией += с probabilities[i]
100 Возвращает true
```

<a id="sym-1738280"></a>

## boost::random::hyperexp_detail::check_rates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 104 · function

```
bool boost::random::hyperexp_detail::check_rates(std::vector<RealT> const & rates)
```

AST · строки 104–116

```
106 Объявляет — const std::size_t n = rates.size();
107 Цикл — for (std::size_t i = 0; i < n; ++i)
109   Если (rates[i] <= 0 || !(boost::core::isfinite)(rates[i]))
112     Возвращает false
115 Возвращает true
```

<a id="sym-1738281"></a>

## boost::random::hyperexp_detail::check_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 119 · function

```
bool boost::random::hyperexp_detail::check_params(std::vector<RealT> const & probabilities,std::vector<RealT> const & rates)
```

AST · строки 119–128

```
121 Если (probabilities.size() != rates.size())
123   Возвращает false
126 Возвращает check_probabilities(probabilities) && check_rates(rates)
```

<a id="sym-1738282"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 232 · function

```
boost::random::hyperexponential_distribution::param_type::param_type()
```

Границы Ctags · строки 232–236

```
235 Пустое тело функции.
```

<a id="sym-1738283"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 260 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(ProbIterT prob_first,ProbIterT prob_last,RateIterT rate_first,RateIterT rate_last)
```

AST · строки 260–268

```
262 Инициализирует — : probs_(prob_first, prob_last), rates_(rate_first, rate_last)
265 Вызывает hyperexp_detail::normalize(probs_)
267 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(probs_, rates_) )
```

<a id="sym-1738284"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 292 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(ProbRangeT const & prob_range,RateRangeT const & rate_range,typename boost::disable_if_c<boost::has_pre_increment<ProbRangeT>::value||boost::has_pre_increment<RateRangeT>::value>::type * =0)
```

AST · строки 292–301

```
295 Инициализирует — : probs_(std::begin(prob_range), std::end(prob_range)), rates_(std::begin(rate_range), std::end(rate_range))
298 Вызывает hyperexp_detail::normalize(probs_)
300 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(probs_, rates_) )
```

<a id="sym-1738285"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 331 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(RateIterT rate_first,RateIterT rate_last,typename boost::enable_if_c<boost::has_pre_increment<RateIterT>::value>::type * =0)
```

AST · строки 331–338

```
334 Инициализирует — : probs_(std::distance(rate_first, rate_last), 1), // will be normalized below rates_(rate_first, rate_last)
337 Вызывает BOOST_ASSERT(probs_.size() == rates_.size())
```

<a id="sym-1738286"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 355 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(RateRangeT const & rate_range)
```

AST · строки 355–362

```
356 Инициализирует — : probs_(boost::random::detail::size(rate_range), 1), // Will be normalized below rates_(std::begin(rate_range), std::end(rate_range))
359 Вызывает hyperexp_detail::normalize(probs_)
361 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(probs_, rates_) )
```

<a id="sym-1738287"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 382 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(std::initializer_list<RealT> l1,std::initializer_list<RealT> l2)
```

Границы Ctags · строки 382–389

```
386 Вызывает hyperexp_detail::normalize(probs_)
388 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(probs_, rates_) )
```

<a id="sym-1738288"></a>

## boost::random::hyperexponential_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 408 · function

```
boost::random::hyperexponential_distribution::param_type::param_type(std::initializer_list<RealT> l1)
```

Границы Ctags · строки 408–415

```
412 Вызывает hyperexp_detail::normalize(probs_)
414 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(probs_, rates_) )
```

<a id="sym-1738289"></a>

## boost::random::hyperexponential_distribution::param_type::probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 427 · function

```
std::vector<RealT> boost::random::hyperexponential_distribution::param_type::probabilities() const
```

Границы Ctags · строки 427–430

```
429 Возвращает probs_
```

<a id="sym-1738290"></a>

## boost::random::hyperexponential_distribution::param_type::rates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 437 · function

```
std::vector<RealT> boost::random::hyperexponential_distribution::param_type::rates() const
```

Границы Ctags · строки 437–440

```
439 Возвращает rates_
```

<a id="sym-1738291"></a>

## boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 443 · function

```
boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,param)
```

Границы Ctags · строки 443–450

```
445 Вызывает detail::print_vector(os, param.probs_)
446 Операция — os << ' '
447 Вызывает detail::print_vector(os, param.rates_)
449 Возвращает os
```

<a id="sym-1738292"></a>

## boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 453 · function

```
boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,param)
```

Границы Ctags · строки 453–522

```
463 Объявляет — std::vector<RealT> probs;
464 Объявляет — std::vector<RealT> rates;
467 Вызывает detail::read_vector(is, probs)
468 Если (!is)
470   Возвращает is
472 Операция — is >> std::ws
473 Вызывает detail::read_vector(is, rates)
474 Если (!is)
476   Возвращает is
480 Если (probs.size() > 0)
482   Вызывает param.probs_.swap(probs)
483   Вызывает probs.clear()
485 Если (rates.size() > 0)
487   Вызывает param.rates_.swap(rates)
488   Вызывает rates.clear()
492 Если (param.probs_.size() != param.rates_.size() || param.probs_.size() == 0)
495   Объявляет — const std::size_t np = param.probs_.size();
496   Объявляет — const std::size_t nr = param.rates_.size();
498   Если (np > nr)
500     Вызывает param.rates_.resize(np, 1)
502   Иначе
502     Если (nr > np)
504       Вызывает param.probs_.resize(nr, 1)
506     Иначе
508       Вызывает param.probs_.resize(1, 1)
509       Вызывает param.rates_.resize(1, 1)
516 Вызывает hyperexp_detail::normalize(param.probs_)
519 Вызывает BOOST_ASSERT(param.probs_.size() == param.rates_.size())
521 Возвращает is
```

<a id="sym-1738293"></a>

## boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 525 · function

```
boost::random::hyperexponential_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

Границы Ctags · строки 525–529

```
527 Возвращает lhs.probs_ == rhs.probs_ && lhs.rates_ == rhs.rates_
```

<a id="sym-1738294"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 544 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution()
```

Границы Ctags · строки 544–549

```
547 Пустое тело функции.
```

<a id="sym-1738295"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 574 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(ProbIterT prob_first,ProbIterT prob_last,RateIterT rate_first,RateIterT rate_last)
```

AST · строки 574–580

```
576 Инициализирует — : dd_(prob_first, prob_last), rates_(rate_first, rate_last)
579 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738296"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 605 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(ProbRangeT const & prob_range,RateRangeT const & rate_range,typename boost::disable_if_c<boost::has_pre_increment<ProbRangeT>::value||boost::has_pre_increment<RateRangeT>::value>::type * =0)
```

AST · строки 605–612

```
608 Инициализирует — : dd_(prob_range), rates_(std::begin(rate_range), std::end(rate_range))
611 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738297"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 643 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(RateIterT rate_first,RateIterT rate_last,typename boost::enable_if_c<boost::has_pre_increment<RateIterT>::value>::type * =0)
```

AST · строки 643–650

```
646 Инициализирует — : dd_(std::vector<RealT>(std::distance(rate_first, rate_last), 1)), rates_(rate_first, rate_last)
649 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738298"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 667 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(RateRangeT const & rate_range)
```

AST · строки 667–672

```
668 Инициализирует — : dd_(std::vector<RealT>(boost::random::detail::size(rate_range), 1)), rates_(std::begin(rate_range), std::end(rate_range))
671 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738299"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 679 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(param_type const & param)
```

Границы Ctags · строки 679–684

```
683 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738300"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 705 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(std::initializer_list<RealT> const & l1,std::initializer_list<RealT> const & l2)
```

Границы Ctags · строки 705–710

```
709 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738301"></a>

## boost::random::hyperexponential_distribution::hyperexponential_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 730 · function

```
boost::random::hyperexponential_distribution::hyperexponential_distribution(std::initializer_list<RealT> const & l1)
```

Границы Ctags · строки 730–735

```
734 Вызывает BOOST_ASSERT( hyperexp_detail::check_params(dd_.probabilities(), rates_) )
```

<a id="sym-1738302"></a>

## boost::random::hyperexponential_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 749 · function

```
RealT boost::random::hyperexponential_distribution::operator ()(URNG & urng) const
```

AST · строки 749–754

```
751 Объявляет — const int i = dd_(urng);
753 Возвращает boost::random::exponential_distribution<RealT>(rates_[i])(urng)
```

<a id="sym-1738303"></a>

## boost::random::hyperexponential_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 769 · function

```
RealT boost::random::hyperexponential_distribution::operator ()(URNG & urng,const param_type & param) const
```

AST · строки 769–772

```
771 Возвращает hyperexponential_distribution(param)(urng)
```

<a id="sym-1738304"></a>

## boost::random::hyperexponential_distribution::num_phases

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 775 · function

```
std::size_t boost::random::hyperexponential_distribution::num_phases() const
```

Возвращает результат rates_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 775–778

```
777 Возвращает rates_.size()
```

<a id="sym-1738305"></a>

## boost::random::hyperexponential_distribution::probabilities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 781 · function

```
std::vector<RealT> boost::random::hyperexponential_distribution::probabilities() const
```

Возвращает результат dd_.probabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 781–784

```
783 Возвращает dd_.probabilities()
```

<a id="sym-1738306"></a>

## boost::random::hyperexponential_distribution::rates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 787 · function

```
std::vector<RealT> boost::random::hyperexponential_distribution::rates() const
```

Границы Ctags · строки 787–790

```
789 Возвращает rates_
```

<a id="sym-1738307"></a>

## boost::random::hyperexponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 793 · function

```
RealT min boost::random::hyperexponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Границы Ctags · строки 793–796

```
795 Возвращает 0
```

<a id="sym-1738308"></a>

## boost::random::hyperexponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 799 · function

```
RealT max boost::random::hyperexponential_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Границы Ctags · строки 799–802

```
801 Возвращает std::numeric_limits<RealT>::infinity()
```

<a id="sym-1738309"></a>

## boost::random::hyperexponential_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 805 · function

```
param_type boost::random::hyperexponential_distribution::param() const
```

Границы Ctags · строки 805–810

```
807 Объявляет — std::vector<RealT> probs = dd_.probabilities();
809 Возвращает param_type(probs.begin(), probs.end(), rates_.begin(), rates_.end())
```

<a id="sym-1738310"></a>

## boost::random::hyperexponential_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 813 · function

```
void boost::random::hyperexponential_distribution::param(param_type const & param)
```

Границы Ctags с фрагментами · строки 813–817

```
815 Вызывает dd_.param(typename boost::random::discrete_distribution<int,RealT>::param_type(param.probabilities()))
816 Записывает в rates_ значение param.rates()
```

<a id="sym-1738311"></a>

## boost::random::hyperexponential_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 823 · function

```
void boost::random::hyperexponential_distribution::reset()
```

Границы Ctags · строки 823–826

```
824 Пустое тело функции.
```

<a id="sym-1738312"></a>

## boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 829 · function

```
boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,hyperexponential_distribution,hd)
```

Границы Ctags · строки 829–833

```
831 Операция — os << hd.param()
832 Возвращает os
```

<a id="sym-1738313"></a>

## boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 836 · function

```
boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,hyperexponential_distribution,hd)
```

Границы Ctags · строки 836–844

```
838 Объявляет — param_type param;
839 Если (is >> param)
841   Вызывает hd.param(param)
843 Возвращает is
```

<a id="sym-1738314"></a>

## boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/hyperexponential_distribution.hpp, строка 850 · function

```
boost::random::hyperexponential_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(hyperexponential_distribution,lhs,rhs)
```

Границы Ctags · строки 850–854

```
852 Возвращает lhs.dd_ == rhs.dd_ && lhs.rates_ == rhs.rates_
```

<a id="sym-1738315"></a>

## boost::random::independent_bits_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 52 · prototype

```
boost::random::independent_bits_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Required by old Boost.Random concept
```

<a id="sym-1738316"></a>

## boost::random::independent_bits_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 55 · function

```
BOOST_CONSTEXPR result_type min boost::random::independent_bits_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 55–56

```
56 Возвращает 0
```

<a id="sym-1738317"></a>

## boost::random::independent_bits_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 58 · function

```
BOOST_CONSTEXPR result_type max boost::random::independent_bits_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 58–59

```
59 Возвращает max_imp(boost::is_integral<UIntType>())
```

<a id="sym-1738318"></a>

## boost::random::independent_bits_engine::independent_bits_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 65 · function

```
boost::random::independent_bits_engine::independent_bits_engine()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1738319"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 71 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(independent_bits_engine,base_result_type,seed_arg)
```

Передаёт управление _base.seed с аргументами seed_arg. Сам вызов записан как отдельная инструкция.

AST · строки 71–75

```
74 Вызывает _base.seed(seed_arg)
```

<a id="sym-1738320"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 81 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(independent_bits_engine,SeedSeq,seq)
```

Передаёт управление _base.seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
83 Вызывает _base.seed(seq)
```

<a id="sym-1738321"></a>

## boost::random::independent_bits_engine::independent_bits_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 86 · function

```
boost::random::independent_bits_engine::independent_bits_engine(const base_type & base_arg)
```

AST · строки 86–86

```
86 Инициализирует — : _base(base_arg)
86 Пустое тело функции.
```

<a id="sym-1738322"></a>

## boost::random::independent_bits_engine::independent_bits_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 99 · function

```
boost::random::independent_bits_engine::independent_bits_engine(It & first,It last)
```

AST · строки 99–99

```
99 Инициализирует — : _base(first, last)
99 Пустое тело функции.
```

<a id="sym-1738323"></a>

## boost::random::independent_bits_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 105 · function

```
void boost::random::independent_bits_engine::seed()
```

Передаёт управление _base.seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает _base.seed()
```

<a id="sym-1738324"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 111 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(independent_bits_engine,base_result_type,seed_arg)
```

Передаёт управление _base.seed с аргументами seed_arg. Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
113 Вызывает _base.seed(seed_arg)
```

<a id="sym-1738325"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 119 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(independent_bits_engine,SeedSeq,seq)
```

Передаёт управление _base.seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
121 Вызывает _base.seed(seq)
```

<a id="sym-1738326"></a>

## boost::random::independent_bits_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 133 · function

```
void boost::random::independent_bits_engine::seed(It & first,It last)
```

Передаёт управление _base.seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 133–134

```
134 Вызывает _base.seed(first, last)
```

<a id="sym-1738327"></a>

## boost::random::independent_bits_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 137 · function

```
result_type boost::random::independent_bits_engine::operator ()()
```

AST · строки 137–189

```
142 Объявляет — base_unsigned range = detail::subtract<base_result_type>()((_base.max)(), (_base.min)());
144 Объявляет — std::size_t m = (range == (std::numeric_limits<base_unsigned>::max)()) ? std::numeric_limits<base_unsigned>::digits : detail::integer_log2(range + 1);
148 Объявляет — std::size_t n = (w + m - 1) / m;
149 Объявляет — std::size_t w0, n0;
150 Объявляет — base_unsigned y0, y1;
151 Объявляет — base_unsigned y0_mask, y1_mask;
152 Вызывает calc_params(n, range, w0, n0, y0, y1, y0_mask, y1_mask)
153 Если (base_unsigned(range - y0 + 1) > y0 / n)
155   Операция — ++n
156   Вызывает calc_params(n, range, w0, n0, y0, y1, y0_mask, y1_mask)
159 Вызывает BOOST_ASSERT(n0*w0 + (n - n0)*(w0 + 1) == w)
161 Вызывает BOOST_ASSERT((n == 1) == (w0 == w))
164 Если (n == 1)
165   Вызывает BOOST_ASSERT(n0 == 1)
166   Объявляет — base_unsigned u;
167   Тело цикла — do
168     Записывает в u значение detail::subtract<base_result_type>()(_base(), (_base.min)())
167   Условие продолжения — (u > base_unsigned(y0 - 1))
170   Возвращает u & y0_mask
173 Объявляет — result_type S = 0;
174 Цикл — for(std::size_t k = 0; k < n0; ++k)
175   Объявляет — base_unsigned u;
176   Тело цикла — do
177     Записывает в u значение detail::subtract<base_result_type>()(_base(), (_base.min)())
176   Условие продолжения — (u > base_unsigned(y0 - 1))
179   Записывает в S значение (S << w0) + (u & y0_mask)
181 Цикл — for(std::size_t k = 0; k < (n - n0); ++k)
182   Объявляет — base_unsigned u;
183   Тело цикла — do
184     Записывает в u значение detail::subtract<base_result_type>()(_base(), (_base.min)())
183   Условие продолжения — (u > base_unsigned(y1 - 1))
186   Записывает в S значение (S << (w0 + 1)) + (u & y1_mask)
188 Возвращает S
```

<a id="sym-1738328"></a>

## boost::random::independent_bits_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 193 · function

```
void boost::random::independent_bits_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 193–194

```
194 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738329"></a>

## boost::random::independent_bits_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 197 · function

```
void boost::random::independent_bits_engine::discard(boost::uintmax_t z)
```

AST · строки 197–202

```
199 Цикл — for(boost::uintmax_t i = 0; i < z; ++i)
200   Вызывает (*this)()
```

<a id="sym-1738330"></a>

## boost::random::independent_bits_engine::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 204 · function

```
const base_type & boost::random::independent_bits_engine::base() const
```

Границы Ctags · строки 204–204

```
204 Возвращает _base
```

<a id="sym-1738331"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 211 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,independent_bits_engine,r)
```

AST · строки 211–215

```
213 Операция — os << r._base
214 Возвращает os
```

<a id="sym-1738332"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 221 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,independent_bits_engine,r)
```

AST · строки 221–225

```
223 Операция — is >> r._base
224 Возвращает is
```

<a id="sym-1738333"></a>

## boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 231 · function

```
boost::random::independent_bits_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(independent_bits_engine,x,y)
```

Результат определяет оператор == для левого операнда x._base и правого операнда y._base.

AST · строки 231–232

```
232 Возвращает x._base == y._base
```

<a id="sym-1738334"></a>

## boost::random::independent_bits_engine::max_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 244 · function

```
BOOST_CONSTEXPR UIntType boost::random::independent_bits_engine::max_imp(const boost::true_type &)
```

AST · строки 244–247

```
246 Возвращает boost::low_bits_mask_t<w>::sig_bits
```

<a id="sym-1738335"></a>

## boost::random::independent_bits_engine::max_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 248 · function

```
UIntType boost::random::independent_bits_engine::max_imp(const boost::false_type &)
```

AST · строки 248–253

```
251 Вызывает BOOST_STATIC_ASSERT(std::numeric_limits<UIntType>::is_specialized)
252 Возвращает w < std::numeric_limits<UIntType>::digits ? UIntType((UIntType(1) << w) - 1) : UIntType((((UIntType(1) << (w - 1)) - 1) << 1) | 1u)
```

<a id="sym-1738336"></a>

## boost::random::independent_bits_engine::calc_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/independent_bits.hpp, строка 255 · function

```
void boost::random::independent_bits_engine::calc_params(std::size_t n,base_unsigned range,std::size_t & w0,std::size_t & n0,base_unsigned & y0,base_unsigned & y1,base_unsigned & y0_mask,base_unsigned & y1_mask)
```

AST · строки 255–269

```
261 Вызывает BOOST_ASSERT(w >= n)
262 Записывает в w0 значение w/n
263 Записывает в n0 значение n - w % n
264 Записывает в y0_mask значение (base_unsigned(2) << (w0 - 1)) - 1
265 Записывает в y1_mask значение (y0_mask << 1) | 1
266 Записывает в y0 значение (range + 1) & ~y0_mask
267 Записывает в y1 значение (range + 1) & ~y1_mask
268 Вызывает BOOST_ASSERT(y0 != 0 || base_unsigned(range + 1) == 0)
```

<a id="sym-1738337"></a>

## boost::random::inverse_gaussian_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 63 · function

```
boost::random::inverse_gaussian_distribution::param_type::param_type(RealType alpha_arg=RealType (1.0),RealType beta_arg=RealType (1.0))
```

AST · строки 63–69

```
65 Инициализирует — : _alpha(alpha_arg), _beta(beta_arg)
67 Вызывает BOOST_ASSERT(alpha_arg > 0)
68 Вызывает BOOST_ASSERT(beta_arg > 0)
```

<a id="sym-1738338"></a>

## boost::random::inverse_gaussian_distribution::param_type::alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 72 · function

```
RealType boost::random::inverse_gaussian_distribution::param_type::alpha() const
```

AST · строки 72–72

```
72 Возвращает _alpha
```

<a id="sym-1738339"></a>

## boost::random::inverse_gaussian_distribution::param_type::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 74 · function

```
RealType boost::random::inverse_gaussian_distribution::param_type::beta() const
```

AST · строки 74–74

```
74 Возвращает _beta
```

<a id="sym-1738340"></a>

## boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 77 · function

```
boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 77–78

```
78 Операция — os << parm._alpha << ' ' << parm._beta
78 Возвращает os
```

<a id="sym-1738341"></a>

## boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 81 · function

```
boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 81–82

```
82 Операция — is >> parm._alpha >> std::ws >> parm._beta
82 Возвращает is
```

<a id="sym-1738342"></a>

## boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 85 · function

```
boost::random::inverse_gaussian_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 85–86

```
86 Возвращает lhs._alpha == rhs._alpha && lhs._beta == rhs._beta
```

<a id="sym-1738343"></a>

## boost::random::inverse_gaussian_distribution::inverse_gaussian_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 105 · function

```
boost::random::inverse_gaussian_distribution::inverse_gaussian_distribution(RealType alpha_arg=RealType (1.0),RealType beta_arg=RealType (1.0))
```

AST · строки 105–112

```
107 Инициализирует — : _alpha(alpha_arg), _beta(beta_arg)
109 Вызывает BOOST_ASSERT(alpha_arg > 0)
110 Вызывает BOOST_ASSERT(beta_arg > 0)
111 Вызывает init()
```

<a id="sym-1738344"></a>

## boost::random::inverse_gaussian_distribution::inverse_gaussian_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 115 · function

```
boost::random::inverse_gaussian_distribution::inverse_gaussian_distribution(const param_type & parm)
```

AST · строки 115–119

```
116 Инициализирует — : _alpha(parm.alpha()), _beta(parm.beta())
118 Вызывает init()
```

<a id="sym-1738345"></a>

## boost::random::inverse_gaussian_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 126 · function

```
RealType boost::random::inverse_gaussian_distribution::operator ()(URNG & urng) const
```

AST · строки 126–138

```
128 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
129   Объявляет — using std::sqrt;
131 Объявляет — RealType w = _alpha * chi_squared_distribution<RealType>(result_type(1))(urng);
132 Объявляет — RealType cand = _alpha + _c * (w - sqrt(w * (result_type(4) * _beta + w)));
133 Объявляет — RealType u = uniform_01<RealType>()(urng);
134 Если (u < _alpha / (_alpha + cand))
135   Возвращает cand
137 Возвращает _alpha * _alpha / cand
```

<a id="sym-1738346"></a>

## boost::random::inverse_gaussian_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 145 · function

```
RealType boost::random::inverse_gaussian_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 145–148

```
147 Возвращает inverse_gaussian_distribution(parm)(urng)
```

<a id="sym-1738347"></a>

## boost::random::inverse_gaussian_distribution::alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 151 · function

```
RealType boost::random::inverse_gaussian_distribution::alpha() const
```

AST · строки 151–151

```
151 Возвращает _alpha
```

<a id="sym-1738348"></a>

## boost::random::inverse_gaussian_distribution::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 153 · function

```
RealType boost::random::inverse_gaussian_distribution::beta() const
```

AST · строки 153–153

```
153 Возвращает _beta
```

<a id="sym-1738349"></a>

## boost::random::inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 156 · function

```
RealType min boost::random::inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат RealType с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–157

```
157 Возвращает RealType(0.0)
```

<a id="sym-1738350"></a>

## boost::random::inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 159 · function

```
RealType max boost::random::inverse_gaussian_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 159–160

```
160 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738351"></a>

## boost::random::inverse_gaussian_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 163 · function

```
param_type boost::random::inverse_gaussian_distribution::param() const
```

Возвращает результат param_type с аргументами _alpha, _beta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает param_type(_alpha, _beta)
```

<a id="sym-1738352"></a>

## boost::random::inverse_gaussian_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 165 · function

```
void boost::random::inverse_gaussian_distribution::param(const param_type & parm)
```

AST · строки 165–170

```
167 Записывает в _alpha значение parm.alpha()
168 Записывает в _beta значение parm.beta()
169 Вызывает init()
```

<a id="sym-1738353"></a>

## boost::random::inverse_gaussian_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 176 · function

```
void boost::random::inverse_gaussian_distribution::reset()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1738354"></a>

## boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 179 · function

```
boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,inverse_gaussian_distribution,wd)
```

AST · строки 179–183

```
181 Операция — os << wd.param()
182 Возвращает os
```

<a id="sym-1738355"></a>

## boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 186 · function

```
boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,inverse_gaussian_distribution,wd)
```

AST · строки 186–193

```
188 Объявляет — param_type parm;
189 Если (is >> parm)
190   Вызывает wd.param(parm)
192 Возвращает is
```

<a id="sym-1738356"></a>

## boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 199 · function

```
boost::random::inverse_gaussian_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(inverse_gaussian_distribution,lhs,rhs)
```

AST · строки 199–200

```
200 Возвращает lhs._alpha == rhs._alpha && lhs._beta == rhs._beta
```

<a id="sym-1738357"></a>

## boost::random::inverse_gaussian_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inverse_gaussian_distribution.hpp, строка 214 · function

```
void boost::random::inverse_gaussian_distribution::init()
```

AST · строки 214–217

```
216 Записывает в _c значение _alpha / (result_type(2) * _beta)
```

<a id="sym-1738358"></a>

## boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 70 · prototype

```
boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738359"></a>

## boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 72 · prototype

```
boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT(result_type,multiplier=a)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738360"></a>

## boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 73 · prototype

```
boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT(result_type,increment=b)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738361"></a>

## boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 74 · prototype

```
boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT(result_type,modulus=p)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738362"></a>

## boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 75 · prototype

```
boost::random::inversive_congruential_engine::BOOST_STATIC_CONSTANT(IntType,default_seed=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738363"></a>

## boost::random::inversive_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 77 · function

```
BOOST_CONSTEXPR result_type min boost::random::inversive_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 77–77

```
77 Возвращает b == 0 ? 1 : 0
```

<a id="sym-1738364"></a>

## boost::random::inversive_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 78 · function

```
BOOST_CONSTEXPR result_type max boost::random::inversive_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 78–78

```
78 Возвращает p-1
```

<a id="sym-1738365"></a>

## boost::random::inversive_congruential_engine::inversive_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 84 · function

```
boost::random::inversive_congruential_engine::inversive_congruential_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает seed()
```

<a id="sym-1738366"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 89 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(inversive_congruential_engine,IntType,x0)
```

Передаёт управление seed с аргументами x0. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
91 Вызывает seed(x0)
```

<a id="sym-1738367"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 97 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(inversive_congruential_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
99 Вызывает seed(seq)
```

<a id="sym-1738368"></a>

## boost::random::inversive_congruential_engine::inversive_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 109 · function

```
boost::random::inversive_congruential_engine::inversive_congruential_engine(It & first,It last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 109–110

```
110 Вызывает seed(first, last)
```

<a id="sym-1738369"></a>

## boost::random::inversive_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 115 · function

```
void boost::random::inversive_congruential_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает seed(default_seed)
```

<a id="sym-1738370"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 123 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(inversive_congruential_engine,IntType,x0)
```

AST · строки 123–141

```
126 Если (modulus == 0)
127   Записывает в _value значение x0
128 Иначе
129   Записывает в _value значение x0 % modulus
132 Если (_value < 0)
133   Обновляет _value операцией += с modulus
136 Если (increment == 0 && _value == 0)
137   Записывает в _value значение 1
139 Вызывает BOOST_ASSERT(_value >= (min)())
140 Вызывает BOOST_ASSERT(_value <= (max)())
```

<a id="sym-1738371"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 146 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(inversive_congruential_engine,SeedSeq,seq)
```

AST · строки 146–147

```
147 Вызывает seed(detail::seed_one_int<IntType, modulus>(seq))
```

<a id="sym-1738372"></a>

## boost::random::inversive_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 157 · function

```
void boost::random::inversive_congruential_engine::seed(It & first,It last)
```

AST · строки 157–158

```
158 Вызывает seed(detail::get_one_int<IntType, modulus>(first, last))
```

<a id="sym-1738373"></a>

## boost::random::inversive_congruential_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 161 · function

```
IntType boost::random::inversive_congruential_engine::operator ()()
```

AST · строки 161–166

```
163 Операция — typedef const_mod<IntType, p> do_mod;
164 Записывает в _value значение do_mod::mult_add(a, do_mod::invert(_value), b)
165 Возвращает _value
```

<a id="sym-1738374"></a>

## boost::random::inversive_congruential_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 170 · function

```
void boost::random::inversive_congruential_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 170–171

```
171 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738375"></a>

## boost::random::inversive_congruential_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 174 · function

```
void boost::random::inversive_congruential_engine::discard(boost::uintmax_t z)
```

AST · строки 174–179

```
176 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
177   Вызывает (*this)()
```

<a id="sym-1738376"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 184 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,inversive_congruential_engine,x)
```

AST · строки 184–188

```
186 Операция — os << x._value
187 Возвращает os
```

<a id="sym-1738377"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 193 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,inversive_congruential_engine,x)
```

AST · строки 193–197

```
195 Операция — is >> x._value
196 Возвращает is
```

<a id="sym-1738378"></a>

## boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 203 · function

```
boost::random::inversive_congruential_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(inversive_congruential_engine,x,y)
```

Результат определяет оператор == для левого операнда x._value и правого операнда y._value.

AST · строки 203–204

```
204 Возвращает x._value == y._value
```

<a id="sym-1738379"></a>

## boost::random::inversive_congruential::inversive_congruential

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 238 · function

```
boost::random::inversive_congruential::inversive_congruential(IntType x0=1)
```

AST · строки 238–238

```
238 Инициализирует — : base_type(x0)
238 Пустое тело функции.
```

<a id="sym-1738380"></a>

## boost::random::inversive_congruential::inversive_congruential

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/inversive_congruential.hpp, строка 240 · function

```
boost::random::inversive_congruential::inversive_congruential(It & first,It last)
```

AST · строки 240–240

```
240 Инициализирует — : base_type(first, last)
240 Пустое тело функции.
```

<a id="sym-1738381"></a>

## boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 50 · prototype

```
boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738382"></a>

## boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 51 · prototype

```
boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT(int,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738383"></a>

## boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 52 · prototype

```
boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT(unsigned int,long_lag=p)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738384"></a>

## boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 53 · prototype

```
boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT(unsigned int,short_lag=q)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738385"></a>

## boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 55 · prototype

```
boost::random::lagged_fibonacci_engine::BOOST_STATIC_CONSTANT(UIntType,default_seed=331u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738386"></a>

## boost::random::lagged_fibonacci_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 58 · function

```
BOOST_CONSTEXPR result_type min boost::random::lagged_fibonacci_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 58–58

```
58 Возвращает 0
```

<a id="sym-1738387"></a>

## boost::random::lagged_fibonacci_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 60 · function

```
BOOST_CONSTEXPR result_type max boost::random::lagged_fibonacci_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 60–61

```
61 Возвращает low_bits_mask_t<w>::sig_bits
```

<a id="sym-1738388"></a>

## boost::random::lagged_fibonacci_engine::lagged_fibonacci_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 64 · function

```
boost::random::lagged_fibonacci_engine::lagged_fibonacci_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает seed()
```

<a id="sym-1738389"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 67 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(lagged_fibonacci_engine,UIntType,value)
```

Передаёт управление seed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
69 Вызывает seed(value)
```

<a id="sym-1738390"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 72 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(lagged_fibonacci_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
74 Вызывает seed(seq)
```

<a id="sym-1738391"></a>

## boost::random::lagged_fibonacci_engine::lagged_fibonacci_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 79 · function

```
boost::random::lagged_fibonacci_engine::lagged_fibonacci_engine(It & first,It last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 79–80

```
80 Вызывает seed(first, last)
```

<a id="sym-1738392"></a>

## boost::random::lagged_fibonacci_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 85 · function

```
void boost::random::lagged_fibonacci_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает seed(default_seed)
```

<a id="sym-1738393"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 91 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(lagged_fibonacci_engine,UIntType,value)
```

AST · строки 91–97

```
94 Объявляет — minstd_rand0 intgen(static_cast<boost::uint32_t>(value));
95 Объявляет — detail::generator_seed_seq<minstd_rand0> gen(intgen);
96 Вызывает seed(gen)
```

<a id="sym-1738394"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 102 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(lagged_fibonacci_engine,SeedSeq,seq)
```

AST · строки 102–106

```
104 Вызывает detail::seed_array_int<w>(seq, x)
105 Записывает в i значение long_lag
```

<a id="sym-1738395"></a>

## boost::random::lagged_fibonacci_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 114 · function

```
void boost::random::lagged_fibonacci_engine::seed(It & first,It last)
```

AST · строки 114–118

```
116 Вызывает detail::fill_array_int<w>(first, last, x)
117 Записывает в i значение long_lag
```

<a id="sym-1738396"></a>

## boost::random::lagged_fibonacci_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 121 · function

```
result_type boost::random::lagged_fibonacci_engine::operator ()()
```

AST · строки 121–126

```
123 Если (i >= long_lag)
124   Вызывает fill()
125 Возвращает x[i++]
```

<a id="sym-1738397"></a>

## boost::random::lagged_fibonacci_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 130 · function

```
void boost::random::lagged_fibonacci_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 130–131

```
131 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738398"></a>

## boost::random::lagged_fibonacci_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 134 · function

```
void boost::random::lagged_fibonacci_engine::discard(boost::uintmax_t z)
```

AST · строки 134–139

```
136 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
137   Вызывает (*this)()
```

<a id="sym-1738399"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 144 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,lagged_fibonacci_engine,f)
```

AST · строки 144–150

```
146 Операция — os << f.i
147 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
148   Операция — os << ' ' << f.x[j]
149 Возвращает os
```

<a id="sym-1738400"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 155 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,lagged_fibonacci_engine,f)
```

AST · строки 155–161

```
157 Операция — is >> f.i >> std::ws
158 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
159   Операция — is >> f.x[j] >> std::ws
160 Возвращает is
```

<a id="sym-1738401"></a>

## boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 167 · function

```
boost::random::lagged_fibonacci_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(lagged_fibonacci_engine,x_,y_)
```

AST · строки 167–168

```
168 Возвращает x_.i == y_.i && std::equal(x_.x, x_.x+long_lag, y_.x)
```

<a id="sym-1738402"></a>

## boost::random::lagged_fibonacci_engine::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 178 · prototype

```
void boost::random::lagged_fibonacci_engine::fill()
```

[Разбор связанной реализации](symbols-1739.md#sym-1738403)

Комментарий исходника

```
\cond show_private
```

<a id="sym-1738403"></a>

## boost::random::lagged_fibonacci_engine::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 200 · function

```
void boost::random::lagged_fibonacci_engine::fill()
```

AST · строки 200–210

```
204 Цикл — for(unsigned int j = 0; j < short_lag; ++j)
205   Записывает в x[j] значение (x[j] + x[j+(long_lag-short_lag)]) & low_bits_mask_t<w>::sig_bits
207 Цикл — for(unsigned int j = short_lag; j < long_lag; ++j)
208   Записывает в x[j] значение (x[j] + x[j-short_lag]) & low_bits_mask_t<w>::sig_bits
209 Записывает в i значение 0
```

<a id="sym-1738404"></a>

## boost::random::lagged_fibonacci::lagged_fibonacci

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 222 · function

```
boost::random::lagged_fibonacci::lagged_fibonacci()
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1738405"></a>

## boost::random::lagged_fibonacci::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 223 · function

```
boost::random::lagged_fibonacci::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(lagged_fibonacci,UIntType,val)
```

Передаёт управление this->seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 223–224

```
224 Вызывает this->seed(val)
```

<a id="sym-1738406"></a>

## boost::random::lagged_fibonacci::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 225 · function

```
boost::random::lagged_fibonacci::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(lagged_fibonacci,SeedSeq,seq)
```

Передаёт управление this->seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 225–226

```
226 Вызывает this->seed(seq)
```

<a id="sym-1738407"></a>

## boost::random::lagged_fibonacci::lagged_fibonacci

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 228 · function

```
boost::random::lagged_fibonacci::lagged_fibonacci(It & first,It last)
```

AST · строки 228–228

```
228 Инициализирует — : base_type(first, last)
228 Пустое тело функции.
```

<a id="sym-1738408"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 264 · prototype

```
boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738409"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 265 · prototype

```
boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT(int,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738410"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 266 · prototype

```
boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT(unsigned int,long_lag=p)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738411"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 267 · prototype

```
boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT(unsigned int,short_lag=q)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738412"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 269 · prototype

```
boost::random::lagged_fibonacci_01_engine::BOOST_STATIC_CONSTANT(boost::uint32_t,default_seed=331u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738413"></a>

## boost::random::lagged_fibonacci_01_engine::lagged_fibonacci_01_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 272 · function

```
boost::random::lagged_fibonacci_01_engine::lagged_fibonacci_01_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает seed()
```

<a id="sym-1738414"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 274 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(lagged_fibonacci_01_engine,uint32_t,value)
```

Передаёт управление seed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 274–275

```
275 Вызывает seed(value)
```

<a id="sym-1738415"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 277 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(lagged_fibonacci_01_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 277–278

```
278 Вызывает seed(seq)
```

<a id="sym-1738416"></a>

## boost::random::lagged_fibonacci_01_engine::lagged_fibonacci_01_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 279 · function

```
boost::random::lagged_fibonacci_01_engine::lagged_fibonacci_01_engine(It & first,It last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 279–280

```
280 Вызывает seed(first, last)
```

<a id="sym-1738417"></a>

## boost::random::lagged_fibonacci_01_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 285 · function

```
void boost::random::lagged_fibonacci_01_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 285–285

```
285 Вызывает seed(default_seed)
```

<a id="sym-1738418"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 294 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(lagged_fibonacci_01_engine,boost::uint32_t,value)
```

AST · строки 294–299

```
296 Объявляет — minstd_rand0 intgen(value);
297 Объявляет — detail::generator_seed_seq<minstd_rand0> gen(intgen);
298 Вызывает seed(gen)
```

<a id="sym-1738419"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 305 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(lagged_fibonacci_01_engine,SeedSeq,seq)
```

AST · строки 305–309

```
307 Вызывает detail::seed_array_real<w>(seq, x)
308 Записывает в i значение long_lag
```

<a id="sym-1738420"></a>

## boost::random::lagged_fibonacci_01_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 317 · function

```
void boost::random::lagged_fibonacci_01_engine::seed(It & first,It last)
```

AST · строки 317–321

```
319 Вызывает detail::fill_array_real<w>(first, last, x)
320 Записывает в i значение long_lag
```

<a id="sym-1738421"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 324 · function

```
BOOST_CONSTEXPR result_type min boost::random::lagged_fibonacci_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Возвращает результат result_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает result_type(0)
```

<a id="sym-1738422"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 326 · function

```
BOOST_CONSTEXPR result_type max boost::random::lagged_fibonacci_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Возвращает результат result_type с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает result_type(1)
```

<a id="sym-1738423"></a>

## boost::random::lagged_fibonacci_01_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 329 · function

```
result_type boost::random::lagged_fibonacci_01_engine::operator ()()
```

AST · строки 329–334

```
331 Если (i >= long_lag)
332   Вызывает fill()
333 Возвращает x[i++]
```

<a id="sym-1738424"></a>

## boost::random::lagged_fibonacci_01_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 338 · function

```
void boost::random::lagged_fibonacci_01_engine::generate(Iter first,Iter last)
```

Возвращает результат detail::generate_from_real с аргументами *this, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–339

```
339 Возвращает detail::generate_from_real(*this, first, last)
```

<a id="sym-1738425"></a>

## boost::random::lagged_fibonacci_01_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 342 · function

```
void boost::random::lagged_fibonacci_01_engine::discard(boost::uintmax_t z)
```

AST · строки 342–347

```
344 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
345   Вызывает (*this)()
```

<a id="sym-1738426"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 352 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,lagged_fibonacci_01_engine,f)
```

AST · строки 352–362

```
355 Объявляет — using std::pow;
356 Операция — os << f.i
357 Объявляет — std::ios_base::fmtflags oldflags = os.flags(os.dec | os.fixed | os.left);
358 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
359   Операция — os << ' ' << f.x[j] * f.modulus()
360 Вызывает os.flags(oldflags)
361 Возвращает os
```

<a id="sym-1738427"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 367 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,lagged_fibonacci_01_engine,f)
```

AST · строки 367–376

```
369 Операция — is >> f.i
370 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
371   Объявляет — typename lagged_fibonacci_01_engine::result_type value;
372   Операция — is >> std::ws >> value
373   Записывает в f.x[j] значение value / f.modulus()
375 Возвращает is
```

<a id="sym-1738428"></a>

## boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 382 · function

```
boost::random::lagged_fibonacci_01_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(lagged_fibonacci_01_engine,x_,y_)
```

AST · строки 382–383

```
383 Возвращает x_.i == y_.i && std::equal(x_.x, x_.x+long_lag, y_.x)
```

<a id="sym-1738429"></a>

## boost::random::lagged_fibonacci_01_engine::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 393 · prototype

```
void boost::random::lagged_fibonacci_01_engine::fill()
```

[Разбор связанной реализации](symbols-1739.md#sym-1738431)

Комментарий исходника

```
\cond show_private
```

<a id="sym-1738430"></a>

## boost::random::lagged_fibonacci_01_engine::modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 394 · function

```
RealType boost::random::lagged_fibonacci_01_engine::modulus()
```

AST · строки 394–398

```
396 Объявляет — using std::pow;
397 Возвращает pow(RealType(2), word_size)
```

<a id="sym-1738431"></a>

## boost::random::lagged_fibonacci_01_engine::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 420 · function

```
void boost::random::lagged_fibonacci_01_engine::fill()
```

AST · строки 420–438

```
424 Цикл — for(unsigned int j = 0; j < short_lag; ++j)
425   Объявляет — RealType t = x[j] + x[j+(long_lag-short_lag)];
426   Если (t >= RealType(1))
427     Обновляет t операцией -= с RealType(1)
428   Записывает в x[j] значение t
431 Цикл — for(unsigned int j = short_lag; j < long_lag; ++j)
432   Объявляет — RealType t = x[j] + x[j-short_lag];
433   Если (t >= RealType(1))
434     Обновляет t операцией -= с RealType(1)
435   Записывает в x[j] значение t
437 Записывает в i значение 0
```

<a id="sym-1738432"></a>

## boost::random::lagged_fibonacci_01::lagged_fibonacci_01

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 449 · function

```
boost::random::lagged_fibonacci_01::lagged_fibonacci_01()
```

AST · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-1738433"></a>

## boost::random::lagged_fibonacci_01::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 450 · function

```
boost::random::lagged_fibonacci_01::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(lagged_fibonacci_01,boost::uint32_t,val)
```

Передаёт управление this->seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 450–451

```
451 Вызывает this->seed(val)
```

<a id="sym-1738434"></a>

## boost::random::lagged_fibonacci_01::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 452 · function

```
boost::random::lagged_fibonacci_01::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(lagged_fibonacci_01,SeedSeq,seq)
```

Передаёт управление this->seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 452–453

```
453 Вызывает this->seed(seq)
```

<a id="sym-1738435"></a>

## boost::random::lagged_fibonacci_01::lagged_fibonacci_01

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 455 · function

```
boost::random::lagged_fibonacci_01::lagged_fibonacci_01(It & first,It last)
```

AST · строки 455–455

```
455 Инициализирует — : base_type(first, last)
455 Пустое тело функции.
```

<a id="sym-1738436"></a>

## boost::random::detail::generator_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 468 · function

```
std::size_t boost::random::detail::generator_bits::value()
```

AST · строки 468–468

```
468 Возвращает w
```

<a id="sym-1738437"></a>

## boost::random::detail::generator_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lagged_fibonacci.hpp, строка 474 · function

```
std::size_t boost::random::detail::generator_bits::value()
```

AST · строки 474–474

```
474 Возвращает w
```

<a id="sym-1738438"></a>

## boost::random::laplace_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 45 · function

```
boost::random::laplace_distribution::param_type::param_type(RealType mean_arg=RealType (0.0),RealType beta_arg=RealType (1.0))
```

AST · строки 45–48

```
47 Инициализирует — : _mean(mean_arg), _beta(beta_arg)
48 Пустое тело функции.
```

<a id="sym-1738439"></a>

## boost::random::laplace_distribution::param_type::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 51 · function

```
RealType boost::random::laplace_distribution::param_type::mean() const
```

AST · строки 51–51

```
51 Возвращает _mean
```

<a id="sym-1738440"></a>

## boost::random::laplace_distribution::param_type::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 53 · function

```
RealType boost::random::laplace_distribution::param_type::beta() const
```

AST · строки 53–53

```
53 Возвращает _beta
```

<a id="sym-1738441"></a>

## boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 56 · function

```
boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 56–57

```
57 Операция — os << parm._mean << ' ' << parm._beta
57 Возвращает os
```

<a id="sym-1738442"></a>

## boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 60 · function

```
boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 60–61

```
61 Операция — is >> parm._mean >> std::ws >> parm._beta
61 Возвращает is
```

<a id="sym-1738443"></a>

## boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 64 · function

```
boost::random::laplace_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 64–65

```
65 Возвращает lhs._mean == rhs._mean && lhs._beta == rhs._beta
```

<a id="sym-1738444"></a>

## boost::random::laplace_distribution::laplace_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 78 · function

```
boost::random::laplace_distribution::laplace_distribution(RealType mean_arg=RealType (0.0),RealType beta_arg=RealType (1.0))
```

AST · строки 78–81

```
80 Инициализирует — : _mean(mean_arg), _beta(beta_arg)
81 Пустое тело функции.
```

<a id="sym-1738445"></a>

## boost::random::laplace_distribution::laplace_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 83 · function

```
boost::random::laplace_distribution::laplace_distribution(const param_type & parm)
```

AST · строки 83–85

```
84 Инициализирует — : _mean(parm.mean()), _beta(parm.beta())
85 Пустое тело функции.
```

<a id="sym-1738446"></a>

## boost::random::laplace_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 92 · function

```
RealType boost::random::laplace_distribution::operator ()(URNG & urng) const
```

AST · строки 92–98

```
94 Объявляет — RealType exponential = exponential_distribution<RealType>()(urng);
95 Если (uniform_01<RealType>()(urng) < 0.5)
96   Записывает в exponential значение -exponential
97 Возвращает _mean + _beta * exponential
```

<a id="sym-1738447"></a>

## boost::random::laplace_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 105 · function

```
RealType boost::random::laplace_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 105–108

```
107 Возвращает laplace_distribution(parm)(urng)
```

<a id="sym-1738448"></a>

## boost::random::laplace_distribution::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 111 · function

```
RealType boost::random::laplace_distribution::mean() const
```

AST · строки 111–111

```
111 Возвращает _mean
```

<a id="sym-1738449"></a>

## boost::random::laplace_distribution::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 113 · function

```
RealType boost::random::laplace_distribution::beta() const
```

AST · строки 113–113

```
113 Возвращает _beta
```

<a id="sym-1738450"></a>

## boost::random::laplace_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 116 · function

```
RealType min boost::random::laplace_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 116–117

```
117 Возвращает RealType(-std::numeric_limits<RealType>::infinity())
```

<a id="sym-1738451"></a>

## boost::random::laplace_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 119 · function

```
RealType max boost::random::laplace_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 119–120

```
120 Возвращает RealType(std::numeric_limits<RealType>::infinity())
```

<a id="sym-1738452"></a>

## boost::random::laplace_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 123 · function

```
param_type boost::random::laplace_distribution::param() const
```

Возвращает результат param_type с аргументами _mean, _beta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает param_type(_mean, _beta)
```

<a id="sym-1738453"></a>

## boost::random::laplace_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 125 · function

```
void boost::random::laplace_distribution::param(const param_type & parm)
```

AST · строки 125–129

```
127 Записывает в _mean значение parm.mean()
128 Записывает в _beta значение parm.beta()
```

<a id="sym-1738454"></a>

## boost::random::laplace_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 135 · function

```
void boost::random::laplace_distribution::reset()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1738455"></a>

## boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 138 · function

```
boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,laplace_distribution,wd)
```

AST · строки 138–142

```
140 Операция — os << wd.param()
141 Возвращает os
```

<a id="sym-1738456"></a>

## boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 145 · function

```
boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,laplace_distribution,wd)
```

AST · строки 145–152

```
147 Объявляет — param_type parm;
148 Если (is >> parm)
149   Вызывает wd.param(parm)
151 Возвращает is
```

<a id="sym-1738457"></a>

## boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/laplace_distribution.hpp, строка 158 · function

```
boost::random::laplace_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(laplace_distribution,lhs,rhs)
```

AST · строки 158–159

```
159 Возвращает lhs._mean == rhs._mean && lhs._beta == rhs._beta
```

<a id="sym-1738458"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 67 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Required for old Boost.Random concept
```

<a id="sym-1738459"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 69 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT(IntType,multiplier=a)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738460"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 70 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT(IntType,increment=c)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738461"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 71 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT(IntType,modulus=m)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738462"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 72 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_CONSTANT(IntType,default_seed=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738463"></a>

## boost::random::linear_congruential_engine::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 74 · prototype

```
boost::random::linear_congruential_engine::BOOST_STATIC_ASSERT(std::numeric_limits<IntType>::is_integer)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1738464"></a>

## boost::random::linear_congruential_engine::linear_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 81 · function

```
boost::random::linear_congruential_engine::linear_congruential_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает seed()
```

<a id="sym-1738465"></a>

## boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 86 · function

```
boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(linear_congruential_engine,IntType,x0)
```

Передаёт управление seed с аргументами x0. Сам вызов записан как отдельная инструкция.

AST · строки 86–88

```
88 Вызывает seed(x0)
```

<a id="sym-1738466"></a>

## boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 94 · function

```
boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(linear_congruential_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 94–96

```
96 Вызывает seed(seq)
```

<a id="sym-1738467"></a>

## boost::random::linear_congruential_engine::linear_congruential_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 107 · function

```
boost::random::linear_congruential_engine::linear_congruential_engine(It & first,It last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает seed(first, last)
```

<a id="sym-1738468"></a>

## boost::random::linear_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 117 · function

```
void boost::random::linear_congruential_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает seed(default_seed)
```

<a id="sym-1738469"></a>

## boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 125 · function

```
boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(linear_congruential_engine,IntType,x0_)
```

AST · строки 125–147

```
130 Объявляет — IntType x0 = x0_;
132 Если (modulus == 0)
133   Записывает в _x значение x0
134 Иначе
135   Записывает в _x значение x0 % modulus
138 Если (_x < 0)
139   Обновляет _x операцией += с modulus
142 Если (increment == 0 && _x == 0)
143   Записывает в _x значение 1
145 Вызывает BOOST_ASSERT(_x >= (min)())
146 Вызывает BOOST_ASSERT(_x <= (max)())
```

<a id="sym-1738470"></a>

## boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 152 · function

```
boost::random::linear_congruential_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(linear_congruential_engine,SeedSeq,seq)
```

AST · строки 152–153

```
153 Вызывает seed(detail::seed_one_int<IntType, m>(seq))
```

<a id="sym-1738471"></a>

## boost::random::linear_congruential_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 164 · function

```
void boost::random::linear_congruential_engine::seed(It & first,It last)
```

AST · строки 164–165

```
165 Вызывает seed(detail::get_one_int<IntType, m>(first, last))
```

<a id="sym-1738472"></a>

## boost::random::linear_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 171 · function

```
BOOST_CONSTEXPR result_type min boost::random::linear_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 171–172

```
172 Возвращает c == 0 ? 1 : 0
```

<a id="sym-1738473"></a>

## boost::random::linear_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 177 · function

```
BOOST_CONSTEXPR result_type max boost::random::linear_congruential_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 177–178

```
178 Возвращает modulus-1
```

<a id="sym-1738474"></a>

## boost::random::linear_congruential_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 181 · function

```
IntType boost::random::linear_congruential_engine::operator ()()
```

AST · строки 181–185

```
183 Записывает в _x значение const_mod<IntType, m>::mult_add(a, _x, c)
184 Возвращает _x
```

<a id="sym-1738475"></a>

## boost::random::linear_congruential_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 189 · function

```
void boost::random::linear_congruential_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 189–190

```
190 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738476"></a>

## boost::random::linear_congruential_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 193 · function

```
void boost::random::linear_congruential_engine::discard(boost::uintmax_t z)
```

AST · строки 193–228

```
195 Операция — typedef const_mod<IntType, m> mod_type;
196 Объявляет — IntType b_inv = mod_type::invert(a-1);
197 Объявляет — IntType b_gcd = mod_type::mult(a-1, b_inv);
198 Если (b_gcd == 1)
199   Объявляет — IntType a_z = mod_type::pow(a, z);
200   Записывает в _x значение mod_type::mult_add(a_z, _x, mod_type::mult(mod_type::mult(c, b_inv), a_z - 1))
202 Иначе
205   Объявляет — IntType a_zm1_over_gcd = 0;
206   Объявляет — IntType a_km1_over_gcd = (a - 1) / b_gcd;
207   Объявляет — boost::uintmax_t exponent = z;
208   Цикл с условием — while(exponent != 0)
209     Если (exponent % 2 == 1)
210       Записывает в a_zm1_over_gcd значение mod_type::mult_add( b_gcd, mod_type::mult(a_zm1_over_gcd, a_km1_over_gcd), mod_type::add(a_zm1_over_gcd, a_km1_over_gcd))
216     Записывает в a_km1_over_gcd значение mod_type::mult_add( b_gcd, mod_type::mult(a_km1_over_gcd, a_km1_over_gcd), mod_type::add(a_km1_over_gcd, a_km1_over_gcd))
220     Обновляет exponent операцией /= с 2
223   Объявляет — IntType a_z = mod_type::mult_add(b_gcd, a_zm1_over_gcd, 1);
224   Объявляет — IntType num = mod_type::mult(c, a_zm1_over_gcd);
225   Записывает в b_inv значение mod_type::invert((a-1)/b_gcd)
226   Записывает в _x значение mod_type::mult_add(a_z, _x, mod_type::mult(b_inv, num))
```

<a id="sym-1738477"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 230 · function

```
bool boost::random::operator ==(const linear_congruential_engine & x,const linear_congruential_engine & y)
```

Результат определяет оператор == для левого операнда x._x и правого операнда y._x.

AST · строки 230–232

```
232 Возвращает x._x == y._x
```

<a id="sym-1738478"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 233 · function

```
bool boost::random::operator !=(const linear_congruential_engine & x,const linear_congruential_engine & y)
```

AST · строки 233–235

```
235 Возвращает !(x == y)
```

<a id="sym-1738479"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 241 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const linear_congruential_engine & lcg)
```

AST · строки 241–245

```
244 Возвращает os << lcg._x
```

<a id="sym-1738480"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 250 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,linear_congruential_engine & lcg)
```

AST · строки 250–255

```
253 Вызывает lcg.read(is)
254 Возвращает is
```

<a id="sym-1738481"></a>

## boost::random::linear_congruential_engine::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 263 · function

```
void boost::random::linear_congruential_engine::read(std::basic_istream<CharT,Traits> & is)
```

AST · строки 263–272

```
264 Объявляет — IntType x;
265 Если (is >> x)
266   Если (x >= (min)() && x <= (max)())
267     Записывает в _x значение x
268   Иначе
269     Вызывает is.setstate(std::ios_base::failbit)
```

<a id="sym-1738482"></a>

## boost::random::linear_congruential::linear_congruential

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 301 · function

```
boost::random::linear_congruential::linear_congruential(IntType x0=1)
```

AST · строки 301–301

```
301 Инициализирует — : base_type(x0)
301 Пустое тело функции.
```

<a id="sym-1738483"></a>

## boost::random::linear_congruential::linear_congruential

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 303 · function

```
boost::random::linear_congruential::linear_congruential(It & first,It last)
```

AST · строки 303–303

```
303 Инициализирует — : base_type(first, last)
303 Пустое тело функции.
```

<a id="sym-1738484"></a>

## boost::random::rand48::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 354 · prototype

```
boost::random::rand48::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738485"></a>

## boost::random::rand48::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 358 · function

```
BOOST_CONSTEXPR uint32_t min boost::random::rand48::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 358–358

```
358 Возвращает 0
```

<a id="sym-1738486"></a>

## boost::random::rand48::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 362 · function

```
BOOST_CONSTEXPR uint32_t max boost::random::rand48::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 362–363

```
363 Возвращает 0x7FFFFFFF
```

<a id="sym-1738487"></a>

## boost::random::rand48::rand48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 366 · function

```
boost::random::rand48::rand48()
```

AST · строки 366–366

```
366 Инициализирует — : lcf(cnv(static_cast<uint32_t>(1)))
366 Пустое тело функции.
```

<a id="sym-1738488"></a>

## boost::random::rand48::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 370 · function

```
boost::random::rand48::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(rand48,result_type,x0)
```

Передаёт управление seed с аргументами x0. Сам вызов записан как отдельная инструкция.

AST · строки 370–371

```
371 Вызывает seed(x0)
```

<a id="sym-1738489"></a>

## boost::random::rand48::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 375 · function

```
boost::random::rand48::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(rand48,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 375–376

```
376 Вызывает seed(seq)
```

<a id="sym-1738490"></a>

## boost::random::rand48::rand48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 381 · function

```
boost::random::rand48::rand48(It & first,It last)
```

AST · строки 381–381

```
381 Инициализирует — : lcf(first, last)
381 Пустое тело функции.
```

<a id="sym-1738491"></a>

## boost::random::rand48::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 386 · function

```
void boost::random::rand48::seed()
```

AST · строки 386–386

```
386 Вызывает seed(static_cast<uint32_t>(1))
```

<a id="sym-1738492"></a>

## boost::random::rand48::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 390 · function

```
boost::random::rand48::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(rand48,result_type,x0)
```

AST · строки 390–391

```
391 Вызывает lcf.seed(cnv(x0))
```

<a id="sym-1738493"></a>

## boost::random::rand48::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 396 · function

```
void boost::random::rand48::seed(It & first,It last)
```

Передаёт управление lcf.seed с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 396–396

```
396 Вызывает lcf.seed(first,last)
```

<a id="sym-1738494"></a>

## boost::random::rand48::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 400 · function

```
boost::random::rand48::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(rand48,SeedSeq,seq)
```

Передаёт управление lcf.seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 400–401

```
401 Вызывает lcf.seed(seq)
```

<a id="sym-1738495"></a>

## boost::random::rand48::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 404 · function

```
uint32_t boost::random::rand48::operator ()()
```

AST · строки 404–404

```
404 Возвращает static_cast<uint32_t>(lcf() >> 17)
```

<a id="sym-1738496"></a>

## boost::random::rand48::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 407 · function

```
void boost::random::rand48::discard(boost::uintmax_t z)
```

Передаёт управление lcf.discard с аргументами z. Сам вызов записан как отдельная инструкция.

AST · строки 407–407

```
407 Вызывает lcf.discard(z)
```

<a id="sym-1738497"></a>

## boost::random::rand48::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 411 · function

```
void boost::random::rand48::generate(Iter first,Iter last)
```

AST · строки 411–416

```
413 Цикл — for(; first != last; ++first)
414   Записывает в *first значение (*this)()
```

<a id="sym-1738498"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 422 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const rand48 & r)
```

AST · строки 422–423

```
423 Операция — os << r.lcf
423 Возвращает os
```

<a id="sym-1738499"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 428 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,rand48 & r)
```

AST · строки 428–429

```
429 Операция — is >> r.lcf
429 Возвращает is
```

<a id="sym-1738500"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 436 · function

```
bool boost::random::operator ==(const rand48 & x,const rand48 & y)
```

Результат определяет оператор == для левого операнда x.lcf и правого операнда y.lcf.

AST · строки 436–437

```
437 Возвращает x.lcf == y.lcf
```

<a id="sym-1738501"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 442 · function

```
bool boost::random::operator !=(const rand48 & x,const rand48 & y)
```

AST · строки 442–443

```
443 Возвращает !(x == y)
```

<a id="sym-1738502"></a>

## boost::random::rand48::cnv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_congruential.hpp, строка 452 · function

```
boost::uint64_t boost::random::rand48::cnv(boost::uint32_t x)
```

AST · строки 452–453

```
453 Возвращает (static_cast<uint64_t>(x) << 16) | 0x330e
```

<a id="sym-1738503"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 47 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738504"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 48 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(int,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738505"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 49 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(int,exponent1=k)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738506"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 50 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(int,exponent2=q)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738507"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 51 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(int,step_size=s)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738508"></a>

## boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 52 · prototype

```
boost::random::linear_feedback_shift_engine::BOOST_STATIC_CONSTANT(UIntType,default_seed=341)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738509"></a>

## boost::random::linear_feedback_shift_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 55 · function

```
BOOST_CONSTEXPR result_type min boost::random::linear_feedback_shift_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 55–55

```
55 Возвращает 0
```

<a id="sym-1738510"></a>

## boost::random::linear_feedback_shift_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 57 · function

```
BOOST_CONSTEXPR result_type max boost::random::linear_feedback_shift_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Возвращает результат wordmask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–58

```
58 Возвращает wordmask()
```

<a id="sym-1738511"></a>

## boost::random::linear_feedback_shift_engine::linear_feedback_shift_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 67 · function

```
boost::random::linear_feedback_shift_engine::linear_feedback_shift_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает seed()
```

<a id="sym-1738512"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 70 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(linear_feedback_shift_engine,UIntType,s0)
```

Передаёт управление seed с аргументами s0. Сам вызов записан как отдельная инструкция.

AST · строки 70–72

```
72 Вызывает seed(s0)
```

<a id="sym-1738513"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 75 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(linear_feedback_shift_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
77 Вызывает seed(seq)
```

<a id="sym-1738514"></a>

## boost::random::linear_feedback_shift_engine::linear_feedback_shift_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 83 · function

```
boost::random::linear_feedback_shift_engine::linear_feedback_shift_engine(It & first,It last)
```

Передаёт управление seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 83–84

```
84 Вызывает seed(first, last)
```

<a id="sym-1738515"></a>

## boost::random::linear_feedback_shift_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 87 · function

```
void boost::random::linear_feedback_shift_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает seed(default_seed)
```

<a id="sym-1738516"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 90 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(linear_feedback_shift_engine,UIntType,s0)
```

AST · строки 90–97

```
93 Записывает в value значение s0 & wordmask()
94 Если (value < (1 << (w-k)))
95   Обновляет value операцией += с 1 << (w-k)
```

<a id="sym-1738517"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 103 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(linear_feedback_shift_engine,SeedSeq,seq)
```

AST · строки 103–105

```
105 Вызывает seed(detail::seed_one_int<UIntType, (UIntType(2) << (w - 1))>(seq))
```

<a id="sym-1738518"></a>

## boost::random::linear_feedback_shift_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 111 · function

```
void boost::random::linear_feedback_shift_engine::seed(It & first,It last)
```

AST · строки 111–114

```
113 Вызывает seed(detail::get_one_int<UIntType, (UIntType(2) << (w - 1))>(first, last))
```

<a id="sym-1738519"></a>

## boost::random::linear_feedback_shift_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 117 · function

```
result_type boost::random::linear_feedback_shift_engine::operator ()()
```

AST · строки 117–123

```
119 Объявляет — const UIntType b = (((value << q) ^ value) & wordmask()) >> (k-s);
120 Объявляет — const UIntType mask = (wordmask() << (w-k)) & wordmask();
121 Записывает в value значение ((value & mask) << s) ^ b
122 Возвращает value
```

<a id="sym-1738520"></a>

## boost::random::linear_feedback_shift_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 127 · function

```
void boost::random::linear_feedback_shift_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 127–128

```
128 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738521"></a>

## boost::random::linear_feedback_shift_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 131 · function

```
void boost::random::linear_feedback_shift_engine::discard(boost::uintmax_t z)
```

AST · строки 131–136

```
133 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
134   Вызывает (*this)()
```

<a id="sym-1738522"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 141 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,linear_feedback_shift_engine,x)
```

AST · строки 141–145

```
143 Операция — os << x.value
144 Возвращает os
```

<a id="sym-1738523"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 150 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,linear_feedback_shift_engine,x)
```

AST · строки 150–154

```
152 Операция — is >> x.value
153 Возвращает is
```

<a id="sym-1738524"></a>

## boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 160 · function

```
boost::random::linear_feedback_shift_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(linear_feedback_shift_engine,x,y)
```

Результат определяет оператор == для левого операнда x.value и правого операнда y.value.

AST · строки 160–161

```
161 Возвращает x.value == y.value
```

<a id="sym-1738525"></a>

## boost::random::linear_feedback_shift_engine::wordmask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 171 · function

```
BOOST_CONSTEXPR UIntType boost::random::linear_feedback_shift_engine::wordmask()
```

AST · строки 171–171

```
171 Возвращает boost::low_bits_mask_t<w>::sig_bits
```

<a id="sym-1738526"></a>

## boost::random::linear_feedback_shift::linear_feedback_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 201 · function

```
boost::random::linear_feedback_shift::linear_feedback_shift()
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1738527"></a>

## boost::random::linear_feedback_shift::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 202 · function

```
boost::random::linear_feedback_shift::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(linear_feedback_shift,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 202–204

```
204 Вызывает seed(seq)
```

<a id="sym-1738528"></a>

## boost::random::linear_feedback_shift::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 205 · function

```
boost::random::linear_feedback_shift::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(linear_feedback_shift,UIntType,val)
```

Передаёт управление seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 205–207

```
207 Вызывает seed(val)
```

<a id="sym-1738529"></a>

## boost::random::linear_feedback_shift::linear_feedback_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/linear_feedback_shift.hpp, строка 209 · function

```
boost::random::linear_feedback_shift::linear_feedback_shift(It & first,It last)
```

AST · строки 209–209

```
209 Инициализирует — : base_type(first, last)
209 Пустое тело функции.
```

<a id="sym-1738530"></a>

## boost::random::lognormal_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 59 · function

```
boost::random::lognormal_distribution::param_type::param_type(RealType m_arg=RealType (0.0),RealType s_arg=RealType (1.0))
```

AST · строки 59–61

```
61 Инициализирует — : _m(m_arg), _s(s_arg)
61 Пустое тело функции.
```

<a id="sym-1738531"></a>

## boost::random::lognormal_distribution::param_type::m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 64 · function

```
RealType boost::random::lognormal_distribution::param_type::m() const
```

AST · строки 64–64

```
64 Возвращает _m
```

<a id="sym-1738532"></a>

## boost::random::lognormal_distribution::param_type::s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 67 · function

```
RealType boost::random::lognormal_distribution::param_type::s() const
```

AST · строки 67–67

```
67 Возвращает _s
```

<a id="sym-1738533"></a>

## boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 70 · function

```
boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 70–74

```
72 Операция — os << parm._m << " " << parm._s
73 Возвращает os
```

<a id="sym-1738534"></a>

## boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 77 · function

```
boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 77–81

```
79 Операция — is >> parm._m >> std::ws >> parm._s
80 Возвращает is
```

<a id="sym-1738535"></a>

## boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 84 · function

```
boost::random::lognormal_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 84–85

```
85 Возвращает lhs._m == rhs._m && lhs._s == rhs._s
```

<a id="sym-1738536"></a>

## boost::random::lognormal_distribution::lognormal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 99 · function

```
boost::random::lognormal_distribution::lognormal_distribution(RealType m_arg=RealType (0.0),RealType s_arg=RealType (1.0))
```

AST · строки 99–101

```
101 Инициализирует — : _normal(m_arg, s_arg)
101 Пустое тело функции.
```

<a id="sym-1738537"></a>

## boost::random::lognormal_distribution::lognormal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 106 · function

```
boost::random::lognormal_distribution::lognormal_distribution(const param_type & parm)
```

AST · строки 106–107

```
107 Инициализирует — : _normal(parm.m(), parm.s())
107 Пустое тело функции.
```

<a id="sym-1738538"></a>

## boost::random::lognormal_distribution::m

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 112 · function

```
RealType boost::random::lognormal_distribution::m() const
```

Возвращает результат _normal.mean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает _normal.mean()
```

<a id="sym-1738539"></a>

## boost::random::lognormal_distribution::s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 114 · function

```
RealType boost::random::lognormal_distribution::s() const
```

Возвращает результат _normal.sigma без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает _normal.sigma()
```

<a id="sym-1738540"></a>

## boost::random::lognormal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 117 · function

```
RealType min boost::random::lognormal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат RealType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–118

```
118 Возвращает RealType(0)
```

<a id="sym-1738541"></a>

## boost::random::lognormal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 120 · function

```
RealType max boost::random::lognormal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 120–121

```
121 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738542"></a>

## boost::random::lognormal_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 124 · function

```
param_type boost::random::lognormal_distribution::param() const
```

AST · строки 124–124

```
124 Возвращает param_type(m(), s())
```

<a id="sym-1738543"></a>

## boost::random::lognormal_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 126 · function

```
void boost::random::lognormal_distribution::param(const param_type & parm)
```

AST · строки 126–131

```
128 Операция — typedef normal_distribution<RealType> normal_type;
129 Объявляет — typename normal_type::param_type normal_param(parm.m(), parm.s());
130 Вызывает _normal.param(normal_param)
```

<a id="sym-1738544"></a>

## boost::random::lognormal_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 137 · function

```
void boost::random::lognormal_distribution::reset()
```

Передаёт управление _normal.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает _normal.reset()
```

<a id="sym-1738545"></a>

## boost::random::lognormal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 144 · function

```
result_type boost::random::lognormal_distribution::operator ()(Engine & eng)
```

AST · строки 144–148

```
146 Объявляет — using std::exp;
147 Возвращает exp(_normal(eng))
```

<a id="sym-1738546"></a>

## boost::random::lognormal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 155 · function

```
result_type boost::random::lognormal_distribution::operator ()(Engine & eng,const param_type & parm)
```

AST · строки 155–156

```
156 Возвращает lognormal_distribution(parm)(eng)
```

<a id="sym-1738547"></a>

## boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 159 · function

```
boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,lognormal_distribution,ld)
```

AST · строки 159–163

```
161 Операция — os << ld._normal
162 Возвращает os
```

<a id="sym-1738548"></a>

## boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 166 · function

```
boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,lognormal_distribution,ld)
```

AST · строки 166–170

```
168 Операция — is >> ld._normal
169 Возвращает is
```

<a id="sym-1738549"></a>

## boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 176 · function

```
boost::random::lognormal_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(lognormal_distribution,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._normal и правого операнда rhs._normal.

AST · строки 176–177

```
177 Возвращает lhs._normal == rhs._normal
```

<a id="sym-1738550"></a>

## boost::lognormal_distribution::lognormal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 207 · function

```
boost::lognormal_distribution::lognormal_distribution(RealType mean_arg=RealType (1.0),RealType sigma_arg=RealType (1.0))
```

AST · строки 207–212

```
209 Инициализирует — : _mean(mean_arg), _sigma(sigma_arg)
211 Вызывает init()
```

<a id="sym-1738551"></a>

## boost::lognormal_distribution::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 213 · function

```
RealType boost::lognormal_distribution::mean() const
```

AST · строки 213–213

```
213 Возвращает _mean
```

<a id="sym-1738552"></a>

## boost::lognormal_distribution::sigma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 214 · function

```
RealType boost::lognormal_distribution::sigma() const
```

AST · строки 214–214

```
214 Возвращает _sigma
```

<a id="sym-1738553"></a>

## boost::lognormal_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 215 · function

```
void boost::lognormal_distribution::reset()
```

Передаёт управление _normal.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–215

```
215 Вызывает _normal.reset()
```

<a id="sym-1738554"></a>

## boost::lognormal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 217 · function

```
RealType boost::lognormal_distribution::operator ()(Engine & eng)
```

AST · строки 217–221

```
219 Объявляет — using std::exp;
220 Возвращает exp(_normal(eng) * _nsigma + _nmean)
```

<a id="sym-1738555"></a>

## boost::lognormal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 222 · function

```
boost::lognormal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,lognormal_distribution,ld)
```

AST · строки 222–226

```
224 Операция — os << ld._normal << " " << ld._mean << " " << ld._sigma
225 Возвращает os
```

<a id="sym-1738556"></a>

## boost::lognormal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 227 · function

```
boost::lognormal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,lognormal_distribution,ld)
```

AST · строки 227–232

```
229 Операция — is >> ld._normal >> std::ws >> ld._mean >> std::ws >> ld._sigma
230 Вызывает ld.init()
231 Возвращает is
```

<a id="sym-1738557"></a>

## boost::lognormal_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/lognormal_distribution.hpp, строка 235 · function

```
void boost::lognormal_distribution::init()
```

AST · строки 235–241

```
237 Объявляет — using std::log;
238 Объявляет — using std::sqrt;
239 Записывает в _nmean значение log(_mean*_mean/sqrt(_sigma*_sigma + _mean*_mean))
240 Записывает в _nsigma значение sqrt(log(_sigma*_sigma/_mean/_mean+result_type(1)))
```

<a id="sym-1738558"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 76 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738559"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 77 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,state_size=n)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738560"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 78 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,shift_size=m)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738561"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 79 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,mask_bits=r)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738562"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 80 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,xor_mask=a)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738563"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 81 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,tempering_u=u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738564"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 82 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,tempering_d=d)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738565"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 83 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,tempering_s=s)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738566"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 84 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,tempering_b=b)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738567"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 85 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,tempering_t=t)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738568"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 86 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,tempering_c=c)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738569"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 87 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,tempering_l=l)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738570"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 88 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,initialization_multiplier=f)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738571"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 89 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,default_seed=5489u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738572"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 92 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,parameter_a=a)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
backwards compatibility
```

<a id="sym-1738573"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 93 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,output_u=u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738574"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 94 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,output_s=s)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738575"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 95 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,output_b=b)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738576"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 96 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,output_t=t)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738577"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 97 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(UIntType,output_c=c)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738578"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 98 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(std::size_t,output_l=l)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738579"></a>

## boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 101 · prototype

```
boost::random::mersenne_twister_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
old Boost.Random concept requirements
```

<a id="sym-1738580"></a>

## boost::random::mersenne_twister_engine::mersenne_twister_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 107 · function

```
boost::random::mersenne_twister_engine::mersenne_twister_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает seed()
```

<a id="sym-1738581"></a>

## boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 112 · function

```
boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(mersenne_twister_engine,UIntType,value)
```

Передаёт управление seed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 112–114

```
114 Вызывает seed(value)
```

<a id="sym-1738582"></a>

## boost::random::mersenne_twister_engine::mersenne_twister_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 115 · function

```
boost::random::mersenne_twister_engine::mersenne_twister_engine(It & first,It last)
```

Передаёт управление seed с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 115–116

```
116 Вызывает seed(first,last)
```

<a id="sym-1738583"></a>

## boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 126 · function

```
boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(mersenne_twister_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
128 Вызывает seed(seq)
```

<a id="sym-1738584"></a>

## boost::random::mersenne_twister_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 133 · function

```
void boost::random::mersenne_twister_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает seed(default_seed)
```

<a id="sym-1738585"></a>

## boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 141 · function

```
boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(mersenne_twister_engine,UIntType,value)
```

AST · строки 141–156

```
147 Объявляет — const UIntType mask = (max)();
148 Записывает в x[0] значение value & mask
149 Цикл — for (i = 1; i < n; i++)
152   Записывает в x[i] значение (f * (x[i-1] ^ (x[i-1] >> (w-2))) + i) & mask
155 Вызывает normalize_state()
```

<a id="sym-1738586"></a>

## boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 161 · function

```
boost::random::mersenne_twister_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(mersenne_twister_engine,SeeqSeq,seq)
```

AST · строки 161–167

```
163 Вызывает detail::seed_array_int<w>(seq, x)
164 Записывает в i значение n
166 Вызывает normalize_state()
```

<a id="sym-1738587"></a>

## boost::random::mersenne_twister_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 171 · function

```
void boost::random::mersenne_twister_engine::seed(It & first,It last)
```

AST · строки 171–177

```
173 Вызывает detail::fill_array_int<w>(first, last, x)
174 Записывает в i значение n
176 Вызывает normalize_state()
```

<a id="sym-1738588"></a>

## boost::random::mersenne_twister_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 180 · function

```
BOOST_CONSTEXPR result_type min boost::random::mersenne_twister_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 180–181

```
181 Возвращает 0
```

<a id="sym-1738589"></a>

## boost::random::mersenne_twister_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 183 · function

```
BOOST_CONSTEXPR result_type max boost::random::mersenne_twister_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 183–184

```
184 Возвращает boost::low_bits_mask_t<w>::sig_bits
```

<a id="sym-1738590"></a>

## boost::random::mersenne_twister_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 187 · prototype

```
result_type boost::random::mersenne_twister_engine::operator ()()
```

Комментарий исходника

```
Produces the next value of the generator.
```

<a id="sym-1738591"></a>

## boost::random::mersenne_twister_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 191 · function

```
void boost::random::mersenne_twister_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 191–192

```
192 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738592"></a>

## boost::random::mersenne_twister_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 203 · function

```
void boost::random::mersenne_twister_engine::discard(boost::uintmax_t z)
```

AST · строки 203–215

```
205 Ветка препроцессора — #ifndef BOOST_RANDOM_MERSENNE_TWISTER_DISCARD_THRESHOLD
206   Операция — #define BOOST_RANDOM_MERSENNE_TWISTER_DISCARD_THRESHOLD 10000000
208 Если (z > BOOST_RANDOM_MERSENNE_TWISTER_DISCARD_THRESHOLD)
209   Вызывает discard_many(z)
210 Иначе
211   Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
212     Вызывает (*this)()
```

<a id="sym-1738593"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 221 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const mersenne_twister_engine & mt)
```

AST · строки 221–226

```
224 Вызывает mt.print(os)
225 Возвращает os
```

<a id="sym-1738594"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 231 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,mersenne_twister_engine & mt)
```

AST · строки 231–241

```
234 Цикл — for(std::size_t j = 0; j < mt.state_size; ++j)
235   Операция — is >> mt.x[j] >> std::ws
239 Записывает в mt.i значение mt.state_size
240 Возвращает is
```

<a id="sym-1738595"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 248 · function

```
bool boost::random::operator ==(const mersenne_twister_engine & x_,const mersenne_twister_engine & y_)
```

AST · строки 248–253

```
251 Если (x_.i < y_.i)
251   Возвращает x_.equal_imp(y_)
252 Иначе
252   Возвращает y_.equal_imp(x_)
```

<a id="sym-1738596"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 258 · function

```
bool boost::random::operator !=(const mersenne_twister_engine & x_,const mersenne_twister_engine & y_)
```

AST · строки 258–260

```
260 Возвращает !(x_ == y_)
```

<a id="sym-1738597"></a>

## boost::random::mersenne_twister_engine::twist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 265 · prototype

```
void boost::random::mersenne_twister_engine::twist()
```

[Разбор связанной реализации](symbols-1739.md#sym-1738629)

<a id="sym-1738598"></a>

## boost::random::mersenne_twister_engine::equal_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 275 · function

```
bool boost::random::mersenne_twister_engine::equal_imp(const mersenne_twister_engine & other) const
```

AST · строки 275–287

```
277 Объявляет — UIntType back[n];
278 Объявляет — std::size_t offset = other.i - i;
279 Цикл — for(std::size_t j = 0; j + offset < n; ++j)
280   Если (x[j] != other.x[j+offset])
281     Возвращает false
282 Вызывает rewind(&back[n-1], offset)
283 Цикл — for(std::size_t j = 0; j < offset; ++j)
284   Если (back[j + n - offset] != other.x[j])
285     Возвращает false
286 Возвращает true
```

<a id="sym-1738599"></a>

## boost::random::mersenne_twister_engine::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 294 · function

```
void boost::random::mersenne_twister_engine::print(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 294–307

```
296 Объявляет — UIntType data[n];
297 Цикл — for(std::size_t j = 0; j < i; ++j)
298   Записывает в data[j + n - i] значение x[j]
300 Если (i != n)
301   Вызывает rewind(&data[n - i - 1], n - i)
303 Операция — os << data[0]
304 Цикл — for(std::size_t j = 1; j < n; ++j)
305   Операция — os << ' ' << data[j]
```

<a id="sym-1738600"></a>

## boost::random::mersenne_twister_engine::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 313 · function

```
void boost::random::mersenne_twister_engine::rewind(UIntType * last,std::size_t z) const
```

AST · строки 313–334

```
315 Объявляет — const UIntType upper_mask = (~static_cast<UIntType>(0)) << r;
316 Объявляет — const UIntType lower_mask = ~upper_mask;
317 Объявляет — UIntType y0 = x[m-1] ^ x[n-1];
318 Если (y0 & (static_cast<UIntType>(1) << (w-1)))
319   Записывает в y0 значение ((y0 ^ a) << 1) | 1
320 Иначе
321   Записывает в y0 значение y0 << 1
323 Цикл — for(std::size_t sz = 0; sz < z; ++sz)
324   Объявляет — UIntType y1 = rewind_find(last, sz, m-1) ^ rewind_find(last, sz, n-1);
326   Если (y1 & (static_cast<UIntType>(1) << (w-1)))
327     Записывает в y1 значение ((y1 ^ a) << 1) | 1
328   Иначе
329     Записывает в y1 значение y1 << 1
331   Записывает в *(last - sz) значение (y0 & upper_mask) | (y1 & lower_mask)
332   Записывает в y0 значение y1
```

<a id="sym-1738601"></a>

## boost::random::mersenne_twister_engine::normalize_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 346 · function

```
void boost::random::mersenne_twister_engine::normalize_state()
```

AST · строки 346–363

```
348 Объявляет — const UIntType upper_mask = (~static_cast<UIntType>(0)) << r;
349 Объявляет — const UIntType lower_mask = ~upper_mask;
350 Объявляет — UIntType y0 = x[m-1] ^ x[n-1];
351 Если (y0 & (static_cast<UIntType>(1) << (w-1)))
352   Записывает в y0 значение ((y0 ^ a) << 1) | 1
353 Иначе
354   Записывает в y0 значение y0 << 1
356 Записывает в x[0] значение (x[0] & upper_mask) | (y0 & lower_mask)
359 Цикл — for(std::size_t j = 0; j < n; ++j)
360   Если (x[j] != 0)
360     Завершает вызов без значения
362 Записывает в x[0] значение static_cast<UIntType>(1) << (w-1)
```

<a id="sym-1738602"></a>

## boost::random::mersenne_twister_engine::rewind_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 371 · function

```
UIntType boost::random::mersenne_twister_engine::rewind_find(UIntType * last,std::size_t size,std::size_t j) const
```

AST · строки 371–379

```
373 Объявляет — std::size_t index = (j + n - size + n - 1) % n;
374 Если (index < n - size)
375   Возвращает x[index]
376 Иначе
377   Возвращает *(last - (n - 1 - index))
```

<a id="sym-1738603"></a>

## boost::random::mersenne_twister_engine::discard_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 390 · function

```
void boost::random::mersenne_twister_engine::discard_many(boost::uintmax_t z)
```

AST · строки 390–425

```
402 Объявляет — detail::polynomial phi = get_characteristic_polynomial();
405 Объявляет — detail::polynomial g = mod_pow_x(z, phi);
408 Объявляет — detail::polynomial h;
409 Объявляет — const std::size_t num_bits = w*n - r;
410 Цикл — for(std::size_t j = 0; j < num_bits * 2; ++j)
415   Если (i >= n)
415     Вызывает twist()
416   Записывает в h[2*num_bits - j - 1] значение x[i++] & UIntType(1)
419 Объявляет — detail::polynomial gh = g * h;
420 Объявляет — detail::polynomial result;
421 Цикл — for(std::size_t j = 0; j <= num_bits; ++j)
422   Записывает в result[j] значение gh[2*num_bits - j - 1]
424 Вызывает reconstruct_state(result)
```

<a id="sym-1738604"></a>

## boost::random::mersenne_twister_engine::get_characteristic_polynomial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 426 · function

```
detail::polynomial boost::random::mersenne_twister_engine::get_characteristic_polynomial()
```

AST · строки 426–456

```
428 Объявляет — const std::size_t num_bits = w*n - r;
429 Объявляет — detail::polynomial helper;
430 Записывает в helper[num_bits - 1] значение 1
431 Объявляет — mersenne_twister_engine tmp;
432 Вызывает tmp.reconstruct_state(helper)
435 Цикл — for(std::size_t j = 0; j < num_bits; ++j)
436   Если (tmp.i >= n)
436     Вызывает tmp.twist()
437   Если (j == num_bits - 1)
438     Вызывает assert((tmp.x[tmp.i] & 1) == 1)
439   Иначе
440     Вызывает assert((tmp.x[tmp.i] & 1) == 0)
441   Операция — ++tmp.i
443 Объявляет — detail::polynomial phi;
444 Записывает в phi[num_bits] значение 1
445 Объявляет — detail::polynomial next_bits = tmp.as_polynomial(num_bits);
446 Цикл — for(std::size_t j = 0; j < num_bits; ++j)
447   Объявляет — int val = next_bits[j] ^ phi[num_bits-j-1];
448   Записывает в phi[num_bits-j-1] значение val
449   Если (val)
450     Цикл — for(std::size_t k = j + 1; k < num_bits; ++k)
451       Обновляет phi[num_bits-k-1] операцией ^= с next_bits[k-j-1]
455 Возвращает phi
```

<a id="sym-1738605"></a>

## boost::random::mersenne_twister_engine::as_polynomial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 457 · function

```
detail::polynomial boost::random::mersenne_twister_engine::as_polynomial(std::size_t size)
```

AST · строки 457–464

```
458 Объявляет — detail::polynomial result;
459 Цикл — for(std::size_t j = 0; j < size; ++j)
460   Если (i >= n)
460     Вызывает twist()
461   Записывает в result[j] значение x[i++] & UIntType(1)
463 Возвращает result
```

<a id="sym-1738606"></a>

## boost::random::mersenne_twister_engine::reconstruct_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 465 · function

```
void boost::random::mersenne_twister_engine::reconstruct_state(const detail::polynomial & p)
```

AST · строки 465–484

```
467 Объявляет — const UIntType upper_mask = (~static_cast<UIntType>(0)) << r;
468 Объявляет — const UIntType lower_mask = ~upper_mask;
469 Объявляет — const std::size_t num_bits = w*n - r;
470 Цикл — for(std::size_t j = num_bits - n + 1; j <= num_bits; ++j)
471   Записывает в x[j % n] значение p[j]
473 Объявляет — UIntType y0 = 0;
474 Цикл — for(std::size_t j = num_bits + 1; j >= n - 1; --j)
475   Объявляет — UIntType y1 = x[j % n] ^ x[(j + m) % n];
476   Если (p[j - n + 1])
477     Записывает в y1 значение (y1 ^ a) << UIntType(1) | UIntType(1)
478   Иначе
479     Записывает в y1 значение y1 << UIntType(1)
480   Записывает в x[(j + 1) % n] значение (y0 & upper_mask) | (y1 & lower_mask)
481   Записывает в y0 значение y1
483 Записывает в i значение 0
```

<a id="sym-1738607"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 505 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,word_size)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738608"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 506 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,state_size)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738609"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 507 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,shift_size)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738610"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 508 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,mask_bits)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738611"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 509 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,xor_mask)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738612"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 510 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,tempering_u)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738613"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 511 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,tempering_d)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738614"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 512 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,tempering_s)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738615"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 513 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,tempering_b)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738616"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 514 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,tempering_t)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738617"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 515 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,tempering_c)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738618"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 516 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,tempering_l)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738619"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 517 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,initialization_multiplier)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738620"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 518 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,default_seed)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738621"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 519 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,parameter_a)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738622"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 520 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,output_u)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738623"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 521 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,output_s)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738624"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 522 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,output_b)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738625"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 523 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,output_t)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738626"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 524 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(UIntType,output_c)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738627"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 525 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(std::size_t,output_l)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738628"></a>

## boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 526 · prototype

```
boost::random::BOOST_RANDOM_MT_DEFINE_CONSTANT(bool,has_fixed_range)
```

[Одноимённые определения макроса](macros.md#macro-129)

<a id="sym-1738629"></a>

## boost::random::mersenne_twister_engine::twist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 536 · function

```
void boost::random::mersenne_twister_engine::twist()
```

AST · строки 536–574

```
538 Объявляет — const UIntType upper_mask = (~static_cast<UIntType>(0)) << r;
539 Объявляет — const UIntType lower_mask = ~upper_mask;
541 Объявляет — const std::size_t unroll_factor = 6;
542 Объявляет — const std::size_t unroll_extra1 = (n-m) % unroll_factor;
543 Объявляет — const std::size_t unroll_extra2 = (m-1) % unroll_factor;
547 Цикл — for(std::size_t j = 0; j < n-m-unroll_extra1; j++)
548   Объявляет — UIntType y = (x[j] & upper_mask) | (x[j+1] & lower_mask);
549   Записывает в x[j] значение x[j+m] ^ (y >> 1) ^ ((x[j+1]&1) * a)
553 Цикл — for(std::size_t j = n-m-unroll_extra1; j < n-m; j++)
554   Объявляет — UIntType y = (x[j] & upper_mask) | (x[j+1] & lower_mask);
555   Записывает в x[j] значение x[j+m] ^ (y >> 1) ^ ((x[j+1]&1) * a)
559 Цикл — for(std::size_t j = n-m; j < n-1-unroll_extra2; j++)
560   Объявляет — UIntType y = (x[j] & upper_mask) | (x[j+1] & lower_mask);
561   Записывает в x[j] значение x[j-(n-m)] ^ (y >> 1) ^ ((x[j+1]&1) * a)
565 Цикл — for(std::size_t j = n-1-unroll_extra2; j < n-1; j++)
566   Объявляет — UIntType y = (x[j] & upper_mask) | (x[j+1] & lower_mask);
567   Записывает в x[j] значение x[j-(n-m)] ^ (y >> 1) ^ ((x[j+1]&1) * a)
571 Объявляет — UIntType y = (x[n-1] & upper_mask) | (x[0] & lower_mask);
572 Записывает в x[n-1] значение x[m-1] ^ (y >> 1) ^ ((x[0]&1) * a)
573 Записывает в i значение 0
```

<a id="sym-1738630"></a>

## boost::random::mersenne_twister_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 584 · function

```
boost::random::mersenne_twister_engine::operator ()()
```

AST · строки 584–596

```
586 Если (i == n)
587   Вызывает twist()
589 Объявляет — UIntType z = x[i];
590 Операция — ++i
591 Обновляет z операцией ^= с ((z >> u) & d)
592 Обновляет z операцией ^= с ((z << s) & b)
593 Обновляет z операцией ^= с ((z << t) & c)
594 Обновляет z операцией ^= с (z >> l)
595 Возвращает z
```

<a id="sym-1738631"></a>

## boost::random::mersenne_twister::mersenne_twister

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 647 · function

```
boost::random::mersenne_twister::mersenne_twister()
```

AST · строки 647–647

```
647 Пустое тело функции.
```

<a id="sym-1738632"></a>

## boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_GENERATOR_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 648 · function

```
boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_GENERATOR_CONSTRUCTOR(mersenne_twister,Gen,gen)
```

Передаёт управление seed с аргументами gen. Сам вызов записан как отдельная инструкция.

AST · строки 648–649

```
649 Вызывает seed(gen)
```

<a id="sym-1738633"></a>

## boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 650 · function

```
boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(mersenne_twister,UIntType,val)
```

Передаёт управление seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 650–651

```
651 Вызывает seed(val)
```

<a id="sym-1738634"></a>

## boost::random::mersenne_twister::mersenne_twister

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 653 · function

```
boost::random::mersenne_twister::mersenne_twister(It & first,It last)
```

AST · строки 653–653

```
653 Инициализирует — : base_type(first, last)
653 Пустое тело функции.
```

<a id="sym-1738635"></a>

## boost::random::mersenne_twister::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 654 · function

```
void boost::random::mersenne_twister::seed()
```

Передаёт управление base_type::seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 654–654

```
654 Вызывает base_type::seed()
```

<a id="sym-1738636"></a>

## boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_GENERATOR_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 655 · function

```
boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_GENERATOR_SEED(mersenne_twister,Gen,gen)
```

AST · строки 655–659

```
657 Объявляет — detail::generator_seed_seq<Gen> seq(gen);
658 Вызывает base_type::seed(seq)
```

<a id="sym-1738637"></a>

## boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 660 · function

```
boost::random::mersenne_twister::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(mersenne_twister,UIntType,val)
```

Передаёт управление base_type::seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 660–661

```
661 Вызывает base_type::seed(val)
```

<a id="sym-1738638"></a>

## boost::random::mersenne_twister::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mersenne_twister.hpp, строка 663 · function

```
void boost::random::mersenne_twister::seed(It & first,It last)
```

Передаёт управление base_type::seed с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 663–663

```
663 Вызывает base_type::seed(first, last)
```

<a id="sym-1738639"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 63 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(std::uint64_t,mixmax_min=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738640"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 64 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(std::uint64_t,mixmax_max=((1ULL<<61)-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738641"></a>

## boost::random::mixmax_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 65 · function

```
BOOST_STATIC_CONSTEXPR result_type min boost::random::mixmax_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 65–65

```
65 Возвращает mixmax_min
```

<a id="sym-1738642"></a>

## boost::random::mixmax_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 66 · function

```
BOOST_STATIC_CONSTEXPR result_type max boost::random::mixmax_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 66–66

```
66 Возвращает mixmax_max
```

<a id="sym-1738643"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 68 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(int,N=Ndim)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738644"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 70 · prototype

```
boost::random::mixmax_engine::mixmax_engine()
```

[Разбор связанной реализации](symbols-1739.md#sym-1738670)

Комментарий исходника

```
CONSTRUCTORS:
```

<a id="sym-1738645"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 71 · prototype

```
boost::random::mixmax_engine::mixmax_engine(std::uint64_t)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738671)

<a id="sym-1738646"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 72 · prototype

```
boost::random::mixmax_engine::mixmax_engine(uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738672)

<a id="sym-1738647"></a>

## boost::random::mixmax_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 73 · function

```
void boost::random::mixmax_engine::seed(std::uint64_t seedval=default_seed)
```

AST · строки 73–73

```
73 Вызывает seed_uniquestream( &S, 0, 0, (uint32_t)(seedval>>32), (uint32_t)seedval )
```

<a id="sym-1738648"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 86 · function

```
boost::random::mixmax_engine::mixmax_engine(It & first,It last)
```

Передаёт управление seed с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает seed(first,last)
```

<a id="sym-1738649"></a>

## boost::random::mixmax_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 87 · function

```
boost::random::mixmax_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(mixmax_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает seed(seq)
```

<a id="sym-1738650"></a>

## boost::random::mixmax_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 91 · function

```
void boost::random::mixmax_engine::seed(It & first,It last)
```

AST · строки 91–95

```
92 Объявляет — uint32_t v[4];
93 Вызывает detail::fill_array_int<32>(first, last, v)
94 Вызывает seed_uniquestream( &S, v[0], v[1], v[2], v[3])
```

<a id="sym-1738651"></a>

## boost::random::mixmax_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 97 · function

```
boost::random::mixmax_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(mixmax_engine,SeeqSeq,seq)
```

AST · строки 97–101

```
98 Объявляет — uint32_t v[4];
99 Вызывает detail::seed_array_int<32>(seq, v)
100 Вызывает seed_uniquestream( &S, v[0], v[1], v[2], v[3])
```

<a id="sym-1738652"></a>

## boost::random::mixmax_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 104 · function

```
std::uint64_t boost::random::mixmax_engine::operator ()()
```

AST · строки 104–112

```
105 Если (S.counter<=(Ndim-1) )
106   Возвращает S.V[S.counter++]
107 Иначе
108   Записывает в S.sumtot значение iterate_raw_vec(S.V.data(), S.sumtot)
109   Записывает в S.counter значение 2
110   Возвращает S.V[1]
```

<a id="sym-1738653"></a>

## boost::random::mixmax_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 116 · function

```
void boost::random::mixmax_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738654"></a>

## boost::random::mixmax_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 118 · function

```
void boost::random::mixmax_engine::discard(std::uint64_t nsteps)
```

AST · строки 118–118

```
118 Цикл — for(std::uint64_t j = 0; j < nsteps; ++j)
118   Вызывает (*this)()
```

<a id="sym-1738655"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 123 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & ost,const mixmax_engine & me)
```

AST · строки 123–131

```
124 Операция — ost << Ndim << " " << me.S.counter << " " << me.S.sumtot << " "
125 Цикл — for (int j=0; (j< (Ndim) ); j++)
126   Операция — ost << (std::uint64_t)me.S.V[j] << " "
128 Операция — ost << "\n"
129 Вызывает ost.flush()
130 Возвращает ost
```

<a id="sym-1738656"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 136 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & in,mixmax_engine & me)
```

AST · строки 136–154

```
138 Объявляет — std::array<std::uint64_t, Ndim> vec;
139 Объявляет — std::uint64_t sum=0, savedsum=0, counter=0;
140 Операция — in >> counter >> std::ws
141 Вызывает BOOST_ASSERT(counter==Ndim)
142 Операция — in >> counter >> std::ws
143 Операция — in >> savedsum >> std::ws
144 Цикл — for(int j=0;j<Ndim;j++)
145   Операция — in >> std::ws >> vec[j]
146   Записывает в sum значение me.MOD_MERSENNE(sum+vec[j])
148 Если (sum == savedsum && counter>0 && counter<Ndim)
149   Записывает в me.S.V значение vec
149   Записывает в me.S.counter значение counter
149   Записывает в me.S.sumtot значение savedsum
150 Иначе
151   Вызывает in.setstate(std::ios::failbit)
153 Возвращает in
```

<a id="sym-1738657"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 156 · function

```
bool boost::random::operator ==(const mixmax_engine & x,const mixmax_engine & y)
```

AST · строки 156–157

```
157 Возвращает x.S.counter==y.S.counter && x.S.sumtot==y.S.sumtot && x.S.V==y.S.V
```

<a id="sym-1738658"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 158 · function

```
bool boost::random::operator !=(const mixmax_engine & x,const mixmax_engine & y)
```

AST · строки 158–159

```
159 Возвращает !operator==(x,y)
```

<a id="sym-1738659"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 163 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(int,BITS=61)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738660"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 164 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(std::uint64_t,M61=2305843009213693951ULL)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738661"></a>

## boost::random::mixmax_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 165 · prototype

```
boost::random::mixmax_engine::BOOST_STATIC_CONSTANT(std::uint64_t,default_seed=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738662"></a>

## boost::random::mixmax_engine::MOD_MERSENNE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 166 · function

```
std::uint64_t boost::random::mixmax_engine::MOD_MERSENNE(std::uint64_t k)
```

AST · строки 166–166

```
166 Возвращает ((((k)) & M61) + (((k)) >> BITS) )
```

<a id="sym-1738663"></a>

## boost::random::mixmax_engine::MULWU

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 167 · prototype

```
std::uint64_t boost::random::mixmax_engine::MULWU(std::uint64_t k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1738664"></a>

## boost::random::mixmax_engine::seed_vielbein

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 168 · prototype

```
void boost::random::mixmax_engine::seed_vielbein(rng_state_t * X,unsigned int i)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738675)

<a id="sym-1738665"></a>

## boost::random::mixmax_engine::seed_uniquestream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 169 · prototype

```
void boost::random::mixmax_engine::seed_uniquestream(rng_state_t * Xin,uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738676)

<a id="sym-1738666"></a>

## boost::random::mixmax_engine::iterate_raw_vec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 170 · prototype

```
std::uint64_t boost::random::mixmax_engine::iterate_raw_vec(std::uint64_t * Y,std::uint64_t sumtotOld)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738674)

<a id="sym-1738667"></a>

## boost::random::mixmax_engine::apply_bigskip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 171 · prototype

```
std::uint64_t boost::random::mixmax_engine::apply_bigskip(std::uint64_t * Vout,std::uint64_t * Vin,uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738677)

<a id="sym-1738668"></a>

## boost::random::mixmax_engine::modadd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 172 · prototype

```
std::uint64_t boost::random::mixmax_engine::modadd(std::uint64_t foo,std::uint64_t bar)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738679)

<a id="sym-1738669"></a>

## boost::random::mixmax_engine::fmodmulM61

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 173 · prototype

```
std::uint64_t boost::random::mixmax_engine::fmodmulM61(std::uint64_t cum,std::uint64_t s,std::uint64_t a)
```

[Разбор связанной реализации](symbols-1739.md#sym-1738678)

<a id="sym-1738670"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 176 · function

```
boost::random::mixmax_engine::mixmax_engine()
```

Передаёт управление seed_uniquestream с аргументами  &S, 0, 0, 0, default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 176–180

```
179 Вызывает seed_uniquestream( &S, 0, 0, 0, default_seed)
```

<a id="sym-1738671"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 182 · function

```
boost::random::mixmax_engine::mixmax_engine(std::uint64_t seedval)
```

AST · строки 182–185

```
184 Вызывает seed_uniquestream( &S, 0, 0, (uint32_t)(seedval>>32), (uint32_t)seedval )
```

<a id="sym-1738672"></a>

## boost::random::mixmax_engine::mixmax_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 187 · function

```
boost::random::mixmax_engine::mixmax_engine(uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

Передаёт управление seed_uniquestream с аргументами  &S, clusterID, machineID, runID, streamID . Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает seed_uniquestream( &S, clusterID, machineID, runID, streamID )
```

<a id="sym-1738673"></a>

## boost::random::mixmax_engine::MULWU

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 192 · function

```
uint64_t boost::random::mixmax_engine::MULWU(uint64_t k)
```

AST · строки 192–192

```
192 Возвращает (( (k)<<(SPECIALMUL) & M61) ^ ( (k) >> (BITS-SPECIALMUL)) )
```

<a id="sym-1738674"></a>

## boost::random::mixmax_engine::iterate_raw_vec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 194 · function

```
std::uint64_t boost::random::mixmax_engine::iterate_raw_vec(std::uint64_t * Y,std::uint64_t sumtotOld)
```

AST · строки 194–208

```
196 Объявляет — std::uint64_t tempP=0, tempV=sumtotOld;
197 Записывает в Y[0] значение tempV
198 Объявляет — std::uint64_t sumtot = Y[0], ovflow = 0;
199 Цикл — for (int i=1; i<Ndim; i++)
200   Объявляет — std::uint64_t tempPO = MULWU(tempP);
201   Записывает в tempV значение (tempV+tempPO)
202   Записывает в tempP значение modadd(tempP, Y[i])
203   Записывает в tempV значение modadd(tempV, tempP)
204   Записывает в Y[i] значение tempV
205   Обновляет sumtot операцией += с tempV
205   Если (sumtot < tempV)
205     Операция — ovflow++
207 Возвращает MOD_MERSENNE(MOD_MERSENNE(sumtot) + (ovflow <<3 ))
```

<a id="sym-1738675"></a>

## boost::random::mixmax_engine::seed_vielbein

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 210 · function

```
void boost::random::mixmax_engine::seed_vielbein(rng_state_t * X,unsigned int index)
```

AST · строки 210–217

```
211 Цикл — for (int i=0; i < Ndim; i++)
212   Записывает в X->V[i] значение 0
214 Если (index<Ndim)
214   Записывает в X->V[index] значение 1
214 Иначе
214   Записывает в X->V[0] значение 1
215 Записывает в X->counter значение Ndim
216 Записывает в X->sumtot значение 1
```

<a id="sym-1738676"></a>

## boost::random::mixmax_engine::seed_uniquestream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 220 · function

```
void boost::random::mixmax_engine::seed_uniquestream(rng_state_t * Xin,uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

AST · строки 220–224

```
221 Вызывает seed_vielbein(Xin,0)
222 Записывает в Xin->sumtot значение apply_bigskip(Xin->V.data(), Xin->V.data(), clusterID, machineID, runID, streamID )
223 Записывает в Xin->counter значение 1
```

<a id="sym-1738677"></a>

## boost::random::mixmax_engine::apply_bigskip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 227 · function

```
std::uint64_t boost::random::mixmax_engine::apply_bigskip(std::uint64_t * Vout,std::uint64_t * Vin,uint32_t clusterID,uint32_t machineID,uint32_t runID,uint32_t streamID)
```

AST с фрагментами · строки 227–286

```
249 Объявляет — const std::uint64_t skipMat17[128][17] = #include "boost/random/detail/mixmax_skip_N17.ipp" ;
253 Объявляет — const std::uint64_t* skipMat[128];
254 Вызывает BOOST_ASSERT(Ndim==17)
255 Цикл — for (int i=0; i<128; i++)
255   Записывает в skipMat[i] значение skipMat17[i]
257 Объявляет — uint32_t IDvec[4] = {streamID, runID, machineID, clusterID};
258 Объявляет — std::uint64_t Y[Ndim], cum[Ndim];
259 Объявляет — std::uint64_t sumtot=0;
261 Цикл — for (int i=0; i<Ndim; i++)
261   Записывает в Y[i] значение Vin[i]
261   Записывает в sumtot значение modadd( sumtot, Vin[i])
261 Операция — ;
262 Цикл — for (int IDindex=0; IDindex<4; IDindex++)
263   Объявляет — uint32_t id=IDvec[IDindex];
264   Объявляет — int r = 0;
265   Цикл с условием — while (id)
266     Если (id & 1)
267       Объявляет — std::uint64_t* rowPtr = (std::uint64_t*)skipMat[r + IDindex*8*sizeof(uint32_t)];
268       Цикл — for (int i=0; i<Ndim; i++)
268         Записывает в cum[i] значение 0
269       Цикл — for (int j=0; j<Ndim; j++)
271         Объявляет — std::uint64_t coeff = rowPtr[j];
272         Цикл — for (int i =0; i<Ndim; i++)
273           Записывает в cum[i] значение fmodmulM61( cum[i], coeff , Y[i] )
275         Записывает в sumtot значение iterate_raw_vec(Y, sumtot)
277       Записывает в sumtot значение 0
278       Цикл — for (int i=0; i<Ndim; i++)
278         Записывает в Y[i] значение cum[i]
278         Записывает в sumtot значение modadd( sumtot, cum[i])
278       Операция — ;
280     Записывает в id значение (id >> 1)
280     Операция — r++
283 Записывает в sumtot значение 0
284 Цикл — for (int i=0; i<Ndim; i++)
284   Записывает в Vout[i] значение Y[i]
284   Записывает в sumtot значение modadd( sumtot, Y[i])
284 Операция — ;
285 Возвращает (sumtot)
```

<a id="sym-1738678"></a>

## boost::random::mixmax_engine::fmodmulM61

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 288 · function

```
std::uint64_t boost::random::mixmax_engine::fmodmulM61(std::uint64_t cum,std::uint64_t s,std::uint64_t a)
```

AST · строки 288–301

```
290 Объявляет — const std::uint64_t MASK32=0xFFFFFFFFULL;
291 Объявляет — std::uint64_t o,ph,pl,ah,al;
292 Записывает в o значение (s)*a
293 Записывает в ph значение ((s)>>32)
294 Записывает в pl значение (s) & MASK32
295 Записывает в ah значение a>>32
296 Записывает в al значение a & MASK32
297 Записывает в o значение (o & M61) + ((ph*ah)<<3) + ((ah*pl+al*ph + ((al*pl)>>32))>>29)
298 Обновляет o операцией += с cum
299 Записывает в o значение (o & M61) + ((o>>61))
300 Возвращает o
```

<a id="sym-1738679"></a>

## boost::random::mixmax_engine::modadd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/mixmax.hpp, строка 303 · function

```
std::uint64_t boost::random::mixmax_engine::modadd(std::uint64_t foo,std::uint64_t bar)
```

Возвращает результат MOD_MERSENNE с аргументами foo+bar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–305

```
304 Возвращает MOD_MERSENNE(foo+bar)
```

<a id="sym-1738680"></a>

## boost::random::negative_binomial_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 51 · function

```
boost::random::negative_binomial_distribution::param_type::param_type(IntType k_arg=1,RealType p_arg=RealType (0.5))
```

AST · строки 51–53

```
52 Инициализирует — : _k(k_arg), _p(p_arg)
53 Пустое тело функции.
```

<a id="sym-1738681"></a>

## boost::random::negative_binomial_distribution::param_type::k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 55 · function

```
IntType boost::random::negative_binomial_distribution::param_type::k() const
```

AST · строки 55–55

```
55 Возвращает _k
```

<a id="sym-1738682"></a>

## boost::random::negative_binomial_distribution::param_type::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 57 · function

```
RealType boost::random::negative_binomial_distribution::param_type::p() const
```

AST · строки 57–57

```
57 Возвращает _p
```

<a id="sym-1738683"></a>

## boost::random::negative_binomial_distribution::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 62 · function

```
std::basic_ostream<CharT,Traits> & boost::random::negative_binomial_distribution::operator <<(std::basic_ostream<CharT,Traits> & os,const param_type & parm)
```

AST · строки 62–67

```
65 Операция — os << parm._p << " " << parm._k
66 Возвращает os
```

<a id="sym-1738684"></a>

## boost::random::negative_binomial_distribution::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 72 · function

```
std::basic_istream<CharT,Traits> & boost::random::negative_binomial_distribution::operator >>(std::basic_istream<CharT,Traits> & is,param_type & parm)
```

AST · строки 72–76

```
74 Операция — is >> parm._p >> std::ws >> parm._k
75 Возвращает is
```

<a id="sym-1738685"></a>

## boost::random::negative_binomial_distribution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 79 · function

```
bool boost::random::negative_binomial_distribution::operator ==(const param_type & lhs,const param_type & rhs)
```

AST · строки 79–82

```
81 Возвращает lhs._k == rhs._k && lhs._p == rhs._p
```

<a id="sym-1738686"></a>

## boost::random::negative_binomial_distribution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 84 · function

```
bool boost::random::negative_binomial_distribution::operator !=(const param_type & lhs,const param_type & rhs)
```

AST · строки 84–87

```
86 Возвращает !(lhs == rhs)
```

<a id="sym-1738687"></a>

## boost::random::negative_binomial_distribution::negative_binomial_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 99 · function

```
boost::random::negative_binomial_distribution::negative_binomial_distribution(IntType k_arg=1,RealType p_arg=RealType (0.5))
```

AST · строки 99–102

```
101 Инициализирует — : _k(k_arg), _p(p_arg)
102 Пустое тело функции.
```

<a id="sym-1738688"></a>

## boost::random::negative_binomial_distribution::negative_binomial_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 108 · function

```
boost::random::negative_binomial_distribution::negative_binomial_distribution(const param_type & parm)
```

AST · строки 108–110

```
109 Инициализирует — : _k(parm.k()), _p(parm.p())
110 Пустое тело функции.
```

<a id="sym-1738689"></a>

## boost::random::negative_binomial_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 117 · function

```
IntType boost::random::negative_binomial_distribution::operator ()(URNG & urng) const
```

AST · строки 117–122

```
119 Объявляет — gamma_distribution<RealType> gamma(_k, (1-_p)/_p);
120 Объявляет — poisson_distribution<IntType, RealType> poisson(gamma(urng));
121 Возвращает poisson(urng)
```

<a id="sym-1738690"></a>

## boost::random::negative_binomial_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 129 · function

```
IntType boost::random::negative_binomial_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 129–132

```
131 Возвращает negative_binomial_distribution(parm)(urng)
```

<a id="sym-1738691"></a>

## boost::random::negative_binomial_distribution::k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 135 · function

```
IntType boost::random::negative_binomial_distribution::k() const
```

AST · строки 135–135

```
135 Возвращает _k
```

<a id="sym-1738692"></a>

## boost::random::negative_binomial_distribution::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 137 · function

```
RealType boost::random::negative_binomial_distribution::p() const
```

AST · строки 137–137

```
137 Возвращает _p
```

<a id="sym-1738693"></a>

## boost::random::negative_binomial_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 140 · function

```
IntType min boost::random::negative_binomial_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 140–140

```
140 Возвращает 0
```

<a id="sym-1738694"></a>

## boost::random::negative_binomial_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 142 · function

```
IntType max boost::random::negative_binomial_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 142–143

```
143 Возвращает (std::numeric_limits<IntType>::max)()
```

<a id="sym-1738695"></a>

## boost::random::negative_binomial_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 146 · function

```
param_type boost::random::negative_binomial_distribution::param() const
```

Возвращает результат param_type с аргументами _k, _p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает param_type(_k, _p)
```

<a id="sym-1738696"></a>

## boost::random::negative_binomial_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 148 · function

```
void boost::random::negative_binomial_distribution::param(const param_type & parm)
```

AST · строки 148–152

```
150 Записывает в _k значение parm.k()
151 Записывает в _p значение parm.p()
```

<a id="sym-1738697"></a>

## boost::random::negative_binomial_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 158 · function

```
void boost::random::negative_binomial_distribution::reset()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1738698"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 164 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const negative_binomial_distribution & bd)
```

AST · строки 164–169

```
167 Операция — os << bd.param()
168 Возвращает os
```

<a id="sym-1738699"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 174 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,negative_binomial_distribution & bd)
```

AST · строки 174–179

```
177 Вызывает bd.read(is)
178 Возвращает is
```

<a id="sym-1738700"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 184 · function

```
bool boost::random::operator ==(const negative_binomial_distribution & lhs,const negative_binomial_distribution & rhs)
```

AST · строки 184–188

```
187 Возвращает lhs._k == rhs._k && lhs._p == rhs._p
```

<a id="sym-1738701"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 191 · function

```
bool boost::random::operator !=(const negative_binomial_distribution & lhs,const negative_binomial_distribution & rhs)
```

AST · строки 191–195

```
194 Возвращает !(lhs == rhs)
```

<a id="sym-1738702"></a>

## boost::random::negative_binomial_distribution::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/negative_binomial_distribution.hpp, строка 202 · function

```
void boost::random::negative_binomial_distribution::read(std::basic_istream<CharT,Traits> & is)
```

AST · строки 202–207

```
203 Объявляет — param_type parm;
204 Если (is >> parm)
205   Вызывает param(parm)
```

<a id="sym-1738703"></a>

## boost::random::qrng_detail::nb2::bitset_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 27 · function

```
DynamicBitset::size_type boost::random::qrng_detail::nb2::bitset_log2(const DynamicBitset & v)
```

AST · строки 27–36

```
29 Если (v.none())
30   Вызывает boost::throw_exception( std::invalid_argument("bitset_log2") )
32 Объявляет — typename DynamicBitset::size_type hibit = v.size() - 1;
33 Цикл с условием — while (!v.test(hibit))
34   Операция — --hibit
35 Возвращает hibit
```

<a id="sym-1738704"></a>

## boost::random::qrng_detail::nb2::modulo2_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 41 · function

```
void boost::random::qrng_detail::nb2::modulo2_multiply(PolynomialT P,DynamicBitset & v,DynamicBitset & pt)
```

AST · строки 41–47

```
43 Вызывает pt.reset()
44 Цикл — for (; P; P >>= 1, v <<= 1)
45   Если (P & 1)
45     Обновляет pt операцией ^= с v
46 Вызывает pt.swap(v)
```

<a id="sym-1738705"></a>

## boost::random::qrng_detail::nb2::calculate_v

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 55 · function

```
void boost::random::qrng_detail::nb2::calculate_v(const DynamicBitset & pb,typename DynamicBitset::size_type kj,typename DynamicBitset::size_type pb_degree,DynamicBitset & v)
```

AST · строки 55–85

```
60 Операция — typedef typename DynamicBitset::size_type size_type;
64 Объявляет — size_type r = 0;
65 Цикл — for ( ; r != kj; ++r)
66   Вызывает v.reset(r)
71 Цикл — for ( ; r < pb_degree; ++r)
72   Вызывает v.set(r)
76 Цикл — for ( ; r != v.size(); ++r)
78   Объявляет — bool term = false;
79   Цикл — for (typename DynamicBitset::size_type k = 0; k < pb_degree; ++k)
81     Обновляет term операцией ^= с pb.test(k) & v[r + k - pb_degree]
83   Записывает в v[r] значение term
```

<a id="sym-1738706"></a>

## boost::random::qrng_detail::niederreiter_base2_lattice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 95 · prototype

```
boost::random::qrng_detail::niederreiter_base2_lattice::BOOST_STATIC_CONSTANT(unsigned,bit_count=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738707"></a>

## boost::random::qrng_detail::niederreiter_base2_lattice::niederreiter_base2_lattice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 101 · function

```
boost::random::qrng_detail::niederreiter_base2_lattice::niederreiter_base2_lattice(std::size_t dimension)
```

Передаёт управление resize с аргументами dimension. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает resize(dimension)
```

<a id="sym-1738708"></a>

## boost::random::qrng_detail::niederreiter_base2_lattice::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 106 · function

```
void boost::random::qrng_detail::niederreiter_base2_lattice::resize(std::size_t dimension)
```

AST · строки 106–191

```
108 Операция — typedef boost::dynamic_bitset<> bitset_type;
110 Вызывает dimension_assert("Niederreiter base 2", dimension, Nb2Table::max_dimension)
113 Объявляет — container_type cj(bit_count * dimension);
116 Объявляет — bitset_type v, pb, tmp;
119 Цикл — for (std::size_t dim = 0; dim != dimension; ++dim)
121   Объявляет — const typename Nb2Table::value_type poly = Nb2Table::polynomial(dim);
122   Если (poly > (std::numeric_limits<value_type>::max)())
123     Вызывает boost::throw_exception( std::range_error("niederreiter_base2: polynomial value outside the given value type range") )
126   Объявляет — const unsigned degree = qrng_detail::msb(poly);
127   Объявляет — const unsigned space_required = degree * ((bit_count / degree) + 1);
129   Вызывает v.resize(degree + bit_count - 1)
138   Вызывает pb.resize(space_required)
138   Вызывает tmp.resize(space_required)
140   Объявляет — typename bitset_type::size_type kj, pb_degree = 0;
141   Вызывает pb.reset()
142   Вызывает pb.set(pb_degree)
144   Объявляет — value_type j = high_bit_mask_t<bit_count - 1>::high_bit;
145   Тело цикла — do
151     Записывает в kj значение pb_degree
156     Вызывает nb2::modulo2_multiply(poly, pb, tmp)
157     Обновляет pb_degree операцией += с degree
158     Если (pb_degree >= pb.size())
161       Записывает в pb_degree значение nb2::bitset_log2(pb)
166     Вызывает nb2::calculate_v(pb, kj, pb_degree, v)
173     Цикл — for (unsigned u = 0; j && u != degree; ++u, j >>= 1)
181       Цикл — for (unsigned r = 0; r != bit_count; ++r)
182         Объявляет — value_type& num = cj[dimension * r + dim];
184         Записывает в num значение (num & ~j) | (-v[r + u] & j)
145   Условие продолжения — (j != 0)
190 Вызывает bits.swap(cj)
```

<a id="sym-1738709"></a>

## boost::random::qrng_detail::niederreiter_base2_lattice::iter_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 193 · function

```
container_type::const_iterator boost::random::qrng_detail::niederreiter_base2_lattice::iter_at(std::size_t n) const
```

AST · строки 193–197

```
195 Вызывает BOOST_ASSERT(!(n > bits.size()))
196 Возвращает bits.begin() + n
```

<a id="sym-1738710"></a>

## boost::random::niederreiter_base2_engine::niederreiter_base2_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 247 · function

```
boost::random::niederreiter_base2_engine::niederreiter_base2_engine(std::size_t s)
```

AST · строки 247–249

```
248 Инициализирует — : base_t(s)
249 Пустое тело функции.
```

<a id="sym-1738711"></a>

## boost::random::niederreiter_base2_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 258 · function

```
BOOST_CONSTEXPR result_type min boost::random::niederreiter_base2_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 258–259

```
259 Возвращает (base_t::min)()
```

<a id="sym-1738712"></a>

## boost::random::niederreiter_base2_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 264 · function

```
BOOST_CONSTEXPR result_type max boost::random::niederreiter_base2_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 264–265

```
265 Возвращает (base_t::max)()
```

<a id="sym-1738713"></a>

## boost::random::niederreiter_base2_engine::dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 270 · function

```
std::size_t boost::random::niederreiter_base2_engine::dimension() const
```

Возвращает результат base_t::dimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает base_t::dimension()
```

<a id="sym-1738714"></a>

## boost::random::niederreiter_base2_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 276 · function

```
void boost::random::niederreiter_base2_engine::seed()
```

Передаёт управление base_t::seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает base_t::seed()
```

<a id="sym-1738715"></a>

## boost::random::niederreiter_base2_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 293 · function

```
void boost::random::niederreiter_base2_engine::seed(UIntType init)
```

Передаёт управление base_t::seed с аргументами init. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает base_t::seed(init)
```

<a id="sym-1738716"></a>

## boost::random::niederreiter_base2_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 304 · function

```
result_type boost::random::niederreiter_base2_engine::operator ()()
```

AST · строки 304–307

```
306 Возвращает base_t::operator()()
```

<a id="sym-1738717"></a>

## boost::random::niederreiter_base2_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 320 · function

```
void boost::random::niederreiter_base2_engine::discard(boost::uintmax_t z)
```

Передаёт управление base_t::discard с аргументами z. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает base_t::discard(z)
```

<a id="sym-1738718"></a>

## boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 326 · function

```
boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(niederreiter_base2_engine,x,y)
```

AST · строки 326–327

```
327 Возвращает static_cast<const base_t&>(x) == y
```

<a id="sym-1738719"></a>

## boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 333 · function

```
niederreiter_base2_engine boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,niederreiter_base2_engine,s)
```

AST · строки 333–334

```
334 Возвращает os << static_cast<const base_t&>(s)
```

<a id="sym-1738720"></a>

## boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/niederreiter_base2.hpp, строка 337 · function

```
boost::random::niederreiter_base2_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,niederreiter_base2_engine,s)
```

AST · строки 337–338

```
338 Возвращает is >> static_cast<base_t&>(s)
```

<a id="sym-1738721"></a>

## boost::random::non_central_chi_squared_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 69 · function

```
boost::random::non_central_chi_squared_distribution::param_type::param_type(RealType k_arg=RealType (1),RealType lambda_arg=RealType (1))
```

AST · строки 69–74

```
70 Инициализирует — : _k(k_arg), _lambda(lambda_arg)
72 Вызывает BOOST_ASSERT(k_arg > RealType(0))
73 Вызывает BOOST_ASSERT(lambda_arg > RealType(0))
```

<a id="sym-1738722"></a>

## boost::random::non_central_chi_squared_distribution::param_type::k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 77 · function

```
RealType boost::random::non_central_chi_squared_distribution::param_type::k() const
```

AST · строки 77–77

```
77 Возвращает _k
```

<a id="sym-1738723"></a>

## boost::random::non_central_chi_squared_distribution::param_type::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 80 · function

```
RealType boost::random::non_central_chi_squared_distribution::param_type::lambda() const
```

AST · строки 80–80

```
80 Возвращает _lambda
```

<a id="sym-1738724"></a>

## boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 83 · function

```
boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 83–87

```
85 Операция — os << parm._k << ' ' << parm._lambda
86 Возвращает os
```

<a id="sym-1738725"></a>

## boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 90 · function

```
boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 90–94

```
92 Операция — is >> parm._k >> std::ws >> parm._lambda
93 Возвращает is
```

<a id="sym-1738726"></a>

## boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 97 · function

```
boost::random::non_central_chi_squared_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 97–98

```
98 Возвращает lhs._k == rhs._k && lhs._lambda == rhs._lambda
```

<a id="sym-1738727"></a>

## boost::random::non_central_chi_squared_distribution::non_central_chi_squared_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 115 · function

```
boost::random::non_central_chi_squared_distribution::non_central_chi_squared_distribution(RealType k_arg=RealType (1),RealType lambda_arg=RealType (1))
```

AST · строки 115–120

```
116 Инициализирует — : _param(k_arg, lambda_arg)
118 Вызывает BOOST_ASSERT(k_arg > RealType(0))
119 Вызывает BOOST_ASSERT(lambda_arg > RealType(0))
```

<a id="sym-1738728"></a>

## boost::random::non_central_chi_squared_distribution::non_central_chi_squared_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 126 · function

```
boost::random::non_central_chi_squared_distribution::non_central_chi_squared_distribution(const param_type & parm)
```

AST · строки 126–128

```
127 Инициализирует — : _param( parm )
128 Пустое тело функции.
```

<a id="sym-1738729"></a>

## boost::random::non_central_chi_squared_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 135 · function

```
RealType boost::random::non_central_chi_squared_distribution::operator ()(URNG & eng,const param_type & parm) const
```

AST · строки 135–136

```
136 Возвращает non_central_chi_squared_distribution(parm)(eng)
```

<a id="sym-1738730"></a>

## boost::random::non_central_chi_squared_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 143 · function

```
RealType boost::random::non_central_chi_squared_distribution::operator ()(URNG & eng)
```

AST · строки 143–160

```
145 Объявляет — using std::sqrt;
146 Если (_param.k() > 1)
147   Объявляет — boost::random::normal_distribution<RealType> n_dist;
148   Объявляет — boost::random::chi_squared_distribution<RealType> c_dist(_param.k() - RealType(1));
149   Объявляет — RealType _z = n_dist(eng);
150   Объявляет — RealType _x = c_dist(eng);
151   Объявляет — RealType term1 = _z + sqrt(_param.lambda());
152   Возвращает term1*term1 + _x
154 Иначе
155   Объявляет — boost::random::poisson_distribution<> p_dist(_param.lambda()/RealType(2));
156   Объявляет — boost::random::poisson_distribution<>::result_type _p = p_dist(eng);
157   Объявляет — boost::random::chi_squared_distribution<RealType> c_dist(_param.k() + RealType(2)*_p);
158   Возвращает c_dist(eng)
```

<a id="sym-1738731"></a>

## boost::random::non_central_chi_squared_distribution::k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 163 · function

```
RealType boost::random::non_central_chi_squared_distribution::k() const
```

Возвращает результат _param.k без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает _param.k()
```

<a id="sym-1738732"></a>

## boost::random::non_central_chi_squared_distribution::lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 166 · function

```
RealType boost::random::non_central_chi_squared_distribution::lambda() const
```

Возвращает результат _param.lambda без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает _param.lambda()
```

<a id="sym-1738733"></a>

## boost::random::non_central_chi_squared_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 169 · function

```
param_type boost::random::non_central_chi_squared_distribution::param() const
```

AST · строки 169–169

```
169 Возвращает _param
```

<a id="sym-1738734"></a>

## boost::random::non_central_chi_squared_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 172 · function

```
void boost::random::non_central_chi_squared_distribution::param(const param_type & parm)
```

Выполняет присваивание _param из parm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в _param значение parm
```

<a id="sym-1738735"></a>

## boost::random::non_central_chi_squared_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 175 · function

```
void boost::random::non_central_chi_squared_distribution::reset()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1738736"></a>

## boost::random::non_central_chi_squared_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 178 · function

```
RealType min boost::random::non_central_chi_squared_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат RealType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–179

```
179 Возвращает RealType(0)
```

<a id="sym-1738737"></a>

## boost::random::non_central_chi_squared_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 182 · function

```
RealType max boost::random::non_central_chi_squared_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 182–183

```
183 Возвращает (std::numeric_limits<RealType>::infinity)()
```

<a id="sym-1738738"></a>

## boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 186 · function

```
boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,non_central_chi_squared_distribution,dist)
```

AST · строки 186–190

```
188 Операция — os << dist.param()
189 Возвращает os
```

<a id="sym-1738739"></a>

## boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 193 · function

```
boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,non_central_chi_squared_distribution,dist)
```

AST · строки 193–200

```
195 Объявляет — param_type parm;
196 Если (is >> parm)
197   Вызывает dist.param(parm)
199 Возвращает is
```

<a id="sym-1738740"></a>

## boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/non_central_chi_squared_distribution.hpp, строка 204 · function

```
boost::random::non_central_chi_squared_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(non_central_chi_squared_distribution,lhs,rhs)
```

AST · строки 204–205

```
205 Возвращает lhs.param() == rhs.param()
```

<a id="sym-1738741"></a>

## boost::random::detail::unit_normal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 123 · function

```
RealType boost::random::detail::unit_normal_distribution::operator ()(Engine & eng)
```

AST · строки 123–177

```
124 Объявляет — const double * const table_x = normal_table<double>::table_x;
125 Объявляет — const double * const table_y = normal_table<double>::table_y;
126 Цикл — for(;;)
127   Объявляет — std::pair<RealType, int> vals = generate_int_float_pair<RealType, 8>(eng);
128   Объявляет — int i = vals.second;
129   Объявляет — int sign = (i & 1) * 2 - 1;
130   Записывает в i значение i >> 1
131   Объявляет — RealType x = vals.first * RealType(table_x[i]);
132   Если (x < table_x[i + 1])
132     Возвращает x * sign
133   Если (i == 0)
133     Возвращает generate_tail(eng) * sign
135   Объявляет — RealType y01 = uniform_01<RealType>()(eng);
136   Объявляет — RealType y = RealType(table_y[i]) + y01 * RealType(table_y[i + 1] - table_y[i]);
139   Объявляет — RealType y_above_ubound, y_above_lbound;
157   Если (table_x[i] >= 1)
158     Записывает в y_above_ubound значение RealType(table_x[i] - table_x[i+1]) * y01 - (RealType(table_x[i]) - x)
159     Записывает в y_above_lbound значение y - (RealType(table_y[i]) + (RealType(table_x[i]) - x) * RealType(table_y[i]) * RealType(table_x[i]))
161   Иначе
162     Записывает в y_above_lbound значение RealType(table_x[i] - table_x[i+1]) * y01 - (RealType(table_x[i]) - x)
163     Записывает в y_above_ubound значение y - (RealType(table_y[i]) + (RealType(table_x[i]) - x) * RealType(table_y[i]) * RealType(table_x[i]))
166   Если (y_above_ubound < 0 // if above the upper bound reject immediately && ( y_above_lbound < 0 // If below the lower bound accept immediately || y < f(x) // Otherwise it's between the bounds and we need a full check ) )
174     Возвращает x * sign
```

<a id="sym-1738742"></a>

## boost::random::detail::unit_normal_distribution::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 178 · function

```
RealType boost::random::detail::unit_normal_distribution::f(RealType x)
```

AST · строки 178–181

```
179 Объявляет — using std::exp;
180 Возвращает exp(-(x*x/2))
```

<a id="sym-1738743"></a>

## boost::random::detail::unit_normal_distribution::generate_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 189 · function

```
RealType boost::random::detail::unit_normal_distribution::generate_tail(Engine & eng)
```

AST · строки 189–200

```
190 Объявляет — const RealType tail_start = RealType(normal_table<double>::table_x[1]);
191 Объявляет — boost::random::exponential_distribution<RealType> exp_x(tail_start);
192 Объявляет — boost::random::exponential_distribution<RealType> exp_y;
193 Цикл — for(;;)
194   Объявляет — RealType x = exp_x(eng);
195   Объявляет — RealType y = exp_y(eng);
198   Если (2*y > x*x)
198     Возвращает x + tail_start
```

<a id="sym-1738744"></a>

## boost::random::normal_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 240 · function

```
boost::random::normal_distribution::param_type::param_type(RealType mean_arg=RealType (0.0),RealType sigma_arg=RealType (1.0))
```

AST · строки 240–244

```
242 Инициализирует — : _mean(mean_arg), _sigma(sigma_arg)
244 Пустое тело функции.
```

<a id="sym-1738745"></a>

## boost::random::normal_distribution::param_type::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 247 · function

```
RealType boost::random::normal_distribution::param_type::mean() const
```

AST · строки 247–247

```
247 Возвращает _mean
```

<a id="sym-1738746"></a>

## boost::random::normal_distribution::param_type::sigma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 250 · function

```
RealType boost::random::normal_distribution::param_type::sigma() const
```

AST · строки 250–250

```
250 Возвращает _sigma
```

<a id="sym-1738747"></a>

## boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 253 · function

```
boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 253–254

```
254 Операция — os << parm._mean << " " << parm._sigma
254 Возвращает os
```

<a id="sym-1738748"></a>

## boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 257 · function

```
boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 257–258

```
258 Операция — is >> parm._mean >> std::ws >> parm._sigma
258 Возвращает is
```

<a id="sym-1738749"></a>

## boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 261 · function

```
boost::random::normal_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 261–262

```
262 Возвращает lhs._mean == rhs._mean && lhs._sigma == rhs._sigma
```

<a id="sym-1738750"></a>

## boost::random::normal_distribution::normal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 278 · function

```
boost::random::normal_distribution::normal_distribution(const RealType & mean_arg=RealType (0.0),const RealType & sigma_arg=RealType (1.0))
```

AST · строки 278–283

```
280 Инициализирует — : _mean(mean_arg), _sigma(sigma_arg)
282 Вызывает BOOST_ASSERT(_sigma >= RealType(0))
```

<a id="sym-1738751"></a>

## boost::random::normal_distribution::normal_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 288 · function

```
boost::random::normal_distribution::normal_distribution(const param_type & parm)
```

AST · строки 288–290

```
289 Инициализирует — : _mean(parm.mean()), _sigma(parm.sigma())
290 Пустое тело функции.
```

<a id="sym-1738752"></a>

## boost::random::normal_distribution::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 293 · function

```
RealType boost::random::normal_distribution::mean() const
```

AST · строки 293–293

```
293 Возвращает _mean
```

<a id="sym-1738753"></a>

## boost::random::normal_distribution::sigma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 295 · function

```
RealType boost::random::normal_distribution::sigma() const
```

AST · строки 295–295

```
295 Возвращает _sigma
```

<a id="sym-1738754"></a>

## boost::random::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 298 · function

```
RealType min boost::random::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 298–299

```
299 Возвращает -std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738755"></a>

## boost::random::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 301 · function

```
RealType max boost::random::normal_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 301–302

```
302 Возвращает std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738756"></a>

## boost::random::normal_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 305 · function

```
param_type boost::random::normal_distribution::param() const
```

Возвращает результат param_type с аргументами _mean, _sigma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает param_type(_mean, _sigma)
```

<a id="sym-1738757"></a>

## boost::random::normal_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 307 · function

```
void boost::random::normal_distribution::param(const param_type & parm)
```

AST · строки 307–311

```
309 Записывает в _mean значение parm.mean()
310 Записывает в _sigma значение parm.sigma()
```

<a id="sym-1738758"></a>

## boost::random::normal_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 317 · function

```
void boost::random::normal_distribution::reset()
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-1738759"></a>

## boost::random::normal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 321 · function

```
result_type boost::random::normal_distribution::operator ()(Engine & eng)
```

AST · строки 321–325

```
323 Объявляет — detail::unit_normal_distribution<RealType> impl;
324 Возвращает impl(eng) * _sigma + _mean
```

<a id="sym-1738760"></a>

## boost::random::normal_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 329 · function

```
result_type boost::random::normal_distribution::operator ()(URNG & urng,const param_type & parm)
```

AST · строки 329–332

```
331 Возвращает normal_distribution(parm)(urng)
```

<a id="sym-1738761"></a>

## boost::random::normal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 335 · function

```
boost::random::normal_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,normal_distribution,nd)
```

AST · строки 335–339

```
337 Операция — os << nd._mean << " " << nd._sigma
338 Возвращает os
```

<a id="sym-1738762"></a>

## boost::random::normal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 342 · function

```
boost::random::normal_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,normal_distribution,nd)
```

AST · строки 342–346

```
344 Операция — is >> std::ws >> nd._mean >> std::ws >> nd._sigma
345 Возвращает is
```

<a id="sym-1738763"></a>

## boost::random::normal_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/normal_distribution.hpp, строка 352 · function

```
boost::random::normal_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(normal_distribution,lhs,rhs)
```

AST · строки 352–355

```
354 Возвращает lhs._mean == rhs._mean && lhs._sigma == rhs._sigma
```

<a id="sym-1738764"></a>

## boost::random::piecewise_constant_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 50 · function

```
boost::random::piecewise_constant_distribution::param_type::param_type()
```

AST · строки 50–55

```
52 Вызывает _weights.push_back(WeightType(1))
53 Вызывает _intervals.push_back(RealType(0))
54 Вызывает _intervals.push_back(RealType(1))
```

<a id="sym-1738765"></a>

## boost::random::piecewise_constant_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 68 · function

```
boost::random::piecewise_constant_distribution::param_type::param_type(IntervalIter intervals_first,IntervalIter intervals_last,WeightIter weight_first)
```

AST · строки 68–83

```
70 Инициализирует — : _intervals(intervals_first, intervals_last)
72 Если (_intervals.size() < 2)
73   Вызывает _intervals.clear()
74   Вызывает _intervals.push_back(RealType(0))
75   Вызывает _intervals.push_back(RealType(1))
76   Вызывает _weights.push_back(WeightType(1))
77 Иначе
78   Вызывает _weights.reserve(_intervals.size() - 1)
79   Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
80     Вызывает _weights.push_back(*weight_first++)
```

<a id="sym-1738766"></a>

## boost::random::piecewise_constant_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 98 · function

```
boost::random::piecewise_constant_distribution::param_type::param_type(const std::initializer_list<T> & il,F f)
```

AST · строки 98–113

```
99 Инициализирует — : _intervals(il.begin(), il.end())
101 Если (_intervals.size() < 2)
102   Вызывает _intervals.clear()
103   Вызывает _intervals.push_back(RealType(0))
104   Вызывает _intervals.push_back(RealType(1))
105   Вызывает _weights.push_back(WeightType(1))
106 Иначе
107   Вызывает _weights.reserve(_intervals.size() - 1)
108   Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
109     Объявляет — RealType midpoint = (_intervals[i] + _intervals[i + 1]) / 2;
110     Вызывает _weights.push_back(f(midpoint))
```

<a id="sym-1738767"></a>

## boost::random::piecewise_constant_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 125 · function

```
boost::random::piecewise_constant_distribution::param_type::param_type(const IntervalRange & intervals_arg,const WeightRange & weights_arg)
```

AST · строки 125–136

```
127 Инициализирует — : _intervals(std::begin(intervals_arg), std::end(intervals_arg)), _weights(std::begin(weights_arg), std::end(weights_arg))
130 Если (_intervals.size() < 2)
131   Вызывает _intervals.clear()
132   Вызывает _intervals.push_back(RealType(0))
133   Вызывает _intervals.push_back(RealType(1))
134   Вызывает _weights.push_back(WeightType(1))
```

<a id="sym-1738768"></a>

## boost::random::piecewise_constant_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 146 · function

```
boost::random::piecewise_constant_distribution::param_type::param_type(std::size_t nw,RealType xmin,RealType xmax,F f)
```

AST · строки 146–156

```
148 Объявляет — std::size_t n = (nw == 0) ? 1 : nw;
149 Объявляет — double delta = (xmax - xmin) / n;
150 Вызывает BOOST_ASSERT(delta > 0)
151 Цикл — for(std::size_t k = 0; k < n; ++k)
152   Вызывает _weights.push_back(f(xmin + k*delta + delta/2))
153   Вызывает _intervals.push_back(xmin + k*delta)
155 Вызывает _intervals.push_back(xmax)
```

<a id="sym-1738769"></a>

## boost::random::piecewise_constant_distribution::param_type::intervals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 159 · function

```
std::vector<RealType> boost::random::piecewise_constant_distribution::param_type::intervals() const
```

AST · строки 159–159

```
159 Возвращает _intervals
```

<a id="sym-1738770"></a>

## boost::random::piecewise_constant_distribution::param_type::densities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 165 · function

```
std::vector<RealType> boost::random::piecewise_constant_distribution::param_type::densities() const
```

AST · строки 165–176

```
167 Объявляет — RealType sum = std::accumulate(_weights.begin(), _weights.end(), static_cast<RealType>(0));
169 Объявляет — std::vector<RealType> result;
170 Вызывает result.reserve(_weights.size())
171 Цикл — for(std::size_t i = 0; i < _weights.size(); ++i)
172   Объявляет — RealType width = _intervals[i + 1] - _intervals[i];
173   Вызывает result.push_back(_weights[i] / (sum * width))
175 Возвращает result
```

<a id="sym-1738771"></a>

## boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 179 · function

```
boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 179–184

```
181 Вызывает detail::print_vector(os, parm._intervals)
182 Вызывает detail::print_vector(os, parm._weights)
183 Возвращает os
```

<a id="sym-1738772"></a>

## boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 187 · function

```
boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 187–198

```
189 Объявляет — std::vector<RealType> new_intervals;
190 Объявляет — std::vector<WeightType> new_weights;
191 Вызывает detail::read_vector(is, new_intervals)
192 Вызывает detail::read_vector(is, new_weights)
193 Если (is)
194   Вызывает parm._intervals.swap(new_intervals)
195   Вызывает parm._weights.swap(new_weights)
197 Возвращает is
```

<a id="sym-1738773"></a>

## boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 201 · function

```
boost::random::piecewise_constant_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 201–205

```
203 Возвращает lhs._intervals == rhs._intervals && lhs._weights == rhs._weights
```

<a id="sym-1738774"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 221 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution()
```

AST · строки 221–225

```
223 Вызывает _intervals.push_back(RealType(0))
224 Вызывает _intervals.push_back(RealType(1))
```

<a id="sym-1738775"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 251 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution(IntervalIter first_interval,IntervalIter last_interval,WeightIter first_weight)
```

AST · строки 251–270

```
254 Инициализирует — : _intervals(first_interval, last_interval)
256 Если (_intervals.size() < 2)
257   Вызывает _intervals.clear()
258   Вызывает _intervals.push_back(RealType(0))
259   Вызывает _intervals.push_back(RealType(1))
260 Иначе
261   Объявляет — std::vector<WeightType> actual_weights;
262   Вызывает actual_weights.reserve(_intervals.size() - 1)
263   Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
264     Вызывает actual_weights.push_back(*first_weight++)
266   Операция — typedef discrete_distribution<std::size_t, WeightType> bins_type;
267   Объявляет — typename bins_type::param_type bins_param(actual_weights);
268   Вызывает _bins.param(bins_param)
```

<a id="sym-1738776"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 285 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution(std::initializer_list<T> il,F f)
```

AST · строки 285–303

```
286 Инициализирует — : _intervals(il.begin(), il.end())
288 Если (_intervals.size() < 2)
289   Вызывает _intervals.clear()
290   Вызывает _intervals.push_back(RealType(0))
291   Вызывает _intervals.push_back(RealType(1))
292 Иначе
293   Объявляет — std::vector<WeightType> actual_weights;
294   Вызывает actual_weights.reserve(_intervals.size() - 1)
295   Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
296     Объявляет — RealType midpoint = (_intervals[i] + _intervals[i + 1]) / 2;
297     Вызывает actual_weights.push_back(f(midpoint))
299   Операция — typedef discrete_distribution<std::size_t, WeightType> bins_type;
300   Объявляет — typename bins_type::param_type bins_param(actual_weights);
301   Вызывает _bins.param(bins_param)
```

<a id="sym-1738777"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 315 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution(const IntervalsRange & intervals_arg,const WeightsRange & weights_arg)
```

AST · строки 315–325

```
317 Инициализирует — : _bins(weights_arg), _intervals(std::begin(intervals_arg), std::end(intervals_arg))
320 Если (_intervals.size() < 2)
321   Вызывает _intervals.clear()
322   Вызывает _intervals.push_back(RealType(0))
323   Вызывает _intervals.push_back(RealType(1))
```

<a id="sym-1738778"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 334 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution(std::size_t nw,RealType xmin,RealType xmax,F f)
```

AST · строки 334–347

```
338 Инициализирует — : _bins(nw, xmin, xmax, f)
340 Если (nw == 0)
340   Записывает в nw значение 1
341 Объявляет — RealType delta = (xmax - xmin) / nw;
342 Вызывает _intervals.reserve(nw + 1)
343 Цикл — for(std::size_t i = 0; i < nw; ++i)
344   Вызывает _intervals.push_back(xmin + i * delta)
346 Вызывает _intervals.push_back(xmax)
```

<a id="sym-1738779"></a>

## boost::random::piecewise_constant_distribution::piecewise_constant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 351 · function

```
boost::random::piecewise_constant_distribution::piecewise_constant_distribution(const param_type & parm)
```

AST · строки 351–355

```
352 Инициализирует — : _bins(parm._weights), _intervals(parm._intervals)
354 Пустое тело функции.
```

<a id="sym-1738780"></a>

## boost::random::piecewise_constant_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 362 · function

```
RealType boost::random::piecewise_constant_distribution::operator ()(URNG & urng) const
```

AST · строки 362–366

```
364 Объявляет — std::size_t i = _bins(urng);
365 Возвращает uniform_real<RealType>(_intervals[i], _intervals[i+1])(urng)
```

<a id="sym-1738781"></a>

## boost::random::piecewise_constant_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 373 · function

```
RealType boost::random::piecewise_constant_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 373–376

```
375 Возвращает piecewise_constant_distribution(parm)(urng)
```

<a id="sym-1738782"></a>

## boost::random::piecewise_constant_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 379 · function

```
result_type min boost::random::piecewise_constant_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат _intervals.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–380

```
380 Возвращает _intervals.front()
```

<a id="sym-1738783"></a>

## boost::random::piecewise_constant_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 382 · function

```
result_type max boost::random::piecewise_constant_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат _intervals.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–383

```
383 Возвращает _intervals.back()
```

<a id="sym-1738784"></a>

## boost::random::piecewise_constant_distribution::densities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 389 · function

```
std::vector<RealType> boost::random::piecewise_constant_distribution::densities() const
```

AST · строки 389–396

```
391 Объявляет — std::vector<RealType> result(_bins.probabilities());
392 Цикл — for(std::size_t i = 0; i < result.size(); ++i)
393   Обновляет result[i] операцией /= с (_intervals[i+1] - _intervals[i])
395 Возвращает (result)
```

<a id="sym-1738785"></a>

## boost::random::piecewise_constant_distribution::intervals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 398 · function

```
std::vector<RealType> boost::random::piecewise_constant_distribution::intervals() const
```

AST · строки 398–398

```
398 Возвращает _intervals
```

<a id="sym-1738786"></a>

## boost::random::piecewise_constant_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 401 · function

```
param_type boost::random::piecewise_constant_distribution::param() const
```

AST · строки 401–404

```
403 Возвращает param_type(_intervals, _bins.probabilities())
```

<a id="sym-1738787"></a>

## boost::random::piecewise_constant_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 406 · function

```
void boost::random::piecewise_constant_distribution::param(const param_type & parm)
```

AST · строки 406–413

```
408 Объявляет — std::vector<RealType> new_intervals(parm._intervals);
409 Операция — typedef discrete_distribution<std::size_t, WeightType> bins_type;
410 Объявляет — typename bins_type::param_type bins_param(parm._weights);
411 Вызывает _bins.param(bins_param)
412 Вызывает _intervals.swap(new_intervals)
```

<a id="sym-1738788"></a>

## boost::random::piecewise_constant_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 419 · function

```
void boost::random::piecewise_constant_distribution::reset()
```

Передаёт управление _bins.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 419–419

```
419 Вызывает _bins.reset()
```

<a id="sym-1738789"></a>

## boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 422 · function

```
boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,piecewise_constant_distribution,pcd)
```

AST · строки 422–427

```
425 Операция — os << pcd.param()
426 Возвращает os
```

<a id="sym-1738790"></a>

## boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 430 · function

```
boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,piecewise_constant_distribution,pcd)
```

AST · строки 430–438

```
433 Объявляет — param_type parm;
434 Если (is >> parm)
435   Вызывает pcd.param(parm)
437 Возвращает is
```

<a id="sym-1738791"></a>

## boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_constant_distribution.hpp, строка 444 · function

```
boost::random::piecewise_constant_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(piecewise_constant_distribution,lhs,rhs)
```

AST · строки 444–448

```
447 Возвращает lhs._bins == rhs._bins && lhs._intervals == rhs._intervals
```

<a id="sym-1738792"></a>

## boost::random::piecewise_linear_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 52 · function

```
boost::random::piecewise_linear_distribution::param_type::param_type()
```

AST · строки 52–58

```
54 Вызывает _weights.push_back(RealType(1))
55 Вызывает _weights.push_back(RealType(1))
56 Вызывает _intervals.push_back(RealType(0))
57 Вызывает _intervals.push_back(RealType(1))
```

<a id="sym-1738793"></a>

## boost::random::piecewise_linear_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 72 · function

```
boost::random::piecewise_linear_distribution::param_type::param_type(IntervalIter intervals_first,IntervalIter intervals_last,WeightIter weight_first)
```

AST · строки 72–88

```
74 Инициализирует — : _intervals(intervals_first, intervals_last)
76 Если (_intervals.size() < 2)
77   Вызывает _intervals.clear()
78   Вызывает _weights.push_back(RealType(1))
79   Вызывает _weights.push_back(RealType(1))
80   Вызывает _intervals.push_back(RealType(0))
81   Вызывает _intervals.push_back(RealType(1))
82 Иначе
83   Вызывает _weights.reserve(_intervals.size())
84   Цикл — for(std::size_t i = 0; i < _intervals.size(); ++i)
85     Вызывает _weights.push_back(*weight_first++)
```

<a id="sym-1738794"></a>

## boost::random::piecewise_linear_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 102 · function

```
boost::random::piecewise_linear_distribution::param_type::param_type(const std::initializer_list<T> & il,F f)
```

AST · строки 102–120

```
103 Инициализирует — : _intervals(il.begin(), il.end())
105 Если (_intervals.size() < 2)
106   Вызывает _intervals.clear()
107   Вызывает _weights.push_back(RealType(1))
108   Вызывает _weights.push_back(RealType(1))
109   Вызывает _intervals.push_back(RealType(0))
110   Вызывает _intervals.push_back(RealType(1))
111 Иначе
112   Вызывает _weights.reserve(_intervals.size())
113   Цикл — for(typename std::vector<RealType>::const_iterator iter = _intervals.begin(), end = _intervals.end(); iter != end; ++iter)
117     Вызывает _weights.push_back(f(*iter))
```

<a id="sym-1738795"></a>

## boost::random::piecewise_linear_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 132 · function

```
boost::random::piecewise_linear_distribution::param_type::param_type(const IntervalRange & intervals_arg,const WeightRange & weights_arg)
```

AST · строки 132–145

```
134 Инициализирует — : _intervals(std::begin(intervals_arg), std::end(intervals_arg)), _weights(std::begin(weights_arg), std::end(weights_arg))
137 Если (_intervals.size() < 2)
138   Вызывает _weights.clear()
139   Вызывает _weights.push_back(RealType(1))
140   Вызывает _weights.push_back(RealType(1))
141   Вызывает _intervals.clear()
142   Вызывает _intervals.push_back(RealType(0))
143   Вызывает _intervals.push_back(RealType(1))
```

<a id="sym-1738796"></a>

## boost::random::piecewise_linear_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 155 · function

```
boost::random::piecewise_linear_distribution::param_type::param_type(std::size_t nw,RealType xmin,RealType xmax,F f)
```

AST · строки 155–166

```
157 Объявляет — std::size_t n = (nw == 0) ? 1 : nw;
158 Объявляет — double delta = (xmax - xmin) / n;
159 Вызывает BOOST_ASSERT(delta > 0)
160 Цикл — for(std::size_t k = 0; k < n; ++k)
161   Вызывает _weights.push_back(f(xmin + k*delta))
162   Вызывает _intervals.push_back(xmin + k*delta)
164 Вызывает _weights.push_back(f(xmax))
165 Вызывает _intervals.push_back(xmax)
```

<a id="sym-1738797"></a>

## boost::random::piecewise_linear_distribution::param_type::intervals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 169 · function

```
std::vector<RealType> boost::random::piecewise_linear_distribution::param_type::intervals() const
```

AST · строки 169–169

```
169 Возвращает _intervals
```

<a id="sym-1738798"></a>

## boost::random::piecewise_linear_distribution::param_type::densities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 175 · function

```
std::vector<RealType> boost::random::piecewise_linear_distribution::param_type::densities() const
```

AST · строки 175–191

```
177 Объявляет — RealType sum = static_cast<RealType>(0);
178 Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
179   Объявляет — RealType width = _intervals[i + 1] - _intervals[i];
180   Обновляет sum операцией += с (_weights[i] + _weights[i + 1]) * width / 2
182 Объявляет — std::vector<RealType> result;
183 Вызывает result.reserve(_weights.size())
184 Цикл — for(typename std::vector<RealType>::const_iterator iter = _weights.begin(), end = _weights.end(); iter != end; ++iter)
188   Вызывает result.push_back(*iter / sum)
190 Возвращает result
```

<a id="sym-1738799"></a>

## boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 194 · function

```
boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 194–199

```
196 Вызывает detail::print_vector(os, parm._intervals)
197 Вызывает detail::print_vector(os, parm._weights)
198 Возвращает os
```

<a id="sym-1738800"></a>

## boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 202 · function

```
boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 202–213

```
204 Объявляет — std::vector<RealType> new_intervals;
205 Объявляет — std::vector<RealType> new_weights;
206 Вызывает detail::read_vector(is, new_intervals)
207 Вызывает detail::read_vector(is, new_weights)
208 Если (is)
209   Вызывает parm._intervals.swap(new_intervals)
210   Вызывает parm._weights.swap(new_weights)
212 Возвращает is
```

<a id="sym-1738801"></a>

## boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 216 · function

```
boost::random::piecewise_linear_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

AST · строки 216–220

```
218 Возвращает lhs._intervals == rhs._intervals && lhs._weights == rhs._weights
```

<a id="sym-1738802"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 235 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution()
```

Передаёт управление default_init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает default_init()
```

<a id="sym-1738803"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 263 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution(IntervalIter first_interval,IntervalIter last_interval,WeightIter first_weight)
```

AST · строки 263–277

```
266 Инициализирует — : _intervals(first_interval, last_interval)
268 Если (_intervals.size() < 2)
269   Вызывает default_init()
270 Иначе
271   Вызывает _weights.reserve(_intervals.size())
272   Цикл — for(std::size_t i = 0; i < _intervals.size(); ++i)
273     Вызывает _weights.push_back(*first_weight++)
275   Вызывает init()
```

<a id="sym-1738804"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 292 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution(std::initializer_list<T> il,F f)
```

AST · строки 292–307

```
293 Инициализирует — : _intervals(il.begin(), il.end())
295 Если (_intervals.size() < 2)
296   Вызывает default_init()
297 Иначе
298   Вызывает _weights.reserve(_intervals.size())
299   Цикл — for(typename std::vector<RealType>::const_iterator iter = _intervals.begin(), end = _intervals.end(); iter != end; ++iter)
303     Вызывает _weights.push_back(f(*iter))
305   Вызывает init()
```

<a id="sym-1738805"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 319 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution(const IntervalsRange & intervals_arg,const WeightsRange & weights_arg)
```

AST · строки 319–329

```
321 Инициализирует — : _intervals(std::begin(intervals_arg), std::end(intervals_arg)), _weights(std::begin(weights_arg), std::end(weights_arg))
324 Если (_intervals.size() < 2)
325   Вызывает default_init()
326 Иначе
327   Вызывает init()
```

<a id="sym-1738806"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 337 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution(std::size_t nw,RealType xmin,RealType xmax,F f)
```

AST · строки 337–353

```
342 Если (nw == 0)
342   Записывает в nw значение 1
343 Объявляет — RealType delta = (xmax - xmin) / nw;
344 Вызывает _intervals.reserve(nw + 1)
345 Цикл — for(std::size_t i = 0; i < nw; ++i)
346   Объявляет — RealType x = xmin + i * delta;
347   Вызывает _intervals.push_back(x)
348   Вызывает _weights.push_back(f(x))
350 Вызывает _intervals.push_back(xmax)
351 Вызывает _weights.push_back(f(xmax))
352 Вызывает init()
```

<a id="sym-1738807"></a>

## boost::random::piecewise_linear_distribution::piecewise_linear_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 357 · function

```
boost::random::piecewise_linear_distribution::piecewise_linear_distribution(const param_type & parm)
```

AST · строки 357–362

```
358 Инициализирует — : _intervals(parm._intervals), _weights(parm._weights)
361 Вызывает init()
```

<a id="sym-1738808"></a>

## boost::random::piecewise_linear_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 369 · function

```
RealType boost::random::piecewise_linear_distribution::operator ()(URNG & urng) const
```

AST · строки 369–382

```
371 Объявляет — std::size_t i = _bins(urng);
372 Объявляет — bool is_in_rectangle = (i % 2 == 0);
373 Записывает в i значение i / 2
374 Объявляет — uniform_real<RealType> dist(_intervals[i], _intervals[i+1]);
375 Если (is_in_rectangle)
376   Возвращает dist(urng)
377 Иначе
377   Если (_weights[i] < _weights[i+1])
378     Возвращает (std::max)(dist(urng), dist(urng))
379   Иначе
380     Возвращает (std::min)(dist(urng), dist(urng))
```

<a id="sym-1738809"></a>

## boost::random::piecewise_linear_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 389 · function

```
RealType boost::random::piecewise_linear_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 389–392

```
391 Возвращает piecewise_linear_distribution(parm)(urng)
```

<a id="sym-1738810"></a>

## boost::random::piecewise_linear_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 395 · function

```
result_type min boost::random::piecewise_linear_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат _intervals.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–396

```
396 Возвращает _intervals.front()
```

<a id="sym-1738811"></a>

## boost::random::piecewise_linear_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 398 · function

```
result_type max boost::random::piecewise_linear_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

Возвращает результат _intervals.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–399

```
399 Возвращает _intervals.back()
```

<a id="sym-1738812"></a>

## boost::random::piecewise_linear_distribution::densities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 405 · function

```
std::vector<RealType> boost::random::piecewise_linear_distribution::densities() const
```

AST · строки 405–421

```
407 Объявляет — RealType sum = static_cast<RealType>(0);
408 Цикл — for(std::size_t i = 0; i < _intervals.size() - 1; ++i)
409   Объявляет — RealType width = _intervals[i + 1] - _intervals[i];
410   Обновляет sum операцией += с (_weights[i] + _weights[i + 1]) * width / 2
412 Объявляет — std::vector<RealType> result;
413 Вызывает result.reserve(_weights.size())
414 Цикл — for(typename std::vector<RealType>::const_iterator iter = _weights.begin(), end = _weights.end(); iter != end; ++iter)
418   Вызывает result.push_back(*iter / sum)
420 Возвращает result
```

<a id="sym-1738813"></a>

## boost::random::piecewise_linear_distribution::intervals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 423 · function

```
std::vector<RealType> boost::random::piecewise_linear_distribution::intervals() const
```

AST · строки 423–423

```
423 Возвращает _intervals
```

<a id="sym-1738814"></a>

## boost::random::piecewise_linear_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 426 · function

```
param_type boost::random::piecewise_linear_distribution::param() const
```

Возвращает результат param_type с аргументами _intervals, _weights. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает param_type(_intervals, _weights)
```

<a id="sym-1738815"></a>

## boost::random::piecewise_linear_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 431 · function

```
void boost::random::piecewise_linear_distribution::param(const param_type & parm)
```

AST · строки 431–438

```
433 Объявляет — std::vector<RealType> new_intervals(parm._intervals);
434 Объявляет — std::vector<RealType> new_weights(parm._weights);
435 Вызывает init(new_intervals, new_weights)
436 Вызывает _intervals.swap(new_intervals)
437 Вызывает _weights.swap(new_weights)
```

<a id="sym-1738816"></a>

## boost::random::piecewise_linear_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 444 · function

```
void boost::random::piecewise_linear_distribution::reset()
```

Передаёт управление _bins.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–444

```
444 Вызывает _bins.reset()
```

<a id="sym-1738817"></a>

## boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 447 · function

```
boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,piecewise_linear_distribution,pld)
```

AST · строки 447–452

```
450 Операция — os << pld.param()
451 Возвращает os
```

<a id="sym-1738818"></a>

## boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 455 · function

```
boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,piecewise_linear_distribution,pld)
```

AST · строки 455–463

```
458 Объявляет — param_type parm;
459 Если (is >> parm)
460   Вызывает pld.param(parm)
462 Возвращает is
```

<a id="sym-1738819"></a>

## boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 469 · function

```
boost::random::piecewise_linear_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(piecewise_linear_distribution,lhs,rhs)
```

AST · строки 469–473

```
472 Возвращает lhs._intervals == rhs._intervals && lhs._weights == rhs._weights
```

<a id="sym-1738820"></a>

## boost::random::piecewise_linear_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 484 · function

```
void boost::random::piecewise_linear_distribution::init(const std::vector<RealType> & intervals_arg,const std::vector<RealType> & weights_arg)
```

AST · строки 484–500

```
487 Объявляет — using std::abs;
488 Объявляет — std::vector<RealType> bin_weights;
489 Вызывает bin_weights.reserve((intervals_arg.size() - 1) * 2)
490 Цикл — for(std::size_t i = 0; i < intervals_arg.size() - 1; ++i)
491   Объявляет — RealType width = intervals_arg[i + 1] - intervals_arg[i];
492   Объявляет — RealType w1 = weights_arg[i];
493   Объявляет — RealType w2 = weights_arg[i + 1];
494   Вызывает bin_weights.push_back((std::min)(w1, w2) * width)
495   Вызывает bin_weights.push_back(abs(w1 - w2) * width / 2)
497 Операция — typedef discrete_distribution<std::size_t, RealType> bins_type;
498 Объявляет — typename bins_type::param_type bins_param(bin_weights);
499 Вызывает _bins.param(bins_param)
```

<a id="sym-1738821"></a>

## boost::random::piecewise_linear_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 502 · function

```
void boost::random::piecewise_linear_distribution::init()
```

Передаёт управление init с аргументами _intervals, _weights. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает init(_intervals, _weights)
```

<a id="sym-1738822"></a>

## boost::random::piecewise_linear_distribution::default_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/piecewise_linear_distribution.hpp, строка 507 · function

```
void boost::random::piecewise_linear_distribution::default_init()
```

AST · строки 507–516

```
509 Вызывает _intervals.clear()
510 Вызывает _intervals.push_back(RealType(0))
511 Вызывает _intervals.push_back(RealType(1))
512 Вызывает _weights.clear()
513 Вызывает _weights.push_back(RealType(1))
514 Вызывает _weights.push_back(RealType(1))
515 Вызывает init()
```

<a id="sym-1738823"></a>

## boost::random::poisson_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 81 · function

```
boost::random::poisson_distribution::param_type::param_type(RealType mean_arg=RealType (1))
```

AST · строки 81–85

```
82 Инициализирует — : _mean(mean_arg)
84 Вызывает BOOST_ASSERT(_mean > 0)
```

<a id="sym-1738824"></a>

## boost::random::poisson_distribution::param_type::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 87 · function

```
RealType boost::random::poisson_distribution::param_type::mean() const
```

AST · строки 87–87

```
87 Возвращает _mean
```

<a id="sym-1738825"></a>

## boost::random::poisson_distribution::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 92 · function

```
std::basic_ostream<CharT,Traits> & boost::random::poisson_distribution::operator <<(std::basic_ostream<CharT,Traits> & os,const param_type & parm)
```

AST · строки 92–97

```
95 Операция — os << parm._mean
96 Возвращает os
```

<a id="sym-1738826"></a>

## boost::random::poisson_distribution::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 102 · function

```
std::basic_istream<CharT,Traits> & boost::random::poisson_distribution::operator >>(std::basic_istream<CharT,Traits> & is,param_type & parm)
```

AST · строки 102–106

```
104 Операция — is >> parm._mean
105 Возвращает is
```

<a id="sym-1738827"></a>

## boost::random::poisson_distribution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 109 · function

```
bool boost::random::poisson_distribution::operator ==(const param_type & lhs,const param_type & rhs)
```

Результат определяет оператор == для левого операнда lhs._mean и правого операнда rhs._mean.

AST · строки 109–112

```
111 Возвращает lhs._mean == rhs._mean
```

<a id="sym-1738828"></a>

## boost::random::poisson_distribution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 114 · function

```
bool boost::random::poisson_distribution::operator !=(const param_type & lhs,const param_type & rhs)
```

AST · строки 114–117

```
116 Возвращает !(lhs == rhs)
```

<a id="sym-1738829"></a>

## boost::random::poisson_distribution::poisson_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 127 · function

```
boost::random::poisson_distribution::poisson_distribution(RealType mean_arg=RealType (1))
```

AST · строки 127–132

```
128 Инициализирует — : _mean(mean_arg)
130 Вызывает BOOST_ASSERT(_mean > 0)
131 Вызывает init()
```

<a id="sym-1738830"></a>

## boost::random::poisson_distribution::poisson_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 138 · function

```
boost::random::poisson_distribution::poisson_distribution(const param_type & parm)
```

AST · строки 138–142

```
139 Инициализирует — : _mean(parm.mean())
141 Вызывает init()
```

<a id="sym-1738831"></a>

## boost::random::poisson_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 149 · function

```
IntType boost::random::poisson_distribution::operator ()(URNG & urng) const
```

AST · строки 149–156

```
151 Если (use_inversion())
152   Возвращает invert(urng)
153 Иначе
154   Возвращает generate(urng)
```

<a id="sym-1738832"></a>

## boost::random::poisson_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 163 · function

```
IntType boost::random::poisson_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 163–166

```
165 Возвращает poisson_distribution(parm)(urng)
```

<a id="sym-1738833"></a>

## boost::random::poisson_distribution::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 169 · function

```
RealType boost::random::poisson_distribution::mean() const
```

AST · строки 169–169

```
169 Возвращает _mean
```

<a id="sym-1738834"></a>

## boost::random::poisson_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 172 · function

```
IntType min boost::random::poisson_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 172–172

```
172 Возвращает 0
```

<a id="sym-1738835"></a>

## boost::random::poisson_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 174 · function

```
IntType max boost::random::poisson_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 174–175

```
175 Возвращает (std::numeric_limits<IntType>::max)()
```

<a id="sym-1738836"></a>

## boost::random::poisson_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 178 · function

```
param_type boost::random::poisson_distribution::param() const
```

Возвращает результат param_type с аргументами _mean. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает param_type(_mean)
```

<a id="sym-1738837"></a>

## boost::random::poisson_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 180 · function

```
void boost::random::poisson_distribution::param(const param_type & parm)
```

AST · строки 180–184

```
182 Записывает в _mean значение parm.mean()
183 Вызывает init()
```

<a id="sym-1738838"></a>

## boost::random::poisson_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 190 · function

```
void boost::random::poisson_distribution::reset()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1738839"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 196 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & os,const poisson_distribution & pd)
```

AST · строки 196–201

```
199 Операция — os << pd.param()
200 Возвращает os
```

<a id="sym-1738840"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 206 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & is,poisson_distribution & pd)
```

AST · строки 206–210

```
208 Вызывает pd.read(is)
209 Возвращает is
```

<a id="sym-1738841"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 215 · function

```
bool boost::random::operator ==(const poisson_distribution & lhs,const poisson_distribution & rhs)
```

Результат определяет оператор == для левого операнда lhs._mean и правого операнда rhs._mean.

AST · строки 215–219

```
218 Возвращает lhs._mean == rhs._mean
```

<a id="sym-1738842"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 222 · function

```
bool boost::random::operator !=(const poisson_distribution & lhs,const poisson_distribution & rhs)
```

AST · строки 222–226

```
225 Возвращает !(lhs == rhs)
```

<a id="sym-1738843"></a>

## boost::random::poisson_distribution::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 233 · function

```
void boost::random::poisson_distribution::read(std::basic_istream<CharT,Traits> & is)
```

AST · строки 233–238

```
234 Объявляет — param_type parm;
235 Если (is >> parm)
236   Вызывает param(parm)
```

<a id="sym-1738844"></a>

## boost::random::poisson_distribution::use_inversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 240 · function

```
bool boost::random::poisson_distribution::use_inversion() const
```

Результат определяет оператор < для левого операнда _mean и правого операнда 10.

AST · строки 240–243

```
242 Возвращает _mean < 10
```

<a id="sym-1738845"></a>

## boost::random::poisson_distribution::log_factorial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 245 · function

```
RealType boost::random::poisson_distribution::log_factorial(IntType k)
```

AST · строки 245–250

```
247 Вызывает BOOST_ASSERT(k >= 0)
248 Вызывает BOOST_ASSERT(k < 10)
249 Возвращает detail::poisson_table<RealType>::value[k]
```

<a id="sym-1738846"></a>

## boost::random::poisson_distribution::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 252 · function

```
void boost::random::poisson_distribution::init()
```

AST · строки 252–266

```
254 Объявляет — using std::sqrt;
255 Объявляет — using std::exp;
257 Если (use_inversion())
258   Записывает в _u._exp_mean значение exp(-_mean)
259 Иначе
260   Записывает в _u._ptrd.smu значение sqrt(_mean)
261   Записывает в _u._ptrd.b значение 0.931 + 2.53 * _u._ptrd.smu
262   Записывает в _u._ptrd.a значение -0.059 + 0.02483 * _u._ptrd.b
263   Записывает в _u._ptrd.inv_alpha значение 1.1239 + 1.1328 / (_u._ptrd.b - 3.4)
264   Записывает в _u._ptrd.v_r значение 0.9277 - 3.6224 / (_u._ptrd.b - 2)
```

<a id="sym-1738847"></a>

## boost::random::poisson_distribution::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 269 · function

```
IntType boost::random::poisson_distribution::generate(URNG & urng) const
```

AST · строки 269–318

```
271 Объявляет — using std::floor;
272 Объявляет — using std::abs;
273 Объявляет — using std::log;
275 Цикл с условием — while(true)
276   Объявляет — RealType u;
277   Объявляет — RealType v = uniform_01<RealType>()(urng);
278   Если (v <= 0.86 * _u._ptrd.v_r)
279     Записывает в u значение v / _u._ptrd.v_r - 0.43
280     Возвращает static_cast<IntType>(floor( (2*_u._ptrd.a/(0.5-abs(u)) + _u._ptrd.b)*u + _mean + 0.445))
284   Если (v >= _u._ptrd.v_r)
285     Записывает в u значение uniform_01<RealType>()(urng) - 0.5
286   Иначе
287     Записывает в u значение v/_u._ptrd.v_r - 0.93
288     Записывает в u значение ((u < 0)? -0.5 : 0.5) - u
289     Записывает в v значение uniform_01<RealType>()(urng) * _u._ptrd.v_r
292   Объявляет — RealType us = 0.5 - abs(u);
293   Если (us < 0.013 && v > us)
294     Переходит к следующей итерации — continue;
297   Объявляет — RealType k = floor((2*_u._ptrd.a/us + _u._ptrd.b)*u+_mean+0.445);
298   Записывает в v значение v*_u._ptrd.inv_alpha/(_u._ptrd.a/(us*us) + _u._ptrd.b)
300   Объявляет — RealType log_sqrt_2pi = 0.91893853320467267;
302   Если (k >= 10)
303     Если (log(v*_u._ptrd.smu) <= (k + 0.5)*log(_mean/k) - _mean - log_sqrt_2pi + k - (1/12. - (1/360. - 1/(1260.*k*k))/(k*k))/k)
308       Возвращает static_cast<IntType>(k)
310   Иначе
310     Если (k >= 0)
311       Если (log(v) <= k*log(_mean) - _mean - log_factorial(static_cast<IntType>(k)))
314         Возвращает static_cast<IntType>(k)
```

<a id="sym-1738848"></a>

## boost::random::poisson_distribution::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/poisson_distribution.hpp, строка 321 · function

```
IntType boost::random::poisson_distribution::invert(URNG & urng) const
```

AST · строки 321–332

```
323 Объявляет — RealType p = _u._exp_mean;
324 Объявляет — IntType x = 0;
325 Объявляет — RealType u = uniform_01<RealType>()(urng);
326 Цикл с условием — while(u > p)
327   Записывает в u значение u - p
328   Операция — ++x
329   Записывает в p значение _mean * p / x
331 Возвращает x
```

<a id="sym-1738849"></a>

## boost::random::random_device::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 93 · prototype

```
boost::random::random_device::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738850"></a>

## boost::random::random_device::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 96 · function

```
BOOST_CONSTEXPR result_type min boost::random::random_device::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 96–96

```
96 Возвращает 0
```

<a id="sym-1738851"></a>

## boost::random::random_device::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 98 · function

```
BOOST_CONSTEXPR result_type max boost::random::random_device::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 98–98

```
98 Возвращает ~0u
```

<a id="sym-1738852"></a>

## boost::random::random_device::random_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 101 · prototype

```
BOOST_RANDOM_DECL boost::random::random_device::random_device()
```

Комментарий исходника

```
Constructs a @c random_device, optionally using the default device.
```

<a id="sym-1738853"></a>

## boost::random::random_device::random_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 107 · prototype

```
BOOST_RANDOM_DECL boost::random::random_device::random_device(const std::string & token)
```

Комментарий исходника

```
Constructs a @c random_device, optionally using the given token as an
access specification (for example, a URL) to some implementation-defined
service for monitoring a stochastic process.
```

<a id="sym-1738854"></a>

## boost::random::random_device::~random_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 109 · prototype

```
BOOST_RANDOM_DECL boost::random::random_device::~random_device()
```

Реализация для этой записи пока не установлена.

<a id="sym-1738855"></a>

## boost::random::random_device::entropy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 119 · prototype

```
BOOST_RANDOM_DECL double boost::random::random_device::entropy() const
```

Комментарий исходника

```
Returns: An entropy estimate for the random numbers returned by
operator(), in the range min() to log2( max()+1). A deterministic
random number generator (e.g. a pseudo-random number engine)
has entropy 0.

Throws: Nothing.
```

<a id="sym-1738856"></a>

## boost::random::random_device::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 121 · prototype

```
BOOST_RANDOM_DECL unsigned int boost::random::random_device::operator ()()
```

Комментарий исходника

```
Returns a random value in the range [min, max].
```

<a id="sym-1738857"></a>

## boost::random::random_device::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_device.hpp, строка 125 · function

```
void boost::random::random_device::generate(Iter begin,Iter end)
```

AST · строки 125–130

```
127 Цикл — for(; begin != end; ++begin)
128   Записывает в *begin значение (*this)()
```

<a id="sym-1738858"></a>

## boost::random::random_number_generator::random_number_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_number_generator.hpp, строка 47 · function

```
boost::random::random_number_generator::random_number_generator(base_type & rng)
```

AST · строки 47–47

```
47 Инициализирует — : _rng(rng)
47 Пустое тело функции.
```

<a id="sym-1738859"></a>

## boost::random::random_number_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/random_number_generator.hpp, строка 55 · function

```
result_type boost::random::random_number_generator::operator ()(argument_type n)
```

AST · строки 55–59

```
57 Вызывает BOOST_ASSERT(n > 0)
58 Возвращает uniform_int_distribution<IntType>(0, n-1)(_rng)
```

<a id="sym-1738860"></a>

## boost::random::seed_seq::seed_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 42 · function

```
boost::random::seed_seq::seed_seq()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1738861"></a>

## boost::random::seed_seq::seed_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 46 · function

```
boost::random::seed_seq::seed_seq(const std::initializer_list<T> & il)
```

AST · строки 46–46

```
46 Инициализирует — : v(il.begin(), il.end())
46 Пустое тело функции.
```

<a id="sym-1738862"></a>

## boost::random::seed_seq::seed_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 50 · function

```
boost::random::seed_seq::seed_seq(Iter first,Iter last)
```

AST · строки 50–50

```
50 Инициализирует — : v(first, last)
50 Пустое тело функции.
```

<a id="sym-1738863"></a>

## boost::random::seed_seq::seed_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 53 · function

```
boost::random::seed_seq::seed_seq(const Range & range)
```

AST · строки 53–54

```
54 Инициализирует — : v(std::begin(range), std::end(range))
54 Пустое тело функции.
```

<a id="sym-1738864"></a>

## boost::random::seed_seq::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 63 · function

```
void boost::random::seed_seq::generate(Iter first,Iter last) const
```

AST · строки 63–103

```
65 Операция — typedef typename std::iterator_traits<Iter>::value_type value_type;
66 Вызывает std::fill(first, last, static_cast<value_type>(0x8b8b8b8bu))
67 Объявляет — std::size_t s = v.size();
68 Объявляет — std::size_t n = last - first;
69 Объявляет — std::size_t t = (n >= 623) ? 11 : (n >= 68) ? 7 : (n >= 39) ? 5 : (n >= 7) ? 3 : (n - 1)/2;
75 Объявляет — std::size_t p = (n - t) / 2;
76 Объявляет — std::size_t q = p + t;
77 Объявляет — std::size_t m = (std::max)(s+1, n);
78 Объявляет — value_type mask = 0xffffffffu;
79 Цикл — for(std::size_t k = 0; k < m; ++k)
80   Объявляет — value_type r1 = static_cast<value_type> (*(first + k%n) ^ *(first + (k+p)%n) ^ *(first + (k+n-1)%n));
82   Записывает в r1 значение r1 ^ (r1 >> 27)
83   Записывает в r1 значение (r1 * 1664525u) & mask
84   Объявляет — value_type r2 = static_cast<value_type>(r1 + ((k == 0) ? s : (k <= s) ? k % n + v[k - 1] : (k % n)));
88   Записывает в *(first + (k+p)%n) значение (*(first + (k+p)%n) + r1) & mask
89   Записывает в *(first + (k+q)%n) значение (*(first + (k+q)%n) + r2) & mask
90   Записывает в *(first + k%n) значение r2
92 Цикл — for(std::size_t k = m; k < m + n; ++k)
93   Объявляет — value_type r3 = static_cast<value_type> ((*(first + k%n) + *(first + (k+p)%n) + *(first + (k+n-1)%n)) & mask);
96   Записывает в r3 значение r3 ^ (r3 >> 27)
97   Записывает в r3 значение (r3 * 1566083941u) & mask
98   Объявляет — value_type r4 = static_cast<value_type>(r3 - k%n);
99   Обновляет *(first + (k+p)%n) операцией ^= с r3
100   Обновляет *(first + (k+q)%n) операцией ^= с r4
101   Записывает в *(first + k%n) значение r4
```

<a id="sym-1738865"></a>

## boost::random::seed_seq::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 105 · function

```
std::size_t boost::random::seed_seq::size() const
```

Возвращает результат v.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает v.size()
```

<a id="sym-1738866"></a>

## boost::random::seed_seq::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/seed_seq.hpp, строка 108 · function

```
void boost::random::seed_seq::param(Iter out)
```

AST · строки 108–108

```
108 Вызывает std::copy(v.begin(), v.end(), out)
```

<a id="sym-1738867"></a>

## boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 65 · prototype

```
boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738868"></a>

## boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 66 · prototype

```
boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT(std::size_t,buffer_size=k)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738869"></a>

## boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 67 · prototype

```
boost::random::shuffle_order_engine::BOOST_STATIC_CONSTANT(std::size_t,table_size=k)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738870"></a>

## boost::random::shuffle_order_engine::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 69 · prototype

```
boost::random::shuffle_order_engine::BOOST_STATIC_ASSERT(std::numeric_limits<result_type>::is_integer)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1738871"></a>

## boost::random::shuffle_order_engine::shuffle_order_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 78 · function

```
boost::random::shuffle_order_engine::shuffle_order_engine()
```

AST · строки 78–78

```
78 Инициализирует — : _rng()
78 Вызывает init()
```

<a id="sym-1738872"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 85 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(shuffle_order_engine,result_type,s)
```

AST · строки 85–87

```
87 Вызывает _rng.seed(s)
87 Вызывает init()
```

<a id="sym-1738873"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 88 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(shuffle_order_engine,SeedSeq,seq)
```

AST · строки 88–89

```
89 Вызывает _rng.seed(seq)
89 Вызывает init()
```

<a id="sym-1738874"></a>

## boost::random::shuffle_order_engine::shuffle_order_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 99 · function

```
boost::random::shuffle_order_engine::shuffle_order_engine(const base_type & rng)
```

AST · строки 99–99

```
99 Инициализирует — : _rng(rng)
99 Вызывает init()
```

<a id="sym-1738875"></a>

## boost::random::shuffle_order_engine::shuffle_order_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 102 · function

```
boost::random::shuffle_order_engine::shuffle_order_engine(base_type && rng)
```

AST · строки 102–102

```
102 Инициализирует — : _rng(rng)
102 Вызывает init()
```

<a id="sym-1738876"></a>

## boost::random::shuffle_order_engine::shuffle_order_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 105 · function

```
boost::random::shuffle_order_engine::shuffle_order_engine(It & first,It last)
```

AST · строки 105–106

```
106 Инициализирует — : _rng(first, last)
106 Вызывает init()
```

<a id="sym-1738877"></a>

## boost::random::shuffle_order_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 107 · function

```
void boost::random::shuffle_order_engine::seed()
```

AST · строки 107–107

```
107 Вызывает _rng.seed()
107 Вызывает init()
```

<a id="sym-1738878"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 114 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(shuffle_order_engine,result_type,seed_arg)
```

AST · строки 114–116

```
116 Вызывает _rng.seed(seed_arg)
116 Вызывает init()
```

<a id="sym-1738879"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 123 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(shuffle_order_engine,SeedSeq,seq)
```

AST · строки 123–124

```
124 Вызывает _rng.seed(seq)
124 Вызывает init()
```

<a id="sym-1738880"></a>

## boost::random::shuffle_order_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 125 · function

```
void boost::random::shuffle_order_engine::seed(It & first,It last)
```

AST · строки 125–126

```
126 Вызывает _rng.seed(first, last)
126 Вызывает init()
```

<a id="sym-1738881"></a>

## boost::random::shuffle_order_engine::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 128 · function

```
const base_type & boost::random::shuffle_order_engine::base() const
```

Границы Ctags · строки 128–128

```
128 Возвращает _rng
```

<a id="sym-1738882"></a>

## boost::random::shuffle_order_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 130 · function

```
result_type boost::random::shuffle_order_engine::operator ()()
```

AST · строки 130–160

```
133 Операция — typedef typename boost::random::traits::make_unsigned<result_type>::type base_unsigned;
134 Объявляет — const base_unsigned brange = detail::subtract<result_type>()((max)(), (min)());
136 Объявляет — const base_unsigned off = detail::subtract<result_type>()(y, (min)());
139 Объявляет — base_unsigned j;
140 Если (k == 1)
141   Записывает в j значение 0
142 Иначе
142   Если (brange < (std::numeric_limits<base_unsigned>::max)() / k)
145     Записывает в j значение k * off / (brange + 1)
146   Иначе
146     Если (brange < (std::numeric_limits<uintmax_t>::max)() / k)
148       Записывает в j значение static_cast<base_unsigned>( static_cast<uintmax_t>(off) * k / (static_cast<uintmax_t>(brange) + 1))
151     Иначе
152       Объявляет — boost::uintmax_t divisor = static_cast<boost::uintmax_t>(brange) + 1;
154       Записывает в j значение static_cast<base_unsigned>(detail::muldiv(off, k, divisor))
157 Записывает в y значение v[j]
158 Записывает в v[j] значение _rng()
159 Возвращает y
```

<a id="sym-1738883"></a>

## boost::random::shuffle_order_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 163 · function

```
void boost::random::shuffle_order_engine::discard(boost::uintmax_t z)
```

AST · строки 163–168

```
165 Цикл — for(boost::uintmax_t j = 0; j < z; ++j)
166   Вызывает (*this)()
```

<a id="sym-1738884"></a>

## boost::random::shuffle_order_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 172 · function

```
void boost::random::shuffle_order_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 172–173

```
173 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738885"></a>

## boost::random::shuffle_order_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 176 · function

```
BOOST_CONSTEXPR result_type min boost::random::shuffle_order_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 176–177

```
177 Возвращает (base_type::min)()
```

<a id="sym-1738886"></a>

## boost::random::shuffle_order_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 179 · function

```
BOOST_CONSTEXPR result_type max boost::random::shuffle_order_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 179–180

```
180 Возвращает (base_type::max)()
```

<a id="sym-1738887"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 183 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,shuffle_order_engine,s)
```

AST · строки 183–190

```
185 Операция — os << s._rng
186 Цикл — for(std::size_t i = 0; i < k; ++i)
187   Операция — os << ' ' << s.v[i]
188 Операция — os << ' ' << s.y
189 Возвращает os
```

<a id="sym-1738888"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 193 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,shuffle_order_engine,s)
```

AST · строки 193–200

```
195 Операция — is >> s._rng
196 Цикл — for(std::size_t i = 0; i < k; ++i)
197   Операция — is >> std::ws >> s.v[i]
198 Операция — is >> std::ws >> s.y
199 Возвращает is
```

<a id="sym-1738889"></a>

## boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 203 · function

```
boost::random::shuffle_order_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(shuffle_order_engine,x,y)
```

AST · строки 203–204

```
204 Возвращает x._rng == y._rng && x.y == y.y && std::equal(x.v, x.v+k, y.v)
```

<a id="sym-1738890"></a>

## boost::random::shuffle_order_engine::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_order.hpp, строка 212 · function

```
void boost::random::shuffle_order_engine::init()
```

AST · строки 212–218

```
215 Цикл — for(result_type * p = v; p != v+k; ++p)
216   Записывает в *p значение _rng()
217 Записывает в y значение _rng()
```

<a id="sym-1738891"></a>

## boost::random::shuffle_output::shuffle_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 33 · function

```
boost::random::shuffle_output::shuffle_output()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1738892"></a>

## boost::random::shuffle_output::shuffle_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 35 · function

```
boost::random::shuffle_output::shuffle_output(T & arg)
```

AST · строки 35–35

```
35 Инициализирует — : base_t(arg)
35 Пустое тело функции.
```

<a id="sym-1738893"></a>

## boost::random::shuffle_output::shuffle_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 37 · function

```
boost::random::shuffle_output::shuffle_output(const T & arg)
```

AST · строки 37–37

```
37 Инициализирует — : base_t(arg)
37 Пустое тело функции.
```

<a id="sym-1738894"></a>

## boost::random::shuffle_output::shuffle_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 39 · function

```
boost::random::shuffle_output::shuffle_output(It & first,It last)
```

AST · строки 39–39

```
39 Инициализирует — : base_t(first, last)
39 Пустое тело функции.
```

<a id="sym-1738895"></a>

## boost::random::shuffle_output::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 40 · function

```
result_type min boost::random::shuffle_output::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 40–41

```
41 Возвращает (this->base().min)()
```

<a id="sym-1738896"></a>

## boost::random::shuffle_output::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/shuffle_output.hpp, строка 42 · function

```
result_type max boost::random::shuffle_output::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 42–43

```
43 Возвращает (this->base().max)()
```

<a id="sym-1738897"></a>

## boost::random::qrng_detail::sobol_lattice::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 34 · prototype

```
boost::random::qrng_detail::sobol_lattice::BOOST_STATIC_CONSTANT(unsigned,bit_count=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738898"></a>

## boost::random::qrng_detail::sobol_lattice::sobol_lattice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 40 · function

```
boost::random::qrng_detail::sobol_lattice::sobol_lattice(std::size_t dimension)
```

Передаёт управление resize с аргументами dimension. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает resize(dimension)
```

<a id="sym-1738899"></a>

## boost::random::qrng_detail::sobol_lattice::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 47 · function

```
void boost::random::qrng_detail::sobol_lattice::resize(std::size_t dimension)
```

AST · строки 47–97

```
49 Вызывает dimension_assert("Sobol", dimension, SobolTables::max_dimension)
52 Объявляет — container_type cj(bit_count * dimension);
55 Цикл — for (unsigned k = 0; k != bit_count; ++k)
56   Записывает в cj[dimension*k] значение static_cast<value_type>(1)
59 Цикл — for (std::size_t dim = 1; dim < dimension; ++dim)
61   Объявляет — const typename SobolTables::value_type poly = SobolTables::polynomial(dim-1);
62   Если (poly > (std::numeric_limits<value_type>::max)())
63     Вызывает boost::throw_exception( std::range_error("sobol: polynomial value outside the given value type range") )
65   Объявляет — const unsigned degree = qrng_detail::msb(poly);
68   Цикл — for (unsigned k = 0; k != degree; ++k)
69     Записывает в cj[dimension*k + dim] значение SobolTables::minit(dim-1, k)
73   Цикл — for (unsigned j = degree; j < bit_count; ++j)
75     Объявляет — typename SobolTables::value_type p_i = poly;
76     Объявляет — const std::size_t bit_offset = dimension*j + dim;
78     Записывает в cj[bit_offset] значение cj[dimension*(j-degree) + dim]
79     Цикл — for (unsigned k = 0; k != degree; ++k, p_i >>= 1)
81       Объявляет — int rem = degree - k;
82       Обновляет cj[bit_offset] операцией ^= с ((p_i & 1) * cj[dimension*(j-rem) + dim]) << rem
88 Объявляет — unsigned p = 1u;
89 Цикл — for (int j = bit_count-1-1; j >= 0; --j, ++p)
91   Объявляет — const std::size_t bit_offset = dimension * j;
92   Цикл — for (std::size_t dim = 0; dim != dimension; ++dim)
93     Обновляет cj[bit_offset + dim] операцией <<= с p
96 Вызывает bits.swap(cj)
```

<a id="sym-1738900"></a>

## boost::random::qrng_detail::sobol_lattice::iter_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 99 · function

```
container_type::const_iterator boost::random::qrng_detail::sobol_lattice::iter_at(std::size_t n) const
```

AST · строки 99–103

```
101 Вызывает BOOST_ASSERT(!(n > bits.size()))
102 Возвращает bits.begin() + n
```

<a id="sym-1738901"></a>

## boost::random::sobol_engine::sobol_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 152 · function

```
boost::random::sobol_engine::sobol_engine(std::size_t s)
```

AST · строки 152–154

```
153 Инициализирует — : base_t(s)
154 Пустое тело функции.
```

<a id="sym-1738902"></a>

## boost::random::sobol_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 163 · function

```
BOOST_CONSTEXPR result_type min boost::random::sobol_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 163–164

```
164 Возвращает (base_t::min)()
```

<a id="sym-1738903"></a>

## boost::random::sobol_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 167 · function

```
BOOST_CONSTEXPR result_type max boost::random::sobol_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 167–168

```
168 Возвращает (base_t::max)()
```

<a id="sym-1738904"></a>

## boost::random::sobol_engine::dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 171 · function

```
std::size_t boost::random::sobol_engine::dimension() const
```

Возвращает результат base_t::dimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает base_t::dimension()
```

<a id="sym-1738905"></a>

## boost::random::sobol_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 174 · function

```
void boost::random::sobol_engine::seed()
```

Передаёт управление base_t::seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает base_t::seed()
```

<a id="sym-1738906"></a>

## boost::random::sobol_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 180 · function

```
void boost::random::sobol_engine::seed(UIntType init)
```

Передаёт управление base_t::seed с аргументами init. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает base_t::seed(init)
```

<a id="sym-1738907"></a>

## boost::random::sobol_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 186 · function

```
result_type boost::random::sobol_engine::operator ()()
```

AST · строки 186–189

```
188 Возвращает base_t::operator()()
```

<a id="sym-1738908"></a>

## boost::random::sobol_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 192 · function

```
void boost::random::sobol_engine::discard(boost::uintmax_t z)
```

Передаёт управление base_t::discard с аргументами z. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает base_t::discard(z)
```

<a id="sym-1738909"></a>

## boost::random::sobol_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 198 · function

```
boost::random::sobol_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(sobol_engine,x,y)
```

AST · строки 198–199

```
199 Возвращает static_cast<const base_t&>(x) == y
```

<a id="sym-1738910"></a>

## boost::random::sobol_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 205 · function

```
sobol_engine boost::random::sobol_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,sobol_engine,s)
```

AST · строки 205–206

```
206 Возвращает os << static_cast<const base_t&>(s)
```

<a id="sym-1738911"></a>

## boost::random::sobol_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/sobol.hpp, строка 209 · function

```
boost::random::sobol_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,sobol_engine,s)
```

AST · строки 209–210

```
210 Возвращает is >> static_cast<base_t&>(s)
```

<a id="sym-1738912"></a>

## boost::random::splitmix64::concatenate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 38 · function

```
std::uint64_t boost::random::splitmix64::concatenate(std::uint32_t word1,std::uint32_t word2)
```

AST · строки 38–41

```
40 Возвращает static_cast<std::uint64_t>(word1) << 32 | word2
```

<a id="sym-1738913"></a>

## boost::random::splitmix64::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 51 · function

```
void boost::random::splitmix64::seed(result_type value=0)
```

AST · строки 51–61

```
53 Если (value == 0)
55   Записывает в state_ значение UINT64_C(0xA164B43C8F634A13)
57 Иначе
59   Записывает в state_ значение value
```

<a id="sym-1738914"></a>

## boost::random::splitmix64::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 67 · function

```
void boost::random::splitmix64::seed(Sseq & seq)
```

AST · строки 67–73

```
69 Объявляет — std::array<std::uint32_t, 2> seeds;
70 Вызывает seq.generate(seeds.begin(), seeds.end())
72 Записывает в state_ значение concatenate(seeds[0], seeds[1])
```

<a id="sym-1738915"></a>

## boost::random::splitmix64::splitmix64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 79 · function

```
boost::random::splitmix64::splitmix64(Sseq & seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает seed(seq)
```

<a id="sym-1738916"></a>

## boost::random::splitmix64::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 86 · function

```
void boost::random::splitmix64::seed(T value=0)
```

AST · строки 86–89

```
88 Вызывает seed(static_cast<std::uint64_t>(value))
```

<a id="sym-1738917"></a>

## boost::random::splitmix64::splitmix64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 92 · function

```
boost::random::splitmix64::splitmix64(std::uint64_t state=0)
```

Передаёт управление seed с аргументами state. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает seed(state)
```

<a id="sym-1738918"></a>

## boost::random::splitmix64::splitmix64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 97 · prototype

```
boost::random::splitmix64::splitmix64(const splitmix64 & other)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1738919"></a>

## boost::random::splitmix64::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 98 · prototype

```
splitmix64 & boost::random::splitmix64::operator =(const splitmix64 & other)
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1738920"></a>

## boost::random::splitmix64::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 101 · function

```
result_type boost::random::splitmix64::next()
```

AST · строки 101–108

```
103 Объявляет — std::uint64_t z {state_ += UINT64_C(0x9E3779B97F4A7C15)};
104 Записывает в z значение (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9)
105 Записывает в z значение (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB)
107 Возвращает z ^ (z >> 31)
```

<a id="sym-1738921"></a>

## boost::random::splitmix64::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 111 · function

```
result_type boost::random::splitmix64::operator ()()
```

Возвращает результат next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает next()
```

<a id="sym-1738922"></a>

## boost::random::splitmix64::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 117 · function

```
void boost::random::splitmix64::discard(std::uint64_t z)
```

AST · строки 117–123

```
119 Цикл — for (std::uint64_t i {}; i < z; ++i)
121   Вызывает next()
```

<a id="sym-1738923"></a>

## boost::random::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 129 · function

```
bool boost::random::operator ==(const splitmix64 & lhs,const splitmix64 & rhs)
```

Результат определяет оператор == для левого операнда lhs.state_ и правого операнда rhs.state_.

AST · строки 129–132

```
131 Возвращает lhs.state_ == rhs.state_
```

<a id="sym-1738924"></a>

## boost::random::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 138 · function

```
bool boost::random::operator !=(const splitmix64 & lhs,const splitmix64 & rhs)
```

AST · строки 138–141

```
140 Возвращает !(lhs == rhs)
```

<a id="sym-1738925"></a>

## boost::random::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 145 · function

```
std::basic_ostream<CharT,Traits> & boost::random::operator <<(std::basic_ostream<CharT,Traits> & ost,const splitmix64 & e)
```

AST · строки 145–150

```
148 Операция — ost << e.state_
149 Возвращает ost
```

<a id="sym-1738926"></a>

## boost::random::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 154 · function

```
std::basic_istream<CharT,Traits> & boost::random::operator >>(std::basic_istream<CharT,Traits> & ist,splitmix64 & e)
```

AST · строки 154–170

```
157 Объявляет — std::string sstate;
158 Объявляет — CharT val;
159 Цикл с условием — while (ist >> val)
161   Если (std::isdigit(val))
163     Вызывает sstate.push_back(val)
167 Записывает в e.state_ значение std::strtoull(sstate.c_str(), nullptr, 10)
169 Возвращает ist
```

<a id="sym-1738927"></a>

## boost::random::splitmix64::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 174 · function

```
void boost::random::splitmix64::generate(FIter first,FIter last)
```

AST · строки 174–180

```
176 Цикл с условием — while (first != last)
178   Записывает в *first++ значение next()
```

<a id="sym-1738928"></a>

## boost::random::splitmix64::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 186 · function

```
boost::random::splitmix64::result_type(max)
```

AST · строки 186–189

```
188 Возвращает (std::numeric_limits<std::uint64_t>::max)()
```

<a id="sym-1738929"></a>

## boost::random::splitmix64::result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/splitmix64.hpp, строка 195 · function

```
boost::random::splitmix64::result_type(min)
```

AST · строки 195–198

```
197 Возвращает (std::numeric_limits<std::uint64_t>::min)()
```

<a id="sym-1738930"></a>

## boost::random::student_t_distribution::param_type::param_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 52 · function

```
boost::random::student_t_distribution::param_type::param_type(RealType n_arg=RealType (1.0))
```

AST · строки 52–54

```
53 Инициализирует — : _n(n_arg)
54 Пустое тело функции.
```

<a id="sym-1738931"></a>

## boost::random::student_t_distribution::param_type::n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 57 · function

```
RealType boost::random::student_t_distribution::param_type::n() const
```

AST · строки 57–57

```
57 Возвращает _n
```

<a id="sym-1738932"></a>

## boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 60 · function

```
boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,param_type,parm)
```

AST · строки 60–61

```
61 Операция — os << parm._n
61 Возвращает os
```

<a id="sym-1738933"></a>

## boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 64 · function

```
boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,param_type,parm)
```

AST · строки 64–65

```
65 Операция — is >> parm._n
65 Возвращает is
```

<a id="sym-1738934"></a>

## boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 68 · function

```
boost::random::student_t_distribution::param_type::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(param_type,lhs,rhs)
```

Результат определяет оператор == для левого операнда lhs._n и правого операнда rhs._n.

AST · строки 68–69

```
69 Возвращает lhs._n == rhs._n
```

<a id="sym-1738935"></a>

## boost::random::student_t_distribution::student_t_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 83 · function

```
boost::random::student_t_distribution::student_t_distribution(RealType n_arg=RealType (1.0))
```

AST · строки 83–85

```
84 Инициализирует — : _normal(), _chi_squared(n_arg)
85 Пустое тело функции.
```

<a id="sym-1738936"></a>

## boost::random::student_t_distribution::student_t_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 87 · function

```
boost::random::student_t_distribution::student_t_distribution(const param_type & parm)
```

AST · строки 87–89

```
88 Инициализирует — : _normal(), _chi_squared(parm.n())
89 Пустое тело функции.
```

<a id="sym-1738937"></a>

## boost::random::student_t_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 96 · function

```
RealType boost::random::student_t_distribution::operator ()(URNG & urng)
```

AST · строки 96–100

```
98 Объявляет — using std::sqrt;
99 Возвращает _normal(urng) / sqrt(_chi_squared(urng) / n())
```

<a id="sym-1738938"></a>

## boost::random::student_t_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 107 · function

```
RealType boost::random::student_t_distribution::operator ()(URNG & urng,const param_type & parm) const
```

AST · строки 107–110

```
109 Возвращает student_t_distribution(parm)(urng)
```

<a id="sym-1738939"></a>

## boost::random::student_t_distribution::n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 113 · function

```
RealType boost::random::student_t_distribution::n() const
```

Возвращает результат _chi_squared.n без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает _chi_squared.n()
```

<a id="sym-1738940"></a>

## boost::random::student_t_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 116 · function

```
RealType min boost::random::student_t_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 116–117

```
117 Возвращает -std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738941"></a>

## boost::random::student_t_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 119 · function

```
RealType max boost::random::student_t_distribution::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 119–120

```
120 Возвращает std::numeric_limits<RealType>::infinity()
```

<a id="sym-1738942"></a>

## boost::random::student_t_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 123 · function

```
param_type boost::random::student_t_distribution::param() const
```

AST · строки 123–123

```
123 Возвращает param_type(n())
```

<a id="sym-1738943"></a>

## boost::random::student_t_distribution::param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 125 · function

```
void boost::random::student_t_distribution::param(const param_type & parm)
```

AST · строки 125–130

```
127 Операция — typedef chi_squared_distribution<RealType> chi_squared_type;
128 Объявляет — typename chi_squared_type::param_type chi_squared_param(parm.n());
129 Вызывает _chi_squared.param(chi_squared_param)
```

<a id="sym-1738944"></a>

## boost::random::student_t_distribution::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 136 · function

```
void boost::random::student_t_distribution::reset()
```

AST · строки 136–140

```
138 Вызывает _normal.reset()
139 Вызывает _chi_squared.reset()
```

<a id="sym-1738945"></a>

## boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 143 · function

```
boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,student_t_distribution,td)
```

AST · строки 143–147

```
145 Операция — os << td.param()
146 Возвращает os
```

<a id="sym-1738946"></a>

## boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 150 · function

```
boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,student_t_distribution,td)
```

AST · строки 150–157

```
152 Объявляет — param_type parm;
153 Если (is >> parm)
154   Вызывает td.param(parm)
156 Возвращает is
```

<a id="sym-1738947"></a>

## boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/student_t_distribution.hpp, строка 163 · function

```
boost::random::student_t_distribution::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(student_t_distribution,lhs,rhs)
```

AST · строки 163–164

```
164 Возвращает lhs._normal == rhs._normal && lhs._chi_squared == rhs._chi_squared
```

<a id="sym-1738948"></a>

## boost::random::detail::subtract_with_carry_discard::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 46 · function

```
void boost::random::detail::subtract_with_carry_discard::apply(Engine & eng,boost::uintmax_t z)
```

AST · строки 46–94

```
48 Операция — typedef typename Engine::result_type IntType;
49 Объявляет — const std::size_t short_lag = Engine::short_lag;
50 Объявляет — const std::size_t long_lag = Engine::long_lag;
51 Объявляет — std::size_t k = eng.k;
52 Объявляет — IntType carry = eng.carry;
53 Если (k != 0)
55   Если (k < short_lag)
56     Объявляет — std::size_t limit = (short_lag - k) < z? short_lag : (k + static_cast<std::size_t>(z));
58     Цикл — for(std::size_t j = k; j < limit; ++j)
59       Записывает в carry значение eng.do_update(j, j + long_lag - short_lag, carry)
62   Объявляет — std::size_t limit = (long_lag - k) < z? long_lag : (k + static_cast<std::size_t>(z));
64   Объявляет — std::size_t start = (k < short_lag ? short_lag : k);
65   Цикл — for(std::size_t j = start; j < limit; ++j)
66     Записывает в carry значение eng.do_update(j, j - short_lag, carry)
70 Записывает в k значение ((z % long_lag) + k) % long_lag
72 Если (k < z)
74   Цикл — for(std::size_t i = 0; i < (z - k) / long_lag; ++i)
75     Цикл — for(std::size_t j = 0; j < short_lag; ++j)
76       Записывает в carry значение eng.do_update(j, j + long_lag - short_lag, carry)
78     Цикл — for(std::size_t j = short_lag; j < long_lag; ++j)
79       Записывает в carry значение eng.do_update(j, j - short_lag, carry)
84   Объявляет — std::size_t limit = short_lag < k? short_lag : k;
85   Цикл — for(std::size_t j = 0; j < limit; ++j)
86     Записывает в carry значение eng.do_update(j, j + long_lag - short_lag, carry)
88   Цикл — for(std::size_t j = short_lag; j < k; ++j)
89     Записывает в carry значение eng.do_update(j, j - short_lag, carry)
92 Записывает в eng.carry значение carry
93 Записывает в eng.k значение k
```

<a id="sym-1738949"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 115 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(std::size_t,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738950"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 116 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(std::size_t,long_lag=r)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738951"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 117 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(std::size_t,short_lag=s)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738952"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 118 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(uint32_t,default_seed=19780503u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738953"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 121 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Required by the old Boost.Random concepts
```

<a id="sym-1738954"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 123 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_CONSTANT(result_type,modulus=(result_type (1)<<w))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Backwards compatibility
```

<a id="sym-1738955"></a>

## boost::random::subtract_with_carry_engine::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 125 · prototype

```
boost::random::subtract_with_carry_engine::BOOST_STATIC_ASSERT(std::numeric_limits<result_type>::is_integer)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1738956"></a>

## boost::random::subtract_with_carry_engine::subtract_with_carry_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 131 · function

```
boost::random::subtract_with_carry_engine::subtract_with_carry_engine()
```

Передаёт управление seed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает seed()
```

<a id="sym-1738957"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 136 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(subtract_with_carry_engine,IntType,value)
```

Передаёт управление seed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 136–138

```
138 Вызывает seed(value)
```

<a id="sym-1738958"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 143 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(subtract_with_carry_engine,SeedSeq,seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
145 Вызывает seed(seq)
```

<a id="sym-1738959"></a>

## boost::random::subtract_with_carry_engine::subtract_with_carry_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 153 · function

```
boost::random::subtract_with_carry_engine::subtract_with_carry_engine(It & first,It last)
```

Передаёт управление seed с аргументами first,last. Сам вызов записан как отдельная инструкция.

AST · строки 153–154

```
154 Вызывает seed(first,last)
```

<a id="sym-1738960"></a>

## boost::random::subtract_with_carry_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 159 · function

```
void boost::random::subtract_with_carry_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 159–159

```
159 Вызывает seed(default_seed)
```

<a id="sym-1738961"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 160 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(subtract_with_carry_engine,IntType,value)
```

AST · строки 160–167

```
163 Операция — typedef linear_congruential_engine<uint32_t,40014,0,2147483563> gen_t;
164 Объявляет — gen_t intgen(static_cast<boost::uint32_t>(value == 0 ? default_seed : value));
165 Объявляет — detail::generator_seed_seq<gen_t> gen(intgen);
166 Вызывает seed(gen)
```

<a id="sym-1738962"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 170 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(subtract_with_carry,SeedSeq,seq)
```

AST · строки 170–175

```
172 Вызывает detail::seed_array_int<w>(seq, x)
173 Записывает в carry значение (x[long_lag-1] == 0)
174 Записывает в k значение 0
```

<a id="sym-1738963"></a>

## boost::random::subtract_with_carry_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 184 · function

```
void boost::random::subtract_with_carry_engine::seed(It & first,It last)
```

AST · строки 184–189

```
186 Вызывает detail::fill_array_int<w>(first, last, x)
187 Записывает в carry значение (x[long_lag-1] == 0)
188 Записывает в k значение 0
```

<a id="sym-1738964"></a>

## boost::random::subtract_with_carry_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 192 · function

```
BOOST_CONSTEXPR result_type min boost::random::subtract_with_carry_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 192–193

```
193 Возвращает 0
```

<a id="sym-1738965"></a>

## boost::random::subtract_with_carry_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 195 · function

```
BOOST_CONSTEXPR result_type max boost::random::subtract_with_carry_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 195–196

```
196 Возвращает boost::low_bits_mask_t<w>::sig_bits
```

<a id="sym-1738966"></a>

## boost::random::subtract_with_carry_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 199 · function

```
result_type boost::random::subtract_with_carry_engine::operator ()()
```

AST · строки 199–211

```
201 Объявляет — std::size_t short_index = (k < short_lag)? (k + long_lag - short_lag) : (k - short_lag);
205 Записывает в carry значение do_update(k, short_index, carry)
206 Объявляет — IntType result = x[k];
207 Операция — ++k
208 Если (k >= long_lag)
209   Записывает в k значение 0
210 Возвращает result
```

<a id="sym-1738967"></a>

## boost::random::subtract_with_carry_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 214 · function

```
void boost::random::subtract_with_carry_engine::discard(boost::uintmax_t z)
```

Передаёт управление detail::subtract_with_carry_discard::apply с аргументами *this, z. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает detail::subtract_with_carry_discard::apply(*this, z)
```

<a id="sym-1738968"></a>

## boost::random::subtract_with_carry_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 221 · function

```
void boost::random::subtract_with_carry_engine::generate(It first,It last)
```

Передаёт управление detail::generate_from_int с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 221–222

```
222 Вызывает detail::generate_from_int(*this, first, last)
```

<a id="sym-1738969"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 225 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,subtract_with_carry_engine,f)
```

AST · строки 225–231

```
227 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
228   Операция — os << f.compute(j) << ' '
229 Операция — os << f.carry
230 Возвращает os
```

<a id="sym-1738970"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 234 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,subtract_with_carry_engine,f)
```

AST · строки 234–241

```
236 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
237   Операция — is >> f.x[j] >> std::ws
238 Операция — is >> f.carry
239 Записывает в f.k значение 0
240 Возвращает is
```

<a id="sym-1738971"></a>

## boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 247 · function

```
boost::random::subtract_with_carry_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(subtract_with_carry_engine,x_,y)
```

AST · строки 247–253

```
249 Цикл — for(unsigned int j = 0; j < r; ++j)
250   Если (x_.compute(j) != y.compute(j))
251     Возвращает false
252 Возвращает true
```

<a id="sym-1738972"></a>

## boost::random::subtract_with_carry_engine::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 264 · function

```
IntType boost::random::subtract_with_carry_engine::compute(unsigned int index) const
```

AST · строки 264–267

```
266 Возвращает x[(k+index) % long_lag]
```

<a id="sym-1738973"></a>

## boost::random::subtract_with_carry_engine::do_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 271 · function

```
IntType boost::random::subtract_with_carry_engine::do_update(std::size_t current,std::size_t short_index,IntType carry_)
```

AST · строки 271–286

```
273 Объявляет — IntType delta;
274 Объявляет — IntType temp = x[current] + carry_;
275 Если (x[short_index] >= temp)
277   Записывает в delta значение x[short_index] - temp
278   Записывает в carry_ значение 0
279 Иначе
281   Записывает в delta значение modulus - temp + x[short_index]
282   Записывает в carry_ значение 1
284 Записывает в x[current] значение delta
285 Возвращает carry_
```

<a id="sym-1738974"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 342 · prototype

```
boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT(bool,has_fixed_range=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738975"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 343 · prototype

```
boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT(std::size_t,word_size=w)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738976"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 344 · prototype

```
boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT(std::size_t,long_lag=r)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738977"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 345 · prototype

```
boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT(std::size_t,short_lag=s)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738978"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 346 · prototype

```
boost::random::subtract_with_carry_01_engine::BOOST_STATIC_CONSTANT(boost::uint32_t,default_seed=19780503u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1738979"></a>

## boost::random::subtract_with_carry_01_engine::subtract_with_carry_01_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 351 · function

```
boost::random::subtract_with_carry_01_engine::subtract_with_carry_01_engine()
```

AST · строки 351–351

```
351 Вызывает init_modulus()
351 Вызывает seed()
```

<a id="sym-1738980"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 353 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(subtract_with_carry_01_engine,boost::uint32_t,value)
```

AST · строки 353–355

```
355 Вызывает init_modulus()
355 Вызывает seed(value)
```

<a id="sym-1738981"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 360 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_CONSTRUCTOR(subtract_with_carry_01_engine,SeedSeq,seq)
```

AST · строки 360–362

```
362 Вызывает init_modulus()
362 Вызывает seed(seq)
```

<a id="sym-1738982"></a>

## boost::random::subtract_with_carry_01_engine::subtract_with_carry_01_engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 369 · function

```
boost::random::subtract_with_carry_01_engine::subtract_with_carry_01_engine(It & first,It last)
```

AST · строки 369–370

```
370 Вызывает init_modulus()
370 Вызывает seed(first,last)
```

<a id="sym-1738983"></a>

## boost::random::subtract_with_carry_01_engine::init_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 374 · function

```
void boost::random::subtract_with_carry_01_engine::init_modulus()
```

AST · строки 374–381

```
376 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
378   Объявляет — using std::pow;
380 Записывает в _modulus значение pow(RealType(2), RealType(word_size))
```

<a id="sym-1738984"></a>

## boost::random::subtract_with_carry_01_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 388 · function

```
void boost::random::subtract_with_carry_01_engine::seed()
```

Передаёт управление seed с аргументами default_seed. Сам вызов записан как отдельная инструкция.

AST · строки 388–388

```
388 Вызывает seed(default_seed)
```

<a id="sym-1738985"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 391 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ARITHMETIC_SEED(subtract_with_carry_01_engine,boost::uint32_t,value)
```

AST · строки 391–398

```
394 Операция — typedef linear_congruential_engine<uint32_t, 40014, 0, 2147483563> gen_t;
395 Объявляет — gen_t intgen(value == 0 ? default_seed : value);
396 Объявляет — detail::generator_seed_seq<gen_t> gen(intgen);
397 Вызывает seed(gen)
```

<a id="sym-1738986"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 401 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_SEED_SEQ_SEED(subtract_with_carry_01_engine,SeedSeq,seq)
```

AST · строки 401–407

```
404 Вызывает detail::seed_array_real<w>(seq, x)
405 Записывает в carry значение (x[long_lag-1] ? result_type(0) : result_type(1 / _modulus))
406 Записывает в k значение 0
```

<a id="sym-1738987"></a>

## boost::random::subtract_with_carry_01_engine::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 416 · function

```
void boost::random::subtract_with_carry_01_engine::seed(It & first,It last)
```

AST · строки 416–421

```
418 Вызывает detail::fill_array_real<w>(first, last, x)
419 Записывает в carry значение (x[long_lag-1] ? result_type(0) : result_type(1 / _modulus))
420 Записывает в k значение 0
```

<a id="sym-1738988"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 424 · function

```
BOOST_CONSTEXPR result_type min boost::random::subtract_with_carry_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Возвращает результат result_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–425

```
425 Возвращает result_type(0)
```

<a id="sym-1738989"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 427 · function

```
BOOST_CONSTEXPR result_type max boost::random::subtract_with_carry_01_engine::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

Возвращает результат result_type с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–428

```
428 Возвращает result_type(1)
```

<a id="sym-1738990"></a>

## boost::random::subtract_with_carry_01_engine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 431 · function

```
result_type boost::random::subtract_with_carry_01_engine::operator ()()
```

AST · строки 431–443

```
433 Объявляет — std::size_t short_index = (k < short_lag) ? (k + long_lag - short_lag) : (k - short_lag);
437 Записывает в carry значение do_update(k, short_index, carry)
438 Объявляет — RealType result = x[k];
439 Операция — ++k
440 Если (k >= long_lag)
441   Записывает в k значение 0
442 Возвращает result
```

<a id="sym-1738991"></a>

## boost::random::subtract_with_carry_01_engine::discard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 446 · function

```
void boost::random::subtract_with_carry_01_engine::discard(boost::uintmax_t z)
```

Передаёт управление detail::subtract_with_carry_discard::apply с аргументами *this, z. Сам вызов записан как отдельная инструкция.

AST · строки 446–447

```
447 Вызывает detail::subtract_with_carry_discard::apply(*this, z)
```

<a id="sym-1738992"></a>

## boost::random::subtract_with_carry_01_engine::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 451 · function

```
void boost::random::subtract_with_carry_01_engine::generate(Iter first,Iter last)
```

Передаёт управление detail::generate_from_real с аргументами *this, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 451–452

```
452 Вызывает detail::generate_from_real(*this, first, last)
```

<a id="sym-1738993"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 455 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_OSTREAM_OPERATOR(os,subtract_with_carry_01_engine,f)
```

AST · строки 455–464

```
457 Объявляет — std::ios_base::fmtflags oldflags = os.flags(os.dec | os.fixed | os.left);
459 Цикл — for(unsigned int j = 0; j < f.long_lag; ++j)
460   Операция — os << (f.compute(j) * f._modulus) << ' '
461 Операция — os << (f.carry * f._modulus)
462 Вызывает os.flags(oldflags)
463 Возвращает os
```

<a id="sym-1738994"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 467 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_ISTREAM_OPERATOR(is,subtract_with_carry_01_engine,f)
```

AST · строки 467–478

```
469 Объявляет — RealType value;
470 Цикл — for(unsigned int j = 0; j < long_lag; ++j)
471   Операция — is >> value >> std::ws
472   Записывает в f.x[j] значение value / f._modulus
474 Операция — is >> value
475 Записывает в f.carry значение value / f._modulus
476 Записывает в f.k значение 0
477 Возвращает is
```

<a id="sym-1738995"></a>

## boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 481 · function

```
boost::random::subtract_with_carry_01_engine::BOOST_RANDOM_DETAIL_EQUALITY_OPERATOR(subtract_with_carry_01_engine,x_,y)
```

AST · строки 481–487

```
483 Цикл — for(unsigned int j = 0; j < r; ++j)
484   Если (x_.compute(j) != y.compute(j))
485     Возвращает false
486 Возвращает true
```

<a id="sym-1738996"></a>

## boost::random::subtract_with_carry_01_engine::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 494 · function

```
RealType boost::random::subtract_with_carry_01_engine::compute(unsigned int index) const
```

AST · строки 494–497

```
496 Возвращает x[(k+index) % long_lag]
```

<a id="sym-1738997"></a>

## boost::random::subtract_with_carry_01_engine::do_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 501 · function

```
RealType boost::random::subtract_with_carry_01_engine::do_update(std::size_t current,std::size_t short_index,RealType carry_)
```

AST · строки 501–512

```
503 Объявляет — RealType delta = x[short_index] - x[current] - carry_;
504 Если (delta < 0)
505   Обновляет delta операцией += с RealType(1)
506   Записывает в carry_ значение RealType(1)/_modulus
507 Иначе
508   Записывает в carry_ значение 0
510 Записывает в x[current] значение delta
511 Возвращает carry_
```

<a id="sym-1738998"></a>

## boost::random::subtract_with_carry::subtract_with_carry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 545 · function

```
boost::random::subtract_with_carry::subtract_with_carry()
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1738999"></a>

## boost::random::subtract_with_carry::BOOST_RANDOM_DETAIL_GENERATOR_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 546 · function

```
boost::random::subtract_with_carry::BOOST_RANDOM_DETAIL_GENERATOR_CONSTRUCTOR(subtract_with_carry,Gen,gen)
```

Передаёт управление seed с аргументами gen. Сам вызов записан как отдельная инструкция.

AST · строки 546–547

```
547 Вызывает seed(gen)
```

<a id="sym-1739000"></a>

## boost::random::subtract_with_carry::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/random/subtract_with_carry.hpp, строка 548 · function

```
boost::random::subtract_with_carry::BOOST_RANDOM_DETAIL_ARITHMETIC_CONSTRUCTOR(subtract_with_carry,IntType,val)
```

Передаёт управление seed с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 548–550

```
550 Вызывает seed(val)
```

