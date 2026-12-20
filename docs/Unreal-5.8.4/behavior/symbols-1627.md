# Записи 1626001–1627000

[По модулям](README.md) · [Предыдущий том](symbols-1626.md) · [Следующий том](symbols-1628.md)

<a id="sym-1626001"></a>

## boost::chrono::process_user_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 58 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_user_cpu_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626002"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 70 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_system_cpu_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626003"></a>

## boost::chrono::process_system_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 72 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_system_cpu_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626004"></a>

## boost::chrono::process_times::process_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 85 · function

```
boost::chrono::process_times::process_times()
```

AST · строки 85–88

```
86 Инициализирует — : real(0) , user(0) , system(0)
88 Пустое тело функции.
```

<a id="sym-1626005"></a>

## boost::chrono::process_times::process_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 92 · function

```
boost::chrono::process_times::process_times(Rep2 r)
```

AST · строки 92–96

```
94 Инициализирует — : real(r) , user(r) , system(r)
96 Пустое тело функции.
```

<a id="sym-1626006"></a>

## boost::chrono::process_times::process_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 99 · function

```
boost::chrono::process_times::process_times(process_times<Rep2> const & rhs)
```

AST · строки 99–103

```
101 Инициализирует — : real(rhs.real) , user(rhs.user) , system(rhs.system)
103 Пустое тело функции.
```

<a id="sym-1626007"></a>

## boost::chrono::process_times::process_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 104 · function

```
boost::chrono::process_times::process_times(rep r,rep u,rep s)
```

AST · строки 104–110

```
108 Инициализирует — : real(r) , user(u) , system(s)
110 Пустое тело функции.
```

<a id="sym-1626008"></a>

## boost::chrono::process_times::operator rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 117 · function

```
boost::chrono::process_times::operator rep() const
```

Границы Ctags · строки 117–120

```
119 Возвращает real
```

<a id="sym-1626009"></a>

## boost::chrono::process_times::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 123 · function

```
bool boost::chrono::process_times::operator ==(process_times<Rep2> const & rhs)
```

AST · строки 123–127

```
124 Возвращает (real==rhs.real && user==rhs.user && system==rhs.system)
```

<a id="sym-1626010"></a>

## boost::chrono::process_times::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 129 · function

```
process_times & boost::chrono::process_times::operator +=(process_times const & rhs)
```

Границы Ctags · строки 129–136

```
132 Обновляет real операцией += с rhs.real
133 Обновляет user операцией += с rhs.user
134 Обновляет system операцией += с rhs.system
135 Возвращает *this
```

<a id="sym-1626011"></a>

## boost::chrono::process_times::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 137 · function

```
process_times & boost::chrono::process_times::operator -=(process_times const & rhs)
```

Границы Ctags · строки 137–144

```
140 Обновляет real операцией -= с rhs.real
141 Обновляет user операцией -= с rhs.user
142 Обновляет system операцией -= с rhs.system
143 Возвращает *this
```

<a id="sym-1626012"></a>

## boost::chrono::process_times::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 145 · function

```
process_times & boost::chrono::process_times::operator *=(process_times const & rhs)
```

Границы Ctags · строки 145–152

```
148 Обновляет real операцией *= с rhs.real
149 Обновляет user операцией *= с rhs.user
150 Обновляет system операцией *= с rhs.system
151 Возвращает *this
```

<a id="sym-1626013"></a>

## boost::chrono::process_times::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 153 · function

```
process_times & boost::chrono::process_times::operator *=(rep const & rhs)
```

Границы Ctags · строки 153–159

```
155 Обновляет real операцией *= с rhs
156 Обновляет user операцией *= с rhs
157 Обновляет system операцией *= с rhs
158 Возвращает *this
```

<a id="sym-1626014"></a>

## boost::chrono::process_times::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 160 · function

```
process_times & boost::chrono::process_times::operator /=(process_times const & rhs)
```

Границы Ctags · строки 160–166

```
162 Обновляет real операцией /= с rhs.real
163 Обновляет user операцией /= с rhs.user
164 Обновляет system операцией /= с rhs.system
165 Возвращает *this
```

<a id="sym-1626015"></a>

## boost::chrono::process_times::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 167 · function

```
process_times & boost::chrono::process_times::operator /=(rep const & rhs)
```

Границы Ctags · строки 167–173

```
169 Обновляет real операцией /= с rhs
170 Обновляет user операцией /= с rhs
171 Обновляет system операцией /= с rhs
172 Возвращает *this
```

<a id="sym-1626016"></a>

## boost::chrono::process_times::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 174 · function

```
bool boost::chrono::process_times::operator <(process_times const & rhs) const
```

AST · строки 174–182

```
176 Если (real < rhs.real)
176   Возвращает true
177 Если (real > rhs.real)
177   Возвращает false
178 Если (user < rhs.user)
178   Возвращает true
179 Если (user > rhs.user)
179   Возвращает false
180 Если (system < rhs.system)
180   Возвращает true
181 Иначе
181   Возвращает false
```

<a id="sym-1626017"></a>

## boost::chrono::process_times::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 185 · function

```
void boost::chrono::process_times::print(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 185–188

```
187 Операция — os << "{"<< real <<";"<< user <<";"<< system << "}"
```

<a id="sym-1626018"></a>

## boost::chrono::process_times::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 191 · function

```
void boost::chrono::process_times::read(std::basic_istream<CharT,Traits> & is)
```

AST · строки 191–207

```
193 Операция — typedef std::istreambuf_iterator<CharT, Traits> in_iterator;
194 Объявляет — in_iterator i(is);
195 Объявляет — in_iterator e;
196 Если (i == e || *i++ != '{')
198   Вызывает is.setstate(is.failbit | is.eofbit)
199   Завершает вызов без значения
201 Объявляет — CharT x,y,z;
202 Операция — is >> real >> x >> user >> y >> system >> z
203 Если (!is.good() || (x != ';')|| (y != ';')|| (z != '}'))
205   Вызывает is.setstate(is.failbit)
```

<a id="sym-1626019"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 243 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const duration<process_times<Rep1>,Period1> & lhs,const duration<process_times<Rep2>,Period2> & rhs)
```

AST · строки 243–249

```
246 Возвращает boost::chrono::detail::duration_eq< duration<Rep1, Period1>, duration<Rep2, Period2> >()(duration<Rep1, Period1>(lhs.count().real), duration<Rep2, Period2>(rhs.count().real))
```

<a id="sym-1626020"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 254 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const duration<process_times<Rep1>,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 254–259

```
257 Возвращает boost::chrono::detail::duration_eq< duration<Rep1, Period1>, duration<Rep2, Period2> >()(duration<Rep1, Period1>(lhs.count().real), rhs)
```

<a id="sym-1626021"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 264 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const duration<Rep1,Period1> & lhs,const duration<process_times<Rep2>,Period2> & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 264–268

```
267 Возвращает rhs == lhs
```

<a id="sym-1626022"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 276 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const duration<process_times<Rep1>,Period1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 276–281

```
279 Возвращает boost::chrono::detail::duration_lt< duration<Rep1, Period1>, duration<Rep2, Period2> >()(duration<Rep1, Period1>(lhs.count().real), rhs)
```

<a id="sym-1626023"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 286 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const duration<Rep1,Period1> & lhs,const duration<process_times<Rep2>,Period2> & rhs)
```

AST · строки 286–291

```
289 Возвращает boost::chrono::detail::duration_lt< duration<Rep1, Period1>, duration<Rep2, Period2> >()(lhs, duration<Rep2, Period2>(rhs.count().real))
```

<a id="sym-1626024"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 296 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const duration<process_times<Rep1>,Period1> & lhs,const duration<process_times<Rep2>,Period2> & rhs)
```

AST · строки 296–302

```
299 Возвращает boost::chrono::detail::duration_lt< duration<Rep1, Period1>, duration<Rep2, Period2> >()(duration<Rep1, Period1>(lhs.count().real), duration<Rep2, Period2>(rhs.count().real))
```

<a id="sym-1626025"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 318 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_cpu_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626026"></a>

## boost::chrono::process_cpu_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 320 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::process_cpu_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626027"></a>

## boost::chrono::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 327 · function

```
std::basic_ostream<CharT,Traits> & boost::chrono::operator <<(std::basic_ostream<CharT,Traits> & os,process_times<Rep> const & rhs)
```

AST · строки 327–332

```
330 Вызывает rhs.print(os)
331 Возвращает os
```

<a id="sym-1626028"></a>

## boost::chrono::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 336 · function

```
std::basic_istream<CharT,Traits> & boost::chrono::operator >>(std::basic_istream<CharT,Traits> & is,process_times<Rep> & rhs)
```

AST · строки 336–341

```
339 Вызывает rhs.read(is)
340 Возвращает is
```

<a id="sym-1626029"></a>

## boost::chrono::duration_values::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 348 · function

```
Res boost::chrono::duration_values::zero()
```

Возвращает результат Res без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает Res()
```

<a id="sym-1626030"></a>

## boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 352 · function

```
Res max boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 352–357

```
354 Возвращает Res((std::numeric_limits<Rep>::max)(), (std::numeric_limits<Rep>::max)(), (std::numeric_limits<Rep>::max)())
```

<a id="sym-1626031"></a>

## boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 358 · function

```
Res min boost::chrono::duration_values::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 358–363

```
360 Возвращает Res((std::numeric_limits<Rep>::min)(), (std::numeric_limits<Rep>::min)(), (std::numeric_limits<Rep>::min)())
```

<a id="sym-1626032"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 369 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 369–377

```
371 Объявляет — static const CharT u[] = { 'p', 'r', 'o', 'c', 'e', 's', 's', '_', 'r', 'e', 'a', 'l', '_', 'c', 'l', 'o', 'c', 'k' };
374 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
376 Возвращает str
```

<a id="sym-1626033"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 378 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 378–385

```
380 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'p', 'r', 'o', 'c', 'e', 's', 's', ' ', 's', 't', 'a', 'r', 't', '-', 'u', 'p' };
383 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
384 Возвращает str
```

<a id="sym-1626034"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 392 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 392–400

```
394 Объявляет — static const CharT u[] = { 'p', 'r', 'o', 'c', 'e', 's', 's', '_', 'u', 's', 'e', 'r', '_', 'c', 'l', 'o', 'c', 'k' };
397 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
399 Возвращает str
```

<a id="sym-1626035"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 401 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 401–408

```
403 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'p', 'r', 'o', 'c', 'e', 's', 's', ' ', 's', 't', 'a', 'r', 't', '-', 'u', 'p' };
406 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
407 Возвращает str
```

<a id="sym-1626036"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 414 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 414–422

```
416 Объявляет — static const CharT u[] = { 'p', 'r', 'o', 'c', 'e', 's', 's', '_', 's', 'y', 's', 't', 'e', 'm', '_', 'c', 'l', 'o', 'c', 'k' };
419 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
421 Возвращает str
```

<a id="sym-1626037"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 423 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 423–430

```
425 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'p', 'r', 'o', 'c', 'e', 's', 's', ' ', 's', 't', 'a', 'r', 't', '-', 'u', 'p' };
428 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
429 Возвращает str
```

<a id="sym-1626038"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 436 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 436–443

```
438 Объявляет — static const CharT u[] = { 'p', 'r', 'o', 'c', 'e', 's', 's', '_', 'c', 'l', 'o', 'c', 'k' };
440 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
442 Возвращает str
```

<a id="sym-1626039"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 444 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 444–451

```
446 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'p', 'r', 'o', 'c', 'e', 's', 's', ' ', 's', 't', 'a', 'r', 't', '-', 'u', 'p' };
449 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
450 Возвращает str
```

<a id="sym-1626040"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 467 · function

```
Res min std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 467–472

```
469 Возвращает Res((std::numeric_limits<Rep>::min)(), (std::numeric_limits<Rep>::min)(), (std::numeric_limits<Rep>::min)())
```

<a id="sym-1626041"></a>

## std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 473 · function

```
Res max std::numeric_limits::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 473–478

```
475 Возвращает Res((std::numeric_limits<Rep>::max)(), (std::numeric_limits<Rep>::max)(), (std::numeric_limits<Rep>::max)())
```

<a id="sym-1626042"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/process_cpu_clocks.hpp, строка 479 · function

```
Res std::numeric_limits::lowest()
```

Границы Ctags · строки 479–482

```
481 Возвращает (min)()
```

<a id="sym-1626043"></a>

## boost::chrono::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/round.hpp, строка 27 · function

```
To boost::chrono::round(const duration<Rep,Period> & d)
```

AST · строки 27–54

```
29 Операция — typedef typename common_type<To, duration<Rep, Period> >::type result_type;
30 Объявляет — result_type diff0;
31 Объявляет — result_type diff1;
33 Объявляет — To t0 = duration_cast<To>(d);
34 Объявляет — To t1 = t0;
35 Если (t0>d)
36   Операция — --t1
37   Записывает в diff0 значение t0 - d
38   Записывает в diff1 значение d - t1
39 Иначе
40   Операция — ++t1
41   Записывает в diff0 значение d - t0
42   Записывает в diff1 значение t1 - d
45 Если (diff0 == diff1)
47   Если (t0.count() & 1)
48     Возвращает t1
49   Возвращает t0
51 Иначе
51   Если (diff0 < diff1)
52     Возвращает t0
53 Возвращает t1
```

<a id="sym-1626044"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 137 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::system_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626045"></a>

## boost::chrono::system_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 139 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::system_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626046"></a>

## boost::chrono::system_clock::to_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 142 · prototype

```
BOOST_CHRONO_INLINE std::time_t boost::chrono::system_clock::to_time_t(const time_point & t)
```

[Разбор связанной реализации](symbols-1626.md#sym-1625558)

<a id="sym-1626047"></a>

## boost::chrono::system_clock::from_time_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 143 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::system_clock::from_time_t(std::time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626048"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 163 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::steady_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626049"></a>

## boost::chrono::steady_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 165 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::steady_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626050"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 180 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 180–187

```
182 Объявляет — static const CharT u[] = { 's', 'y', 's', 't', 'e', 'm', '_', 'c', 'l', 'o', 'c', 'k' };
184 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
186 Возвращает str
```

<a id="sym-1626051"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 188 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 188–196

```
190 Объявляет — static const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'J', 'a', 'n', ' ', '1', ',', ' ', '1', '9', '7', '0' };
193 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
195 Возвращает str
```

<a id="sym-1626052"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 204 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 204–212

```
206 Объявляет — static const CharT u[] = { 's', 't', 'e', 'a', 'd', 'y', '_', 'c', 'l', 'o', 'c', 'k' };
209 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
211 Возвращает str
```

<a id="sym-1626053"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/system_clocks.hpp, строка 213 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 213–219

```
215 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 'b', 'o', 'o', 't' };
217 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u) / sizeof(u[0]));
218 Возвращает str
```

<a id="sym-1626054"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/thread_clock.hpp, строка 37 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::thread_clock::now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626055"></a>

## boost::chrono::thread_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/thread_clock.hpp, строка 39 · prototype

```
BOOST_CHRONO_INLINE time_point boost::chrono::thread_clock::now(system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626056"></a>

## boost::chrono::clock_string::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/thread_clock.hpp, строка 46 · function

```
std::basic_string<CharT> boost::chrono::clock_string::name()
```

AST · строки 46–53

```
48 Объявляет — static const CharT u[] = { 't', 'h', 'r', 'e', 'a', 'd', '_', 'c', 'l','o', 'c', 'k'};
51 Объявляет — static const std::basic_string<CharT> str(u, u + sizeof(u)/sizeof(u[0]));
52 Возвращает str
```

<a id="sym-1626057"></a>

## boost::chrono::clock_string::since

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/thread_clock.hpp, строка 54 · function

```
std::basic_string<CharT> boost::chrono::clock_string::since()
```

AST · строки 54–60

```
56 Объявляет — const CharT u[] = { ' ', 's', 'i', 'n', 'c', 'e', ' ', 't', 'h', 'r', 'e', 'a', 'd', ' ', 's', 't', 'a', 'r', 't', '-', 'u', 'p'};
58 Объявляет — const std::basic_string<CharT> str(u, u + sizeof(u)/sizeof(u[0]));
59 Возвращает str
```

<a id="sym-1626058"></a>

## boost::chrono::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 86 · prototype

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<Duration1,duration<Rep2,Period2>>::type> boost::chrono::operator +(const time_point<Clock,Duration1> & lhs,const duration<Rep2,Period2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626085)

<a id="sym-1626059"></a>

## boost::chrono::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 93 · prototype

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<duration<Rep1,Period1>,Duration2>::type> boost::chrono::operator +(const duration<Rep1,Period1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626086)

<a id="sym-1626060"></a>

## boost::chrono::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 100 · prototype

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<Duration1,duration<Rep2,Period2>>::type> boost::chrono::operator -(const time_point<Clock,Duration1> & lhs,const duration<Rep2,Period2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626087)

<a id="sym-1626061"></a>

## boost::chrono::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 106 · prototype

```
BOOST_CONSTEXPR typename common_type<Duration1,Duration2>::type boost::chrono::operator -(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626088)

<a id="sym-1626062"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 114 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626089)

<a id="sym-1626063"></a>

## boost::chrono::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 119 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator !=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626090)

<a id="sym-1626064"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 124 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626091)

<a id="sym-1626065"></a>

## boost::chrono::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 129 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator <=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626093)

<a id="sym-1626066"></a>

## boost::chrono::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 134 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator >(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626092)

<a id="sym-1626067"></a>

## boost::chrono::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 139 · prototype

```
BOOST_CONSTEXPR bool boost::chrono::operator >=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626094)

<a id="sym-1626068"></a>

## boost::chrono::time_point_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 146 · prototype

```
BOOST_CONSTEXPR time_point<Clock,ToDuration> boost::chrono::time_point_cast(const time_point<Clock,Duration> & t)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626095)

<a id="sym-1626069"></a>

## boost::chrono::time_point::time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 171 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::time_point::time_point()
```

AST · строки 171–172

```
171 Инициализирует — : d_(duration::zero())
172 Пустое тело функции.
```

<a id="sym-1626070"></a>

## boost::chrono::time_point::time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 174 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::time_point::time_point(const duration & d)
```

AST · строки 174–176

```
175 Инициализирует — : d_(d)
176 Пустое тело функции.
```

<a id="sym-1626071"></a>

## boost::chrono::time_point::time_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 181 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR boost::chrono::time_point::time_point(const time_point<clock,Duration2> & t,typename boost::enable_if<boost::is_convertible<Duration2,duration>>::type * =BOOST_NULLPTR)
```

AST · строки 181–189

```
187 Инициализирует — : d_(t.time_since_epoch())
188 Пустое тело функции.
```

<a id="sym-1626072"></a>

## boost::chrono::time_point::time_since_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 193 · function

```
BOOST_CONSTEXPR duration boost::chrono::time_point::time_since_epoch() const
```

AST · строки 193–196

```
195 Возвращает d_
```

<a id="sym-1626073"></a>

## boost::chrono::time_point::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 202 · function

```
BOOST_CONSTEXPR time_point boost::chrono::time_point::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 202–202

```
202 Возвращает *this
```

<a id="sym-1626074"></a>

## boost::chrono::time_point::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 204 · function

```
BOOST_CONSTEXPR time_point boost::chrono::time_point::operator -() const
```

Возвращает результат time_point с аргументами -d_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает time_point(-d_)
```

<a id="sym-1626075"></a>

## boost::chrono::time_point::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 205 · function

```
time_point & boost::chrono::time_point::operator ++()
```

Границы Ctags · строки 205–205

```
205 Операция — ++d_
205 Возвращает *this
```

<a id="sym-1626076"></a>

## boost::chrono::time_point::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 206 · function

```
time_point boost::chrono::time_point::operator ++(int)
```

Возвращает результат time_point с аргументами d_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает time_point(d_++)
```

<a id="sym-1626077"></a>

## boost::chrono::time_point::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 207 · function

```
time_point & boost::chrono::time_point::operator --()
```

Границы Ctags · строки 207–207

```
207 Операция — --d_
207 Возвращает *this
```

<a id="sym-1626078"></a>

## boost::chrono::time_point::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 208 · function

```
time_point boost::chrono::time_point::operator --(int)
```

Возвращает результат time_point с аргументами d_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает time_point(d_--)
```

<a id="sym-1626079"></a>

## boost::chrono::time_point::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 210 · function

```
time_point & boost::chrono::time_point::operator +=(const rep & r)
```

Границы Ctags · строки 210–210

```
210 Обновляет d_ операцией += с duration(r)
210 Возвращает *this
```

<a id="sym-1626080"></a>

## boost::chrono::time_point::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 211 · function

```
time_point & boost::chrono::time_point::operator -=(const rep & r)
```

Границы Ctags · строки 211–211

```
211 Обновляет d_ операцией -= с duration(r)
211 Возвращает *this
```

<a id="sym-1626081"></a>

## boost::chrono::time_point::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 215 · function

```
time_point & boost::chrono::time_point::operator +=(const duration & d)
```

Границы Ctags · строки 215–215

```
215 Обновляет d_ операцией += с d
215 Возвращает *this
```

<a id="sym-1626082"></a>

## boost::chrono::time_point::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 216 · function

```
time_point & boost::chrono::time_point::operator -=(const duration & d)
```

Границы Ctags · строки 216–216

```
216 Обновляет d_ операцией -= с d
216 Возвращает *this
```

<a id="sym-1626083"></a>

## boost::chrono::time_point::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 221 · function

```
BOOST_CHRONO_LIB_CONSTEXPR time_point min boost::chrono::time_point::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 221–224

```
223 Возвращает time_point((duration::min)())
```

<a id="sym-1626084"></a>

## boost::chrono::time_point::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 226 · function

```
BOOST_CHRONO_LIB_CONSTEXPR time_point max boost::chrono::time_point::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 226–229

```
228 Возвращает time_point((duration::max)())
```

<a id="sym-1626085"></a>

## boost::chrono::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 242 · function

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<Duration1,duration<Rep2,Period2>>::type> boost::chrono::operator +(const time_point<Clock,Duration1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 242–251

```
245 Операция — typedef typename common_type<Duration1, duration<Rep2, Period2> >::type CDuration;
246 Операция — typedef time_point< Clock, CDuration > TimeResult;
250 Возвращает TimeResult(lhs.time_since_epoch() + CDuration(rhs))
```

<a id="sym-1626086"></a>

## boost::chrono::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 259 · function

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<duration<Rep1,Period1>,Duration2>::type> boost::chrono::operator +(const duration<Rep1,Period1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 259–263

```
262 Возвращает rhs + lhs
```

<a id="sym-1626087"></a>

## boost::chrono::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 271 · function

```
BOOST_CONSTEXPR time_point<Clock,typename common_type<Duration1,duration<Rep2,Period2>>::type> boost::chrono::operator -(const time_point<Clock,Duration1> & lhs,const duration<Rep2,Period2> & rhs)
```

AST · строки 271–275

```
274 Возвращает lhs + (-rhs)
```

<a id="sym-1626088"></a>

## boost::chrono::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 282 · function

```
BOOST_CONSTEXPR typename common_type<Duration1,Duration2>::type boost::chrono::operator -(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 282–286

```
285 Возвращает lhs.time_since_epoch() - rhs.time_since_epoch()
```

<a id="sym-1626089"></a>

## boost::chrono::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 297 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator ==(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 297–301

```
300 Возвращает lhs.time_since_epoch() == rhs.time_since_epoch()
```

<a id="sym-1626090"></a>

## boost::chrono::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 308 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator !=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 308–312

```
311 Возвращает !(lhs == rhs)
```

<a id="sym-1626091"></a>

## boost::chrono::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 319 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 319–323

```
322 Возвращает lhs.time_since_epoch() < rhs.time_since_epoch()
```

<a id="sym-1626092"></a>

## boost::chrono::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 330 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator >(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 330–334

```
333 Возвращает rhs < lhs
```

<a id="sym-1626093"></a>

## boost::chrono::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 341 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator <=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 341–345

```
344 Возвращает !(rhs < lhs)
```

<a id="sym-1626094"></a>

## boost::chrono::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 352 · function

```
BOOST_CONSTEXPR bool boost::chrono::operator >=(const time_point<Clock,Duration1> & lhs,const time_point<Clock,Duration2> & rhs)
```

AST · строки 352–356

```
355 Возвращает !(lhs < rhs)
```

<a id="sym-1626095"></a>

## boost::chrono::time_point_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/chrono/time_point.hpp, строка 365 · function

```
BOOST_CONSTEXPR time_point<Clock,ToDuration> boost::chrono::time_point_cast(const time_point<Clock,Duration> & t)
```

AST · строки 365–369

```
367 Возвращает time_point<Clock, ToDuration>( duration_cast<ToDuration>(t.time_since_epoch()))
```

<a id="sym-1626096"></a>

## boost::circular_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 222 · function

```
allocator_type boost::circular_buffer::get_allocator() const
```

Возвращает результат alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает alloc()
```

<a id="sym-1626097"></a>

## boost::circular_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 238 · function

```
allocator_type & boost::circular_buffer::get_allocator()
```

Возвращает результат alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–238

```
238 Возвращает alloc()
```

<a id="sym-1626098"></a>

## boost::circular_buffer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 256 · function

```
iterator boost::circular_buffer::begin()
```

Границы Ctags · строки 256–256

```
256 Возвращает iterator(this, empty() ? 0 : m_first)
```

<a id="sym-1626099"></a>

## boost::circular_buffer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 272 · function

```
iterator boost::circular_buffer::end()
```

Возвращает результат iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–272

```
272 Возвращает iterator(this, 0)
```

<a id="sym-1626100"></a>

## boost::circular_buffer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 288 · function

```
const_iterator boost::circular_buffer::begin() const
```

Границы Ctags · строки 288–288

```
288 Возвращает const_iterator(this, empty() ? 0 : m_first)
```

<a id="sym-1626101"></a>

## boost::circular_buffer::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 290 · function

```
const_iterator boost::circular_buffer::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает begin()
```

<a id="sym-1626102"></a>

## boost::circular_buffer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 305 · function

```
const_iterator boost::circular_buffer::end() const
```

Возвращает результат const_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–305

```
305 Возвращает const_iterator(this, 0)
```

<a id="sym-1626103"></a>

## boost::circular_buffer::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 307 · function

```
const_iterator boost::circular_buffer::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–307

```
307 Возвращает end()
```

<a id="sym-1626104"></a>

## boost::circular_buffer::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 322 · function

```
reverse_iterator boost::circular_buffer::rbegin()
```

Границы Ctags · строки 322–322

```
322 Возвращает reverse_iterator(end())
```

<a id="sym-1626105"></a>

## boost::circular_buffer::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 338 · function

```
reverse_iterator boost::circular_buffer::rend()
```

Границы Ctags · строки 338–338

```
338 Возвращает reverse_iterator(begin())
```

<a id="sym-1626106"></a>

## boost::circular_buffer::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 354 · function

```
const_reverse_iterator boost::circular_buffer::rbegin() const
```

AST · строки 354–354

```
354 Возвращает const_reverse_iterator(end())
```

<a id="sym-1626107"></a>

## boost::circular_buffer::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 370 · function

```
const_reverse_iterator boost::circular_buffer::rend() const
```

Границы Ctags · строки 370–370

```
370 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1626108"></a>

## boost::circular_buffer::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 386 · function

```
reference boost::circular_buffer::operator [] (size_type index)
```

AST · строки 386–389

```
387 Вызывает BOOST_CB_ASSERT(index < size())
388 Возвращает *add(m_first, index)
```

<a id="sym-1626109"></a>

## boost::circular_buffer::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 405 · function

```
const_reference boost::circular_buffer::operator [] (size_type index) const
```

AST · строки 405–408

```
406 Вызывает BOOST_CB_ASSERT(index < size())
407 Возвращает *add(m_first, index)
```

<a id="sym-1626110"></a>

## boost::circular_buffer::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 424 · function

```
reference boost::circular_buffer::at(size_type index)
```

AST · строки 424–427

```
425 Вызывает check_position(index)
426 Возвращает (*this)[index]
```

<a id="sym-1626111"></a>

## boost::circular_buffer::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 443 · function

```
const_reference boost::circular_buffer::at(size_type index) const
```

AST · строки 443–446

```
444 Вызывает check_position(index)
445 Возвращает (*this)[index]
```

<a id="sym-1626112"></a>

## boost::circular_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 461 · function

```
reference boost::circular_buffer::front()
```

AST · строки 461–464

```
462 Вызывает BOOST_CB_ASSERT(!empty())
463 Возвращает *m_first
```

<a id="sym-1626113"></a>

## boost::circular_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 479 · function

```
reference boost::circular_buffer::back()
```

AST · строки 479–482

```
480 Вызывает BOOST_CB_ASSERT(!empty())
481 Возвращает *((m_last == m_buff ? m_end : m_last) - 1)
```

<a id="sym-1626114"></a>

## boost::circular_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 497 · function

```
const_reference boost::circular_buffer::front() const
```

AST · строки 497–500

```
498 Вызывает BOOST_CB_ASSERT(!empty())
499 Возвращает *m_first
```

<a id="sym-1626115"></a>

## boost::circular_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 515 · function

```
const_reference boost::circular_buffer::back() const
```

AST · строки 515–518

```
516 Вызывает BOOST_CB_ASSERT(!empty())
517 Возвращает *((m_last == m_buff ? m_end : m_last) - 1)
```

<a id="sym-1626116"></a>

## boost::circular_buffer::array_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 566 · function

```
array_range boost::circular_buffer::array_one()
```

AST · строки 566–568

```
567 Возвращает array_range(m_first, (m_last <= m_first && !empty() ? m_end : m_last) - m_first)
```

<a id="sym-1626117"></a>

## boost::circular_buffer::array_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 586 · function

```
array_range boost::circular_buffer::array_two()
```

AST · строки 586–588

```
587 Возвращает array_range(m_buff, m_last <= m_first && !empty() ? m_last - m_buff : 0)
```

<a id="sym-1626118"></a>

## boost::circular_buffer::array_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 606 · function

```
const_array_range boost::circular_buffer::array_one() const
```

AST · строки 606–608

```
607 Возвращает const_array_range(m_first, (m_last <= m_first && !empty() ? m_end : m_last) - m_first)
```

<a id="sym-1626119"></a>

## boost::circular_buffer::array_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 626 · function

```
const_array_range boost::circular_buffer::array_two() const
```

AST · строки 626–628

```
627 Возвращает const_array_range(m_buff, m_last <= m_first && !empty() ? m_last - m_buff : 0)
```

<a id="sym-1626120"></a>

## boost::circular_buffer::linearize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 650 · function

```
pointer boost::circular_buffer::linearize()
```

AST файла с фрагментами · строки 650–1674

```
651 Если (empty())
652   Возвращает 0
653 Если (m_first < m_last || m_last == m_buff)
654   Возвращает m_first
655 Объявляет — pointer src = m_first;
656 Объявляет — pointer dest = m_buff;
657 Объявляет — size_type moved = 0;
658 Объявляет — size_type constructed = 0;
659 Операция — BOOST_TRY { for (pointer first = m_first; dest < src; src = first) { for (size_type ii = 0; src < m_end; ++src, ++dest, ++moved, ++ii) { if (moved == size()) { first = dest; break; } if (dest == first) { first += ii; break; } if (is_uninitialized(dest)) { boost::allocator_construct(alloc(), boost::to_address(dest), boost::move_if_noexcept(*src)); ++constructed; } else { value_type tmp = boost::move_if_noexcept(*src); replace(src, boost::move_if_noexcept(*dest)); replace(dest, boost::move(tmp)); } } } } BOOST_CATCH(...) { m_last += constructed; m_size += constructed; BOOST_RETHROW } BOOST_CATCH_END for (src = m_end - constructed; src < m_end; ++src) destroy_item(src); m_first = m_buff; m_last = add(m_buff, size()); #if BOOST_CB_ENABLE_DEBUG invalidate_iterators_except(end()); #endif return m_buff; } //! Is the <code>circular_buffer</code> linearized? /*! \return <code>true</code> if the internal buffer is linearized into a continuous array (i.e. the <code>circular_buffer</code> meets a condition <code>\&(*this)[0] \< \&(*this)[1] \< ... \< \&(*this)[size() - 1]</code>); <code>false</code> otherwise. \throws Nothing. \par Exception Safety No-throw. \par Iterator Invalidation Does not invalidate any iterators. \par Complexity Constant (in the size of the <code>circular_buffer</code>). \sa <code>linearize()</code>, <code>array_one()</code>, <code>array_two()</code> */ bool is_linearized() const BOOST_NOEXCEPT { return m_first < m_last || m_last == m_buff; } //! Rotate elements in the <code>circular_buffer</code>. /*! A more effective implementation of <code><a href="https://www.boost.org/sgi/stl/rotate.html">std::rotate</a></code>. \pre <code>new_begin</code> is a valid iterator pointing to the <code>circular_buffer</code> <b>except</b> its end. \post Before calling the method suppose:<br><br> <code>m == std::distance(new_begin, end())</code><br><code>n == std::distance(begin(), new_begin)</code> <br><code>val_0 == *new_begin, val_1 == *(new_begin + 1), ... val_m == *(new_begin + m)</code><br> <code>val_r1 == *(new_begin - 1), val_r2 == *(new_begin - 2), ... val_rn == *(new_begin - n)</code><br> <br>then after call to the method:<br><br> <code>val_0 == (*this)[0] \&\& val_1 == (*this)[1] \&\& ... \&\& val_m == (*this)[m - 1] \&\& val_r1 == (*this)[m + n - 1] \&\& val_r2 == (*this)[m + n - 2] \&\& ... \&\& val_rn == (*this)[m]</code> \param new_begin The new beginning. \throws See <a href="circular_buffer/implementation.html#circular_buffer.implementation.exceptions_of_move_if_noexcept_t">Exceptions of move_if_noexcept(T&)</a>. \par Exception Safety Basic; no-throw if the <code>circular_buffer</code> is full or <code>new_begin</code> points to <code>begin()</code> or if the operations in the <i>Throws</i> section do not throw anything. \par Iterator Invalidation If <code>m \< n</code> invalidates iterators pointing to the last <code>m</code> elements (<b>including</b> <code>new_begin</code>, but not iterators equal to <code>end()</code>) else invalidates iterators pointing to the first <code>n</code> elements; does not invalidate any iterators if the <code>circular_buffer</code> is full. \par Complexity Linear (in <code>(std::min)(m, n)</code>); constant if the <code>circular_buffer</code> is full. \sa <code><a href="https://www.boost.org/sgi/stl/rotate.html">std::rotate</a></code> */ void rotate(const_iterator new_begin) { BOOST_CB_ASSERT(new_begin.is_valid(this)); // check for uninitialized or invalidated iterator BOOST_CB_ASSERT(new_begin.m_it != 0); // check for iterator pointing to end() if (full()) { m_first = m_last = const_cast<pointer>(new_begin.m_it); } else { difference_type m = end() - new_begin; difference_type n = new_begin - begin(); if (m < n) { for (; m > 0; --m) { push_front(boost::move_if_noexcept(back())); pop_back(); } } else { for (; n > 0; --n) { push_back(boost::move_if_noexcept(front())); pop_front(); } } } } // Size and capacity //! Get the number of elements currently stored in the <code>circular_buffer</code>. /*! \return The number of elements stored in the <code>circular_buffer</code>. \throws Nothing. \par Exception Safety No-throw. \par Iterator Invalidation Does not invalidate any iterators. \par Complexity Constant (in the size of the <code>circular_buffer</code>). \sa <code>capacity()</code>, <code>max_size()</code>, <code>reserve()</code>, <code>\link resize() resize(size_type, const_reference)\endlink</code> */ size_type size() const BOOST_NOEXCEPT { return m_size; } /*! \brief Get the largest possible size or capacity of the <code>circular_buffer</code>. (It depends on allocator's %max_size()).
        \return The maximum size/capacity the <code>circular_buffer</code> can be set to.
        \throws Nothing.
        \par Exception Safety
             No-throw.
        \par Iterator Invalidation
             Does not invalidate any iterators.
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>).
        \sa <code>size()</code>, <code>capacity()</code>, <code>reserve()</code>
    */
    size_type max_size() const BOOST_NOEXCEPT {
        return (std::min<size_type>)(boost::allocator_max_size(alloc()), (std::numeric_limits<difference_type>::max)());
    }

    //! Is the <code>circular_buffer</code> empty?
    /*!
        \return <code>true</code> if there are no elements stored in the <code>circular_buffer</code>;
                <code>false</code> otherwise.
        \throws Nothing.
        \par Exception Safety
             No-throw.
        \par Iterator Invalidation
             Does not invalidate any iterators.
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>).
        \sa <code>full()</code>
    */
    bool empty() const BOOST_NOEXCEPT { return size() == 0; }

    //! Is the <code>circular_buffer</code> full?
    /*!
        \return <code>true</code> if the number of elements stored in the <code>circular_buffer</code>
                equals the capacity of the <code>circular_buffer</code>; <code>false</code> otherwise.
        \throws Nothing.
        \par Exception Safety
             No-throw.
        \par Iterator Invalidation
             Does not invalidate any iterators.
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>).
        \sa <code>empty()</code>
    */
    bool full() const BOOST_NOEXCEPT { return capacity() == size(); }

    /*! \brief Get the maximum number of elements which can be inserted into the <code>circular_buffer</code> without
               overwriting any of already stored elements.
        \return <code>capacity() - size()</code>
        \throws Nothing.
        \par Exception Safety
             No-throw.
        \par Iterator Invalidation
             Does not invalidate any iterators.
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>).
        \sa <code>capacity()</code>, <code>size()</code>, <code>max_size()</code>
    */
    size_type reserve() const BOOST_NOEXCEPT { return capacity() - size(); }

    //! Get the capacity of the <code>circular_buffer</code>.
    /*!
        \return The maximum number of elements which can be stored in the <code>circular_buffer</code>.
        \throws Nothing.
        \par Exception Safety
             No-throw.
        \par Iterator Invalidation
             Does not invalidate any iterators.
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>).
        \sa <code>reserve()</code>, <code>size()</code>, <code>max_size()</code>,
            <code>set_capacity(capacity_type)</code>
    */
    capacity_type capacity() const BOOST_NOEXCEPT { return m_end - m_buff; }

    //! Change the capacity of the <code>circular_buffer</code>.
    /*! 
        \pre If <code>T</code> is a move only type, then compiler shall support <code>noexcept</code> modifiers
                and move constructor of <code>T</code> must be marked with it (must not throw exceptions).
        \post <code>capacity() == new_capacity \&\& size() \<= new_capacity</code><br><br>
              If the current number of elements stored in the <code>circular_buffer</code> is greater than the desired
              new capacity then number of <code>[size() - new_capacity]</code> <b>last</b> elements will be removed and
              the new size will be equal to <code>new_capacity</code>.
        \param new_capacity The new capacity.
        \throws "An allocation error" if memory is exhausted, (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws or nothing if <code>T::T(T&&)</code> is noexcept.
        \par Exception Safety
             Strong.
        \par Iterator Invalidation
             Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to
             <code>end()</code>) if the new capacity is different from the original.
        \par Complexity
             Linear (in <code>min[size(), new_capacity]</code>).
        \sa <code>rset_capacity(capacity_type)</code>,
            <code>\link resize() resize(size_type, const_reference)\endlink</code>
    */
    void set_capacity(capacity_type new_capacity) {
        if (new_capacity == capacity())
            return;
        pointer buff = allocate(new_capacity);
        iterator b = begin();
        BOOST_TRY {
            reset(buff,
                cb_details::uninitialized_move_if_noexcept(b, b + (std::min)(new_capacity, size()), buff, alloc()),
                new_capacity);
        } BOOST_CATCH(...) {
            deallocate(buff, new_capacity);
            BOOST_RETHROW
        }
        BOOST_CATCH_END
    }

    //! Change the size of the <code>circular_buffer</code>.
    /*!
        \post <code>size() == new_size \&\& capacity() >= new_size</code><br><br>
              If the new size is greater than the current size, copies of <code>item</code> will be inserted at the
              <b>back</b> of the of the <code>circular_buffer</code> in order to achieve the desired size. In the case
              the resulting size exceeds the current capacity the capacity will be set to <code>new_size</code>.<br>
              If the current number of elements stored in the <code>circular_buffer</code> is greater than the desired
              new size then number of <code>[size() - new_size]</code> <b>last</b> elements will be removed. (The
              capacity will remain unchanged.)
        \param new_size The new size.
        \param item The element the <code>circular_buffer</code> will be filled with in order to gain the requested
                    size. (See the <i>Effect</i>.)
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws or nothing if <code>T::T(T&&)</code> is noexcept.
        \par Exception Safety
             Basic.
        \par Iterator Invalidation
             Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to
             <code>end()</code>) if the new size is greater than the current capacity. Invalidates iterators pointing
             to the removed elements if the new size is lower that the original size. Otherwise it does not invalidate
             any iterator.
        \par Complexity
             Linear (in the new size of the <code>circular_buffer</code>).
        \sa <code>\link rresize() rresize(size_type, const_reference)\endlink</code>,
            <code>set_capacity(capacity_type)</code>
    */
    void resize(size_type new_size, param_value_type item = value_type()) {
        if (new_size > size()) {
            if (new_size > capacity())
                set_capacity(new_size);
            insert(end(), new_size - size(), item);
        } else {
            iterator e = end();
            erase(e - (size() - new_size), e);
        }
    }

    //! Change the capacity of the <code>circular_buffer</code>.
    /*! 
        \pre If <code>T</code> is a move only type, then compiler shall support <code>noexcept</code> modifiers
                and move constructor of <code>T</code> must be marked with it (must not throw exceptions).
        \post <code>capacity() == new_capacity \&\& size() \<= new_capacity</code><br><br>
              If the current number of elements stored in the <code>circular_buffer</code> is greater than the desired
              new capacity then number of <code>[size() - new_capacity]</code> <b>first</b> elements will be removed
              and the new size will be equal to <code>new_capacity</code>.
        \param new_capacity The new capacity.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws or nothing if <code>T::T(T&&)</code> is noexcept.
        \par Exception Safety
             Strong.
        \par Iterator Invalidation
             Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to
             <code>end()</code>) if the new capacity is different from the original.
        \par Complexity
             Linear (in <code>min[size(), new_capacity]</code>).
        \sa <code>set_capacity(capacity_type)</code>,
            <code>\link rresize() rresize(size_type, const_reference)\endlink</code>
    */
    void rset_capacity(capacity_type new_capacity) {
        if (new_capacity == capacity())
            return;
        pointer buff = allocate(new_capacity);
        iterator e = end();
        BOOST_TRY {
            reset(buff, cb_details::uninitialized_move_if_noexcept(e - (std::min)(new_capacity, size()),
                e, buff, alloc()), new_capacity);
        } BOOST_CATCH(...) {
            deallocate(buff, new_capacity);
            BOOST_RETHROW
        }
        BOOST_CATCH_END
    }

    //! Change the size of the <code>circular_buffer</code>.
    /*!
        \post <code>size() == new_size \&\& capacity() >= new_size</code><br><br>
              If the new size is greater than the current size, copies of <code>item</code> will be inserted at the
              <b>front</b> of the of the <code>circular_buffer</code> in order to achieve the desired size. In the case
              the resulting size exceeds the current capacity the capacity will be set to <code>new_size</code>.<br>
              If the current number of elements stored in the <code>circular_buffer</code> is greater than the desired
              new size then number of <code>[size() - new_size]</code> <b>first</b> elements will be removed. (The
              capacity will remain unchanged.)
        \param new_size The new size.
        \param item The element the <code>circular_buffer</code> will be filled with in order to gain the requested
                    size. (See the <i>Effect</i>.)
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws or nothing if <code>T::T(T&&)</code> is noexcept.
        \par Exception Safety
             Basic.
        \par Iterator Invalidation
             Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to
             <code>end()</code>) if the new size is greater than the current capacity. Invalidates iterators pointing
             to the removed elements if the new size is lower that the original size. Otherwise it does not invalidate
             any iterator.
        \par Complexity
             Linear (in the new size of the <code>circular_buffer</code>).
        \sa <code>\link resize() resize(size_type, const_reference)\endlink</code>,
            <code>rset_capacity(capacity_type)</code>
    */
    void rresize(size_type new_size, param_value_type item = value_type()) {
        if (new_size > size()) {
            if (new_size > capacity())
                set_capacity(new_size);
            rinsert(begin(), new_size - size(), item);
        } else {
            rerase(begin(), end() - new_size);
        }
    }

// Construction/Destruction

    //! Create an empty <code>circular_buffer</code> with zero capacity.
    /*!
        \post <code>capacity() == 0 \&\& size() == 0</code>
        \param alloc The allocator.
        \throws Nothing.
        \par Complexity
             Constant.
        \warning Since Boost version 1.36 the behaviour of this constructor has changed. Now the constructor does not
                 allocate any memory and both capacity and size are set to zero. Also note when inserting an element
                 into a <code>circular_buffer</code> with zero capacity (e.g. by
                 <code>\link push_back() push_back(const_reference)\endlink</code> or
                 <code>\link insert(iterator, param_value_type) insert(iterator, value_type)\endlink</code>) nothing
                 will be inserted and the size (as well as capacity) remains zero.
        \note You can explicitly set the capacity by calling the <code>set_capacity(capacity_type)</code> method or you
              can use the other constructor with the capacity specified.
        \sa <code>circular_buffer(capacity_type, const allocator_type& alloc)</code>,
            <code>set_capacity(capacity_type)</code>
    */
    explicit circular_buffer(const allocator_type& alloc = allocator_type()) BOOST_NOEXCEPT
    : base(boost::empty_init_t(), alloc), m_buff(0), m_end(0), m_first(0), m_last(0), m_size(0) {}

    //! Create an empty <code>circular_buffer</code> with the specified capacity.
    /*!
        \post <code>capacity() == buffer_capacity \&\& size() == 0</code>
        \param buffer_capacity The maximum number of elements which can be stored in the <code>circular_buffer</code>.
        \param alloc The allocator.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
        \par Complexity
             Constant.
    */
    explicit circular_buffer(capacity_type buffer_capacity, const allocator_type& alloc = allocator_type())
    : base(boost::empty_init_t(), alloc), m_size(0) {
        initialize_buffer(buffer_capacity);
        m_first = m_last = m_buff;
    }

    /*! \brief Create a full <code>circular_buffer</code> with the specified capacity and filled with <code>n</code>
               copies of <code>item</code>.
        \post <code>capacity() == n \&\& full() \&\& (*this)[0] == item \&\& (*this)[1] == item \&\& ... \&\&
              (*this)[n - 1] == item </code>
        \param n The number of elements the created <code>circular_buffer</code> will be filled with.
        \param item The element the created <code>circular_buffer</code> will be filled with.
        \param alloc The allocator.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Complexity
             Linear (in the <code>n</code>).
    */
    circular_buffer(size_type n, param_value_type item, const allocator_type& alloc = allocator_type())
    : base(boost::empty_init_t(), alloc), m_size(n) {
        initialize_buffer(n, item);
        m_first = m_last = m_buff;
    }

    /*! \brief Create a <code>circular_buffer</code> with the specified capacity and filled with <code>n</code>
               copies of <code>item</code>.
        \pre <code>buffer_capacity >= n</code>
        \post <code>capacity() == buffer_capacity \&\& size() == n \&\& (*this)[0] == item \&\& (*this)[1] == item
              \&\& ... \&\& (*this)[n - 1] == item</code>
        \param buffer_capacity The capacity of the created <code>circular_buffer</code>.
        \param n The number of elements the created <code>circular_buffer</code> will be filled with.
        \param item The element the created <code>circular_buffer</code> will be filled with.
        \param alloc The allocator.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Complexity
             Linear (in the <code>n</code>).
    */
    circular_buffer(capacity_type buffer_capacity, size_type n, param_value_type item,
        const allocator_type& alloc = allocator_type())
    : base(boost::empty_init_t(), alloc), m_size(n) {
        BOOST_CB_ASSERT(buffer_capacity >= size()); // check for capacity lower than size
        initialize_buffer(buffer_capacity, item);
        m_first = m_buff;
        m_last = buffer_capacity == n ? m_buff : m_buff + n;
    }

    //! The copy constructor.
    /*!
        Creates a copy of the specified <code>circular_buffer</code>.
        \post <code>*this == cb</code>
        \param cb The <code>circular_buffer</code> to be copied.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Complexity
             Linear (in the size of <code>cb</code>).
    */
    circular_buffer(const circular_buffer<T, Alloc>& cb)
    :
#if BOOST_CB_ENABLE_DEBUG
    debug_iterator_registry(),
#endif
    base(boost::empty_init_t(), cb.get_allocator()),
    m_size(cb.size()) {
        initialize_buffer(cb.capacity());
        m_first = m_buff;
        BOOST_TRY {
            m_last = cb_details::uninitialized_copy(cb.begin(), cb.end(), m_buff, alloc());
        } BOOST_CATCH(...) {
            deallocate(m_buff, cb.capacity());
            BOOST_RETHROW
        }
        BOOST_CATCH_END
        if (m_last == m_end)
            m_last = m_buff;
    }
    
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
    //! The move constructor.
    /*! \brief Move constructs a <code>circular_buffer</code> from <code>cb</code>, leaving <code>cb</code> empty.
        \pre C++ compiler with rvalue references support.
        \post <code>cb.empty()</code>
        \param cb <code>circular_buffer</code> to 'steal' value from.
        \throws Nothing.
        \par Constant.
    */
    circular_buffer(circular_buffer<T, Alloc>&& cb) BOOST_NOEXCEPT
    : base(boost::empty_init_t(), cb.get_allocator()), m_buff(0), m_end(0), m_first(0), m_last(0), m_size(0) {
        cb.swap(*this);
    }
#endif // BOOST_NO_CXX11_RVALUE_REFERENCES

    //! Create a full <code>circular_buffer</code> filled with a copy of the range.
    /*!
        \pre Valid range <code>[first, last)</code>.<br>
             <code>first</code> and <code>last</code> have to meet the requirements of
             <a href="https://www.boost.org/sgi/stl/InputIterator.html">InputIterator</a>.
        \post <code>capacity() == std::distance(first, last) \&\& full() \&\& (*this)[0]== *first \&\&
              (*this)[1] == *(first + 1) \&\& ... \&\& (*this)[std::distance(first, last) - 1] == *(last - 1)</code>
        \param first The beginning of the range to be copied.
        \param last The end of the range to be copied.
        \param alloc The allocator.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Complexity
             Linear (in the <code>std::distance(first, last)</code>).
    */
    template <class InputIterator>
    circular_buffer(InputIterator first, InputIterator last, const allocator_type& alloc = allocator_type())
    : base(boost::empty_init_t(), alloc) {
        initialize(first, last, is_integral<InputIterator>());
    }

    //! Create a <code>circular_buffer</code> with the specified capacity and filled with a copy of the range.
    /*!
        \pre Valid range <code>[first, last)</code>.<br>
             <code>first</code> and <code>last</code> have to meet the requirements of
             <a href="https://www.boost.org/sgi/stl/InputIterator.html">InputIterator</a>.
        \post <code>capacity() == buffer_capacity \&\& size() \<= std::distance(first, last) \&\&
             (*this)[0]== *(last - buffer_capacity) \&\& (*this)[1] == *(last - buffer_capacity + 1) \&\& ... \&\&
             (*this)[buffer_capacity - 1] == *(last - 1)</code><br><br>
             If the number of items to be copied from the range <code>[first, last)</code> is greater than the
             specified <code>buffer_capacity</code> then only elements from the range
             <code>[last - buffer_capacity, last)</code> will be copied.
        \param buffer_capacity The capacity of the created <code>circular_buffer</code>.
        \param first The beginning of the range to be copied.
        \param last The end of the range to be copied.
        \param alloc The allocator.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Complexity
             Linear (in <code>std::distance(first, last)</code>; in
             <code>min[capacity, std::distance(first, last)]</code> if the <code>InputIterator</code> is a
             <a href="https://www.boost.org/sgi/stl/RandomAccessIterator.html">RandomAccessIterator</a>).
    */
    template <class InputIterator>
    circular_buffer(capacity_type buffer_capacity, InputIterator first, InputIterator last,
        const allocator_type& alloc = allocator_type())
    : base(boost::empty_init_t(), alloc) {
        initialize(buffer_capacity, first, last, is_integral<InputIterator>());
    }

    //! The destructor.
    /*!
        Destroys the <code>circular_buffer</code>.
        \throws Nothing.
        \par Iterator Invalidation
             Invalidates all iterators pointing to the <code>circular_buffer</code> (including iterators equal to
             <code>end()</code>).
        \par Complexity
             Constant (in the size of the <code>circular_buffer</code>) for scalar types; linear for other types.
        \sa <code>clear()</code>
    */
    ~circular_buffer() BOOST_NOEXCEPT {
        destroy();
#if BOOST_CB_ENABLE_DEBUG
        invalidate_all_iterators();
#endif
    }

public:
// Assign methods

    //! The assign operator.
    /*!
        Makes this <code>circular_buffer</code> to become a copy of the specified <code>circular_buffer</code>.
        \post <code>*this == cb</code>
        \param cb The <code>circular_buffer</code> to be copied.
        \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is
                used).
                Whatever <code>T::T(const T&)</code> throws.
        \par Exception Safety
             Strong.
        \par Iterator Invalidation
             Invalidates all iterators pointing to this <code>circular_buffer</code> (except iterators equal to
             <code>end()</code>).
        \par Complexity
             Linear (in the size of <code>cb</code>).
        \sa <code>\link assign(size_type, param_value_type) assign(size_type, const_reference)\endlink</code>,
            <code>\link assign(capacity_type, size_type, param_value_type)
            assign(capacity_type, size_type, const_reference)\endlink</code>,
            <code>assign(InputIterator, InputIterator)</code>,
            <code>assign(capacity_type, InputIterator, InputIterator)</code>
    */
    circular_buffer<T, Alloc>& operator = (const circular_buffer<T, Alloc>& cb) {
        if (this == &cb)
            return *this;
        pointer buff = allocate(cb.capacity());
        BOOST_TRY {
            reset(buff, cb_details::uninitialized_copy(cb.begin(), cb.end(), buff, alloc()), cb.capacity());
        } BOOST_CATCH(...) {
            deallocate(buff, cb.capacity());
            BOOST_RETHROW
        }
        BOOST_CATCH_END
        return *this;
    }

#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
    /*! \brief Move assigns content of <code>cb</code> to <code>*this</code>, leaving <code>cb</code> empty.
        \pre C++ compiler with rvalue references support.
        \post <code>cb.empty()</code>
        \param cb <code>circular_buffer</code> to 'steal' value from. \throws Nothing. \par Complexity Constant. */ circular_buffer<T, Alloc>& operator = (circular_buffer<T, Alloc>&& cb) BOOST_NOEXCEPT { cb.swap(*this); // now `this` holds `cb` circular_buffer<T, Alloc>(get_allocator()) // temporary that holds initial `cb` allocator .swap(cb); // makes `cb` empty return *this; } #endif // BOOST_NO_CXX11_RVALUE_REFERENCES //! Assign <code>n</code> items into the <code>circular_buffer</code>. /*! The content of the <code>circular_buffer</code> will be removed and replaced with <code>n</code> copies of the <code>item</code>. \post <code>capacity() == n \&\& size() == n \&\& (*this)[0] == item \&\& (*this)[1] == item \&\& ... \&\& (*this) [n - 1] == item</code> \param n The number of elements the <code>circular_buffer</code> will be filled with. \param item The element the <code>circular_buffer</code> will be filled with. \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is used). Whatever <code>T::T(const T&)</code> throws. \par Exception Safety Basic. \par Iterator Invalidation Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to <code>end()</code>). \par Complexity Linear (in the <code>n</code>). \sa <code>\link operator=(const circular_buffer&) operator=\endlink</code>, <code>\link assign(capacity_type, size_type, param_value_type) assign(capacity_type, size_type, const_reference)\endlink</code>, <code>assign(InputIterator, InputIterator)</code>, <code>assign(capacity_type, InputIterator, InputIterator)</code> */ void assign(size_type n, param_value_type item) { assign_n(n, n, cb_details::assign_n<param_value_type, allocator_type>(n, item, alloc())); } //! Assign <code>n</code> items into the <code>circular_buffer</code> specifying the capacity. /*! The capacity of the <code>circular_buffer</code> will be set to the specified value and the content of the <code>circular_buffer</code> will be removed and replaced with <code>n</code> copies of the <code>item</code>. \pre <code>capacity >= n</code> \post <code>capacity() == buffer_capacity \&\& size() == n \&\& (*this)[0] == item \&\& (*this)[1] == item \&\& ... \&\& (*this) [n - 1] == item </code> \param buffer_capacity The new capacity. \param n The number of elements the <code>circular_buffer</code> will be filled with. \param item The element the <code>circular_buffer</code> will be filled with. \throws "An allocation error" if memory is exhausted (<code>std::bad_alloc</code> if the standard allocator is used). Whatever <code>T::T(const T&)</code> throws. \par Exception Safety Basic. \par Iterator Invalidation Invalidates all iterators pointing to the <code>circular_buffer</code> (except iterators equal to <code>end()</code>). \par Complexity Linear (in the <code>n</code>). \sa <code>\link operator=(const circular_buffer&) operator=\endlink</code>, <code>\link assign(size_type, param_value_type) assign(size_type, const_reference)\endlink</code>, <code>assign(InputIterator, InputIterator)</code>, <code>assign(capacity_type, InputIterator, InputIterator)</code> */ void assign(capacity_type buffer_capacity, size_type n, param_value_type item) { BOOST_CB_ASSERT(buffer_capacity >= n); // check for new capacity lower than n assign_n(buffer_capacity, n, cb_details::assign_n<param_value_type, allocator_type>(n, item, alloc())); }
1343 Операция — template <class InputIterator> void assign(InputIterator first, InputIterator last) { assign(first, last, is_integral<InputIterator>()); }
1382 Операция — template <class InputIterator> void assign(capacity_type buffer_capacity, InputIterator first, InputIterator last) { assign(buffer_capacity, first, last, is_integral<InputIterator>()); }
1404 Вложенное определение — void swap(circular_buffer<T, Alloc>& cb) BOOST_NOEXCEPT {
1418 Вложенное определение — private:
1436 Операция — template <class ValT> void push_front_impl(ValT item) { BOOST_TRY { if (full()) { if (empty()) return; decrement(m_first); replace(m_first, static_cast<ValT>(item)); m_last = m_first; } else { decrement(m_first); boost::allocator_construct(alloc(), boost::to_address(m_first), static_cast<ValT>(item)); ++m_size; } } BOOST_CATCH(...) { increment(m_first); BOOST_RETHROW } BOOST_CATCH_END } public: //! Insert a new element at the end of the <code>circular_buffer</code>. /*! \post if <code>capacity() > 0</code> then <code>back() == item</code><br> If the <code>circular_buffer</code> is full, the first element will be removed. If the capacity is <code>0</code>, nothing will be inserted. \param item The element to be inserted. \throws Whatever <code>T::T(const T&)</code> throws. Whatever <code>T::operator = (const T&)</code> throws. \par Exception Safety Basic; no-throw if the operation in the <i>Throws</i> section does not throw anything. \par Iterator Invalidation Does not invalidate any iterators with the exception of iterators pointing to the overwritten element. \par Complexity Constant (in the size of the <code>circular_buffer</code>). \sa <code>\link push_front() push_front(const_reference)\endlink</code>, <code>pop_back()</code>, <code>pop_front()</code> */ void push_back(param_value_type item) { push_back_impl<param_value_type>(item); }
1496 Вложенное определение — void push_back(rvalue_type item) {
1517 Вложенное определение — void push_back() {
1539 Вложенное определение — void push_front(param_value_type item) {
1560 Вложенное определение — void push_front(rvalue_type item) {
1581 Вложенное определение — void push_front() {
1600 Вложенное определение — void pop_back() {
1621 Вложенное определение — void pop_front() {
1627 Вложенное определение — private:
1638 Операция — public: // Insert //! Insert an element at the specified position. /*! \pre <code>pos</code> is a valid iterator pointing to the <code>circular_buffer</code> or its end. \post The <code>item</code> will be inserted at the position <code>pos</code>.<br> If the <code>circular_buffer</code> is full, the first element will be overwritten. If the <code>circular_buffer</code> is full and the <code>pos</code> points to <code>begin()</code>, then the <code>item</code> will not be inserted. If the capacity is <code>0</code>, nothing will be inserted. \param pos An iterator specifying the position where the <code>item</code> will be inserted. \param item The element to be inserted. \return Iterator to the inserted element or <code>begin()</code> if the <code>item</code> is not inserted. (See the <i>Effect</i>.) \throws Whatever <code>T::T(const T&)</code> throws. Whatever <code>T::operator = (const T&)</code> throws. <a href="circular_buffer/implementation.html#circular_buffer.implementation.exceptions_of_move_if_noexcept_t">Exceptions of move_if_noexcept(T&)</a>. \par Exception Safety Basic; no-throw if the operation in the <i>Throws</i> section does not throw anything. \par Iterator Invalidation Invalidates iterators pointing to the elements at the insertion point (including <code>pos</code>) and iterators behind the insertion point (towards the end; except iterators equal to <code>end()</code>). It also invalidates iterators pointing to the overwritten element. \par Complexity Linear (in <code>std::distance(pos, end())</code>). \sa <code>\link insert(iterator, size_type, param_value_type) insert(iterator, size_type, value_type)\endlink</code>, <code>insert(iterator, InputIterator, InputIterator)</code>, <code>\link rinsert(iterator, param_value_type) rinsert(iterator, value_type)\endlink</code>, <code>\link rinsert(iterator, size_type, param_value_type) rinsert(iterator, size_type, value_type)\endlink</code>, <code>rinsert(iterator, InputIterator, InputIterator)</code> */ iterator insert(iterator pos, param_value_type item) { return insert_impl<param_value_type>(pos, item);
```

<a id="sym-1626121"></a>

## boost::circular_buffer::is_linearized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 711 · function

```
bool boost::circular_buffer::is_linearized() const
```

AST · строки 711–711

```
711 Возвращает m_first < m_last || m_last == m_buff
```

<a id="sym-1626122"></a>

## boost::circular_buffer::rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 740 · function

```
void boost::circular_buffer::rotate(const_iterator new_begin)
```

AST · строки 740–760

```
741 Вызывает BOOST_CB_ASSERT(new_begin.is_valid(this))
742 Вызывает BOOST_CB_ASSERT(new_begin.m_it != 0)
743 Если (full())
744   Записывает в m_first значение m_last = const_cast<pointer>(new_begin.m_it)
745 Иначе
746   Объявляет — difference_type m = end() - new_begin;
747   Объявляет — difference_type n = new_begin - begin();
748   Если (m < n)
749     Цикл — for (; m > 0; --m)
750       Вызывает push_front(boost::move_if_noexcept(back()))
751       Вызывает pop_back()
753   Иначе
754     Цикл — for (; n > 0; --n)
755       Вызывает push_back(boost::move_if_noexcept(front()))
756       Вызывает pop_front()
```

<a id="sym-1626123"></a>

## boost::circular_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 777 · function

```
size_type boost::circular_buffer::size() const
```

Границы Ctags · строки 777–777

```
777 Возвращает m_size
```

<a id="sym-1626124"></a>

## boost::circular_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 791 · function

```
size_type boost::circular_buffer::max_size() const
```

AST · строки 791–793

```
792 Возвращает (std::min<size_type>)(boost::allocator_max_size(alloc()), (std::numeric_limits<difference_type>::max)())
```

<a id="sym-1626125"></a>

## boost::circular_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 808 · function

```
bool boost::circular_buffer::empty() const
```

Границы Ctags · строки 808–808

```
808 Возвращает size() == 0
```

<a id="sym-1626126"></a>

## boost::circular_buffer::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 823 · function

```
bool boost::circular_buffer::full() const
```

Границы Ctags · строки 823–823

```
823 Возвращает capacity() == size()
```

<a id="sym-1626127"></a>

## boost::circular_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 837 · function

```
size_type boost::circular_buffer::reserve() const
```

AST · строки 837–837

```
837 Возвращает capacity() - size()
```

<a id="sym-1626128"></a>

## boost::circular_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 852 · function

```
capacity_type boost::circular_buffer::capacity() const
```

AST · строки 852–852

```
852 Возвращает m_end - m_buff
```

<a id="sym-1626129"></a>

## boost::circular_buffer::set_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 876 · function

```
void boost::circular_buffer::set_capacity(capacity_type new_capacity)
```

AST с фрагментами · строки 876–890

```
877 Если (new_capacity == capacity())
878   Завершает вызов без значения
879 Объявляет — pointer buff = allocate(new_capacity);
880 Объявляет — iterator b = begin();
881 Операция — BOOST_TRY { reset(buff, cb_details::uninitialized_move_if_noexcept(b, b + (std::min)(new_capacity, size()), buff, alloc()), new_capacity)
```

<a id="sym-1626130"></a>

## boost::circular_buffer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 919 · function

```
void boost::circular_buffer::resize(size_type new_size,param_value_type item=value_type ())
```

AST · строки 919–928

```
920 Если (new_size > size())
921   Если (new_size > capacity())
922     Вызывает set_capacity(new_size)
923   Вызывает insert(end(), new_size - size(), item)
924 Иначе
925   Объявляет — iterator e = end();
926   Вызывает erase(e - (size() - new_size), e)
```

<a id="sym-1626131"></a>

## boost::circular_buffer::rset_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 952 · function

```
void boost::circular_buffer::rset_capacity(capacity_type new_capacity)
```

AST с фрагментами · строки 952–965

```
953 Если (new_capacity == capacity())
954   Завершает вызов без значения
955 Объявляет — pointer buff = allocate(new_capacity);
956 Объявляет — iterator e = end();
957 Операция — BOOST_TRY { reset(buff, cb_details::uninitialized_move_if_noexcept(e - (std::min)(new_capacity, size()), e, buff, alloc()), new_capacity)
```

<a id="sym-1626132"></a>

## boost::circular_buffer::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 994 · function

```
void boost::circular_buffer::rresize(size_type new_size,param_value_type item=value_type ())
```

AST · строки 994–1002

```
995 Если (new_size > size())
996   Если (new_size > capacity())
997     Вызывает set_capacity(new_size)
998   Вызывает rinsert(begin(), new_size - size(), item)
999 Иначе
1000   Вызывает rerase(begin(), end() - new_size)
```

<a id="sym-1626133"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1024 · function

```
boost::circular_buffer::circular_buffer(const allocator_type & alloc=allocator_type ())
```

AST · строки 1024–1025

```
1025 Инициализирует — : base(boost::empty_init_t(), alloc), m_buff(0), m_end(0), m_first(0), m_last(0), m_size(0)
1025 Пустое тело функции.
```

<a id="sym-1626134"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1037 · function

```
boost::circular_buffer::circular_buffer(capacity_type buffer_capacity,const allocator_type & alloc=allocator_type ())
```

AST · строки 1037–1041

```
1038 Инициализирует — : base(boost::empty_init_t(), alloc), m_size(0)
1039 Вызывает initialize_buffer(buffer_capacity)
1040 Записывает в m_first значение m_last = m_buff
```

<a id="sym-1626135"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1056 · function

```
boost::circular_buffer::circular_buffer(size_type n,param_value_type item,const allocator_type & alloc=allocator_type ())
```

AST · строки 1056–1060

```
1057 Инициализирует — : base(boost::empty_init_t(), alloc), m_size(n)
1058 Вызывает initialize_buffer(n, item)
1059 Записывает в m_first значение m_last = m_buff
```

<a id="sym-1626136"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1077 · function

```
boost::circular_buffer::circular_buffer(capacity_type buffer_capacity,size_type n,param_value_type item,const allocator_type & alloc=allocator_type ())
```

AST · строки 1077–1084

```
1079 Инициализирует — : base(boost::empty_init_t(), alloc), m_size(n)
1080 Вызывает BOOST_CB_ASSERT(buffer_capacity >= size())
1081 Вызывает initialize_buffer(buffer_capacity, item)
1082 Записывает в m_first значение m_buff
1083 Записывает в m_last значение buffer_capacity == n ? m_buff : m_buff + n
```

<a id="sym-1626137"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1097 · function

```
boost::circular_buffer::circular_buffer(const circular_buffer<T,Alloc> & cb)
```

Границы Ctags с фрагментами · строки 1097–1115

```
1104 Вызывает initialize_buffer(cb.capacity())
1105 Записывает в m_first значение m_buff
1106 Операция — BOOST_TRY { m_last = cb_details::uninitialized_copy(cb.begin(), cb.end(), m_buff, alloc())
```

<a id="sym-1626138"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1126 · function

```
boost::circular_buffer::circular_buffer(circular_buffer<T,Alloc> && cb)
```

AST · строки 1126–1129

```
1127 Инициализирует — : base(boost::empty_init_t(), cb.get_allocator()), m_buff(0), m_end(0), m_first(0), m_last(0), m_size(0)
1128 Вызывает cb.swap(*this)
```

<a id="sym-1626139"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1149 · function

```
boost::circular_buffer::circular_buffer(InputIterator first,InputIterator last,const allocator_type & alloc=allocator_type ())
```

AST · строки 1149–1152

```
1150 Инициализирует — : base(boost::empty_init_t(), alloc)
1151 Вызывает initialize(first, last, is_integral<InputIterator>())
```

<a id="sym-1626140"></a>

## boost::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1178 · function

```
boost::circular_buffer::circular_buffer(capacity_type buffer_capacity,InputIterator first,InputIterator last,const allocator_type & alloc=allocator_type ())
```

AST · строки 1178–1182

```
1180 Инициализирует — : base(boost::empty_init_t(), alloc)
1181 Вызывает initialize(buffer_capacity, first, last, is_integral<InputIterator>())
```

<a id="sym-1626141"></a>

## boost::circular_buffer::~circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1195 · function

```
boost::circular_buffer::~circular_buffer()
```

AST · строки 1195–1200

```
1196 Вызывает destroy()
1197 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
1198   Вызывает invalidate_all_iterators()
```

<a id="sym-1626142"></a>

## boost::circular_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1226 · function

```
circular_buffer<T,Alloc> & boost::circular_buffer::operator =(const circular_buffer<T,Alloc> & cb)
```

Границы Ctags с фрагментами · строки 1226–1238

```
1227 Если (this == &cb)
1228   Возвращает *this
1229 Объявляет — pointer buff = allocate(cb.capacity());
1230 Операция — BOOST_TRY { reset(buff, cb_details::uninitialized_copy(cb.begin(), cb.end(), buff, alloc()), cb.capacity())
```

<a id="sym-1626143"></a>

## boost::circular_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1249 · function

```
circular_buffer<T,Alloc> & boost::circular_buffer::operator =(circular_buffer<T,Alloc> && cb)
```

Границы Ctags · строки 1249–1254

```
1250 Вызывает cb.swap(*this)
1251 Вызывает circular_buffer<T, Alloc>(get_allocator()) // temporary that holds initial `cb` allocator .swap(cb)
1253 Возвращает *this
```

<a id="sym-1626144"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1281 · function

```
void boost::circular_buffer::assign(size_type n,param_value_type item)
```

AST · строки 1281–1283

```
1282 Вызывает assign_n(n, n, cb_details::assign_n<param_value_type, allocator_type>(n, item, alloc()))
```

<a id="sym-1626145"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1310 · function

```
void boost::circular_buffer::assign(capacity_type buffer_capacity,size_type n,param_value_type item)
```

AST · строки 1310–1313

```
1311 Вызывает BOOST_CB_ASSERT(buffer_capacity >= n)
1312 Вызывает assign_n(buffer_capacity, n, cb_details::assign_n<param_value_type, allocator_type>(n, item, alloc()))
```

<a id="sym-1626146"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1344 · function

```
void boost::circular_buffer::assign(InputIterator first,InputIterator last)
```

AST · строки 1344–1346

```
1345 Вызывает assign(first, last, is_integral<InputIterator>())
```

<a id="sym-1626147"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1383 · function

```
void boost::circular_buffer::assign(capacity_type buffer_capacity,InputIterator first,InputIterator last)
```

AST · строки 1383–1385

```
1384 Вызывает assign(buffer_capacity, first, last, is_integral<InputIterator>())
```

<a id="sym-1626148"></a>

## boost::circular_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1404 · function

```
void boost::circular_buffer::swap(circular_buffer<T,Alloc> & cb)
```

AST · строки 1404–1415

```
1405 Вызывает swap_allocator(cb, is_stateless<allocator_type>())
1406 Вызывает adl_move_swap(m_buff, cb.m_buff)
1407 Вызывает adl_move_swap(m_end, cb.m_end)
1408 Вызывает adl_move_swap(m_first, cb.m_first)
1409 Вызывает adl_move_swap(m_last, cb.m_last)
1410 Вызывает adl_move_swap(m_size, cb.m_size)
1411 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
1412   Вызывает invalidate_all_iterators()
1413   Вызывает cb.invalidate_all_iterators()
```

<a id="sym-1626149"></a>

## boost::circular_buffer::push_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1421 · function

```
void boost::circular_buffer::push_back_impl(ValT item)
```

AST · строки 1421–1433

```
1422 Если (full())
1423   Если (empty())
1424     Завершает вызов без значения
1425   Вызывает replace(m_last, static_cast<ValT>(item))
1426   Вызывает increment(m_last)
1427   Записывает в m_first значение m_last
1428 Иначе
1429   Вызывает boost::allocator_construct(alloc(), boost::to_address(m_last), static_cast<ValT>(item))
1430   Вызывает increment(m_last)
1431   Операция — ++m_size
```

<a id="sym-1626150"></a>

## boost::circular_buffer::push_front_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1437 · function

```
void boost::circular_buffer::push_front_impl(ValT item)
```

AST с фрагментами · строки 1437–1455

```
1438 Операция — BOOST_TRY { if (full()) { if (empty()) return; decrement(m_first); replace(m_first, static_cast<ValT>(item)); m_last = m_first; } else { decrement(m_first); boost::allocator_construct(alloc(), boost::to_address(m_first), static_cast<ValT>(item)); ++m_size; } }
1450 Вложенное определение — BOOST_CATCH(...) {
```

<a id="sym-1626151"></a>

## boost::circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1475 · function

```
void boost::circular_buffer::push_back(param_value_type item)
```

AST · строки 1475–1477

```
1476 Вызывает push_back_impl<param_value_type>(item)
```

<a id="sym-1626152"></a>

## boost::circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1496 · function

```
void boost::circular_buffer::push_back(rvalue_type item)
```

AST · строки 1496–1498

```
1497 Вызывает push_back_impl<rvalue_type>(boost::move(item))
```

<a id="sym-1626153"></a>

## boost::circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1517 · function

```
void boost::circular_buffer::push_back()
```

AST · строки 1517–1520

```
1518 Объявляет — value_type temp;
1519 Вызывает push_back(boost::move(temp))
```

<a id="sym-1626154"></a>

## boost::circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1539 · function

```
void boost::circular_buffer::push_front(param_value_type item)
```

AST · строки 1539–1541

```
1540 Вызывает push_front_impl<param_value_type>(item)
```

<a id="sym-1626155"></a>

## boost::circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1560 · function

```
void boost::circular_buffer::push_front(rvalue_type item)
```

AST · строки 1560–1562

```
1561 Вызывает push_front_impl<rvalue_type>(boost::move(item))
```

<a id="sym-1626156"></a>

## boost::circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1581 · function

```
void boost::circular_buffer::push_front()
```

AST · строки 1581–1584

```
1582 Объявляет — value_type temp;
1583 Вызывает push_front(boost::move(temp))
```

<a id="sym-1626157"></a>

## boost::circular_buffer::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1600 · function

```
void boost::circular_buffer::pop_back()
```

AST · строки 1600–1605

```
1601 Вызывает BOOST_CB_ASSERT(!empty())
1602 Вызывает decrement(m_last)
1603 Вызывает destroy_item(m_last)
1604 Операция — --m_size
```

<a id="sym-1626158"></a>

## boost::circular_buffer::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1621 · function

```
void boost::circular_buffer::pop_front()
```

AST · строки 1621–1626

```
1622 Вызывает BOOST_CB_ASSERT(!empty())
1623 Вызывает destroy_item(m_first)
1624 Вызывает increment(m_first)
1625 Операция — --m_size
```

<a id="sym-1626159"></a>

## boost::circular_buffer::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1630 · function

```
iterator boost::circular_buffer::insert_impl(iterator pos,ValT item)
```

AST · строки 1630–1636

```
1631 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
1632 Объявляет — iterator b = begin();
1633 Если (full() && pos == b)
1634   Возвращает b
1635 Возвращает insert_item<ValT>(pos, static_cast<ValT>(item))
```

<a id="sym-1626160"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1672 · function

```
iterator boost::circular_buffer::insert(iterator pos,param_value_type item)
```

AST · строки 1672–1674

```
1673 Возвращает insert_impl<param_value_type>(pos, item)
```

<a id="sym-1626161"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1706 · function

```
iterator boost::circular_buffer::insert(iterator pos,rvalue_type item)
```

AST · строки 1706–1708

```
1707 Возвращает insert_impl<rvalue_type>(pos, boost::move(item))
```

<a id="sym-1626162"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1740 · function

```
iterator boost::circular_buffer::insert(iterator pos)
```

AST · строки 1740–1743

```
1741 Объявляет — value_type temp;
1742 Возвращает insert(pos, boost::move(temp))
```

<a id="sym-1626163"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1783 · function

```
void boost::circular_buffer::insert(iterator pos,size_type n,param_value_type item)
```

AST · строки 1783–1793

```
1784 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
1785 Если (n == 0)
1786   Завершает вызов без значения
1787 Объявляет — size_type copy = capacity() - (end() - pos);
1788 Если (copy == 0)
1789   Завершает вызов без значения
1790 Если (n > copy)
1791   Записывает в n значение copy
1792 Вызывает insert_n(pos, n, cb_details::item_wrapper<const_pointer, param_value_type>(item))
```

<a id="sym-1626164"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1842 · function

```
void boost::circular_buffer::insert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 1842–1845

```
1843 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
1844 Вызывает insert(pos, first, last, is_integral<InputIterator>())
```

<a id="sym-1626165"></a>

## boost::circular_buffer::rinsert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1850 · function

```
iterator boost::circular_buffer::rinsert_impl(iterator pos,ValT item)
```

AST с фрагментами · строки 1850–1894

```
1851 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
1852 Если (full() && pos.m_it == 0)
1853   Возвращает end()
1854 Если (pos == begin())
1855   Операция — BOOST_TRY { decrement(m_first)
1857   Вызывает construct_or_replace(!full(), m_first, static_cast<ValT>(item))
1858 Вложенное определение — BOOST_CATCH(...) {
1862 Объявляет — BOOST_CATCH_END pos.m_it = m_first;
```

<a id="sym-1626166"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1927 · function

```
iterator boost::circular_buffer::rinsert(iterator pos,param_value_type item)
```

AST · строки 1927–1929

```
1928 Возвращает rinsert_impl<param_value_type>(pos, item)
```

<a id="sym-1626167"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1960 · function

```
iterator boost::circular_buffer::rinsert(iterator pos,rvalue_type item)
```

AST · строки 1960–1962

```
1961 Возвращает rinsert_impl<rvalue_type>(pos, boost::move(item))
```

<a id="sym-1626168"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 1993 · function

```
iterator boost::circular_buffer::rinsert(iterator pos)
```

AST · строки 1993–1996

```
1994 Объявляет — value_type temp;
1995 Возвращает rinsert(pos, boost::move(temp))
```

<a id="sym-1626169"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2035 · function

```
void boost::circular_buffer::rinsert(iterator pos,size_type n,param_value_type item)
```

AST · строки 2035–2038

```
2036 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
2037 Вызывает rinsert_n(pos, n, cb_details::item_wrapper<const_pointer, param_value_type>(item))
```

<a id="sym-1626170"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2086 · function

```
void boost::circular_buffer::rinsert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 2086–2089

```
2087 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
2088 Вызывает rinsert(pos, first, last, is_integral<InputIterator>())
```

<a id="sym-1626171"></a>

## boost::circular_buffer::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2113 · function

```
iterator boost::circular_buffer::erase(iterator pos)
```

AST · строки 2113–2128

```
2114 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
2115 Вызывает BOOST_CB_ASSERT(pos.m_it != 0)
2116 Объявляет — pointer next = pos.m_it;
2117 Вызывает increment(next)
2118 Цикл — for (pointer p = pos.m_it; next != m_last; p = next, increment(next))
2119   Вызывает replace(p, boost::move_if_noexcept(*next))
2120 Вызывает decrement(m_last)
2121 Вызывает destroy_item(m_last)
2122 Операция — --m_size
2123 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2124   Возвращает m_last == pos.m_it ? end() : iterator(this, pos.m_it)
2125   Ветка препроцессора — #else
2126     Возвращает m_last == pos.m_it ? end() : pos
```

<a id="sym-1626172"></a>

## boost::circular_buffer::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2150 · function

```
iterator boost::circular_buffer::erase(iterator first,iterator last)
```

AST · строки 2150–2165

```
2151 Вызывает BOOST_CB_ASSERT(first.is_valid(this))
2152 Вызывает BOOST_CB_ASSERT(last.is_valid(this))
2153 Вызывает BOOST_CB_ASSERT(first <= last)
2154 Если (first == last)
2155   Возвращает first
2156 Объявляет — pointer p = first.m_it;
2157 Цикл с условием — while (last.m_it != 0)
2158   Вызывает replace((first++).m_it, boost::move_if_noexcept(*last++))
2159 Тело цикла — do
2160   Вызывает decrement(m_last)
2161   Вызывает destroy_item(m_last)
2162   Операция — --m_size
2159 Условие продолжения — (m_last != first.m_it)
2164 Возвращает m_last == p ? end() : iterator(this, p)
```

<a id="sym-1626173"></a>

## boost::circular_buffer::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2190 · function

```
iterator boost::circular_buffer::rerase(iterator pos)
```

AST · строки 2190–2205

```
2191 Вызывает BOOST_CB_ASSERT(pos.is_valid(this))
2192 Вызывает BOOST_CB_ASSERT(pos.m_it != 0)
2193 Объявляет — pointer prev = pos.m_it;
2194 Объявляет — pointer p = prev;
2195 Цикл — for (decrement(prev); p != m_first; p = prev, decrement(prev))
2196   Вызывает replace(p, boost::move_if_noexcept(*prev))
2197 Вызывает destroy_item(m_first)
2198 Вызывает increment(m_first)
2199 Операция — --m_size
2200 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2201   Возвращает p == pos.m_it ? begin() : iterator(this, pos.m_it)
2202   Ветка препроцессора — #else
2203     Возвращает p == pos.m_it ? begin() : pos
```

<a id="sym-1626174"></a>

## boost::circular_buffer::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2230 · function

```
iterator boost::circular_buffer::rerase(iterator first,iterator last)
```

AST · строки 2230–2252

```
2231 Вызывает BOOST_CB_ASSERT(first.is_valid(this))
2232 Вызывает BOOST_CB_ASSERT(last.is_valid(this))
2233 Вызывает BOOST_CB_ASSERT(first <= last)
2234 Если (first == last)
2235   Возвращает first
2236 Объявляет — pointer p = map_pointer(last.m_it);
2237 Записывает в last.m_it значение p
2238 Цикл с условием — while (first.m_it != m_first)
2239   Вызывает decrement(first.m_it)
2240   Вызывает decrement(p)
2241   Вызывает replace(p, boost::move_if_noexcept(*first.m_it))
2243 Тело цикла — do
2244   Вызывает destroy_item(m_first)
2245   Вызывает increment(m_first)
2246   Операция — --m_size
2243 Условие продолжения — (m_first != p)
2248 Если (m_first == last.m_it)
2249   Возвращает begin()
2250 Вызывает decrement(last.m_it)
2251 Возвращает iterator(this, last.m_it)
```

<a id="sym-1626175"></a>

## boost::circular_buffer::erase_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2277 · function

```
void boost::circular_buffer::erase_begin(size_type n)
```

AST · строки 2277–2284

```
2278 Вызывает BOOST_CB_ASSERT(n <= size())
2279 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2280   Вызывает erase_begin(n, false_type())
2281   Ветка препроцессора — #else
2282     Вызывает erase_begin(n, is_scalar<value_type>())
```

<a id="sym-1626176"></a>

## boost::circular_buffer::erase_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2309 · function

```
void boost::circular_buffer::erase_end(size_type n)
```

AST · строки 2309–2316

```
2310 Вызывает BOOST_CB_ASSERT(n <= size())
2311 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2312   Вызывает erase_end(n, false_type())
2313   Ветка препроцессора — #else
2314     Вызывает erase_end(n, is_scalar<value_type>())
```

<a id="sym-1626177"></a>

## boost::circular_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2333 · function

```
void boost::circular_buffer::clear()
```

Границы Ctags · строки 2333–2336

```
2334 Вызывает destroy_content()
2335 Записывает в m_size значение 0
```

<a id="sym-1626178"></a>

## boost::circular_buffer::check_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2342 · function

```
void boost::circular_buffer::check_position(size_type index) const
```

AST · строки 2342–2345

```
2343 Если (index >= size())
2344   Вызывает throw_exception(std::out_of_range("circular_buffer"))
```

<a id="sym-1626179"></a>

## boost::circular_buffer::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2349 · function

```
void boost::circular_buffer::increment(Pointer & p) const
```

AST · строки 2349–2352

```
2350 Если (++p == m_end)
2351   Записывает в p значение m_buff
```

<a id="sym-1626180"></a>

## boost::circular_buffer::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2356 · function

```
void boost::circular_buffer::decrement(Pointer & p) const
```

AST · строки 2356–2360

```
2357 Если (p == m_buff)
2358   Записывает в p значение m_end
2359 Операция — --p
```

<a id="sym-1626181"></a>

## boost::circular_buffer::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2364 · function

```
Pointer boost::circular_buffer::add(Pointer p,difference_type n) const
```

AST · строки 2364–2366

```
2365 Возвращает p + (n < (m_end - p) ? n : n - (m_end - m_buff))
```

<a id="sym-1626182"></a>

## boost::circular_buffer::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2370 · function

```
Pointer boost::circular_buffer::sub(Pointer p,difference_type n) const
```

AST · строки 2370–2372

```
2371 Возвращает p - (n > (p - m_buff) ? n - (m_end - m_buff) : n)
```

<a id="sym-1626183"></a>

## boost::circular_buffer::map_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2375 · function

```
pointer boost::circular_buffer::map_pointer(pointer p) const
```

AST · строки 2375–2375

```
2375 Возвращает p == 0 ? m_last : p
```

<a id="sym-1626184"></a>

## boost::circular_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2378 · function

```
const Alloc & boost::circular_buffer::alloc() const
```

Возвращает результат base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2378–2380

```
2379 Возвращает base::get()
```

<a id="sym-1626185"></a>

## boost::circular_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2383 · function

```
Alloc & boost::circular_buffer::alloc()
```

Возвращает результат base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2383–2385

```
2384 Возвращает base::get()
```

<a id="sym-1626186"></a>

## boost::circular_buffer::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2388 · function

```
pointer boost::circular_buffer::allocate(size_type n)
```

AST · строки 2388–2398

```
2389 Если (n > max_size())
2390   Вызывает throw_exception(std::length_error("circular_buffer"))
2391 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2392   Объявляет — pointer p = (n == 0) ? 0 : alloc().allocate(n);
2393   Вызывает cb_details::do_fill_uninitialized_memory(p, sizeof(value_type) * n)
2394   Возвращает p
2395   Ветка препроцессора — #else
2396     Возвращает (n == 0) ? 0 : alloc().allocate(n)
```

<a id="sym-1626187"></a>

## boost::circular_buffer::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2401 · function

```
void boost::circular_buffer::deallocate(pointer p,size_type n)
```

AST · строки 2401–2404

```
2402 Если (p != 0)
2403   Вызывает alloc().deallocate(p, n)
```

<a id="sym-1626188"></a>

## boost::circular_buffer::is_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2407 · function

```
bool boost::circular_buffer::is_uninitialized(const_pointer p) const
```

AST · строки 2407–2411

```
2408 Возвращает (m_first < m_last) ? (p >= m_last || p < m_first) : (p >= m_last && p < m_first)
```

<a id="sym-1626189"></a>

## boost::circular_buffer::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2414 · function

```
void boost::circular_buffer::replace(pointer pos,param_value_type item)
```

AST · строки 2414–2419

```
2415 Записывает в *pos значение item
2416 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2417   Вызывает invalidate_iterators(iterator(this, pos))
```

<a id="sym-1626190"></a>

## boost::circular_buffer::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2422 · function

```
void boost::circular_buffer::replace(pointer pos,rvalue_type item)
```

AST · строки 2422–2427

```
2423 Записывает в *pos значение boost::move(item)
2424 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2425   Вызывает invalidate_iterators(iterator(this, pos))
```

<a id="sym-1626191"></a>

## boost::circular_buffer::construct_or_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2430 · function

```
void boost::circular_buffer::construct_or_replace(bool construct,pointer pos,param_value_type item)
```

AST · строки 2430–2435

```
2431 Если (construct)
2432   Вызывает boost::allocator_construct(alloc(), boost::to_address(pos), item)
2433 Иначе
2434   Вызывает replace(pos, item)
```

<a id="sym-1626192"></a>

## boost::circular_buffer::construct_or_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2438 · function

```
void boost::circular_buffer::construct_or_replace(bool construct,pointer pos,rvalue_type item)
```

AST · строки 2438–2443

```
2439 Если (construct)
2440   Вызывает boost::allocator_construct(alloc(), boost::to_address(pos), boost::move(item))
2441 Иначе
2442   Вызывает replace(pos, boost::move(item))
```

<a id="sym-1626193"></a>

## boost::circular_buffer::destroy_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2446 · function

```
void boost::circular_buffer::destroy_item(pointer p)
```

AST · строки 2446–2452

```
2447 Вызывает boost::allocator_destroy(alloc(), boost::to_address(p))
2448 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2449   Вызывает invalidate_iterators(iterator(this, p))
2450   Вызывает cb_details::do_fill_uninitialized_memory(p, sizeof(value_type))
```

<a id="sym-1626194"></a>

## boost::circular_buffer::destroy_if_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2455 · function

```
void boost::circular_buffer::destroy_if_constructed(pointer pos)
```

AST · строки 2455–2458

```
2456 Если (is_uninitialized(pos))
2457   Вызывает destroy_item(pos)
```

<a id="sym-1626195"></a>

## boost::circular_buffer::destroy_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2461 · function

```
void boost::circular_buffer::destroy_content()
```

AST · строки 2461–2467

```
2462 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2463   Вызывает destroy_content(false_type())
2464   Ветка препроцессора — #else
2465     Вызывает destroy_content(is_scalar<value_type>())
```

<a id="sym-1626196"></a>

## boost::circular_buffer::destroy_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2470 · function

```
void boost::circular_buffer::destroy_content(const true_type &)
```

AST · строки 2470–2472

```
2471 Записывает в m_first значение add(m_first, size())
```

<a id="sym-1626197"></a>

## boost::circular_buffer::destroy_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2475 · function

```
void boost::circular_buffer::destroy_content(const false_type &)
```

AST · строки 2475–2478

```
2476 Цикл — for (size_type ii = 0; ii < size(); ++ii, increment(m_first))
2477   Вызывает destroy_item(m_first)
```

<a id="sym-1626198"></a>

## boost::circular_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2481 · function

```
void boost::circular_buffer::destroy()
```

Границы Ctags · строки 2481–2490

```
2482 Вызывает destroy_content()
2483 Вызывает deallocate(m_buff, capacity())
2484 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
2485   Записывает в m_buff значение 0
2486   Записывает в m_first значение 0
2487   Записывает в m_last значение 0
2488   Записывает в m_end значение 0
```

<a id="sym-1626199"></a>

## boost::circular_buffer::initialize_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2493 · function

```
void boost::circular_buffer::initialize_buffer(capacity_type buffer_capacity)
```

AST · строки 2493–2496

```
2494 Записывает в m_buff значение allocate(buffer_capacity)
2495 Записывает в m_end значение m_buff + buffer_capacity
```

<a id="sym-1626200"></a>

## boost::circular_buffer::initialize_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2499 · function

```
void boost::circular_buffer::initialize_buffer(capacity_type buffer_capacity,param_value_type item)
```

AST с фрагментами · строки 2499–2508

```
2500 Вызывает initialize_buffer(buffer_capacity)
2501 Операция — BOOST_TRY { cb_details::uninitialized_fill_n_with_alloc(m_buff, size(), item, alloc())
```

<a id="sym-1626201"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2512 · function

```
void boost::circular_buffer::initialize(IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2512–2516

```
2513 Записывает в m_size значение static_cast<size_type>(n)
2514 Вызывает initialize_buffer(size(), item)
2515 Записывает в m_first значение m_last = m_buff
```

<a id="sym-1626202"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2520 · function

```
void boost::circular_buffer::initialize(Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2520–2527

```
2521 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2522 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2523   Вызывает initialize(first, last, std::iterator_traits<Iterator>::iterator_category())
2524   Ветка препроцессора — #else
2525     Фрагмент с неоднозначным синтаксисом — initialize(first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2525     Операция — ;
```

<a id="sym-1626203"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2531 · function

```
void boost::circular_buffer::initialize(InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST с фрагментами · строки 2531–2537

```
2532 Объявляет — BOOST_CB_ASSERT_TEMPLATED_ITERATOR_CONSTRUCTORS // check if the STL provides templated iterator constructors // for containers std::deque<value_type, allocator_type> tmp(first, last, alloc());
2535 Объявляет — size_type distance = tmp.size();
2536 Вызывает initialize(distance, boost::make_move_iterator(tmp.begin()), boost::make_move_iterator(tmp.end()), distance)
```

<a id="sym-1626204"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2541 · function

```
void boost::circular_buffer::initialize(ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2541–2545

```
2542 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2543 Объявляет — size_type distance = std::distance(first, last);
2544 Вызывает initialize(distance, first, last, distance)
```

<a id="sym-1626205"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2549 · function

```
void boost::circular_buffer::initialize(capacity_type buffer_capacity,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2549–2555

```
2550 Вызывает BOOST_CB_ASSERT(buffer_capacity >= static_cast<size_type>(n))
2551 Записывает в m_size значение static_cast<size_type>(n)
2552 Вызывает initialize_buffer(buffer_capacity, item)
2553 Записывает в m_first значение m_buff
2554 Записывает в m_last значение buffer_capacity == size() ? m_buff : m_buff + size()
```

<a id="sym-1626206"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2559 · function

```
void boost::circular_buffer::initialize(capacity_type buffer_capacity,Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2559–2566

```
2560 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2561 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2562   Вызывает initialize(buffer_capacity, first, last, std::iterator_traits<Iterator>::iterator_category())
2563   Ветка препроцессора — #else
2564     Фрагмент с неоднозначным синтаксисом — initialize(buffer_capacity, first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2564     Операция — ;
```

<a id="sym-1626207"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2570 · function

```
void boost::circular_buffer::initialize(capacity_type buffer_capacity,InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST · строки 2570–2589

```
2574 Вызывает initialize_buffer(buffer_capacity)
2575 Записывает в m_first значение m_last = m_buff
2576 Записывает в m_size значение 0
2577 Если (buffer_capacity == 0)
2578   Завершает вызов без значения
2579 Цикл с условием — while (first != last && !full())
2580   Вызывает boost::allocator_construct(alloc(), boost::to_address(m_last), *first++)
2581   Вызывает increment(m_last)
2582   Операция — ++m_size
2584 Цикл с условием — while (first != last)
2585   Вызывает replace(m_last, *first++)
2586   Вызывает increment(m_last)
2587   Записывает в m_first значение m_last
```

<a id="sym-1626208"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2593 · function

```
void boost::circular_buffer::initialize(capacity_type buffer_capacity,ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2593–2599

```
2597 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2598 Вызывает initialize(buffer_capacity, first, last, std::distance(first, last))
```

<a id="sym-1626209"></a>

## boost::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2603 · function

```
void boost::circular_buffer::initialize(capacity_type buffer_capacity,ForwardIterator first,ForwardIterator last,size_type distance)
```

AST с фрагментами · строки 2603–2624

```
2607 Вызывает initialize_buffer(buffer_capacity)
2608 Записывает в m_first значение m_buff
2609 Если (distance > buffer_capacity)
2610   Вызывает std::advance(first, distance - buffer_capacity)
2611   Записывает в m_size значение buffer_capacity
2612 Иначе
2613   Записывает в m_size значение distance
2615 Операция — BOOST_TRY { m_last = cb_details::uninitialized_copy(first, last, m_buff, alloc())
```

<a id="sym-1626210"></a>

## boost::circular_buffer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2627 · function

```
void boost::circular_buffer::reset(pointer buff,pointer last,capacity_type new_capacity)
```

AST · строки 2627–2633

```
2628 Вызывает destroy()
2629 Записывает в m_size значение last - buff
2630 Записывает в m_first значение m_buff = buff
2631 Записывает в m_end значение m_buff + new_capacity
2632 Записывает в m_last значение last == m_end ? m_buff : last
```

<a id="sym-1626211"></a>

## boost::circular_buffer::swap_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2636 · function

```
void boost::circular_buffer::swap_allocator(circular_buffer<T,Alloc> &,const true_type &)
```

AST · строки 2636–2638

```
2636 Пустое тело функции.
```

<a id="sym-1626212"></a>

## boost::circular_buffer::swap_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2641 · function

```
void boost::circular_buffer::swap_allocator(circular_buffer<T,Alloc> & cb,const false_type &)
```

AST · строки 2641–2643

```
2642 Вызывает adl_move_swap(alloc(), cb.alloc())
```

<a id="sym-1626213"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2647 · function

```
void boost::circular_buffer::assign(IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2647–2649

```
2648 Вызывает assign(static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626214"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2653 · function

```
void boost::circular_buffer::assign(Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2653–2660

```
2654 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2655 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2656   Вызывает assign(first, last, std::iterator_traits<Iterator>::iterator_category())
2657   Ветка препроцессора — #else
2658     Фрагмент с неоднозначным синтаксисом — assign(first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2658     Операция — ;
```

<a id="sym-1626215"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2664 · function

```
void boost::circular_buffer::assign(InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST с фрагментами · строки 2664–2672

```
2665 Объявляет — BOOST_CB_ASSERT_TEMPLATED_ITERATOR_CONSTRUCTORS // check if the STL provides templated iterator constructors // for containers std::deque<value_type, allocator_type> tmp(first, last, alloc());
2668 Объявляет — size_type distance = tmp.size();
2669 Вызывает assign_n(distance, distance, cb_details::make_assign_range (boost::make_move_iterator(tmp.begin()), boost::make_move_iterator(tmp.end()), alloc()))
```

<a id="sym-1626216"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2676 · function

```
void boost::circular_buffer::assign(ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2676–2680

```
2677 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2678 Объявляет — size_type distance = std::distance(first, last);
2679 Вызывает assign_n(distance, distance, cb_details::make_assign_range(first, last, alloc()))
```

<a id="sym-1626217"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2684 · function

```
void boost::circular_buffer::assign(capacity_type new_capacity,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2684–2686

```
2685 Вызывает assign(new_capacity, static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626218"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2690 · function

```
void boost::circular_buffer::assign(capacity_type new_capacity,Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2690–2697

```
2691 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2692 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2693   Вызывает assign(new_capacity, first, last, std::iterator_traits<Iterator>::iterator_category())
2694   Ветка препроцессора — #else
2695     Фрагмент с неоднозначным синтаксисом — assign(new_capacity, first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2695     Операция — ;
```

<a id="sym-1626219"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2701 · function

```
void boost::circular_buffer::assign(capacity_type new_capacity,InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST · строки 2701–2709

```
2702 Если (new_capacity == capacity())
2703   Вызывает clear()
2704   Вызывает insert(begin(), first, last)
2705 Иначе
2706   Объявляет — circular_buffer<value_type, allocator_type> tmp(new_capacity, first, last, alloc());
2707   Вызывает tmp.swap(*this)
```

<a id="sym-1626220"></a>

## boost::circular_buffer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2713 · function

```
void boost::circular_buffer::assign(capacity_type new_capacity,ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2713–2723

```
2715 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2716 Объявляет — size_type distance = std::distance(first, last);
2717 Если (distance > new_capacity)
2718   Вызывает std::advance(first, distance - new_capacity)
2719   Записывает в distance значение new_capacity
2721 Вызывает assign_n(new_capacity, distance, cb_details::make_assign_range(first, last, alloc()))
```

<a id="sym-1626221"></a>

## boost::circular_buffer::assign_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2727 · function

```
void boost::circular_buffer::assign_n(capacity_type new_capacity,size_type n,const Functor & fnc)
```

AST с фрагментами · строки 2727–2753

```
2728 Если (new_capacity == capacity())
2729   Вызывает destroy_content()
2730   Операция — BOOST_TRY { fnc(m_buff)
2732 Вложенное определение — BOOST_CATCH(...) {
2737 Операция — else { pointer buff = allocate(new_capacity)
2739 Операция — BOOST_TRY { fnc(buff)
```

<a id="sym-1626222"></a>

## boost::circular_buffer::insert_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2757 · function

```
iterator boost::circular_buffer::insert_item(const iterator & pos,ValT item)
```

AST с фрагментами · строки 2757–2789

```
2758 Объявляет — pointer p = pos.m_it;
2759 Если (p == 0)
2760   Вызывает construct_or_replace(!full(), m_last, static_cast<ValT>(item))
2761   Записывает в p значение m_last
2762 Иначе
2763   Объявляет — pointer src = m_last;
2764   Объявляет — pointer dest = m_last;
2765   Объявляет — bool construct = !full();
2766   Операция — BOOST_TRY { while (src != p) { decrement(src); construct_or_replace(construct, dest, boost::move_if_noexcept(*src)); decrement(dest); construct = false; } replace(p, static_cast<ValT>(item))
2774 Вложенное определение — BOOST_CATCH(...) {
```

<a id="sym-1626223"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2793 · function

```
void boost::circular_buffer::insert(const iterator & pos,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2793–2795

```
2794 Вызывает insert(pos, static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626224"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2799 · function

```
void boost::circular_buffer::insert(const iterator & pos,Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2799–2806

```
2800 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2801 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2802   Вызывает insert(pos, first, last, std::iterator_traits<Iterator>::iterator_category())
2803   Ветка препроцессора — #else
2804     Фрагмент с неоднозначным синтаксисом — insert(pos, first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2804     Операция — ;
```

<a id="sym-1626225"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2810 · function

```
void boost::circular_buffer::insert(iterator pos,InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST · строки 2810–2815

```
2811 Если (!full() || pos != begin())
2812   Цикл — for (;first != last; ++pos)
2813     Записывает в pos значение insert(pos, *first++)
```

<a id="sym-1626226"></a>

## boost::circular_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2819 · function

```
void boost::circular_buffer::insert(const iterator & pos,ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2819–2832

```
2820 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2821 Объявляет — size_type n = std::distance(first, last);
2822 Если (n == 0)
2823   Завершает вызов без значения
2824 Объявляет — size_type copy = capacity() - (end() - pos);
2825 Если (copy == 0)
2826   Завершает вызов без значения
2827 Если (n > copy)
2828   Вызывает std::advance(first, n - copy)
2829   Записывает в n значение copy
2831 Вызывает insert_n(pos, n, cb_details::iterator_wrapper<ForwardIterator>(first))
```

<a id="sym-1626227"></a>

## boost::circular_buffer::insert_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2836 · function

```
void boost::circular_buffer::insert_n(const iterator & pos,size_type n,const Wrapper & wrapper)
```

Текст тела в диапазоне Ctags · строки 2836–2880

```
2837 Строка реализации — size_type construct = reserve();
2838 Условие в исходнике — if (construct > n)
2839 Строка реализации — construct = n;
2840 Условие в исходнике — if (pos.m_it == 0) {
2841 Строка реализации — size_type ii = 0;
2842 Строка реализации — pointer p = m_last;
2843 Строка реализации — BOOST_TRY {
2844 Цикл — for (; ii < construct; ++ii, increment(p))
2845 Строка реализации — boost::allocator_construct(alloc(), boost::to_address(p), *wrapper());
2846 Цикл — for (;ii < n; ++ii, increment(p))
2847 Строка реализации — replace(p, *wrapper());
2848 Строка реализации — } BOOST_CATCH(...) {
2849 Строка реализации — size_type constructed = (std::min)(ii, construct);
2850 Строка реализации — m_last = add(m_last, constructed);
2851 Строка реализации — m_size += constructed;
2852 Строка реализации — BOOST_RETHROW
2854 Строка реализации — BOOST_CATCH_END
2855 Строка реализации — } else {
2856 Строка реализации — pointer src = m_last;
2857 Строка реализации — pointer dest = add(m_last, n - 1);
2858 Строка реализации — pointer p = pos.m_it;
2859 Строка реализации — size_type ii = 0;
2860 Строка реализации — BOOST_TRY {
2861 Условие цикла — while (src != pos.m_it) {
2862 Строка реализации — decrement(src);
2863 Строка реализации — construct_or_replace(is_uninitialized(dest), dest, *src);
2864 Строка реализации — decrement(dest);
2866 Цикл — for (; ii < n; ++ii, increment(p))
2867 Строка реализации — construct_or_replace(is_uninitialized(p), p, *wrapper());
2868 Строка реализации — } BOOST_CATCH(...) {
2869 Цикл — for (p = add(m_last, n - 1); p != dest; decrement(p))
2870 Строка реализации — destroy_if_constructed(p);
2871 Цикл — for (n = 0, p = pos.m_it; n < ii; ++n, increment(p))
2872 Строка реализации — destroy_if_constructed(p);
2873 Строка реализации — BOOST_RETHROW
2875 Строка реализации — BOOST_CATCH_END
2877 Строка реализации — m_last = add(m_last, n);
2878 Строка реализации — m_first = add(m_first, n - construct);
2879 Строка реализации — m_size += construct;
```

<a id="sym-1626228"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2884 · function

```
void boost::circular_buffer::rinsert(const iterator & pos,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 2884–2886

```
2885 Вызывает rinsert(pos, static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626229"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2890 · function

```
void boost::circular_buffer::rinsert(const iterator & pos,Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 2890–2897

```
2891 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
2892 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
2893   Вызывает rinsert(pos, first, last, std::iterator_traits<Iterator>::iterator_category())
2894   Ветка препроцессора — #else
2895     Фрагмент с неоднозначным синтаксисом — rinsert(pos, first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
2895     Операция — ;
```

<a id="sym-1626230"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2901 · function

```
void boost::circular_buffer::rinsert(iterator pos,InputIterator first,InputIterator last,const std::input_iterator_tag &)
```

AST · строки 2901–2909

```
2902 Если (!full() || pos.m_it != 0)
2903   Цикл — for (;first != last; ++pos)
2904     Записывает в pos значение rinsert(pos, *first++)
2905     Если (pos.m_it == 0)
2906       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1626231"></a>

## boost::circular_buffer::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2913 · function

```
void boost::circular_buffer::rinsert(const iterator & pos,ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 2913–2916

```
2914 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
2915 Вызывает rinsert_n(pos, std::distance(first, last), cb_details::iterator_wrapper<ForwardIterator>(first))
```

<a id="sym-1626232"></a>

## boost::circular_buffer::rinsert_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2920 · function

```
void boost::circular_buffer::rinsert_n(const iterator & pos,size_type n,const Wrapper & wrapper)
```

Текст тела в диапазоне Ctags · строки 2920–2969

```
2921 Условие в исходнике — if (n == 0)
2922 Возвращает — return;
2923 Строка реализации — iterator b = begin();
2924 Строка реализации — size_type copy = capacity() - (pos - b);
2925 Условие в исходнике — if (copy == 0)
2926 Возвращает — return;
2927 Условие в исходнике — if (n > copy)
2928 Строка реализации — n = copy;
2929 Строка реализации — size_type construct = reserve();
2930 Условие в исходнике — if (construct > n)
2931 Строка реализации — construct = n;
2932 Условие в исходнике — if (pos == b) {
2933 Строка реализации — pointer p = sub(m_first, n);
2934 Строка реализации — size_type ii = n;
2935 Строка реализации — BOOST_TRY {
2936 Цикл — for (;ii > construct; --ii, increment(p))
2937 Строка реализации — replace(p, *wrapper());
2938 Цикл — for (; ii > 0; --ii, increment(p))
2939 Строка реализации — boost::allocator_construct(alloc(), boost::to_address(p), *wrapper());
2940 Строка реализации — } BOOST_CATCH(...) {
2941 Строка реализации — size_type constructed = ii < construct ? construct - ii : 0;
2942 Строка реализации — m_last = add(m_last, constructed);
2943 Строка реализации — m_size += constructed;
2944 Строка реализации — BOOST_RETHROW
2946 Строка реализации — BOOST_CATCH_END
2947 Строка реализации — } else {
2948 Строка реализации — pointer src = m_first;
2949 Строка реализации — pointer dest = sub(m_first, n);
2950 Строка реализации — pointer p = map_pointer(pos.m_it);
2951 Строка реализации — BOOST_TRY {
2952 Условие цикла — while (src != p) {
2953 Строка реализации — construct_or_replace(is_uninitialized(dest), dest, *src);
2954 Строка реализации — increment(src);
2955 Строка реализации — increment(dest);
2957 Цикл — for (size_type ii = 0; ii < n; ++ii, increment(dest))
2958 Строка реализации — construct_or_replace(is_uninitialized(dest), dest, *wrapper());
2959 Строка реализации — } BOOST_CATCH(...) {
2960 Цикл — for (src = sub(m_first, n); src != dest; increment(src))
2961 Строка реализации — destroy_if_constructed(src);
2962 Строка реализации — BOOST_RETHROW
2964 Строка реализации — BOOST_CATCH_END
2966 Строка реализации — m_first = sub(m_first, n);
2967 Строка реализации — m_last = sub(m_last, n - construct);
2968 Строка реализации — m_size += construct;
```

<a id="sym-1626233"></a>

## boost::circular_buffer::erase_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2972 · function

```
void boost::circular_buffer::erase_begin(size_type n,const true_type &)
```

AST · строки 2972–2975

```
2973 Записывает в m_first значение add(m_first, n)
2974 Обновляет m_size операцией -= с n
```

<a id="sym-1626234"></a>

## boost::circular_buffer::erase_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2978 · function

```
void boost::circular_buffer::erase_begin(size_type n,const false_type &)
```

AST · строки 2978–2981

```
2979 Объявляет — iterator b = begin();
2980 Вызывает rerase(b, b + n)
```

<a id="sym-1626235"></a>

## boost::circular_buffer::erase_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2984 · function

```
void boost::circular_buffer::erase_end(size_type n,const true_type &)
```

AST · строки 2984–2987

```
2985 Записывает в m_last значение sub(m_last, n)
2986 Обновляет m_size операцией -= с n
```

<a id="sym-1626236"></a>

## boost::circular_buffer::erase_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 2990 · function

```
void boost::circular_buffer::erase_end(size_type n,const false_type &)
```

AST · строки 2990–2993

```
2991 Объявляет — iterator e = end();
2992 Вызывает erase(e - n, e)
```

<a id="sym-1626237"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3013 · function

```
bool boost::operator ==(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

AST · строки 3013–3015

```
3014 Возвращает lhs.size() == rhs.size() && std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1626238"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3033 · function

```
bool boost::operator <(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

AST · строки 3033–3035

```
3034 Возвращает std::lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-1626239"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3052 · function

```
bool boost::operator !=(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

AST · строки 3052–3054

```
3053 Возвращает !(lhs == rhs)
```

<a id="sym-1626240"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3070 · function

```
bool boost::operator >(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 3070–3072

```
3071 Возвращает rhs < lhs
```

<a id="sym-1626241"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3088 · function

```
bool boost::operator <=(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

AST · строки 3088–3090

```
3089 Возвращает !(rhs < lhs)
```

<a id="sym-1626242"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3106 · function

```
bool boost::operator >=(const circular_buffer<T,Alloc> & lhs,const circular_buffer<T,Alloc> & rhs)
```

AST · строки 3106–3108

```
3107 Возвращает !(lhs < rhs)
```

<a id="sym-1626243"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/base.hpp, строка 3126 · function

```
void boost::swap(circular_buffer<T,Alloc> & lhs,circular_buffer<T,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 3126–3128

```
3127 Вызывает lhs.swap(rhs)
```

<a id="sym-1626244"></a>

## boost::cb_details::do_fill_uninitialized_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 36 · function

```
void boost::cb_details::do_fill_uninitialized_memory(T * data,std::size_t size_in_bytes)
```

AST · строки 36–38

```
37 Вызывает std::memset(static_cast<void*>(data), UNINITIALIZED, size_in_bytes)
```

<a id="sym-1626245"></a>

## boost::cb_details::do_fill_uninitialized_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 41 · function

```
void boost::cb_details::do_fill_uninitialized_memory(T &,std::size_t)
```

AST · строки 41–43

```
41 Пустое тело функции.
```

<a id="sym-1626246"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 69 · prototype

```
boost::cb_details::debug_iterator_base::debug_iterator_base()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626264)

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1626247"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 72 · prototype

```
boost::cb_details::debug_iterator_base::debug_iterator_base(const debug_iterator_registry * registry)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626265)

Комментарий исходника

```
! Constructor taking the iterator registry as a parameter.
```

<a id="sym-1626248"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 75 · prototype

```
boost::cb_details::debug_iterator_base::debug_iterator_base(const debug_iterator_base & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626266)

Комментарий исходника

```
! Copy constructor.
```

<a id="sym-1626249"></a>

## boost::cb_details::debug_iterator_base::~debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 78 · prototype

```
boost::cb_details::debug_iterator_base::~debug_iterator_base()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626267)

Комментарий исходника

```
! Destructor.
```

<a id="sym-1626250"></a>

## boost::cb_details::debug_iterator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 83 · prototype

```
debug_iterator_base & boost::cb_details::debug_iterator_base::operator =(const debug_iterator_base & rhs)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626268)

Комментарий исходника

```
! Assign operator.
```

<a id="sym-1626251"></a>

## boost::cb_details::debug_iterator_base::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 86 · prototype

```
bool boost::cb_details::debug_iterator_base::is_valid(const debug_iterator_registry * registry) const
```

[Разбор связанной реализации](symbols-1627.md#sym-1626269)

Комментарий исходника

```
! Is the iterator valid?
```

<a id="sym-1626252"></a>

## boost::cb_details::debug_iterator_base::invalidate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 92 · prototype

```
void boost::cb_details::debug_iterator_base::invalidate() const
```

[Разбор связанной реализации](symbols-1627.md#sym-1626270)

Комментарий исходника

```
!
\note The method is const in order to invalidate const iterators, too.
```

<a id="sym-1626253"></a>

## boost::cb_details::debug_iterator_base::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 95 · prototype

```
const debug_iterator_base * boost::cb_details::debug_iterator_base::next() const
```

[Разбор связанной реализации](symbols-1627.md#sym-1626271)

Комментарий исходника

```
! Return the next iterator in the iterator chain.
```

<a id="sym-1626254"></a>

## boost::cb_details::debug_iterator_base::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 101 · prototype

```
void boost::cb_details::debug_iterator_base::set_next(const debug_iterator_base * it) const
```

[Разбор связанной реализации](symbols-1627.md#sym-1626272)

Комментарий исходника

```
!
\note The method is const in order to set a next iterator to a const iterator, too.
```

<a id="sym-1626255"></a>

## boost::cb_details::debug_iterator_base::register_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 107 · prototype

```
void boost::cb_details::debug_iterator_base::register_self()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626273)

Комментарий исходника

```
! Register self as a valid iterator.
```

<a id="sym-1626256"></a>

## boost::cb_details::debug_iterator_base::unregister_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 110 · prototype

```
void boost::cb_details::debug_iterator_base::unregister_self()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626274)

Комментарий исходника

```
! Unregister self from valid iterators.
```

<a id="sym-1626257"></a>

## boost::cb_details::debug_iterator_registry::debug_iterator_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 128 · function

```
boost::cb_details::debug_iterator_registry::debug_iterator_registry()
```

AST · строки 128–128

```
128 Инициализирует — : m_iterators(0)
128 Пустое тело функции.
```

<a id="sym-1626258"></a>

## boost::cb_details::debug_iterator_registry::register_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 134 · function

```
void boost::cb_details::debug_iterator_registry::register_iterator(const debug_iterator_base * it) const
```

AST · строки 134–137

```
135 Вызывает it->set_next(m_iterators)
136 Записывает в m_iterators значение it
```

<a id="sym-1626259"></a>

## boost::cb_details::debug_iterator_registry::unregister_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 143 · function

```
void boost::cb_details::debug_iterator_registry::unregister_iterator(const debug_iterator_base * it) const
```

AST · строки 143–147

```
144 Объявляет — const debug_iterator_base* previous = 0;
145 Цикл — for (const debug_iterator_base* p = m_iterators; p != it; previous = p, p = p->next())
146 Вызывает remove(it, previous)
```

<a id="sym-1626260"></a>

## boost::cb_details::debug_iterator_registry::invalidate_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 151 · function

```
void boost::cb_details::debug_iterator_registry::invalidate_iterators(const Iterator & it)
```

AST · строки 151–161

```
152 Объявляет — const debug_iterator_base* previous = 0;
153 Цикл — for (const debug_iterator_base* p = m_iterators; p != 0; p = p->next())
154   Если (((Iterator*)p)->m_it == it.m_it)
155     Вызывает p->invalidate()
156     Вызывает remove(p, previous)
157     Переходит к следующей итерации — continue;
159   Записывает в previous значение p
```

<a id="sym-1626261"></a>

## boost::cb_details::debug_iterator_registry::invalidate_iterators_except

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 165 · function

```
void boost::cb_details::debug_iterator_registry::invalidate_iterators_except(const Iterator & it)
```

AST · строки 165–175

```
166 Объявляет — const debug_iterator_base* previous = 0;
167 Цикл — for (const debug_iterator_base* p = m_iterators; p != 0; p = p->next())
168   Если (((Iterator*)p)->m_it != it.m_it)
169     Вызывает p->invalidate()
170     Вызывает remove(p, previous)
171     Переходит к следующей итерации — continue;
173   Записывает в previous значение p
```

<a id="sym-1626262"></a>

## boost::cb_details::debug_iterator_registry::invalidate_all_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 178 · function

```
void boost::cb_details::debug_iterator_registry::invalidate_all_iterators()
```

AST · строки 178–182

```
179 Цикл — for (const debug_iterator_base* p = m_iterators; p != 0; p = p->next())
180   Вызывает p->invalidate()
181 Записывает в m_iterators значение 0
```

<a id="sym-1626263"></a>

## boost::cb_details::debug_iterator_registry::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 188 · function

```
void boost::cb_details::debug_iterator_registry::remove(const debug_iterator_base * current,const debug_iterator_base * previous) const
```

AST · строки 188–194

```
190 Если (previous == 0)
191   Записывает в m_iterators значение m_iterators->next()
192 Иначе
193   Вызывает previous->set_next(current->next())
```

<a id="sym-1626264"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 199 · function

```
boost::cb_details::debug_iterator_base::debug_iterator_base()
```

AST · строки 199–199

```
199 Инициализирует — : m_registry(0), m_next(0)
199 Пустое тело функции.
```

<a id="sym-1626265"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 201 · function

```
boost::cb_details::debug_iterator_base::debug_iterator_base(const debug_iterator_registry * registry)
```

AST · строки 201–204

```
202 Инициализирует — : m_registry(registry), m_next(0)
203 Вызывает register_self()
```

<a id="sym-1626266"></a>

## boost::cb_details::debug_iterator_base::debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 206 · function

```
boost::cb_details::debug_iterator_base::debug_iterator_base(const debug_iterator_base & rhs)
```

AST · строки 206–209

```
207 Инициализирует — : m_registry(rhs.m_registry), m_next(0)
208 Вызывает register_self()
```

<a id="sym-1626267"></a>

## boost::cb_details::debug_iterator_base::~debug_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 211 · function

```
boost::cb_details::debug_iterator_base::~debug_iterator_base()
```

Передаёт управление unregister_self без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает unregister_self()
```

<a id="sym-1626268"></a>

## boost::cb_details::debug_iterator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 213 · function

```
debug_iterator_base & boost::cb_details::debug_iterator_base::operator =(const debug_iterator_base & rhs)
```

Границы Ctags · строки 213–220

```
214 Если (m_registry == rhs.m_registry)
215   Возвращает *this
216 Вызывает unregister_self()
217 Записывает в m_registry значение rhs.m_registry
218 Вызывает register_self()
219 Возвращает *this
```

<a id="sym-1626269"></a>

## boost::cb_details::debug_iterator_base::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 222 · function

```
bool boost::cb_details::debug_iterator_base::is_valid(const debug_iterator_registry * registry) const
```

Результат определяет оператор == для левого операнда m_registry и правого операнда registry.

AST · строки 222–224

```
223 Возвращает m_registry == registry
```

<a id="sym-1626270"></a>

## boost::cb_details::debug_iterator_base::invalidate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 226 · function

```
void boost::cb_details::debug_iterator_base::invalidate() const
```

Выполняет присваивание m_registry из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в m_registry значение 0
```

<a id="sym-1626271"></a>

## boost::cb_details::debug_iterator_base::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 228 · function

```
const debug_iterator_base * boost::cb_details::debug_iterator_base::next() const
```

AST · строки 228–228

```
228 Возвращает m_next
```

<a id="sym-1626272"></a>

## boost::cb_details::debug_iterator_base::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 230 · function

```
void boost::cb_details::debug_iterator_base::set_next(const debug_iterator_base * it) const
```

Выполняет присваивание m_next из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–230

```
230 Записывает в m_next значение it
```

<a id="sym-1626273"></a>

## boost::cb_details::debug_iterator_base::register_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 232 · function

```
void boost::cb_details::debug_iterator_base::register_self()
```

AST · строки 232–235

```
233 Если (m_registry != 0)
234   Вызывает m_registry->register_iterator(this)
```

<a id="sym-1626274"></a>

## boost::cb_details::debug_iterator_base::unregister_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/debug.hpp, строка 237 · function

```
void boost::cb_details::debug_iterator_base::unregister_self()
```

AST · строки 237–240

```
238 Если (m_registry != 0)
239   Вызывает m_registry->unregister_iterator(this)
```

<a id="sym-1626275"></a>

## boost::cb_details::uninitialized_fill_n_with_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 42 · prototype

```
void boost::cb_details::uninitialized_fill_n_with_alloc(ForwardIterator first,Diff n,const T & item,Alloc & alloc)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626325)

<a id="sym-1626276"></a>

## boost::cb_details::uninitialized_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 46 · prototype

```
ForwardIterator boost::cb_details::uninitialized_copy(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626321)

<a id="sym-1626277"></a>

## boost::cb_details::uninitialized_move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 49 · prototype

```
ForwardIterator boost::cb_details::uninitialized_move_if_noexcept(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626324)

<a id="sym-1626278"></a>

## boost::cb_details::iterator_wrapper::iterator_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 92 · function

```
boost::cb_details::iterator_wrapper::iterator_wrapper(Iterator it)
```

AST · строки 92–92

```
92 Инициализирует — : m_it(it)
92 Пустое тело функции.
```

<a id="sym-1626279"></a>

## boost::cb_details::iterator_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 93 · function

```
Iterator boost::cb_details::iterator_wrapper::operator () () const
```

AST · строки 93–93

```
93 Возвращает m_it++
```

<a id="sym-1626280"></a>

## boost::cb_details::iterator_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 95 · prototype

```
iterator_wrapper<Iterator> & boost::cb_details::iterator_wrapper::operator =(const iterator_wrapper<Iterator> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626281"></a>

## boost::cb_details::item_wrapper::item_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 105 · function

```
boost::cb_details::item_wrapper::item_wrapper(Value item)
```

AST · строки 105–105

```
105 Инициализирует — : m_item(item)
105 Пустое тело функции.
```

<a id="sym-1626282"></a>

## boost::cb_details::item_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 106 · function

```
Pointer boost::cb_details::item_wrapper::operator () () const
```

Применяет унарный оператор & к m_item и возвращает результат.

AST · строки 106–106

```
106 Возвращает &m_item
```

<a id="sym-1626283"></a>

## boost::cb_details::item_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 108 · prototype

```
item_wrapper<Pointer,Value> & boost::cb_details::item_wrapper::operator =(const item_wrapper<Pointer,Value> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626284"></a>

## boost::cb_details::assign_n::assign_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 121 · function

```
boost::cb_details::assign_n::assign_n(size_type n,Value item,Alloc & alloc)
```

AST · строки 121–121

```
121 Инициализирует — : m_n(n), m_item(item), m_alloc(alloc)
121 Пустое тело функции.
```

<a id="sym-1626285"></a>

## boost::cb_details::assign_n::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 123 · function

```
void boost::cb_details::assign_n::operator () (Pointer p) const
```

Передаёт управление uninitialized_fill_n_with_alloc с аргументами p, m_n, m_item, m_alloc. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает uninitialized_fill_n_with_alloc(p, m_n, m_item, m_alloc)
```

<a id="sym-1626286"></a>

## boost::cb_details::assign_n::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 127 · prototype

```
assign_n<Value,Alloc> & boost::cb_details::assign_n::operator =(const assign_n<Value,Alloc> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626287"></a>

## boost::cb_details::assign_range::assign_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 140 · function

```
boost::cb_details::assign_range::assign_range(const Iterator & first,const Iterator & last,Alloc & alloc)
```

AST · строки 140–141

```
141 Инициализирует — : m_first(first), m_last(last), m_alloc(alloc)
141 Пустое тело функции.
```

<a id="sym-1626288"></a>

## boost::cb_details::assign_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 144 · function

```
void boost::cb_details::assign_range::operator () (Pointer p) const
```

Передаёт управление boost::cb_details::uninitialized_copy с аргументами m_first, m_last, p, m_alloc. Сам вызов записан как отдельная инструкция.

AST · строки 144–146

```
145 Вызывает boost::cb_details::uninitialized_copy(m_first, m_last, p, m_alloc)
```

<a id="sym-1626289"></a>

## boost::cb_details::make_assign_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 150 · function

```
assign_range<Iterator,Alloc> boost::cb_details::make_assign_range(const Iterator & first,const Iterator & last,Alloc & a)
```

AST · строки 150–152

```
151 Возвращает assign_range<Iterator, Alloc>(first, last, a)
```

<a id="sym-1626290"></a>

## boost::cb_details::capacity_control::capacity_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 170 · function

```
boost::cb_details::capacity_control::capacity_control(Size buffer_capacity,Size min_buffer_capacity=0)
```

AST · строки 170–174

```
171 Инициализирует — : m_capacity(buffer_capacity), m_min_capacity(min_buffer_capacity)
173 Вызывает BOOST_CB_ASSERT(buffer_capacity >= min_buffer_capacity)
```

<a id="sym-1626291"></a>

## boost::cb_details::capacity_control::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 181 · function

```
Size boost::cb_details::capacity_control::capacity() const
```

AST · строки 181–181

```
181 Возвращает m_capacity
```

<a id="sym-1626292"></a>

## boost::cb_details::capacity_control::min_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 184 · function

```
Size boost::cb_details::capacity_control::min_capacity() const
```

AST · строки 184–184

```
184 Возвращает m_min_capacity
```

<a id="sym-1626293"></a>

## boost::cb_details::capacity_control::operator Size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 187 · function

```
boost::cb_details::capacity_control::operator Size() const
```

Границы Ctags · строки 187–187

```
187 Возвращает m_capacity
```

<a id="sym-1626294"></a>

## boost::cb_details::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 240 · function

```
boost::cb_details::iterator::iterator()
```

AST · строки 240–240

```
240 Инициализирует — : m_buff(0), m_it(0)
240 Пустое тело функции.
```

<a id="sym-1626295"></a>

## boost::cb_details::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 245 · function

```
boost::cb_details::iterator::iterator(const nonconst_self & it)
```

AST · строки 245–245

```
245 Инициализирует — : debug_iterator_base(it), m_buff(it.m_buff), m_it(it.m_it)
245 Пустое тело функции.
```

<a id="sym-1626296"></a>

## boost::cb_details::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 251 · function

```
boost::cb_details::iterator::iterator(const Buff * cb,const pointer p)
```

AST · строки 251–251

```
251 Инициализирует — : debug_iterator_base(cb), m_buff(cb), m_it(p)
251 Пустое тело функции.
```

<a id="sym-1626297"></a>

## boost::cb_details::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 255 · function

```
boost::cb_details::iterator::iterator(const nonconst_self & it)
```

AST · строки 255–255

```
255 Инициализирует — : m_buff(it.m_buff), m_it(it.m_it)
255 Пустое тело функции.
```

<a id="sym-1626298"></a>

## boost::cb_details::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 257 · function

```
boost::cb_details::iterator::iterator(const Buff * cb,const pointer p)
```

AST · строки 257–257

```
257 Инициализирует — : m_buff(cb), m_it(p)
257 Пустое тело функции.
```

<a id="sym-1626299"></a>

## boost::cb_details::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 263 · prototype

```
iterator & boost::cb_details::iterator::operator =(const iterator &)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626300)

<a id="sym-1626300"></a>

## boost::cb_details::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 265 · function

```
iterator & boost::cb_details::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 265–274

```
266 Если (this == &it)
267   Возвращает *this
268 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
269   Вызывает debug_iterator_base::operator =(it)
271 Записывает в m_buff значение it.m_buff
272 Записывает в m_it значение it.m_it
273 Возвращает *this
```

<a id="sym-1626301"></a>

## boost::cb_details::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 280 · function

```
reference boost::cb_details::iterator::operator *() const
```

AST · строки 280–284

```
281 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
282 Вызывает BOOST_CB_ASSERT(m_it != 0)
283 Возвращает *m_it
```

<a id="sym-1626302"></a>

## boost::cb_details::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 287 · function

```
pointer boost::cb_details::iterator::operator ->() const
```

AST с фрагментами · строки 287–287

```
287 Возвращает &(operator*())
```

<a id="sym-1626303"></a>

## boost::cb_details::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 291 · function

```
difference_type boost::cb_details::iterator::operator -(const iterator<Buff,Traits0> & it) const
```

AST · строки 291–295

```
292 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
293 Вызывает BOOST_CB_ASSERT(it.is_valid(m_buff))
294 Возвращает linearize_pointer(*this) - linearize_pointer(it)
```

<a id="sym-1626304"></a>

## boost::cb_details::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 298 · function

```
iterator & boost::cb_details::iterator::operator ++()
```

Границы Ctags · строки 298–305

```
299 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
300 Вызывает BOOST_CB_ASSERT(m_it != 0)
301 Вызывает m_buff->increment(m_it)
302 Если (m_it == m_buff->m_last)
303   Записывает в m_it значение 0
304 Возвращает *this
```

<a id="sym-1626305"></a>

## boost::cb_details::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 308 · function

```
iterator boost::cb_details::iterator::operator ++(int)
```

AST · строки 308–312

```
309 Объявляет — iterator<Buff, Traits> tmp = *this;
310 Операция — ++*this
311 Возвращает tmp
```

<a id="sym-1626306"></a>

## boost::cb_details::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 315 · function

```
iterator & boost::cb_details::iterator::operator --()
```

Границы Ctags · строки 315–322

```
316 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
317 Вызывает BOOST_CB_ASSERT(m_it != m_buff->m_first)
318 Если (m_it == 0)
319   Записывает в m_it значение m_buff->m_last
320 Вызывает m_buff->decrement(m_it)
321 Возвращает *this
```

<a id="sym-1626307"></a>

## boost::cb_details::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 325 · function

```
iterator boost::cb_details::iterator::operator --(int)
```

AST · строки 325–329

```
326 Объявляет — iterator<Buff, Traits> tmp = *this;
327 Операция — --*this
328 Возвращает tmp
```

<a id="sym-1626308"></a>

## boost::cb_details::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 332 · function

```
iterator & boost::cb_details::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 332–343

```
333 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
334 Если (n > 0)
335   Вызывает BOOST_CB_ASSERT(m_buff->end() - *this >= n)
336   Записывает в m_it значение m_buff->add(m_it, n)
337   Если (m_it == m_buff->m_last)
338     Записывает в m_it значение 0
339 Иначе
339   Если (n < 0)
340     Обновляет *this операцией -= с -n
342 Возвращает *this
```

<a id="sym-1626309"></a>

## boost::cb_details::iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 346 · function

```
iterator boost::cb_details::iterator::operator +(difference_type n) const
```

AST · строки 346–346

```
346 Возвращает iterator<Buff, Traits>(*this) += n
```

<a id="sym-1626310"></a>

## boost::cb_details::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 349 · function

```
iterator & boost::cb_details::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 349–358

```
350 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
351 Если (n > 0)
352   Вызывает BOOST_CB_ASSERT(*this - m_buff->begin() >= n)
353   Записывает в m_it значение m_buff->sub(m_it == 0 ? m_buff->m_last : m_it, n)
354 Иначе
354   Если (n < 0)
355     Обновляет *this операцией += с -n
357 Возвращает *this
```

<a id="sym-1626311"></a>

## boost::cb_details::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 361 · function

```
iterator boost::cb_details::iterator::operator -(difference_type n) const
```

AST · строки 361–361

```
361 Возвращает iterator<Buff, Traits>(*this) -= n
```

<a id="sym-1626312"></a>

## boost::cb_details::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 364 · function

```
reference boost::cb_details::iterator::operator [] (difference_type n) const
```

AST · строки 364–364

```
364 Возвращает *(*this + n)
```

<a id="sym-1626313"></a>

## boost::cb_details::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 370 · function

```
bool boost::cb_details::iterator::operator ==(const iterator<Buff,Traits0> & it) const
```

AST · строки 370–374

```
371 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
372 Вызывает BOOST_CB_ASSERT(it.is_valid(m_buff))
373 Возвращает m_it == it.m_it
```

<a id="sym-1626314"></a>

## boost::cb_details::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 378 · function

```
bool boost::cb_details::iterator::operator !=(const iterator<Buff,Traits0> & it) const
```

AST · строки 378–382

```
379 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
380 Вызывает BOOST_CB_ASSERT(it.is_valid(m_buff))
381 Возвращает m_it != it.m_it
```

<a id="sym-1626315"></a>

## boost::cb_details::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 386 · function

```
bool boost::cb_details::iterator::operator <(const iterator<Buff,Traits0> & it) const
```

AST · строки 386–390

```
387 Вызывает BOOST_CB_ASSERT(is_valid(m_buff))
388 Вызывает BOOST_CB_ASSERT(it.is_valid(m_buff))
389 Возвращает linearize_pointer(*this) < linearize_pointer(it)
```

<a id="sym-1626316"></a>

## boost::cb_details::iterator::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 394 · function

```
bool boost::cb_details::iterator::operator >(const iterator<Buff,Traits0> & it) const
```

AST · строки 394–394

```
394 Возвращает it < *this
```

<a id="sym-1626317"></a>

## boost::cb_details::iterator::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 398 · function

```
bool boost::cb_details::iterator::operator <=(const iterator<Buff,Traits0> & it) const
```

AST · строки 398–398

```
398 Возвращает !(it < *this)
```

<a id="sym-1626318"></a>

## boost::cb_details::iterator::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 402 · function

```
bool boost::cb_details::iterator::operator >=(const iterator<Buff,Traits0> & it) const
```

AST · строки 402–402

```
402 Возвращает !(*this < it)
```

<a id="sym-1626319"></a>

## boost::cb_details::iterator::linearize_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 408 · function

```
Traits0::pointer boost::cb_details::iterator::linearize_pointer(const iterator<Buff,Traits0> & it) const
```

AST · строки 408–412

```
409 Возвращает it.m_it == 0 ? m_buff->m_buff + m_buff->size() : (it.m_it < m_buff->m_first ? it.m_it + (m_buff->m_end - m_buff->m_first) : m_buff->m_buff + (it.m_it - m_buff->m_first))
```

<a id="sym-1626320"></a>

## boost::cb_details::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 418 · function

```
iterator<Buff,Traits> boost::cb_details::operator +(typename Traits::difference_type n,const iterator<Buff,Traits> & it)
```

AST · строки 418–420

```
419 Возвращает it + n
```

<a id="sym-1626321"></a>

## boost::cb_details::uninitialized_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 427 · function

```
ForwardIterator boost::cb_details::uninitialized_copy(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a)
```

AST с фрагментами · строки 427–439

```
428 Объявляет — ForwardIterator next = dest;
429 Операция — BOOST_TRY { for (; first != last; ++first, ++dest) boost::allocator_construct(a, boost::to_address(dest), *first)
```

<a id="sym-1626322"></a>

## boost::cb_details::uninitialized_move_if_noexcept_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 442 · function

```
ForwardIterator boost::cb_details::uninitialized_move_if_noexcept_impl(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a,true_type)
```

AST · строки 442–447

```
444 Цикл — for (; first != last; ++first, ++dest)
445   Вызывает boost::allocator_construct(a, boost::to_address(dest), boost::move(*first))
446 Возвращает dest
```

<a id="sym-1626323"></a>

## boost::cb_details::uninitialized_move_if_noexcept_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 450 · function

```
ForwardIterator boost::cb_details::uninitialized_move_if_noexcept_impl(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a,false_type)
```

Возвращает результат uninitialized_copy с аргументами first, last, dest, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает uninitialized_copy(first, last, dest, a)
```

<a id="sym-1626324"></a>

## boost::cb_details::uninitialized_move_if_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 460 · function

```
ForwardIterator boost::cb_details::uninitialized_move_if_noexcept(InputIterator first,InputIterator last,ForwardIterator dest,Alloc & a)
```

AST · строки 460–463

```
461 Операция — typedef typename boost::is_nothrow_move_constructible<typename Alloc::value_type>::type tag_t;
462 Возвращает uninitialized_move_if_noexcept_impl(first, last, dest, a, tag_t())
```

<a id="sym-1626325"></a>

## boost::cb_details::uninitialized_fill_n_with_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/details.hpp, строка 470 · function

```
void boost::cb_details::uninitialized_fill_n_with_alloc(ForwardIterator first,Diff n,const T & item,Alloc & alloc)
```

AST с фрагментами · строки 470–481

```
471 Объявляет — ForwardIterator next = first;
472 Операция — BOOST_TRY { for (; n > 0; ++first, --n) boost::allocator_construct(alloc, boost::to_address(first), item)
```

<a id="sym-1626326"></a>

## boost::circular_buffer_space_optimized::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 125 · function

```
reference boost::circular_buffer_space_optimized::operator [] (size_type n)
```

AST · строки 125–125

```
125 Возвращает circular_buffer<T, Alloc>::operator[](n)
```

<a id="sym-1626327"></a>

## boost::circular_buffer_space_optimized::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 126 · function

```
const_reference boost::circular_buffer_space_optimized::operator [] (size_type n) const
```

AST · строки 126–126

```
126 Возвращает circular_buffer<T, Alloc>::operator[](n)
```

<a id="sym-1626328"></a>

## boost::circular_buffer_space_optimized::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 153 · function

```
bool boost::circular_buffer_space_optimized::full() const
```

Границы Ctags · строки 153–153

```
153 Возвращает m_capacity_ctrl == size()
```

<a id="sym-1626329"></a>

## boost::circular_buffer_space_optimized::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 167 · function

```
size_type boost::circular_buffer_space_optimized::reserve() const
```

AST · строки 167–167

```
167 Возвращает m_capacity_ctrl - size()
```

<a id="sym-1626330"></a>

## boost::circular_buffer_space_optimized::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 183 · function

```
const capacity_type & boost::circular_buffer_space_optimized::capacity() const
```

Границы Ctags · строки 183–183

```
183 Возвращает m_capacity_ctrl
```

<a id="sym-1626331"></a>

## boost::circular_buffer_space_optimized::internal_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 192 · function

```
size_type boost::circular_buffer_space_optimized::internal_capacity() const
```

AST · строки 192–192

```
192 Возвращает circular_buffer<T, Alloc>::capacity()
```

<a id="sym-1626332"></a>

## boost::circular_buffer_space_optimized::set_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 225 · function

```
void boost::circular_buffer_space_optimized::set_capacity(const capacity_type & capacity_ctrl)
```

AST · строки 225–232

```
226 Записывает в m_capacity_ctrl значение capacity_ctrl
227 Если (capacity_ctrl < size())
228   Объявляет — iterator e = end();
229   Вызывает circular_buffer<T, Alloc>::erase(e - (size() - capacity_ctrl), e)
231 Вызывает adjust_min_capacity()
```

<a id="sym-1626333"></a>

## boost::circular_buffer_space_optimized::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 261 · function

```
void boost::circular_buffer_space_optimized::resize(size_type new_size,param_value_type item=value_type ())
```

AST · строки 261–270

```
262 Если (new_size > size())
263   Если (new_size > m_capacity_ctrl)
264     Записывает в m_capacity_ctrl значение capacity_type(new_size, m_capacity_ctrl.min_capacity())
265   Вызывает insert(end(), new_size - size(), item)
266 Иначе
267   Объявляет — iterator e = end();
268   Вызывает erase(e - (size() - new_size), e)
```

<a id="sym-1626334"></a>

## boost::circular_buffer_space_optimized::rset_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 296 · function

```
void boost::circular_buffer_space_optimized::rset_capacity(const capacity_type & capacity_ctrl)
```

AST · строки 296–303

```
297 Записывает в m_capacity_ctrl значение capacity_ctrl
298 Если (capacity_ctrl < size())
299   Объявляет — iterator b = begin();
300   Вызывает circular_buffer<T, Alloc>::rerase(b, b + (size() - capacity_ctrl))
302 Вызывает adjust_min_capacity()
```

<a id="sym-1626335"></a>

## boost::circular_buffer_space_optimized::rresize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 332 · function

```
void boost::circular_buffer_space_optimized::rresize(size_type new_size,param_value_type item=value_type ())
```

AST · строки 332–340

```
333 Если (new_size > size())
334   Если (new_size > m_capacity_ctrl)
335     Записывает в m_capacity_ctrl значение capacity_type(new_size, m_capacity_ctrl.min_capacity())
336   Вызывает rinsert(begin(), new_size - size(), item)
337 Иначе
338   Вызывает rerase(begin(), end() - new_size)
```

<a id="sym-1626336"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 352 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(const allocator_type & alloc=allocator_type ())
```

AST · строки 352–354

```
353 Инициализирует — : circular_buffer<T, Alloc>(0, alloc) , m_capacity_ctrl(0)
354 Пустое тело функции.
```

<a id="sym-1626337"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 369 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(capacity_type capacity_ctrl,const allocator_type & alloc=allocator_type ())
```

AST · строки 369–372

```
371 Инициализирует — : circular_buffer<T, Alloc>(capacity_ctrl.min_capacity(), alloc) , m_capacity_ctrl(capacity_ctrl)
372 Пустое тело функции.
```

<a id="sym-1626338"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 390 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(capacity_type capacity_ctrl,param_value_type item,const allocator_type & alloc=allocator_type ())
```

AST · строки 390–393

```
392 Инициализирует — : circular_buffer<T, Alloc>(capacity_ctrl.capacity(), item, alloc) , m_capacity_ctrl(capacity_ctrl)
393 Пустое тело функции.
```

<a id="sym-1626339"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 414 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(capacity_type capacity_ctrl,size_type n,param_value_type item,const allocator_type & alloc=allocator_type ())
```

AST · строки 414–417

```
416 Инициализирует — : circular_buffer<T, Alloc>(init_capacity(capacity_ctrl, n), n, item, alloc) , m_capacity_ctrl(capacity_ctrl)
417 Пустое тело функции.
```

<a id="sym-1626340"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 431 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(const circular_buffer_space_optimized<T,Alloc> & cb)
```

AST · строки 431–433

```
432 Инициализирует — : circular_buffer<T, Alloc>(cb.begin(), cb.end(), cb.get_allocator()) , m_capacity_ctrl(cb.m_capacity_ctrl)
433 Пустое тело функции.
```

<a id="sym-1626341"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 445 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(circular_buffer_space_optimized<T,Alloc> && cb)
```

AST · строки 445–449

```
446 Инициализирует — : circular_buffer<T, Alloc>() , m_capacity_ctrl(0)
448 Вызывает cb.swap(*this)
```

<a id="sym-1626342"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 472 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(InputIterator first,InputIterator last,const allocator_type & alloc=allocator_type ())
```

AST · строки 472–475

```
474 Инициализирует — : circular_buffer<T, Alloc>(first, last, alloc) , m_capacity_ctrl(circular_buffer<T, Alloc>::capacity())
475 Пустое тело функции.
```

<a id="sym-1626343"></a>

## boost::circular_buffer_space_optimized::circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 505 · function

```
boost::circular_buffer_space_optimized::circular_buffer_space_optimized(capacity_type capacity_ctrl,InputIterator first,InputIterator last,const allocator_type & alloc=allocator_type ())
```

AST с фрагментами · строки 505–513

```
507 Инициализирует — : circular_buffer<T, Alloc>( init_capacity(capacity_ctrl, first, last, is_integral<InputIterator>()), first, last, alloc) , m_capacity_ctrl(capacity_ctrl)
511 Вызывает reduce_capacity( is_same< BOOST_DEDUCED_TYPENAME std::iterator_traits<InputIterator>::iterator_category, std::input_iterator_tag >())
```

<a id="sym-1626344"></a>

## boost::circular_buffer_space_optimized::~circular_buffer_space_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 530 · prototype

```
boost::circular_buffer_space_optimized::~circular_buffer_space_optimized()
```

Комментарий исходника

```
!
Destroys the <code>circular_buffer_space_optimized</code>.
\throws Nothing.
\par Iterator Invalidation
Invalidates all iterators pointing to the <code>circular_buffer_space_optimized</code> (including
iterators equal to <code>end()</code>).
\par Complexity
Linear (in the size of the <code>circular_buffer_space_optimized</code>).
\sa <code>clear()</code>
```

<a id="sym-1626345"></a>

## boost::circular_buffer_space_optimized::erase_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 533 · prototype

```
void boost::circular_buffer_space_optimized::erase_begin(size_type n)
```

Комментарий исходника

```
! no-comment
```

<a id="sym-1626346"></a>

## boost::circular_buffer_space_optimized::erase_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 536 · prototype

```
void boost::circular_buffer_space_optimized::erase_end(size_type n)
```

Комментарий исходника

```
! no-comment
```

<a id="sym-1626347"></a>

## boost::circular_buffer_space_optimized::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 563 · function

```
circular_buffer_space_optimized<T,Alloc> & boost::circular_buffer_space_optimized::operator =(const circular_buffer_space_optimized<T,Alloc> & cb)
```

Границы Ctags · строки 563–569

```
564 Если (this == &cb)
565   Возвращает *this
566 Вызывает circular_buffer<T, Alloc>::assign(cb.begin(), cb.end())
567 Записывает в m_capacity_ctrl значение cb.m_capacity_ctrl
568 Возвращает *this
```

<a id="sym-1626348"></a>

## boost::circular_buffer_space_optimized::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 580 · function

```
circular_buffer_space_optimized<T,Alloc> & boost::circular_buffer_space_optimized::operator =(circular_buffer_space_optimized<T,Alloc> && cb)
```

Границы Ctags · строки 580–585

```
581 Вызывает cb.swap(*this)
582 Вызывает circular_buffer<T, Alloc>(get_allocator()) // temporary that holds initial `cb` allocator .swap(cb)
584 Возвращает *this
```

<a id="sym-1626349"></a>

## boost::circular_buffer_space_optimized::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 614 · function

```
void boost::circular_buffer_space_optimized::assign(size_type n,param_value_type item)
```

AST · строки 614–617

```
615 Вызывает circular_buffer<T, Alloc>::assign(n, item)
616 Записывает в m_capacity_ctrl значение capacity_type(n)
```

<a id="sym-1626350"></a>

## boost::circular_buffer_space_optimized::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 646 · function

```
void boost::circular_buffer_space_optimized::assign(capacity_type capacity_ctrl,size_type n,param_value_type item)
```

AST · строки 646–650

```
647 Вызывает BOOST_CB_ASSERT(capacity_ctrl.capacity() >= n)
648 Вызывает circular_buffer<T, Alloc>::assign((std::max)(capacity_ctrl.min_capacity(), n), n, item)
649 Записывает в m_capacity_ctrl значение capacity_ctrl
```

<a id="sym-1626351"></a>

## boost::circular_buffer_space_optimized::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 683 · function

```
void boost::circular_buffer_space_optimized::assign(InputIterator first,InputIterator last)
```

AST · строки 683–686

```
684 Вызывает circular_buffer<T, Alloc>::assign(first, last)
685 Записывает в m_capacity_ctrl значение capacity_type(circular_buffer<T, Alloc>::capacity())
```

<a id="sym-1626352"></a>

## boost::circular_buffer_space_optimized::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 726 · function

```
void boost::circular_buffer_space_optimized::assign(capacity_type capacity_ctrl,InputIterator first,InputIterator last)
```

AST · строки 726–729

```
727 Записывает в m_capacity_ctrl значение capacity_ctrl
728 Вызывает circular_buffer<T, Alloc>::assign(capacity_ctrl, first, last)
```

<a id="sym-1626353"></a>

## boost::circular_buffer_space_optimized::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 754 · function

```
void boost::circular_buffer_space_optimized::swap(circular_buffer_space_optimized<T,Alloc> & cb)
```

AST · строки 754–757

```
755 Вызывает std::swap(m_capacity_ctrl, cb.m_capacity_ctrl)
756 Вызывает circular_buffer<T, Alloc>::swap(cb)
```

<a id="sym-1626354"></a>

## boost::circular_buffer_space_optimized::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 779 · function

```
void boost::circular_buffer_space_optimized::push_back(param_value_type item)
```

AST · строки 779–782

```
780 Вызывает check_low_capacity()
781 Вызывает circular_buffer<T, Alloc>::push_back(item)
```

<a id="sym-1626355"></a>

## boost::circular_buffer_space_optimized::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 803 · function

```
void boost::circular_buffer_space_optimized::push_back(rvalue_type item)
```

AST · строки 803–806

```
804 Вызывает check_low_capacity()
805 Вызывает circular_buffer<T, Alloc>::push_back(boost::move(item))
```

<a id="sym-1626356"></a>

## boost::circular_buffer_space_optimized::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 828 · function

```
void boost::circular_buffer_space_optimized::push_back()
```

AST · строки 828–831

```
829 Вызывает check_low_capacity()
830 Вызывает circular_buffer<T, Alloc>::push_back()
```

<a id="sym-1626357"></a>

## boost::circular_buffer_space_optimized::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 853 · function

```
void boost::circular_buffer_space_optimized::push_front(param_value_type item)
```

AST · строки 853–856

```
854 Вызывает check_low_capacity()
855 Вызывает circular_buffer<T, Alloc>::push_front(item)
```

<a id="sym-1626358"></a>

## boost::circular_buffer_space_optimized::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 878 · function

```
void boost::circular_buffer_space_optimized::push_front(rvalue_type item)
```

AST · строки 878–881

```
879 Вызывает check_low_capacity()
880 Вызывает circular_buffer<T, Alloc>::push_front(boost::move(item))
```

<a id="sym-1626359"></a>

## boost::circular_buffer_space_optimized::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 903 · function

```
void boost::circular_buffer_space_optimized::push_front()
```

AST · строки 903–906

```
904 Вызывает check_low_capacity()
905 Вызывает circular_buffer<T, Alloc>::push_front()
```

<a id="sym-1626360"></a>

## boost::circular_buffer_space_optimized::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 925 · function

```
void boost::circular_buffer_space_optimized::pop_back()
```

AST · строки 925–928

```
926 Вызывает circular_buffer<T, Alloc>::pop_back()
927 Вызывает check_high_capacity()
```

<a id="sym-1626361"></a>

## boost::circular_buffer_space_optimized::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 947 · function

```
void boost::circular_buffer_space_optimized::pop_front()
```

AST · строки 947–950

```
948 Вызывает circular_buffer<T, Alloc>::pop_front()
949 Вызывает check_high_capacity()
```

<a id="sym-1626362"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 985 · function

```
iterator boost::circular_buffer_space_optimized::insert(iterator pos,param_value_type item)
```

AST · строки 985–989

```
986 Объявляет — size_type index = pos - begin();
987 Вызывает check_low_capacity()
988 Возвращает circular_buffer<T, Alloc>::insert(begin() + index, item)
```

<a id="sym-1626363"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1023 · function

```
iterator boost::circular_buffer_space_optimized::insert(iterator pos,rvalue_type item)
```

AST · строки 1023–1027

```
1024 Объявляет — size_type index = pos - begin();
1025 Вызывает check_low_capacity()
1026 Возвращает circular_buffer<T, Alloc>::insert(begin() + index, boost::move(item))
```

<a id="sym-1626364"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1061 · function

```
iterator boost::circular_buffer_space_optimized::insert(iterator pos)
```

AST · строки 1061–1065

```
1062 Объявляет — size_type index = pos - begin();
1063 Вызывает check_low_capacity()
1064 Возвращает circular_buffer<T, Alloc>::insert(begin() + index)
```

<a id="sym-1626365"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1107 · function

```
void boost::circular_buffer_space_optimized::insert(iterator pos,size_type n,param_value_type item)
```

AST · строки 1107–1111

```
1108 Объявляет — size_type index = pos - begin();
1109 Вызывает check_low_capacity(n)
1110 Вызывает circular_buffer<T, Alloc>::insert(begin() + index, n, item)
```

<a id="sym-1626366"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1159 · function

```
void boost::circular_buffer_space_optimized::insert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 1159–1161

```
1160 Вызывает insert(pos, first, last, is_integral<InputIterator>())
```

<a id="sym-1626367"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1196 · function

```
iterator boost::circular_buffer_space_optimized::rinsert(iterator pos,param_value_type item)
```

AST · строки 1196–1200

```
1197 Объявляет — size_type index = pos - begin();
1198 Вызывает check_low_capacity()
1199 Возвращает circular_buffer<T, Alloc>::rinsert(begin() + index, item)
```

<a id="sym-1626368"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1234 · function

```
iterator boost::circular_buffer_space_optimized::rinsert(iterator pos,rvalue_type item)
```

AST · строки 1234–1238

```
1235 Объявляет — size_type index = pos - begin();
1236 Вызывает check_low_capacity()
1237 Возвращает circular_buffer<T, Alloc>::rinsert(begin() + index, boost::move(item))
```

<a id="sym-1626369"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1272 · function

```
iterator boost::circular_buffer_space_optimized::rinsert(iterator pos)
```

AST · строки 1272–1276

```
1273 Объявляет — size_type index = pos - begin();
1274 Вызывает check_low_capacity()
1275 Возвращает circular_buffer<T, Alloc>::rinsert(begin() + index)
```

<a id="sym-1626370"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1318 · function

```
void boost::circular_buffer_space_optimized::rinsert(iterator pos,size_type n,param_value_type item)
```

AST · строки 1318–1322

```
1319 Объявляет — size_type index = pos - begin();
1320 Вызывает check_low_capacity(n)
1321 Вызывает circular_buffer<T, Alloc>::rinsert(begin() + index, n, item)
```

<a id="sym-1626371"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1372 · function

```
void boost::circular_buffer_space_optimized::rinsert(iterator pos,InputIterator first,InputIterator last)
```

AST · строки 1372–1374

```
1373 Вызывает rinsert(pos, first, last, is_integral<InputIterator>())
```

<a id="sym-1626372"></a>

## boost::circular_buffer_space_optimized::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1399 · function

```
iterator boost::circular_buffer_space_optimized::erase(iterator pos)
```

AST · строки 1399–1404

```
1400 Объявляет — iterator it = circular_buffer<T, Alloc>::erase(pos);
1401 Объявляет — size_type index = it - begin();
1402 Вызывает check_high_capacity()
1403 Возвращает begin() + index
```

<a id="sym-1626373"></a>

## boost::circular_buffer_space_optimized::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1430 · function

```
iterator boost::circular_buffer_space_optimized::erase(iterator first,iterator last)
```

AST · строки 1430–1435

```
1431 Объявляет — iterator it = circular_buffer<T, Alloc>::erase(first, last);
1432 Объявляет — size_type index = it - begin();
1433 Вызывает check_high_capacity()
1434 Возвращает begin() + index
```

<a id="sym-1626374"></a>

## boost::circular_buffer_space_optimized::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1462 · function

```
iterator boost::circular_buffer_space_optimized::rerase(iterator pos)
```

AST · строки 1462–1467

```
1463 Объявляет — iterator it = circular_buffer<T, Alloc>::rerase(pos);
1464 Объявляет — size_type index = it - begin();
1465 Вызывает check_high_capacity()
1466 Возвращает begin() + index
```

<a id="sym-1626375"></a>

## boost::circular_buffer_space_optimized::rerase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1496 · function

```
iterator boost::circular_buffer_space_optimized::rerase(iterator first,iterator last)
```

AST · строки 1496–1501

```
1497 Объявляет — iterator it = circular_buffer<T, Alloc>::rerase(first, last);
1498 Объявляет — size_type index = it - begin();
1499 Вызывает check_high_capacity()
1500 Возвращает begin() + index
```

<a id="sym-1626376"></a>

## boost::circular_buffer_space_optimized::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1520 · function

```
void boost::circular_buffer_space_optimized::clear()
```

AST · строки 1520–1520

```
1520 Вызывает erase(begin(), end())
```

<a id="sym-1626377"></a>

## boost::circular_buffer_space_optimized::adjust_min_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1526 · function

```
void boost::circular_buffer_space_optimized::adjust_min_capacity()
```

AST · строки 1526–1531

```
1527 Если (m_capacity_ctrl.min_capacity() > circular_buffer<T, Alloc>::capacity())
1528   Вызывает circular_buffer<T, Alloc>::set_capacity(m_capacity_ctrl.min_capacity())
1529 Иначе
1530   Вызывает check_high_capacity()
```

<a id="sym-1626378"></a>

## boost::circular_buffer_space_optimized::ensure_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1534 · function

```
size_type boost::circular_buffer_space_optimized::ensure_reserve(size_type new_capacity,size_type buffer_size) const
```

AST · строки 1534–1540

```
1535 Если (buffer_size + new_capacity / 5 >= new_capacity)
1536   Обновляет new_capacity операцией *= с 2
1537 Если (new_capacity > m_capacity_ctrl)
1538   Возвращает m_capacity_ctrl
1539 Возвращает new_capacity
```

<a id="sym-1626379"></a>

## boost::circular_buffer_space_optimized::check_low_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1543 · function

```
void boost::circular_buffer_space_optimized::check_low_capacity(size_type n=1)
```

AST · строки 1543–1556

```
1544 Объявляет — size_type new_size = size() + n;
1545 Объявляет — size_type new_capacity = circular_buffer<T, Alloc>::capacity();
1546 Если (new_size > new_capacity)
1547   Если (new_capacity == 0)
1548     Записывает в new_capacity значение 1
1549   Цикл — for (; new_size > new_capacity; new_capacity *= 2)
1550   Вызывает circular_buffer<T, Alloc>::set_capacity( ensure_reserve(new_capacity, new_size))
1553 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
1554   Вызывает this->invalidate_iterators_except(end())
```

<a id="sym-1626380"></a>

## boost::circular_buffer_space_optimized::check_high_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1559 · function

```
void boost::circular_buffer_space_optimized::check_high_capacity()
```

AST · строки 1559–1573

```
1560 Объявляет — size_type new_capacity = circular_buffer<T, Alloc>::capacity();
1561 Цикл с условием — while (new_capacity / 3 >= size())
1562   Обновляет new_capacity операцией /= с 2
1563   Если (new_capacity <= m_capacity_ctrl.min_capacity())
1564     Записывает в new_capacity значение m_capacity_ctrl.min_capacity()
1565     Выходит из ближайшего цикла или switch — break;
1568 Вызывает circular_buffer<T, Alloc>::set_capacity( ensure_reserve(new_capacity, size()))
1570 Ветка препроцессора — #if BOOST_CB_ENABLE_DEBUG
1571   Вызывает this->invalidate_iterators_except(end())
```

<a id="sym-1626381"></a>

## boost::circular_buffer_space_optimized::reduce_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1576 · function

```
void boost::circular_buffer_space_optimized::reduce_capacity(const true_type &)
```

AST · строки 1576–1578

```
1577 Вызывает circular_buffer<T, Alloc>::set_capacity((std::max)(m_capacity_ctrl.min_capacity(), size()))
```

<a id="sym-1626382"></a>

## boost::circular_buffer_space_optimized::reduce_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1581 · function

```
void boost::circular_buffer_space_optimized::reduce_capacity(const false_type &)
```

AST · строки 1581–1581

```
1581 Пустое тело функции.
```

<a id="sym-1626383"></a>

## boost::circular_buffer_space_optimized::init_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1584 · function

```
size_type boost::circular_buffer_space_optimized::init_capacity(const capacity_type & capacity_ctrl,size_type n)
```

AST · строки 1584–1587

```
1585 Вызывает BOOST_CB_ASSERT(capacity_ctrl.capacity() >= n)
1586 Возвращает (std::max)(capacity_ctrl.min_capacity(), n)
```

<a id="sym-1626384"></a>

## boost::circular_buffer_space_optimized::init_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1591 · function

```
size_type boost::circular_buffer_space_optimized::init_capacity(const capacity_type & capacity_ctrl,IntegralType n,IntegralType,const true_type &)
```

AST · строки 1591–1594

```
1593 Возвращает init_capacity(capacity_ctrl, static_cast<size_type>(n))
```

<a id="sym-1626385"></a>

## boost::circular_buffer_space_optimized::init_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1598 · function

```
size_type boost::circular_buffer_space_optimized::init_capacity(const capacity_type & capacity_ctrl,Iterator first,Iterator last,const false_type &)
```

AST с фрагментами · строки 1598–1607

```
1600 Вызывает BOOST_CB_IS_CONVERTIBLE(Iterator, value_type)
1601 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
1602   Возвращает init_capacity(capacity_ctrl, first, last, std::iterator_traits<Iterator>::iterator_category())
1603   Ветка препроцессора — #else
1604     Возвращает init_capacity( capacity_ctrl, first, last, BOOST_DEDUCED_TYPENAME std::iterator_traits<Iterator>::iterator_category())
```

<a id="sym-1626386"></a>

## boost::circular_buffer_space_optimized::init_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1611 · function

```
size_type boost::circular_buffer_space_optimized::init_capacity(const capacity_type & capacity_ctrl,InputIterator,InputIterator,const std::input_iterator_tag &)
```

Возвращает результат capacity_ctrl.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1614

```
1613 Возвращает capacity_ctrl.capacity()
```

<a id="sym-1626387"></a>

## boost::circular_buffer_space_optimized::init_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1618 · function

```
size_type boost::circular_buffer_space_optimized::init_capacity(const capacity_type & capacity_ctrl,ForwardIterator first,ForwardIterator last,const std::forward_iterator_tag &)
```

AST · строки 1618–1623

```
1620 Вызывает BOOST_CB_ASSERT(std::distance(first, last) >= 0)
1621 Возвращает (std::max)(capacity_ctrl.min_capacity(), (std::min)(capacity_ctrl.capacity(), static_cast<size_type>(std::distance(first, last))))
```

<a id="sym-1626388"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1627 · function

```
void boost::circular_buffer_space_optimized::insert(const iterator & pos,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 1627–1629

```
1628 Вызывает insert(pos, static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626389"></a>

## boost::circular_buffer_space_optimized::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1633 · function

```
void boost::circular_buffer_space_optimized::insert(const iterator & pos,Iterator first,Iterator last,const false_type &)
```

AST · строки 1633–1637

```
1634 Объявляет — size_type index = pos - begin();
1635 Вызывает check_low_capacity(std::distance(first, last))
1636 Вызывает circular_buffer<T, Alloc>::insert(begin() + index, first, last)
```

<a id="sym-1626390"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1641 · function

```
void boost::circular_buffer_space_optimized::rinsert(const iterator & pos,IntegralType n,IntegralType item,const true_type &)
```

AST · строки 1641–1643

```
1642 Вызывает rinsert(pos, static_cast<size_type>(n), static_cast<value_type>(item))
```

<a id="sym-1626391"></a>

## boost::circular_buffer_space_optimized::rinsert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1647 · function

```
void boost::circular_buffer_space_optimized::rinsert(const iterator & pos,Iterator first,Iterator last,const false_type &)
```

AST · строки 1647–1651

```
1648 Объявляет — size_type index = pos - begin();
1649 Вызывает check_low_capacity(std::distance(first, last))
1650 Вызывает circular_buffer<T, Alloc>::rinsert(begin() + index, first, last)
```

<a id="sym-1626392"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1658 · function

```
bool boost::operator ==(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

AST · строки 1658–1662

```
1660 Возвращает lhs.size() == rhs.size() && std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1626393"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1666 · function

```
bool boost::operator <(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

AST · строки 1666–1670

```
1668 Возвращает std::lexicographical_compare( lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-1626394"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1676 · function

```
bool boost::operator !=(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

AST · строки 1676–1679

```
1678 Возвращает !(lhs == rhs)
```

<a id="sym-1626395"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1683 · function

```
bool boost::operator >(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 1683–1686

```
1685 Возвращает rhs < lhs
```

<a id="sym-1626396"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1690 · function

```
bool boost::operator <=(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

AST · строки 1690–1693

```
1692 Возвращает !(rhs < lhs)
```

<a id="sym-1626397"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1697 · function

```
bool boost::operator >=(const circular_buffer_space_optimized<T,Alloc> & lhs,const circular_buffer_space_optimized<T,Alloc> & rhs)
```

AST · строки 1697–1700

```
1699 Возвращает !(lhs < rhs)
```

<a id="sym-1626398"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/circular_buffer/space_optimized.hpp, строка 1704 · function

```
void boost::swap(circular_buffer_space_optimized<T,Alloc> & lhs,circular_buffer_space_optimized<T,Alloc> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1704–1707

```
1706 Вызывает lhs.swap(rhs)
```

<a id="sym-1626399"></a>

## boost::cobalt::channel::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 36 · prototype

```
boost::cobalt::channel::channel(std::size_t limit=0u,executor executor=this_thread::get_executor ())
```

[Разбор связанной реализации](symbols-1627.md#sym-1626427)

<a id="sym-1626400"></a>

## boost::cobalt::channel::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 49 · prototype

```
boost::cobalt::channel::channel(channel && rhs)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1626401"></a>

## boost::cobalt::channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 50 · prototype

```
channel & boost::cobalt::channel::operator =(channel && lhs)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1626402"></a>

## boost::cobalt::channel::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 53 · prototype

```
const executor_type & boost::cobalt::channel::get_executor()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1627.md#sym-1626430) · [вариант 2](symbols-1628.md#sym-1627041)

<a id="sym-1626403"></a>

## boost::cobalt::channel::~channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 56 · prototype

```
boost::cobalt::channel::~channel()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627043)

Комментарий исходника

```
Closes the channel
```

<a id="sym-1626404"></a>

## boost::cobalt::channel::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 57 · prototype

```
bool boost::cobalt::channel::is_open() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1627.md#sym-1626432) · [вариант 2](symbols-1628.md#sym-1627042)

<a id="sym-1626405"></a>

## boost::cobalt::channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 59 · prototype

```
void boost::cobalt::channel::close()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627044)

Комментарий исходника

```
close the operation, will cancel all pending ops, too
```

<a id="sym-1626406"></a>

## boost::cobalt::channel::read_op::transactional_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 81 · function

```
void boost::cobalt::channel::read_op::transactional_unlink()
```

AST · строки 81–86

```
83 Если (begin_transaction)
84   Вызывает begin_transaction(awaited_from.get())
85 Вызывает this->unlink()
```

<a id="sym-1626407"></a>

## boost::cobalt::channel::read_op::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 88 · function

```
void boost::cobalt::channel::read_op::interrupt_await()
```

AST · строки 88–96

```
90 Если (!direct)
92   Записывает в this->cancelled значение true
93   Если (this->awaited_from)
94     Вызывает this->awaited_from.release().resume()
```

<a id="sym-1626408"></a>

## boost::cobalt::channel::read_op::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 99 · function

```
bool boost::cobalt::channel::read_op::await_ready()
```

AST · строки 99–99

```
99 Возвращает !chn->buffer_.empty()
```

<a id="sym-1626409"></a>

## boost::cobalt::channel::read_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 102 · prototype

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::channel::read_op::await_suspend(std::coroutine_handle<Promise> h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626410"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 103 · prototype

```
T boost::cobalt::channel::read_op::await_resume()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627049)

<a id="sym-1626411"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 104 · prototype

```
std::tuple<system::error_code,T> boost::cobalt::channel::read_op::await_resume(const struct as_tuple_tag &)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627050)

<a id="sym-1626412"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 105 · prototype

```
system::result<T> boost::cobalt::channel::read_op::await_resume(const struct as_result_tag &)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627051)

<a id="sym-1626413"></a>

## boost::cobalt::channel::read_op::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 106 · function

```
boost::cobalt::channel::read_op::operator bool() const
```

Границы Ctags · строки 106–106

```
106 Возвращает chn && chn->is_open()
```

<a id="sym-1626414"></a>

## boost::cobalt::channel::write_op::transactional_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 124 · function

```
void boost::cobalt::channel::write_op::transactional_unlink()
```

AST · строки 124–129

```
126 Если (begin_transaction)
127   Вызывает begin_transaction(awaited_from.get())
128 Вызывает this->unlink()
```

<a id="sym-1626415"></a>

## boost::cobalt::channel::write_op::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 131 · function

```
void boost::cobalt::channel::write_op::interrupt_await()
```

AST · строки 131–139

```
133 Если (!direct)
135   Записывает в this->cancelled значение true
136   Если (this->awaited_from)
137     Вызывает this->awaited_from.release().resume()
```

<a id="sym-1626416"></a>

## boost::cobalt::channel::write_op::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 143 · function

```
bool boost::cobalt::channel::write_op::await_ready()
```

AST · строки 143–143

```
143 Возвращает !chn->buffer_.full()
```

<a id="sym-1626417"></a>

## boost::cobalt::channel::write_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 146 · prototype

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::channel::write_op::await_suspend(std::coroutine_handle<Promise> h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626418"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 147 · prototype

```
void boost::cobalt::channel::write_op::await_resume()
```

[Разбор связанной реализации](symbols-1628.md#sym-1627057)

<a id="sym-1626419"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 148 · prototype

```
std::tuple<system::error_code> boost::cobalt::channel::write_op::await_resume(const struct as_tuple_tag &)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627056)

<a id="sym-1626420"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 149 · prototype

```
system::result<void> boost::cobalt::channel::write_op::await_resume(const struct as_result_tag &)
```

[Разбор связанной реализации](symbols-1628.md#sym-1627058)

<a id="sym-1626421"></a>

## boost::cobalt::channel::write_op::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 150 · function

```
boost::cobalt::channel::write_op::operator bool() const
```

Границы Ctags · строки 150–150

```
150 Возвращает chn && chn->is_open()
```

<a id="sym-1626422"></a>

## boost::cobalt::channel::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 156 · function

```
read_op boost::cobalt::channel::read(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 156–156

```
156 Возвращает read_op{{}, this, loc}
```

<a id="sym-1626423"></a>

## boost::cobalt::channel::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 161 · function

```
BOOST_NOINLINE write_op boost::cobalt::channel::write(const T && value,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 161–165

```
164 Возвращает write_op{{}, this, &value, loc}
```

<a id="sym-1626424"></a>

## boost::cobalt::channel::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 170 · function

```
BOOST_NOINLINE write_op boost::cobalt::channel::write(const T & value,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 170–174

```
173 Возвращает write_op{{}, this, &value, loc}
```

<a id="sym-1626425"></a>

## boost::cobalt::channel::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 180 · function

```
BOOST_NOINLINE write_op boost::cobalt::channel::write(T && value,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 180–183

```
182 Возвращает write_op{{}, this, &value, loc}
```

<a id="sym-1626426"></a>

## boost::cobalt::channel::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 188 · function

```
BOOST_NOINLINE write_op boost::cobalt::channel::write(T & value,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 188–191

```
190 Возвращает write_op{{}, this, &value, loc}
```

<a id="sym-1626427"></a>

## boost::cobalt::channel::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 221 · function

```
boost::cobalt::channel::channel(std::size_t limit=0u,executor executor=this_thread::get_executor ())
```

AST · строки 221–223

```
223 Инициализирует — : limit_(limit), executor_(executor)
223 Пустое тело функции.
```

<a id="sym-1626428"></a>

## boost::cobalt::channel::channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 224 · prototype

```
boost::cobalt::channel::channel(channel &&)
```

Явное объявление · строки 224–224

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1626429"></a>

## boost::cobalt::channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 225 · prototype

```
channel & boost::cobalt::channel::operator =(channel && lhs)
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1626430"></a>

## boost::cobalt::channel::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 228 · function

```
const executor_type & boost::cobalt::channel::get_executor()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_CHANNEL_HPP
```

Границы Ctags · строки 228–228

```
228 Возвращает executor_
```

<a id="sym-1626431"></a>

## boost::cobalt::channel::~channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 230 · prototype

```
BOOST_COBALT_DECL boost::cobalt::channel::~channel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626432"></a>

## boost::cobalt::channel::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 232 · function

```
bool boost::cobalt::channel::is_open() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COBALT_CHANNEL_HPP
```

Возвращает результат применения оператора ! к is_closed_.

AST · строки 232–232

```
232 Возвращает !is_closed_
```

<a id="sym-1626433"></a>

## boost::cobalt::channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 233 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::channel::close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626434"></a>

## boost::cobalt::channel::read_op::transactional_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 250 · function

```
void boost::cobalt::channel::read_op::transactional_unlink()
```

AST · строки 250–255

```
252 Если (begin_transaction)
253   Вызывает begin_transaction(awaited_from.get())
254 Вызывает this->unlink()
```

<a id="sym-1626435"></a>

## boost::cobalt::channel::read_op::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 257 · function

```
void boost::cobalt::channel::read_op::interrupt_await()
```

AST · строки 257–265

```
259 Если (!direct)
261   Записывает в this->cancelled значение true
262   Если (this->awaited_from)
263     Вызывает this->awaited_from.release().resume()
```

<a id="sym-1626436"></a>

## boost::cobalt::channel::read_op::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 268 · function

```
bool boost::cobalt::channel::read_op::await_ready()
```

AST · строки 268–268

```
268 Возвращает (chn->n_ > 0)
```

<a id="sym-1626437"></a>

## boost::cobalt::channel::read_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 271 · prototype

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::channel::read_op::await_suspend(std::coroutine_handle<Promise> h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626438"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 272 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::channel::read_op::await_resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626439"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 273 · prototype

```
BOOST_COBALT_DECL std::tuple<system::error_code> boost::cobalt::channel::read_op::await_resume(const struct as_tuple_tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626440"></a>

## boost::cobalt::channel::read_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 274 · prototype

```
BOOST_COBALT_DECL system::result<void> boost::cobalt::channel::read_op::await_resume(const struct as_result_tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626441"></a>

## boost::cobalt::channel::read_op::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 275 · function

```
boost::cobalt::channel::read_op::operator bool() const
```

Границы Ctags · строки 275–275

```
275 Возвращает chn && chn->is_open()
```

<a id="sym-1626442"></a>

## boost::cobalt::channel::write_op::transactional_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 287 · function

```
void boost::cobalt::channel::write_op::transactional_unlink()
```

AST · строки 287–292

```
289 Если (begin_transaction)
290   Вызывает begin_transaction(awaited_from.get())
291 Вызывает this->unlink()
```

<a id="sym-1626443"></a>

## boost::cobalt::channel::write_op::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 294 · function

```
void boost::cobalt::channel::write_op::interrupt_await()
```

AST · строки 294–302

```
296 Если (!direct)
298   Записывает в cancelled значение true
299   Если (this->awaited_from)
300     Вызывает this->awaited_from.release().resume()
```

<a id="sym-1626444"></a>

## boost::cobalt::channel::write_op::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 305 · function

```
bool boost::cobalt::channel::write_op::await_ready()
```

Результат определяет оператор < для левого операнда chn->n_ и правого операнда chn->limit_.

AST · строки 305–308

```
307 Возвращает chn->n_ < chn->limit_
```

<a id="sym-1626445"></a>

## boost::cobalt::channel::write_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 312 · prototype

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::channel::write_op::await_suspend(std::coroutine_handle<Promise> h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626446"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 314 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::channel::write_op::await_resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626447"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 315 · prototype

```
BOOST_COBALT_DECL std::tuple<system::error_code> boost::cobalt::channel::write_op::await_resume(const struct as_tuple_tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626448"></a>

## boost::cobalt::channel::write_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 316 · prototype

```
BOOST_COBALT_DECL system::result<void> boost::cobalt::channel::write_op::await_resume(const struct as_result_tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626449"></a>

## boost::cobalt::channel::write_op::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 317 · function

```
boost::cobalt::channel::write_op::operator bool() const
```

Границы Ctags · строки 317–317

```
317 Возвращает chn && chn->is_open()
```

<a id="sym-1626450"></a>

## boost::cobalt::channel::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 323 · function

```
read_op boost::cobalt::channel::read(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 323–323

```
323 Возвращает read_op{{}, this, loc}
```

<a id="sym-1626451"></a>

## boost::cobalt::channel::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 324 · function

```
write_op boost::cobalt::channel::write(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 324–324

```
324 Возвращает write_op{{}, this, loc}
```

<a id="sym-1626452"></a>

## boost::cobalt::channel_reader::channel_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 330 · function

```
boost::cobalt::channel_reader::channel_reader(channel<T> & chan,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 330–331

```
331 Инициализирует — : chan_(&chan), loc_(loc)
331 Пустое тело функции.
```

<a id="sym-1626453"></a>

## boost::cobalt::channel_reader::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 333 · function

```
auto boost::cobalt::channel_reader::operator co_await()
```

Возвращает результат chan_->read с аргументами loc_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает chan_->read(loc_)
```

<a id="sym-1626454"></a>

## boost::cobalt::channel_reader::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/channel.hpp, строка 338 · function

```
boost::cobalt::channel_reader::operator bool() const
```

Границы Ctags · строки 338–338

```
338 Возвращает chan_ && chan_->is_open()
```

<a id="sym-1626455"></a>

## boost::cobalt::enable_awaitables::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/concepts.hpp, строка 42 · function

```
Aw && boost::cobalt::enable_awaitables::await_transform(Aw && aw,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 42–59

```
45 Если (std::derived_from<Promise, promise_throw_if_cancelled_base>)
47   Объявляет — auto p = static_cast<Promise*>(this);
49   Если (!!p->cancelled() && p->throw_if_cancelled())
51     Объявляет — constexpr boost::source_location here{BOOST_CURRENT_LOCATION};
52     Вызывает boost::throw_exception(system::system_error( {asio::error::operation_aborted, &here}, "throw_if_cancelled"), loc)
58 Возвращает static_cast<Aw&&>(aw)
```

<a id="sym-1626456"></a>

## boost::cobalt::detail::detached_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detached.hpp, строка 21 · function

```
detached boost::cobalt::detail::detached_promise::get_return_object()
```

Границы Ctags · строки 21–21

```
21 Возвращает {}
```

<a id="sym-1626457"></a>

## boost::cobalt::detail::co_await_result_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 18 · prototype

```
decltype(std::declval<T &> ()) boost::cobalt::detail::co_await_result_helper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626458"></a>

## boost::cobalt::detail::co_await_result_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 21 · prototype

```
decltype(std::declval<T> ().operator co_await ()) boost::cobalt::detail::co_await_result_helper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626459"></a>

## boost::cobalt::detail::co_await_result_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 24 · prototype

```
decltype(operator co_await (std::declval<T> ())) boost::cobalt::detail::co_await_result_helper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626460"></a>

## boost::cobalt::detail::get_awaitable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 33 · function

```
T && boost::cobalt::detail::get_awaitable_type(T && t)
```

Границы Ctags · строки 33–33

```
33 Возвращает std::forward<T>(t)
```

<a id="sym-1626461"></a>

## boost::cobalt::detail::get_awaitable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 37 · function

```
requires (requires (T && t){{operator co_await(std::forward<T>(t))} -> awaitable_type;} )decltype(auto) boost::cobalt::detail::get_awaitable_type(T && t)
```

AST с фрагментами · строки 37–37

```
37 Возвращает operator co_await(std::forward<T>(t))
```

<a id="sym-1626462"></a>

## boost::cobalt::detail::get_awaitable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 41 · function

```
requires (requires (T && t){{std::forward<T>(t).operator co_await()} -> awaitable_type;} )decltype(auto) boost::cobalt::detail::get_awaitable_type(T && t)
```

AST с фрагментами · строки 41–41

```
41 Возвращает std::forward<T>(t).operator co_await()
```

<a id="sym-1626463"></a>

## boost::cobalt::detail::awaitable_type_getter::awaitable_type_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 50 · function

```
boost::cobalt::detail::awaitable_type_getter::awaitable_type_getter(U && ref)
```

AST · строки 50–50

```
50 Инициализирует — : ref(ref)
50 Пустое тело функции.
```

<a id="sym-1626464"></a>

## boost::cobalt::detail::awaitable_type_getter::operator type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 52 · function

```
boost::cobalt::detail::awaitable_type_getter::operator type()
```

Границы Ctags · строки 52–58

```
54 Если (std::is_lvalue_reference_v<T>)
55   Возвращает get_awaitable_type(ref)
56 Иначе
57   Возвращает get_awaitable_type(std::move(ref))
```

<a id="sym-1626465"></a>

## boost::cobalt::detail::awaitable_type_getter::awaitable_type_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 69 · function

```
boost::cobalt::detail::awaitable_type_getter::awaitable_type_getter(U && ref)
```

AST · строки 69–69

```
69 Инициализирует — : ref(ref)
69 Пустое тело функции.
```

<a id="sym-1626466"></a>

## boost::cobalt::detail::awaitable_type_getter::operator type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/await_result_helper.hpp, строка 71 · function

```
boost::cobalt::detail::awaitable_type_getter::operator type()
```

Границы Ctags · строки 71–77

```
73 Если (std::is_lvalue_reference_v<T>)
74   Возвращает ref
75 Иначе
76   Возвращает std::move(ref)
```

<a id="sym-1626467"></a>

## boost::cobalt::detail::detached_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 50 · prototype

```
detached boost::cobalt::detail::detached_promise::get_return_object()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626456)

<a id="sym-1626468"></a>

## boost::cobalt::detail::detached_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 52 · function

```
std::suspend_never boost::cobalt::detail::detached_promise::await_transform(cobalt::this_coro::reset_cancellation_source_t<asio::cancellation_slot> reset)
```

AST · строки 52–57

```
55 Вызывает this->reset_cancellation_source(reset.source)
56 Возвращает {}
```

<a id="sym-1626469"></a>

## boost::cobalt::detail::detached_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 61 · function

```
const executor_type & boost::cobalt::detail::detached_promise::get_executor() const
```

Границы Ctags · строки 61–61

```
61 Возвращает exec
```

<a id="sym-1626470"></a>

## boost::cobalt::detail::detached_promise::detached_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 64 · function

```
boost::cobalt::detail::detached_promise::detached_promise(Args &...args)
```

Границы Ctags · строки 64–71

```
70 Пустое тело функции.
```

<a id="sym-1626471"></a>

## boost::cobalt::detail::detached_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 73 · function

```
std::suspend_never boost::cobalt::detail::detached_promise::initial_suspend()
```

AST · строки 73–73

```
73 Возвращает {}
```

<a id="sym-1626472"></a>

## boost::cobalt::detail::detached_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 74 · function

```
std::suspend_never boost::cobalt::detail::detached_promise::final_suspend()
```

AST · строки 74–74

```
74 Возвращает {}
```

<a id="sym-1626473"></a>

## boost::cobalt::detail::detached_promise::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 76 · function

```
void boost::cobalt::detail::detached_promise::return_void()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1626474"></a>

## boost::cobalt::detail::detached_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/detached.hpp, строка 78 · function

```
void boost::cobalt::detail::detached_promise::unhandled_exception()
```

AST · строки 78–78

```
78 Выбрасывает исключение — throw ;
```

<a id="sym-1626475"></a>

## boost::cobalt::detail::moved_from_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 19 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::moved_from_exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626476"></a>

## boost::cobalt::detail::detached_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 20 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::detached_exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626477"></a>

## boost::cobalt::detail::completed_unexpected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 21 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::completed_unexpected()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626478"></a>

## boost::cobalt::detail::wait_not_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 22 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::wait_not_ready()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626479"></a>

## boost::cobalt::detail::already_awaited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 23 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::already_awaited()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626480"></a>

## boost::cobalt::detail::allocation_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 24 · prototype

```
BOOST_COBALT_DECL std::exception_ptr boost::cobalt::detail::allocation_failed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626481"></a>

## boost::cobalt::detail::throw_bad_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 26 · prototype

```
BOOST_COBALT_DECL BOOST_NORETURN void boost::cobalt::detail::throw_bad_executor(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626482"></a>

## boost::cobalt::detail::wait_not_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/exception.hpp, строка 29 · function

```
std::exception_ptr boost::cobalt::detail::wait_not_ready()
```

Возвращает результат boost::cobalt::detail::wait_not_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает boost::cobalt::detail::wait_not_ready()
```

<a id="sym-1626483"></a>

## boost::cobalt::detail::fork::fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 28 · prototype

```
boost::cobalt::detail::fork::fork()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626484"></a>

## boost::cobalt::detail::fork::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 34 · function

```
boost::cobalt::detail::fork::shared_state::shared_state(Args &&...args)
```

AST · строки 34–38

```
35 Инициализирует — : resource(std::forward<Args>(args)..., this_thread::get_default_resource())
37 Пустое тело функции.
```

<a id="sym-1626485"></a>

## boost::cobalt::detail::fork::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 51 · function

```
void boost::cobalt::detail::fork::intrusive_ptr_add_ref(shared_state * st)
```

AST · строки 51–51

```
51 Операция — st->use_count++
```

<a id="sym-1626486"></a>

## boost::cobalt::detail::fork::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 52 · function

```
void boost::cobalt::detail::fork::intrusive_ptr_release(shared_state * st)
```

AST · строки 52–56

```
54 Если (st->use_count-- == 1u)
55   Вызывает st->coro.reset()
```

<a id="sym-1626487"></a>

## boost::cobalt::detail::fork::shared_state::outstanding_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 58 · function

```
bool boost::cobalt::detail::fork::shared_state::outstanding_work()
```

Результат определяет оператор != для левого операнда use_count и правого операнда 0u.

AST · строки 58–58

```
58 Возвращает use_count != 0u
```

<a id="sym-1626488"></a>

## boost::cobalt::detail::fork::shared_state::wired_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 61 · function

```
bool boost::cobalt::detail::fork::shared_state::wired_up()
```

Возвращает результат exec.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает exec.has_value()
```

<a id="sym-1626489"></a>

## boost::cobalt::detail::fork::shared_state::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 64 · function

```
const executor_type & boost::cobalt::detail::fork::shared_state::get_executor() const
```

Границы Ctags · строки 64–68

```
66 Вызывает BOOST_ASSERT(exec.has_value())
67 Возвращает *exec
```

<a id="sym-1626490"></a>

## boost::cobalt::detail::fork::static_shared_state::static_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 78 · function

```
boost::cobalt::detail::fork::static_shared_state::static_shared_state()
```

AST · строки 78–80

```
78 Инициализирует — : shared_state{std::array<char, BufferSize>::data(), std::array<char, BufferSize>::size()}
80 Пустое тело функции.
```

<a id="sym-1626491"></a>

## boost::cobalt::detail::fork::set_transaction_function::__anonf0ab49f80102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 97 · function

```
boost::cobalt::detail::fork::set_transaction_function::__anonf0ab49f80102(void * ptr)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — []
98 Вызывает (*static_cast<BeginTransaction*>(ptr))()
```

<a id="sym-1626492"></a>

## boost::cobalt::detail::fork::set_transaction_function::set_transaction_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 93 · function

```
boost::cobalt::detail::fork::set_transaction_function::set_transaction_function(BeginTransaction & transaction)
```

AST · строки 93–102

```
94 Инициализирует — : begin_transaction_this(&transaction) , begin_transaction_func( +[](void * ptr) { (*static_cast<BeginTransaction*>(ptr))(); })
100 Пустое тело функции.
```

<a id="sym-1626493"></a>

## boost::cobalt::detail::fork::promise_type::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 107 · function

```
void * boost::cobalt::detail::fork::promise_type::operator new(const std::size_t size,State & st,Rest &&...)
```

Возвращает результат st.resource.allocate с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает st.resource.allocate(size)
```

<a id="sym-1626494"></a>

## boost::cobalt::detail::fork::promise_type::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 112 · function

```
void boost::cobalt::detail::fork::promise_type::operator delete(void *)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1626495"></a>

## boost::cobalt::detail::fork::promise_type::promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 115 · function

```
boost::cobalt::detail::fork::promise_type::promise_type(shared_state & st,Rest &...)
```

AST · строки 115–118

```
116 Инициализирует — : state(&st)
117 Пустое тело функции.
```

<a id="sym-1626496"></a>

## boost::cobalt::detail::fork::promise_type::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 124 · function

```
const executor_type & boost::cobalt::detail::fork::promise_type::get_executor() const
```

Возвращает результат state->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–124

```
124 Возвращает state->get_executor()
```

<a id="sym-1626497"></a>

## boost::cobalt::detail::fork::promise_type::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 128 · function

```
const allocator_type boost::cobalt::detail::fork::promise_type::get_allocator() const
```

Применяет унарный оператор & к state->resource и возвращает результат.

AST · строки 128–128

```
128 Возвращает &state->resource
```

<a id="sym-1626498"></a>

## boost::cobalt::detail::fork::promise_type::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 131 · function

```
const allocator_type boost::cobalt::detail::fork::promise_type::get_allocator() const
```

Применяет унарный оператор & к state->resource и возвращает результат.

AST · строки 131–131

```
131 Возвращает &state->resource
```

<a id="sym-1626499"></a>

## boost::cobalt::detail::fork::promise_type::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 135 · function

```
cancellation_slot_type boost::cobalt::detail::fork::promise_type::get_cancellation_slot() const
```

AST · строки 135–135

```
135 Возвращает cancel
```

<a id="sym-1626500"></a>

## boost::cobalt::detail::fork::promise_type::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 137 · function

```
std::suspend_never boost::cobalt::detail::fork::promise_type::initial_suspend()
```

AST · строки 137–137

```
137 Возвращает {}
```

<a id="sym-1626501"></a>

## boost::cobalt::detail::fork::promise_type::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 142 · function

```
bool boost::cobalt::detail::fork::promise_type::final_awaitable::await_ready()
```

Результат определяет оператор != для левого операнда self->state->use_count и правого операнда 1u.

AST · строки 142–145

```
144 Возвращает self->state->use_count != 1u
```

<a id="sym-1626502"></a>

## boost::cobalt::detail::fork::promise_type::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 147 · function

```
std::coroutine_handle<void> boost::cobalt::detail::fork::promise_type::final_awaitable::await_suspend(std::coroutine_handle<promise_type> h)
```

AST · строки 147–163

```
149 Объявляет — auto pp = h.promise().state.detach();
151 Ветка препроцессора — #if defined(BOOST_COBALT_NO_SELF_DELETE)
152   Вызывает h.promise().~promise_type()
153   Ветка препроцессора — #else
155     Вызывает h.destroy()
157 Операция — pp->use_count--
158 Вызывает BOOST_ASSERT(pp->use_count == 0u)
159 Если (pp->coro)
160   Возвращает pp->coro.release()
161 Иначе
162   Возвращает std::noop_coroutine()
```

<a id="sym-1626503"></a>

## boost::cobalt::detail::fork::promise_type::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 165 · function

```
void boost::cobalt::detail::fork::promise_type::final_awaitable::await_resume()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1626504"></a>

## boost::cobalt::detail::fork::promise_type::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 167 · function

```
final_awaitable boost::cobalt::detail::fork::promise_type::final_suspend()
```

AST · строки 167–172

```
169 Если (cancel.is_connected())
170   Вызывает cancel.clear()
171 Возвращает final_awaitable{this}
```

<a id="sym-1626505"></a>

## boost::cobalt::detail::fork::promise_type::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 173 · function

```
void boost::cobalt::detail::fork::promise_type::return_void()
```

AST · строки 173–175

```
174 Пустое тело функции.
```

<a id="sym-1626506"></a>

## boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 181 · function

```
bool boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–184

```
183 Возвращает false
```

<a id="sym-1626507"></a>

## boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 186 · function

```
auto boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_suspend(std::coroutine_handle<promise_type> h)
```

AST · строки 186–194

```
188 Вызывает BOOST_ASSERT(h.promise().state->wired_up())
189 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
190   Если (requires {aw.await_suspend(h, boost::source_location ());})
191     Возвращает aw.await_suspend(h, h.promise().state->loc)
193 Возвращает aw.await_suspend(h)
```

<a id="sym-1626508"></a>

## boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 196 · function

```
auto boost::cobalt::detail::fork::promise_type::wrapped_awaitable::await_resume()
```

Возвращает результат aw.await_resume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает aw.await_resume()
```

<a id="sym-1626509"></a>

## boost::cobalt::detail::fork::promise_type::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 203 · function

```
auto boost::cobalt::detail::fork::promise_type::await_transform(Aw & aw)
```

AST · строки 203–206

```
205 Возвращает wrapped_awaitable<Aw>{aw}
```

<a id="sym-1626510"></a>

## boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 211 · function

```
bool boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_ready() const
```

Возвращает результат promise->state->wired_up без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает promise->state->wired_up()
```

<a id="sym-1626511"></a>

## boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 215 · function

```
void boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_suspend(std::coroutine_handle<promise_type>)
```

AST · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-1626512"></a>

## boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 218 · function

```
void boost::cobalt::detail::fork::promise_type::wired_up_awaitable::await_resume()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1626513"></a>

## boost::cobalt::detail::fork::promise_type::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 221 · function

```
auto boost::cobalt::detail::fork::promise_type::await_transform(wired_up_t)
```

AST · строки 221–224

```
223 Возвращает wired_up_awaitable{this}
```

<a id="sym-1626514"></a>

## boost::cobalt::detail::fork::promise_type::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 227 · function

```
auto boost::cobalt::detail::fork::promise_type::await_transform(set_transaction_function sf)
```

AST · строки 227–232

```
229 Записывает в begin_transaction_this значение sf.begin_transaction_this
230 Записывает в begin_transaction_func значение sf.begin_transaction_func
231 Возвращает std::suspend_never()
```

<a id="sym-1626515"></a>

## boost::cobalt::detail::fork::promise_type::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 234 · function

```
auto boost::cobalt::detail::fork::promise_type::await_transform(asio::cancellation_slot slot)
```

AST · строки 234–238

```
236 Записывает в this->cancel значение slot
237 Возвращает std::suspend_never()
```

<a id="sym-1626516"></a>

## boost::cobalt::detail::fork::promise_type::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 240 · function

```
void boost::cobalt::detail::fork::promise_type::unhandled_exception()
```

Передаёт управление std::terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает std::terminate()
```

<a id="sym-1626517"></a>

## boost::cobalt::detail::fork::promise_type::begin_transaction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 245 · function

```
void boost::cobalt::detail::fork::promise_type::begin_transaction()
```

AST · строки 245–249

```
247 Если (begin_transaction_this)
248   Вызывает begin_transaction_func(begin_transaction_this)
```

<a id="sym-1626518"></a>

## boost::cobalt::detail::fork::promise_type::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 251 · function

```
fork boost::cobalt::detail::fork::promise_type::get_return_object()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 251–254

```
253 Возвращает this
```

<a id="sym-1626519"></a>

## boost::cobalt::detail::fork::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 257 · function

```
bool boost::cobalt::detail::fork::done() const
```

AST · строки 257–260

```
259 Возвращает ! handle_ || handle_.done()
```

<a id="sym-1626520"></a>

## boost::cobalt::detail::fork::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 262 · function

```
std::coroutine_handle<promise_type> boost::cobalt::detail::fork::release()
```

Возвращает результат handle_.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает handle_.release()
```

<a id="sym-1626521"></a>

## boost::cobalt::detail::fork::fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/fork.hpp, строка 268 · function

```
boost::cobalt::detail::fork::fork(promise_type * pt)
```

AST · строки 268–268

```
268 Инициализирует — : handle_(pt)
268 Пустое тело функции.
```

<a id="sym-1626522"></a>

## boost::cobalt::detail::forward_cancellation::forward_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/forward_cancellation.hpp, строка 35 · function

```
boost::cobalt::detail::forward_cancellation::forward_cancellation(asio::cancellation_signal & cancel_signal)
```

AST · строки 35–35

```
35 Инициализирует — : cancel_signal(cancel_signal)
35 Пустое тело функции.
```

<a id="sym-1626523"></a>

## boost::cobalt::detail::forward_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/forward_cancellation.hpp, строка 36 · function

```
void boost::cobalt::detail::forward_cancellation::operator ()(asio::cancellation_type ct) const
```

Передаёт управление cancel_signal.emit с аргументами ct. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает cancel_signal.emit(ct)
```

<a id="sym-1626524"></a>

## boost::cobalt::detail::gather_variadic_impl::gather_variadic_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 43 · function

```
boost::cobalt::detail::gather_variadic_impl::gather_variadic_impl(Args &&...args)
```

AST · строки 43–46

```
44 Инициализирует — : args{std::forward<Args>(args)...}
45 Пустое тело функции.
```

<a id="sym-1626525"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 55 · function

```
boost::cobalt::detail::gather_variadic_impl::awaitable::awaitable(std::tuple<Args...> & args,std::index_sequence<Idx...>)
```

AST · строки 55–58

```
56 Инициализирует — : aws(awaitable_type_getter<Args>(std::get<Idx>(args))...)
57 Пустое тело функции.
```

<a id="sym-1626526"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 73 · function

```
void boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await_step()
```

AST · строки 73–83

```
75 Операция — using type= std::tuple_element_t<Idx, std::tuple<Args...>>;
76 Операция — using t = std::conditional_t< std::is_reference_v<std::tuple_element_t<Idx, decltype(aws)>>, co_awaitable_type<type> &, co_awaitable_type<type> &&>;
81 Если (interruptible<t>)
82   Вызывает static_cast<t>(std::get<Idx>(aws)).interrupt_await()
```

<a id="sym-1626527"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 84 · function

```
void boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await()
```

AST · строки 84–91

```
86 Вызывает mp11::mp_for_each<mp11::mp_iota_c<sizeof...(Args)>> ([&](auto idx) { interrupt_await_step<idx>(); })
```

<a id="sym-1626528"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await::__anone0536a010102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 88 · function

```
boost::cobalt::detail::gather_variadic_impl::awaitable::interrupt_await::__anone0536a010102(auto idx)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&]
89 Вызывает interrupt_await_step<idx>()
```

<a id="sym-1626529"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 95 · function

```
detail::fork boost::cobalt::detail::gather_variadic_impl::awaitable::await_impl(awaitable & this_)
```

AST · строки 95–126

```
98 Объявляет — auto & aw = std::get<Idx>(this_.aws);
100 Объявляет — auto rd = aw.await_ready();
101 Если (!rd)
103   Операция — co_await this_.cancel[Idx].slot()
105   Операция — co_await detail::fork::wired_up
108   Если (std::is_void_v<decltype(aw.await_resume())>)
110     Операция — co_await aw
111     Вызывает std::get<Idx>(this_.result).template emplace<1u>()
113   Иначе
114     Вызывает std::get<Idx>(this_.result).template emplace<1u>(co_await aw)
116 Иначе
118   Если (std::is_void_v<decltype(aw.await_resume())>)
120     Вызывает aw.await_resume()
121     Вызывает std::get<Idx>(this_.result).template emplace<1u>()
123   Иначе
124     Вызывает std::get<Idx>(this_.result).template emplace<1u>(aw.await_resume())
```

<a id="sym-1626530"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 127 · function

```
boost::cobalt::detail::gather_variadic_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 127–130

```
129 Вызывает std::get<Idx>(this_.result).template emplace<2u>(std::current_exception())
```

<a id="sym-1626531"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 143 · function

```
bool boost::cobalt::detail::gather_variadic_impl::awaitable::await_ready()
```

AST · строки 143–153

```
145 Цикл с условием — while (last_index < tuple_size)
147   Записывает в last_forked значение impls[last_index++](*this)
148   Если (!last_forked.done())
149     Возвращает false
151 Вызывает last_forked.release()
152 Возвращает true
```

<a id="sym-1626532"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 156 · function

```
auto boost::cobalt::detail::gather_variadic_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 156–186

```
163 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
164   Записывает в this->loc значение loc
166 Записывает в this->exec значение cobalt::detail::get_executor(h)
167 Вызывает last_forked.release().resume()
168 Цикл с условием — while (last_index < tuple_size)
169   Вызывает impls[last_index++](*this).release()
171 Если (!this->outstanding_work())
172   Возвращает false
175 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto & cs : cancel) cs.emit(ct); })
184 Вызывает this->coro.reset(h.address())
185 Возвращает true
```

<a id="sym-1626533"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::await_suspend::__anone0536a010202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 178 · function

```
boost::cobalt::detail::gather_variadic_impl::awaitable::await_suspend::__anone0536a010202(asio::cancellation_type ct)
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [&]
179 Перебор — for (auto & cs : cancel)
180   Вызывает cs.emit(ct)
```

<a id="sym-1626534"></a>

## boost::cobalt::detail::gather_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 194 · function

```
BOOST_NOINLINE std::tuple<result_part<Args>...> boost::cobalt::detail::gather_variadic_impl::awaitable::await_resume()
```

AST · строки 194–213

```
196 Возвращает mp11::tuple_transform( []<typename T>(variant2::variant<variant2::monostate, T, std::exception_ptr> & var) -> system::result<monostate_as_void<T>, std::exception_ptr> { BOOST_ASSERT(var.index() != 0u); if (var.index() == 1u) { if constexpr (std::is_same_v<T, variant2::monostate>) return {system::in_place_value}; else return {system::in_place_value, std::move(get<1>(var))}; } else return {system::in_place_error, std::move(get<2>(var))}; } , result)
```

<a id="sym-1626535"></a>

## boost::cobalt::detail::gather_variadic_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 215 · function

```
awaitable boost::cobalt::detail::gather_variadic_impl::operator co_await()
```

AST · строки 215–218

```
217 Возвращает awaitable(args, std::make_index_sequence<sizeof...(Args)>{})
```

<a id="sym-1626536"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 261 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable(Range & aws_,std::false_type)
```

AST · строки 261–281

```
262 Инициализирует — : fork::shared_state((512 + sizeof(co_awaitable_type<type>)) * std::size(aws_)) , aws{alloc} , ready{std::size(aws_), alloc} , cancel{std::size(aws_), alloc}
267 Вызывает aws.reserve(std::size(aws_))
268 Перебор — for (auto && a : aws_)
270   Операция — using a_0 = std::decay_t<decltype(a)>;
271   Операция — using a_t = std::conditional_t< std::is_lvalue_reference_v<Range>, a_0 &, a_0 &&>;
273   Вызывает aws.emplace_back(awaitable_type_getter<a_t>(static_cast<a_t>(a)))
277 Вызывает std::transform(std::begin(this->aws), std::end(this->aws), std::begin(ready), [](auto & aw) {return aw.await_ready();})
```

<a id="sym-1626537"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable::__anone0536a010302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 280 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable::__anone0536a010302(auto & aw)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает aw.await_ready()
```

<a id="sym-1626538"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 282 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable(Range & aws,std::true_type)
```

AST · строки 282–287

```
283 Инициализирует — : fork::shared_state((512 + sizeof(co_awaitable_type<type>)) * std::size(aws)) , aws(aws)
286 Вызывает std::transform(std::begin(aws), std::end(aws), std::begin(ready), [](auto & aw) {return aw.await_ready();})
```

<a id="sym-1626539"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable::__anone0536a010402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 286 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable::__anone0536a010402(auto & aw)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — []
286 Возвращает aw.await_ready()
```

<a id="sym-1626540"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 289 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::awaitable(Range & aws)
```

AST · строки 289–292

```
290 Инициализирует — : awaitable(aws, std::bool_constant<awaitable_type<type>>{})
291 Пустое тело функции.
```

<a id="sym-1626541"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 294 · function

```
void boost::cobalt::detail::gather_ranged_impl::awaitable::interrupt_await()
```

AST · строки 294–303

```
296 Операция — using t = std::conditional_t<std::is_reference_v<Range>, co_awaitable_type<type> &, co_awaitable_type<type> &&>;
300 Если (interruptible<t>)
301   Перебор — for (auto & aw : aws)
302     Вызывает static_cast<t>(aw).interrupt_await()
```

<a id="sym-1626542"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 305 · function

```
detail::fork boost::cobalt::detail::gather_ranged_impl::awaitable::await_impl(awaitable & this_,std::size_t idx)
```

AST · строки 305–332

```
308 Объявляет — auto & aw = *std::next(std::begin(this_.aws), idx);
309 Объявляет — auto rd = aw.await_ready();
310 Если (!rd)
312   Операция — co_await this_.cancel[idx].slot()
313   Операция — co_await detail::fork::wired_up
314   Если (std::is_void_v<decltype(aw.await_resume())>)
316     Операция — co_await aw
317     Вызывает this_.result[idx].template emplace<1u>()
319   Иначе
320     Вызывает this_.result[idx].template emplace<1u>(co_await aw)
322 Иначе
324   Если (std::is_void_v<decltype(aw.await_resume())>)
326     Вызывает aw.await_resume()
327     Вызывает this_.result[idx].template emplace<1u>()
329   Иначе
330     Вызывает this_.result[idx].template emplace<1u>(aw.await_resume())
```

<a id="sym-1626543"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 333 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 333–337

```
335 Вызывает this_.result[idx].template emplace<2u>(std::current_exception())
```

<a id="sym-1626544"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 343 · function

```
bool boost::cobalt::detail::gather_ranged_impl::awaitable::await_ready()
```

AST · строки 343–353

```
345 Цикл с условием — while (last_index < cancel.size())
347   Записывает в last_forked значение await_impl(*this, last_index++)
348   Если (!last_forked.done())
349     Возвращает false
351 Вызывает last_forked.release()
352 Возвращает true
```

<a id="sym-1626545"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 356 · function

```
auto boost::cobalt::detail::gather_ranged_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 356–386

```
363 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
364   Записывает в this->loc значение loc
366 Записывает в exec значение detail::get_executor(h)
368 Вызывает last_forked.release().resume()
369 Цикл с условием — while (last_index < cancel.size())
370   Вызывает await_impl(*this, last_index++).release()
372 Если (!this->outstanding_work())
373   Возвращает false
376 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto & cs : cancel) cs.emit(ct); })
384 Вызывает this->coro.reset(h.address())
385 Возвращает true
```

<a id="sym-1626546"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_suspend::__anone0536a010502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 379 · function

```
boost::cobalt::detail::gather_ranged_impl::awaitable::await_suspend::__anone0536a010502(asio::cancellation_type ct)
```

Лямбда AST · строки 379–382

```
378 Захват лямбды — [&]
380 Перебор — for (auto & cs : cancel)
381   Вызывает cs.emit(ct)
```

<a id="sym-1626547"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 391 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::gather_ranged_impl::awaitable::await_resume()
```

AST · строки 391–416

```
393 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
394   Объявляет — pmr::vector<result_type> res{result.size(), this_thread::get_allocator()};
395   Ветка препроцессора — #else
396     Объявляет — std::vector<result_type> res(result.size());
399 Вызывает std::transform( result.begin(), result.end(), res.begin(), [](result_storage_type & res) -> result_type { BOOST_ASSERT(res.index() != 0u); if (res.index() == 1u) { if constexpr (std::is_void_v<typename result_type::value_type>) return system::in_place_value; else return {system::in_place_value, std::move(get<1u>(res))}; } else return {system::in_place_error, get<2u>(res)}; })
415 Возвращает res
```

<a id="sym-1626548"></a>

## boost::cobalt::detail::gather_ranged_impl::awaitable::await_resume::__anone0536a010602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 402 · function

```
result_type boost::cobalt::detail::gather_ranged_impl::awaitable::await_resume::__anone0536a010602(result_storage_type & res)
```

Тело лямбды · строки 402–413

```
403 Вызывает BOOST_ASSERT(res.index() != 0u)
404 Если (res.index() == 1u)
406   Если (std::is_void_v<typename result_type::value_type>)
407     Возвращает system::in_place_value
408   Иначе
409     Возвращает {system::in_place_value, std::move(get<1u>(res))}
411 Иначе
412   Возвращает {system::in_place_error, get<2u>(res)}
```

<a id="sym-1626549"></a>

## boost::cobalt::detail::gather_ranged_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/gather.hpp, строка 418 · function

```
awaitable boost::cobalt::detail::gather_ranged_impl::operator co_await()
```

AST · строки 418–418

```
418 Возвращает awaitable{aws}
```

<a id="sym-1626550"></a>

## boost::cobalt::detail::generator_receiver_base::get_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 45 · function

```
auto boost::cobalt::detail::generator_receiver_base::get_awaitable(const Push & push)
```

AST с фрагментами · строки 45–49

```
47 Операция — using impl = generator_receiver<Yield, Push>;
48 Возвращает typename impl::awaitable{static_cast<impl*>(this), &push}
```

<a id="sym-1626551"></a>

## boost::cobalt::detail::generator_receiver_base::get_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 50 · function

```
auto boost::cobalt::detail::generator_receiver_base::get_awaitable(Push && push)
```

AST с фрагментами · строки 50–54

```
52 Операция — using impl = generator_receiver<Yield, Push>;
53 Возвращает typename impl::awaitable{static_cast<impl*>(this), &push}
```

<a id="sym-1626552"></a>

## boost::cobalt::detail::generator_receiver_base::get_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 62 · function

```
auto boost::cobalt::detail::generator_receiver_base::get_awaitable()
```

AST с фрагментами · строки 62–66

```
64 Операция — using impl = generator_receiver<Yield, void>;
65 Возвращает typename impl::awaitable{static_cast<impl*>(this), static_cast<void*>(nullptr)}
```

<a id="sym-1626553"></a>

## boost::cobalt::detail::generator_receiver::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 77 · function

```
Yield boost::cobalt::detail::generator_receiver::get_result()
```

AST · строки 77–88

```
79 Если (result_buffer)
81   Объявляет — auto res = *std::exchange(result, std::nullopt);
82   Если (result_buffer)
83     Вызывает result.emplace(*std::exchange(result_buffer, std::nullopt))
84   Возвращает res
86 Иначе
87   Возвращает *std::exchange(result, std::nullopt)
```

<a id="sym-1626554"></a>

## boost::cobalt::detail::generator_receiver::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 95 · function

```
bool boost::cobalt::detail::generator_receiver::ready()
```

AST · строки 95–95

```
95 Возвращает exception || result || done
```

<a id="sym-1626555"></a>

## boost::cobalt::detail::generator_receiver::generator_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 97 · function

```
boost::cobalt::detail::generator_receiver::generator_receiver(noop<Yield> n)
```

AST · строки 97–97

```
97 Инициализирует — : result(std::move(n.value)), done(true)
97 Пустое тело функции.
```

<a id="sym-1626556"></a>

## boost::cobalt::detail::generator_receiver::generator_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 99 · prototype

```
boost::cobalt::detail::generator_receiver::generator_receiver()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626557"></a>

## boost::cobalt::detail::generator_receiver::generator_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 100 · function

```
boost::cobalt::detail::generator_receiver::generator_receiver(generator_receiver && lhs)
```

AST файла · строки 100–115

```
101 Инициализирует — : generator_receiver_base<Yield, Push>{std::move(lhs.pushed_value)}, exception(std::move(lhs.exception)), result(std::move(lhs.result)), result_buffer(std::move(lhs.result_buffer)), done(lhs.done), awaited_from(std::move(lhs.awaited_from)), yield_from{std::move(lhs.yield_from)}, lazy(lhs.lazy), reference(lhs.reference), cancel_signal(lhs.cancel_signal)
109 Если (!lhs.done && !lhs.exception)
111   Записывает в *reference значение this
112   Записывает в lhs.exception значение moved_from_exception()
114 Записывает в lhs.done значение true
```

<a id="sym-1626558"></a>

## boost::cobalt::detail::generator_receiver::~generator_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 117 · function

```
boost::cobalt::detail::generator_receiver::~generator_receiver()
```

AST · строки 117–121

```
119 Если (!done && *reference == this)
120   Записывает в *reference значение nullptr
```

<a id="sym-1626559"></a>

## boost::cobalt::detail::generator_receiver::generator_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 123 · function

```
boost::cobalt::detail::generator_receiver::generator_receiver(generator_receiver * & reference,asio::cancellation_signal & cancel_signal)
```

AST · строки 123–127

```
124 Инициализирует — : reference(&reference), cancel_signal(&cancel_signal)
126 Записывает в reference значение this
```

<a id="sym-1626560"></a>

## boost::cobalt::detail::generator_receiver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 130 · function

```
generator_receiver & boost::cobalt::detail::generator_receiver::operator =(generator_receiver && lhs)
```

Границы Ctags · строки 130–156

```
132 Если (*reference == this)
134   Записывает в *reference значение nullptr
137 Вызывает generator_receiver_base<Yield, Push>::operator=(std::move(lhs))
138 Записывает в exception значение std::move(lhs.exception)
139 Записывает в done значение lhs.done
140 Записывает в result значение std::move(lhs.result)
141 Записывает в result_buffer значение std::move(lhs.result_buffer)
142 Записывает в awaited_from значение std::move(lhs.awaited_from)
143 Записывает в yield_from значение std::move(lhs.yield_from)
144 Записывает в lazy значение lhs.lazy
145 Записывает в reference значение lhs.reference
146 Записывает в cancel_signal значение lhs.cancel_signal
148 Если (!lhs.done && !lhs.exception)
150   Записывает в *reference значение this
151   Записывает в lhs.exception значение moved_from_exception()
153 Записывает в lhs.done значение true
155 Возвращает *this
```

<a id="sym-1626561"></a>

## boost::cobalt::detail::generator_receiver::get_yield_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 163 · function

```
yield_awaitable boost::cobalt::detail::generator_receiver::get_yield_awaitable(generator_promise<Yield,Push> * pro)
```

AST · строки 163–163

```
163 Возвращает {pro}
```

<a id="sym-1626562"></a>

## boost::cobalt::detail::generator_receiver::terminator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 164 · function

```
yield_awaitable boost::cobalt::detail::generator_receiver::terminator()
```

AST · строки 164–164

```
164 Возвращает {nullptr}
```

<a id="sym-1626563"></a>

## boost::cobalt::detail::generator_receiver::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 167 · function

```
void boost::cobalt::detail::generator_receiver::yield_value(T && t)
```

AST · строки 167–177

```
169 Если (!result)
170   Вызывает result.emplace(std::forward<T>(t))
171 Иначе
173   Вызывает BOOST_ASSERT(!result_buffer)
174   Вызывает result_buffer.emplace(std::forward<T>(t))
```

<a id="sym-1626564"></a>

## boost::cobalt::detail::generator_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 188 · function

```
boost::cobalt::detail::generator_receiver::awaitable::awaitable(generator_receiver * self,Push * to_push)
```

AST · строки 188–190

```
188 Инициализирует — : self(self), to_push(to_push)
189 Пустое тело функции.
```

<a id="sym-1626565"></a>

## boost::cobalt::detail::generator_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 191 · function

```
boost::cobalt::detail::generator_receiver::awaitable::awaitable(generator_receiver * self,const Push * to_push)
```

AST · строки 191–194

```
192 Инициализирует — : self(self), to_push(to_push)
193 Пустое тело функции.
```

<a id="sym-1626566"></a>

## boost::cobalt::detail::generator_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 196 · function

```
boost::cobalt::detail::generator_receiver::awaitable::awaitable(const awaitable & aw)
```

AST · строки 196–198

```
196 Инициализирует — : self(aw.self), to_push(aw.to_push)
197 Пустое тело функции.
```

<a id="sym-1626567"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 200 · function

```
bool boost::cobalt::detail::generator_receiver::awaitable::await_ready() const
```

AST · строки 200–204

```
202 Вызывает BOOST_ASSERT(!ex)
203 Возвращает self->ready()
```

<a id="sym-1626568"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 207 · function

```
std::coroutine_handle<void> boost::cobalt::detail::generator_receiver::awaitable::await_suspend(std::coroutine_handle<Promise> h)
```

AST · строки 207–250

```
209 Если (self->done)
210   Возвращает std::noop_coroutine()
213 Если (!ex && self->awaited_from != nullptr)
214   Записывает в ex значение already_awaited()
216 Если (ex)
217   Возвращает h
219 Если (requires (Promise p) {p.get_cancellation_slot();})
220   Если ((cl = h.promise().get_cancellation_slot()).is_connected())
221     Вызывает cl.emplace<forward_cancellation>(*self->cancel_signal)
223 Вызывает self->awaited_from.reset(h.address())
225 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
226 Если (self->yield_from != nullptr)
227   Записывает в res значение self->yield_from.release()
229 Если ((to_push.index() > 0) && !self->pushed_value && self->lazy)
231   Если (std::is_void_v<Push>)
232     Записывает в self->pushed_value значение true
233   Иначе
235     Если (to_push.index() == 1)
236       Вызывает self->pushed_value.emplace(std::move(*variant2::get<1>(to_push)))
237     Иначе
239       Если (std::is_copy_constructible_v<Push>)
240         Вызывает self->pushed_value.emplace(std::move(*variant2::get<2>(to_push)))
241       Иначе
243         Вызывает BOOST_ASSERT(!"push value is not movable")
247   Записывает в to_push значение variant2::monostate{}
249 Возвращает std::coroutine_handle<void>::from_address(res.address())
```

<a id="sym-1626569"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 252 · function

```
Yield boost::cobalt::detail::generator_receiver::awaitable::await_resume(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 252–255

```
254 Возвращает await_resume(as_result_tag{}).value(loc)
```

<a id="sym-1626570"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 257 · function

```
std::tuple<std::exception_ptr,Yield> boost::cobalt::detail::generator_receiver::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 257–265

```
260 Объявляет — auto res = await_resume(as_result_tag{});
261 Если (res.has_error())
262   Возвращает {res.error(), Yield{}}
263 Иначе
264   Возвращает {nullptr, res.value()}
```

<a id="sym-1626571"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 267 · function

```
system::result<Yield,std::exception_ptr> boost::cobalt::detail::generator_receiver::awaitable::await_resume(const as_result_tag &)
```

AST · строки 267–318

```
269 Если (cl.is_connected())
270   Вызывает cl.clear()
271 Если (ex)
272   Возвращает {system::in_place_error, ex}
273 Если (self->exception)
274   Возвращает {system::in_place_error, std::exchange(self->exception, nullptr)}
275 Если (!self->result)
276   Возвращает {system::in_place_error, std::make_exception_ptr(std::runtime_error("cobalt::generator returned void"))}
278 Если (to_push.index() > 0)
280   Вызывает BOOST_ASSERT(!self->pushed_value)
281   Если (std::is_void_v<Push>)
282     Записывает в self->pushed_value значение true
283   Иначе
285     Если (to_push.index() == 1)
286       Вызывает self->pushed_value.emplace(std::move(*variant2::get<1>(to_push)))
287     Иначе
289       Если (std::is_copy_constructible_v<Push>)
290         Вызывает self->pushed_value.emplace(std::move(*variant2::get<2>(to_push)))
291       Иначе
293         Вызывает BOOST_ASSERT(!"push value is not movable")
298   Записывает в to_push значение variant2::monostate{}
302 Если (self->yield_from != nullptr && !self->lazy)
304   Объявляет — auto exec = self->yield_from->get_executor();
305   Объявляет — auto alloc = asio::get_associated_allocator(self->yield_from);
306   Вызывает asio::post( std::move(exec), asio::bind_allocator( alloc, [y = std::exchange(self->yield_from, nullptr)]() mutable { if (y->receiver) // make sure we only resume eagerly when attached to a generator object std::move(y)(); }))
317 Возвращает {system::in_place_value, self->get_result()}
```

<a id="sym-1626572"></a>

## boost::cobalt::detail::generator_receiver::awaitable::await_resume::__anon8bca558d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 311 · function

```
boost::cobalt::detail::generator_receiver::awaitable::await_resume::__anon8bca558d0102()
```

Лямбда AST · строки 311–314

```
310 Захват лямбды — [y = std::exchange(self->yield_from, nullptr)]
312 Если (y->receiver)
313   Вызывает std::move(y)()
```

<a id="sym-1626573"></a>

## boost::cobalt::detail::generator_receiver::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 320 · function

```
void boost::cobalt::detail::generator_receiver::awaitable::interrupt_await()
```

AST · строки 320–328

```
322 Если (!self)
323   Завершает вызов без значения
324 Записывает в ex значение detached_exception()
326 Если (self->awaited_from)
327   Вызывает self->awaited_from.release().resume()
```

<a id="sym-1626574"></a>

## boost::cobalt::detail::generator_receiver::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 331 · function

```
void boost::cobalt::detail::generator_receiver::interrupt_await()
```

AST · строки 331–335

```
333 Записывает в exception значение detached_exception()
334 Вызывает awaited_from.release().resume()
```

<a id="sym-1626575"></a>

## boost::cobalt::detail::generator_receiver::rethrow_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 337 · function

```
void boost::cobalt::detail::generator_receiver::rethrow_if()
```

AST · строки 337–341

```
339 Если (exception)
340   Вызывает std::rethrow_exception(exception)
```

<a id="sym-1626576"></a>

## boost::cobalt::detail::generator_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 361 · function

```
generator<Yield,Push> boost::cobalt::detail::generator_promise::get_return_object()
```

AST · строки 361–364

```
363 Возвращает generator<Yield, Push>{this}
```

<a id="sym-1626577"></a>

## boost::cobalt::detail::generator_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 370 · function

```
const executor_type & boost::cobalt::detail::generator_promise::get_executor() const
```

Границы Ctags · строки 370–370

```
370 Возвращает exec
```

<a id="sym-1626578"></a>

## boost::cobalt::detail::generator_promise::generator_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 373 · function

```
boost::cobalt::detail::generator_promise::generator_promise(Args &...args)
```

Границы Ctags · строки 373–381

```
380 Вызывает this->reset_cancellation_source(signal.slot())
```

<a id="sym-1626579"></a>

## boost::cobalt::detail::generator_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 383 · function

```
std::suspend_never boost::cobalt::detail::generator_promise::initial_suspend()
```

AST · строки 383–383

```
383 Возвращает {}
```

<a id="sym-1626580"></a>

## boost::cobalt::detail::generator_promise::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 388 · function

```
bool boost::cobalt::detail::generator_promise::final_awaitable::await_ready() const
```

AST · строки 388–391

```
390 Возвращает generator->receiver && generator->receiver->awaited_from.get() == nullptr
```

<a id="sym-1626581"></a>

## boost::cobalt::detail::generator_promise::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 393 · function

```
auto boost::cobalt::detail::generator_promise::final_awaitable::await_suspend(std::coroutine_handle<generator_promise> h)
```

AST · строки 393–413

```
395 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
396 Если (generator->receiver && generator->receiver->awaited_from.get() != nullptr)
397   Записывает в res значение generator->receiver->awaited_from.release()
398 Если (generator->receiver)
399   Записывает в generator->receiver->done значение true
402 Если (auto & rec = h.promise().receiver; rec != nullptr)
404   Если (!rec->done && !rec->exception)
405     Записывает в rec->exception значение detail::completed_unexpected()
406   Записывает в rec->done значение true
407   Вызывает rec->awaited_from.reset(nullptr)
408   Записывает в rec значение nullptr
411 Вызывает detail::self_destroy(h)
412 Возвращает res
```

<a id="sym-1626582"></a>

## boost::cobalt::detail::generator_promise::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 415 · function

```
void boost::cobalt::detail::generator_promise::final_awaitable::await_resume()
```

AST · строки 415–419

```
417 Если (generator->receiver)
418   Записывает в generator->receiver->done значение true
```

<a id="sym-1626583"></a>

## boost::cobalt::detail::generator_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 422 · function

```
auto boost::cobalt::detail::generator_promise::final_suspend()
```

AST · строки 422–425

```
424 Возвращает final_awaitable{this}
```

<a id="sym-1626584"></a>

## boost::cobalt::detail::generator_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 427 · function

```
void boost::cobalt::detail::generator_promise::unhandled_exception()
```

AST · строки 427–433

```
429 Если (this->receiver)
430   Записывает в this->receiver->exception значение std::current_exception()
431 Иначе
432   Выбрасывает исключение — throw ;
```

<a id="sym-1626585"></a>

## boost::cobalt::detail::generator_promise::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 435 · function

```
void boost::cobalt::detail::generator_promise::return_value(const Yield & res)
```

AST · строки 435–439

```
437 Если (this->receiver)
438   Вызывает this->receiver->yield_value(res)
```

<a id="sym-1626586"></a>

## boost::cobalt::detail::generator_promise::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 441 · function

```
void boost::cobalt::detail::generator_promise::return_value(Yield && res)
```

AST · строки 441–445

```
443 Если (this->receiver)
444   Вызывает this->receiver->yield_value(std::move(res))
```

<a id="sym-1626587"></a>

## boost::cobalt::detail::generator_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 449 · function

```
auto boost::cobalt::detail::generator_promise::await_transform(this_coro::initial_t val)
```

AST · строки 449–458

```
451 Если (receiver)
453   Записывает в receiver->lazy значение true
454   Возвращает receiver->get_yield_awaitable(this)
456 Иначе
457   Возвращает generator_receiver<Yield, Push>::terminator()
```

<a id="sym-1626588"></a>

## boost::cobalt::detail::generator_promise::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 461 · function

```
auto boost::cobalt::detail::generator_promise::yield_value(Yield_ && ret)
```

AST · строки 461–471

```
463 Если (receiver)
466   Вызывает receiver->yield_value(std::forward<Yield_>(ret))
467   Возвращает receiver->get_yield_awaitable(this)
469 Иначе
470   Возвращает generator_receiver<Yield, Push>::terminator()
```

<a id="sym-1626589"></a>

## boost::cobalt::detail::generator_promise::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 473 · function

```
void boost::cobalt::detail::generator_promise::interrupt_await()
```

AST · строки 473–480

```
475 Если (this->receiver)
477   Записывает в this->receiver->exception значение detached_exception()
478   Вызывает std::coroutine_handle<void>::from_address(this->receiver->awaited_from.release()).resume()
```

<a id="sym-1626590"></a>

## boost::cobalt::detail::generator_promise::~generator_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 482 · function

```
boost::cobalt::detail::generator_promise::~generator_promise()
```

AST · строки 482–491

```
484 Если (this->receiver)
486   Если (!this->receiver->done && !this->receiver->exception)
487     Записывает в this->receiver->exception значение detail::completed_unexpected()
488   Записывает в this->receiver->done значение true
489   Вызывает this->receiver->awaited_from.reset(nullptr)
```

<a id="sym-1626591"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 499 · function

```
bool boost::cobalt::detail::generator_yield_awaitable::await_ready() const
```

AST · строки 499–502

```
501 Возвращает self && self->receiver && self->receiver->pushed_value && !self->receiver->result
```

<a id="sym-1626592"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 504 · function

```
std::coroutine_handle<void> boost::cobalt::detail::generator_yield_awaitable::await_suspend(std::coroutine_handle<generator_promise<Yield,Push>> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 504–534

```
511 Если (self == nullptr)
513   Если (auto & rec = h.promise().receiver; rec != nullptr)
515     Если (!rec->done && !rec->exception)
516       Записывает в rec->exception значение detail::completed_unexpected()
517     Записывает в rec->done значение true
518     Вызывает rec->awaited_from.reset(nullptr)
519     Записывает в rec значение nullptr
522   Вызывает detail::self_destroy(h)
523   Возвращает std::noop_coroutine()
525 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
526 Если (self->receiver->awaited_from.get() != nullptr)
527   Записывает в res значение self->receiver->awaited_from.release()
528 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
529   Вызывает self->receiver->yield_from.reset(&h.promise(), loc)
530   Ветка препроцессора — #else
531     Вызывает self->receiver->yield_from.reset(&h.promise())
533 Возвращает res
```

<a id="sym-1626593"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 536 · function

```
Push boost::cobalt::detail::generator_yield_awaitable::await_resume()
```

AST · строки 536–541

```
538 Вызывает BOOST_ASSERT(self->receiver)
539 Вызывает BOOST_ASSERT(self->receiver->pushed_value)
540 Возвращает *std::exchange(self->receiver->pushed_value, std::nullopt)
```

<a id="sym-1626594"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 548 · function

```
bool boost::cobalt::detail::generator_yield_awaitable::await_ready()
```

AST · строки 548–548

```
548 Возвращает self && self->receiver && self->receiver->pushed_value
```

<a id="sym-1626595"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 550 · function

```
std::coroutine_handle<> boost::cobalt::detail::generator_yield_awaitable::await_suspend(std::coroutine_handle<generator_promise<Yield,void>> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 550–580

```
557 Если (self == nullptr)
559   Если (auto & rec = h.promise().receiver; rec != nullptr)
561     Если (!rec->done && !rec->exception)
562       Записывает в rec->exception значение detail::completed_unexpected()
563     Записывает в rec->done значение true
564     Вызывает rec->awaited_from.reset(nullptr)
565     Записывает в rec значение nullptr
567   Вызывает detail::self_destroy(h)
568   Возвращает std::noop_coroutine()
570 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
571 Вызывает BOOST_ASSERT(self)
572 Если (self->receiver->awaited_from.get() != nullptr)
573   Записывает в res значение self->receiver->awaited_from.release()
574 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
575   Вызывает self->receiver->yield_from.reset(&h.promise(), loc)
576   Ветка препроцессора — #else
577     Вызывает self->receiver->yield_from.reset(&h.promise())
579 Возвращает res
```

<a id="sym-1626596"></a>

## boost::cobalt::detail::generator_yield_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 582 · function

```
void boost::cobalt::detail::generator_yield_awaitable::await_resume()
```

AST · строки 582–586

```
584 Вызывает BOOST_ASSERT(self->receiver->pushed_value)
585 Записывает в self->receiver->pushed_value значение false
```

<a id="sym-1626597"></a>

## boost::cobalt::detail::generator_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 594 · function

```
auto boost::cobalt::detail::generator_base::operator ()(Push && push)
```

AST · строки 594–597

```
596 Возвращает static_cast<generator<Yield, Push>*>(this)->receiver_.get_awaitable(std::move(push))
```

<a id="sym-1626598"></a>

## boost::cobalt::detail::generator_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 598 · function

```
auto boost::cobalt::detail::generator_base::operator ()(const Push & push)
```

AST · строки 598–601

```
600 Возвращает static_cast<generator<Yield, Push>*>(this)->receiver_.get_awaitable(push)
```

<a id="sym-1626599"></a>

## boost::cobalt::detail::generator_base::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 607 · function

```
auto boost::cobalt::detail::generator_base::operator co_await()
```

AST · строки 607–610

```
609 Возвращает static_cast<generator<Yield, void>*>(this)->receiver_.get_awaitable()
```

<a id="sym-1626600"></a>

## boost::cobalt::detail::generator_with_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 620 · function

```
void boost::cobalt::detail::generator_with_awaitable::await_suspend(std::coroutine_handle<Promise> h)
```

AST с фрагментами · строки 620–625

```
622 Вызывает g.cancel()
623 Вызывает awaitable.emplace(g.operator co_await())
624 Возвращает awaitable->await_suspend(h)
```

<a id="sym-1626601"></a>

## boost::cobalt::detail::generator_with_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/generator.hpp, строка 627 · function

```
void boost::cobalt::detail::generator_with_awaitable::await_resume()
```

AST · строки 627–627

```
627 Пустое тело функции.
```

<a id="sym-1626602"></a>

## boost::cobalt::detail::completion_handler_noop_executor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 39 · function

```
void boost::cobalt::detail::completion_handler_noop_executor::execute(Fn && fn) const
```

AST · строки 39–58

```
42 Если (completed_immediately && ((*completed_immediately == completed_immediately_t::initiating) || (*completed_immediately == completed_immediately_t::maybe)))
48   Записывает в *completed_immediately значение completed_immediately_t::maybe
49   Вызывает fn()
51   Если (*completed_immediately != completed_immediately_t::yes)
52     Записывает в *completed_immediately значение completed_immediately_t::initiating
54 Иначе
56   Вызывает asio::post(exec, std::forward<Fn>(fn))
```

<a id="sym-1626603"></a>

## boost::cobalt::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 60 · function

```
bool boost::cobalt::detail::operator ==(const completion_handler_noop_executor &,const completion_handler_noop_executor &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-1626604"></a>

## boost::cobalt::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 65 · function

```
bool boost::cobalt::detail::operator !=(const completion_handler_noop_executor &,const completion_handler_noop_executor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-1626605"></a>

## boost::cobalt::detail::completion_handler_noop_executor::completion_handler_noop_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 70 · prototype

```
boost::cobalt::detail::completion_handler_noop_executor::completion_handler_noop_executor(const completion_handler_noop_executor & rhs)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626606"></a>

## boost::cobalt::detail::completion_handler_noop_executor::completion_handler_noop_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 71 · function

```
boost::cobalt::detail::completion_handler_noop_executor::completion_handler_noop_executor(cobalt::executor inner,completed_immediately_t * completed_immediately)
```

AST · строки 71–74

```
72 Инициализирует — : exec(std::move(inner)), completed_immediately(completed_immediately)
73 Пустое тело функции.
```

<a id="sym-1626607"></a>

## boost::cobalt::detail::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 80 · function

```
executor boost::cobalt::detail::get_executor(std::coroutine_handle<Promise> h)
```

AST · строки 80–88

```
82 Если (requires {h.promise().get_executor();})
84   Возвращает h.promise().get_executor()
86 Иначе
87   Возвращает this_thread::get_executor()
```

<a id="sym-1626608"></a>

## boost::cobalt::detail::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 91 · function

```
executor boost::cobalt::detail::get_executor(std::coroutine_handle<>)
```

Возвращает результат this_thread::get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает this_thread::get_executor()
```

<a id="sym-1626609"></a>

## boost::cobalt::detail::completion_handler_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 101 · function

```
cancellation_slot_type boost::cobalt::detail::completion_handler_base::get_cancellation_slot() const
```

AST · строки 101–104

```
103 Возвращает cancellation_slot
```

<a id="sym-1626610"></a>

## boost::cobalt::detail::completion_handler_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 108 · function

```
const executor_type & boost::cobalt::detail::completion_handler_base::get_executor() const
```

Границы Ctags · строки 108–111

```
110 Возвращает executor_
```

<a id="sym-1626611"></a>

## boost::cobalt::detail::completion_handler_base::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 116 · function

```
allocator_type boost::cobalt::detail::completion_handler_base::get_allocator() const
```

AST · строки 116–119

```
118 Возвращает allocator
```

<a id="sym-1626612"></a>

## boost::cobalt::detail::completion_handler_base::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 123 · function

```
allocator_type boost::cobalt::detail::completion_handler_base::get_allocator() const
```

AST · строки 123–126

```
125 Возвращает allocator
```

<a id="sym-1626613"></a>

## boost::cobalt::detail::completion_handler_base::get_immediate_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 130 · function

```
immediate_executor_type boost::cobalt::detail::completion_handler_base::get_immediate_executor() const
```

AST · строки 130–133

```
132 Возвращает {get_executor(), completed_immediately}
```

<a id="sym-1626614"></a>

## boost::cobalt::detail::completion_handler_base::completion_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 136 · function

```
boost::cobalt::detail::completion_handler_base::completion_handler_base(std::coroutine_handle<Promise> h,completed_immediately_t * completed_immediately=nullptr)
```

AST · строки 136–147

```
138 Инициализирует — : cancellation_slot(asio::get_associated_cancellation_slot(h.promise())), executor_(cobalt::detail::get_executor(h)), #if !defined(BOOST_COBALT_NO_PMR) allocator(asio::get_associated_allocator(h.promise(), this_thread::get_allocator())), #else allocator(detail::get_null_sbo_resource()), #endif completed_immediately(completed_immediately)
146 Пустое тело функции.
```

<a id="sym-1626615"></a>

## boost::cobalt::detail::completion_handler_base::completion_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 150 · function

```
boost::cobalt::detail::completion_handler_base::completion_handler_base(std::coroutine_handle<Promise> h,pmr::memory_resource * resource,completed_immediately_t * completed_immediately=nullptr)
```

AST · строки 150–158

```
153 Инициализирует — : cancellation_slot(asio::get_associated_cancellation_slot(h.promise())), executor_(cobalt::detail::get_executor(h)), allocator(resource), completed_immediately(completed_immediately)
157 Пустое тело функции.
```

<a id="sym-1626616"></a>

## boost::cobalt::detail::completion_handler_base::completion_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 161 · function

```
boost::cobalt::detail::completion_handler_base::completion_handler_base(std::coroutine_handle<Promise> h,detail::sbo_resource * resource,completed_immediately_t * completed_immediately=nullptr)
```

AST · строки 161–169

```
164 Инициализирует — : cancellation_slot(asio::get_associated_cancellation_slot(h.promise())), executor_(cobalt::detail::get_executor(h)), allocator(resource), completed_immediately(completed_immediately)
168 Пустое тело функции.
```

<a id="sym-1626617"></a>

## boost::cobalt::detail::assign_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 176 · function

```
void boost::cobalt::detail::assign_cancellation(std::coroutine_handle<void>,Handler &&)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1626618"></a>

## boost::cobalt::detail::assign_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 179 · function

```
void boost::cobalt::detail::assign_cancellation(std::coroutine_handle<Promise> h,Handler && func)
```

AST · строки 179–184

```
181 Если (requires {h.promise().get_cancellation_slot();})
182   Если (h.promise().get_cancellation_slot().is_connected())
183     Вызывает h.promise().get_cancellation_slot().assign(std::forward<Handler>(func))
```

<a id="sym-1626619"></a>

## boost::cobalt::handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 191 · function

```
void boost::cobalt::handler::operator ()(Args...args)
```

AST · строки 191–194

```
193 Вызывает result.emplace(static_cast<Args>(args)...)
```

<a id="sym-1626620"></a>

## boost::cobalt::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 195 · function

```
boost::cobalt::handler::handler(std::optional<std::tuple<Args...>> & result)
```

AST · строки 195–195

```
195 Инициализирует — : result(result)
195 Пустое тело функции.
```

<a id="sym-1626621"></a>

## boost::cobalt::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 201 · prototype

```
boost::cobalt::handler(std::optional<std::tuple<Args...>> & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626622"></a>

## boost::cobalt::completion_handler::completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 206 · prototype

```
boost::cobalt::completion_handler::completion_handler(completion_handler &&)
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626623"></a>

## boost::cobalt::completion_handler::completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 209 · function

```
boost::cobalt::completion_handler::completion_handler(std::coroutine_handle<Promise> h,std::optional<std::tuple<Args...>> & result,detail::completed_immediately_t * completed_immediately=nullptr,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 209–221

```
220 Пустое тело функции.
```

<a id="sym-1626624"></a>

## boost::cobalt::completion_handler::completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 225 · function

```
boost::cobalt::completion_handler::completion_handler(std::coroutine_handle<Promise> h,std::optional<std::tuple<Args...>> & result,pmr::memory_resource * resource,detail::completed_immediately_t * completed_immediately=nullptr,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 225–238

```
237 Пустое тело функции.
```

<a id="sym-1626625"></a>

## boost::cobalt::completion_handler::completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 241 · function

```
boost::cobalt::completion_handler::completion_handler(std::coroutine_handle<Promise> h,std::optional<std::tuple<Args...>> & result,detail::sbo_resource * resource,detail::completed_immediately_t * completed_immediately=nullptr)
```

AST · строки 241–248

```
245 Инициализирует — : completion_handler_base(h, resource, completed_immediately), self(h.address()), result(result)
247 Пустое тело функции.
```

<a id="sym-1626626"></a>

## boost::cobalt::completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 252 · function

```
void boost::cobalt::completion_handler::operator ()(Args...args)
```

AST · строки 252–268

```
254 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
255   Вызывает BOOST_ASIO_HANDLER_LOCATION((loc_.file_name(), loc_.line(), loc_.function_name()))
257 Вызывает result.emplace(std::move(args)...)
258 Вызывает BOOST_ASSERT(this->self != nullptr)
259 Объявляет — auto p = this->self.release();
260 Если (completed_immediately != nullptr && *completed_immediately == detail::completed_immediately_t::maybe)
263   Записывает в *completed_immediately значение detail::completed_immediately_t::yes
264   Завершает вызов без значения
267 Вызывает std::move(p)()
```

<a id="sym-1626627"></a>

## boost::cobalt::completion_handler::~completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/handler.hpp, строка 271 · function

```
boost::cobalt::completion_handler::~completion_handler()
```

AST · строки 271–277

```
273 Если (self && completed_immediately && *completed_immediately == detail::completed_immediately_t::initiating && std::uncaught_exceptions() > 0)
276   Вызывает self.release()
```

<a id="sym-1626628"></a>

## boost::cobalt::detail::join_variadic_impl::join_variadic_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 42 · function

```
boost::cobalt::detail::join_variadic_impl::join_variadic_impl(Args &&...args)
```

AST · строки 42–45

```
43 Инициализирует — : args{std::forward<Args>(args)...}
44 Пустое тело функции.
```

<a id="sym-1626629"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 54 · function

```
boost::cobalt::detail::join_variadic_impl::awaitable::awaitable(std::tuple<Args...> & args,std::index_sequence<Idx...>)
```

AST · строки 54–57

```
54 Инициализирует — : aws(awaitable_type_getter<Args>(std::get<Idx>(args))...)
56 Пустое тело функции.
```

<a id="sym-1626630"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::make_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 62 · function

```
auto boost::cobalt::detail::join_variadic_impl::awaitable::make_null()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–62

```
62 Возвращает nullptr
```

<a id="sym-1626631"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::cancel_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 76 · function

```
void boost::cobalt::detail::join_variadic_impl::awaitable::cancel_step()
```

AST · строки 76–81

```
78 Объявляет — auto &r = cancel[Idx];
79 Если (r)
80   Вызывает std::exchange(r, nullptr)->emit(asio::cancellation_type::all)
```

<a id="sym-1626632"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::cancel_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 83 · function

```
void boost::cobalt::detail::join_variadic_impl::awaitable::cancel_all()
```

AST · строки 83–90

```
85 Вызывает mp11::mp_for_each<mp11::mp_iota_c<sizeof...(Args)>> ([&](auto idx) { cancel_step<idx>(); })
```

<a id="sym-1626633"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::cancel_all::__anon8cea79560102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 87 · function

```
boost::cobalt::detail::join_variadic_impl::awaitable::cancel_all::__anon8cea79560102(auto idx)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [&]
88 Вызывает cancel_step<idx>()
```

<a id="sym-1626634"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 95 · function

```
void boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await_step()
```

AST · строки 95–105

```
97 Операция — using type = std::tuple_element_t<Idx, tuple_type>;
98 Операция — using t = std::conditional_t<std::is_reference_v<std::tuple_element_t<Idx, std::tuple<Args...>>>, type &, type &&>;
102 Если (interruptible<t>)
103   Если (this->cancel[Idx] != nullptr)
104     Вызывает static_cast<t>(std::get<Idx>(aws)).interrupt_await()
```

<a id="sym-1626635"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 107 · function

```
void boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await()
```

AST · строки 107–114

```
109 Вызывает mp11::mp_for_each<mp11::mp_iota_c<sizeof...(Args)>> ([&](auto idx) { interrupt_await_step<idx>(); })
```

<a id="sym-1626636"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await::__anon8cea79560202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 111 · function

```
boost::cobalt::detail::join_variadic_impl::awaitable::interrupt_await::__anon8cea79560202(auto idx)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&]
112 Вызывает interrupt_await_step<idx>()
```

<a id="sym-1626637"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 118 · function

```
detail::fork boost::cobalt::detail::join_variadic_impl::awaitable::await_impl(awaitable & this_)
```

AST · строки 118–153

```
121 Объявляет — auto & aw = std::get<Idx>(this_.aws);
123 Объявляет — auto rd = aw.await_ready();
124 Если (!rd)
126   Записывает в this_.cancel[Idx] значение &this_.cancel_[Idx]
127   Операция — co_await this_.cancel[Idx]->slot()
129   Операция — co_await detail::fork::wired_up
132   Если (std::is_void_v<decltype(aw.await_resume())>)
134     Операция — co_await aw
135     Если (!all_void)
136       Вызывает std::get<Idx>(this_.result).emplace()
138   Иначе
139     Вызывает std::get<Idx>(this_.result).emplace(co_await aw)
141 Иначе
143   Если (std::is_void_v<decltype(aw.await_resume())>)
145     Вызывает aw.await_resume()
146     Если (!all_void)
147       Вызывает std::get<Idx>(this_.result).emplace()
149   Иначе
150     Вызывает std::get<Idx>(this_.result).emplace(aw.await_resume())
```

<a id="sym-1626638"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 154 · function

```
boost::cobalt::detail::join_variadic_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 154–159

```
156 Если (!this_.error)
157   Записывает в this_.error значение std::current_exception()
158 Вызывает this_.cancel_all()
```

<a id="sym-1626639"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 172 · function

```
bool boost::cobalt::detail::join_variadic_impl::awaitable::await_ready()
```

AST · строки 172–182

```
174 Цикл с условием — while (last_index < tuple_size)
176   Записывает в last_forked значение impls[last_index++](*this)
177   Если (!last_forked.done())
178     Возвращает false
180 Вызывает last_forked.release()
181 Возвращает true
```

<a id="sym-1626640"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 185 · function

```
auto boost::cobalt::detail::join_variadic_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 185–218

```
192 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
193   Записывает в this->loc значение loc
195 Записывает в this->exec значение detail::get_executor(h)
196 Вызывает last_forked.release().resume()
197 Цикл с условием — while (last_index < tuple_size)
198   Вызывает impls[last_index++](*this).release()
200 Если (error)
201   Вызывает cancel_all()
203 Если (!this->outstanding_work())
204   Возвращает false
207 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto cs : cancel) if (cs) cs->emit(ct); })
216 Вызывает this->coro.reset(h.address())
217 Возвращает true
```

<a id="sym-1626641"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_suspend::__anon8cea79560302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 210 · function

```
boost::cobalt::detail::join_variadic_impl::awaitable::await_suspend::__anon8cea79560302(asio::cancellation_type ct)
```

Лямбда AST · строки 210–214

```
209 Захват лямбды — [&]
211 Перебор — for (auto cs : cancel)
212   Если (cs)
213     Вызывает cs->emit(ct)
```

<a id="sym-1626642"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 223 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::join_variadic_impl::awaitable::await_resume()
```

AST · строки 223–235

```
225 Если (error)
226   Вызывает std::rethrow_exception(error)
227 Если (!all_void)
228   Возвращает mp11::tuple_transform( []<typename T>(std::optional<T> & var) -> T { BOOST_ASSERT(var.has_value()); return std::move(*var); }, result)
```

<a id="sym-1626643"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 237 · function

```
auto boost::cobalt::detail::join_variadic_impl::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 237–256

```
239 Операция — using t = decltype(await_resume());
240 Если (!all_void)
242   Если (error)
243     Возвращает std::make_tuple(error, t{})
244   Иначе
245     Возвращает std::make_tuple(std::current_exception(), mp11::tuple_transform( []<typename T>(std::optional<T> & var) -> T { BOOST_ASSERT(var.has_value()); return std::move(*var); }, result))
254 Иначе
255   Возвращает std::make_tuple(error)
```

<a id="sym-1626644"></a>

## boost::cobalt::detail::join_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 258 · function

```
auto boost::cobalt::detail::join_variadic_impl::awaitable::await_resume(const as_result_tag &)
```

AST · строки 258–275

```
260 Операция — using t = decltype(await_resume());
261 Операция — using rt = system::result<t, std::exception_ptr>;
262 Если (error)
263   Возвращает rt(system::in_place_error, error)
265 Если (!all_void)
266   Возвращает mp11::tuple_transform( []<typename T>(std::optional<T> & var) -> rt { BOOST_ASSERT(var.has_value()); return std::move(*var); }, result)
273 Иначе
274   Возвращает rt{system::in_place_value}
```

<a id="sym-1626645"></a>

## boost::cobalt::detail::join_variadic_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 277 · function

```
awaitable boost::cobalt::detail::join_variadic_impl::operator co_await()
```

AST · строки 277–280

```
279 Возвращает awaitable(args, std::make_index_sequence<sizeof...(Args)>{})
```

<a id="sym-1626646"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::dummy::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 298 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::dummy::dummy(Args &&...)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1626647"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 339 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::awaitable(Range & aws_,std::false_type)
```

AST · строки 339–359

```
340 Инициализирует — : fork::shared_state((512 + sizeof(co_awaitable_type<type>) + result_size) * std::size(aws_)) , aws{alloc} , ready{std::size(aws_), alloc} , cancel_{std::size(aws_), alloc} , cancel{std::size(aws_), alloc}
346 Вызывает aws.reserve(std::size(aws_))
347 Перебор — for (auto && a : aws_)
349   Операция — using a_0 = std::decay_t<decltype(a)>;
350   Операция — using a_t = std::conditional_t< std::is_lvalue_reference_v<Range>, a_0 &, a_0 &&>;
352   Вызывает aws.emplace_back(awaitable_type_getter<a_t>(static_cast<a_t>(a)))
355 Вызывает std::transform(std::begin(this->aws), std::end(this->aws), std::begin(ready), [](auto & aw) {return aw.await_ready();})
```

<a id="sym-1626648"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::awaitable::__anon8cea79560402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 358 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::awaitable::__anon8cea79560402(auto & aw)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Возвращает aw.await_ready()
```

<a id="sym-1626649"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 360 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::awaitable(Range & aws,std::true_type)
```

AST · строки 360–365

```
361 Инициализирует — : fork::shared_state((512 + sizeof(co_awaitable_type<type>) + result_size) * std::size(aws)) , aws(aws)
364 Вызывает std::transform(std::begin(aws), std::end(aws), std::begin(ready), [](auto & aw) {return aw.await_ready();})
```

<a id="sym-1626650"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::awaitable::__anon8cea79560502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 364 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::awaitable::__anon8cea79560502(auto & aw)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — []
364 Возвращает aw.await_ready()
```

<a id="sym-1626651"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 367 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::awaitable(Range & aws)
```

AST · строки 367–370

```
368 Инициализирует — : awaitable(aws, std::bool_constant<awaitable_type<type>>{})
369 Пустое тело функции.
```

<a id="sym-1626652"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::cancel_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 374 · function

```
void boost::cobalt::detail::join_ranged_impl::awaitable::cancel_all()
```

AST · строки 374–379

```
376 Перебор — for (auto & r : cancel)
377   Если (r)
378     Вызывает std::exchange(r, nullptr)->emit(asio::cancellation_type::all)
```

<a id="sym-1626653"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 381 · function

```
void boost::cobalt::detail::join_ranged_impl::awaitable::interrupt_await()
```

AST · строки 381–394

```
383 Операция — using t = std::conditional_t<std::is_reference_v<Range>, co_awaitable_type<type> &, co_awaitable_type<type> &&>;
387 Если (interruptible<t>)
389   Объявляет — std::size_t idx = 0u;
390   Перебор — for (auto & aw : aws)
391     Если (cancel[idx])
392       Вызывает static_cast<t>(aw).interrupt_await()
```

<a id="sym-1626654"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 397 · function

```
detail::fork boost::cobalt::detail::join_ranged_impl::awaitable::await_impl(awaitable & this_,std::size_t idx)
```

AST · строки 397–419

```
400 Объявляет — auto & aw = *std::next(std::begin(this_.aws), idx);
401 Объявляет — auto rd = aw.await_ready();
402 Если (!rd)
404   Записывает в this_.cancel[idx] значение &this_.cancel_[idx]
405   Операция — co_await this_.cancel[idx]->slot()
406   Операция — co_await detail::fork::wired_up
407   Если (std::is_void_v<decltype(aw.await_resume())>)
408     Операция — co_await aw
409   Иначе
410     Вызывает this_.result[idx].emplace(co_await aw)
412 Иначе
414   Если (std::is_void_v<decltype(aw.await_resume())>)
415     Вызывает aw.await_resume()
416   Иначе
417     Вызывает this_.result[idx].emplace(aw.await_resume())
```

<a id="sym-1626655"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 420 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 420–425

```
422 Если (!this_.error)
423   Записывает в this_.error значение std::current_exception()
424 Вызывает this_.cancel_all()
```

<a id="sym-1626656"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 431 · function

```
bool boost::cobalt::detail::join_ranged_impl::awaitable::await_ready()
```

AST · строки 431–441

```
433 Цикл с условием — while (last_index < cancel.size())
435   Записывает в last_forked значение await_impl(*this, last_index++)
436   Если (!last_forked.done())
437     Возвращает false
439 Вызывает last_forked.release()
440 Возвращает true
```

<a id="sym-1626657"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 445 · function

```
auto boost::cobalt::detail::join_ranged_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 445–480

```
452 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
453   Записывает в this->loc значение loc
455 Записывает в exec значение detail::get_executor(h)
457 Вызывает last_forked.release().resume()
458 Цикл с условием — while (last_index < cancel.size())
459   Вызывает await_impl(*this, last_index++).release()
461 Если (error)
462   Вызывает cancel_all()
464 Если (!this->outstanding_work())
465   Возвращает false
468 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto cs : cancel) if (cs) cs->emit(ct); })
478 Вызывает this->coro.reset(h.address())
479 Возвращает true
```

<a id="sym-1626658"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_suspend::__anon8cea79560602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 471 · function

```
boost::cobalt::detail::join_ranged_impl::awaitable::await_suspend::__anon8cea79560602(asio::cancellation_type ct)
```

Лямбда AST · строки 471–475

```
470 Захват лямбды — [&]
472 Перебор — for (auto cs : cancel)
473   Если (cs)
474     Вызывает cs->emit(ct)
```

<a id="sym-1626659"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 482 · function

```
auto boost::cobalt::detail::join_ranged_impl::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 482–499

```
484 Ветка препроцессора — #if defined(BOOST_COBALT_NO_PMR)
485   Объявляет — std::vector<result_type> rr;
486   Ветка препроцессора — #else
487     Объявляет — pmr::vector<result_type> rr{this_thread::get_allocator()};
490 Если (error)
491   Возвращает std::make_tuple(error, rr)
492 Если (!std::is_void_v<result_type>)
494   Вызывает rr.reserve(result.size())
495   Перебор — for (auto & t : result)
496     Вызывает rr.push_back(*std::move(t))
497   Возвращает std::make_tuple(std::exception_ptr(), std::move(rr))
```

<a id="sym-1626660"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 501 · function

```
auto boost::cobalt::detail::join_ranged_impl::awaitable::await_resume(const as_result_tag &)
```

AST · строки 501–518

```
503 Ветка препроцессора — #if defined(BOOST_COBALT_NO_PMR)
504   Объявляет — std::vector<result_type> rr;
505   Ветка препроцессора — #else
506     Объявляет — pmr::vector<result_type> rr{this_thread::get_allocator()};
509 Если (error)
510   Возвращает system::result<decltype(rr), std::exception_ptr>(error)
511 Если (!std::is_void_v<result_type>)
513   Вызывает rr.reserve(result.size())
514   Перебор — for (auto & t : result)
515     Вызывает rr.push_back(*std::move(t))
516   Возвращает system::result<decltype(rr), std::exception_ptr>(std::move(rr))
```

<a id="sym-1626661"></a>

## boost::cobalt::detail::join_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 523 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::join_ranged_impl::awaitable::await_resume()
```

AST · строки 523–539

```
525 Если (error)
526   Вызывает std::rethrow_exception(error)
527 Если (!std::is_void_v<result_type>)
529   Ветка препроцессора — #if defined(BOOST_COBALT_NO_PMR)
530     Объявляет — std::vector<result_type> rr;
531     Ветка препроцессора — #else
532       Объявляет — pmr::vector<result_type> rr{this_thread::get_allocator()};
534   Вызывает rr.reserve(result.size())
535   Перебор — for (auto & t : result)
536     Вызывает rr.push_back(*std::move(t))
537   Возвращает rr
```

<a id="sym-1626662"></a>

## boost::cobalt::detail::join_ranged_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/join.hpp, строка 541 · function

```
awaitable boost::cobalt::detail::join_ranged_impl::operator co_await()
```

AST · строки 541–541

```
541 Возвращает awaitable{aws}
```

<a id="sym-1626663"></a>

## boost::cobalt::detail::main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 31 · prototype

```
int boost::cobalt::detail::main(int argc,char * argv[])
```

[Разбор связанной реализации](symbols-1627.md#sym-1626674)

<a id="sym-1626664"></a>

## boost::cobalt::detail::main_promise::main_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 47 · function

```
boost::cobalt::detail::main_promise::main_promise(int,char **)
```

AST · строки 47–51

```
47 Инициализирует — : promise_cancellation_base<asio::cancellation_slot, asio::enable_total_cancellation>( signal_helper::signal.slot(), asio::enable_total_cancellation())
50 Объявляет — [[maybe_unused]] volatile auto p = &detail::main;
```

<a id="sym-1626665"></a>

## boost::cobalt::detail::main_promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 57 · function

```
void * boost::cobalt::detail::main_promise::operator new(const std::size_t size)
```

Возвращает результат my_resource->allocate с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает my_resource->allocate(size)
```

<a id="sym-1626666"></a>

## boost::cobalt::detail::main_promise::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 62 · function

```
void boost::cobalt::detail::main_promise::operator delete(void * raw,const std::size_t size)
```

Возвращает результат my_resource->deallocate с аргументами raw, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает my_resource->deallocate(raw, size)
```

<a id="sym-1626667"></a>

## boost::cobalt::detail::main_promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 67 · function

```
void * boost::cobalt::detail::main_promise::operator new(const std::size_t size)
```

AST · строки 67–74

```
70 Объявляет — constexpr auto sz = (std::max)(alignof(std::max_align_t), sizeof(std::size_t));
71 Объявляет — auto data = my_resource->allocate(size + sz);
73 Возвращает static_cast<char*>(data) + sz
```

<a id="sym-1626668"></a>

## boost::cobalt::detail::main_promise::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 76 · function

```
void boost::cobalt::detail::main_promise::operator delete(void * data)
```

AST · строки 76–82

```
78 Объявляет — constexpr auto sz = (std::max)(alignof(std::max_align_t), sizeof(std::size_t));
79 Объявляет — const auto size = *reinterpret_cast<std::size_t*>(static_cast<char*>(data) - sz);
81 Возвращает my_resource->deallocate(data, size)
```

<a id="sym-1626669"></a>

## boost::cobalt::detail::main_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 88 · function

```
std::suspend_always boost::cobalt::detail::main_promise::initial_suspend()
```

AST · строки 88–88

```
88 Возвращает {}
```

<a id="sym-1626670"></a>

## boost::cobalt::detail::main_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 91 · prototype

```
BOOST_COBALT_DECL auto boost::cobalt::detail::main_promise::final_suspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626671"></a>

## boost::cobalt::detail::main_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 94 · function

```
void boost::cobalt::detail::main_promise::unhandled_exception()
```

AST · строки 94–94

```
94 Выбрасывает исключение — throw ;
```

<a id="sym-1626672"></a>

## boost::cobalt::detail::main_promise::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 96 · function

```
void boost::cobalt::detail::main_promise::return_value(int res=0)
```

AST · строки 96–100

```
98 Если (result)
99   Записывает в *result значение res
```

<a id="sym-1626673"></a>

## boost::cobalt::detail::main_promise::run_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 104 · prototype

```
BOOST_COBALT_DECL int boost::cobalt::detail::main_promise::run_main(::boost::cobalt::main mn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626674"></a>

## boost::cobalt::detail::main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 106 · function

```
int boost::cobalt::detail::main(int argc,char * argv[])
```

AST · строки 106–124

```
108 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
109   Объявляет — pmr::unsynchronized_pool_resource root_resource;
110   Операция — struct reset_res { void operator()(pmr::memory_resource * res) { this_thread::set_default_resource(res); } }
117   Объявляет — std::unique_ptr<pmr::memory_resource, reset_res> pr{ boost::cobalt::this_thread::set_default_resource(&root_resource)};
119   Объявляет — char buffer[8096];
120   Объявляет — pmr::monotonic_buffer_resource main_res{buffer, 8096, &root_resource};
121   Записывает в my_resource значение &main_res
123 Возвращает run_main(co_main(argc, argv))
```

<a id="sym-1626675"></a>

## boost::cobalt::detail::main_promise::main::reset_res::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 112 · function

```
void boost::cobalt::detail::main_promise::main::reset_res::operator ()(pmr::memory_resource * res)
```

Передаёт управление this_thread::set_default_resource с аргументами res. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает this_thread::set_default_resource(res)
```

<a id="sym-1626676"></a>

## boost::cobalt::detail::main_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 127 · function

```
const executor_type & boost::cobalt::detail::main_promise::get_executor() const
```

Границы Ctags · строки 127–127

```
127 Возвращает *exec_
```

<a id="sym-1626677"></a>

## boost::cobalt::detail::main_promise::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 134 · function

```
allocator_type boost::cobalt::detail::main_promise::get_allocator() const
```

Возвращает результат allocator_type с аргументами &resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает allocator_type(&resource)
```

<a id="sym-1626678"></a>

## boost::cobalt::detail::main_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/main.hpp, строка 149 · function

```
::boost::cobalt::main boost::cobalt::detail::main_promise::get_return_object()
```

AST · строки 149–152

```
151 Возвращает ::boost::cobalt::main{this}
```

<a id="sym-1626679"></a>

## boost::cobalt::detail::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 38 · function

```
boost::cobalt::detail::monotonic_resource::monotonic_resource(void * buffer,std::size_t size)
```

AST · строки 38–39

```
39 Инициализирует — : buffer_{buffer, size, size, std::align_val_t{0u}, nullptr}
39 Пустое тело функции.
```

<a id="sym-1626680"></a>

## boost::cobalt::detail::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 41 · function

```
boost::cobalt::detail::monotonic_resource::monotonic_resource(std::size_t chunk_size=1024)
```

AST · строки 41–42

```
42 Инициализирует — : buffer_{nullptr, 0u, 0u, std::align_val_t{0u}, nullptr}, chunk_size_(chunk_size)
42 Пустое тело функции.
```

<a id="sym-1626681"></a>

## boost::cobalt::detail::monotonic_resource::monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 45 · prototype

```
boost::cobalt::detail::monotonic_resource::monotonic_resource(monotonic_resource && lhs)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1626682"></a>

## boost::cobalt::detail::monotonic_resource::~monotonic_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 46 · function

```
boost::cobalt::detail::monotonic_resource::~monotonic_resource()
```

AST · строки 46–50

```
48 Если (head_ != &buffer_)
49   Вызывает release()
```

<a id="sym-1626683"></a>

## boost::cobalt::detail::monotonic_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 51 · function

```
void boost::cobalt::detail::monotonic_resource::release()
```

AST с фрагментами · строки 51–68

```
53 Записывает в head_ значение &buffer_
54 Объявляет — auto nx = buffer_.next;
55 Записывает в head_->next значение nullptr
56 Записывает в head_->avail значение head_->size
57 Цикл с условием — while (nx != nullptr)
59   Объявляет — auto p = nx;
60   Записывает в nx значение nx->next
61   Ветка препроцессора — #if defined(__cpp_sized_deallocation)
62     Объявляет — const auto size = sizeof(block_) + p->size;
63     Фрагмент с неоднозначным синтаксисом — operator delete(p->p, size, p->aligned)
63     Операция — ;
64     Ветка препроцессора — #else
65       Фрагмент с неоднозначным синтаксисом — operator delete(p->p, p->aligned)
65       Операция — ;
```

<a id="sym-1626684"></a>

## boost::cobalt::detail::monotonic_resource::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 70 · function

```
void * boost::cobalt::detail::monotonic_resource::allocate(std::size_t size,std::align_val_t align_=std::align_val_t (alignof (std::max_align_t)))
```

AST · строки 70–103

```
72 Объявляет — const auto align = (std::max)(static_cast<std::size_t>(align_), alignof(block_));
75 Объявляет — const auto align_offset = size % align ;
77 Объявляет — const auto padding = align - align_offset;
78 Объявляет — const auto needed_size = size + padding;
79 Если (needed_size <= head_->avail)
81   Объявляет — const auto offset = head_->size - head_->avail;
82   Объявляет — auto pp = static_cast<char*>(head_->p) + offset + padding;
83   Обновляет head_->avail операцией -= с needed_size
84   Возвращает pp
89 Объявляет — const auto mem_size = (std::max)(chunk_size_, size);
91 Объявляет — const auto offset = (mem_size % alignof(block_));
92 Объявляет — const auto padding = offset == 0 ? 0u : (alignof(block_) - offset);
94 Объявляет — const auto raw_size = mem_size + padding;
95 Объявляет — const auto alloc_size = raw_size + sizeof(block_);
97 Объявляет — const auto aligned = std::align_val_t(align);
98 Объявляет — const auto mem = ::operator new(alloc_size, aligned);
99 Объявляет — const auto block_location = static_cast<char*>(mem) + mem_size + offset;
100 Записывает в head_ значение head_->next = new (block_location) block_{mem, raw_size - size, raw_size, aligned, nullptr}
102 Возвращает mem
```

<a id="sym-1626685"></a>

## boost::cobalt::detail::monotonic_allocator::monotonic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 111 · function

```
boost::cobalt::detail::monotonic_allocator::monotonic_allocator(monotonic_allocator<U> alloc)
```

AST · строки 111–114

```
111 Инициализирует — : resource_(alloc.resource_)
112 Пустое тело функции.
```

<a id="sym-1626686"></a>

## boost::cobalt::detail::monotonic_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 120 · function

```
T * boost::cobalt::detail::monotonic_allocator::allocate(std::size_t n)
```

AST · строки 120–129

```
122 Если (resource_)
123   Возвращает static_cast<T*>( resource_->allocate( sizeof(T) * n, std::align_val_t(alignof(T))))
127 Иначе
128   Возвращает std::allocator<T>().allocate(n)
```

<a id="sym-1626687"></a>

## boost::cobalt::detail::monotonic_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 131 · function

```
void boost::cobalt::detail::monotonic_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 131–135

```
133 Если (!resource_)
134   Вызывает std::allocator<T>().deallocate(p, n)
```

<a id="sym-1626688"></a>

## boost::cobalt::detail::monotonic_allocator::monotonic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/monotonic_resource.hpp, строка 136 · function

```
boost::cobalt::detail::monotonic_allocator::monotonic_allocator(monotonic_resource * resource=nullptr)
```

AST · строки 136–136

```
136 Инициализирует — : resource_(resource)
136 Пустое тело функции.
```

<a id="sym-1626689"></a>

## boost::cobalt::detail::promise_value_holder::get_result_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 48 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::promise_value_holder::get_result_value()
```

AST · строки 48–53

```
50 Записывает в result_taken значение true
51 Вызывает BOOST_ASSERT(result)
52 Возвращает {system::in_place_value, std::move(*result)}
```

<a id="sym-1626690"></a>

## boost::cobalt::detail::promise_value_holder::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 55 · function

```
void boost::cobalt::detail::promise_value_holder::return_value(T && ret)
```

AST · строки 55–59

```
57 Вызывает result.emplace(std::move(ret))
58 Вызывает static_cast<promise_receiver<T>*>(this)->set_done()
```

<a id="sym-1626691"></a>

## boost::cobalt::detail::promise_value_holder::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 61 · function

```
void boost::cobalt::detail::promise_value_holder::return_value(const T & ret)
```

AST · строки 61–65

```
63 Вызывает result.emplace(ret)
64 Вызывает static_cast<promise_receiver<T>*>(this)->set_done()
```

<a id="sym-1626692"></a>

## boost::cobalt::detail::promise_value_holder::promise_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 66 · prototype

```
boost::cobalt::detail::promise_value_holder::promise_value_holder()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626693"></a>

## boost::cobalt::detail::promise_value_holder::promise_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 67 · function

```
boost::cobalt::detail::promise_value_holder::promise_value_holder(noop<T> value)
```

AST · строки 67–67

```
67 Инициализирует — : result(std::move(value.value))
67 Пустое тело функции.
```

<a id="sym-1626694"></a>

## boost::cobalt::detail::promise_value_holder::get_result_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 75 · function

```
system::result<void,std::exception_ptr> boost::cobalt::detail::promise_value_holder::get_result_value()
```

AST · строки 75–79

```
77 Записывает в result_taken значение true
78 Возвращает {system::in_place_value}
```

<a id="sym-1626695"></a>

## boost::cobalt::detail::promise_value_holder::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 81 · prototype

```
void boost::cobalt::detail::promise_value_holder::return_void()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626718)

<a id="sym-1626696"></a>

## boost::cobalt::detail::promise_value_holder::promise_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 83 · prototype

```
boost::cobalt::detail::promise_value_holder::promise_value_holder()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626697"></a>

## boost::cobalt::detail::promise_value_holder::promise_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 84 · function

```
boost::cobalt::detail::promise_value_holder::promise_value_holder(noop<void>)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1626698"></a>

## boost::cobalt::detail::promise_receiver::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 93 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::promise_receiver::get_result()
```

AST · строки 93–103

```
95 Если (exception && !done)
96   Возвращает {system::in_place_error, std::exchange(exception, nullptr)}
97 Иначе
97   Если (exception)
99     Записывает в this->result_taken значение true
100     Возвращает {system::in_place_error, exception}
102 Возвращает this->get_result_value()
```

<a id="sym-1626699"></a>

## boost::cobalt::detail::promise_receiver::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 104 · function

```
void boost::cobalt::detail::promise_receiver::unhandled_exception()
```

AST · строки 104–108

```
106 Записывает в exception значение std::current_exception()
107 Вызывает set_done()
```

<a id="sym-1626700"></a>

## boost::cobalt::detail::promise_receiver::set_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 113 · function

```
void boost::cobalt::detail::promise_receiver::set_done()
```

Выполняет присваивание done из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в done значение true
```

<a id="sym-1626701"></a>

## boost::cobalt::detail::promise_receiver::promise_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 118 · prototype

```
boost::cobalt::detail::promise_receiver::promise_receiver()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626702"></a>

## boost::cobalt::detail::promise_receiver::promise_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 119 · function

```
boost::cobalt::detail::promise_receiver::promise_receiver(noop<T> value)
```

AST · строки 119–119

```
119 Инициализирует — : promise_value_holder<T>(std::move(value)), done(true)
119 Пустое тело функции.
```

<a id="sym-1626703"></a>

## boost::cobalt::detail::promise_receiver::promise_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 120 · function

```
boost::cobalt::detail::promise_receiver::promise_receiver(promise_receiver && lhs)
```

AST · строки 120–132

```
121 Инициализирует — : promise_value_holder<T>(std::move(lhs)), exception(std::move(lhs.exception)), done(lhs.done), awaited_from(std::move(lhs.awaited_from)), reference(lhs.reference), cancel_signal(lhs.cancel_signal)
125 Если (!done && !exception)
127   Записывает в *reference значение this
128   Записывает в lhs.exception значение moved_from_exception()
131 Записывает в lhs.done значение true
```

<a id="sym-1626704"></a>

## boost::cobalt::detail::promise_receiver::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 134 · function

```
promise_receiver & boost::cobalt::detail::promise_receiver::operator =(promise_receiver && lhs)
```

Границы Ctags · строки 134–155

```
136 Если (*reference == this)
138   Записывает в *reference значение nullptr
141 Вызывает promise_value_holder<T>::operator=(std::move(lhs))
142 Записывает в exception значение std::move(lhs.exception)
143 Записывает в done значение std::move(lhs.done)
144 Записывает в awaited_from значение std::move(lhs.awaited_from)
145 Записывает в reference значение std::move(lhs.reference)
146 Записывает в cancel_signal значение std::move(lhs.cancel_signal)
148 Если (!done && !exception)
150   Записывает в *reference значение this
151   Записывает в lhs.exception значение moved_from_exception()
154 Возвращает *this
```

<a id="sym-1626705"></a>

## boost::cobalt::detail::promise_receiver::~promise_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 158 · function

```
boost::cobalt::detail::promise_receiver::~promise_receiver()
```

AST · строки 158–162

```
160 Если (!done && *reference == this)
161   Записывает в *reference значение nullptr
```

<a id="sym-1626706"></a>

## boost::cobalt::detail::promise_receiver::promise_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 164 · function

```
boost::cobalt::detail::promise_receiver::promise_receiver(promise_receiver * & reference,asio::cancellation_signal & cancel_signal)
```

AST · строки 164–168

```
165 Инициализирует — : reference(&reference), cancel_signal(&cancel_signal)
167 Записывает в reference значение this
```

<a id="sym-1626707"></a>

## boost::cobalt::detail::promise_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 176 · function

```
boost::cobalt::detail::promise_receiver::awaitable::awaitable(promise_receiver * self)
```

AST · строки 176–178

```
176 Инициализирует — : self(self)
177 Пустое тело функции.
```

<a id="sym-1626708"></a>

## boost::cobalt::detail::promise_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 180 · function

```
boost::cobalt::detail::promise_receiver::awaitable::awaitable(awaitable && aw)
```

AST · строки 180–182

```
180 Инициализирует — : self(aw.self)
181 Пустое тело функции.
```

<a id="sym-1626709"></a>

## boost::cobalt::detail::promise_receiver::awaitable::~awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 184 · function

```
boost::cobalt::detail::promise_receiver::awaitable::~awaitable()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-1626710"></a>

## boost::cobalt::detail::promise_receiver::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 187 · function

```
bool boost::cobalt::detail::promise_receiver::awaitable::await_ready() const
```

AST · строки 187–187

```
187 Возвращает self->done
```

<a id="sym-1626711"></a>

## boost::cobalt::detail::promise_receiver::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 190 · function

```
bool boost::cobalt::detail::promise_receiver::awaitable::await_suspend(std::coroutine_handle<Promise> h)
```

AST · строки 190–210

```
192 Если (self->done)
193   Возвращает false
195 Если (ex)
196   Возвращает false
198 Если (self->awaited_from != nullptr)
200   Записывает в ex значение already_awaited()
201   Возвращает false
204 Если (requires (Promise p) {p.get_cancellation_slot();})
205   Если ((cl = h.promise().get_cancellation_slot()).is_connected())
206     Вызывает cl.emplace<forward_cancellation>(*self->cancel_signal)
208 Вызывает self->awaited_from.reset(h.address())
209 Возвращает true
```

<a id="sym-1626712"></a>

## boost::cobalt::detail::promise_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 212 · function

```
T boost::cobalt::detail::promise_receiver::awaitable::await_resume(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 212–219

```
214 Если (cl.is_connected())
215   Вызывает cl.clear()
216 Если (ex)
217   Вызывает std::rethrow_exception(ex)
218 Возвращает self->get_result().value(loc)
```

<a id="sym-1626713"></a>

## boost::cobalt::detail::promise_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 221 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::promise_receiver::awaitable::await_resume(const as_result_tag &)
```

AST · строки 221–228

```
223 Если (cl.is_connected())
224   Вызывает cl.clear()
225 Если (ex)
226   Возвращает {system::in_place_error, std::move(ex)}
227 Возвращает self->get_result()
```

<a id="sym-1626714"></a>

## boost::cobalt::detail::promise_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 230 · function

```
auto boost::cobalt::detail::promise_receiver::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 230–251

```
232 Если (cl.is_connected())
233   Вызывает cl.clear()
235 Если (std::is_void_v<T>)
237   Если (ex)
238     Возвращает std::move(ex)
239   Возвращает self->get_result().error()
241 Иначе
243   Если (ex)
244     Возвращает std::make_tuple(std::move(ex), T{})
245   Объявляет — auto res = self->get_result();
246   Если (res.has_error())
247     Возвращает std::make_tuple(res.error(), T{})
248   Иначе
249     Возвращает std::make_tuple(std::exception_ptr(), std::move(*res))
```

<a id="sym-1626715"></a>

## boost::cobalt::detail::promise_receiver::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 252 · function

```
void boost::cobalt::detail::promise_receiver::awaitable::interrupt_await()
```

AST · строки 252–259

```
254 Если (!self)
255   Завершает вызов без значения
256 Записывает в ex значение detached_exception()
257 Если (self->awaited_from)
258   Вызывает self->awaited_from.release().resume()
```

<a id="sym-1626716"></a>

## boost::cobalt::detail::promise_receiver::get_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 265 · function

```
awaitable boost::cobalt::detail::promise_receiver::get_awaitable()
```

AST · строки 265–265

```
265 Возвращает awaitable{this}
```

<a id="sym-1626717"></a>

## boost::cobalt::detail::promise_receiver::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 268 · function

```
void boost::cobalt::detail::promise_receiver::interrupt_await()
```

AST · строки 268–272

```
270 Записывает в exception значение detached_exception()
271 Вызывает awaited_from.release().resume()
```

<a id="sym-1626718"></a>

## boost::cobalt::detail::promise_value_holder::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 275 · function

```
void boost::cobalt::detail::promise_value_holder::return_void()
```

AST · строки 275–278

```
277 Вызывает static_cast<promise_receiver<void>*>(this)->set_done()
```

<a id="sym-1626719"></a>

## boost::cobalt::detail::cobalt_promise_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 284 · function

```
void boost::cobalt::detail::cobalt_promise_result::return_value(Return && ret)
```

AST · строки 284–288

```
286 Если (receiver)
287   Вызывает receiver->return_value(std::move(ret))
```

<a id="sym-1626720"></a>

## boost::cobalt::detail::cobalt_promise_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 290 · function

```
void boost::cobalt::detail::cobalt_promise_result::return_value(const Return & ret)
```

AST · строки 290–294

```
292 Если (receiver)
293   Вызывает receiver->return_value(ret)
```

<a id="sym-1626721"></a>

## boost::cobalt::detail::cobalt_promise_result::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 302 · function

```
void boost::cobalt::detail::cobalt_promise_result::return_void()
```

AST · строки 302–306

```
304 Если (receiver)
305   Вызывает receiver->return_void()
```

<a id="sym-1626722"></a>

## boost::cobalt::detail::cobalt_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 327 · function

```
promise<Return> boost::cobalt::detail::cobalt_promise::get_return_object()
```

AST · строки 327–330

```
329 Возвращает promise<Return>{this}
```

<a id="sym-1626723"></a>

## boost::cobalt::detail::cobalt_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 336 · function

```
const executor_type & boost::cobalt::detail::cobalt_promise::get_executor() const
```

Границы Ctags · строки 336–336

```
336 Возвращает exec
```

<a id="sym-1626724"></a>

## boost::cobalt::detail::cobalt_promise::cobalt_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 339 · function

```
boost::cobalt::detail::cobalt_promise::cobalt_promise(Args &...args)
```

Границы Ctags · строки 339–347

```
346 Вызывает this->reset_cancellation_source(signal.slot())
```

<a id="sym-1626725"></a>

## boost::cobalt::detail::cobalt_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 349 · function

```
std::suspend_never boost::cobalt::detail::cobalt_promise::initial_suspend()
```

AST · строки 349–349

```
349 Возвращает {}
```

<a id="sym-1626726"></a>

## boost::cobalt::detail::cobalt_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 350 · function

```
auto boost::cobalt::detail::cobalt_promise::final_suspend()
```

AST · строки 350–353

```
352 Возвращает final_awaitable{this}
```

<a id="sym-1626727"></a>

## boost::cobalt::detail::cobalt_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 355 · function

```
void boost::cobalt::detail::cobalt_promise::unhandled_exception()
```

AST · строки 355–361

```
357 Если (this->receiver)
358   Вызывает this->receiver->unhandled_exception()
359 Иначе
360   Выбрасывает исключение — throw ;
```

<a id="sym-1626728"></a>

## boost::cobalt::detail::cobalt_promise::~cobalt_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 363 · function

```
boost::cobalt::detail::cobalt_promise::~cobalt_promise()
```

AST · строки 363–373

```
365 Если (this->receiver)
367   Если (!this->receiver->done && !this->receiver->exception)
368     Записывает в this->receiver->exception значение completed_unexpected()
369   Вызывает this->receiver->set_done()
370   Вызывает this->receiver->awaited_from.reset(nullptr)
```

<a id="sym-1626729"></a>

## boost::cobalt::detail::cobalt_promise::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 378 · function

```
bool boost::cobalt::detail::cobalt_promise::final_awaitable::await_ready() const
```

AST · строки 378–381

```
380 Возвращает promise->receiver && promise->receiver->awaited_from.get() == nullptr
```

<a id="sym-1626730"></a>

## boost::cobalt::detail::cobalt_promise::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 383 · function

```
std::coroutine_handle<void> boost::cobalt::detail::cobalt_promise::final_awaitable::await_suspend(std::coroutine_handle<cobalt_promise> h)
```

AST · строки 383–400

```
385 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
386 Если (promise->receiver && promise->receiver->awaited_from.get() != nullptr)
387   Записывает в res значение promise->receiver->awaited_from.release()
390 Если (auto &rec = h.promise().receiver; rec != nullptr)
392   Если (!rec->done && !rec->exception)
393     Записывает в rec->exception значение completed_unexpected()
394   Вызывает rec->set_done()
395   Вызывает rec->awaited_from.reset(nullptr)
396   Записывает в rec значение nullptr
398 Вызывает detail::self_destroy(h)
399 Возвращает res
```

<a id="sym-1626731"></a>

## boost::cobalt::detail::cobalt_promise::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/promise.hpp, строка 402 · function

```
void boost::cobalt::detail::cobalt_promise::final_awaitable::await_resume()
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-1626732"></a>

## boost::cobalt::detail::race_traits::do_interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 73 · function

```
void boost::cobalt::detail::race_traits::do_interrupt(std::decay_t<actual_awaitable> & aw)
```

AST · строки 73–77

```
75 Если (interruptible)
76   Вызывает static_cast<interruptible_type>(aw).interrupt_await()
```

<a id="sym-1626733"></a>

## boost::cobalt::detail::interruptible_base::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 83 · prototype

```
void boost::cobalt::detail::interruptible_base::interrupt_await()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1626734"></a>

## boost::cobalt::detail::race_variadic_impl::race_variadic_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 91 · function

```
boost::cobalt::detail::race_variadic_impl::race_variadic_impl(URBG_ && g,Args &&...args)
```

AST · строки 91–94

```
92 Инициализирует — : args{std::forward<Args>(args)...}, g(std::forward<URBG_>(g))
93 Пустое тело функции.
```

<a id="sym-1626735"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 107 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::awaitable(std::tuple<Args...> & args,URBG & g,std::index_sequence<Idx...>)
```

AST · строки 107–113

```
107 Инициализирует — : aws{args}
110 Если (!std::is_same_v<URBG, left_race_tag>)
111   Вызывает std::shuffle(impls.begin(), impls.end(), g)
112 Вызывает std::fill(working.begin(), working.end(), nullptr)
```

<a id="sym-1626736"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::make_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 118 · function

```
auto boost::cobalt::detail::race_variadic_impl::awaitable::make_null()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-1626737"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::has_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 129 · function

```
bool boost::cobalt::detail::race_variadic_impl::awaitable::has_result() const
```

AST · строки 129–132

```
131 Возвращает index != std::numeric_limits<std::size_t>::max()
```

<a id="sym-1626738"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::cancel_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 134 · function

```
void boost::cobalt::detail::race_variadic_impl::awaitable::cancel_all()
```

AST · строки 134–140

```
136 Вызывает interrupt_await()
137 Цикл — for (auto i = 0u; i < tuple_size; i++)
138   Если (auto &r = cancel[i]; r)
139     Вызывает std::exchange(r, nullptr)->emit(Ct)
```

<a id="sym-1626739"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 142 · function

```
void boost::cobalt::detail::race_variadic_impl::awaitable::interrupt_await()
```

AST · строки 142–147

```
144 Перебор — for (auto i : working)
145   Если (i)
146     Вызывает i->interrupt_await()
```

<a id="sym-1626740"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::assign_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 150 · function

```
void boost::cobalt::detail::race_variadic_impl::awaitable::assign_error(system::result<T,Error> & res)
```

AST · строки 150–154

```
153 Вызывает std::move(res).value(loc)
```

<a id="sym-1626741"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 155 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 155–158

```
157 Записывает в error значение std::current_exception()
```

<a id="sym-1626742"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::assign_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 162 · function

```
BOOST_CATCH_END void boost::cobalt::detail::race_variadic_impl::awaitable::assign_error(system::result<T,std::exception_ptr> & res)
```

AST · строки 162–165

```
164 Записывает в error значение std::move(res).error()
```

<a id="sym-1626743"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 168 · function

```
detail::fork boost::cobalt::detail::race_variadic_impl::awaitable::await_impl(awaitable & this_)
```

AST · строки 168–275

```
171 Операция — using traits = race_traits<mp11::mp_at_c<mp11::mp_list<Args...>, Idx>>;
173 Объявляет — typename traits::actual_awaitable aw_{ get_awaitable_type( static_cast<typename traits::awaitable>(std::get<Idx>(this_.aws)) ) };
179 Объявляет — as_result_t aw{aw_};
182 Операция — struct interruptor final : interruptible_base { std::decay_t<typename traits::actual_awaitable> & aw; interruptor(std::decay_t<typename traits::actual_awaitable> & aw) : aw(aw) {} void interrupt_await() override { traits::do_interrupt(aw); } }
191 Объявляет — interruptor in{aw_};
193 Записывает в this_.working[Idx] значение &in
195 Объявляет — auto transaction = [&this_, idx = Idx] { if (this_.has_result()) boost::throw_exception(std::runtime_error("Another transaction already started")); this_.cancel[idx] = nullptr; // reserve the index early bc this_.index = idx; this_.cancel_all(); };
204 Операция — co_await fork::set_transaction_function(transaction)
206 Объявляет — auto rd = aw.await_ready();
207 Если (!rd)
209   Записывает в this_.cancel[Idx] значение &this_.cancel_[Idx]
210   Операция — co_await this_.cancel[Idx]->slot()
212   Операция — co_await detail::fork::wired_up
215   Если (std::is_void_v<decltype(aw_.await_resume())>)
217     Объявляет — auto res = co_await aw;
218     Если (!this_.has_result())
220       Записывает в this_.index значение Idx
221       Если (res.has_error())
222         Вызывает this_.assign_error(res)
224     Если (!all_void)
225       Если (this_.index == Idx && !res.has_error())
226         Вызывает this_.result.emplace(variant2::in_place_index<Idx>)
228   Иначе
230     Объявляет — auto val = co_await aw;
231     Если (!this_.has_result())
232       Записывает в this_.index значение Idx
233     Если (this_.index == Idx)
235       Если (val.has_error())
236         Вызывает this_.assign_error(val)
237       Иначе
238         Вызывает this_.result.emplace(variant2::in_place_index<Idx>, *std::move(val))
241   Записывает в this_.cancel[Idx] значение nullptr
243 Иначе
245   Если (!this_.has_result())
246     Записывает в this_.index значение Idx
247   Если (std::is_void_v<decltype(aw_.await_resume())>)
249     Объявляет — auto res = aw.await_resume();
250     Если (this_.index == Idx)
252       Если (res.has_error())
253         Вызывает this_.assign_error(res)
254       Иначе
255         Вызывает this_.result.emplace(variant2::in_place_index<Idx>)
258   Иначе
260     Если (this_.index == Idx)
262       Объявляет — auto res = aw.await_resume();
263       Если (res.has_error())
264         Вызывает this_.assign_error(res)
265       Иначе
266         Вызывает this_.result.emplace(variant2::in_place_index<Idx>, *std::move(res))
268     Иначе
269       Вызывает aw.await_resume()
271   Записывает в this_.cancel[Idx] значение nullptr
273 Вызывает this_.cancel_all()
274 Записывает в this_.working[Idx] значение nullptr
```

<a id="sym-1626744"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::interruptor::interruptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 185 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::interruptor::interruptor(std::decay_t<typename traits::actual_awaitable> & aw)
```

AST · строки 185–185

```
185 Инициализирует — : aw(aw)
185 Пустое тело функции.
```

<a id="sym-1626745"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::interruptor::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 186 · function

```
void boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::interruptor::interrupt_await()
```

Передаёт управление traits::do_interrupt с аргументами aw. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает traits::do_interrupt(aw)
```

<a id="sym-1626746"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::__anonaaa7fd810102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 195 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::await_impl::__anonaaa7fd810102
```

Лямбда AST · строки 195–202

```
195 Захват лямбды — [&this_, idx = Idx]
196 Если (this_.has_result())
197   Вызывает boost::throw_exception(std::runtime_error("Another transaction already started"))
198 Записывает в this_.cancel[idx] значение nullptr
200 Записывает в this_.index значение idx
201 Вызывает this_.cancel_all()
```

<a id="sym-1626747"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 276 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 276–283

```
278 Если (!this_.has_result())
279   Записывает в this_.index значение Idx
280 Если (this_.index == Idx)
281   Записывает в this_.error значение std::current_exception()
282 Записывает в this_.working[Idx] значение nullptr
```

<a id="sym-1626748"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 295 · function

```
bool boost::cobalt::detail::race_variadic_impl::awaitable::await_ready()
```

AST · строки 295–299

```
297 Записывает в last_forked значение impls[0](*this)
298 Возвращает last_forked.done()
```

<a id="sym-1626749"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 302 · function

```
auto boost::cobalt::detail::race_variadic_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 302–339

```
306 Записывает в this->loc значение loc
308 Записывает в this->exec значение cobalt::detail::get_executor(h)
309 Вызывает last_forked.release().resume()
311 Если (!this->outstanding_work())
312   Возвращает false
314 Цикл — for (std::size_t idx = 1u; idx < tuple_size; idx++) // we'
317   Объявляет — auto l = impls[idx](*this);
318   Объявляет — const auto d = l.done();
319   Вызывает l.release()
320   Если (d)
321     Выходит из ближайшего цикла или switch — break;
324 Если (!this->outstanding_work())
325   Возвращает false
328 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto & cs : cancel) if (cs) cs->emit(ct); })
337 Вызывает this->coro.reset(h.address())
338 Возвращает true
```

<a id="sym-1626750"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_suspend::__anonaaa7fd810202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 331 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::await_suspend::__anonaaa7fd810202(asio::cancellation_type ct)
```

Лямбда AST · строки 331–335

```
330 Захват лямбды — [&]
332 Перебор — for (auto & cs : cancel)
333   Если (cs)
334     Вызывает cs->emit(ct)
```

<a id="sym-1626751"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 344 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::race_variadic_impl::awaitable::await_resume()
```

AST · строки 344–352

```
346 Если (error)
347   Вызывает std::rethrow_exception(error)
348 Если (all_void)
349   Возвращает index
350 Иначе
351   Возвращает std::move(*result)
```

<a id="sym-1626752"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 354 · function

```
auto boost::cobalt::detail::race_variadic_impl::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 354–360

```
356 Если (all_void)
357   Возвращает std::make_tuple(error, index)
358 Иначе
359   Возвращает std::make_tuple(error, std::move(*result))
```

<a id="sym-1626753"></a>

## boost::cobalt::detail::race_variadic_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 362 · function

```
boost::cobalt::detail::race_variadic_impl::awaitable::await_resume(const as_result_tag &)
```

AST · строки 362–371

```
365 Если (error)
366   Возвращает {system::in_place_error, error}
367 Если (all_void)
368   Возвращает {system::in_place_value, index}
369 Иначе
370   Возвращает {system::in_place_value, std::move(*result)}
```

<a id="sym-1626754"></a>

## boost::cobalt::detail::race_variadic_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 373 · function

```
awaitable boost::cobalt::detail::race_variadic_impl::operator co_await()
```

AST · строки 373–376

```
375 Возвращает awaitable{args, g, std::make_index_sequence<tuple_size>{}}
```

<a id="sym-1626755"></a>

## boost::cobalt::detail::race_ranged_impl::race_ranged_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 386 · function

```
boost::cobalt::detail::race_ranged_impl::race_ranged_impl(URBG_ && g,Range && rng)
```

AST · строки 386–389

```
387 Инициализирует — : range{std::forward<Range>(rng)}, g(std::forward<URBG_>(g))
388 Пустое тело функции.
```

<a id="sym-1626756"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::dummy::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 421 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::dummy::dummy(Args &&...)
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-1626757"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::dummy::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 442 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::dummy::dummy(Args &&...)
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1626758"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::has_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 459 · function

```
bool boost::cobalt::detail::race_ranged_impl::awaitable::has_result() const
```

AST · строки 459–459

```
459 Возвращает index != std::numeric_limits<std::size_t>::max()
```

<a id="sym-1626759"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 462 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::awaitable(Range & aws,URBG & g)
```

AST · строки 462–471

```
463 Инициализирует — : fork::shared_state((256 + sizeof(co_awaitable_type<type>) + sizeof(std::size_t)) * std::size(aws)) , aws(aws)
466 Вызывает std::generate(reorder.begin(), reorder.end(), [i = std::size_t(0u)]() mutable {return i++;})
467 Если (traits::interruptible)
468   Вызывает std::fill(working.begin(), working.end(), nullptr)
469 Если (!std::is_same_v<URBG, left_race_tag>)
470   Вызывает std::shuffle(reorder.begin(), reorder.end(), g)
```

<a id="sym-1626760"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::awaitable::__anonaaa7fd810302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 466 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::awaitable::__anonaaa7fd810302()
```

Лямбда AST · строки 466–466

```
466 Захват лямбды — [i = std::size_t(0u)]
466 Возвращает i++
```

<a id="sym-1626761"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::cancel_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 473 · function

```
void boost::cobalt::detail::race_ranged_impl::awaitable::cancel_all()
```

AST · строки 473–479

```
475 Вызывает interrupt_await()
476 Перебор — for (auto & r : cancel)
477   Если (r)
478     Вызывает std::exchange(r, nullptr)->emit(Ct)
```

<a id="sym-1626762"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 480 · function

```
void boost::cobalt::detail::race_ranged_impl::awaitable::interrupt_await()
```

AST · строки 480–486

```
482 Если (traits::interruptible)
483   Перебор — for (auto aw : working)
484     Если (aw)
485       Вызывает traits::do_interrupt(*aw)
```

<a id="sym-1626763"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::assign_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 490 · function

```
void boost::cobalt::detail::race_ranged_impl::awaitable::assign_error(system::result<T,Error> & res)
```

AST · строки 490–494

```
493 Вызывает std::move(res).value(loc)
```

<a id="sym-1626764"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 495 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 495–498

```
497 Записывает в error значение std::current_exception()
```

<a id="sym-1626765"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::assign_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 502 · function

```
BOOST_CATCH_END void boost::cobalt::detail::race_ranged_impl::awaitable::assign_error(system::result<T,std::exception_ptr> & res)
```

AST · строки 502–505

```
504 Записывает в error значение std::move(res).error()
```

<a id="sym-1626766"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 507 · function

```
detail::fork boost::cobalt::detail::race_ranged_impl::awaitable::await_impl(awaitable & this_,std::size_t idx)
```

AST · строки 507–594

```
510 Объявляет — typename traits::actual_awaitable aw_{ get_awaitable_type( static_cast<typename traits::awaitable>(*std::next(std::begin(this_.aws), idx)) )};
515 Объявляет — as_result_t aw{aw_};
517 Если (traits::interruptible)
518   Записывает в this_.working[idx] значение &aw_
520 Объявляет — auto transaction = [&this_, idx = idx] { if (this_.has_result()) boost::throw_exception(std::runtime_error("Another transaction already started")); this_.cancel[idx] = nullptr; // reserve the index early bc this_.index = idx; this_.cancel_all(); };
529 Операция — co_await fork::set_transaction_function(transaction)
531 Объявляет — auto rd = aw.await_ready();
532 Если (!rd)
534   Записывает в this_.cancel[idx] значение &this_.cancel_[idx]
535   Операция — co_await this_.cancel[idx]->slot()
537   Операция — co_await detail::fork::wired_up
540   Если (std::is_void_v<result_type>)
542     Объявляет — auto res = co_await aw;
543     Если (!this_.has_result())
545       Если (res.has_error())
546         Вызывает this_.assign_error(res)
547       Записывает в this_.index значение idx
550   Иначе
552     Объявляет — auto val = co_await aw;
553     Если (!this_.has_result())
554       Записывает в this_.index значение idx
555     Если (this_.index == idx)
557       Если (val.has_error())
558         Вызывает this_.assign_error(val)
559       Иначе
560         Вызывает this_.result.emplace(*std::move(val))
563   Записывает в this_.cancel[idx] значение nullptr
565 Иначе
568   Если (!this_.has_result())
569     Записывает в this_.index значение idx
570   Если (std::is_void_v<decltype(aw_.await_resume())>)
572     Объявляет — auto val = aw.await_resume();
573     Если (val.has_error())
574       Вызывает this_.assign_error(val)
576   Иначе
578     Если (this_.index == idx)
580       Объявляет — auto val = aw.await_resume();
581       Если (val.has_error())
582         Вызывает this_.assign_error(val)
583       Иначе
584         Вызывает this_.result.emplace(*std::move(val))
586     Иначе
587       Вызывает aw.await_resume()
589   Записывает в this_.cancel[idx] значение nullptr
591 Вызывает this_.cancel_all()
592 Если (traits::interruptible)
593   Записывает в this_.working[idx] значение nullptr
```

<a id="sym-1626767"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_impl::__anonaaa7fd810402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 520 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::await_impl::__anonaaa7fd810402
```

Лямбда AST · строки 520–527

```
520 Захват лямбды — [&this_, idx = idx]
521 Если (this_.has_result())
522   Вызывает boost::throw_exception(std::runtime_error("Another transaction already started"))
523 Записывает в this_.cancel[idx] значение nullptr
525 Записывает в this_.index значение idx
526 Вызывает this_.cancel_all()
```

<a id="sym-1626768"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::BOOST_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 595 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::BOOST_CATCH(...)
```

AST · строки 595–603

```
597 Если (!this_.has_result())
598   Записывает в this_.index значение idx
599 Если (this_.index == idx)
600   Записывает в this_.error значение std::current_exception()
601 Если (traits::interruptible)
602   Записывает в this_.working[idx] значение nullptr
```

<a id="sym-1626769"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 608 · function

```
bool boost::cobalt::detail::race_ranged_impl::awaitable::await_ready()
```

AST · строки 608–612

```
610 Записывает в last_forked значение await_impl(*this, reorder.front())
611 Возвращает last_forked.done()
```

<a id="sym-1626770"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 615 · function

```
auto boost::cobalt::detail::race_ranged_impl::awaitable::await_suspend(std::coroutine_handle<H> h,const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 615–650

```
618 Записывает в this->loc значение loc
619 Записывает в this->exec значение detail::get_executor(h)
620 Вызывает last_forked.release().resume()
622 Если (!this->outstanding_work())
623   Возвращает false
625 Цикл — for (auto itr = std::next(reorder.begin()); itr < reorder.end(); std::advance(itr, 1)) // we'
628   Объявляет — auto l = await_impl(*this, *itr);
629   Объявляет — auto d = l.done();
630   Вызывает l.release()
631   Если (d)
632     Выходит из ближайшего цикла или switch — break;
635 Если (!this->outstanding_work())
636   Возвращает false
639 Вызывает assign_cancellation( h, [&](asio::cancellation_type ct) { for (auto & cs : cancel) if (cs) cs->emit(ct); })
648 Вызывает this->coro.reset(h.address())
649 Возвращает true
```

<a id="sym-1626771"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_suspend::__anonaaa7fd810502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 642 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::await_suspend::__anonaaa7fd810502(asio::cancellation_type ct)
```

Лямбда AST · строки 642–646

```
641 Захват лямбды — [&]
643 Перебор — for (auto & cs : cancel)
644   Если (cs)
645     Вызывает cs->emit(ct)
```

<a id="sym-1626772"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 655 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::race_ranged_impl::awaitable::await_resume()
```

AST · строки 655–663

```
657 Если (error)
658   Вызывает std::rethrow_exception(error)
659 Если (std::is_void_v<result_type>)
660   Возвращает index
661 Иначе
662   Возвращает std::make_pair(index, *result)
```

<a id="sym-1626773"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 665 · function

```
auto boost::cobalt::detail::race_ranged_impl::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 665–671

```
667 Если (std::is_void_v<result_type>)
668   Возвращает std::make_tuple(error, index)
669 Иначе
670   Возвращает std::make_tuple(error, std::make_pair(index, std::move(*result)))
```

<a id="sym-1626774"></a>

## boost::cobalt::detail::race_ranged_impl::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 673 · function

```
boost::cobalt::detail::race_ranged_impl::awaitable::await_resume(const as_result_tag &)
```

AST · строки 673–682

```
676 Если (error)
677   Возвращает {system::in_place_error, error}
678 Если (std::is_void_v<result_type>)
679   Возвращает {system::in_place_value, index}
680 Иначе
681   Возвращает {system::in_place_value, std::make_pair(index, std::move(*result))}
```

<a id="sym-1626775"></a>

## boost::cobalt::detail::race_ranged_impl::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/race.hpp, строка 685 · function

```
awaitable boost::cobalt::detail::race_ranged_impl::operator co_await()
```

AST · строки 685–688

```
687 Возвращает awaitable{range, g}
```

<a id="sym-1626776"></a>

## boost::cobalt::detail::sbo_resource::align_as_max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 34 · function

```
std::size_t boost::cobalt::detail::sbo_resource::align_as_max_(std::size_t size)
```

AST · строки 34–41

```
36 Объявляет — auto diff = size % alignof(std::max_align_t );
37 Если (diff > 0)
38   Возвращает size + alignof(std::max_align_t) - diff
39 Иначе
40   Возвращает size
```

<a id="sym-1626777"></a>

## boost::cobalt::detail::sbo_resource::align_as_max_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 42 · function

```
void boost::cobalt::detail::sbo_resource::align_as_max_()
```

AST · строки 42–62

```
44 Объявляет — const auto buffer = static_cast<char*>(buffer_.p) - static_cast<char*>(nullptr);
45 Объявляет — const auto diff = buffer % alignof(std::max_align_t );
46 Если (diff > 0)
48   Объявляет — const auto padding = alignof(std::max_align_t) - diff;
49   Записывает в buffer_.p значение static_cast<void*>(static_cast<char*>(nullptr) + buffer + padding)
50   Если (padding >= buffer_.size)
50     Операция — [[unlikely]] { buffer_.size = 0; buffer_.avail = 0; }
55   Иначе
57     Обновляет buffer_.size операцией -= с padding
58     Обновляет buffer_.avail операцией -= с padding
```

<a id="sym-1626778"></a>

## boost::cobalt::detail::sbo_resource::sbo_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 65 · function

```
boost::cobalt::detail::sbo_resource::sbo_resource(void * buffer,std::size_t size,pmr::memory_resource * upstream=pmr::get_default_resource ())
```

Передаёт управление align_as_max_ без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 65–75

```
74 Вызывает align_as_max_()
```

<a id="sym-1626779"></a>

## boost::cobalt::detail::sbo_resource::sbo_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 78 · function

```
boost::cobalt::detail::sbo_resource::sbo_resource()
```

AST · строки 78–78

```
78 Инициализирует — : buffer_{nullptr, 0u, 0u, false}
78 Пустое тело функции.
```

<a id="sym-1626780"></a>

## boost::cobalt::detail::sbo_resource::sbo_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 81 · function

```
boost::cobalt::detail::sbo_resource::sbo_resource(pmr::memory_resource * upstream=pmr::get_default_resource ())
```

AST · строки 81–82

```
82 Инициализирует — : buffer_{nullptr, 0u, 0u, false}, upstream_(upstream)
82 Пустое тело функции.
```

<a id="sym-1626781"></a>

## boost::cobalt::detail::sbo_resource::~sbo_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 85 · prototype

```
boost::cobalt::detail::sbo_resource::~sbo_resource()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626782"></a>

## boost::cobalt::detail::sbo_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 87 · function

```
void * boost::cobalt::detail::sbo_resource::do_allocate(std::size_t size,std::size_t align)
```

Границы Ctags с фрагментами · строки 87–106

```
92 Объявляет — const auto sz = align_as_max_(size);
93 Если (sz <= buffer_.avail && !buffer_.fragmented)
93   Операция — [[likely]] { auto p = static_cast<char*>(buffer_.p) + buffer_.size - buffer_.avail; buffer_.avail -= sz; return p; }
99 Фрагмент с неоднозначным синтаксисом — else
100 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
101   Возвращает upstream_->allocate(size, align)
102   Ветка препроцессора — #else
103     Возвращает operator new(size, std::align_val_t(align))
```

<a id="sym-1626783"></a>

## boost::cobalt::detail::sbo_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 108 · function

```
void boost::cobalt::detail::sbo_resource::do_deallocate(void * p,std::size_t size,std::size_t align)
```

Границы Ctags с фрагментами · строки 108–141

```
113 Объявляет — auto begin = static_cast<char*>(static_cast<char*>(buffer_.p));
114 Объявляет — auto end = begin + buffer_.size;
115 Объявляет — auto itr = static_cast<char*>(p);
117 Если (begin <= itr && itr < end)
117   Операция — [[likely]] { const auto sz = align_as_max_(size); const auto used_mem_end = end - buffer_.avail; const auto dealloc_end = itr + sz; if (used_mem_end != dealloc_end ) buffer_.fragmented = true; buffer_.avail += sz; if (buffer_.avail == buffer_.size) buffer_.fragmented = false; }
128 Иначе
130   Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
131     Вызывает upstream_->deallocate(p, size, align)
132     Ветка препроцессора — #else
133       Ветка препроцессора — #if defined(__cpp_sized_deallocation)
134         Фрагмент с неоднозначным синтаксисом — operator delete(p, size, std::align_val_t(align))
134         Операция — ;
135         Ветка препроцессора — #else
136           Фрагмент с неоднозначным синтаксисом — operator delete(p, std::align_val_t(align))
136           Операция — ;
```

<a id="sym-1626784"></a>

## boost::cobalt::detail::sbo_resource::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 146 · function

```
void * boost::cobalt::detail::sbo_resource::allocate(size_t bytes,size_t alignment=alignof (std::max_align_t))
```

AST · строки 146–149

```
148 Возвращает ::operator new(bytes, do_allocate(bytes, alignment))
```

<a id="sym-1626785"></a>

## boost::cobalt::detail::sbo_resource::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 152 · function

```
void boost::cobalt::detail::sbo_resource::deallocate(void * p,size_t bytes,size_t alignment=alignof (std::max_align_t))
```

Возвращает результат do_deallocate с аргументами p, bytes, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает do_deallocate(p, bytes, alignment)
```

<a id="sym-1626786"></a>

## boost::cobalt::detail::sbo_resource::do_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 159 · function

```
bool boost::cobalt::detail::sbo_resource::do_is_equal(memory_resource const & other) const
```

AST · строки 159–162

```
161 Возвращает this == &other
```

<a id="sym-1626787"></a>

## boost::cobalt::detail::get_null_sbo_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 166 · function

```
sbo_resource * boost::cobalt::detail::get_null_sbo_resource()
```

AST · строки 166–170

```
168 Объявляет — static sbo_resource empty_resource;
169 Возвращает &empty_resource
```

<a id="sym-1626788"></a>

## boost::cobalt::detail::sbo_allocator::sbo_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 176 · function

```
boost::cobalt::detail::sbo_allocator::sbo_allocator(sbo_allocator<U> alloc)
```

AST · строки 176–179

```
176 Инициализирует — : resource_(alloc.resource_)
177 Пустое тело функции.
```

<a id="sym-1626789"></a>

## boost::cobalt::detail::sbo_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 185 · function

```
T * boost::cobalt::detail::sbo_allocator::allocate(std::size_t n)
```

AST · строки 185–189

```
187 Вызывает BOOST_ASSERT(resource_)
188 Возвращает static_cast<T*>(resource_->do_allocate(sizeof(T) * n, alignof(T)))
```

<a id="sym-1626790"></a>

## boost::cobalt::detail::sbo_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 191 · function

```
void boost::cobalt::detail::sbo_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 191–195

```
193 Вызывает BOOST_ASSERT(resource_)
194 Вызывает resource_->do_deallocate(p, sizeof(T) * n, alignof(T))
```

<a id="sym-1626791"></a>

## boost::cobalt::detail::sbo_allocator::sbo_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 196 · function

```
boost::cobalt::detail::sbo_allocator::sbo_allocator(sbo_resource * resource)
```

AST · строки 196–196

```
196 Инициализирует — : resource_(resource)
196 Пустое тело функции.
```

<a id="sym-1626792"></a>

## boost::cobalt::detail::sbo_allocator::resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/sbo_resource.hpp, строка 198 · function

```
sbo_resource * boost::cobalt::detail::sbo_allocator::resource() const
```

AST · строки 198–198

```
198 Возвращает resource_
```

<a id="sym-1626793"></a>

## boost::cobalt::detail::async_initiate_spawn::async_initiate_spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 28 · function

```
boost::cobalt::detail::async_initiate_spawn::async_initiate_spawn(executor exec)
```

AST · строки 28–28

```
28 Инициализирует — : exec(exec)
28 Пустое тело функции.
```

<a id="sym-1626794"></a>

## boost::cobalt::detail::async_initiate_spawn::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 31 · function

```
const executor_type & boost::cobalt::detail::async_initiate_spawn::get_executor() const
```

Границы Ctags · строки 31–31

```
31 Возвращает exec
```

<a id="sym-1626795"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 35 · function

```
void boost::cobalt::detail::async_initiate_spawn::operator ()(Handler && h,task<T> a)
```

AST · строки 35–98

```
37 Объявляет — auto & rec = a.receiver_;
38 Если (rec.done)
39   Возвращает asio::dispatch( asio::get_associated_immediate_executor(h, exec), asio::append(std::forward<Handler>(h), rec.exception, rec.exception ? T() : *rec.get_result()))
43 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
44   Объявляет — auto dalloc = pmr::polymorphic_allocator<void>{boost::cobalt::this_thread::get_default_resource()};
45   Объявляет — auto alloc = asio::get_associated_allocator(h, dalloc);
46   Ветка препроцессора — #else
47     Объявляет — auto alloc = asio::get_associated_allocator(h);
49 Объявляет — auto recs = std::allocate_shared<detail::task_receiver<T>>(alloc, std::move(rec));
51 Объявляет — auto sl = asio::get_associated_cancellation_slot(h);
52 Если (sl.is_connected())
53   Вызывает sl.assign( [ex = exec, recs](asio::cancellation_type ct) { asio::dispatch(ex, [recs, ct] {recs->cancel(ct);}); })
59 Объявляет — auto p = recs.get();
61 Вызывает p->promise->exec.emplace(exec)
62 Записывает в p->promise->exec_ значение exec
64 Операция — struct completion_handler { using allocator_type = std::decay_t<decltype(alloc)>; allocator_type get_allocator() const { return alloc_; } allocator_type alloc_; using executor_type = std::decay_t<decltype(asio::get_associated_executor(h, exec))>; const executor_type &get_executor() const { return exec_; } executor_type exec_; decltype(recs) r; Handler handler; asio::cancellation_slot sl; void operator()() { if (sl.is_connected()) sl.clear(); auto ex = r->exception; T rr{}; if (r->result) rr = std::move(*r->result); r.reset(); std::move(handler)(ex, std::move(rr)); } }
92 Вызывает p->awaited_from.reset(detail::post_coroutine( completion_handler{ alloc, asio::get_associated_executor(h, exec), std::move(recs), std::move(h), sl }).address())
97 Вызывает asio::dispatch(exec, std::coroutine_handle<detail::task_promise<T>>::from_promise(*p->promise))
```

<a id="sym-1626796"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 55 · function

```
boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0102(asio::cancellation_type ct)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [ex = exec, recs]
56 Вызывает asio::dispatch(ex, [recs, ct] {recs->cancel(ct);})
```

<a id="sym-1626797"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0102::__anone06e2a4f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 56 · function

```
boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0102::__anone06e2a4f0202
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [recs, ct]
56 Вызывает recs->cancel(ct)
```

<a id="sym-1626798"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 68 · function

```
allocator_type boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_allocator() const
```

AST · строки 68–68

```
68 Возвращает alloc_
```

<a id="sym-1626799"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 72 · function

```
const executor_type & boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_executor() const
```

Границы Ctags · строки 72–72

```
72 Возвращает exec_
```

<a id="sym-1626800"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 79 · function

```
void boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::operator ()()
```

AST · строки 79–89

```
81 Если (sl.is_connected())
82   Вызывает sl.clear()
83 Объявляет — auto ex = r->exception;
84 Объявляет — T rr{};
85 Если (r->result)
86   Записывает в rr значение std::move(*r->result)
87 Вызывает r.reset()
88 Вызывает std::move(handler)(ex, std::move(rr))
```

<a id="sym-1626801"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 101 · function

```
void boost::cobalt::detail::async_initiate_spawn::operator ()(Handler && h,task<void> a)
```

AST · строки 101–164

```
103 Если (a.receiver_.done)
104   Возвращает asio::dispatch( asio::get_associated_immediate_executor(h, exec), asio::append(std::forward<Handler>(h), a.receiver_.exception))
109 Ветка препроцессора — #if !defined(BOOST_COBALT_NO_PMR)
110   Объявляет — auto alloc = asio::get_associated_allocator(h, pmr::polymorphic_allocator<void>{boost::cobalt::this_thread::get_default_resource()});
111   Ветка препроцессора — #else
112     Объявляет — auto alloc = asio::get_associated_allocator(h);
114 Объявляет — auto recs = std::allocate_shared<detail::task_receiver<void>>(alloc, std::move(a.receiver_));
116 Если (recs->done)
117   Возвращает asio::dispatch(asio::get_associated_immediate_executor(h, exec), asio::append(std::forward<Handler>(h), recs->exception))
120 Объявляет — auto sl = asio::get_associated_cancellation_slot(h);
121 Если (sl.is_connected())
122   Вызывает sl.assign( [ex = exec, recs](asio::cancellation_type ct) { asio::dispatch(ex, [recs, ct] {recs->cancel(ct);}); })
128 Объявляет — auto p = recs.get();
130 Вызывает p->promise->exec.emplace(exec)
131 Записывает в p->promise->exec_ значение exec
133 Операция — struct completion_handler { using allocator_type = std::decay_t<decltype(alloc)>; const allocator_type &get_allocator() const { return alloc_; } allocator_type alloc_; using executor_type = std::decay_t<decltype(asio::get_associated_executor(h, exec))>; const executor_type &get_executor() const { return exec_; } executor_type exec_; decltype(recs) r; Handler handler; asio::cancellation_slot sl; void operator()() { if (sl.is_connected()) sl.clear(); auto ex = r->exception; r.reset(); std::move(handler)(ex); } }
159 Вызывает p->awaited_from.reset(detail::post_coroutine(completion_handler{ alloc, asio::get_associated_executor(h, exec), std::move(recs), std::forward<Handler>(h), sl }).address())
163 Вызывает asio::dispatch(exec, std::coroutine_handle<detail::task_promise<void>>::from_promise(*p->promise))
```

<a id="sym-1626802"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 124 · function

```
boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0302(asio::cancellation_type ct)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [ex = exec, recs]
125 Вызывает asio::dispatch(ex, [recs, ct] {recs->cancel(ct);})
```

<a id="sym-1626803"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0302::__anone06e2a4f0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 125 · function

```
boost::cobalt::detail::async_initiate_spawn::operator ()::__anone06e2a4f0302::__anone06e2a4f0402
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [recs, ct]
125 Вызывает recs->cancel(ct)
```

<a id="sym-1626804"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 137 · function

```
const allocator_type & boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_allocator() const
```

Границы Ctags · строки 137–137

```
137 Возвращает alloc_
```

<a id="sym-1626805"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 142 · function

```
const executor_type & boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::get_executor() const
```

Границы Ctags · строки 142–142

```
142 Возвращает exec_
```

<a id="sym-1626806"></a>

## boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/spawn.hpp, строка 149 · function

```
void boost::cobalt::detail::async_initiate_spawn::operator ()::completion_handler::operator ()()
```

AST · строки 149–156

```
151 Если (sl.is_connected())
152   Вызывает sl.clear()
153 Объявляет — auto ex = r->exception;
154 Вызывает r.reset()
155 Вызывает std::move(handler)(ex)
```

<a id="sym-1626807"></a>

## boost::cobalt::detail::task_value_holder::get_result_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 47 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::task_value_holder::get_result_value()
```

AST · строки 47–52

```
49 Записывает в result_taken значение true
50 Вызывает BOOST_ASSERT(result)
51 Возвращает {system::in_place_value, std::move(*result)}
```

<a id="sym-1626808"></a>

## boost::cobalt::detail::task_value_holder::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 54 · function

```
void boost::cobalt::detail::task_value_holder::return_value(T && ret)
```

AST · строки 54–58

```
56 Вызывает result.emplace(std::move(ret))
57 Вызывает static_cast<task_receiver<T>*>(this)->set_done()
```

<a id="sym-1626809"></a>

## boost::cobalt::detail::task_value_holder::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 59 · function

```
void boost::cobalt::detail::task_value_holder::return_value(const T & ret)
```

AST · строки 59–63

```
61 Вызывает result.emplace(ret)
62 Вызывает static_cast<task_receiver<T>*>(this)->set_done()
```

<a id="sym-1626810"></a>

## boost::cobalt::detail::task_value_holder::task_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 65 · prototype

```
boost::cobalt::detail::task_value_holder::task_value_holder()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626811"></a>

## boost::cobalt::detail::task_value_holder::task_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 66 · function

```
boost::cobalt::detail::task_value_holder::task_value_holder(noop<T> n)
```

AST · строки 66–66

```
66 Инициализирует — : result(std::move(n.value))
66 Пустое тело функции.
```

<a id="sym-1626812"></a>

## boost::cobalt::detail::task_value_holder::get_result_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 73 · function

```
system::result<void,std::exception_ptr> boost::cobalt::detail::task_value_holder::get_result_value()
```

AST · строки 73–77

```
75 Записывает в result_taken значение true
76 Возвращает {system::in_place_value}
```

<a id="sym-1626813"></a>

## boost::cobalt::detail::task_value_holder::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 79 · prototype

```
void boost::cobalt::detail::task_value_holder::return_void()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626836)

<a id="sym-1626814"></a>

## boost::cobalt::detail::task_value_holder::task_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 81 · prototype

```
boost::cobalt::detail::task_value_holder::task_value_holder()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626815"></a>

## boost::cobalt::detail::task_value_holder::task_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 82 · function

```
boost::cobalt::detail::task_value_holder::task_value_holder(noop<void> n)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1626816"></a>

## boost::cobalt::detail::task_receiver::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 93 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::task_receiver::get_result()
```

AST · строки 93–103

```
95 Если (exception && !done)
96   Возвращает {system::in_place_error, std::exchange(exception, nullptr)}
97 Иначе
97   Если (exception)
99     Записывает в this->result_taken значение true
100     Возвращает {system::in_place_error, exception}
102 Возвращает this->get_result_value()
```

<a id="sym-1626817"></a>

## boost::cobalt::detail::task_receiver::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 105 · function

```
void boost::cobalt::detail::task_receiver::unhandled_exception()
```

AST · строки 105–109

```
107 Записывает в exception значение std::current_exception()
108 Вызывает set_done()
```

<a id="sym-1626818"></a>

## boost::cobalt::detail::task_receiver::set_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 114 · function

```
void boost::cobalt::detail::task_receiver::set_done()
```

Выполняет присваивание done из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в done значение true
```

<a id="sym-1626819"></a>

## boost::cobalt::detail::task_receiver::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 119 · function

```
void boost::cobalt::detail::task_receiver::cancel(asio::cancellation_type ct) const
```

AST · строки 119–123

```
121 Если (!done)
122   Вызывает promise->signal.emit(ct)
```

<a id="sym-1626820"></a>

## boost::cobalt::detail::task_receiver::task_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 125 · function

```
boost::cobalt::detail::task_receiver::task_receiver(noop<T> n)
```

AST · строки 125–125

```
125 Инициализирует — : task_value_holder<T>(std::move(n)), done(true)
125 Пустое тело функции.
```

<a id="sym-1626821"></a>

## boost::cobalt::detail::task_receiver::task_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 126 · prototype

```
boost::cobalt::detail::task_receiver::task_receiver()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1626822"></a>

## boost::cobalt::detail::task_receiver::task_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 127 · function

```
boost::cobalt::detail::task_receiver::task_receiver(task_receiver && lhs)
```

AST · строки 127–139

```
128 Инициализирует — : task_value_holder<T>(std::move(lhs)), exception(std::move(lhs.exception)), done(lhs.done), awaited_from(std::move(lhs.awaited_from)), promise(lhs.promise)
132 Если (!done && !exception)
134   Записывает в promise->receiver значение this
135   Записывает в lhs.exception значение moved_from_exception()
138 Записывает в lhs.done значение true
```

<a id="sym-1626823"></a>

## boost::cobalt::detail::task_receiver::~task_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 141 · function

```
boost::cobalt::detail::task_receiver::~task_receiver()
```

AST · строки 141–149

```
143 Если (!done && promise && promise->receiver == this)
145   Записывает в promise->receiver значение nullptr
146   Если (!promise->started)
147     Вызывает std::coroutine_handle<task_promise<T>>::from_promise(*promise).destroy()
```

<a id="sym-1626824"></a>

## boost::cobalt::detail::task_receiver::task_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 151 · function

```
boost::cobalt::detail::task_receiver::task_receiver(task_promise<T> * promise)
```

AST · строки 151–155

```
152 Инициализирует — : promise(promise)
154 Записывает в promise->receiver значение this
```

<a id="sym-1626825"></a>

## boost::cobalt::detail::task_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 161 · function

```
boost::cobalt::detail::task_receiver::awaitable::awaitable(task_receiver * self)
```

AST · строки 161–163

```
161 Инициализирует — : self(self)
162 Пустое тело функции.
```

<a id="sym-1626826"></a>

## boost::cobalt::detail::task_receiver::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 165 · function

```
boost::cobalt::detail::task_receiver::awaitable::awaitable(awaitable && aw)
```

AST · строки 165–167

```
165 Инициализирует — : self(aw.self)
166 Пустое тело функции.
```

<a id="sym-1626827"></a>

## boost::cobalt::detail::task_receiver::awaitable::~awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 169 · function

```
boost::cobalt::detail::task_receiver::awaitable::~awaitable()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1626828"></a>

## boost::cobalt::detail::task_receiver::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 173 · function

```
bool boost::cobalt::detail::task_receiver::awaitable::await_ready() const
```

AST · строки 173–173

```
173 Возвращает self->done
```

<a id="sym-1626829"></a>

## boost::cobalt::detail::task_receiver::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 176 · function

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::detail::task_receiver::awaitable::await_suspend(std::coroutine_handle<Promise> h)
```

Границы Ctags · строки 176–194

```
178 Если (self->done)
179   Возвращает std::coroutine_handle<void>::from_address(h.address())
181 Если (requires (Promise p) {p.get_cancellation_slot();})
182   Если ((cl = h.promise().get_cancellation_slot()).is_connected())
183     Вызывает cl.emplace<forward_cancellation>(self->promise->signal)
186 Если (requires (Promise p) {p.get_executor();})
187   Вызывает self->promise->exec.emplace(h.promise().get_executor())
188 Иначе
189   Вызывает self->promise->exec.emplace(this_thread::get_executor())
190 Записывает в self->promise->exec_ значение self->promise->exec->get_executor()
191 Вызывает self->awaited_from.reset(h.address())
193 Возвращает std::coroutine_handle<task_promise<T>>::from_promise(*self->promise)
```

<a id="sym-1626830"></a>

## boost::cobalt::detail::task_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 196 · function

```
T boost::cobalt::detail::task_receiver::awaitable::await_resume(const boost::source_location & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 196–202

```
198 Если (cl.is_connected())
199   Вызывает cl.clear()
201 Возвращает self->get_result().value(loc)
```

<a id="sym-1626831"></a>

## boost::cobalt::detail::task_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 204 · function

```
system::result<T,std::exception_ptr> boost::cobalt::detail::task_receiver::awaitable::await_resume(const as_result_tag &)
```

AST · строки 204–209

```
206 Если (cl.is_connected())
207   Вызывает cl.clear()
208 Возвращает self->get_result()
```

<a id="sym-1626832"></a>

## boost::cobalt::detail::task_receiver::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 211 · function

```
auto boost::cobalt::detail::task_receiver::awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 211–226

```
213 Если (cl.is_connected())
214   Вызывает cl.clear()
215 Объявляет — auto res = self->get_result();
216 Если (std::is_void_v<T>)
217   Возвращает res.error()
218 Иначе
220   Если (res.has_error())
221     Возвращает std::make_tuple(res.error(), T{})
222   Иначе
223     Возвращает std::make_tuple(std::exception_ptr(), std::move(*res))
```

<a id="sym-1626833"></a>

## boost::cobalt::detail::task_receiver::awaitable::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 228 · function

```
void boost::cobalt::detail::task_receiver::awaitable::interrupt_await()
```

AST · строки 228–235

```
230 Если (!self)
231   Завершает вызов без значения
232 Записывает в self->exception значение detached_exception()
233 Если (self->awaited_from)
234   Вызывает self->awaited_from.release().resume()
```

<a id="sym-1626834"></a>

## boost::cobalt::detail::task_receiver::get_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 240 · function

```
awaitable boost::cobalt::detail::task_receiver::get_awaitable()
```

AST · строки 240–240

```
240 Возвращает awaitable{this}
```

<a id="sym-1626835"></a>

## boost::cobalt::detail::task_receiver::interrupt_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 243 · function

```
void boost::cobalt::detail::task_receiver::interrupt_await()
```

AST · строки 243–247

```
245 Записывает в exception значение detached_exception()
246 Вызывает awaited_from.release().resume()
```

<a id="sym-1626836"></a>

## boost::cobalt::detail::task_value_holder::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 250 · function

```
void boost::cobalt::detail::task_value_holder::return_void()
```

AST · строки 250–253

```
252 Вызывает static_cast<task_receiver<void>*>(this)->set_done()
```

<a id="sym-1626837"></a>

## boost::cobalt::detail::task_promise_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 259 · function

```
void boost::cobalt::detail::task_promise_result::return_value(Return && ret)
```

AST · строки 259–263

```
261 Если (receiver)
262   Вызывает receiver->return_value(std::move(ret))
```

<a id="sym-1626838"></a>

## boost::cobalt::detail::task_promise_result::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 264 · function

```
void boost::cobalt::detail::task_promise_result::return_value(const Return & ret)
```

AST · строки 264–268

```
266 Если (receiver)
267   Вызывает receiver->return_value(ret)
```

<a id="sym-1626839"></a>

## boost::cobalt::detail::task_promise_result::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 275 · function

```
void boost::cobalt::detail::task_promise_result::return_void()
```

AST · строки 275–279

```
277 Если (receiver)
278   Вызывает receiver->return_void()
```

<a id="sym-1626840"></a>

## boost::cobalt::detail::task_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 302 · function

```
task<Return> boost::cobalt::detail::task_promise::get_return_object()
```

AST · строки 302–305

```
304 Возвращает task<Return>{this}
```

<a id="sym-1626841"></a>

## boost::cobalt::detail::task_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 312 · function

```
const executor_type & boost::cobalt::detail::task_promise::get_executor() const
```

Границы Ctags · строки 312–318

```
314 Если (!exec)
315   Вызывает detail::throw_bad_executor()
316 Вызывает BOOST_ASSERT(exec_)
317 Возвращает *exec_
```

<a id="sym-1626842"></a>

## boost::cobalt::detail::task_promise::task_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 321 · function

```
boost::cobalt::detail::task_promise::task_promise(Args &...args)
```

Границы Ctags · строки 321–327

```
326 Вызывает this->reset_cancellation_source(signal.slot())
```

<a id="sym-1626843"></a>

## boost::cobalt::detail::task_promise::initial_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 333 · function

```
bool boost::cobalt::detail::task_promise::initial_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 333–333

```
333 Возвращает false
```

<a id="sym-1626844"></a>

## boost::cobalt::detail::task_promise::initial_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 334 · function

```
void boost::cobalt::detail::task_promise::initial_awaitable::await_suspend(std::coroutine_handle<>)
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1626845"></a>

## boost::cobalt::detail::task_promise::initial_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 336 · function

```
void boost::cobalt::detail::task_promise::initial_awaitable::await_resume()
```

Выполняет присваивание promise->started из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в promise->started значение true
```

<a id="sym-1626846"></a>

## boost::cobalt::detail::task_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 342 · function

```
auto boost::cobalt::detail::task_promise::initial_suspend()
```

AST · строки 342–346

```
345 Возвращает initial_awaitable{this}
```

<a id="sym-1626847"></a>

## boost::cobalt::detail::task_promise::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 351 · function

```
bool boost::cobalt::detail::task_promise::final_awaitable::await_ready() const
```

AST · строки 351–354

```
353 Возвращает promise->receiver && promise->receiver->awaited_from.get() == nullptr
```

<a id="sym-1626848"></a>

## boost::cobalt::detail::task_promise::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 357 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::task_promise::final_awaitable::await_suspend(std::coroutine_handle<task_promise> h)
```

AST · строки 357–374

```
359 Объявляет — std::coroutine_handle<void> res = std::noop_coroutine();
360 Если (promise->receiver && promise->receiver->awaited_from.get() != nullptr)
361   Записывает в res значение promise->receiver->awaited_from.release()
364 Если (auto & rec = h.promise().receiver; rec != nullptr)
366   Если (!rec->done && !rec->exception)
367     Записывает в rec->exception значение completed_unexpected()
368   Вызывает rec->set_done()
369   Вызывает rec->awaited_from.reset(nullptr)
370   Записывает в rec значение nullptr
372 Вызывает detail::self_destroy(h)
373 Возвращает res
```

<a id="sym-1626849"></a>

## boost::cobalt::detail::task_promise::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 376 · function

```
void boost::cobalt::detail::task_promise::final_awaitable::await_resume()
```

AST · строки 376–378

```
377 Пустое тело функции.
```

<a id="sym-1626850"></a>

## boost::cobalt::detail::task_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 381 · function

```
auto boost::cobalt::detail::task_promise::final_suspend()
```

AST · строки 381–384

```
383 Возвращает final_awaitable{this}
```

<a id="sym-1626851"></a>

## boost::cobalt::detail::task_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 386 · function

```
void boost::cobalt::detail::task_promise::unhandled_exception()
```

AST · строки 386–392

```
388 Если (this->receiver)
389   Вызывает this->receiver->unhandled_exception()
390 Иначе
391   Выбрасывает исключение — throw ;
```

<a id="sym-1626852"></a>

## boost::cobalt::detail::task_promise::~task_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/task.hpp, строка 394 · function

```
boost::cobalt::detail::task_promise::~task_promise()
```

AST · строки 394–403

```
396 Если (this->receiver)
398   Если (!this->receiver->done && !this->receiver->exception)
399     Записывает в this->receiver->exception значение completed_unexpected()
400   Вызывает this->receiver->set_done()
401   Вызывает this->receiver->awaited_from.reset(nullptr)
```

<a id="sym-1626853"></a>

## boost::cobalt::detail::extract_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/this_thread.hpp, строка 20 · function

```
executor boost::cobalt::detail::extract_executor(executor exec)
```

AST · строки 20–20

```
20 Возвращает exec
```

<a id="sym-1626854"></a>

## boost::cobalt::detail::extract_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/this_thread.hpp, строка 24 · prototype

```
BOOST_COBALT_DECL executor boost::cobalt::detail::extract_executor(asio::any_io_executor exec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1627.md#sym-1626855)

<a id="sym-1626855"></a>

## boost::cobalt::detail::get_executor_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/this_thread.hpp, строка 28 · function

```
executor boost::cobalt::detail::get_executor_from_args(Args &&...args)
```

AST · строки 28–36

```
30 Операция — using args_type = mp11::mp_list<std::decay_t<Args>...>;
31 Объявляет — constexpr static auto I = mp11::mp_find<args_type, asio::executor_arg_t>::value;
32 Если (sizeof...(Args) == I)
33   Возвращает this_thread::get_executor()
34 Иначе
35   Возвращает extract_executor(std::get<I + 1u>(std::tie(args...)))
```

<a id="sym-1626856"></a>

## boost::cobalt::detail::get_memory_resource_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/this_thread.hpp, строка 40 · function

```
pmr::memory_resource * boost::cobalt::detail::get_memory_resource_from_args(Args &&...args)
```

AST · строки 40–48

```
42 Операция — using args_type = mp11::mp_list<std::decay_t<Args>...>;
43 Объявляет — constexpr static auto I = mp11::mp_find<args_type, std::allocator_arg_t>::value;
44 Если (sizeof...(Args) == I)
45   Возвращает this_thread::get_default_resource()
46 Иначе
47   Возвращает std::get<I + 1u>(std::tie(args...)).resource()
```

<a id="sym-1626857"></a>

## boost::cobalt::detail::get_memory_resource_from_args_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/this_thread.hpp, строка 51 · function

```
pmr::memory_resource * boost::cobalt::detail::get_memory_resource_from_args_global(Args &&...args)
```

AST · строки 51–59

```
53 Операция — using args_type = mp11::mp_list<std::decay_t<Args>...>;
54 Объявляет — constexpr static auto I = mp11::mp_find<args_type, std::allocator_arg_t>::value;
55 Если (sizeof...(Args) == I)
56   Возвращает pmr::get_default_resource()
57 Иначе
58   Возвращает std::get<I + 1u>(std::tie(args...)).resource()
```

<a id="sym-1626858"></a>

## boost::cobalt::detail::thread_promise::thread_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 62 · prototype

```
BOOST_COBALT_DECL boost::cobalt::detail::thread_promise::thread_promise()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626859"></a>

## boost::cobalt::detail::thread_promise::initial_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 66 · function

```
bool boost::cobalt::detail::thread_promise::initial_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1626860"></a>

## boost::cobalt::detail::thread_promise::initial_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 67 · function

```
void boost::cobalt::detail::thread_promise::initial_awaitable::await_suspend(std::coroutine_handle<thread_promise> h)
```

AST · строки 67–70

```
69 Вызывает h.promise().mtx.unlock()
```

<a id="sym-1626861"></a>

## boost::cobalt::detail::thread_promise::initial_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 72 · function

```
void boost::cobalt::detail::thread_promise::initial_awaitable::await_resume()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1626862"></a>

## boost::cobalt::detail::thread_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 75 · function

```
auto boost::cobalt::detail::thread_promise::initial_suspend()
```

AST · строки 75–78

```
77 Возвращает initial_awaitable{}
```

<a id="sym-1626863"></a>

## boost::cobalt::detail::thread_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 79 · function

```
std::suspend_never boost::cobalt::detail::thread_promise::final_suspend()
```

AST · строки 79–83

```
81 Вызывает wexec_.reset()
82 Возвращает {}
```

<a id="sym-1626864"></a>

## boost::cobalt::detail::thread_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 86 · function

```
void boost::cobalt::detail::thread_promise::unhandled_exception()
```

AST · строки 86–86

```
86 Выбрасывает исключение — throw;
```

<a id="sym-1626865"></a>

## boost::cobalt::detail::thread_promise::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 88 · function

```
void boost::cobalt::detail::thread_promise::return_void()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1626866"></a>

## boost::cobalt::detail::thread_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 91 · function

```
const executor_type & boost::cobalt::detail::thread_promise::get_executor() const
```

Границы Ctags · строки 91–91

```
91 Возвращает *exec_
```

<a id="sym-1626867"></a>

## boost::cobalt::detail::thread_promise::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 98 · function

```
allocator_type boost::cobalt::detail::thread_promise::get_allocator() const
```

Возвращает результат allocator_type с аргументами resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает allocator_type(resource)
```

<a id="sym-1626868"></a>

## boost::cobalt::detail::thread_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 109 · prototype

```
BOOST_COBALT_DECL boost::cobalt::thread boost::cobalt::detail::thread_promise::get_return_object()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626869"></a>

## boost::cobalt::detail::thread_promise::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 111 · function

```
void boost::cobalt::detail::thread_promise::set_executor(asio::io_context::executor_type exec)
```

AST · строки 111–115

```
113 Вызывает wexec_.emplace(exec)
114 Вызывает exec_.emplace(exec)
```

<a id="sym-1626870"></a>

## boost::cobalt::detail::thread_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 128 · function

```
bool boost::cobalt::detail::thread_awaitable::await_ready(const boost::source_location & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 128–134

```
130 Если (state_ == nullptr)
131   Вызывает boost::throw_exception(std::invalid_argument("Thread expired"), loc)
132 Объявляет — std::lock_guard<std::mutex> lock{state_->mtx};
133 Возвращает state_->done
```

<a id="sym-1626871"></a>

## boost::cobalt::detail::thread_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 137 · function

```
bool boost::cobalt::detail::thread_awaitable::await_suspend(std::coroutine_handle<Promise> h)
```

AST · строки 137–164

```
139 Вызывает BOOST_ASSERT(state_)
141 Объявляет — std::lock_guard<std::mutex> lock{state_->mtx};
142 Если (state_->done)
143   Возвращает false
145 Если (requires (Promise p) {p.get_cancellation_slot();})
146   Если ((cl = h.promise().get_cancellation_slot()).is_connected())
148     Вызывает cl.assign( [st = state_](asio::cancellation_type type) { std::lock_guard<std::mutex> lock{st->mtx}; asio::post(st->ctx, [st, type] { BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, __func__)); st->signal.emit(type); }); })
162 Вызывает state_->waitor.emplace(h, res)
163 Возвращает true
```

<a id="sym-1626872"></a>

## boost::cobalt::detail::thread_awaitable::await_suspend::__anon7a7f861e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 150 · function

```
boost::cobalt::detail::thread_awaitable::await_suspend::__anon7a7f861e0102(asio::cancellation_type type)
```

Лямбда AST · строки 150–158

```
149 Захват лямбды — [st = state_]
151 Объявляет — std::lock_guard<std::mutex> lock{st->mtx};
152 Вызывает asio::post(st->ctx, [st, type] { BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, __func__)); st->signal.emit(type); })
```

<a id="sym-1626873"></a>

## boost::cobalt::detail::thread_awaitable::await_suspend::__anon7a7f861e0102::__anon7a7f861e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 154 · function

```
boost::cobalt::detail::thread_awaitable::await_suspend::__anon7a7f861e0102::__anon7a7f861e0202
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [st, type]
155 Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, __func__))
156 Вызывает st->signal.emit(type)
```

<a id="sym-1626874"></a>

## boost::cobalt::detail::thread_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 166 · function

```
void boost::cobalt::detail::thread_awaitable::await_resume()
```

AST · строки 166–176

```
168 Если (cl.is_connected())
169   Вызывает cl.clear()
170 Если (thread_)
171   Вызывает thread_->join()
172 Если (!res)
173   Завершает вызов без значения
174 Если (auto ee = std::get<0>(*res))
175   Вызывает std::rethrow_exception(ee)
```

<a id="sym-1626875"></a>

## boost::cobalt::detail::thread_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 178 · function

```
system::result<void,std::exception_ptr> boost::cobalt::detail::thread_awaitable::await_resume(const as_result_tag &)
```

AST · строки 178–190

```
180 Если (cl.is_connected())
181   Вызывает cl.clear()
182 Если (thread_)
183   Вызывает thread_->join()
184 Если (!res)
185   Возвращает {system::in_place_value}
186 Если (auto ee = std::get<0>(*res))
187   Возвращает {system::in_place_error, std::move(ee)}
189 Возвращает {system::in_place_value}
```

<a id="sym-1626876"></a>

## boost::cobalt::detail::thread_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 192 · function

```
std::tuple<std::exception_ptr> boost::cobalt::detail::thread_awaitable::await_resume(const as_tuple_tag &)
```

AST · строки 192–200

```
194 Если (cl.is_connected())
195   Вызывает cl.clear()
196 Если (thread_)
197   Вызывает thread_->join()
199 Возвращает std::get<0>(*res)
```

<a id="sym-1626877"></a>

## boost::cobalt::detail::thread_awaitable::thread_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 202 · function

```
boost::cobalt::detail::thread_awaitable::thread_awaitable(std::shared_ptr<detail::thread_state> state)
```

AST · строки 202–203

```
203 Инициализирует — : state_(std::move(state))
203 Пустое тело функции.
```

<a id="sym-1626878"></a>

## boost::cobalt::detail::thread_awaitable::thread_awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/thread.hpp, строка 205 · function

```
boost::cobalt::detail::thread_awaitable::thread_awaitable(std::thread thread,std::shared_ptr<detail::thread_state> state)
```

AST · строки 205–207

```
207 Инициализирует — : thread_(std::move(thread)), state_(std::move(state))
207 Пустое тело функции.
```

<a id="sym-1626879"></a>

## boost::cobalt::detail::variadic_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 28 · function

```
std::size_t boost::cobalt::detail::variadic_first(std::size_t=0u)
```

AST · строки 28–31

```
30 Возвращает std::numeric_limits<std::size_t>::max()
```

<a id="sym-1626880"></a>

## boost::cobalt::detail::variadic_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 35 · function

```
std::size_t boost::cobalt::detail::variadic_first(std::size_t pos=0u)
```

AST · строки 35–41

```
37 Если (std::is_same_v<std::decay_t<First>, T>)
38   Возвращает pos
39 Иначе
40   Возвращает variadic_first<T, Args...>(pos+1)
```

<a id="sym-1626881"></a>

## boost::cobalt::detail::get_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 49 · function

```
requires (Idx<=sizeof...(Args))decltype(auto) boost::cobalt::detail::get_variadic(First && first,Args &&...args)
```

AST · строки 49–55

```
51 Если (Idx == 0u)
52   Возвращает static_cast<First>(first)
53 Иначе
54   Возвращает get_variadic<Idx-1u>(static_cast<Args>(args)...)
```

<a id="sym-1626882"></a>

## boost::cobalt::detail::get_last_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 93 · function

```
decltype(auto) boost::cobalt::detail::get_last_variadic(First && first)
```

AST · строки 93–96

```
95 Возвращает first
```

<a id="sym-1626883"></a>

## boost::cobalt::detail::get_last_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 99 · function

```
decltype(auto) boost::cobalt::detail::get_last_variadic(First &&,Args &&...args)
```

AST · строки 99–102

```
101 Возвращает get_last_variadic(static_cast<Args>(args)...)
```

<a id="sym-1626884"></a>

## boost::cobalt::detail::get_resume_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 105 · function

```
system::result<decltype(aw.await_resume ()) ,std::exception_ptr> boost::cobalt::detail::get_resume_result(Awaitable & aw)
```

AST с фрагментами · строки 105–123

```
107 Операция — using type = decltype(aw.await_resume());
108 Фрагмент с неоднозначным синтаксисом — BOOST_TRY { if constexpr (std::is_void_v<type>) { aw.await_resume()
112 Операция — ;
113 Возвращает {}
```

<a id="sym-1626885"></a>

## boost::cobalt::detail::self_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 128 · prototype

```
BOOST_COBALT_DECL void boost::cobalt::detail::self_destroy(std::coroutine_handle<void> h,const cobalt::executor & exec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626886"></a>

## boost::cobalt::detail::self_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 131 · function

```
void boost::cobalt::detail::self_destroy(std::coroutine_handle<T> h)
```

AST · строки 131–137

```
133 Если (requires {h.promise().get_executor();})
134   Вызывает self_destroy(h, h.promise().get_executor())
135 Иначе
136   Вызывает self_destroy(h, this_thread::get_executor())
```

<a id="sym-1626887"></a>

## boost::cobalt::detail::self_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 142 · function

```
void boost::cobalt::detail::self_destroy(std::coroutine_handle<T> h)
```

Передаёт управление h.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает h.destroy()
```

<a id="sym-1626888"></a>

## boost::cobalt::detail::self_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/util.hpp, строка 148 · function

```
void boost::cobalt::detail::self_destroy(std::coroutine_handle<T> h,const Executor &)
```

Передаёт управление h.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает h.destroy()
```

<a id="sym-1626889"></a>

## boost::cobalt::detail::race_wrapper::race_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 26 · function

```
boost::cobalt::detail::race_wrapper::race_wrapper(std::list<promise<void>> & waitables)
```

AST · строки 26–28

```
26 Инициализирует — : waitables_(waitables)
27 Пустое тело функции.
```

<a id="sym-1626890"></a>

## boost::cobalt::detail::race_wrapper::awaitable_type::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 33 · function

```
bool boost::cobalt::detail::race_wrapper::awaitable_type::await_ready()
```

AST · строки 33–39

```
35 Если (waitables_.empty())
36   Возвращает true
37 Иначе
38   Возвращает impl_->await_ready()
```

<a id="sym-1626891"></a>

## boost::cobalt::detail::race_wrapper::awaitable_type::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 42 · function

```
auto boost::cobalt::detail::race_wrapper::awaitable_type::await_suspend(std::coroutine_handle<Promise> h)
```

Возвращает результат impl_->await_suspend с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает impl_->await_suspend(h)
```

<a id="sym-1626892"></a>

## boost::cobalt::detail::race_wrapper::awaitable_type::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 47 · function

```
void boost::cobalt::detail::race_wrapper::awaitable_type::await_resume()
```

AST · строки 47–54

```
49 Если (waitables_.empty())
50   Завершает вызов без значения
51 Объявляет — auto idx = impl_->await_resume();
52 Если (idx != std::numeric_limits<std::size_t>::max())
53   Вызывает waitables_.erase(std::next(waitables_.begin(), idx))
```

<a id="sym-1626893"></a>

## boost::cobalt::detail::race_wrapper::awaitable_type::awaitable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 56 · function

```
boost::cobalt::detail::race_wrapper::awaitable_type::awaitable_type(std::list<promise<void>> & waitables)
```

AST · строки 56–60

```
56 Инициализирует — : waitables_(waitables)
58 Если (!waitables_.empty())
59   Вызывает impl_.emplace(waitables_, random_)
```

<a id="sym-1626894"></a>

## boost::cobalt::detail::race_wrapper::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 68 · function

```
awaitable_type boost::cobalt::detail::race_wrapper::operator co_await()
```

Возвращает результат awaitable_type с аргументами waitables_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает awaitable_type(waitables_)
```

<a id="sym-1626895"></a>

## boost::cobalt::detail::gather_wrapper::gather_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 79 · function

```
boost::cobalt::detail::gather_wrapper::gather_wrapper(std::list<promise<void>> & waitables)
```

AST · строки 79–81

```
79 Инициализирует — : waitables_(waitables)
80 Пустое тело функции.
```

<a id="sym-1626896"></a>

## boost::cobalt::detail::gather_wrapper::awaitable_type::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 85 · function

```
bool boost::cobalt::detail::gather_wrapper::awaitable_type::await_ready()
```

AST · строки 85–91

```
87 Если (waitables_.empty())
88   Возвращает true
89 Иначе
90   Возвращает impl_->await_ready()
```

<a id="sym-1626897"></a>

## boost::cobalt::detail::gather_wrapper::awaitable_type::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 94 · function

```
auto boost::cobalt::detail::gather_wrapper::awaitable_type::await_suspend(std::coroutine_handle<Promise> h)
```

Возвращает результат impl_->await_suspend с аргументами h. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает impl_->await_suspend(h)
```

<a id="sym-1626898"></a>

## boost::cobalt::detail::gather_wrapper::awaitable_type::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 99 · function

```
void boost::cobalt::detail::gather_wrapper::awaitable_type::await_resume()
```

AST · строки 99–106

```
101 Если (waitables_.empty())
102   Завершает вызов без значения
103 Вызывает BOOST_ASSERT(impl_)
104 Вызывает impl_->await_resume()
105 Вызывает waitables_.clear()
```

<a id="sym-1626899"></a>

## boost::cobalt::detail::gather_wrapper::awaitable_type::awaitable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 108 · function

```
boost::cobalt::detail::gather_wrapper::awaitable_type::awaitable_type(std::list<promise<void>> & waitables)
```

AST · строки 108–112

```
108 Инициализирует — : waitables_(waitables)
110 Если (!waitables_.empty())
111   Вызывает impl_.emplace(waitables_)
```

<a id="sym-1626900"></a>

## boost::cobalt::detail::gather_wrapper::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wait_group.hpp, строка 118 · function

```
awaitable_type boost::cobalt::detail::gather_wrapper::operator co_await()
```

Возвращает результат awaitable_type с аргументами waitables_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает awaitable_type(waitables_)
```

<a id="sym-1626901"></a>

## boost::cobalt::detail::with_impl::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 21 · function

```
bool boost::cobalt::detail::with_impl::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1626902"></a>

## boost::cobalt::detail::with_impl::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 24 · prototype

```
std::coroutine_handle<promise_type> boost::cobalt::detail::with_impl::await_suspend(std::coroutine_handle<Promise> h)
```

[Разбор связанной реализации](symbols-1627.md#sym-1626920)

<a id="sym-1626903"></a>

## boost::cobalt::detail::with_impl::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 25 · prototype

```
T boost::cobalt::detail::with_impl::await_resume()
```

[Разбор связанной реализации](symbols-1627.md#sym-1626918)

<a id="sym-1626904"></a>

## boost::cobalt::detail::with_impl::with_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 28 · function

```
boost::cobalt::detail::with_impl::with_impl(promise_type & promise)
```

AST · строки 28–28

```
28 Инициализирует — : promise(promise)
28 Пустое тело функции.
```

<a id="sym-1626905"></a>

## boost::cobalt::detail::with_promise_value::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 37 · function

```
void boost::cobalt::detail::with_promise_value::return_value(std::optional<T> && value)
```

AST · строки 37–41

```
39 Если (value)
40   Вызывает result.emplace(std::move(*value))
```

<a id="sym-1626906"></a>

## boost::cobalt::detail::with_promise_value::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 43 · function

```
T boost::cobalt::detail::with_promise_value::get_result()
```

AST · строки 43–46

```
45 Возвращает std::move(result).value()
```

<a id="sym-1626907"></a>

## boost::cobalt::detail::with_promise_value::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 52 · function

```
void boost::cobalt::detail::with_promise_value::return_void()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1626908"></a>

## boost::cobalt::detail::with_promise_value::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 53 · function

```
void boost::cobalt::detail::with_promise_value::get_result()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1626909"></a>

## boost::cobalt::detail::with_impl::promise_type::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 68 · function

```
const executor_type & boost::cobalt::detail::with_impl::promise_type::get_executor() const
```

Границы Ctags · строки 68–68

```
68 Возвращает *exec
```

<a id="sym-1626910"></a>

## boost::cobalt::detail::with_impl::promise_type::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 71 · function

```
with_impl boost::cobalt::detail::with_impl::promise_type::get_return_object()
```

AST · строки 71–74

```
73 Возвращает with_impl{*this}
```

<a id="sym-1626911"></a>

## boost::cobalt::detail::with_impl::promise_type::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 77 · function

```
void boost::cobalt::detail::with_impl::promise_type::unhandled_exception()
```

AST · строки 77–80

```
79 Записывает в e значение std::current_exception()
```

<a id="sym-1626912"></a>

## boost::cobalt::detail::with_impl::promise_type::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 82 · function

```
std::suspend_always boost::cobalt::detail::with_impl::promise_type::initial_suspend()
```

AST · строки 82–82

```
82 Возвращает {}
```

<a id="sym-1626913"></a>

## boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 88 · function

```
bool boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1626914"></a>

## boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 93 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_suspend(std::coroutine_handle<promise_type> h)
```

AST · строки 93–96

```
95 Возвращает std::coroutine_handle<void>::from_address(h.promise().awaited_from.address())
```

<a id="sym-1626915"></a>

## boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 98 · function

```
void boost::cobalt::detail::with_impl::promise_type::final_awaitable::await_resume()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-1626916"></a>

## boost::cobalt::detail::with_impl::promise_type::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 103 · function

```
auto boost::cobalt::detail::with_impl::promise_type::final_suspend()
```

AST · строки 103–106

```
105 Возвращает final_awaitable{this}
```

<a id="sym-1626917"></a>

## boost::cobalt::detail::with_impl::promise_type::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 108 · function

```
cancellation_slot_type boost::cobalt::detail::with_impl::promise_type::get_cancellation_slot() const
```

AST · строки 108–108

```
108 Возвращает slot_
```

<a id="sym-1626918"></a>

## boost::cobalt::detail::with_impl::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 116 · function

```
T boost::cobalt::detail::with_impl::await_resume()
```

AST · строки 116–125

```
118 Объявляет — auto e = promise.e;
119 Объявляет — auto res = std::move(promise.get_result());
120 Вызывает std::coroutine_handle<promise_type>::from_promise(promise).destroy()
121 Если (e)
122   Вызывает std::rethrow_exception(e)
124 Возвращает std::move(res)
```

<a id="sym-1626919"></a>

## boost::cobalt::detail::with_impl::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 128 · function

```
void boost::cobalt::detail::with_impl::await_resume()
```

AST · строки 128–134

```
130 Объявляет — auto e = promise.e;
131 Вызывает std::coroutine_handle<promise_type>::from_promise(promise).destroy()
132 Если (e)
133   Вызывает std::rethrow_exception(e)
```

<a id="sym-1626920"></a>

## boost::cobalt::detail::with_impl::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/with.hpp, строка 138 · function

```
std::coroutine_handle<promise_type> boost::cobalt::detail::with_impl::await_suspend(std::coroutine_handle<Promise> h)
```

AST · строки 138–150

```
140 Если (requires (Promise p) {p.get_executor();})
141   Вызывает promise.exec.emplace(h.promise().get_executor())
142 Иначе
143   Вызывает promise.exec.emplace(this_thread::get_executor())
145 Если (requires (Promise p) {p.get_cancellation_slot();})
146   Записывает в promise.slot_ значение h.promise().get_cancellation_slot()
148 Записывает в promise.awaited_from значение h
149 Возвращает std::coroutine_handle<promise_type>::from_promise(promise)
```

<a id="sym-1626921"></a>

## boost::cobalt::detail::partial_promise_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 29 · function

```
void * boost::cobalt::detail::partial_promise_base::operator new(const std::size_t size,CompletionToken & token)
```

AST · строки 29–34

```
33 Возвращает allocate_coroutine(size, asio::get_associated_allocator(token))
```

<a id="sym-1626922"></a>

## boost::cobalt::detail::partial_promise_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 37 · function

```
void * boost::cobalt::detail::partial_promise_base::operator new(const std::size_t size,Executor &,CompletionToken & token)
```

AST · строки 37–42

```
41 Возвращает allocate_coroutine(size, asio::get_associated_allocator(token))
```

<a id="sym-1626923"></a>

## boost::cobalt::detail::partial_promise_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 44 · function

```
void boost::cobalt::detail::partial_promise_base::operator delete(void * raw,const std::size_t size)
```

AST · строки 44–47

```
46 Вызывает deallocate_coroutine<Allocator>(raw, size)
```

<a id="sym-1626924"></a>

## boost::cobalt::detail::partial_promise_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 49 · function

```
void boost::cobalt::detail::partial_promise_base::operator delete(void * raw)
```

AST · строки 49–52

```
51 Вызывает deallocate_coroutine<Allocator>(raw)
```

<a id="sym-1626925"></a>

## boost::cobalt::detail::partial_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 69 · function

```
auto boost::cobalt::detail::partial_promise::initial_suspend()
```

Возвращает результат std::suspend_always без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает std::suspend_always()
```

<a id="sym-1626926"></a>

## boost::cobalt::detail::partial_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 74 · function

```
auto boost::cobalt::detail::partial_promise::final_suspend()
```

Возвращает результат std::suspend_never без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает std::suspend_never()
```

<a id="sym-1626927"></a>

## boost::cobalt::detail::partial_promise::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 79 · function

```
void boost::cobalt::detail::partial_promise::return_void()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1626928"></a>

## boost::cobalt::detail::post_coroutine_promise::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 86 · function

```
auto boost::cobalt::detail::post_coroutine_promise::yield_value(CompletionToken cpl)
```

AST · строки 86–107

```
88 Операция — struct awaitable_t { CompletionToken cpl; constexpr bool await_ready() noexcept { return false; } BOOST_NOINLINE auto await_suspend(std::coroutine_handle<void> h) noexcept { auto c = std::move(cpl); if (this_thread::has_executor()) detail::self_destroy(h, asio::get_associated_executor(c, this_thread::get_executor())); else detail::self_destroy(h, asio::get_associated_executor(c)); asio::post(std::move(c)); } constexpr void await_resume() noexcept {} }
106 Возвращает awaitable_t{std::move(cpl)}
```

<a id="sym-1626929"></a>

## boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 91 · function

```
bool boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1626930"></a>

## boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 93 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_suspend(std::coroutine_handle<void> h)
```

AST · строки 93–102

```
95 Объявляет — auto c = std::move(cpl);
96 Если (this_thread::has_executor())
97   Вызывает detail::self_destroy(h, asio::get_associated_executor(c, this_thread::get_executor()))
98 Иначе
99   Вызывает detail::self_destroy(h, asio::get_associated_executor(c))
101 Вызывает asio::post(std::move(c))
```

<a id="sym-1626931"></a>

## boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 104 · function

```
void boost::cobalt::detail::post_coroutine_promise::yield_value::awaitable_t::await_resume()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1626932"></a>

## boost::cobalt::detail::post_coroutine_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 109 · function

```
std::coroutine_handle<post_coroutine_promise<Allocator>> boost::cobalt::detail::post_coroutine_promise::get_return_object()
```

AST · строки 109–112

```
111 Возвращает std::coroutine_handle<post_coroutine_promise<Allocator>>::from_promise(*this)
```

<a id="sym-1626933"></a>

## boost::cobalt::detail::post_coroutine_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 114 · function

```
void boost::cobalt::detail::post_coroutine_promise::unhandled_exception()
```

AST · строки 114–118

```
116 Вызывает detail::self_destroy(std::coroutine_handle<post_coroutine_promise<Allocator>>::from_promise(*this))
117 Выбрасывает исключение — throw;
```

<a id="sym-1626934"></a>

## boost::cobalt::detail::post_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 141 · function

```
std::coroutine_handle<post_coroutine_promise<asio::associated_allocator_t<CompletionToken>>> boost::cobalt::detail::post_coroutine(CompletionToken token)
```

AST · строки 141–145

```
144 Операция — co_yield std::move(token);
```

<a id="sym-1626935"></a>

## boost::cobalt::detail::post_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 148 · function

```
std::coroutine_handle<post_coroutine_promise<asio::associated_allocator_t<CompletionToken>>> boost::cobalt::detail::post_coroutine(Executor exec,CompletionToken token)
```

AST · строки 148–152

```
151 Операция — co_yield asio::bind_executor(exec, std::move(token));
```

<a id="sym-1626936"></a>

## boost::cobalt::detail::post_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/detail/wrapper.hpp, строка 155 · function

```
std::coroutine_handle<post_coroutine_promise<asio::associated_allocator_t<CompletionToken>>> boost::cobalt::detail::post_coroutine(Context & ctx,CompletionToken token)
```

AST · строки 155–159

```
158 Операция — co_yield asio::bind_executor(ctx.get_executor(), std::move(token));
```

<a id="sym-1626937"></a>

## boost::cobalt::cobalt_category_t::cobalt_category_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 27 · function

```
boost::cobalt::cobalt_category_t::cobalt_category_t()
```

AST · строки 27–27

```
27 Инициализирует — : system::error_category(0x7d4c7b49d8a4fdull)
27 Пустое тело функции.
```

<a id="sym-1626938"></a>

## boost::cobalt::cobalt_category_t::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 30 · function

```
std::string boost::cobalt::cobalt_category_t::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–34

```
33 Возвращает message(ev, nullptr, 0u)
```

<a id="sym-1626939"></a>

## boost::cobalt::cobalt_category_t::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 35 · function

```
char const * boost::cobalt::cobalt_category_t::message(int ev,char *,std::size_t) const
```

AST · строки 35–54

```
37 Выбор ветви — switch (static_cast<error>(ev))
39   Ветка error::moved_from
40     Возвращает "moved from"
41   Ветка error::detached
42     Возвращает "detached"
43   Ветка error::completed_unexpected
44     Возвращает "completed unexpected"
45   Ветка error::wait_not_ready
46     Возвращает "wait not ready"
47   Ветка error::already_awaited
48     Возвращает "already awaited"
49   Ветка error::allocation_failed
50     Возвращает "allocation failed"
51   Ветка default
52     Возвращает "unknown cobalt error"
```

<a id="sym-1626940"></a>

## boost::cobalt::cobalt_category_t::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 56 · function

```
const char * boost::cobalt::cobalt_category_t::name() const
```

AST · строки 56–59

```
58 Возвращает "boost.cobalt"
```

<a id="sym-1626941"></a>

## boost::cobalt::cobalt_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 62 · prototype

```
BOOST_COBALT_DECL system::error_category & boost::cobalt::cobalt_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1626942"></a>

## boost::cobalt::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/error.hpp, строка 63 · prototype

```
BOOST_COBALT_DECL system::error_code boost::cobalt::make_error_code(error e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626943"></a>

## boost::cobalt::detail::composition_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 25 · function

```
void boost::cobalt::detail::composition_promise::get_return_object()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1626944"></a>

## boost::cobalt::detail::composition_promise::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 34 · function

```
allocator_type boost::cobalt::detail::composition_promise::get_allocator() const
```

Возвращает результат handler.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает handler.get_allocator()
```

<a id="sym-1626945"></a>

## boost::cobalt::detail::composition_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 43 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::composition_promise::await_transform(asio::deferred_async_operation<void (Args_...),Initiation,InitArgs...> op_)
```

AST с фрагментами · строки 43–66

```
45 Операция — struct deferred_op : op<Args_...> { asio::deferred_async_operation<void(Args_...), Initiation, InitArgs...> op_; deferred_op(asio::deferred_async_operation<void(Args_...), Initiation, InitArgs...> op_, resource_type * resource) : op_(std::move(op_)), resource(resource) {} void initiate(cobalt::completion_handler<Args_...> complete) override { std::move(op_)(std::move(complete)); } resource_type * resource; typename op<Args_...>::awaitable_base operator co_await() { return static_cast<op<Args_...>&&>(*this).operator co_await().replace_resource(this->resource); } }
65 Возвращает cobalt::as_tuple(deferred_op{std::move(op_), handler.get_allocator().resource()})
```

<a id="sym-1626946"></a>

## boost::cobalt::detail::composition_promise::await_transform::deferred_op::deferred_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 48 · function

```
boost::cobalt::detail::composition_promise::await_transform::deferred_op::deferred_op(asio::deferred_async_operation<void (Args_...),Initiation,InitArgs...> op_,resource_type * resource)
```

AST · строки 48–50

```
50 Инициализирует — : op_(std::move(op_)), resource(resource)
50 Пустое тело функции.
```

<a id="sym-1626947"></a>

## boost::cobalt::detail::composition_promise::await_transform::deferred_op::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 52 · function

```
void boost::cobalt::detail::composition_promise::await_transform::deferred_op::initiate(cobalt::completion_handler<Args_...> complete)
```

AST · строки 52–55

```
54 Вызывает std::move(op_)(std::move(complete))
```

<a id="sym-1626948"></a>

## boost::cobalt::detail::composition_promise::await_transform::deferred_op::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 59 · function

```
op<Args_...>::awaitable_base boost::cobalt::detail::composition_promise::await_transform::deferred_op::operator co_await()
```

AST с фрагментами · строки 59–62

```
61 Возвращает static_cast<op<Args_...>&&>(*this).operator co_await().replace_resource(this->resource)
```

<a id="sym-1626949"></a>

## boost::cobalt::detail::composition_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 74 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::composition_promise::await_transform(Op && op_)
```

AST с фрагментами · строки 74–89

```
76 Операция — struct replacing_op { Op op; resource_type * resource; auto operator co_await() { return std::forward<Op>(op).operator co_await().replace_resource(this->resource); } }
88 Возвращает cobalt::as_tuple(replacing_op{std::forward<Op>(op_), handler.get_allocator().resource()})
```

<a id="sym-1626950"></a>

## boost::cobalt::detail::composition_promise::await_transform::replacing_op::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 82 · function

```
auto boost::cobalt::detail::composition_promise::await_transform::replacing_op::operator co_await()
```

AST с фрагментами · строки 82–85

```
84 Возвращает std::forward<Op>(op).operator co_await().replace_resource(this->resource)
```

<a id="sym-1626951"></a>

## boost::cobalt::detail::composition_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 93 · function

```
const executor & boost::cobalt::detail::composition_promise::get_executor() const
```

Возвращает результат handler.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает handler.get_executor()
```

<a id="sym-1626952"></a>

## boost::cobalt::detail::composition_promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 96 · function

```
void * boost::cobalt::detail::composition_promise::operator new(const std::size_t size,Ts &...args)
```

AST · строки 96–109

```
98 Операция — using tt = std::pair<resource_type *, std::size_t>;
101 Объявляет — constexpr auto block_size = sizeof(tt) / sizeof(std::max_align_t) + (sizeof(tt) % sizeof(std::max_align_t) ? 1 : 0);
105 Объявляет — auto res = std::get<sizeof... (Ts) - 1>(std::tie(args...)).get_allocator().resource();
106 Объявляет — const auto p = res->allocate(size + (block_size * sizeof(std::max_align_t)));
107 Операция — new (p) tt(res, size)
108 Возвращает static_cast<std::max_align_t*>(p) + block_size
```

<a id="sym-1626953"></a>

## boost::cobalt::detail::composition_promise::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 111 · function

```
void boost::cobalt::detail::composition_promise::operator delete(void * raw)
```

AST · строки 111–126

```
113 Операция — using tt = std::pair<resource_type *, std::size_t>;
116 Объявляет — constexpr auto block_size = sizeof(tt) / sizeof(std::max_align_t) + (sizeof(tt) % sizeof(std::max_align_t) ? 1 : 0);
119 Объявляет — const auto p = static_cast<std::max_align_t*>(raw) - block_size;
121 Объявляет — const auto tp = *reinterpret_cast<tt*>(p);
122 Объявляет — const auto res = tp.first;
123 Объявляет — const auto size = tp.second;
125 Вызывает res->deallocate(p, size + (block_size * sizeof(std::max_align_t)))
```

<a id="sym-1626954"></a>

## boost::cobalt::detail::composition_promise::composition_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 131 · function

```
boost::cobalt::detail::composition_promise::composition_promise(Ts &&...args)
```

AST · строки 131–134

```
131 Инициализирует — : handler(std::move(std::get<sizeof... (Ts) - 1>(std::tie(args...))))
132 Пустое тело функции.
```

<a id="sym-1626955"></a>

## boost::cobalt::detail::composition_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 136 · function

```
void boost::cobalt::detail::composition_promise::unhandled_exception()
```

AST · строки 136–136

```
136 Выбрасывает исключение — throw ;
```

<a id="sym-1626956"></a>

## boost::cobalt::detail::composition_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 137 · function

```
std::suspend_never boost::cobalt::detail::composition_promise::initial_suspend()
```

AST · строки 137–137

```
137 Возвращает {}
```

<a id="sym-1626957"></a>

## boost::cobalt::detail::composition_promise::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 139 · function

```
void boost::cobalt::detail::composition_promise::return_value(std::tuple<Args...> args)
```

AST · строки 139–142

```
141 Вызывает handler.result.emplace(std::move(args))
```

<a id="sym-1626958"></a>

## boost::cobalt::detail::composition_promise::final_awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 147 · function

```
bool boost::cobalt::detail::composition_promise::final_awaitable::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-1626959"></a>

## boost::cobalt::detail::composition_promise::final_awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 151 · function

```
BOOST_NOINLINE std::coroutine_handle<void> boost::cobalt::detail::composition_promise::final_awaitable::await_suspend(std::coroutine_handle<composition_promise> h)
```

AST · строки 151–157

```
153 Объявляет — auto exec = handler.get_executor();
154 Объявляет — auto ho = handler.self.release();
155 Вызывает detail::self_destroy(h, exec)
156 Возвращает ho
```

<a id="sym-1626960"></a>

## boost::cobalt::detail::composition_promise::final_awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 159 · function

```
void boost::cobalt::detail::composition_promise::final_awaitable::await_resume()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1626961"></a>

## boost::cobalt::detail::composition_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/composition.hpp, строка 163 · function

```
BOOST_NOINLINE auto boost::cobalt::detail::composition_promise::final_suspend()
```

AST · строки 163–166

```
165 Возвращает final_awaitable{std::move(handler)}
```

<a id="sym-1626962"></a>

## boost::cobalt::experimental::detail::context_frame::context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 37 · function

```
requires std::constructible_from<Promise,Args...> boost::cobalt::experimental::detail::context_frame::context_frame(Args &&...args)
```

AST · строки 37–37

```
37 Инициализирует — : frame<context_frame, Promise>(args...)
37 Пустое тело функции.
```

<a id="sym-1626963"></a>

## boost::cobalt::experimental::detail::context_frame::context_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 41 · function

```
requires (!std::constructible_from<Promise,Args...> && std::is_default_constructible_v<Promise>) boost::cobalt::experimental::detail::context_frame::context_frame(Args &&...)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1626964"></a>

## boost::cobalt::experimental::detail::context_frame::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 43 · function

```
void boost::cobalt::experimental::detail::context_frame::resume()
```

AST · строки 43–48

```
45 Записывает в callee значение std::move(callee).resume()
46 Если (auto af = std::exchange(after_resume, nullptr))
47   Вызывает af(this, after_resume_p)
```

<a id="sym-1626965"></a>

## boost::cobalt::experimental::detail::context_frame::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 49 · function

```
void boost::cobalt::experimental::detail::context_frame::destroy()
```

AST · строки 49–53

```
51 Объявляет — auto c = std::exchange(callee, {});
52 Вызывает this->~context_frame()
```

<a id="sym-1626966"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 56 · function

```
auto boost::cobalt::experimental::detail::context_frame::do_resume(void *)
```

AST · строки 56–64

```
58 Возвращает +[](context_frame * this_, void * p) { auto aw_ = static_cast<Awaitable*>(p); auto h = std::coroutine_handle<Promise>::from_address(this_) ; aw_->await_suspend(h); }
```

<a id="sym-1626967"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 59 · function

```
boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060102(context_frame * this_, void * p)
```

Лямбда AST · строки 59–63

```
58 Захват лямбды — []
60 Объявляет — auto aw_ = static_cast<Awaitable*>(p);
61 Объявляет — auto h = std::coroutine_handle<Promise>::from_address(this_) ;
62 Вызывает aw_->await_suspend(h)
```

<a id="sym-1626968"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 67 · function

```
auto boost::cobalt::experimental::detail::context_frame::do_resume(bool *)
```

AST · строки 67–76

```
69 Возвращает +[](context_frame * this_, void * p) { auto aw_ = static_cast<Awaitable*>(p); auto h = std::coroutine_handle<Promise>::from_address(this_) ; if (!aw_->await_suspend(h)) h.resume(); }
```

<a id="sym-1626969"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 70 · function

```
boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060202(context_frame * this_, void * p)
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — []
71 Объявляет — auto aw_ = static_cast<Awaitable*>(p);
72 Объявляет — auto h = std::coroutine_handle<Promise>::from_address(this_) ;
73 Если (!aw_->await_suspend(h))
74   Вызывает h.resume()
```

<a id="sym-1626970"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 79 · function

```
auto boost::cobalt::experimental::detail::context_frame::do_resume(std::coroutine_handle<Promise_> *)
```

AST · строки 79–87

```
81 Возвращает +[](context_frame * this_, void * p) { auto aw_ = static_cast<Awaitable*>(p); auto h = std::coroutine_handle<Promise>::from_address(this_) ; aw_->await_suspend(h).resume(); }
```

<a id="sym-1626971"></a>

## boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 82 · function

```
boost::cobalt::experimental::detail::context_frame::do_resume::__anon319128060302(context_frame * this_, void * p)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — []
83 Объявляет — auto aw_ = static_cast<Awaitable*>(p);
84 Объявляет — auto h = std::coroutine_handle<Promise>::from_address(this_) ;
85 Вызывает aw_->await_suspend(h).resume()
```

<a id="sym-1626972"></a>

## boost::cobalt::experimental::detail::context_frame::do_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 91 · function

```
auto boost::cobalt::experimental::detail::context_frame::do_await(Awaitable aw)
```

AST · строки 91–102

```
93 Если (!aw.await_ready())
95   Записывает в after_resume_p значение & aw
96   Записывает в after_resume значение do_resume<Awaitable>( static_cast<decltype(aw.await_suspend(std::declval<std::coroutine_handle<Promise>>()))*>(nullptr) )
99   Записывает в caller значение std::move(caller).resume()
101 Возвращает aw.await_resume()
```

<a id="sym-1626973"></a>

## boost::cobalt::experimental::detail::context_frame::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 105 · function

```
context<Handle,Args...> boost::cobalt::experimental::detail::context_frame::get_context()
```

AST · строки 105–108

```
107 Возвращает context<Handle, Args...>{this}
```

<a id="sym-1626974"></a>

## boost::cobalt::experimental::detail::Promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 117 · prototype

```
boost::cobalt::experimental::detail::Promise::operator new(std::size_t{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1626975"></a>

## boost::cobalt::experimental::detail::stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 120 · function

```
boost::context::stack_context boost::cobalt::experimental::detail::stack_allocator::allocate()
```

AST · строки 120–129

```
122 Объявляет — const auto size = Traits::default_size();
123 Объявляет — const auto p = Promise::operator new(size);
125 Объявляет — boost::context::stack_context sctx;
126 Записывает в sctx.size значение size
127 Записывает в sctx.sp значение static_cast< char * >( p) + sctx.size
128 Возвращает sctx
```

<a id="sym-1626976"></a>

## boost::cobalt::experimental::detail::stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 131 · function

```
void boost::cobalt::experimental::detail::stack_allocator::deallocate(boost::context::stack_context & sctx)
```

AST · строки 131–135

```
133 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
134 Вызывает Promise::operator delete(vp, sctx.size)
```

<a id="sym-1626977"></a>

## boost::cobalt::experimental::detail::Promise::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 139 · prototype

```
boost::cobalt::experimental::detail::Promise::operator new(std::size_t{},std::decay_t<Args &> ()...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626978"></a>

## boost::cobalt::experimental::detail::stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 144 · function

```
boost::context::stack_context boost::cobalt::experimental::detail::stack_allocator::allocate()
```

AST · строки 144–157

```
146 Объявляет — const auto size = Traits::default_size();
147 Объявляет — const auto p = std::apply( [size](auto & ... args_) { return Promise::operator new(size, args_...); }, args);
153 Объявляет — boost::context::stack_context sctx;
154 Записывает в sctx.size значение size
155 Записывает в sctx.sp значение static_cast< char * >( p) + sctx.size
156 Возвращает sctx
```

<a id="sym-1626979"></a>

## boost::cobalt::experimental::detail::stack_allocator::allocate::__anon319128060402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 149 · function

```
boost::cobalt::experimental::detail::stack_allocator::allocate::__anon319128060402(auto & ... args_)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [size]
150 Возвращает Promise::operator new(size, args_...)
```

<a id="sym-1626980"></a>

## boost::cobalt::experimental::detail::stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 159 · function

```
void boost::cobalt::experimental::detail::stack_allocator::deallocate(boost::context::stack_context & sctx)
```

AST · строки 159–163

```
161 Объявляет — void * vp = static_cast< char * >( sctx.sp) - sctx.size;
162 Вызывает Promise::operator delete(vp, sctx.size)
```

<a id="sym-1626981"></a>

## boost::cobalt::experimental::detail::await_transform_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 170 · prototype

```
void boost::cobalt::experimental::detail::await_transform_base::await_transform(dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1626982"></a>

## boost::cobalt::experimental::detail::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 179 · prototype

```
p. boost::cobalt::experimental::detail::await_transform(await_transform_base::dummy{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1626983"></a>

## boost::cobalt::experimental::detail::do_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 182 · function

```
void boost::cobalt::experimental::detail::do_return(std::true_type,Promise & promise,Context ctx,Func && func,Args &&...args)
```

AST · строки 182–186

```
184 Вызывает std::forward<Func>(func)(ctx, std::forward<Args>(args)...)
185 Вызывает promise.return_void()
```

<a id="sym-1626984"></a>

## boost::cobalt::experimental::detail::do_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 189 · function

```
void boost::cobalt::experimental::detail::do_return(std::false_type,Promise & promise,Context ctx,Func && func,Args &&...args)
```

AST · строки 189–192

```
191 Вызывает promise.return_value(std::forward<Func>(func)(ctx, std::forward<Args>(args)...))
```

<a id="sym-1626985"></a>

## boost::cobalt::experimental::context::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 203 · function

```
promise_type & boost::cobalt::experimental::context::promise()
```

Границы Ctags · строки 203–203

```
203 Возвращает frame_->promise
```

<a id="sym-1626986"></a>

## boost::cobalt::experimental::context::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 204 · function

```
const promise_type & boost::cobalt::experimental::context::promise() const
```

Границы Ctags · строки 204–204

```
204 Возвращает frame_->promise
```

<a id="sym-1626987"></a>

## boost::cobalt::experimental::context::operator context<Return_,Args_...>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 207 · function

```
requires std::same_as<promise_type,typename context<Return_,Args_...>::promise_type>  boost::cobalt::experimental::context::operator context<Return_,Args_...>() const
```

Границы Ctags · строки 207–210

```
209 Возвращает {frame_}
```

<a id="sym-1626988"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 218 · function

```
requires (detail::has_await_transform<promise_type> && requires (promise_type & pro,Awaitable && aw){ {pro.await_transform(std::forward<Awaitable>(aw))} -> awaitable_type<promise_type>; })auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST · строки 218–221

```
220 Возвращает frame_->do_await(frame_->promise.await_transform(std::forward<Awaitable>(aw)))
```

<a id="sym-1626989"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 229 · function

```
requires (detail::has_await_transform<promise_type> && requires (promise_type & pro,Awaitable && aw){ {pro.await_transform(std::forward<Awaitable>(aw).operator co_await())} -> awaitable_type<promise_type>; })auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST с фрагментами · строки 229–232

```
231 Возвращает frame_->do_await(frame_->promise.await_transform(std::forward<Awaitable>(aw)).operator co_await())
```

<a id="sym-1626990"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 239 · function

```
requires (detail::has_await_transform<promise_type> && requires (promise_type & pro,Awaitable && aw){ {operator co_await(pro.await_transform(std::forward<Awaitable>(aw)))} -> awaitable_type<promise_type>; })auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST с фрагментами · строки 239–242

```
241 Возвращает frame_->do_await(operator co_await(frame_->promise.await_transform(std::forward<Awaitable>(aw))))
```

<a id="sym-1626991"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 245 · function

```
requires (!detail::has_await_transform<promise_type>)auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST · строки 245–248

```
247 Возвращает frame_->do_await(std::forward<Awaitable>(aw))
```

<a id="sym-1626992"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 253 · function

```
requires (!detail::has_await_transform<promise_type> && requires (Awaitable && aw){{operator co_await(std::forward<Awaitable>(aw))} -> awaitable_type<promise_type>;})auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST с фрагментами · строки 253–256

```
255 Возвращает frame_->do_await(operator co_await(std::forward<Awaitable>(aw)))
```

<a id="sym-1626993"></a>

## boost::cobalt::experimental::context::await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 261 · function

```
requires (!detail::has_await_transform<promise_type> && requires (Awaitable && aw){{std::forward<Awaitable>(aw).operator co_await()} -> awaitable_type<promise_type>;})auto boost::cobalt::experimental::context::await(Awaitable && aw)
```

AST с фрагментами · строки 261–264

```
263 Возвращает frame_->do_await(std::forward<Awaitable>(aw).operator co_await())
```

<a id="sym-1626994"></a>

## boost::cobalt::experimental::context::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 268 · function

```
auto boost::cobalt::experimental::context::yield(Yield && value)
```

AST · строки 268–271

```
270 Вызывает frame_->do_await(frame_->promise.yield_value(std::forward<Yield>(value)))
```

<a id="sym-1626995"></a>

## boost::cobalt::experimental::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 275 · function

```
boost::cobalt::experimental::context::context(detail::context_frame<promise_type> * frame)
```

AST · строки 275–275

```
275 Инициализирует — : frame_(frame)
275 Пустое тело функции.
```

<a id="sym-1626996"></a>

## boost::cobalt::experimental::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 286 · function

```
auto boost::cobalt::experimental::make_context(Func && func,std::allocator_arg_t,StackAlloc && salloc,Args &&...args)
```

AST · строки 286–361

```
288 Объявляет — auto sctx_ = salloc.allocate();
290 Операция — using promise_type = typename std::coroutine_traits<Return, Args...>::promise_type;
291 Объявляет — void * p = static_cast<char*>(sctx_.sp) - sizeof(detail::context_frame<promise_type>);
292 Объявляет — auto sz = sctx_.size - sizeof(detail::context_frame<promise_type>);
294 Если (auto diff = reinterpret_cast<std::uintptr_t>(p) % alignof(detail::context_frame<promise_type>); diff != 0u)
296   Записывает в p значение static_cast<char*>(p) - diff
297   Обновляет sz операцией -= с diff
300 Объявляет — boost::context::preallocated psc{p, sz, sctx_};
301 Объявляет — auto f = new (p) detail::context_frame<promise_type>(args...);
303 Объявляет — auto res = f->promise.get_return_object();
305 Объявляет — constexpr auto is_always_lazy = requires (promise_type & pro) {{pro.initial_suspend()} -> std::same_as<std::suspend_always>;} && noexcept(f->promise.initial_suspend());
309 Операция — struct invoker { detail::context_frame<promise_type> * frame; mutable Func func; mutable std::tuple<Args...> args; invoker(detail::context_frame<promise_type> * frame, Func && func, Args && ... args) : frame(frame), func(std::forward<Func>(func)), args(std::forward<Args>(args)...) { } boost::context::fiber operator()(boost::context::fiber && f) const { auto & promise = frame->promise; frame->caller = std::move(f); try { if (!is_always_lazy) frame->do_await(promise.initial_suspend()); std::apply( [&](auto && ... args_) { auto ctx = frame->template get_context<Return, Args...>(); using return_type = decltype(std::forward<Func>(func)(ctx, std::forward<Args>(args_)...)); detail::do_return(std::is_void<return_type>{}, frame->promise, ctx, std::forward<Func>(func), std::forward<Args>(args_)...); }, std::move(args)); } catch (boost::context::detail::forced_unwind &) { throw; } catch (...) {promise.unhandled_exception();} static_assert(noexcept(promise.final_suspend())); frame->do_await(promise.final_suspend()); return std::move(frame->caller); } }
351 Записывает в f->callee значение boost::context::fiber{ std::allocator_arg, psc, std::forward<StackAlloc>(salloc), invoker(f, std::forward<Func>(func), std::forward<Args>(args)...)}
355 Если (is_always_lazy)
356   Вызывает f->promise.initial_suspend()
357 Иначе
358   Вызывает f->resume()
360 Возвращает res
```

<a id="sym-1626997"></a>

## boost::cobalt::experimental::make_context::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 315 · function

```
boost::cobalt::experimental::make_context::invoker::invoker(detail::context_frame<promise_type> * frame,Func && func,Args &&...args)
```

AST · строки 315–318

```
316 Инициализирует — : frame(frame), func(std::forward<Func>(func)), args(std::forward<Args>(args)...)
317 Пустое тело функции.
```

<a id="sym-1626998"></a>

## boost::cobalt::experimental::make_context::invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 320 · function

```
boost::context::fiber boost::cobalt::experimental::make_context::invoker::operator ()(boost::context::fiber && f) const
```

AST · строки 320–347

```
322 Объявляет — auto & promise = frame->promise;
323 Записывает в frame->caller значение std::move(f)
325 Защищённый блок — try
327   Если (!is_always_lazy)
328     Вызывает frame->do_await(promise.initial_suspend())
330   Вызывает std::apply( [&](auto && ... args_) { auto ctx = frame->template get_context<Return, Args...>(); using return_type = decltype(std::forward<Func>(func)(ctx, std::forward<Args>(args_)...)); detail::do_return(std::is_void<return_type>{}, frame->promise, ctx, std::forward<Func>(func), std::forward<Args>(args_)...); }, std::move(args))
341   Обработчик исключения — catch (boost::context::detail::forced_unwind &)
341     Выбрасывает исключение — throw;
342   Обработчик исключения — catch (...)
342     Вызывает promise.unhandled_exception()
344 Операция — static_assert(noexcept(promise.final_suspend()));
345 Вызывает frame->do_await(promise.final_suspend())
346 Возвращает std::move(frame->caller)
```

<a id="sym-1626999"></a>

## boost::cobalt::experimental::make_context::invoker::operator ()::__anon319128060502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 332 · function

```
boost::cobalt::experimental::make_context::invoker::operator ()::__anon319128060502(auto && ... args_)
```

Лямбда AST · строки 332–338

```
331 Захват лямбды — [&]
333 Объявляет — auto ctx = frame->template get_context<Return, Args...>();
334 Операция — using return_type = decltype(std::forward<Func>(func)(ctx, std::forward<Args>(args_)...));
336 Вызывает detail::do_return(std::is_void<return_type>{}, frame->promise, ctx, std::forward<Func>(func), std::forward<Args>(args_)...)
```

<a id="sym-1627000"></a>

## boost::cobalt::experimental::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/cobalt/experimental/context.hpp, строка 364 · function

```
auto boost::cobalt::experimental::make_context(Func && func,Args &&...args)
```

AST · строки 364–368

```
366 Возвращает make_context<Return>(std::forward<Func>(func), std::allocator_arg, boost::context::fixedsize_stack(), std::forward<Args>(args)...)
```

